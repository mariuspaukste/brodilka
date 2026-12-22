//! The economy: towns that make goods out of goods, keep a real store of
//! them, and send one another what is dear there and cheap here. So far the
//! four cities of China (`world/china.rs`).
//!
//! One **production matrix** (`USES`) says what is used up in making a unit
//! of each good, and `WORK` how many days of work it takes. From what the
//! towns' people want (`d`) the guilds reckon all that must be made (`x`),
//! the goods used up on the way counted in: x = A x + d (Leontief's sum).
//!
//! Once each game day (`Economy::step`):
//!
//! 1. **want**: what each town's people, and the ships in port, ask for;
//! 2. **plan**: the matrix turns that, and what is wanting in the stores,
//!    into orders, shared out to the towns by what each can make;
//! 3. **make**: as far as hands, kilns and fields, and the inputs in store go;
//! 4. **consume**: what the people eat and use leaves the store, and where
//!    bread is short some of them leave, to come back when there is enough;
//! 5. **price**: toward the cost of the making times how scarce it is;
//! 6. **send**: goods go to where they fetch more than here and the freight.
//!
//! It is plain numbers, with nothing of chance in it, kept in the save. The
//! towns do not yet pay one another: who owes whom is not reckoned.

use crate::data::ItemDef;

pub const GOODS: usize = 7;
pub const TOWNS: usize = 4;
pub const GRAIN: usize = 0;
pub const SILK: usize = 1;
pub const TEA: usize = 2;
pub const TIMBER: usize = 3;
pub const PORCELAIN: usize = 4;
pub const IRON: usize = 5;
pub const CARTS: usize = 6;
type Goods = [f32; GOODS];

pub const GOOD_NAMES: [&str; GOODS] = [
    "grain",
    "silk",
    "tea",
    "clay & wood",
    "porcelain",
    "iron & tools",
    "boats & carts",
];
pub const TOWN_NAMES: [&str; TOWNS] = ["Chang'an", "Suzhou", "Jingdezhen", "Quanzhou"];

/// `USES[j][i]`: how much of good i is used up in making one of good j.
pub const USES: [Goods; GOODS] = [
    [0.10, 0.0, 0.0, 0.0, 0.0, 0.02, 0.02],
    [0.30, 0.0, 0.0, 0.10, 0.0, 0.03, 0.03],
    [0.15, 0.0, 0.0, 0.10, 0.0, 0.02, 0.04],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.06, 0.03],
    [0.10, 0.0, 0.0, 0.60, 0.0, 0.02, 0.05],
    [0.05, 0.0, 0.0, 0.50, 0.0, 0.10, 0.04],
    [0.0, 0.02, 0.0, 0.45, 0.0, 0.15, 0.02],
];
/// days of work in the making of one of each
pub const WORK: Goods = [0.50, 1.60, 0.70, 0.40, 1.10, 0.90, 1.00];

