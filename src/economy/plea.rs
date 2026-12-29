//! What the player says to a council (`game/speak.rs`), and what comes of it.
//!
//! One may speak once before each sitting: for one of the things the council
//! could do (`Ask`), with one of three **reasons** (`reasons`). A reason is a thing
//! that is so in the town, or is not (`Claim::so`): one can find out, on the
//! town's page and in its streets. Who says what is not so is seen through at
//! once. Who says what is so is listened to, and the council may do as he says
//! (`weight`): the more, the better it thinks of him, and if its ruling house
//! would like it anyway.
//!
//! It remembers. If it did as he said, then ten days later it looks at how the
//! town stands against how it stood (`fares`), and thinks better or worse of him
//! for it (`standing`, -1 to 1).
use super::council::*;
use super::polity::*;
use super::*;

/// What one asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    Move(usize),
    /// something done about a neighbour (`polity::ENVOYS`)
    Envoy(usize, usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plea {
    pub t: usize,
    pub ask: Ask,
    pub weight: f32,
}
/// Advice that was taken, to be judged by what came of it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trial {
    t: usize,
    day: i64,
    fared: f32,
}
const JUDGED: i64 = 10;
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Word {
    /// what each council thinks of the player
    stand: Vec<(usize, f32)>,
    /// the sitting before which one has spoken last, in each town
    spoke: Vec<(usize, i64)>,
    pleas: Vec<Plea>,
    trials: Vec<Trial>,
    /// what the player is told of it (not kept)
    pub answers: Vec<String>,
}
impl Word {
    pub(super) fn shift(&mut self, on: i64) {
        for s in &mut self.spoke {
            s.1 -= on;
        }
        for t in &mut self.trials {
            t.day -= on;
        }
    }
}

/// Something that may be said of a town (and of its neighbour).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Claim {
    Lean,
    CheapBread,
    MuchBread,
    Poor,
    Rich,
    Beset,
    Hated,
    AtHome,
    DearWork,
    ManyDear,
    Leaving,
    TheyToll,
    Friends,
    Ill,
    NearIll,
    NoPhysic,
    Warm,
    Cold,
    TheyHave,
    TheyIll,
    TheyNeed,
    TheyHelped,
    TheyShut,
    Weak,
    Long,
    Losing,
}
use Claim::*;

