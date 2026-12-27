//! **The two thrones, and those who are nobody's**: what goes on between them
//! once a day, in numbers.
//!
//! **Sujavani**, Empress of the Lotus Throne, wins a town by being of use to it:
//! where there is trouble she sends rice, and a lamp, and somebody who can
//! mend a dyke. **Ozmar Vanth**, Emperor of the Counted, has never sent a
//! soldier anywhere. He buys what a town owes; and then it is his, and it is
//! all quite legal, and the gold goes out of it a little every day.
//!
//! Between them are the **pirates** of the Splinters (`world/isles.rs`). The
//! stronger they are, the more goes missing off the ships over the open sea
//! (`economy::SEAS`): it is not there when it should be, so it is dear, and
//! it is on the quay at Port Sorrow, where it is not. They come ashore, too:
//! a port that has been raided has empty stores, and people missing, and
//! those sit in the Locker until somebody pays or somebody comes.
//!
//! All of it is a page of numbers, turned at dawn, and kept in the save. What
//! the player may do about it is in `game/thrones.rs`.
use crate::economy::*;
use crate::world::hash;

pub const NOBODY: u8 = 0;
pub const LOTUS: u8 = 1;
pub const COUNTED: u8 = 2;
/// the towns with a harbour on the open sea
pub const PORTS: [usize; 6] = [PORT, VELA, KANAK, OSTIA, HRAFN, SKARV];
/// how many can sit in the Locker
pub const HELD_MOST: u32 = 40;
/// how much of anything lies on the quay at Port Sorrow at most
const HOLD_MOST: f32 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Powers {
    pub day: i64,
    /// how strong the pirates are, 0 to 100
    pub sea: f32,
    /// how it goes: -100 the Emperor has it all, 100 the Empress
    pub war: f32,
    /// whose each town is
    pub sway: [u8; TOWNS],
    /// how many are in the Locker
    pub held: u32,
    /// what lies on the quay at Port Sorrow, as the economy counts goods
    pub hold: Goods,
    /// how the player stands with them: with the Empress above 0, with the
    /// Emperor below it
    pub stand: f32,
    /// until what day the pirates let the player's own ships by
    pub paid: i64,
    pub seed: u32,
}