/// the most a town makes of each good in a day, its people all there
const CAP: [Goods; TOWNS] = [
    [52.0, 2.0, 0.0, 9.0, 0.0, 15.0, 3.0],
    [78.0, 14.0, 4.0, 7.0, 0.0, 2.0, 3.0],
    [14.0, 0.0, 14.0, 26.0, 14.0, 2.0, 1.0],
    [32.0, 0.0, 7.0, 7.0, 0.0, 4.0, 9.0],
];
/// what its people ask for in a day
const WANT: [Goods; TOWNS] = [
    [40.0, 4.0, 5.0, 2.0, 2.5, 2.4, 1.0],
    [27.0, 2.0, 3.5, 1.2, 1.5, 1.5, 0.8],
    [11.0, 0.6, 1.5, 0.8, 0.6, 0.8, 0.4],
    [22.0, 1.4, 2.5, 1.0, 1.0, 1.3, 0.8],
];
/// and the ships at Quanzhou, on an ordinary day
const SHIPS: Goods = [0.0, 2.0, 2.5, 0.0, 2.4, 0.0, 0.0];
/// days of work its people have in them
const HANDS: [f32; TOWNS] = [70.0, 78.0, 54.0, 44.0];
/// what a town is known for it makes cheaper; what it makes badly, dearer
const COST: [Goods; TOWNS] = [
    [1.05, 1.25, 1.30, 1.10, 1.30, 0.80, 1.05],
    [0.85, 0.75, 1.10, 1.15, 1.25, 1.20, 1.05],
    [1.20, 1.30, 0.80, 0.80, 0.70, 1.10, 1.10],
    [1.05, 1.25, 1.00, 1.10, 1.25, 1.15, 0.80],
];
/// the freight of one of anything between two towns, in days of work, and
/// the days it is on the way; by canal boat, camel or porter
const ROAD: [[(f32, u8); TOWNS]; TOWNS] = [
    [(0.0, 0), (0.12, 2), (0.10, 1), (0.16, 2)],
    [(0.12, 2), (0.0, 0), (0.12, 2), (0.10, 1)],
    [(0.10, 1), (0.12, 2), (0.0, 0), (0.12, 1)],
    [(0.16, 2), (0.10, 1), (0.12, 1), (0.0, 0)],
];
/// a town likes so many days' use of everything in its store
const STORE_DAYS: f32 = 8.0;
/// the least and the most scarcity does to a price
pub const LOW: f32 = 0.4;
pub const HIGH: f32 = 3.0;
/// A great fleet is in port at Quanzhou for some days of every so many, and
/// asks for so many times what the ships ordinarily do.
const FLEET_EVERY: i64 = 30;
const FLEET_DAYS: i64 = 6;
const FLEET_ASKS: f32 = 3.0;
/// days run before a world begins, for the stores and prices to settle
const SETTLE: i64 = 120;

#[derive(Clone, Debug, PartialEq)]
pub struct Town {
    pub store: Goods,
    /// what each fetches, 1 being the price in the shops' lists
    pub price: Goods,
    /// the last day's making, and the share of what was asked for that was
    /// not to be had
    pub made: Goods,
    pub short: Goods,
    /// how much of the town is there: 1 when none have left it
    pub people: f32,
}
/// Goods on the road: where from and to, the day they were sent, what, how
/// much, and the days left. All that goes one way on one day goes together:
/// a caravan or a boat one may meet (`game/cargo.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct Load {
    pub from: usize,
    pub sent: i64,
    pub to: usize,
    pub good: usize,
    pub n: f32,
    pub days: u8,
}
/// A caravan or boat: from, to, and the day it left.
pub type Way = (usize, usize, i64);
#[derive(Clone, Debug, PartialEq)]
pub struct Economy {
    /// the last game day reckoned
    pub day: i64,
    pub towns: [Town; TOWNS],
    pub road: Vec<Load>,
    /// the roads shut to a town (by flood, by war; from the console)
    pub shut: [bool; TOWNS],
}

/// All that must be made for `d` to be left over: x = A x + d, the using up
/// followed back until there is nothing left of it (each round is under a
/// third of the last).
pub fn gross(d: &Goods) -> Goods {
    let mut x = *d;
    let mut round = *d;
    for _ in 0..40 {
        let mut next = [0.0; GOODS];
        for j in 0..GOODS {
            for i in 0..GOODS {
                next[i] += USES[j][i] * round[j];
            }
        }
        for i in 0..GOODS {
            x[i] += next[i];
        }
        round = next;
    }
    x
}

/// Is a fleet in port on this day?
pub fn fleet(day: i64) -> bool {
    day.rem_euclid(FLEET_EVERY) >= FLEET_EVERY - FLEET_DAYS
}

impl Economy {
    pub fn new(day: i64) -> Economy {
        let towns = std::array::from_fn(|t| Town {
            store: std::array::from_fn(|g| STORE_DAYS * usual(t)[g]),
            price: COST[t],
            made: [0.0; GOODS],
            short: [0.0; GOODS],
            people: 1.0,
        });
        let mut e = Economy {
            day: day - SETTLE,
            towns,
            road: vec![],
            shut: [false; TOWNS],
        };
        e.run_to(day);
        e
    }

    /// Reckon every day up to `day`; what is worth telling of the last. (Far ahead,
    /// or gone back, the days between are passed over.)
    pub fn run_to(&mut self, day: i64) -> Vec<String> {
        if day < self.day || day - self.day > 400 {
            self.day = day;
        }
        let mut news = vec![];
        while self.day < day {
            self.day += 1;
            news = self.step();
        }
        news
    }