/// The three reasons that may be given for it.
pub fn reasons(ask: Ask) -> [Claim; 3] {
    match ask {
        Ask::Move(GUARDS) => [Beset, Hated, Rich],
        Ask::Move(GRANARY) => [Lean, CheapBread, NearIll],
        Ask::Move(FIELDS) => [Lean, AtHome, Rich],
        Ask::Move(WORKS) => [DearWork, Rich, Leaving],
        Ask::Move(FEAST) => [Rich, MuchBread, Leaving],
        Ask::Move(TOLLS) => [Poor, TheyToll, Beset],
        Ask::Move(FREE) => [Rich, ManyDear, Friends],
        Ask::Move(QUARANTINE) => [NearIll, Ill, NoPhysic],
        Ask::Move(_) => [Ill, NearIll, NoPhysic],
        Ask::Envoy(PACT, _) => [Warm, TheyHave, TheyHelped],
        Ask::Envoy(EMBARGO, _) => [Cold, TheyToll, TheyIll],
        Ask::Envoy(RELIEF, _) => [TheyNeed, TheyHelped, MuchBread],
        Ask::Envoy(WAR, _) => [Weak, TheyShut, Poor],
        Ask::Envoy(..) => [Long, Losing, Lean],
    }
}
impl Claim {
    pub fn says(self, t: usize, o: usize) -> String {
        let s = match self {
            Lean => "There is not bread enough in the granary.",
            CheapBread => "Bread is cheap now. It will not be, later.",
            MuchBread => "There is more bread than we can eat.",
            Poor => "The chest is half empty.",
            Rich => "There is money in the chest, and it does nothing there.",
            Beset => "Our roads are not safe.",
            Hated => "There are neighbours who cannot bear us.",
            AtHome => "Every house is full, and there are hands that want work.",
            DearWork => "Something that we make ourselves is dear, here in our own market.",
            ManyDear => "Half the market is dear.",
            Leaving => "There are empty houses in our streets.",
            TheyToll => "A neighbour has raised its tolls on us.",
            Friends => "We have more friends than enemies on our roads.",
            Ill => "There is fever in our own streets.",
            NearIll => "There is fever down the road from us.",
            NoPhysic => "There is no medicine to be had here for love or money.",
            Warm => "They think well of us in {o}.",
            Cold => "They cannot bear us in {o}, and never could.",
            TheyHave => "In {o} they have cheap what is dear here.",
            TheyIll => "They have the fever in {o}.",
            TheyNeed => "They are in need in {o}.",
            TheyHelped => "{o} helped us, when we needed it.",
            TheyShut => "{o} has shut its gates to us.",
            Weak => "{o} is weaker than we are.",
            Long => "This war has gone on too long.",
            Losing => "We are losing this war.",
        };
        polity::two(s, t, o.min(TOWNS - 1))
    }
    /// Is it so?
    pub fn so(self, e: &Economy, t: usize, o: usize) -> bool {
        let b = book();
        let by = |x: usize, g: usize| e.towns[x].price[g] / b.cost[x][g];
        let sold = |x: usize| (0..GOODS).filter(move |&g| deals(x, g) && made_in(region_of(x), g));
        match self {
            Lean => e.lean(t) > 0.3,
            CheapBread => by(t, GRAIN) < 0.92,
            MuchBread => e.bread(t) > 10.0,
            Poor => e.wealth(t) < 0.7,
            Rich => e.wealth(t) > 1.15,
            Beset => e.beset(t) || e.war_of(t).is_some(),
            Hated => (e.neighbours(t).iter()).any(|&n| e.feeling(t, n) < -0.3),
            AtHome => e.towns[t].people >= 0.99,
            DearWork => sold(t).any(|g| b.cap[t][g] > 0.5 && by(t, g) > 1.3),
            ManyDear => {
                let n = sold(t).count();
                sold(t).filter(|&g| by(t, g) > 1.2).count() * 3 > n
            }
            Leaving => e.towns[t].people < 0.97,
            TheyToll if o < TOWNS => e.council(o) == TOLLS,
            TheyToll => (e.neighbours(t).iter()).any(|&n| e.council(n) == TOLLS),
            Friends => {
                let v: Vec<f32> = (e.neighbours(t).iter()).map(|&n| e.feeling(t, n)).collect();
                v.iter().filter(|f| **f > 0.1).count() > v.iter().filter(|f| **f < -0.1).count()
            }
            Ill => e.ill(t) > 0.0,
            NearIll => e.fever_near(t),
            NoPhysic => e.dosed(t) < 0.6,
            Warm => e.feeling(t, o) > 0.15,
            Cold => e.feeling(t, o) < -0.3,
            TheyHave => sold(t).any(|g| by(t, g) > 1.2 && deals(o, g) && by(o, g) < 1.0),
            TheyIll => e.ill(o) > 0.0,
            TheyNeed => e.needy(o),
            TheyHelped => {
                (e.polity.notes[t].iter()).any(|n| n.what == What::WasSent && n.with == o)
            }
            TheyShut => e.tie(t, o) == EMBARGO,
            Weak => e.strength(o) < 0.8 * e.strength(t),
            Long => e.war_of(t).is_some_and(|w| e.day - w.since >= 12),
            Losing => e.war_of(t).is_some_and(|w| w.goes(t) < -0.15),
        }
    }
}

/// How the council took it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// it is not so, and somebody knew
    Laughed,
    /// it may do as one says: how likely
    Listened(f32),
    /// one has spoken already, or it cannot do that
    Not,
}

