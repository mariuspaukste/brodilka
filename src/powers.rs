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
//! Every third day it is somebody's turn, and more often whoever has been
//! losing. What they do then is one of a few moves (`fates.rs`): she sends rice,
//! or her ships after the pirates, or pays what a town owes him, or lights her
//! lamps in one that is nobody's, or, when nothing else has helped, marches; he
//! buys debts, or arms the pirates, or buys up the bread, or has a lie put about
//! between two neighbours, or squeezes the towns he has. Either may offer the
//! other a truce; and neither forgets who has carried whose papers. How likely
//! each is comes from the decision server, if it was asked, or from how it
//! stands (`own`). Why they did it is kept (`why`), for people to talk about.
//!
//! All of it is a page of numbers, turned at dawn, and kept in the save. What
//! the player may do about it is in `game/thrones.rs`.
use crate::economy::*;
use crate::fates::{self, Odds, KINDS as FATES};
use crate::world::hash;

pub const NOBODY: u8 = 0;
pub const LOTUS: u8 = 1;
pub const COUNTED: u8 = 2;
// her moves, and his, as `fates::KINDS` has them
const RICE: usize = 0;
const SHIPS: usize = 1;
const PAY: usize = 2;
const LAMPS: usize = 3;
const HOST: usize = 4;
const THANK: usize = 5;
const BUY: usize = 0;
const LETTERS: usize = 1;
const CORNER: usize = 2;
const WHISPER: usize = 3;
const LEVY: usize = 4;
const PRICE: usize = 5;
const TRUCE: usize = 6;
const REST: usize = 7;
/// how long a truce lasts, and how long an offer of one lies on the table
const TRUCE_DAYS: i64 = 12;
const OFFER_DAYS: i64 = 8;
/// from here on they know the player by name, for good or ill
const KNOWN: f32 = 25.0;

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
    /// till what day they keep a truce; and who has offered one, and when
    pub truce: i64,
    pub offer: Option<(u8, i64)>,
    /// what each did last, and why, as people tell it
    pub last: [usize; 2],
    pub why: [String; 2],
    /// what the decision server has said each would do, and on what day
    pub plan: [Option<(i64, Odds)>; 2],
    /// the last day that has been foretold: it is not to be changed any more
    pub sworn: i64,
    /// a price put on the player's head, and a present sent (`game/teller.rs`)
    pub price: bool,
    pub thanks: bool,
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
            truce: 0,
            offer: None,
            last: [REST; 2],
            why: Default::default(),
            plan: [None; 2],
            sworn: 0,
            price: false,
            thanks: false,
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
        for side in [COUNTED, LOTUS] {
            if self.moves_on(self.day, side) {
                out.extend(self.act(side, e));
            }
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
    /// Is it their turn on that day? (Whoever has been losing works the harder.)
    pub fn moves_on(&self, day: i64, side: u8) -> bool {
        match (day.rem_euclid(6), side) {
            (0, COUNTED) | (3, LOTUS) => true,
            (1, COUNTED) => self.war > 25.0,
            (4, LOTUS) => self.war < -25.0,
            _ => false,
        }
    }
    /// The towns that are poor enough to be bought, the poorest first.
    fn poor(&self, e: &Economy) -> Vec<usize> {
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
        poor.into_iter().map(|p| p.1).collect()
    }
    /// The towns in trouble, and first those who are hungry.
    fn need(&self, e: &Economy) -> Vec<usize> {
        let mut need: Vec<(f32, usize)> = (0..TOWNS)
            .filter(|&t| there(t))
            .map(|t| {
                let on = (e.troubles.iter()).any(|x| x.key.1 == t && x.kind().help.is_some());
                let own =
                    [1.0, 0.4, if self.war > 12.0 { 0.9 } else { 0.0 }][self.sway[t] as usize];
                let bad = 3.0 * e.towns[t].short[GRAIN] + 1.0 - e.towns[t].people;
                ((on as i32 as f32 + bad) * own, t)
            })
            .filter(|p| p.0 > 0.3)
            .collect();
        need.sort_by(|a, b| b.0.total_cmp(&a.0));
        need.into_iter().map(|p| p.1).collect()
    }
    fn whose(&self, who: u8) -> Vec<usize> {
        (0..TOWNS)
            .filter(|&t| there(t) && self.sway[t] == who)
            .collect()
    }
    /// Two neighbours who might be made to hate each other.
    fn quarrel(&self, e: &Economy) -> Option<(usize, usize)> {
        let mut v: Vec<(usize, usize)> = vec![];
        for a in (0..TOWNS).filter(|&t| there(t) && self.sway[t] != COUNTED) {
            v.extend(
                (e.neighbours(a).into_iter())
                    .filter(|&b| a < b && e.feeling(a, b).abs() < 0.7)
                    .map(|b| (a, b)),
            );
        }
        self.pick(&v, 21)
    }
    /// The fullest granary that is not his.
    fn granary(&self, e: &Economy) -> Option<usize> {
        let fed = |t: usize| e.bread_days(t);
        (0..TOWNS)
            .filter(|&t| there(t) && self.sway[t] != COUNTED && fed(t) > 8.0)
            .max_by(|&a, &b| fed(a).total_cmp(&fed(b)))
    }
    fn offered(&self, by: u8) -> bool {
        (self.offer).is_some_and(|o| o.0 == by && self.day - o.1 <= OFFER_DAYS)
    }

    /// What either may do now.
    pub fn may(&self, side: u8, e: &Economy) -> Vec<usize> {
        let calm = self.day < self.truce;
        let mine = self.whose(COUNTED).len();
        let last = self.last[side as usize - 1];
        (0..=REST)
            .filter(|&m| match (side, m) {
                (_, REST) => true,
                (_, TRUCE) => !calm && !self.offered(side) && last != TRUCE,
                (LOTUS, RICE) => !self.need(e).is_empty(),
                (LOTUS, SHIPS) => self.sea > 30.0,
                (LOTUS, PAY) => mine > 0 && !calm,
                (LOTUS, LAMPS) => !self.whose(NOBODY).is_empty() && last != LAMPS,
                (LOTUS, HOST) => mine > 1 && !calm && self.war < 0.0 && last != HOST,
                (LOTUS, THANK) => self.stand > KNOWN && !self.thanks && last != THANK,
                // (he keeps a truce till it is worth his while not to)
                (COUNTED, BUY) => mine < 7 && !self.poor(e).is_empty(),
                (COUNTED, LETTERS) => !calm && self.sea < 75.0,
                (COUNTED, CORNER) => !calm && last != CORNER && self.granary(e).is_some(),
                (COUNTED, WHISPER) => !calm && last != WHISPER && self.quarrel(e).is_some(),
                (COUNTED, LEVY) => mine > 2 && last != LEVY,
                (COUNTED, PRICE) => self.stand > KNOWN && !self.price && last != PRICE,
                _ => false,
            })
            .collect()
    }
    /// How likely each is by how it stands.
    fn own(&self, side: u8, e: &Economy) -> Odds {
        let mut o = [0.0; fates::MOST];
        let losing = if side == LOTUS { -self.war } else { self.war } / 100.0;
        let sea = self.sea / 100.0;
        let tired = 0.25 + if self.war.abs() < 12.0 { 0.2 } else { 0.0 };
        let kept = self.day < self.truce;
        if side == LOTUS {
            o[RICE] = 5.0;
            o[SHIPS] = 0.4 + if sea > 0.58 { 6.0 } else { 1.2 * sea };
            o[PAY] = 0.5 + losing.max(0.0);
            o[LAMPS] = 0.6;
            o[HOST] = 1.5 * (losing - 0.2).max(0.0);
            o[THANK] = 0.8;
        } else {
            o[BUY] = if kept { 0.5 } else { 6.0 };
            o[LETTERS] = 1.6 * (1.0 - sea);
            o[CORNER] = 0.5;
            o[WHISPER] = 0.6;
            o[LEVY] = 0.15 * self.of(COUNTED) as f32;
            o[PRICE] = 0.8;
        }
        o[TRUCE] = tired * if self.offered(3 - side) { 12.0 } else { 0.6 } + losing.max(0.0) * 0.5;
        o[REST] = if kept { 1.0 } else { 0.2 };
        let _ = e;
        o
    }
    /// What is known of how it stands, for the server.
    pub fn facts(&self, side: u8, e: &Economy) -> Vec<String> {
        let list = |v: Vec<usize>| {
            let v: Vec<String> = v.into_iter().take(5).map(name).collect();
            if v.is_empty() {
                "none".into()
            } else {
                v.join(", ")
            }
        };
        let other = 3 - side;
        let mut v = vec![
            format!("The war between them: {}.", self.war_word()),
            format!("The Empress's towns: {}.", list(self.whose(LOTUS))),
            format!("The Emperor's towns: {}.", list(self.whose(COUNTED))),
            format!("The pirates are {}.", self.sea_word()),
            format!("Towns in trouble: {}.", list(self.need(e))),
            format!("Towns so poor that their debts can be bought: {}.", list(self.poor(e))),
            format!(
                "Last time they did this: {}.",
                FATES[side as usize].1[self.last[side as usize - 1]]
            ),
        ];
        if self.day < self.truce {
            v.push(format!("There is a truce, for {} days more.", self.truce - self.day));
        } else if self.offered(other) {
            v.push("The other side has offered a truce.".into());
        }
        if self.stand.abs() > KNOWN {
            v.push(format!(
                "The traveller has served {}.",
                if self.stand > 0.0 { "the Empress, and cost the Emperor money" } else { "the Emperor" }
            ));
        }
        v
    }
    /// One of them does something. What is told of it.
    fn act(&mut self, side: u8, e: &mut Economy) -> Option<String> {
        let k = side as usize - 1;
        let may = self.may(side, e);
        let told = (self.plan[k])
            .filter(|p| p.0 == self.day && may.iter().any(|&m| p.1[m] > 0.0))
            .map(|p| p.1);
        let odds = told.unwrap_or_else(|| self.own(side, e));
        let m = fates::draw(&may, &odds, self.lot(60 + side as i32))?;
        let broken = side == COUNTED && m == BUY && self.day < self.truce;
        let (told, why) = if side == LOTUS {
            self.sujavani(m, e)?
        } else {
            self.vanth(m, e)?
        };
        self.last[k] = m;
        // (the save has its own use for those)
        self.why[k] = why.replace(';', ",").replace('~', "-");
        if broken {
            self.truce = 0;
            return Some(format!("So much for the truce. {told}"));
        }
        (!told.is_empty()).then_some(told)
    }
    /// Either offers the other a truce, or takes the one that lies there.
    fn parley(&mut self, side: u8) -> (String, String) {
        let (him, her) = ("Emperor Vanth", "Empress Sujavani");
        let (me, you) = if side == LOTUS { (her, him) } else { (him, her) };
        if self.offered(3 - side) {
            self.offer = None;
            self.truce = self.day + TRUCE_DAYS;
            return (
                format!("There is a truce. {me} has signed what {you} sent, and has had two words in it changed."),
                "Both of them are tired. They would neither of them say so.".into(),
            );
        }
        self.offer = Some((side, self.day));
        (
            format!("{me} has sent {you} a letter. They say that it is about a truce; and that it lies on the table, unopened."),
            if side == LOTUS {
                "She has been counting graves, they say, and has come to a number that she did not like.".into()
            } else {
                "He wants time. Time is what he lends out; he knows what it is worth.".into()
            },
        )
    }
    /// The Emperor's move: what is told of it, and why he did it.
    fn vanth(&mut self, m: usize, e: &mut Economy) -> Option<(String, String)> {
        Some(match m {
            BUY => {
                let t = *self.poor(e).first()?;
                let was = std::mem::replace(&mut self.sway[t], COUNTED);
                // (all is paid, at once, and with a smile)
                let par = e.towns[t].gold / e.wealth(t);
                e.towns[t].gold = e.towns[t].gold.max(0.25 * par.abs());
                (
                    if was == LOTUS {
                        format!("The Emperor has bought up what {} owes. The lamps of the Lotus have been asked to leave.", name(t))
                    } else {
                        format!("Emperor Vanth has bought every debt of {}. He was very polite about it. There is a desk in the square now.", name(t))
                    },
                    format!("{} owed more than it had. He reads the lists of who owes what, in bed.", cap(&name(t))),
                )
            }
            LETTERS => {
                self.sea = (self.sea + 9.0).min(100.0);
                self.war -= 2.0;
                (
                    "The Emperor has given the pirates of Port Sorrow letters, with a seal on: they may now rob anybody who is not him.".into(),
                    if self.sea < 45.0 {
                        "The pirates were nearly done for, and he does not like to see a thing go to waste."
                    } else {
                        "There was no town poor enough to buy. So he is having some made."
                    }
                    .into(),
                )
            }
            CORNER => {
                let t = self.granary(e)?;
                let w = &mut e.towns[t];
                w.store[GRAIN] *= 0.45;
                w.gold *= 1.06;
                self.war -= 1.5;
                (
                    format!("The Emperor's men have bought up the bread in {}. They paid well. It is only that there is none now.", name(t)),
                    format!("{} had too much bread to need him.", cap(&name(t))),
                )
            }
            WHISPER => {
                let (a, b) = self.quarrel(e)?;
                e.warm(a, b, -0.3);
                self.war -= 1.0;
                (
                    format!("Somebody has told them in {} what they say about them in {}. Nobody in {} ever said it.", name(a), name(b), name(b)),
                    format!("Two towns that hate each other borrow money to do it with. Ask who told them, in {}, and what he paid with.", name(a)),
                )
            }
            LEVY => {
                let v = self.whose(COUNTED);
                for &t in &v {
                    let w = &mut e.towns[t];
                    w.gold -= 0.1 * w.gold.max(0.0);
                }
                self.war -= 3.0;
                let t = self.pick(&v, 22)?;
                if self.lot(23) < 0.35 {
                    self.sway[t] = NOBODY;
                    self.war += 3.0;
                    (
                        format!("The Emperor has asked his towns for a little more. In {} they have thrown the desk into the river; and then the tallyman; and then, since he could not swim, a rope.", name(t)),
                        "He had so many towns that he thought one could press on all of them at once.".into(),
                    )
                } else {
                    (
                        "The Emperor has asked all his towns for a little more. It is a very little; he has worked it out to the grain.".into(),
                        "It costs money, to be owed so much.".into(),
                    )
                }
            }
            PRICE => {
                self.price = true;
                (
                    "Emperor Vanth has had a paper nailed up. It has a sum on it, and a name; and the name is thine.".into(),
                    "He has added up what thou hast cost him. He has it under Losses, and he wants it under Closed.".into(),
                )
            }
            TRUCE => self.parley(COUNTED),
            _ => (String::new(), "He is waiting. Interest is paid on that, too.".into()),
        })
    }
    /// The Empress's.
    fn sujavani(&mut self, m: usize, e: &mut Economy) -> Option<(String, String)> {
        Some(match m {
            RICE => {
                let t = *self.need(e).first()?;
                let hungry = e.towns[t].short[GRAIN] > 0.05;
                let was = std::mem::replace(&mut self.sway[t], LOTUS);
                e.towns[t].store[GRAIN] += 24.0;
                let x = (e.troubles.iter())
                    .find(|x| x.key.1 == t && x.kind().help.is_some())
                    .map(|x| x.key);
                if let Some(x) = x {
                    e.end(x);
                }
                self.war += 2.0;
                (
                    match was {
                        COUNTED => format!("The Empress has paid what {} owed, and sent rice. The desk in the square has been made into a hen-house.", name(t)),
                        LOTUS => format!("White ships at {} again, with rice, and a man who knows about dykes.", name(t)),
                        _ => format!("Empress Sujavani has sent {} rice, and lamp oil, and somebody to ask what else was wanted.", name(t)),
                    },
                    if hungry {
                        format!("Somebody wrote to her that the children of {} were eating grass. She did not finish her dinner.", name(t))
                    } else {
                        format!("They were in trouble in {}. She has never been able to hear of it and sit still.", name(t))
                    },
                )
            }
            SHIPS => {
                self.sea = (self.sea - 16.0).max(4.0);
                let free = self.held / 3;
                self.held -= free;
                (
                    "The Empress's white ships are out after the pirates. There is a good deal of smoke in the south.".into(),
                    if free > 0 {
                        format!("There were {} people in the Locker, and she had the names of all of them.", self.held + free)
                    } else {
                        "The rice was not coming through. She does not mind about the silk.".into()
                    },
                )
            }
            PAY => {
                let t = self.pick(&self.whose(COUNTED), 24)?;
                self.sway[t] = NOBODY;
                self.war += 1.5;
                (
                    format!("The Empress has paid all that {} owed, to the last copper, and asked for a receipt. It is nobody's town now but its own.", name(t)),
                    "She has sold the peacocks. She says that they were loud.".into(),
                )
            }
            LAMPS => {
                let t = self.pick(&self.whose(NOBODY), 25)?;
                self.sway[t] = LOTUS;
                self.war += 1.0;
                let w = &mut e.towns[t];
                w.people = (w.people + 0.01).min(1.3);
                (
                    format!("There was a feast of lamps in {}. The Empress had sent the oil; and nobody asked anybody for anything.", name(t)),
                    format!("Nothing was the matter in {}. She says that that is the time to visit people.", name(t)),
                )
            }
            HOST => {
                let t = self.pick(&self.whose(COUNTED), 26)?;
                let more = self.of(LOTUS) as f32 - self.of(COUNTED) as f32;
                let won = self.lot(27) < (0.55 + 0.05 * more).clamp(0.25, 0.8);
                e.towns[t].people *= 0.97;
                if won {
                    self.sway[t] = NOBODY;
                    self.war += 6.0;
                } else {
                    self.war -= 4.0;
                }
                (
                    if won {
                        format!("The Empress's soldiers have marched into {}, and the tallymen have marched out of it. There are some who did neither, and lie in the field between.", name(t))
                    } else {
                        format!("The Empress's soldiers came before {}, and were sent home again. She was seen on the quay, helping to carry them.", name(t))
                    },
                    "She was losing, and it was the last thing that she had not tried. She has not been singing since.".into(),
                )
            }
            THANK => {
                self.thanks = true;
                (
                    "A white ship is looking for somebody who carried rice. It has a small parcel aboard, and a very large seal.".into(),
                    "She writes down who has helped her; and unlike him she does it so as not to forget to say thank you.".into(),
                )
            }
            TRUCE => self.parley(LOTUS),
            _ => (String::new(), "She is resting; or somebody has at last made her.".into()),
        })
    }
    /// What will be done next, and by whom, if nobody does anything about it
    /// (one passes through Hollowbrook who can tell: `game/moss.rs`).
    pub fn foresee(&self, e: &Economy) -> String {
        (self.ahead(e)).map_or(String::new(), |(when, s, _)| format!("({when}) {s}"))
    }
    /// The same, as an old woman by the road has it (`game/teller.rs`).
    pub fn foretell(&self, e: &Economy) -> String {
        (self.ahead(e)).map_or(String::new(), |(when, s, _)| {
            format!("I have seen what will be told {when}. {s}")
        })
    }
    /// What has been foretold is not to be changed any more, whatever anybody
    /// says about it afterwards.
    pub fn swear(&mut self, e: &Economy) {
        if let Some((_, _, day)) = self.ahead(e) {
            self.sworn = self.sworn.max(day);
        }
    }
    fn ahead(&self, e: &Economy) -> Option<(&'static str, String, i64)> {
        (1..=6).find_map(|n| {
            let mut p = self.clone();
            let mut w = e.clone();
            p.day = self.day + n;
            let told = [COUNTED, LOTUS]
                .into_iter()
                .find(|&s| p.moves_on(p.day, s))
                .and_then(|s| p.act(s, &mut w))?;
            let when = [
                "tomorrow",
                "the day after tomorrow",
                "in three days",
                "in four days",
                "in five days",
                "in six days",
            ][n as usize - 1];
            Some((when, told, p.day))
        })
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
            "{};{:.1};{:.1};{};{};{};{:.0};{};{}~{}~{}~{}~{}~{}~{};{};{}",
            self.day,
            self.sea,
            self.war,
            sway.join(","),
            self.held,
            hold.join(","),
            self.stand,
            self.paid,
            self.truce,
            self.offer.map_or(0, |o| o.0),
            self.offer.map_or(0, |o| o.1),
            self.last[0],
            self.last[1],
            self.price as u8,
            self.thanks as u8,
            self.why[0],
            self.why[1]
        )
    }
    pub fn load(s: &str) -> Option<Powers> {
        let v: Vec<&str> = s.split(';').collect();
        let [day, sea, war, sway, held, hold, stand, paid, ref more @ ..] = v[..] else {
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
        // (what they have been about; older saves have none of it)
        let n: Vec<i64> = (more.first().unwrap_or(&"").split('~'))
            .filter_map(|x| x.parse().ok())
            .collect();
        if let [truce, by, on, a, b, price, thanks] = n[..] {
            p.truce = truce;
            p.offer = [LOTUS, COUNTED]
                .into_iter()
                .find(|&s| s as i64 == by)
                .map(|s| (s, on));
            p.last = [a, b].map(|m| (m.max(0) as usize).min(REST));
            (p.price, p.thanks) = (price != 0, thanks != 0);
        }
        for k in 0..2 {
            p.why[k] = more.get(k + 1).unwrap_or(&"").to_string();
        }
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

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_does_all_they_may_and_the_servers_word_is_taken() {
        let mut seen = [[0; 8]; 2];
        let mut truces = 0;
        for seed in [3, 9, 27] {
            let mut e = Economy::new(0);
            e.seed = seed;
            let mut p = Powers::new(0);
            for day in 1..=360 * 6 {
                e.run_to(day);
                p.stand = if day % 200 < 60 { 40.0 } else { 0.0 };
                (p.price, p.thanks) = (false, false);
                let was = p.truce;
                p.run_to(day, &mut e);
                truces += (p.truce > was) as i32;
                for (k, s) in [LOTUS, COUNTED].into_iter().enumerate() {
                    if p.moves_on(day, s) {
                        seen[k][p.last[k]] += 1;
                        assert!(!p.why[k].is_empty() && !p.why[k].contains([';', '~']));
                    }
                }
            }
        }
        println!("{seen:?} truces {truces}");
        assert!(seen.iter().flatten().all(|&n| n > 0), "{seen:?}");
        assert!(truces > 3);
        // and what the server says is done, on its day
        let mut e = Economy::new(0);
        e.run_to(20);
        let mut p = Powers::new(20);
        let mut o = [0.0; fates::MOST];
        o[TRUCE] = 1.0;
        p.plan[0] = Some((21, o));
        p.run_to(21, &mut e);
        assert_eq!((p.last[0], p.offer), (TRUCE, Some((LOTUS, 21))));
        assert_eq!(Powers::load(&p.save()).unwrap().offer, p.offer);
        assert_eq!(Powers::load(&p.save()).unwrap().why, p.why);
        // (a save from before there was any of this)
        let old: Vec<String> = p.save().split(';').take(8).map(String::from).collect();
        assert!(Powers::load(&old.join(";")).is_some());
        o = [0.0; fates::MOST];
        o[TRUCE] = 1.0;
        p.plan[1] = Some((24, o));
        p.run_to(24, &mut e);
        assert!(p.truce > 24, "{:?}", p.last);
    }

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