    /// Run `n` days ahead, and leave the calendar where it was.
    pub fn ahead(&mut self, n: i64) -> Vec<String> {
        let day = self.day;
        let mut out = vec![];
        for _ in 0..n {
            self.day += 1;
            out.extend(self.step());
        }
        self.day = day;
        out
    }

    /// What town `t` asks for today.
    fn wants(&self, t: usize) -> Goods {
        let ships = if t != 3 || self.shut[3] {
            0.0
        } else if fleet(self.day) {
            FLEET_ASKS
        } else {
            1.0
        };
        std::array::from_fn(|g| WANT[t][g] * self.towns[t].people + SHIPS[g] * ships)
    }

    /// One day.
    pub fn step(&mut self) -> Vec<String> {
        let was = self.towns.clone();
        // what was on the road comes in
        let shut = self.shut;
        let towns = &mut self.towns;
        self.road.retain_mut(|l| {
            if shut[l.to] {
                return true;
            }
            l.days = l.days.saturating_sub(1);
            if l.days == 0 {
                towns[l.to].store[l.good] += l.n;
            }
            l.days > 0
        });
        // 1. want
        let want: [Goods; TOWNS] = std::array::from_fn(|t| self.wants(t));
        // 2. plan: the wants of all, and a part of what the stores lack (or
        // less, of what they are too full of)
        let mut d = [0.0; GOODS];
        for (t, w) in want.iter().enumerate() {
            let u = usual(t);
            for g in 0..GOODS {
                let lack = STORE_DAYS * u[g] - self.towns[t].store[g];
                d[g] += w[g] + lack / 6.0;
            }
        }
        for l in &self.road {
            d[l.good] -= l.n / 6.0;
        }
        let x = gross(&d.map(|v| v.max(0.0)));
        // 3. make
        for t in 0..TOWNS {
            let mut go: Goods = std::array::from_fn(|g| {
                let all: f32 = (0..TOWNS).map(|k| self.most(k, g)).sum();
                let cap = self.most(t, g);
                if all <= 0.0 {
                    0.0
                } else {
                    (x[g] * cap / all).min(cap)
                }
            });
            // (with the bin near empty a town sows all it has, whatever the
            // others would like of it)
            if self.towns[t].store[GRAIN] < 3.0 * want[t][GRAIN] {
                go[GRAIN] = self.most(t, GRAIN);
            }
            // no more than there are hands for, the fields first
            let hands = HANDS[t] * self.towns[t].people;
            let fields = go[GRAIN] * WORK[GRAIN];
            let work: f32 = (1..GOODS).map(|g| go[g] * WORK[g]).sum();
            if fields + work > hands {
                let part = ((hands - fields) / work).max(0.0);
                for v in &mut go[1..] {
                    *v *= part;
                }
                go[GRAIN] = go[GRAIN].min(hands / WORK[GRAIN]);
            }
            // nor than there is in store to make it of; the people's own
            // bread for the day is not to be fed to silkworms
            let s = &mut self.towns[t];
            let have: Goods = std::array::from_fn(|i| {
                let kept = if i == GRAIN { want[t][GRAIN] } else { 0.0 };
                (s.store[i] - kept).max(0.0)
            });
            let need: Goods =
                std::array::from_fn(|i| (0..GOODS).map(|g| go[g] * USES[g][i]).sum::<f32>());
            let part: Goods = std::array::from_fn(|i| {
                if need[i] > have[i] {
                    have[i] / need[i]
                } else {
                    1.0
                }
            });
            for g in 0..GOODS {
                let k = (0..GOODS)
                    .filter(|&i| USES[g][i] > 0.0)
                    .map(|i| part[i])
                    .fold(1.0, f32::min);
                // (corn grows, if poorly, for worn hoes and borrowed seed)
                go[g] *= if g == GRAIN { k.max(0.6) } else { k };
            }
            for g in 0..GOODS {
                for i in 0..GOODS {
                    s.store[i] = (s.store[i] - go[g] * USES[g][i]).max(0.0);
                }
            }
            for g in 0..GOODS {
                s.store[g] += go[g];
            }
            s.made = go;
        }
        // 4. consume, and leave, or come back
        for (t, w) in want.iter().enumerate() {
            let s = &mut self.towns[t];
            for g in 0..GOODS {
                let got = s.store[g].min(w[g]);
                s.store[g] -= got;
                s.short[g] = if w[g] > 0.0 { 1.0 - got / w[g] } else { 0.0 };
            }
            let hungry = s.short[GRAIN];
            s.people = if hungry > 0.05 {
                (s.people - 0.03 * hungry).max(0.25)
            } else {
                (s.people + 0.004).min(1.0)
            };
        }
        // 5. price
        for t in 0..TOWNS {
            for g in 0..GOODS {
                let to = COST[t][g] * self.scarcity(t, g);
                self.towns[t].price[g] += (to - self.towns[t].price[g]) * 0.35;
            }
        }
        self.send();
        self.news(&was)
    }