impl Powers {
    pub fn new(day: i64) -> Powers {
        Powers {
            day,
            sea: 38.0,
            war: 0.0,
            sway: [NOBODY; TOWNS],
            held: 6,
            hold: std::array::from_fn(|g| {
                if [SILK, TEA, PORCELAIN, SPICE, GLASS].contains(&g) {
                    4.0
                } else {
                    0.0
                }
            }),
            stand: 0.0,
            paid: 0,
            seed: 0,
        }
    }
    fn lot(&self, salt: i32) -> f32 {
        hash(self.day as i32, salt, self.seed ^ 0x5355_4a41)
    }
    fn pick<T: Copy>(&self, v: &[T], salt: i32) -> Option<T> {
        (!v.is_empty()).then(|| v[(self.lot(salt) * v.len() as f32) as usize % v.len()])
    }
    pub fn of(&self, who: u8) -> usize {
        (0..TOWNS)
            .filter(|&t| there(t) && self.sway[t] == who)
            .count()
    }
    /// How likely a ship over the open sea is to be stopped.
    pub fn risk(&self, day: i64) -> f32 {
        if day < self.paid {
            0.0
        } else {
            0.45 * self.sea / 100.0
        }
    }
    pub fn sea_word(&self) -> &'static str {
        match self.sea {
            v if v < 15.0 => "hiding",
            v if v < 40.0 => "about",
            v if v < 65.0 => "bold",
            _ => "lords of the sea",
        }
    }
    pub fn war_word(&self) -> &'static str {
        match self.war {
            v if v < -55.0 => "the Emperor's ink is nearly dry on it",
            v if v < -18.0 => "it goes the Emperor's way",
            v if v < 18.0 => "it hangs level",
            v if v < 55.0 => "it goes the Empress's way",
            _ => "it is nearly morning",
        }
    }

    /// Every day up to `day`: what is worth telling of the last of them.
    pub fn run_to(&mut self, day: i64, e: &mut Economy) -> Vec<String> {
        if day < self.day || day - self.day > 60 {
            self.day = day - 1;
        }
        let mut news = vec![];
        while self.day < day {
            self.day += 1;
            news = self.turn(e);
        }
        news
    }

    fn turn(&mut self, e: &mut Economy) -> Vec<String> {
        let mut out = vec![];
        self.seed = e.seed;
        // the sea: they thrive on what they take, and the white ships hunt them
        let hunted = 0.5 * self.of(LOTUS) as f32 + (self.war / 60.0).max(0.0);
        self.sea = (self.sea + 0.025 * (56.0 - self.sea) - 0.14 * hunted).clamp(4.0, 100.0);
        self.rob(e, &mut out);
        if self.lot(1) < 0.03 + 0.11 * self.sea / 100.0 {
            if let Some(t) = self.pick(&PORTS, 2) {
                out.extend(self.raid(t, e));
            }
        } else if self.lot(3) < 0.05 * self.sea / 100.0 {
            if let Some((a, b)) = self.pick(&SEAS, 4) {
                out.extend(e.begin((BLOCKADE, a, b), 4 + (self.lot(5) * 4.0) as i64));
            }
        }
        // ashore, each in turn; every third day somebody makes a move
        match self.day.rem_euclid(6) {
            0 => out.extend(self.vanth(e)),
            3 => out.extend(self.sujavani(e)),
            // (whoever has been losing works the harder)
            1 if self.war > 25.0 => out.extend(self.vanth(e)),
            4 if self.war < -25.0 => out.extend(self.sujavani(e)),
            _ => {}
        }
        // a town that has been helped stands on its own feet again, by and by;
        // and one that has been bought pays it off, if it does well
        for t in 0..TOWNS {
            let slip = [
                0.0,
                0.03,
                if there(t) && e.wealth(t) > 0.9 {
                    0.03
                } else {
                    0.012
                },
            ][self.sway[t] as usize];
            if self.lot(40 + t as i32) < slip {
                self.sway[t] = NOBODY;
            }
        }
        // what it is to be the one's, or the other's
        for t in (0..TOWNS).filter(|&t| there(t)) {
            let w = &mut e.towns[t];
            match self.sway[t] {
                COUNTED if w.gold > 0.0 => w.gold *= 0.975,
                LOTUS if w.short[GRAIN] > 0.0 => w.store[GRAIN] += 6.0,
                _ => {}
            }
        }
        let lean = self.of(LOTUS) as f32 - self.of(COUNTED) as f32;
        // (and there are tides in it)
        let tide = (self.day as f32 / 23.0 + (self.seed % 7) as f32).sin();
        self.war = (self.war * 0.985 + 0.3 * lean + 0.6 * tide).clamp(-100.0, 100.0);
        // nobody ever quite wins
        if self.war >= 88.0 {
            for s in &mut self.sway {
                if *s == COUNTED {
                    *s = NOBODY;
                }
            }
            self.war = 34.0;
            out.push("It is over, they say: the Emperor's tallymen have packed up their desks in every town, and gone home by night. He has only gone back for a fresh book.".into());
        } else if self.war <= -88.0 {
            for t in 0..TOWNS {
                if self.sway[t] == LOTUS {
                    self.sway[t] = NOBODY;
                }
            }
            self.war = -34.0;
            out.push("The Emperor has closed the year. The lamps of the Lotus are out in every town but her own. She is said to be trimming the wicks.".into());
        }
        // (one thing a day is news, and two are a noise)
        out.truncate(1);
        out
    }

    /// Off the ships that left the day before.
    fn rob(&mut self, e: &mut Economy, out: &mut Vec<String>) {
        let on = self.day - 1;
        let mut lost: Option<(f32, usize, usize, usize)> = None;
        let risk = self.risk(i64::MAX);
        for (k, l) in e.road.iter_mut().enumerate() {
            if l.sent != on
                || !over_sea(l.from, l.to)
                || hash(self.day as i32, 900 + k as i32, self.seed) > risk
            {
                continue;
            }
            let took = l.n * 0.75;
            l.n -= took;
            self.hold[l.good] = (self.hold[l.good] + took).min(HOLD_MOST);
            self.sea = (self.sea + 0.05 * took).min(100.0);
            if lost.is_none_or(|b| took > b.0) {
                lost = Some((took, l.good, l.from, l.to));
            }
        }
        // (what lies on the quay goes on, by and by, to where nobody asks)
        for g in &mut self.hold {
            *g *= 0.96;
        }
        if let Some((n, g, a, b)) = lost.filter(|l| l.0 > 1.0 && self.lot(6) < 0.4) {
            let _ = n;
            out.push(format!(
                "Pirates have stopped the ship from {} to {}. The {} was on it.",
                name(a),
                name(b),
                GOOD_NAMES[g]
            ));
        }
    }
    /// They come ashore at a port.
    pub fn raid(&mut self, t: usize, e: &mut Economy) -> Option<String> {
        if self.sway[t] == LOTUS && self.lot(7) < 0.6 {
            self.sea = (self.sea - 7.0).max(4.0);
            return Some(format!(
                "Black sails off {}; and white ones between. The Empress's ships have sent the pirates home with holes in them.",
                name(t)
            ));
        }
        let was = e.towns[t].store;
        let told = e.begin((RAIDED, t, t), 6 + (self.lot(8) * 4.0) as i64)?;
        for g in 0..GOODS {
            let took = (was[g] - e.towns[t].store[g]).max(0.0);
            self.hold[g] = (self.hold[g] + took * 0.5).min(HOLD_MOST);
        }
        // and people: some fled, and some were taken
        e.towns[t].people *= 0.95;
        self.held = (self.held + 3 + (self.lot(9) * 6.0) as u32).min(HELD_MOST);
        self.sea = (self.sea + 3.0).min(100.0);
        Some(told)
    }
    /// The Emperor buys a debt, or somebody who will be a nuisance.
    fn vanth(&mut self, e: &mut Economy) -> Option<String> {
        let mut poor: Vec<(f32, usize)> = (0..TOWNS)
            .filter(|&t| there(t) && self.sway[t] != COUNTED)
            .map(|t| {
                (
                    e.wealth(t) + if self.sway[t] == LOTUS { 0.35 } else { 0.0 },
                    t,
                )
            })
            .filter(|p| p.0 < 0.72)
            .collect();
        poor.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(&(_, t)) = poor.first().filter(|_| self.of(COUNTED) < 7) {
            let was = std::mem::replace(&mut self.sway[t], COUNTED);
            // (all is paid, at once, and with a smile)
            let par = e.towns[t].gold / e.wealth(t);
            e.towns[t].gold = e.towns[t].gold.max(0.25 * par.abs());
            return Some(if was == LOTUS {
                format!("The Emperor has bought up what {} owes. The lamps of the Lotus have been asked to leave.", name(t))
            } else {
                format!("Emperor Vanth has bought every debt of {}. He was very polite about it. There is a desk in the square now.", name(t))
            });
        }
        self.sea = (self.sea + 9.0).min(100.0);
        self.war -= 2.0;
        Some("The Emperor has given the pirates of Port Sorrow letters, with a seal on: they may now rob anybody who is not him.".into())
    }
    /// The Empress mends something; or sends her ships out.
    fn sujavani(&mut self, e: &mut Economy) -> Option<String> {
        // whoever is in trouble, and first those who are hungry
        let mut need: Vec<(f32, usize)> = (0..TOWNS)
            .filter(|&t| there(t))
            .map(|t| {
                let on = e
                    .troubles
                    .iter()
                    .any(|x| x.key.1 == t && x.kind().help.is_some())
                    as i32;
                let own =
                    [1.0, 0.4, if self.war > 12.0 { 0.9 } else { 0.0 }][self.sway[t] as usize];
                (
                    (on as f32 + 3.0 * e.towns[t].short[GRAIN] + 1.0 - e.towns[t].people) * own,
                    t,
                )
            })
            .filter(|p| p.0 > 0.3)
            .collect();
        need.sort_by(|a, b| b.0.total_cmp(&a.0));
        let strong = self.sea > 58.0 && self.lot(11) < 0.6;
        if let Some(&(_, t)) = need.first().filter(|_| !strong) {
            let was = std::mem::replace(&mut self.sway[t], LOTUS);
            e.towns[t].store[GRAIN] += 24.0;
            if let Some(x) = e
                .troubles
                .iter()
                .find(|x| x.key.1 == t && x.kind().help.is_some())
                .map(|x| x.key)
            {
                e.end(x);
            }
            self.war += 2.0;
            return Some(match was {
                COUNTED => format!("The Empress has paid what {} owed, and sent rice. The desk in the square has been made into a hen-house.", name(t)),
                LOTUS => format!("White ships at {} again, with rice, and a man who knows about dykes.", name(t)),
                _ => format!("Empress Sujavani has sent {} rice, and lamp oil, and somebody to ask what else was wanted.", name(t)),
            });
        }
        self.sea = (self.sea - 16.0).max(4.0);
        let free = self.held / 3;
        self.held -= free;
        Some("The Empress's white ships are out after the pirates. There is a good deal of smoke in the south.".into())
    }
    /// What will be done next, and by whom, if nobody does anything about it
    /// (one passes through Hollowbrook who can tell: `game/moss.rs`).
    pub fn foresee(&self, e: &Economy) -> String {
        for n in 1..=6 {
            let mut p = self.clone();
            let mut w = e.clone();
            p.day = self.day + n - 1;
            p.day += 1;
            let told = match p.day.rem_euclid(6) {
                0 => p.vanth(&mut w),
                3 => p.sujavani(&mut w),
                1 if p.war > 25.0 => p.vanth(&mut w),
                4 if p.war < -25.0 => p.sujavani(&mut w),
                _ => None,
            };
            if let Some(s) = told {
                let when = [
                    "",
                    "tomorrow",
                    "the day after tomorrow",
                    "in three days",
                    "in four days",
                    "in five days",
                    "in six days",
                ][n as usize];
                return format!("({when}) {s}");
            }
        }
        String::new()
    }

    pub fn save(&self) -> String {
        let sway: Vec<String> = (0..TOWNS)
            .filter(|&t| self.sway[t] != NOBODY)
            .map(|t| format!("{}={}", kept_as(t), self.sway[t]))
            .collect();
        let hold: Vec<String> = (0..GOODS)
            .filter(|&g| self.hold[g] > 0.05)
            .map(|g| format!("{g}={:.1}", self.hold[g]))
            .collect();
        format!(
            "{};{:.1};{:.1};{};{};{};{:.0};{}",
            self.day,
            self.sea,
            self.war,
            sway.join(","),
            self.held,
            hold.join(","),
            self.stand,
            self.paid
        )
    }
    pub fn load(s: &str) -> Option<Powers> {
        let v: Vec<&str> = s.split(';').collect();
        let [day, sea, war, sway, held, hold, stand, paid] = v[..] else {
            return None;
        };
        let f = |s: &str, lo: f32, hi: f32| {
            s.parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(lo, hi))
        };
        let mut p = Powers::new(day.parse().ok()?);
        p.sea = f(sea, 0.0, 100.0)?;
        p.war = f(war, -100.0, 100.0)?;
        p.held = held.parse::<u32>().ok()?.min(HELD_MOST);
        p.stand = f(stand, -100.0, 100.0)?;
        p.paid = paid.parse().ok()?;
        for x in sway.split(',') {
            let Some((t, w)) = x.split_once('=') else {
                continue;
            };
            if let (Some(t), Ok(w @ 0..=2)) = (
                t.parse().ok().map(kept_town).filter(|&t| t < TOWNS),
                w.parse::<u8>(),
            ) {
                p.sway[t] = w;
            }
        }
        p.hold = [0.0; GOODS];
        for x in hold.split(',') {
            let Some((g, n)) = x.split_once('=') else {
                continue;
            };
            if let (Ok(g), Some(n)) = (g.parse::<usize>(), f(n, 0.0, HOLD_MOST)) {
                if g < GOODS {
                    p.hold[g] = n;
                }
            }
        }
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neither_of_them_wins_and_nobody_starves_of_it() {
        for seed in [1, 77, 4242] {
            let mut e = Economy::new(0);
            e.seed = seed;
            let mut p = Powers::new(0);
            let (mut worst, mut both, mut raids) = (1.0f32, [0; 2], 0);
            let (mut lo, mut hi, mut sea) = (0.0f32, 0.0f32, (100.0f32, 0.0f32));
            let n = 360 * 12;
            for day in 1..=n {
                e.run_to(day);
                p.run_to(day, &mut e);
                for t in 0..FOUNDED {
                    worst = worst.min(e.towns[t].people);
                    assert!(e.towns[t].gold.is_finite());
                }
                both[0] += (p.of(LOTUS) > 0) as i32;
                both[1] += (p.of(COUNTED) > 0) as i32;
                raids += e
                    .troubles
                    .iter()
                    .any(|t| t.key.0 == RAIDED && t.start == day) as i32;
                (lo, hi) = (lo.min(p.war), hi.max(p.war));
                sea = (sea.0.min(p.sea), sea.1.max(p.sea));
            }
            println!("{seed}: worst {worst} days {both:?} raids {raids} war {lo}..{hi} sea {sea:?} now {:?}", p.sway);
            assert!(worst > 0.45, "{worst}");
            assert!(both.iter().all(|&d| d > n as i32 / 3), "{both:?}");
            assert!(raids > 60 && raids < n as i32 / 8, "{raids}");
            assert!(lo < -5.0 && hi > 5.0, "{lo} {hi}");
            assert!(sea.0 < 40.0 && sea.1 > 50.0, "{sea:?}");
        }
    }

    #[test]
    fn what_is_stolen_is_dear_there_and_lies_on_the_quay_here() {
        let run = |sea: f32| {
            let mut e = Economy::new(0);
            let mut p = Powers::new(0);
            p.hold = [0.0; GOODS];
            let (mut dear, mut hold) = (0.0, 0.0f32);
            for day in 1..=60 {
                p.sea = sea;
                p.day = day - 1;
                e.run_to(day);
                p.day = day;
                p.rob(&mut e, &mut vec![]);
                dear += e.towns[VELA].price[SILK];
                hold = hold.max(p.hold.iter().sum());
            }
            (dear / 60.0, hold)
        };
        let (calm, wild) = (run(0.0), run(100.0));
        println!("{calm:?} {wild:?}");
        assert!(calm.1 == 0.0 && wild.1 > 3.0);
        assert!(wild.0 > calm.0 * 1.04);
    }

    #[test]
    fn it_is_kept() {
        let mut e = Economy::new(0);
        let mut p = Powers::new(0);
        p.run_to(40, &mut e);
        p.sway[VILLAGE] = COUNTED;
        (p.stand, p.paid) = (-12.0, 50);
        let q = Powers::load(&p.save()).unwrap();
        assert_eq!(
            (q.sway, q.held, q.stand, q.paid, q.day),
            (p.sway, p.held, p.stand, p.paid, p.day)
        );
        assert!((q.sea - p.sea).abs() < 0.1 && (q.war - p.war).abs() < 0.1);
        assert!(Powers::load("rubbish").is_none());
        assert!(!p.foresee(&e).is_empty());
    }
}