impl Economy {
    /// What the council of `t` thinks of the player.
    pub fn standing(&self, t: usize) -> f32 {
        (self.polity.word.stand.iter())
            .find(|s| s.0 == t)
            .map_or(0.0, |s| s.1)
    }
    pub fn regard(&mut self, t: usize, by: f32) {
        let v = (self.standing(t) + by).clamp(-1.0, 1.0);
        let s = &mut self.polity.word.stand;
        s.retain(|s| s.0 != t);
        s.push((t, v));
        s.sort_by_key(|s| s.0);
    }
    pub fn standing_word(&self, t: usize) -> &'static str {
        match self.standing(t) {
            v if v > 0.5 => "They send for thee, when they do not know what to do.",
            v if v > 0.15 => "Thy word is good here.",
            v if v > -0.15 => "They know thy face, and no more.",
            v if v > -0.5 => "They remember what came of thy advice.",
            _ => "When thou speakest, somebody shuts the window.",
        }
    }
    pub fn next_sitting(&self, t: usize) -> i64 {
        (self.day + 1..)
            .find(|&d| Self::sits(t, d))
            .unwrap_or(self.day)
    }
    /// Has one yet to speak before the next sitting there?
    pub fn may_speak(&self, t: usize) -> bool {
        let next = self.next_sitting(t);
        there(t) && !self.polity.word.spoke.contains(&(t, next))
    }
    /// All that one might ask for in town `t`.
    pub fn asks(&self, t: usize) -> Vec<Ask> {
        let mut v: Vec<Ask> = (1..N_MOVES)
            .filter(|&m| self.may(t, m))
            .map(Ask::Move)
            .collect();
        for o in self.neighbours(t) {
            v.extend(
                (1..N_ENVOYS)
                    .filter(|&k| self.may_send(t, o, k))
                    .map(|k| Ask::Envoy(k, o)),
            );
        }
        v
    }
    /// Speak: for that, with that reason. `renown`: what is thought of one
    /// anywhere, 0 to 1.
    pub fn speak(&mut self, t: usize, ask: Ask, why: usize, renown: f32) -> Heard {
        if why > 2 || !self.may_speak(t) || !self.asks(t).contains(&ask) {
            return Heard::Not;
        }
        let next = self.next_sitting(t);
        self.polity.word.spoke.retain(|s| s.0 != t);
        self.polity.word.spoke.push((t, next));
        let o = match ask {
            Ask::Envoy(_, o) => o,
            _ => TOWNS,
        };
        if !reasons(ask)[why].so(self, t, o) {
            self.regard(t, -0.08);
            return Heard::Laughed;
        }
        let likes = match ask {
            Ask::Move(m) => self.liked(t, m) > 1.0,
            Ask::Envoy(k, _) => matches!(
                (self.polity.halls[t].rules, k),
                (GUILD, PACT | TERMS)
                    | (SHIELDS, EMBARGO | WAR)
                    | (HEALERS, RELIEF | TERMS)
                    | (COMMONS, RELIEF)
            ),
        };
        let mut w = 0.45 + 0.35 * self.standing(t) + 0.15 * renown.clamp(0.0, 1.0);
        w += if likes { 0.15 } else { 0.0 };
        if ask == Ask::Envoy(WAR, o) {
            w -= 0.2;
        }
        let weight = w.clamp(0.1, 0.92);
        self.polity.word.pleas.push(Plea { t, ask, weight });
        Heard::Listened(weight)
    }
    /// The council of `t` sits: what was said to it, if it does as it was told.
    pub(super) fn heeds(&mut self, t: usize) -> Option<Ask> {
        let k = (self.polity.word.pleas.iter()).position(|p| p.t == t)?;
        let p = self.polity.word.pleas.remove(k);
        let does = match p.ask {
            Ask::Move(m) => self.may(t, m),
            Ask::Envoy(k, o) => self.may_send(t, o, k),
        } && self.lots(300 + t) < p.weight;
        let s = if does {
            self.polity.word.trials.push(Trial {
                t,
                day: self.day,
                fared: self.fares(t),
            });
            "The council of {t} has done as thou saidst. They will remember whose idea it was."
        } else {
            "The council of {t} has thought about what thou saidst, and done something else."
        };
        self.polity.word.answers.push(polity::two(s, t, t));
        does.then_some(p.ask)
    }
    /// How a town fares, in one number.
    pub(super) fn fares(&self, t: usize) -> f32 {
        (self.bread(t) / STORE_DAYS).min(1.3) * 0.5
            + self.wealth(t).clamp(-0.3, 1.6) * 0.5
            + self.towns[t].people * 2.0
            - self.ill(t) * 2.5
            - if self.lord_of(t).is_some() { 0.8 } else { 0.0 }
            + 0.3 * self.held_by(t).len() as f32
            + self.war_of(t).map_or(0.0, |w| 0.4 * w.goes(t) - 0.1)
    }
    /// What came of advice that was taken so long ago.
    pub(super) fn judge(&mut self) {
        let due: Vec<Trial> = (self.polity.word.trials.iter().copied())
            .filter(|x| self.day - x.day >= JUDGED)
            .collect();
        let day = self.day;
        self.polity.word.trials.retain(|x| day - x.day < JUDGED);
        for x in due {
            let by = self.fares(x.t) - x.fared;
            let (n, s) = match by {
                v if v > 0.04 => (0.18, "In {t} they are pleased with thy advice: the town stands better than it did."),
                v if v < -0.12 => (-0.22, "In {t} they are talking of thy advice, and of what has come of it. They are not laughing."),
                _ => (0.04, "In {t} neither good nor harm has come of thy advice. They have decided that they are grateful."),
            };
            self.regard(x.t, n);
            self.polity.word.answers.push(polity::two(s, x.t, x.t));
        }
    }

    // --------------------------------------------------------- the save

    pub(super) fn word_kept(&self) -> String {
        let w = &self.polity.word;
        let v = |v: Vec<String>| v.join(";");
        let pleas = (w.pleas.iter())
            .map(|p| {
                let (id, o) = match p.ask {
                    Ask::Move(m) => (MOVES[m].id, 0),
                    Ask::Envoy(k, o) => (ENVOYS[k], kept_as(o)),
                };
                format!("{},{id},{o},{:.3}", kept_as(p.t), p.weight)
            })
            .collect();
        format!(
            "{}/{}/{}/{}",
            v(w.stand
                .iter()
                .map(|s| format!("{},{:.3}", kept_as(s.0), s.1))
                .collect()),
            v(w.spoke
                .iter()
                .map(|s| format!("{},{}", kept_as(s.0), s.1))
                .collect()),
            v(pleas),
            v(w.trials
                .iter()
                .map(|x| format!("{},{},{:.3}", kept_as(x.t), x.day, x.fared))
                .collect()),
        )
    }
    pub(super) fn word_from(s: &str) -> Word {
        let mut out = Word::default();
        let mut p = s.split('/');
        let mut rows = || -> Vec<Vec<String>> {
            (p.next().unwrap_or("").split(';'))
                .map(|r| r.split(',').map(String::from).collect())
                .collect()
        };
        let town = |s: &str| {
            (s.parse::<usize>().ok())
                .map(kept_town)
                .filter(|&t| t < TOWNS)
        };
        let num = |s: &str| s.parse::<f32>().ok().filter(|v| v.is_finite());
        for r in rows() {
            if let [t, v] = &r[..] {
                if let (Some(t), Some(v)) = (town(t), num(v)) {
                    out.stand.push((t, v.clamp(-1.0, 1.0)));
                }
            }
        }
        for r in rows() {
            if let [t, d] = &r[..] {
                if let (Some(t), Ok(d)) = (town(t), d.parse()) {
                    out.spoke.push((t, d));
                }
            }
        }
        for r in rows() {
            if let [t, id, o, w] = &r[..] {
                let ask = (MOVES.iter().position(|m| m.id == id))
                    .map(Ask::Move)
                    .or_else(|| Some(Ask::Envoy(ENVOYS.iter().position(|e| e == id)?, town(o)?)));
                if let (Some(t), Some(ask), Some(w)) = (town(t), ask, num(w)) {
                    out.pleas.push(Plea {
                        t,
                        ask,
                        weight: w.clamp(0.0, 1.0),
                    });
                }
            }
        }
        for r in rows() {
            if let [t, d, f] = &r[..] {
                if let (Some(t), Ok(day), Some(fared)) = (town(t), d.parse(), num(f)) {
                    out.trials.push(Trial { t, day, fared });
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_so_is_laughed_at_and_what_is_so_is_weighed() {
        let mut e = Economy::new(0);
        e.run_to(3);
        let ask = Ask::Move(GRANARY);
        e.towns[TOWN].store[GRAIN] = 2000.0;
        assert_eq!(e.speak(TOWN, ask, 0, 0.0), Heard::Laughed);
        assert!(e.standing(TOWN) < 0.0 && !e.may_speak(TOWN));
        assert_eq!(
            e.speak(TOWN, ask, 0, 0.0),
            Heard::Not,
            "once before each sitting"
        );
        e.towns[KARAK].store[GRAIN] = 0.5;
        e.towns[KARAK].gold = book().par(KARAK);
        e.towns[DUSKHOLD].gold = book().par(DUSKHOLD);
        let Heard::Listened(w) = e.speak(KARAK, ask, 0, 0.0) else {
            panic!("it is so")
        };
        assert!((0.3..0.7).contains(&w));
        // a good name helps, and an elf cannot be asked to make war
        e.regard(DUSKHOLD, 0.9);
        e.towns[DUSKHOLD].store[GRAIN] = 0.5;
        let Heard::Listened(v) = e.speak(DUSKHOLD, ask, 0, 1.0) else {
            panic!("it is so")
        };
        assert!(v > w + 0.2, "{v} {w}");
        assert!(!e.asks(VALE).iter().any(|a| matches!(a, Ask::Envoy(WAR, _))));
        assert_eq!(e.speak(ROMA, Ask::Envoy(WAR, TOWN), 0, 1.0), Heard::Not);
    }

    #[test]
    fn a_council_does_as_it_is_told_and_remembers_what_came_of_it() {
        let mut done = 0;
        for (good, seed) in [(true, 1), (false, 2)] {
            let mut e = Economy::new(0);
            e.seed = seed;
            e.run_to(1);
            e.regard(ROMA, 0.2);
            let was = e.standing(ROMA);
            e.polity.word.pleas.push(Plea {
                t: ROMA,
                ask: Ask::Move(TOLLS),
                weight: 1.0,
            });
            let next = e.next_sitting(ROMA);
            e.run_to(next);
            assert_eq!(e.council(ROMA), TOLLS);
            assert!(e
                .polity
                .word
                .answers
                .iter()
                .any(|s| s.contains("done as thou")));
            for d in 1..=JUDGED {
                e.towns[ROMA].people = if good { 1.0 } else { 0.75 };
                e.towns[ROMA].gold = book().par(ROMA) * if good { 1.5 } else { -0.2 };
                e.run_to(next + d);
            }
            let now = e.standing(ROMA);
            assert!(
                if good { now > was } else { now < was },
                "{good}: {was} {now}"
            );
            done += 1;
        }
        assert_eq!(done, 2);
    }

    /// Wherever one goes there is something to be said that is so, and as a rule
    /// something that is not.
    #[test]
    fn there_is_something_true_to_say_everywhere() {
        let mut e = Economy::new(0);
        let (mut so, mut not, mut none) = (0, 0, 0);
        let mut seen: Vec<Claim> = vec![];
        for day in (40..900).step_by(20) {
            e.run_to(day);
            for t in (0..TOWNS).filter(|&t| there(t)) {
                let mut any = false;
                for ask in e.asks(t) {
                    let o = if let Ask::Envoy(_, o) = ask { o } else { TOWNS };
                    for c in reasons(ask) {
                        assert!(!c.says(t, o).contains('{'));
                        if c.so(&e, t, o) {
                            so += 1;
                            any = true;
                            if !seen.contains(&c) {
                                seen.push(c);
                            }
                        } else {
                            not += 1;
                        }
                    }
                }
                none += !any as i32;
            }
        }
        println!(
            "{so} so, {not} not, {none} with nothing to say; {} claims seen",
            seen.len()
        );
        assert!(none < 10 && so * 6 > not && so < not, "{so} {not} {none}");
        assert!(seen.len() >= 23, "{seen:?}");
    }

    #[test]
    fn it_is_kept_and_taken_up_again() {
        let mut e = Economy::new(0);
        e.run_to(3);
        e.regard(KARAK, -0.3);
        e.towns[TOWN].store[GRAIN] = 5.0;
        e.speak(TOWN, Ask::Move(GRANARY), 0, 0.5);
        e.polity.word.pleas.push(Plea {
            t: ROMA,
            ask: Ask::Envoy(PACT, OSTIA),
            weight: 0.5,
        });
        e.polity.word.trials.push(Trial {
            t: ROMA,
            day: 2,
            fared: 1.25,
        });
        let s = e.save();
        let f = Economy::load(&s).unwrap();
        assert_eq!(f.save(), s);
        assert_eq!(f.polity.word.pleas.len(), 2);
        assert!((f.standing(KARAK) + 0.3).abs() < 1e-3 && !f.may_speak(TOWN));
    }
}