    /// The most of good `g` that town `t` makes in a day, with the people
    /// that are there. (Fewer hands on the same fields: each brings in more.)
    fn most(&self, t: usize, g: usize) -> f32 {
        let p = self.towns[t].people;
        CAP[t][g] * if g == GRAIN { p.sqrt() } else { p }
    }

    /// How scarce good `g` is in town `t`: 1 with the store it likes.
    pub fn scarcity(&self, t: usize, g: usize) -> f32 {
        scarce(t, g, self.towns[t].store[g])
    }

    /// 6. send: from each town, of each good, to the towns it gains by, the
    /// best first.
    fn send(&mut self) {
        for from in 0..TOWNS {
            if self.shut[from] {
                continue;
            }
            for g in 0..GOODS {
                let here = self.towns[from].price[g];
                let mut best: Vec<(usize, f32)> = (0..TOWNS)
                    .filter(|&to| to != from && !self.shut[to])
                    .map(|to| {
                        let freight = ROAD[from][to].0 / WORK[g];
                        (to, self.towns[to].price[g] - here - freight)
                    })
                    .filter(|b| b.1 > 0.0)
                    .collect();
                best.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (to, gain) in best {
                    // what it can spare, and what is wanting there and not
                    // already on its way
                    let spare = self.towns[from].store[g] - 0.5 * STORE_DAYS * usual(from)[g];
                    let coming: f32 = (self.road.iter())
                        .filter(|l| l.to == to && l.good == g)
                        .map(|l| l.n)
                        .sum();
                    let lack = 1.2 * STORE_DAYS * usual(to)[g] - self.towns[to].store[g] - coming;
                    let n = (spare * 0.35).min(lack * (gain * 2.0).min(1.0));
                    if n > 0.05 {
                        self.towns[from].store[g] -= n;
                        self.road.push(Load {
                            from,
                            sent: self.day,
                            to,
                            good: g,
                            n,
                            days: ROAD[from][to].1,
                        });
                    }
                }
            }
        }
    }

    /// What people would be talking of.
    fn news(&self, was: &[Town; TOWNS]) -> Vec<String> {
        let mut out = vec![];
        for (t, name) in TOWN_NAMES.iter().enumerate() {
            let (a, b) = (&was[t], &self.towns[t]);
            for g in 0..GOODS {
                let (p, q) = (a.price[g] / COST[t][g], b.price[g] / COST[t][g]);
                if p < 1.7 && q >= 1.7 {
                    out.push(format!(
                        "There is little {} left in {name}, and it is dear.",
                        GOOD_NAMES[g]
                    ));
                } else if p > 0.62 && q <= 0.62 {
                    out.push(format!(
                        "There is more {} in {name} than anybody knows what to do with.",
                        GOOD_NAMES[g]
                    ));
                }
            }
            if a.people >= 0.85 && b.people < 0.85 {
                out.push(format!("There is no bread in {name}. People are leaving."));
            } else if a.people < 0.97 && b.people >= 0.97 {
                out.push(format!("The empty houses in {name} are lived in again."));
            }
        }
        if fleet(self.day) && !fleet(self.day - 1) {
            out.push("A great fleet has come into Quanzhou, and is buying.".into());
        }
        out
    }

    // ------------------------------------------------------ on the road

