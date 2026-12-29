//! Where a fever came from, and whose doing it was: a **case** for the player
//! (`game/mystery.rs`).
//!
//! Whenever a fever begins of itself (`fever.rs`) there is a cause to it, drawn
//! by lot (`Cause`): somebody's spy, if the town has an enemy; an alchemist with a
//! full cellar; a well; or nobody at all. From then on it is written down which
//! caravans carry it, and where to (`Case::spread`): it is that very road that is
//! followed back.
//!
//! In the town where it began there are three **places** to look into and three
//! **witnesses**. What is found in a place is true, and the three together leave
//! only one cause (`Case::finds`). Two of the witnesses tell the truth. The third
//! says the contrary of what is so (`Case::says`).
//!
//! What one then says, and to whom, is one's own affair (`Economy::tell`): it need
//! not be true. But the council wants to be shown; and what was not true comes out
//! (`Later`).
use super::polity::{two, COMMONS, EMBARGO, HEALERS, SHIELDS, WAR};
use super::*;
use crate::world::hash;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Spy,
    Alchemist,
    Well,
    Chance,
}
pub const CAUSES: [Cause; 4] = [Cause::Spy, Cause::Alchemist, Cause::Well, Cause::Chance];
/// the places, and the witnesses, by number
pub const WELL: usize = 0;
pub const CELLAR: usize = 1;
pub const GRAVE: usize = 2;
pub const KEEPER: usize = 0;
pub const CLERK: usize = 1;
pub const PORTER: usize = 2;

impl Cause {
    /// Where it is to be seen that it was so.
    pub fn proof(self) -> usize {
        match self {
            Cause::Spy | Cause::Well => WELL,
            Cause::Alchemist => CELLAR,
            Cause::Chance => GRAVE,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    /// where it began, and when
    pub origin: usize,
    pub day: i64,
    pub cause: Cause,
    /// whose spy it was, or whom one would think of first (`TOWNS`: nobody)
    pub suspect: usize,
    /// which of the witnesses does not tell the truth
    pub liar: usize,
    /// to that town, from that
    pub spread: Vec<(usize, usize)>,
    /// the player: has taken it up; the towns he has asked in; what he has
    /// found, and heard; and how often he has been wrong
    pub taken: bool,
    pub known: Vec<usize>,
    pub found: [bool; 3],
    pub heard: [bool; 3],
    pub wrong: u8,
}
/// What is still to come of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Later {
    /// it comes out that what he said in `t` was not so (of `o`)
    Out(usize, usize),
    /// whoever was let off in `t` does it again
    Again(usize),
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Cases {
    /// the one in hand, or the newest; and those that nobody has taken up
    pub open: Option<Case>,
    pub others: Vec<Case>,
    pub later: Vec<(i64, Later)>,
}
/// so long is a trail to be followed
const COLD: i64 = 40;
/// the most that are waiting for somebody to ask
const WAITING: usize = 6;
const COMES_OUT: i64 = 12;
const AGAIN: i64 = 40;
/// so often may one be wrong
const PATIENCE: u8 = 2;

impl Cases {
    pub(super) fn shift(&mut self, on: i64) {
        for c in self.open.iter_mut().chain(&mut self.others) {
            c.day -= on;
        }
        for l in &mut self.later {
            l.0 -= on;
        }
    }
}

impl Case {
    pub fn touches(&self, t: usize) -> bool {
        self.origin == t || self.spread.iter().any(|s| s.0 == t)
    }
    /// Who brought it to `t`. (Nobody, where it began.)
    pub fn brought_to(&self, t: usize) -> Option<usize> {
        self.spread.iter().find(|s| s.0 == t).map(|s| s.1)
    }
    /// The town where one should ask next, going back from what one knows.
    pub fn next(&self) -> Option<usize> {
        let mut t = *self.known.last()?;
        while self.known.contains(&t) && t != self.origin {
            t = self.brought_to(t)?;
        }
        Some(t)
    }
    pub fn traced(&self) -> bool {
        self.known.contains(&self.origin)
    }
    /// What there is to be found in a place.
    pub fn finds(&self, place: usize) -> String {
        let s = match (place, self.cause) {
            (WELL, Cause::Well) => "A goat, at the bottom of the bucket rope. It has been there for a month. Nobody threw it in: the wall is broken on that side, and there is wool on the stones.",
            (WELL, Cause::Spy) => "A bag with a stone in it, tied to the rope a yard under the water, and what was in the bag is gone. It is sewn with a double stitch. They sew so in {o}.",
            (WELL, _) => "Water. It is cold, and clean, and there is a frog in it who has lived there all his life, and looks well.",
            (CELLAR, Cause::Alchemist) => "Sixty bottles' worth of straw, and a book. \"Laid in, against the fever: sixty.\" It is dated a week before anybody was ill.",
            (CELLAR, _) => "Bare shelves, and a book of debts. He bought his first herbs three days after it began, and paid double.",
            (_, Cause::Chance) => "The oldest of them has no name on it, only a rat-catcher's hook. The digger's book says: \"Came in at the gate, already ill. Knew nobody. God knows from where.\" It was before all the rest.",
            (_, Cause::Alchemist) => "The oldest of them is the alchemist's own boy, who tried things for him. It was a day before all the rest. There are fresh flowers on it, a great many.",
            _ => "The oldest of them is a washerwoman's, and the next is her sister's. They had the house beside the well.",
        };
        two(s, self.origin, self.suspect.min(TOWNS - 1))
    }
    /// What a witness says.
    pub fn says(&self, who: usize) -> &'static str {
        let lies = who == self.liar;
        match who {
            KEEPER => {
                let foul = matches!(self.cause, Cause::Well | Cause::Spy);
                if foul != lies {
                    "The water has been wrong since before it began. I said so. I say a good many things; but I said that too."
                } else {
                    "There is nothing the matter with my well. I drink of it every day. Look at me!"
                }
            }
            CLERK => {
                if (self.cause == Cause::Alchemist) != lies {
                    "I ought not to say it. We had the bottles filled before there was anybody to drink them."
                } else {
                    "We had nothing laid in. How should we have known? We have lost money by it, like everybody."
                }
            }
            _ => {
                if (self.cause == Cause::Chance) != lies {
                    "One came in at my gate who was ill already, before any of it. A stranger. I ought to have looked at him twice."
                } else {
                    "Nobody has come in at my gate ill. Not before it began. I look at every one of them; it is all I do."
                }
            }
        }
    }
}

/// To whom one says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ear {
    Council,
    Street,
}
/// How it was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// they want to be shown it first
    Show,
    /// they do not believe it; and (true) will hear no more of it
    Not(bool),
    /// they believe it, and it is so, or is not
    Believed(bool),
}

