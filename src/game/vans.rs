//! The player's own **caravans**: wagons in the North, a string of camels in
//! China, an elephant, camels or an ox-cart in the warm lands, room in a
//! ship's hold from Quanzhou to Velaquara and from Ostia to Kanakpur.
//!
//! Any provisioner of a town that trades (`economy.rs`) sells one. It is
//! loaded where it stands, with what the player carries or straight from the
//! town's store, and sent to a neighbouring town. There the carter sells it
//! all at the day's price, each piece fetching a little less than the last,
//! puts the gold in the player's bank, and comes home.
//!
//! It goes the same road, at the same pace and among the same wolves and
//! bandits as anybody's (`game/cargo.rs`), whether or not the player is by.
//! Unlike the towns' own it is never safe because nobody is looking. A
//! hired guard makes a loss much less likely; riding beside it, less yet.
//! What is lost is the load: the carter always comes home.
use super::*;
use crate::economy::{self, by_water, good_of, name, region_of, KINDS};
use crate::sim::DAY;

/// how many one may have, what one costs, and what it holds, in units of
/// the economy's goods (a vase is over half of one, a loaf a twentieth)
pub const MOST: usize = 3;
pub const PRICE: i64 = 500;
pub const ROOM: f32 = 8.0;
/// what is traded by the load, and the share of a town's own price that it
/// brings in there, and is had for by the load (`Game::load_cost`)
pub(super) const BULK: [&str; 28] = [
    "bread",
    "tea",
    "silk",
    "porcelain",
    "goblet",
    "salt",
    "wool",
    "cloth",
    "ingot",
    "logs",
    "pepper",
    "cotton",
    "frankincense",
    "oliveoil",
    "amphora",
    "emberspice",
    "furs",
    "amber",
    "golddust",
    "moonpetal",
    "starglass",
    "mythril",
    "moonsilver",
    "dwarfclock",
    "whaleoil",
    "redpot",
    "herbs",
    "healpotion",
];
const SHARE: f32 = 0.95;
/// the carter's wage for a journey, and a guard's
pub const WAGE: i64 = 15;
pub const GUARD: i64 = 40;
/// how likely an attack nobody helps with is to take the load
const LOST: f32 = 0.5;
const LOST_GUARDED: f32 = 0.12;

#[derive(Clone, Debug, PartialEq)]
pub struct Trip {
    pub to: usize,
    /// on its way home, with nothing aboard
    pub back: bool,
    /// when it set out, and how many seconds it takes
    pub start: f32,
    pub dur: f32,
    /// how far along somebody lies in wait, 0 to 1
    pub risk: Option<f32>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Van {
    pub id: u32,
    /// where it stands, or comes home to
    pub town: usize,
    /// where it is to be sent
    pub to: usize,
    pub guard: bool,
    /// items, and how many of each
    pub load: Vec<(usize, u32)>,
    pub trip: Option<Trip>,
    /// what it brought in the last time
    pub last: i64,
}

fn size(ix: usize) -> f32 {
    good_of(&ITEMS[ix]).map_or(f32::MAX, |g| g.1)
}
/// "10 porcelain vases and 4 bricks of tea".
pub(super) fn listed(load: &[(usize, u32)]) -> String {
    let v: Vec<String> = (load.iter())
        .map(|&(ix, n)| Item::new(ix, n).label())
        .collect();
    match v.split_last() {
        None => "nothing".into(),
        Some((l, [])) => l.clone(),
        Some((l, rest)) => format!("{} and {l}", rest.join(", ")),
    }
}
/// The towns one may send to from town `t`.
pub fn ways_from(t: usize) -> Vec<usize> {
    (0..economy::TOWNS)
        .filter(|&o| o != t && economy::there(o) && economy::Economy::way_days((t, o, 0)) > 0)
        .collect()
}

impl Van {
    pub fn used(&self) -> f32 {
        self.load.iter().map(|&(ix, n)| size(ix) * n as f32).sum()
    }
    /// What it holds: a wagon, or (it has no number) a mammoth's back.
    pub fn room(&self) -> f32 {
        if self.id == 0 {
            mammoth::BACK
        } else {
            ROOM
        }
    }
    /// How many more of an item it takes.
    pub fn takes(&self, ix: usize) -> u32 {
        ((self.room() - self.used()).max(0.0) / size(ix) + 1e-3) as u32
    }
    fn put(&mut self, ix: usize, n: u32) {
        match self.load.iter_mut().find(|l| l.0 == ix) {
            Some(l) => l.1 += n,
            None => self.load.push((ix, n)),
        }
    }
    /// What it carries, as the economy counts goods.
    pub fn goods(&self) -> [f32; economy::GOODS] {
        let mut v = [0.0; economy::GOODS];
        for &(ix, n) in &self.load {
            if let Some((g, s)) = good_of(&ITEMS[ix]) {
                v[g] += s * n as f32;
            }
        }
        v
    }
    /// From where to where it is going.
    pub fn leg(&self) -> Option<(usize, usize)> {
        let t = self.trip.as_ref()?;
        Some(if t.back {
            (t.to, self.town)
        } else {
            (self.town, t.to)
        })
    }