    /// The caravans and boats under way: from, to, and the day they left.
    pub fn convoys(&self) -> Vec<Way> {
        let mut v: Vec<Way> = (self.road.iter())
            .filter(|l| l.from != l.to && !self.shut[l.from] && !self.shut[l.to])
            .map(|l| (l.from, l.to, l.sent))
            .collect();
        v.sort();
        v.dedup();
        v
    }
    /// The days one is on the way.
    pub fn way_days(w: Way) -> u8 {
        ROAD[w.0][w.1].1
    }
    /// What one carries.
    pub fn cargo(&self, w: Way) -> [f32; GOODS] {
        let mut v = [0.0; GOODS];
        for l in self.road.iter().filter(|l| (l.from, l.to, l.sent) == w) {
            v[l.good] += l.n;
        }
        v
    }
    /// Take that part (0 to 1) of what one carries: what was taken, which
    /// now comes to no market.
    pub fn rob(&mut self, w: Way, part: f32) -> [f32; GOODS] {
        let mut v = [0.0; GOODS];
        for l in self.road.iter_mut() {
            if (l.from, l.to, l.sent) == w {
                v[l.good] += l.n * part;
                l.n *= 1.0 - part;
            }
        }
        self.road.retain(|l| l.n > 0.01);
        v
    }

    // --------------------------------------------------------- the shops

    /// What `n` of an item that is `size` of good `g` come to, times the
    /// price in the lists: each one bought makes the next a little dearer,
    /// and each one sold (`n` below 0) a little cheaper. The store is left
    /// as it was.
    pub fn quote(&self, t: usize, g: usize, size: f32, n: i32) -> f32 {
        let step = if n > 0 { -size } else { size };
        let (mut store, mut price) = (self.towns[t].store[g], self.towns[t].price[g]);
        let mut sum = 0.0;
        for _ in 0..n.abs() {
            let was = price;
            (store, price) = moved(t, g, store, price, step);
            sum += (was + price) / 2.0;
        }
        sum
    }
    /// How many of `size` there are to be had.
    pub fn left(&self, t: usize, g: usize, size: f32) -> u32 {
        (self.towns[t].store[g] / size) as u32
    }
    /// Put `n` of a good into a town's store (or take it out): the price it
    /// went at.
    pub fn trade(&mut self, t: usize, g: usize, n: f32) -> f32 {
        let p = self.towns[t].price[g];
        let (store, price) = moved(t, g, self.towns[t].store[g], p, n);
        self.towns[t].store[g] = store;
        self.towns[t].price[g] = price;
        (p + price) / 2.0
    }

    /// What is dear and what is cheap in a town, for its shopkeepers to say.
    pub fn talk(&self, t: usize) -> String {
        let p = &self.towns[t].price;
        let pick = |f: &dyn Fn(f32) -> bool| {
            let v: Vec<&str> = (0..GOODS)
                .filter(|&g| f(p[g]))
                .map(|g| GOOD_NAMES[g])
                .collect();
            v.join(", ")
        };
        let (dear, cheap) = (pick(&|v| v >= 1.22), pick(&|v| v <= 0.85));
        let mut s = format!("In {}", TOWN_NAMES[t]);
        match (dear.is_empty(), cheap.is_empty()) {
            (true, true) => s.push_str(" nothing is dear and nothing is cheap."),
            (false, true) => s.push_str(&format!(", dear: {dear}.")),
            (true, false) => s.push_str(&format!(", cheap: {cheap}.")),
            _ => s.push_str(&format!(", dear: {dear}; cheap: {cheap}.")),
        }
        if self.towns[t].people < 0.85 {
            s.push_str(" Half the street is gone for want of bread.");
        }
        s
    }

    /// The books, for the console.
    pub fn table(&self, only: Option<usize>) -> String {
        let mut s = format!(
            "day {}{}\n",
            self.day,
            if fleet(self.day) {
                " · a fleet is in at Quanzhou"
            } else {
                ""
            }
        );
        for t in (0..TOWNS).filter(|&t| only.is_none_or(|o| o == t)) {
            let w = &self.towns[t];
            s.push_str(&format!(
                "{} · people {:.0}%{}\n",
                TOWN_NAMES[t],
                w.people * 100.0,
                if self.shut[t] { " · roads shut" } else { "" }
            ));
            for g in 0..GOODS {
                s.push_str(&format!(
                    "  {}: price ×{:.2} · store {:.0} · made {:.1}{}\n",
                    GOOD_NAMES[g],
                    w.price[g],
                    w.store[g],
                    w.made[g],
                    if w.short[g] > 0.05 {
                        format!(" · short {:.0}%", w.short[g] * 100.0)
                    } else {
                        String::new()
                    }
                ));
            }
        }
        s.push_str(&format!("{} loads on the road", self.road.len()));
        s
    }

