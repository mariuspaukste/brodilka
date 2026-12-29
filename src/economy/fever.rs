//! Fevers that go along the trade roads, and what stops them.
//!
//! A town with a fever (`KINDS[FEVER]` among its troubles) has a share of its
//! people down with it (`Fever::ill`) and a share who have had it and cannot
//! take it again for a while (`Fever::safe`). Once a day, for each such town:
//!
//! 1. **the sick ask for medicine**: potions, by how many they are, on top of
//!    what the town asks for on any day (`physic`). So the shelves empty, the
//!    price goes up, and loads are sent: from the brewers to the sick;
//! 2. **what there was to be had decides the rest** (`next`): with every
//!    draught that was asked for, people are soon up again, and pass
//!    it to few; with none it burns until there is nobody left to take it;
//! 3. **the caravans carry it on**: the more are ill where a load sets out,
//!    the likelier it goes with the load (`Load::fever`), and comes in with it.
//!
//! So a potion brewed, sold over the counter, or let through on the road is
//! the same potion in the same store, and shortens the same fever. Nor does it
//! matter when: shelves filled before the fever comes are the best of all.
//!
//! The elves do not take it. (Nor has it been known in a town founded in the
//! studio: there is nobody there yet who remembers how it is done.)
//!
//! What a town has is over when the trouble is gone from the list, whoever
//! took it off; the list is what counts.
use super::*;

/// where among `KINDS`
pub const FEVER: usize = 49;
/// The great towns, where one begins of itself. (It may come to any other.)
pub const BEGINS: [usize; 8] = [0, VELA, DUSKHOLD, KANAK, ROMA, ZAFARAN, SAMAKI, TOWN];
/// In each part of the world where nobody has it, one begins in so many days.
/// (A day is twenty minutes: eight hours or so.)
const EVERY: f32 = 24.0;

/// so many are down with it by the time it has a name, and with so few it is over
const FIRST: f32 = 0.08;
const LAST: f32 = 0.015;
/// how many each of the sick gives it to in a day, among people who can all
/// take it; and the share of the sick who are up again next day, without
/// medicine, and how many more with all they asked for
const CATCHING: f32 = 0.8;
const MEND: f32 = 0.25;
const PHYSIC: f32 = 0.4;
/// of the well, so many are kept from it in a day by a draught taken in time,
/// when there are draughts enough. (Without this a little medicine is worse
/// than none: it burns lower, and for twice as long.)
const GUARD: f32 = 0.06;
/// what the sick would drink in a day, were it the whole town: so many times
/// the town's ordinary potions
const DOSES: f32 = 60.0;
/// so much of it goes with each caravan out of a town where all are sick
const CARRIED: f32 = 3.0;
/// where it begins, nobody knows for so many days what it is, nor drinks
/// anything against it
const UNKNOWN: i64 = 2;
/// where more than this share have had it, a new fever finds no foothold
const PROOF: f32 = 0.5;
/// those who have had it forget it, a hundredth part each day
const FORGET: f32 = 0.99;
/// of the sick who go without medicine, so many are buried in a day
const BURIED: f32 = 0.03;
/// one cure potion in the right hands: the share of a town that it has up
/// again (of one that drinks a whole measure of potions on an ordinary day)
const NURSED: f32 = 0.005;
/// the longest one says that it will last
const LONGEST: i64 = 60;

/// How a town stands with the fever.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fever {
    pub ill: f32,
    pub safe: f32,
}
impl Fever {
    pub const NONE: Fever = Fever {
        ill: 0.0,
        safe: 0.0,
    };
    /// A day later, when that share of the medicine asked for was to be had.
    fn next(self, dosed: f32) -> Fever {
        let well = (1.0 - self.ill - self.safe).max(0.0);
        let caught = (CATCHING * self.ill * well).min(well);
        let mended = self.ill * (MEND + PHYSIC * dosed);
        let kept = GUARD * dosed * (well - caught);
        Fever {
            ill: self.ill + caught - mended,
            safe: self.safe + mended + kept,
        }
    }
    /// The days until it is over, if there is to be as much medicine as now.
    fn days(self, dosed: f32) -> i64 {
        let mut f = self;
        (1..LONGEST)
            .find(|_| {
                f = f.next(dosed);
                f.ill < LAST
            })
            .unwrap_or(LONGEST)
    }
}