    pub fn save(&self) -> String {
        let load: Vec<String> = (self.load.iter())
            .map(|&(ix, n)| format!("{}:{n}", ITEMS[ix].id))
            .collect();
        let trip = self.trip.as_ref().map_or(String::new(), |t| {
            format!(
                "{},{},{:.0},{:.0},{}",
                economy::kept_as(t.to),
                t.back as u8,
                t.start,
                t.dur,
                t.risk.map_or(String::new(), |r| format!("{r:.3}"))
            )
        });
        format!(
            "{};{};{};{};{};{};{trip}",
            self.id,
            economy::kept_as(self.town),
            economy::kept_as(self.to),
            self.guard as u8,
            self.last,
            load.join(",")
        )
    }
    pub fn load_line(s: &str) -> Option<Van> {
        let v: Vec<&str> = s.split(';').collect();
        let [id, town, to, guard, last, load, trip] = v[..] else {
            return None;
        };
        let town_of = |s: &str| {
            (s.parse().ok().map(economy::kept_town)).filter(|&t: &usize| economy::there(t))
        };
        let load = (load.split(','))
            .filter_map(|l| {
                let (id, n) = l.split_once(':')?;
                let ix = ITEMS.iter().position(|d| d.id == id)?;
                good_of(&ITEMS[ix])?;
                Some((
                    ix,
                    n.parse().ok().filter(|&n: &u32| (1..1000).contains(&n))?,
                ))
            })
            .collect();
        let t: Vec<&str> = trip.split(',').collect();
        let trip = match t[..] {
            [to, back, start, dur, risk] => Some(Trip {
                to: town_of(to)?,
                back: back == "1",
                start: start.parse().ok()?,
                dur: (dur.parse::<f32>().ok()?).clamp(1.0, DAY * 10.0),
                risk: risk.parse().ok(),
            }),
            _ => None,
        };
        Some(Van {
            id: id.parse().ok()?,
            town: town_of(town)?,
            to: town_of(to)?,
            guard: guard == "1",
            load,
            trip,
            last: last.parse().unwrap_or(0),
        })
    }
}

impl Game {
    pub fn van(&self, id: u32) -> Option<&Van> {
        self.pl.vans.iter().find(|v| v.id == id)
    }
    /// The one standing in a town, to be loaded there.
    pub fn van_at(&self, town: usize) -> Option<&Van> {
        (self.pl.vans.iter()).find(|v| v.town == town && v.trip.is_none())
    }
    fn van_ix(&self, id: u32) -> Option<usize> {
        self.pl.vans.iter().position(|v| v.id == id)
    }

    /// The day's price of one of an item in a town, times nothing: what a
    /// shop there asks.
    pub fn asked_in(&self, town: usize, ix: usize) -> Option<i64> {
        let d = &ITEMS[ix];
        let (g, s) = good_of(d).filter(|g| economy::deals(town, g.0))?;
        let p = d.price as f32 * self.sim.economy.quote(town, g, s, 1);
        Some((p.ceil() as i64).max(1))
    }
    /// What `n` of an item fetch in a town, sold one after the other.
    pub fn fetches_in(&self, town: usize, ix: usize, n: u32) -> i64 {
        let d = &ITEMS[ix];
        let Some((g, s)) = good_of(d).filter(|g| economy::deals(town, g.0)) else {
            return 0;
        };
        // (a carter with a load finds the better buyers)
        let one = d.price as f32 * if BULK.contains(&d.id) { SHARE } else { 0.5 };
        (one * self.sim.economy.quote(town, g, s, -(n as i32))) as i64
    }
    /// And a whole load.
    pub fn load_fetches(&self, town: usize, load: &[(usize, u32)]) -> i64 {
        // (two kinds of the one good spoil each other's price: near enough)
        load.iter()
            .map(|&(ix, n)| self.fetches_in(town, ix, n))
            .sum()
    }