    // --------------------------------------------------------- the save

    pub fn save(&self) -> String {
        let row = |v: &Goods| v.map(|x| format!("{x:.2}")).join(",");
        let towns: Vec<String> = (self.towns.iter())
            .map(|t| {
                format!(
                    "{}/{}/{}/{}/{:.4}",
                    row(&t.store),
                    row(&t.price),
                    row(&t.made),
                    row(&t.short),
                    t.people
                )
            })
            .collect();
        let road: Vec<String> = (self.road.iter())
            .map(|l| {
                let Load {
                    from,
                    sent,
                    to,
                    good,
                    n,
                    days,
                } = l;
                format!("{to},{good},{n:.2},{days},{from},{sent}")
            })
            .collect();
        let shut: String = self
            .shut
            .map(|b| if b { '1' } else { '0' })
            .iter()
            .collect();
        format!("{}|{}|{}|{shut}", self.day, towns.join(";"), road.join(";"))
    }
    pub fn load(s: &str) -> Option<Economy> {
        let mut p = s.split('|');
        let day = p.next()?.parse().ok()?;
        let row = |s: &str, lo: f32, hi: f32| -> Option<Goods> {
            let v: Vec<f32> = s
                .split(',')
                .map(|x| x.parse::<f32>().ok().filter(|x| x.is_finite()))
                .map(|x| x.map(|x| x.clamp(lo, hi)))
                .collect::<Option<_>>()?;
            v.try_into().ok()
        };
        let towns: Vec<Town> = (p.next()?.split(';'))
            .map(|t| {
                let mut f = t.split('/');
                Some(Town {
                    store: row(f.next()?, 0.0, 1e6)?,
                    price: row(f.next()?, 0.05, 10.0)?,
                    made: row(f.next()?, 0.0, 1e6)?,
                    short: row(f.next()?, 0.0, 1.0)?,
                    people: f.next()?.parse::<f32>().ok()?.clamp(0.25, 1.0),
                })
            })
            .collect::<Option<_>>()?;
        let road = (p.next()?.split(';'))
            .filter(|l| !l.is_empty())
            .map(|l| {
                let v: Vec<f64> = l.split(',').filter_map(|x| x.parse().ok()).collect();
                // (the first saves did not say where from: such goods come
                // in, but are not met with on the way)
                let (to, good, n, days, from, sent) = match v[..] {
                    [to, good, n, days] => (to, good, n, days, to, 0.0),
                    [to, good, n, days, from, sent] => (to, good, n, days, from, sent),
                    _ => return None,
                };
                Some(Load {
                    from: (from as usize).min(TOWNS - 1),
                    sent: sent as i64,
                    to: to as usize,
                    good: good as usize,
                    n: n.clamp(0.0, 1e6) as f32,
                    days: days as u8,
                })
                .filter(|l| l.to < TOWNS && l.good < GOODS)
            })
            .collect::<Option<_>>()?;
        let mut shut = [false; TOWNS];
        for (b, c) in shut.iter_mut().zip(p.next().unwrap_or("").chars()) {
            *b = c == '1';
        }
        Some(Economy {
            day,
            towns: towns.try_into().ok()?,
            road,
            shut,
        })
    }
}

/// What goes through town `t` on an ordinary day: its people's wants, the
/// ships', what goes into its own making, and a part of what it makes to
/// send away.
fn usual(t: usize) -> Goods {
    std::array::from_fn(|i| {
        let into: f32 = (0..GOODS).map(|g| 0.65 * CAP[t][g] * USES[g][i]).sum();
        let ships = if t == 3 { SHIPS[i] } else { 0.0 };
        WANT[t][i] + ships + into + 0.3 * CAP[t][i]
    })
}