impl Economy {
    fn fever_at(&self, t: usize) -> Option<usize> {
        (self.troubles.iter()).position(|x| x.key == (FEVER, t, t))
    }
    /// The share of town `t` that is down with the fever.
    pub fn ill(&self, t: usize) -> f32 {
        self.fever_at(t).map_or(0.0, |_| self.fevers[t].ill)
    }
    /// What part of the medicine its sick asked for they had, the last day.
    pub fn dosed(&self, t: usize) -> f32 {
        1.0 - self.towns[t].short[POTIONS]
    }
    /// The potions the sick of town `t` would drink today.
    pub fn physic(&self, t: usize) -> f32 {
        DOSES * book().want[t][POTIONS] * self.towns[t].people * self.ill(t)
    }
    /// The part of a day's work that is done there with so many in bed.
    pub(super) fn afoot(&self, t: usize) -> f32 {
        1.0 - 0.7 * self.ill(t)
    }
    /// What else the sick would have, tea and herbs: so much of what the
    /// trouble asks for (`Kind::asks`) as there are sick.
    pub(super) fn craving(&self, t: usize) -> f32 {
        (self.ill(t) / 0.2).min(1.0)
    }
    /// Is there a fever in a town with a road to this one?
    pub fn fever_near(&self, t: usize) -> bool {
        self.neighbours(t).iter().any(|&o| self.ill(o) > 0.0)
    }
    /// Would a fever that came to town `t` take hold there?
    pub fn takes(&self, t: usize) -> bool {
        KINDS[FEVER].at.contains(&(t, t))
            && self.fever_at(t).is_none()
            && self.fevers[t].safe < PROOF
    }
    /// The first of them are ill (`Economy::begin`): how many days of it.
    pub(super) fn sicken(&mut self, t: usize) -> i64 {
        self.fevers[t].ill = FIRST;
        self.fevers[t].days(self.dosed(t))
    }
    /// Does the fever go with what leaves `from` for `to` today? (All that
    /// goes together has it, or none.)
    pub(super) fn infects(&self, from: usize, to: usize) -> bool {
        let ill = self.ill(from);
        let salt = (from * TOWNS + to) as i32;
        // (at a shut gate they look at one's tongue)
        let kept_out = [from, to]
            .iter()
            .any(|&t| self.council(t) == council::QUARANTINE);
        // (and who has had his draught coughs on fewer people; but nobody has,
        // while it has no name)
        let known = !self.newly_begun(from, UNKNOWN);
        let most = ill
            * CARRIED
            * if known {
                1.0 - 0.75 * self.dosed(from)
            } else {
                1.6
            }
            * if kept_out { 0.1 } else { 1.0 };
        ill > 0.0 && crate::world::hash(self.day as i32, salt, self.seed ^ 0xfe_7e4) < most
    }
    /// The fevers that begin of themselves today, one in a part of the world.
    pub(super) fn fevers_begin(&mut self) -> Vec<Told> {
        let mut out = vec![];
        for n in 0..REGIONS {
            let lot = |s: i32| {
                crate::world::hash(self.day as i32, n as i32 * 4 + s, self.seed ^ 0xfe_7e5)
            };
            if lot(0) >= 1.0 / EVERY || towns_of(n).into_iter().any(|t| self.ill(t) > 0.0) {
                continue;
            }
            let may: Vec<usize> = (BEGINS.into_iter())
                .filter(|&t| region_of(t) == n && self.takes(t))
                .collect();
            if may.is_empty() {
                continue;
            }
            let t = may[(lot(1) * may.len() as f32) as usize % may.len()];
            out.extend(self.begin((FEVER, t, t), 0).map(|s| (n, s)));
        }
        out
    }
    /// A day of it everywhere. `came`: the loads that brought it in today,
    /// from where and to where.
    pub(super) fn sick_day(&mut self, came: &[(usize, usize)]) -> Vec<Told> {
        let mut out = self.cases_day();
        for t in 0..TOWNS {
            let Some(k) = self.fever_at(t) else {
                self.fevers[t].ill = 0.0;
                self.fevers[t].safe *= FORGET;
                continue;
            };
            let dosed = self.dosed(t);
            let f = self.fevers[t].next(dosed);
            let s = &mut self.towns[t];
            s.people = (s.people - BURIED * f.ill * (1.0 - dosed)).max(0.25);
            self.fevers[t] = f;
            if f.ill < LAST {
                out.extend(self.end((FEVER, t, t)).map(|s| (region_of(t), s)));
                self.note(t, polity::What::FeverOver, t, 0);
            } else {
                self.troubles[k].until = self.day + f.days(dosed);
            }
        }
        for &(from, to) in came {
            // (one that was brought is no new case, but more of the old: `origin.rs`)
            let cases = self.polity.cases.clone();
            if self.takes(to) && self.begin((FEVER, to, to), 0).is_some() {
                self.polity.cases = cases;
                self.case_spreads(from, to);
                self.blame(to, from);
                let s = format!(
                    "A caravan out of {} has brought the fever to {}.",
                    name(from),
                    name(to)
                );
                out.push((region_of(to), s));
            }
        }
        out
    }
    /// So many cure potions put straight into the hands of the sickest: the
    /// days that it takes off the fever. (A great town has more who are sick.)
    pub fn nurse(&mut self, t: usize, n: u32) -> i64 {
        let Some(k) = self.fever_at(t) else {
            return 0;
        };
        let up =
            (NURSED * n as f32 / book().want[t][POTIONS].max(0.1).sqrt()).min(self.fevers[t].ill);
        self.fevers[t].ill -= up;
        self.fevers[t].safe += up;
        let was = self.troubles[k].until;
        let days = if self.fevers[t].ill < LAST {
            1
        } else {
            self.fevers[t].days(self.dosed(t))
        };
        self.troubles[k].until = was.min(self.day + days);
        was - self.troubles[k].until
    }
    /// Does that caravan carry it?
    pub fn feverish(&self, w: Way) -> bool {
        (self.road.iter()).any(|l| l.fever && (l.from, l.to, l.sent) == w)
    }
    /// Its people have been given medicine: it goes no farther with them.
    pub fn cure_way(&mut self, w: Way) {
        for l in self.road.iter_mut() {
            l.fever &= (l.from, l.to, l.sent) != w;
        }
    }
    /// How bad it is there, for someone to say.
    pub fn fever_said(&self, t: usize) -> Option<String> {
        let ill = self.ill(t);
        self.fever_at(t)?;
        let many = match ill {
            i if i < 0.06 => "There are a few down with it",
            i if i < 0.15 => "There is one in every house down with it",
            i if i < 0.25 => "One in five is in bed",
            _ => "There are streets where nobody comes to the door",
        };
        let had = match self.dosed(t) {
            d if d > 0.8 => "and there is a draught for each of them.",
            d if d > 0.35 => "and not draughts enough to go round.",
            _ => "and the alchemist's shelves are bare.",
        };
        Some(format!("{many}, {had}"))
    }