    /// What so many cost by the load, straight from the store.
    pub fn load_cost(&self, d: &ItemDef, n: u32) -> i64 {
        let all = self.buy_cost(d, n) as f32;
        let share = if BULK.contains(&d.id) { SHARE } else { 1.0 };
        ((all * share).ceil() as i64).max(1)
    }
    /// What may be loaded straight from a town's store.
    pub fn van_wares(&self, town: usize) -> Vec<&'static str> {
        let mut v = self.sim.economy.wares(town);
        // (iron and wood too, where they are made)
        for (id, g) in [("ingot", economy::IRON), ("logs", economy::TIMBER)] {
            if economy::makes(town, g) {
                v.push(id);
            }
        }
        v
    }

    /// What the window's buttons ask for. The player is before a provisioner
    /// of `town` (`ui.rs` sees to that).
    pub(crate) fn van_cmd(&mut self, town: usize, op: &str, a: &str, n: i64) {
        self.touch_ui();
        if op == "new" {
            if self.pl.vans.len() >= MOST {
                self.msg("Three are as many as one trader can keep count of.", C_WARN);
            } else if self.pl.gold < PRICE {
                self.msg("Thou canst not afford that.", C_WARN);
            } else {
                self.pl.gold -= PRICE;
                self.sfx_me(sfx::S_COIN);
                let id = self.pl.vans.iter().map(|v| v.id + 1).max().unwrap_or(1);
                self.pl.vans.push(Van {
                    id,
                    town,
                    to: ways_from(town)[0],
                    guard: false,
                    load: vec![],
                    trip: None,
                    last: 0,
                });
                self.msg(
                    "Beasts, harness and a carter who can count: they are thine. Load them, and send them off.",
                    C_GOLD,
                );
            }
            return;
        }
        let Some(k) = (self.pl.vans.iter()).position(|v| v.town == town && v.trip.is_none()) else {
            return;
        };
        let n = n.clamp(1, 999) as u32;
        match op {
            "to" => {
                let to = a.parse().unwrap_or(usize::MAX);
                if ways_from(town).contains(&to) {
                    self.pl.vans[k].to = to;
                }
            }
            "guard" => self.pl.vans[k].guard = !self.pl.vans[k].guard,
            "send" => self.van_send(k),
            _ => {
                let mut v = self.pl.vans[k].clone();
                self.cart(&mut v, town, op, a, n);
                self.pl.vans[k] = v;
            }
        }
    }

    /// Something is put into a wagon, or taken out of it.
    pub(super) fn cart(&mut self, v: &mut Van, town: usize, op: &str, a: &str, n: u32) {
        match op {
            // straight from the town's store
            "buy" => {
                let Some(ix) = ITEMS.iter().position(|d| d.id == a) else {
                    return;
                };
                let d = &ITEMS[ix];
                let Some((t, g, s)) = self.market_of(d).filter(|m| m.0 == town) else {
                    return;
                };
                let mut n = n.min(v.takes(ix)).min(self.sim.economy.left(t, g, s));
                // ("fill it" means as far as the purse goes)
                while n > 1 && self.load_cost(d, n) > self.pl.gold {
                    n -= (n / 20).max(1);
                }
                if n == 0 {
                    self.msg("There is no room for more, or none to be had.", C_WARN);
                    return;
                }
                let cost = self.load_cost(d, n);
                if self.pl.gold < cost {
                    self.msg("Thou canst not afford that.", C_WARN);
                    return;
                }
                self.pl.gold -= cost;
                self.goods_moved(d, -(n as i32));
                v.put(ix, n);
                self.sfx_me(sfx::S_COIN);
            }
            // out of the pack, and back into it
            "load" => {
                let Some(it) = self.pl.pack.get(a.parse().unwrap_or(usize::MAX)) else {
                    return;
                };
                let ix = it.id;
                if it.magic != 0 || good_of(&ITEMS[ix]).is_none() {
                    return;
                }
                let n = n.min(it.qty).min(v.takes(ix));
                if n == 0 {
                    self.msg("There is no room for more.", C_WARN);
                    return;
                }
                self.pl.take(ix, n);
                v.put(ix, n);
            }
            "unload" => {
                let j = a.parse().unwrap_or(usize::MAX);
                if j < v.load.len() {
                    let (ix, n) = v.load.remove(j);
                    self.pl.add(Item::new(ix, n));
                }
            }
            _ => {}
        }
    }