fn scarce(t: usize, g: usize, store: f32) -> f32 {
    let like = STORE_DAYS * usual(t)[g];
    (like / store.max(0.01)).sqrt().clamp(LOW, HIGH)
}
/// The store and the price once `n` is put in (or taken out): the price
/// follows at once, by as much as the scarcity changed.
fn moved(t: usize, g: usize, store: f32, price: f32, n: f32) -> (f32, f32) {
    let to = (store + n).max(0.0);
    (to, price * scarce(t, g, to) / scarce(t, g, store))
}

/// Which good a thing in the shops is, and how much of one: `None` for what
/// the towns do not reckon with. Magic is not made of clay and iron, and
/// neither is anything of silver or mythril.
pub fn good_of(d: &ItemDef) -> Option<(usize, f32)> {
    let g = match d.id {
        "bread" | "mooncake" | "ale" => GRAIN,
        "silk" => SILK,
        "tea" | "rosetea" => TEA,
        "porcelain" => PORCELAIN,
        "logs" => TIMBER,
        "boat" => CARTS,
        "ingot" | "dagger" | "katana" | "broadsword" | "longsword" | "hatchet" | "mace"
        | "warhammer" | "pickaxe" | "ringmail" | "chainmail" | "platemail" | "buckler"
        | "heater" | "smithhammer" | "saw" | "scissors" | "lockpick" => IRON,
        f if f.starts_with("f_") => TIMBER,
        _ => return None,
    };
    // (a day's work is a hundred gold)
    let mut one = [0.0; GOODS];
    one[g] = 1.0;
    let x = gross(&one);
    let days: f32 = (0..GOODS).map(|i| x[i] * WORK[i]).sum();
    Some((g, d.price as f32 / (100.0 * days)))
}

/// What such a cargo is worth, in gold, at the cost of making it.
pub fn worth(v: &[f32; GOODS]) -> f32 {
    let x = gross(v);
    (0..GOODS).map(|i| x[i] * WORK[i]).sum::<f32>() * 100.0
}