impl Economy {
    pub fn case(&self) -> Option<&Case> {
        self.polity.cases.open.as_ref()
    }
    /// The case that town `t` is in: the one in hand before any other.
    pub fn case_at(&self, t: usize) -> Option<&Case> {
        let c = &self.polity.cases;
        (c.open.iter().chain(c.others.iter().rev())).find(|c| c.touches(t))
    }
    /// Did one begin in that town, not so many days ago?
    pub(super) fn newly_begun(&self, t: usize, days: i64) -> bool {
        let c = &self.polity.cases;
        (c.open.iter().chain(&c.others)).any(|c| c.origin == t && self.day - c.day <= days)
    }
    /// The player asks in town `t`: the case there is the one in hand, if he has
    /// not another already.
    pub fn take_up(&mut self, t: usize) -> bool {
        let c = &mut self.polity.cases;
        if c.open.as_ref().is_some_and(|c| c.touches(t)) {
            return true;
        }
        if c.open.as_ref().is_some_and(|c| c.taken) {
            return false;
        }
        let Some(k) = c.others.iter().rposition(|c| c.touches(t)) else {
            return false;
        };
        let new = c.others.remove(k);
        c.others.extend(c.open.replace(new));
        true
    }
    /// A fever has begun of itself.
    pub(super) fn open_case(&mut self, t: usize) {
        let lot = |s: i32| hash(self.day as i32, t as i32 * 8 + s, self.seed ^ 0xca5e);
        let worst = (self.neighbours(t).into_iter())
            .min_by(|&a, &b| self.feeling(t, a).total_cmp(&self.feeling(t, b)));
        let enemy = worst
            .is_some_and(|o| matches!(self.tie(t, o), EMBARGO | WAR) || self.feeling(t, o) < -0.2);
        let cause = if enemy && lot(0) < 0.45 {
            Cause::Spy
        } else {
            CAUSES[1 + (lot(1) * 3.0) as usize % 3]
        };
        // (the clerk lies for his master, and for nobody else)
        let liar = match cause {
            Cause::Alchemist => CLERK,
            _ if lot(2) < 0.5 => KEEPER,
            _ => PORTER,
        };
        let new = Case {
            origin: t,
            day: self.day,
            cause,
            suspect: worst.unwrap_or(TOWNS),
            liar,
            spread: vec![],
            taken: false,
            known: vec![],
            found: [false; 3],
            heard: [false; 3],
            wrong: 0,
        };
        // (whoever has one in hand is let alone with it; the others wait)
        let c = &mut self.polity.cases;
        if c.open.as_ref().is_some_and(|c| c.taken) {
            c.others.push(new);
        } else {
            c.others.extend(c.open.replace(new));
        }
        if c.others.len() > WAITING {
            c.others.remove(0);
        }
    }
    /// It has gone from `from` to `to` with a caravan.
    pub(super) fn case_spreads(&mut self, from: usize, to: usize) {
        // (the newest of those that it can belong to)
        let c = &mut self.polity.cases;
        let of =
            (c.others.iter_mut().chain(&mut c.open)).filter(|c| c.touches(from) && !c.touches(to));
        if let Some(c) = of.max_by_key(|c| c.day) {
            c.spread.push((to, from));
        }
    }
    /// A little more of the council for a house.
    fn favour(&mut self, t: usize, h: usize, by: f32) {
        let part = &mut self.polity.halls[t].part;
        part[h] += by;
        let all: f32 = part.iter().sum();
        *part = part.map(|v| v / all);
    }
    /// Say in the town where it began what it was.
    pub fn tell(&mut self, said: Cause, to: Ear, lot: f32) -> Option<Verdict> {
        let c = self.case()?.clone();
        let (t, o) = (c.origin, c.suspect);
        if !c.traced() || said == Cause::Spy && o >= TOWNS {
            return None;
        }
        let so = said == c.cause;
        if to == Ear::Council {
            if so && !c.found[said.proof()] {
                return Some(Verdict::Show);
            }
            // (of a neighbour whom nobody likes anything is believed)
            if !so && !(said == Cause::Spy && lot < 0.75) {
                self.regard(t, -0.1);
                let done = c.wrong + 1 >= PATIENCE;
                if done {
                    self.polity.cases.open = None;
                } else if let Some(c) = &mut self.polity.cases.open {
                    c.wrong += 1;
                }
                return Some(Verdict::Not(done));
            }
        }
        let loud = if to == Ear::Street { 2.0 } else { 1.0 };
        match said {
            Cause::Spy => {
                self.warm(t, o, -0.35 * loud);
                self.favour(t, SHIELDS, 0.06 * loud);
            }
            Cause::Alchemist => {
                // what he has is given out; or it is trodden into the street
                let store = &mut self.towns[t].store[POTIONS];
                if to == Ear::Street {
                    *store *= 0.4;
                } else {
                    *store += 8.0 * book().want[t][POTIONS];
                }
                self.favour(t, COMMONS, 0.06 * loud);
            }
            Cause::Well => {
                if so {
                    let f = &mut self.fevers[t];
                    f.safe += f.ill * 0.5;
                    f.ill *= 0.5;
                }
                self.favour(t, HEALERS, 0.06 * loud);
            }
            Cause::Chance => {
                for n in self.neighbours(t) {
                    self.warm(t, n, 0.1);
                }
            }
        }
        self.regard(t, if to == Ear::Council { 0.2 } else { -0.05 });
        if !so {
            let who = if said == Cause::Spy { o } else { TOWNS };
            self.polity
                .cases
                .later
                .push((self.day + COMES_OUT, Later::Out(t, who)));
        }
        self.polity.cases.open = None;
        Some(Verdict::Believed(so))
    }
    /// Is there somebody who would rather that it were not told? What it is
    /// worth to him.
    pub fn hush(&self) -> Option<i64> {
        let c = self.case()?;
        match c.cause {
            _ if !c.traced() || !c.found[c.cause.proof()] => None,
            Cause::Alchemist => Some(600),
            Cause::Spy => Some(700),
            _ => None,
        }
    }
    /// Take it, and say nothing.
    pub fn hushed(&mut self) -> Option<i64> {
        let gold = self.hush()?;
        let c = self.polity.cases.open.take()?;
        if c.cause == Cause::Spy {
            self.regard(c.suspect, 0.2);
        }
        let day = self.day + AGAIN;
        self.polity.cases.later.push((day, Later::Again(c.origin)));
        Some(gold)
    }
    /// A day of it: trails grow cold, and things come out.
    pub(super) fn cases_day(&mut self) -> Vec<Told> {
        let mut out = vec![];
        let day = self.day;
        self.polity.cases.others.retain(|c| day - c.day <= COLD);
        if let Some(c) = self.polity.cases.open.take_if(|c| day - c.day > COLD) {
            if c.taken {
                self.polity.word.answers.push(
                    "Nobody remembers any longer how the fever came. The trail is cold.".into(),
                );
            }
        }
        let due: Vec<Later> = (self.polity.cases.later.iter())
            .filter(|l| l.0 <= day)
            .map(|l| l.1)
            .collect();
        self.polity.cases.later.retain(|l| l.0 > day);
        for l in due {
            match l {
                Later::Out(t, o) => {
                    self.regard(t, -0.4);
                    let s = if o < TOWNS {
                        self.warm(t, o, 0.25);
                        "It has come out in {t} that {o} had nothing to do with the fever. They remember very well who said so."
                    } else {
                        "It has come out in {t} that the fever was not what thou saidst it was. They remember it very well."
                    };
                    let s = two(s, t, o.min(TOWNS - 1));
                    self.polity.word.answers.push(s);
                }
                Later::Again(t) => {
                    if self.takes(t) {
                        out.extend(
                            self.begin((fever::FEVER, t, t), 0)
                                .map(|s| (region_of(t), s)),
                        );
                    }
                }
            }
        }
        out
    }