    fn van_send(&mut self, k: usize) {
        let Van {
            town, to, guard, ..
        } = self.pl.vans[k];
        if self.pl.vans[k].load.is_empty() {
            self.msg("There is nothing aboard.", C_WARN);
            return;
        }
        if self.sim.economy.closed(town, to) {
            let why = (self.sim.economy.troubles.iter())
                .find(|t| t.shuts(town, to))
                .map_or("the road is shut".to_string(), |t| t.told(t.kind().name));
            self.msg(&format!("Nothing goes to {} now: {why}.", name(to)), C_WARN);
            return;
        }
        let cost = WAGE + if guard { GUARD } else { 0 };
        if self.pl.gold < cost {
            self.msg("Thou canst not afford the wages.", C_WARN);
            return;
        }
        let dur = self.van_time((town, to));
        // the odds are anybody's (`Game::road_risk`)
        let risk =
            (self.rng.f() < self.road_risk((town, to, 0))).then(|| 0.25 + 0.5 * self.rng.f());
        self.pl.gold -= cost;
        self.sfx_me(sfx::S_COIN);
        let start = self.time + 12.0;
        let v = &mut self.pl.vans[k];
        v.trip = Some(Trip {
            to,
            back: false,
            start,
            dur,
            risk,
        });
        let what = listed(&v.load);
        self.msg(
            &format!(
                "Thy caravan sets out for {} with {what}. Ride beside it, or wait for word.",
                name(to)
            ),
            C_GOOD,
        );
        self.win = Win::None;
    }

    /// Every frame: those nobody sees are reckoned by the clock, those that
    /// are on the map (`cargo.rs`) come in when they come in.
    pub(super) fn vans_tick(&mut self) {
        for k in 0..self.pl.vans.len() {
            let v = &self.pl.vans[k];
            let Some(t) = v.trip.clone() else { continue };
            if self.time < t.start + t.dur || self.convoys.iter().any(|c| c.own == Some(v.id)) {
                continue;
            }
            let odds = if v.guard { LOST_GUARDED } else { LOST };
            let id = v.id;
            if t.risk.is_some() && !t.back && self.rng.f() < odds {
                self.van_robbed(id, 1.0);
            } else {
                self.van_in(id);
            }
        }
    }

    /// It is there: sell, and turn for home; or it is home.
    pub(super) fn van_in(&mut self, id: u32) {
        let Some(k) = self.van_ix(id) else { return };
        let Some(t) = self.pl.vans[k].trip.take() else {
            return;
        };
        self.touch_ui();
        if t.back {
            let home = name(self.pl.vans[k].town);
            self.msg(&format!("Thy caravan stands in {home} again."), C_LORE);
            return;
        }
        let load = std::mem::take(&mut self.pl.vans[k].load);
        let (gold, sold, kept) = self.sell_load(t.to, load);
        self.pl.bank_gold += gold;
        self.pl.vans[k].last = gold;
        self.pl.vans[k].load = kept;
        let home = self.pl.vans[k].town;
        self.pl.vans[k].trip = Some(Trip {
            back: true,
            start: self.time + 25.0,
            dur: self.van_time((t.to, home)),
            risk: None,
            ..t
        });
        self.sfx_me(sfx::S_COIN);
        self.news(
            format!(
                "Thy caravan is in {}: {} sold for {gold} gold, and the gold is in thy bank.",
                name(t.to),
                listed(&sold)
            ),
            C_GOLD,
        );
    }

    /// A load is sold in a town: what it brings, what went, and what nobody
    /// there has a use for.
    #[allow(clippy::type_complexity)]
    pub(super) fn sell_load(
        &mut self,
        town: usize,
        load: Vec<(usize, u32)>,
    ) -> (i64, Vec<(usize, u32)>, Vec<(usize, u32)>) {
        let mut gold = 0;
        let (mut sold, mut kept) = (vec![], vec![]);
        for (ix, n) in load {
            let one = self.fetches_in(town, ix, n);
            match good_of(&ITEMS[ix]).filter(|_| one > 0) {
                Some((g, s)) => {
                    gold += one;
                    for _ in 0..n {
                        self.sim.economy.trade(town, g, s);
                    }
                    sold.push((ix, n));
                }
                None => kept.push((ix, n)),
            }
        }
        (gold, sold, kept)
    }