/// What a provisioner in the four cities has besides the usual.
pub const TRADE_WARES: [&str; 4] = ["bread", "tea", "silk", "porcelain"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_gives_what_the_plan_worked_through() {
        let d = [100.0, 10.0, 15.0, 5.0, 8.0, 6.0, 3.0];
        let x = gross(&d);
        for (a, b) in x.iter().zip([118.6, 10.2, 15.0, 22.4, 8.0, 13.0, 8.0]) {
            assert!((a - b).abs() < 0.06, "{x:?}");
        }
        // what is made, less what is used up in the making, is what was
        // wanted
        for i in 0..GOODS {
            let used: f32 = (0..GOODS).map(|j| USES[j][i] * x[j]).sum();
            assert!((x[i] - used - d[i]).abs() < 1e-3);
        }
        // three times the porcelain wants half as much clay and wood again
        let mut more = d;
        more[PORCELAIN] *= 3.0;
        assert!((gross(&more)[TIMBER] / x[TIMBER] - 1.48).abs() < 0.01);
    }

    #[test]
    fn a_hundred_years_go_by_and_nobody_starves() {
        let mut e = Economy::new(0);
        let mut sum = [[0.0f64; GOODS]; TOWNS];
        let mut short = [[0.0f64; GOODS]; TOWNS];
        let n = 36_500;
        for _ in 0..n {
            e.day += 1;
            e.step();
            for t in 0..TOWNS {
                let w = &e.towns[t];
                assert!(w.people > 0.99, "day {}: {}", e.day, e.table(None));
                for g in 0..GOODS {
                    let k = w.price[g] / COST[t][g];
                    assert!((0.39..=3.01).contains(&k), "{}", e.table(None));
                    assert!(w.store[g].is_finite() && w.store[g] >= 0.0);
                    sum[t][g] += w.price[g] as f64;
                    short[t][g] += w.short[g] as f64;
                }
            }
            assert!(e.road.len() < 120);
        }
        for t in 0..TOWNS {
            for g in 0..GOODS {
                let (p, s) = (sum[t][g] / n as f64, short[t][g] / n as f64);
                assert!(
                    (0.45..2.2).contains(&p),
                    "{t} {g}: ×{p:.2}\n{}",
                    e.table(None)
                );
                assert!(s < 0.05, "{t} {g}: short {s:.2}\n{}", e.table(None));
            }
        }
        // each is cheapest where it is known for it
        for (g, t) in [(SILK, 1), (TEA, 2), (PORCELAIN, 2), (IRON, 0), (CARTS, 3)] {
            for o in (0..TOWNS).filter(|&o| o != t) {
                assert!(sum[t][g] < sum[o][g], "{}", GOOD_NAMES[g]);
            }
        }
    }

    #[test]
    fn a_fleet_in_port_makes_porcelain_dear() {
        let mut e = Economy::new(0);
        let at = |e: &mut Economy, f: bool| {
            // the last day of the fleet's stay, or of the time between
            loop {
                e.day += 1;
                e.step();
                if fleet(e.day) == f && fleet(e.day + 1) != f {
                    return e.towns[3].price[PORCELAIN];
                }
            }
        };
        let calm = at(&mut e, false);
        let busy = at(&mut e, true);
        assert!(busy > calm * 1.1, "{calm} {busy}");
        let after = at(&mut e, false);
        assert!(after < busy, "{busy} {after}");
    }

    #[test]
    fn a_town_cut_off_goes_hungry_and_comes_back() {
        let mut e = Economy::new(0);
        e.shut[2] = true;
        let mut said = vec![];
        for _ in 0..120 {
            e.day += 1;
            said.extend(e.step());
        }
        assert!(e.towns[2].people < 0.95, "{}", e.table(None));
        // (it shrinks to what its own fields feed, and does not die)
        assert!(e.towns[2].people > 0.4, "{}", e.table(None));
        assert!(said.iter().any(|s| s.contains("Jingdezhen")), "{said:?}");
        // the others feel it in the price of a bowl
        assert!(e.towns[0].price[PORCELAIN] > 2.0, "{}", e.table(None));
        e.shut[2] = false;
        for _ in 0..400 {
            e.day += 1;
            e.step();
        }
        assert!(e.towns[2].people > 0.99, "{}", e.table(None));
        assert!(e.towns[0].price[PORCELAIN] < 2.0, "{}", e.table(None));
    }

    #[test]
    fn buying_makes_dear_and_there_is_no_money_in_going_round_in_a_ring() {
        let e0 = Economy::new(0);
        let mut e = e0.clone();
        let one = e.quote(1, SILK, 0.5, 1);
        let ten = e.quote(1, SILK, 0.5, 10);
        assert!(ten > one * 10.0);
        assert_eq!(e, e0, "asking changes nothing");
        let paid: f32 = (0..60).map(|_| e.trade(1, SILK, -0.5)).sum();
        assert!(e.towns[1].price[SILK] > e0.towns[1].price[SILK] * 1.1);
        let got: f32 = (0..60).map(|_| e.trade(1, SILK, 0.5)).sum();
        assert!(got <= paid * 1.001, "{paid} {got}");
    }

    #[test]
    fn robbers_on_the_roads_do_not_ruin_the_towns() {
        let mut e = Economy::new(0);
        let mut r = crate::rng::Rng::new(5);
        for _ in 0..3600 {
            e.day += 1;
            e.step();
            for w in e.convoys() {
                if w.2 == e.day && r.f() < 0.15 {
                    let v = e.cargo(w);
                    assert!(worth(&v) > 0.0);
                    assert_eq!(e.rob(w, 1.0), v);
                    assert_eq!(e.cargo(w), [0.0; GOODS]);
                }
            }
            assert!(e.towns.iter().all(|t| t.people > 0.9), "{}", e.table(None));
        }
    }

    #[test]
    fn it_is_kept_and_taken_up_again() {
        let mut e = Economy::new(500);
        e.shut[1] = true;
        e.step();
        let s = e.save();
        let f = Economy::load(&s).expect("read back");
        assert_eq!(f.save(), s);
        assert_eq!((f.day, f.shut, f.road.len()), (e.day, e.shut, e.road.len()));
        for bad in ["", "x", "5|1,2|", &s[..s.len() / 2], &s.replace(".", "x")] {
            assert!(Economy::load(bad).is_none(), "{bad}");
        }
    }
}