    /// And for the books.
    pub(super) fn fever_books(&self, t: usize) -> String {
        if self.fever_at(t).is_none() {
            return String::new();
        }
        format!(
            " · {:.0}% ill, medicine for {:.0}% of them",
            self.ill(t) * 100.0,
            self.dosed(t) * 100.0
        )
    }

    pub(super) fn fevers_kept(&self) -> String {
        let one = |k: usize| {
            let f = self.fevers[kept_town(k)];
            if f.ill <= 0.0 && f.safe < 0.005 {
                return String::new();
            }
            format!("{:.4},{:.4}", f.ill, f.safe)
        };
        (0..TOWNS).map(one).collect::<Vec<_>>().join(";")
    }
    /// (A save from before they went about may have a fever in it, and not
    /// how many are ill.)
    pub(super) fn fevers_from(s: &str, troubles: &[Trouble]) -> [Fever; TOWNS] {
        let mut out = [Fever::NONE; TOWNS];
        for (k, one) in s.split(';').take(TOWNS).enumerate() {
            let v: Vec<f32> = (one.split(',').filter_map(|n| n.parse().ok()))
                .filter(|n: &f32| n.is_finite())
                .collect();
            if let [ill, safe] = v[..] {
                let ill = ill.clamp(0.0, 1.0);
                out[kept_town(k)] = Fever {
                    ill,
                    safe: safe.clamp(0.0, 1.0 - ill),
                };
            }
        }
        for t in troubles.iter().filter(|t| t.key.0 == FEVER) {
            let f = &mut out[t.key.1];
            if f.ill <= 0.0 {
                f.ill = FIRST;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How a fever at `t` goes, with `stock` potions put on the shelves each
    /// day (below 0: all that there are taken away): the days it lasts, the
    /// most who were ill at once, and the people lost.
    fn course(t: usize, stock: f32) -> (i64, f32, f32) {
        let mut e = Economy::new(0);
        e.begin((FEVER, t, t), 0).expect("begun");
        // (nothing comes in or goes out; but there is bread)
        e.shut[t] = true;
        let mut most = 0.0f32;
        for day in 1..200 {
            e.towns[t].store[GRAIN] = 500.0;
            let s = &mut e.towns[t].store[POTIONS];
            *s = if stock < 0.0 { 0.0 } else { *s + stock };
            if stock < 0.0 {
                e.towns[t].store[HERBS] = 0.0;
            }
            e.day += 1;
            e.step();
            most = most.max(e.ill(t));
            if e.troubles.is_empty() {
                return (day, most, 1.0 - e.towns[t].people);
            }
        }
        panic!("never over: {:?}", e.fevers[t]);
    }

    #[test]
    fn medicine_decides_how_long_it_lasts() {
        assert_eq!(KINDS[FEVER].id, "fever");
        for t in [0, DUSKHOLD, HRAFN, ROMA, KILN] {
            let (none, some, plenty) = (course(t, -1.0), course(t, 0.0), course(t, 30.0));
            println!("{}: {none:.3?} {some:.3?} {plenty:.3?}", TOWN_NAMES[t]);
            assert!((12..=35).contains(&none.0), "{none:?}");
            assert!(plenty.0 <= 11 && plenty.0 * 2 < none.0, "{plenty:?}");
            // (medicine that runs out puts the worst off, and takes the edge
            // from it; it is only over quickly where there is enough)
            assert!(
                some.0 >= plenty.0 && some.1 < none.1 && some.2 <= none.2,
                "{some:?}"
            );
            assert!(none.1 > 0.15 && plenty.1 < 0.09);
            assert!((0.005..0.08).contains(&none.2) && plenty.2 < 0.005);
        }
    }

    #[test]
    fn every_draught_counts() {
        let start = Fever {
            ill: FIRST,
            safe: 0.0,
        };
        let days: Vec<i64> = (0..=20).map(|d| start.days(d as f32 / 20.0)).collect();
        println!("{days:?}");
        assert!(days.windows(2).all(|d| d[1] <= d[0]), "{days:?}");
        assert!(days[0] > 2 * days[20]);
    }

    #[test]
    fn it_goes_along_the_roads_and_medicine_stops_it() {
        let (mut bare, mut stocked) = (0, 0);
        for seed in 0..12 {
            for physic in [false, true] {
                let mut e = Economy::new(0);
                e.seed = seed;
                e.begin((FEVER, DUSKHOLD, DUSKHOLD), 0);
                let mut had = [false; TOWNS];
                for _ in 0..60 {
                    for t in 0..TOWNS {
                        e.towns[t].store[POTIONS] = if physic { 90.0 } else { 0.0 };
                        had[t] |= e.ill(t) > 0.0;
                    }
                    e.day += 1;
                    e.step();
                }
                // by the roads there are, and to no elf
                for t in (0..TOWNS).filter(|&t| had[t]) {
                    assert_eq!(region_of(t), 1);
                    assert!(![VALE, WOOD, HAVEN].contains(&t));
                }
                *(if physic { &mut stocked } else { &mut bare }) +=
                    had.iter().filter(|h| **h).count() - 1;
            }
        }
        println!("caught from it: {bare} without medicine, {stocked} with");
        assert!(bare >= 24, "{bare}");
        assert!(stocked * 3 < bare, "{stocked} of {bare}");
    }

    #[test]
    fn a_shut_road_keeps_it_out_and_a_draught_on_the_road_ends_it() {
        let sick = || {
            let mut e = Economy::new(0);
            e.road.clear();
            e.road.push(Load {
                from: TOWN,
                sent: 0,
                to: KARAK,
                good: WOOL,
                n: 3.0,
                days: 1,
                fever: true,
            });
            e
        };
        let day = |e: &mut Economy| {
            e.day += 1;
            e.step()
        };
        let mut e = sick();
        assert!(e.feverish((TOWN, KARAK, 0)));
        let told = day(&mut e);
        assert!(e.ill(KARAK) > 0.0);
        assert!(told.iter().any(|t| t.1.contains("brought the fever")));
        let mut e = sick();
        e.cure_way((TOWN, KARAK, 0));
        assert!(!e.feverish((TOWN, KARAK, 0)));
        day(&mut e);
        assert_eq!(e.ill(KARAK), 0.0);
        let mut e = sick();
        e.shut[KARAK] = true;
        day(&mut e);
        assert_eq!(e.ill(KARAK), 0.0);
        // nor does it come twice running
        let mut e = sick();
        e.fevers[KARAK].safe = 0.9;
        day(&mut e);
        assert_eq!(e.ill(KARAK), 0.0);
    }

    #[test]
    fn the_sick_are_sent_medicine() {
        let sent = |fever: bool| {
            let mut e = Economy::new(0);
            if fever {
                e.begin((FEVER, KARAK, KARAK), 0);
            }
            let mut n = 0.0;
            for _ in 0..12 {
                e.day += 1;
                e.step();
                n += (e.road.iter())
                    .filter(|l| l.to == KARAK && l.good == POTIONS && l.sent == e.day)
                    .map(|l| l.n)
                    .sum::<f32>();
            }
            n
        };
        let (calm, ill) = (sent(false), sent(true));
        println!("{calm} {ill}");
        assert!(ill > calm * 1.5, "{calm} {ill}");
    }

    #[test]
    fn it_is_kept_and_taken_up_again() {
        let mut e = Economy::new(0);
        e.begin((FEVER, 0, 0), 0);
        e.begin((FEVER, KILN, KILN), 0);
        e.fevers[KARAK].safe = 0.4;
        for _ in 0..6 {
            e.day += 1;
            e.step();
        }
        e.road[0].fever = true;
        let s = e.save();
        let f = Economy::load(&s).expect("read back");
        assert_eq!(f.save(), s);
        assert!((f.ill(KILN) - e.ill(KILN)).abs() < 1e-3 && f.ill(KILN) > 0.0);
        assert!((f.fevers[KARAK].safe - e.fevers[KARAK].safe).abs() < 1e-3);
        assert!(f.road[0].fever);
        // a save from before has a fever, and nobody counted
        let old = s.split('|').take(7).collect::<Vec<_>>().join("|");
        assert!(Economy::load(&old).unwrap().ill(0) > 0.0);
        // and when all is made well it is well
        e.troubles.clear();
        assert_eq!((e.ill(0), e.physic(0)), (0.0, 0.0));
    }

    #[test]
    fn draughts_given_to_the_sick_shorten_it() {
        for t in [0, KILN] {
            let mut e = Economy::new(0);
            e.begin((FEVER, t, t), 0);
            for _ in 0..5 {
                e.towns[t].store[POTIONS] = 0.0;
                e.day += 1;
                e.step();
            }
            let was = e.ill(t);
            assert!(e.nurse(t, 5) >= 0 && e.ill(t) < was);
            for _ in 0..40 {
                e.nurse(t, 5);
            }
            let on = e.troubles.iter().find(|x| x.key.1 == t).unwrap();
            assert_eq!(on.until, e.day + 1);
            e.day += 1;
            e.step();
            assert_eq!(e.ill(t), 0.0, "over by the next day");
        }
    }
}