    /// The load is lost, `at` so much of the way (0 to 1). The carter turns
    /// for home.
    pub(super) fn van_robbed(&mut self, id: u32, at: f32) {
        let Some(k) = self.van_ix(id) else { return };
        let Some(t) = self.pl.vans[k].trip.take() else {
            return;
        };
        let load = std::mem::take(&mut self.pl.vans[k].load);
        let v = &mut self.pl.vans[k];
        v.last = 0;
        v.trip = Some(Trip {
            back: true,
            start: self.time - t.dur * (1.0 - at),
            risk: None,
            ..t
        });
        let who = format!("{} fell", cargo::robbers((v.town, t.to, 0)).1);
        self.touch_ui();
        self.news(
            format!(
                "{who} on thy caravan on the road to {}: {} lost. The carter got away, and is coming home.",
                name(t.to),
                listed(&load)
            ),
            C_WARN,
        );
    }

    /// The seconds from the one town to the other.
    fn van_time(&mut self, (a, b): (usize, usize)) -> f32 {
        let n = self.goods_road((a, b, 0)).len();
        cargo::way_time(n, (a, b))
    }

    /// Where each of them is, for the Chronicle.
    pub fn van_rows(&self) -> Vec<(&'static str, String, (f32, f32))> {
        (self.pl.vans.iter())
            .map(|v| {
                let at = |t: usize| {
                    let (x, y) = self.map.city_mid(t);
                    (x as f32, y as f32)
                };
                let icon = match (region_of(v.town), v.leg()) {
                    (_, Some((a, b))) if by_water(a, b) => "⛵",
                    (_, Some((a, b))) => cargo::way_icon((a, b, 0)),
                    _ => "🐪",
                };
                let Some(t) = &v.trip else {
                    return (
                        icon,
                        format!("Thy caravan, in {}", name(v.town)),
                        at(v.town),
                    );
                };
                let (a, b) = v.leg().unwrap();
                let c = self.convoys.iter().find(|c| c.own == Some(v.id));
                let how = if c.is_some_and(|c| c.beset > 0.0) {
                    " · beset!".to_string()
                } else {
                    let left = ((t.start + t.dur - self.time) / DAY * 24.0).max(0.0);
                    match left {
                        l if l < 1.0 => " · nearly there".into(),
                        l => format!(" · {l:.0} hours more"),
                    }
                };
                let what = if t.back {
                    format!("Thy caravan, home to {}", name(b))
                } else {
                    format!("Thy caravan, to {} with {}", name(b), listed(&v.load))
                };
                let place = c.map(|c| c.here()).unwrap_or_else(|| {
                    let f = ((self.time - t.start) / t.dur).clamp(0.0, 1.0);
                    let r = self.goods_roads.get(&(a, b));
                    r.filter(|r| !r.is_empty()).map_or(at(a), |r| {
                        let (x, y) = r[((r.len() - 1) as f32 * f) as usize];
                        (x as f32, y as f32)
                    })
                });
                (icon, format!("{what}{how}"), place)
            })
            .collect()
    }