    // --------------------------------------------------------- the save

    pub(super) fn cases_kept(&self) -> String {
        let bits = |b: &[bool; 3]| -> u8 { (0..3).map(|k| (b[k] as u8) << k).sum() };
        // (nobody is kept as nobody)
        let town = |t: usize| if t < TOWNS { kept_as(t) as i64 } else { -1 };
        let one = |c: &Case| {
            let cause = CAUSES.iter().position(|x| *x == c.cause).unwrap_or(0);
            let known: Vec<String> = c.known.iter().map(|&t| kept_as(t).to_string()).collect();
            let spread: Vec<String> = (c.spread.iter())
                .map(|s| format!("{},{}", kept_as(s.0), kept_as(s.1)))
                .collect();
            format!(
                "{},{},{cause},{},{},{},{},{},{}/{}/{}",
                kept_as(c.origin),
                c.day,
                town(c.suspect),
                c.liar,
                c.taken as u8,
                bits(&c.found),
                bits(&c.heard),
                c.wrong,
                known.join(";"),
                spread.join(";")
            )
        };
        let case = self.case().map_or(String::new(), one);
        let others: Vec<String> = self.polity.cases.others.iter().map(one).collect();
        let later: Vec<String> = (self.polity.cases.later.iter())
            .map(|(d, l)| match l {
                Later::Out(t, o) => format!("{d},out,{},{}", kept_as(*t), town(*o)),
                Later::Again(t) => format!("{d},again,{},-1", kept_as(*t)),
            })
            .collect();
        // (what is to come first: there may be no case)
        format!("{}~{case}~{}", later.join(";"), others.join("~"))
    }
    pub(super) fn cases_from(s: &str) -> Cases {
        let town = |s: &str| {
            (s.parse::<usize>().ok())
                .map(kept_town)
                .filter(|&t| t < TOWNS)
        };
        let bits = |s: &str| {
            let n: u8 = s.parse().unwrap_or(0);
            [0, 1, 2].map(|k| n >> k & 1 == 1)
        };
        // (a save from the first day of cases has the one, after a stroke)
        let old = s.replacen('/', "~", 1);
        let mut all = if s.contains('~') { s } else { &old }.split('~');
        let mut out = Cases::default();
        for one in all.next().unwrap_or("").split(';') {
            let v: Vec<&str> = one.split(',').collect();
            if let [d, id, t, o] = v[..] {
                if let (Ok(d), Some(t)) = (d.parse(), town(t)) {
                    let l = match id {
                        "again" => Later::Again(t),
                        _ => Later::Out(t, town(o).unwrap_or(TOWNS)),
                    };
                    out.later.push((d, l));
                }
            }
        }
        let read = |s: &str| -> Option<Case> {
            let mut p = s.split('/');
            let v: Vec<&str> = p.next().unwrap_or("").split(',').collect();
            let [origin, day, cause, suspect, liar, taken, found, heard, wrong] = v[..] else {
                return None;
            };
            let cause = cause.parse::<usize>().ok().and_then(|k| CAUSES.get(k));
            let (Some(origin), Ok(day), Some(&cause)) = (town(origin), day.parse(), cause) else {
                return None;
            };
            let known = p.next().unwrap_or("").split(';').filter_map(town).collect();
            let spread = (p.next().unwrap_or("").split(';'))
                .filter_map(|s| s.split_once(','))
                .filter_map(|(a, b)| Some((town(a)?, town(b)?)))
                .collect();
            Some(Case {
                origin,
                day,
                cause,
                suspect: town(suspect).unwrap_or(TOWNS),
                liar: liar.parse().unwrap_or(0).min(2),
                spread,
                taken: taken == "1",
                known,
                found: bits(found),
                heard: bits(heard),
                wrong: wrong.parse().unwrap_or(0),
            })
        };
        out.open = read(all.next().unwrap_or(""));
        out.others = all.filter_map(read).take(WAITING).collect();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(cause: Cause) -> Economy {
        let mut e = Economy::new(0);
        e.begin((fever::FEVER, ROMA, ROMA), 0);
        let c = e.polity.cases.open.as_mut().expect("a case");
        (c.cause, c.suspect) = (cause, OSTIA);
        c.liar = if cause == Cause::Alchemist {
            CLERK
        } else {
            PORTER
        };
        (c.taken, c.known) = (true, vec![ROMA]);
        e
    }

    /// The three places together leave one cause; and of the witnesses just the
    /// one says what the places give the lie to.
    #[test]
    fn it_can_be_found_out() {
        let all: Vec<[String; 3]> = (CAUSES.iter())
            .map(|&c| {
                let e = case(c);
                [0, 1, 2].map(|k| e.case().unwrap().finds(k))
            })
            .collect();
        for a in 0..4 {
            assert!(all[a].iter().all(|s| !s.contains('{')));
            for b in 0..a {
                assert!(all[a] != all[b], "{a} {b}");
            }
        }
        for cause in CAUSES {
            for liar in 0..3 {
                let mut e = case(cause);
                let c = e.polity.cases.open.as_mut().unwrap();
                c.liar = 9;
                let truth = [0, 1, 2].map(|k| c.says(k));
                c.liar = liar;
                let said = [0, 1, 2].map(|k| c.says(k));
                assert!((0..3).all(|k| (said[k] != truth[k]) == (k == liar)));
            }
        }
    }

    #[test]
    fn it_is_followed_back_by_the_road_it_came() {
        let mut long = 0;
        for seed in 0..30 {
            let mut e = Economy::new(0);
            e.seed = seed;
            e.begin((fever::FEVER, DUSKHOLD, DUSKHOLD), 0);
            assert!(e.case().unwrap().touches(DUSKHOLD));
            for _ in 0..35 {
                e.day += 1;
                for t in 0..TOWNS {
                    e.towns[t].store[POTIONS] = 0.0;
                }
                e.step();
            }
            let mut c = e.case().unwrap().clone();
            for &(to, from) in &c.spread.clone() {
                assert!(e.neighbours(to).contains(&from) && c.touches(from));
                // from there one comes back to where it began
                c.known = vec![to];
                let mut steps = 1;
                while !c.traced() {
                    let t = c.next().unwrap();
                    assert!(!c.known.contains(&t) || t == c.origin);
                    c.known.push(t);
                    steps += 1;
                    assert!(steps < 12);
                }
                long = long.max(steps);
            }
        }
        assert!(long >= 3, "{long}");
    }

    #[test]
    fn what_is_said_has_consequences() {
        // the truth, once it can be shown
        for cause in CAUSES {
            let mut e = case(cause);
            assert_eq!(e.tell(cause, Ear::Council, 0.0), Some(Verdict::Show));
            e.polity.cases.open.as_mut().unwrap().found = [true; 3];
            let feel = e.feeling(ROMA, OSTIA);
            assert_eq!(
                e.tell(cause, Ear::Council, 0.0),
                Some(Verdict::Believed(true))
            );
            assert!(e.standing(ROMA) > 0.1 && e.case().is_none());
            assert_eq!(e.feeling(ROMA, OSTIA) < feel, cause == Cause::Spy);
            assert!(e.polity.cases.later.is_empty());
        }
        // a lie about a neighbour: believed, and then it comes out
        let mut e = case(Cause::Well);
        assert_eq!(
            e.tell(Cause::Spy, Ear::Council, 0.0),
            Some(Verdict::Believed(false))
        );
        for _ in 0..COMES_OUT {
            e.day += 1;
            e.cases_day();
        }
        assert!(e.standing(ROMA) < -0.1 && e.polity.word.answers.len() == 1);
        // nonsense: twice, and no more
        let mut e = case(Cause::Well);
        assert_eq!(
            e.tell(Cause::Alchemist, Ear::Council, 0.0),
            Some(Verdict::Not(false))
        );
        assert_eq!(
            e.tell(Cause::Chance, Ear::Council, 0.0),
            Some(Verdict::Not(true))
        );
        assert!(e.case().is_none());
        // the street believes anything
        let mut e = case(Cause::Well);
        assert_eq!(
            e.tell(Cause::Alchemist, Ear::Street, 0.9),
            Some(Verdict::Believed(false))
        );
        // and silence is paid for, by those who have something to hide
        for cause in CAUSES {
            let mut e = case(cause);
            assert!(e.hush().is_none());
            e.polity.cases.open.as_mut().unwrap().found = [true; 3];
            let pays = matches!(cause, Cause::Spy | Cause::Alchemist);
            assert_eq!(e.hushed().is_some(), pays);
            if pays {
                e.troubles.clear();
                e.fevers = [Fever::NONE; TOWNS];
                e.day += AGAIN;
                assert!(!e.cases_day().is_empty() && e.ill(ROMA) > 0.0);
            }
        }
    }

    #[test]
    fn every_cause_comes_up() {
        let mut n = [0; 4];
        for seed in 0..400 {
            let mut e = Economy::new(0);
            e.seed = seed;
            let t = fever::BEGINS[seed as usize % 8];
            if let Some(o) = e.neighbours(t).first().copied().filter(|_| seed % 2 == 0) {
                e.warm(t, o, -0.9);
            }
            e.begin((fever::FEVER, t, t), 0);
            let c = e.case().unwrap();
            n[CAUSES.iter().position(|x| *x == c.cause).unwrap()] += 1;
            assert!((c.liar == CLERK) == (c.cause == Cause::Alchemist));
        }
        println!("{n:?}");
        assert!(n.iter().all(|&k| k > 50), "{n:?}");
    }

    #[test]
    fn it_is_kept_and_taken_up_again() {
        let mut e = case(Cause::Spy);
        let c = e.polity.cases.open.as_mut().unwrap();
        c.spread = vec![(OSTIA, ROMA)];
        (c.found, c.heard, c.wrong) = ([true, false, true], [false, true, false], 1);
        e.polity.cases.later = vec![(9, Later::Out(KARAK, TOWNS)), (20, Later::Again(ROMA))];
        // (a save from yesterday)
        let s = e.save();
        let now = s.split('|').nth(15).unwrap().to_string();
        let was = now.replacen('~', "/", 1).replace('~', "");
        assert_eq!(
            Economy::load(&s.replace(&now, &was)).unwrap().polity.cases,
            e.polity.cases
        );
        // another, meanwhile, waits its turn, and does not put this one out
        e.begin((fever::FEVER, KANAK, KANAK), 0);
        e.case_spreads(KANAK, SURYA);
        assert_eq!(
            (e.case().unwrap().origin, e.polity.cases.others.len()),
            (ROMA, 1)
        );
        assert_eq!(e.case_at(SURYA).unwrap().origin, KANAK);
        assert!(!e.take_up(SURYA));
        for open in [true, false] {
            if !open {
                e.polity.cases.open = None;
                assert!(e.take_up(SURYA) && e.case().unwrap().origin == KANAK);
            }
            let s = e.save();
            let f = Economy::load(&s).unwrap();
            assert_eq!(f.polity.cases, e.polity.cases);
            assert_eq!(f.save(), s);
        }
        let old = e.save().split('|').take(15).collect::<Vec<_>>().join("|");
        assert_eq!(Economy::load(&old).unwrap().polity.cases, Cases::default());
    }
}