    /// Is the way to a town shut, and by what?
    pub fn way_shut(&self, a: usize, b: usize) -> Option<String> {
        let e = &self.sim.economy;
        e.closed(a, b).then(|| {
            (e.troubles.iter())
                .find(|t| t.shuts(a, b))
                .map_or("The road is shut.".into(), |t| {
                    format!("{}.", t.told(KINDS[t.key.0].name))
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{KARAK, PORT, TOWN, VELA};

    /// Before the provisioner of a town, with a caravan of one's own.
    fn trader(town: usize) -> (Game, u32) {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.pl.gold = 5000;
        g.pl.pack.clear();
        let i = (0..g.ents.len())
            .find(|&i| {
                let (x, y) = g.ents[i].home;
                matches!(g.ents[i].k, EK::Npc(V_PROV)) && g.map.trade_town(x, y) == Some(town)
            })
            .expect("a provisioner");
        let (x, y) = g.ents[i].tile();
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32 + 1.0);
        let id = g.ents[i].id;
        g.time = DAY * 3.05;
        g.update(1.0 / 30.0);
        g.sim.economy.troubles.clear();
        g.ui_cmd(&format!("van:open:{id}"));
        g.ui_cmd("van:new");
        assert_eq!((g.pl.vans.len(), g.pl.gold), (1, 5000 - PRICE));
        (g, id)
    }
    fn away(g: &mut Game) {
        // (the tropics: no caravan is seen from there)
        (g.ents[0].x, g.ents[0].y) = (100.0, 262.0);
        g.update(1.0 / 30.0);
    }

    #[test]
    fn a_load_sent_off_is_sold_and_the_wagon_comes_home() {
        let (mut g, _) = trader(2);
        g.ui_cmd("van:to:0");
        g.ui_cmd("van:buy:porcelain:10");
        let spent = 5000 - PRICE - g.pl.gold;
        assert_eq!(g.pl.vans[0].load, vec![(item_idx("porcelain"), 10)]);
        assert!(g.pl.vans[0].used() < ROOM);
        g.ui_cmd("van:buy:porcelain:99");
        assert!(g.pl.vans[0].used() <= ROOM, "no more than it holds");
        g.pl.vans[0].load[0].1 = 10;
        let hopes = g.load_fetches(0, &g.pl.vans[0].load);
        assert!(hopes > spent, "{hopes} for {spent}");
        g.ui_cmd("van:send:");
        g.pl.vans[0].trip.as_mut().unwrap().risk = None;
        assert!(g.van_at(2).is_none() && g.van_rows()[0].1.contains("Chang'an"));
        away(&mut g);
        let was = g.sim.economy.towns[0].price[economy::PORCELAIN];
        g.time += DAY;
        g.update(1.0 / 30.0);
        let got = g.pl.bank_gold;
        assert!(
            got > spent / 2 && (got - hopes).abs() < hopes / 3,
            "{got} {hopes}"
        );
        assert!(g.sim.economy.towns[0].price[economy::PORCELAIN] < was);
        assert!(g.pl.vans[0].trip.as_ref().unwrap().back);
        g.time += DAY;
        g.update(1.0 / 30.0);
        assert!(g
            .van_at(2)
            .is_some_and(|v| v.load.is_empty() && v.last == got));
    }

    #[test]
    fn there_is_a_living_in_it_from_every_town_and_no_fortune() {
        let g = Game::new(640);
        let mut lines = vec![];
        for from in 0..economy::FOUNDED {
            let mut best = (0, String::new());
            for to in ways_from(from) {
                for id in g.van_wares(from) {
                    let ix = item_idx(id);
                    let (good, s) = good_of(&ITEMS[ix]).unwrap();
                    let most = ((ROOM / s) as u32).min(g.sim.economy.left(from, good, s));
                    for n in 1..=most {
                        let q = g.sim.economy.quote(from, good, s, n as i32);
                        let cost = (ITEMS[ix].price as f32 * q * SHARE).ceil() as i64;
                        let won = g.fetches_in(to, ix, n) - cost - WAGE;
                        if won > best.0 {
                            best = (won, format!("{n} {id} to {} for {cost}", name(to)));
                        }
                    }
                }
            }
            lines.push(format!("{}: {} by {}", name(from), best.0, best.1));
            assert!((25..700).contains(&best.0), "{lines:#?}");
        }
        println!("{lines:#?}");
    }

    #[test]
    fn a_guard_is_worth_his_wages() {
        let lost = |guard: bool| {
            let (mut g, _) = trader(2);
            g.pl.vans[0].guard = guard;
            away(&mut g);
            (0..200)
                .filter(|_| {
                    let v = &mut g.pl.vans[0];
                    v.load = vec![(item_idx("tea"), 1)];
                    v.trip = Some(Trip {
                        to: 0,
                        back: false,
                        start: g.time - 10.0,
                        dur: 5.0,
                        risk: Some(0.5),
                    });
                    g.vans_tick();
                    g.pl.vans[0].last == 0
                })
                .count()
        };
        let (alone, guarded) = (lost(false), lost(true));
        assert!((75..125).contains(&alone), "{alone}");
        assert!(guarded < 45, "{guarded}");
    }

    #[test]
    fn one_rides_beside_it_and_sees_it_in() {
        let (mut g, _) = trader(TOWN);
        g.ui_cmd(&format!("van:to:{KARAK}"));
        g.ui_cmd("van:buy:wool:40");
        g.ui_cmd("van:guard:");
        g.ui_cmd("van:send:");
        // (somewhere out of sight of the guards' posts)
        let road = g.goods_road((TOWN, KARAK, 0));
        let n = road.len();
        let k = (n / 4..n * 3 / 4)
            .find(|&k| !g.near_guarded(road[k], 9))
            .unwrap();
        g.pl.vans[0].trip.as_mut().unwrap().risk = Some((k as f32 + 0.5) / n as f32);
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        let (mut seen, mut beset) = (false, false);
        for _ in 0..30 * 900 {
            g.update(1.0 / 30.0);
            let Some(c) = g.convoys.iter().find(|c| c.own.is_some()) else {
                break;
            };
            let (x, y) = c.here();
            seen |= c.members.len() >= 4;
            for id in c.foes.clone() {
                beset = true;
                let i = g.alive(id).unwrap();
                g.kill_mon(i, true);
            }
            (g.ents[0].x, g.ents[0].y) = (x.round(), y.round());
            g.ents[0].path.clear();
            if g.pl.bank_gold > 0 {
                break;
            }
        }
        assert!(seen, "carter, wagon, guard and drover");
        assert!(beset, "and wolves, driven off");
        assert!(g.pl.bank_gold > 0);
        assert!(g.pl.vans[0].trip.as_ref().unwrap().back);
    }

    #[test]
    fn left_to_the_wolves_the_load_goes_and_the_carter_comes_home() {
        let (mut g, _) = trader(TOWN);
        g.ui_cmd(&format!("van:to:{KARAK}"));
        g.ui_cmd("van:buy:wool:20");
        g.ui_cmd("van:send:");
        let id = g.pl.vans[0].id;
        g.van_robbed(id, 0.4);
        let v = &g.pl.vans[0];
        assert!(v.load.is_empty() && v.trip.as_ref().unwrap().back);
        assert!(g.sim.events.iter().any(|e| e.1.contains("wool lost")));
        away(&mut g);
        g.time += DAY;
        g.update(1.0 / 30.0);
        assert!(g.van_at(TOWN).is_some());
        assert_eq!(g.pl.bank_gold, 0);
    }

    #[test]
    fn it_goes_by_ship_and_not_where_the_way_is_shut() {
        let (mut g, _) = trader(PORT);
        g.ui_cmd(&format!("van:to:{VELA}"));
        g.ui_cmd("van:buy:tea:20");
        g.sim.economy.begin((economy::STORMS, PORT, VELA), 5);
        g.ui_cmd("van:send:");
        assert!(g.pl.vans[0].trip.is_none());
        g.sim.economy.troubles.clear();
        g.ui_cmd("van:send:");
        let t = g.pl.vans[0].trip.clone().unwrap();
        assert!(
            t.dur > DAY && t.risk.is_none(),
            "two nights, and no bandits"
        );
        // and it is all in the save
        let mut h = Game::new(1997);
        assert!(h.load(&g.save()));
        assert_eq!(h.pl.vans.len(), 1);
        assert_eq!(h.pl.vans[0].load, g.pl.vans[0].load);
        assert_eq!(h.pl.vans[0].trip.as_ref().unwrap().to, VELA);
        for bad in ["", "1;2", "1;99;0;0;0;;", "x;0;0;0;0;;"] {
            assert!(Van::load_line(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn what_is_in_the_pack_goes_aboard_and_comes_off_again() {
        let (mut g, _) = trader(0);
        g.pl.add(Item::new(item_idx("silk"), 5));
        g.pl.add(Item::new(item_idx("bandage"), 5));
        g.ui_cmd("van:load:1:5");
        assert!(g.pl.vans[0].load.is_empty(), "bandages are no cargo");
        g.ui_cmd("van:load:0:5");
        assert_eq!(
            (g.pl.count(item_idx("silk")), g.pl.vans[0].load[0].1),
            (0, 5)
        );
        g.ui_cmd("van:unload:0");
        assert_eq!(g.pl.count(item_idx("silk")), 5);
        assert!(g.ui_json().contains("Thy caravan"));
        // three at the most, and none for nothing
        g.ui_cmd("van:new");
        g.ui_cmd("van:new");
        g.ui_cmd("van:new");
        assert_eq!(g.pl.vans.len(), MOST);
    }
}
