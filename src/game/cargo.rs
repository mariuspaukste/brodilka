//! The goods the cities of China send one another (`economy.rs`), met with
//! on the way: caravans of camels on the roads, sampans on the rivers and
//! the Grand Canal between Chang'an and Suzhou, junks by sea between Suzhou
//! and Quanzhou.
//!
//! Between Quanzhou and Velaquara go Velaquara's own great ships, two days
//! over the open sea, which is on no map: a ship sails off the edge of one
//! and in at the edge of the other. They take **passengers**.
//!
//! What goes one way on one day goes together. Where it has got to follows
//! from the hour, so a caravan nobody is near is only a place on its road;
//! it has bodies while the player is about (`SEEN`). Everything on it is
//! real: what is lost on the way comes to no market.
//!
//! - One may **ride with** a caravan, for pay at the other end.
//! - **Bandits** lie in wait for some. With the player by, they must be
//!   driven off; with nobody by, it may go either way.
//! - A camel can be **robbed** of its share of the load, by those who can
//!   live with it.
//!
//! - Some come from a town with a **fever**, and have it with them
//!   (`economy/fever.rs`): one hears them cough. Two cure potions, and it goes
//!   no farther by that road.
//!
//! In the **North** it is wagons and carters, between Thornmere's town, the
//! city, the village and the dwarves, and it is wolves that lie in wait: the
//! more, the more restless the wilds are.
//!
//! In the **warm lands** it is elephants between Suryagarh and Kanakpur,
//! camels that go through the moongate to Shabwa, ox-carts up the road from
//! Ostia to Rome, and Rome's round ships between Ostia and Kanakpur.
//!
//! Farther off it is pack ponies between Thornmere's town and Hrafnvik, with
//! furs and amber; camels in the Burning Sea, with emberspice and slabs of
//! salt; and long-horned oxen in Nyanza, with gold.
//!
//! Skarvik sends its oil over the fell to Hrafnvik on sledges, a reindeer
//! before each.
//!
//! From the Bonemarch it is mammoths, under the ribs of something larger, with
//! furs and red pots; what lies in wait there has no skin on.
//!
//! The elves send theirs by white stags, a lantern on each, and nothing in
//! the woods has ever touched one.
//!
//! Only in the part of the world the player is in: the rest of the time the goods go
//! safe. Caravans are not saved, only what they carry (the economy's own
//! line in the save), and take their places again from the hour.
use super::*;
use crate::economy::{
    self, land_of, over_sea, region_of, Way, DESERT, ELVES, GOOD_NAMES, HRAFN, MARCH, NYANZA,
    OSTIA, PORT, SKARV,
};
use crate::sim::DAY;

/// how near the player must be for a caravan to be there in the flesh, and
/// how far off before it is not
const SEEN: f32 = 30.0;
const UNSEEN: f32 = 38.0;
/// tiles a second of the game's clock, which by day runs at a third of real
/// time (`night.rs`): half a tile a second to look at, as a laden camel goes
const PACE_LADEN: f32 = 1.7;
/// it stands loading so long before it leaves, and unloading at the end
const LOADS: f32 = 70.0;
const UNLOADS: f32 = 25.0;
/// the ships over the sea lie in port longer, for whoever would go too
const SHIP_LOADS: f32 = 200.0;
/// so many steps of a ship's way are the open sea
const OPEN_SEA: usize = 1000;
/// what a passage costs
const PASSAGE: i64 = 60;
/// how long one can hold out against bandits
const BESET: f32 = 60.0;
/// how far one paid to ride along may stray
const STRAY: f32 = 45.0;
/// where in the line each walks, in tiles behind the master
const LINE: f32 = 1.7;
/// the cure potions it takes to rid a caravan of the fever, and how often they
/// are heard to cough
const PHYSIC: u32 = 2;
const COUGH: f32 = 6.0;

/// What a stolen camel-load of each good looks like in the pack.
const SPOILS: [&str; economy::GOODS] = [
    "bread",
    "silk",
    "tea",
    "logs",
    "porcelain",
    "ingot",
    "logs",
    "goblet",
    "salt",
    "wool",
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

/// What is left of a wagon.
pub const WRECK: &str = "the wreck of a wagon";

pub struct Convoy {
    pub id: u32,
    pub way: Way,
    pub road: std::rc::Rc<Vec<(i32, i32)>>,
    pub water: bool,
    /// the part of it that is open sea, where nobody sees it
    sea: Option<(f32, f32)>,
    /// how far along, as an index into the road
    pub at: f32,
    /// seconds lost on the way
    delay: f32,
    /// the player has called to them: they wait so long
    hail: f32,
    /// where bandits lie in wait, if they do
    pub ambush: Option<f32>,
    /// the master first, then the camels, the drover last; and how far
    /// behind the master each goes
    pub members: Vec<(u32, f32)>,
    /// camels still laden
    pub camels: usize,
    pub foes: Vec<u32>,
    /// seconds left of an attack
    pub beset: f32,
    /// the pay agreed for riding along
    pub hired: Option<i64>,
    /// robbed of everything, it lingers so long
    over: Option<f32>,
    /// the player's own (`vans.rs`), and when that set out
    pub own: Option<u32>,
    start: f32,
}

fn by_water(w: Way) -> bool {
    economy::by_water(w.0, w.1)
}
fn north(w: Way) -> bool {
    region_of(w.0) == 1
}
/// What the goods go on, by land.
#[derive(Clone, Copy, PartialEq)]
enum Beast {
    Wagon,
    Camel,
    /// between the towns of the tropics
    Elephant,
    /// up the road from Ostia
    OxCart,
    /// to Hrafnvik, over the snow
    Pony,
    /// round the lake of Nyanza
    PackOx,
    /// to the elves, and from them
    Stag,
    /// over the fell from Skarvik
    Sledge,
    /// under the Ribs, and through the gate to the North
    Mammoth,
}
fn beast(w: Way) -> Beast {
    match region_of(w.0) {
        0 => Beast::Camel,
        1 if land_of(w.0) == ELVES || land_of(w.1) == ELVES => Beast::Stag,
        1 if land_of(w.0) == MARCH || land_of(w.1) == MARCH => Beast::Mammoth,
        1 if w.0.max(w.1) == SKARV => Beast::Sledge,
        1 if w.0.max(w.1) == HRAFN => Beast::Pony,
        1 => Beast::Wagon,
        3 if land_of(w.0) == NYANZA && land_of(w.1) == NYANZA => Beast::PackOx,
        3 => Beast::Camel,
        _ if land_of(w.0) == 5 => Beast::OxCart,
        _ if land_of(w.0) == DESERT || land_of(w.1) == DESERT => Beast::Camel,
        _ => Beast::Elephant,
    }
}
impl Beast {
    /// How long each is on the road, and what the beast is called.
    fn each(self) -> (f32, &'static str) {
        match self {
            Beast::Wagon => (3.4, "a wagon"),
            Beast::OxCart => (3.4, "an ox-cart"),
            Beast::Elephant => (3.6, "a laden elephant"),
            Beast::Camel => (LINE, "a laden camel"),
            Beast::Pony => (2.4, "a pack pony"),
            Beast::PackOx => (2.5, "a pack ox"),
            Beast::Stag => (2.4, "a white stag"),
            Beast::Sledge => (4.0, "a reindeer and sledge"),
            Beast::Mammoth => (4.0, "a laden mammoth"),
        }
    }
    fn word(self) -> (&'static str, &'static str) {
        match self {
            Beast::Wagon => ("🐴", "Wagons"),
            Beast::OxCart => ("🐂", "Ox-carts"),
            Beast::Elephant => ("🐘", "Elephants"),
            Beast::Camel => ("🐪", "Caravan"),
            Beast::Pony => ("🐎", "Ponies"),
            Beast::PackOx => ("🐂", "Oxen"),
            Beast::Stag => ("🦌", "White stags"),
            Beast::Sledge => ("🛷", "Sledges"),
            Beast::Mammoth => ("🦣", "Mammoths"),
        }
    }
}
/// The sign of what goes on a road.
pub(super) fn way_icon(w: Way) -> &'static str {
    beast(w).word().0
}
/// Who lies in wait along a road: what they are, what they are called.
pub(super) fn robbers(w: Way) -> (&'static str, &'static str) {
    if over_sea(w.0, w.1) {
        return ("corsair", "Pirates");
    }
    match (region_of(w.0), beast(w)) {
        (1, Beast::Mammoth) => ("bonehound", "Bone hounds"),
        (1, _) => ("wolf", "Wolves"),
        (_, Beast::OxCart) => ("brigand", "Brigands"),
        (2, _) => ("dacoit", "Dacoits"),
        (3, Beast::PackOx) => ("lion", "Lions"),
        (3, _) => ("nomad", "Raiders"),
        _ => ("bandit", "Bandits"),
    }
}
/// Chance, but the same for a caravan whenever one looks.
fn lot(w: Way, salt: u32) -> f32 {
    crate::world::hash(w.0 as i32 * 7 + w.1 as i32, w.2 as i32, 0xca6a_0000 ^ salt)
}

fn pace(tiles: usize, sea: bool) -> f32 {
    // (a day's way is done by evening; the ships are out two nights)
    if sea {
        tiles as f32 / (DAY * 2.4)
    } else {
        PACE_LADEN.max(tiles as f32 / (DAY * 0.42))
    }
}
/// The seconds it takes over a road of so many tiles between two towns.
pub(super) fn way_time(tiles: usize, (a, b): (usize, usize)) -> f32 {
    let sea = over_sea(a, b);
    (tiles.max(2) - 1) as f32 / pace(tiles, sea)
}

impl Convoy {
    /// When it sets out, on the game's clock.
    pub fn leaves(&self) -> f32 {
        if self.own.is_some() {
            return self.start;
        }
        (self.way.2 as f32 + 0.16 + 0.36 * lot(self.way, 1)) * DAY
    }
    fn pace(&self) -> f32 {
        pace(self.road.len(), self.sea.is_some())
    }
    /// Where its master is.
    pub fn here(&self) -> (f32, f32) {
        self.place(0.0).0
    }
    fn at_sea(&self) -> bool {
        self.sea.is_some_and(|(a, b)| self.at > a && self.at < b)
    }
    fn loads(&self) -> f32 {
        if self.sea.is_some() {
            SHIP_LOADS
        } else {
            LOADS
        }
    }
    fn end(&self) -> f32 {
        self.road.len() as f32 - 1.0
    }
    /// Where the one so far behind the master is, and which way it goes.
    fn place(&self, behind: f32) -> ((f32, f32), (f32, f32)) {
        let at = (self.at - behind).clamp(0.0, self.end());
        let k = (at as usize).min(self.road.len() - 2);
        let (a, b, f) = (self.road[k], self.road[k + 1], at - k as f32);
        let d = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        // (through a moongate one is on the one side or the other)
        if d.0.abs().max(d.1.abs()) > 2.0 {
            let q = if f < 0.5 { a } else { b };
            return ((q.0 as f32, q.1 as f32), (0.0, 1.0));
        }
        ((a.0 as f32 + d.0 * f, a.1 as f32 + d.1 * f), d)
    }
}

/// "silk, tea and porcelain": what there is most of, first.
fn named(v: &[f32; economy::GOODS]) -> String {
    let mut g: Vec<usize> = (0..economy::GOODS).filter(|&g| v[g] > 0.05).collect();
    g.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
    g.truncate(3);
    let names: Vec<&str> = g.iter().map(|&g| GOOD_NAMES[g]).collect();
    match names.split_last() {
        None => "nothing at all".into(),
        Some((l, [])) => l.to_string(),
        Some((l, rest)) => format!("{} and {l}", rest.join(", ")),
    }
}

impl Game {
    /// The caravan or boat that someone goes with.
    pub fn convoy_of(&self, id: u32) -> Option<&Convoy> {
        (self.convoys.iter()).find(|c| c.members.iter().any(|m| m.0 == id))
    }
    /// The boat under someone: its picture (`bake/china.rs`).
    pub fn cargo_boat(&self, id: u32) -> Option<usize> {
        if let Some(k) = (self.post_prop(id))
            .or_else(|| self.show_prop(id))
            .or_else(|| self.street_prop(id))
            .or_else(|| self.halls_prop(id))
            .or_else(|| self.throne_prop(id))
            .or_else(|| self.moss_prop(id))
        {
            return Some(k);
        }
        let c = self.convoy_of(id)?;
        if !c.water {
            let i = self.find(id)?;
            // (one of the wagon sheet, `bake/road.rs`)
            let k = match beast(c.way) {
                Beast::Wagon => 0,
                Beast::OxCart => crate::bake::road::OXCART,
                Beast::Elephant => crate::bake::road::TUSKER,
                Beast::Pony => crate::bake::road::PONY,
                Beast::PackOx => crate::bake::road::PACKOX,
                Beast::Stag => crate::bake::road::STAG,
                Beast::Sledge => crate::bake::road::SLEDGE,
                Beast::Mammoth => crate::bake::road::MAMMOTH,
                Beast::Camel => return None,
            };
            return matches!(self.ents[i].k, EK::Mon(_)).then_some(2 << 8 | k);
        }
        Some(if c.sea.is_some() && c.way.0.max(c.way.1) == OSTIA {
            crate::bake::warm::WG_CORBITA | 3 << 8
        } else if c.sea.is_some() {
            crate::bake::china::G_CARRACK | 1 << 8
        } else if c.way.0.max(c.way.1) == 3 {
            crate::bake::china::G_JUNK | 1 << 8
        } else {
            crate::bake::china::C_SAMPAN
        })
    }
    pub(super) fn goods_road(&mut self, w: Way) -> std::rc::Rc<Vec<(i32, i32)>> {
        // (there and back are one road)
        let (a, b) = (w.0.min(w.1), w.0.max(w.1));
        for (p, q) in [(a, b), (b, a)] {
            if !self.goods_roads.contains_key(&(p, q)) {
                let mut r = if over_sea(a, b) {
                    let (mut r, there) = self.map.sea_way_of(a, b);
                    if r.is_empty() || there.is_empty() {
                        r.clear();
                    } else {
                        r.extend(std::iter::repeat_n(there[0], OPEN_SEA));
                        r.extend(there);
                    }
                    r
                } else {
                    self.map.goods_way(a, b, by_water(w))
                };
                if p > q {
                    r.reverse();
                }
                self.goods_roads.insert((p, q), std::rc::Rc::new(r));
            }
        }
        self.goods_roads[&(w.0, w.1)].clone()
    }

    /// What one carries.
    fn aboard(&self, c: &Convoy) -> [f32; economy::GOODS] {
        match c.own {
            Some(id) => self.van(id).map_or([0.0; economy::GOODS], |v| v.goods()),
            None => self.sim.economy.cargo(c.way),
        }
    }
    /// How likely it is that somebody waits for a caravan.
    pub(super) fn road_risk(&self, way: Way) -> f32 {
        // three in ten have bandits before them; in the North it is wolves,
        // and as many as the wilds are restless
        let wilds = self.sim.sites[4].strength;
        if beast(way) == Beast::Stag {
            return 0.0;
        }
        if beast(way) == Beast::OxCart {
            // (it is short, and the legion walks it)
            return 0.15;
        }
        if over_sea(way.0, way.1) {
            // (pirates: `powers.rs`)
            return self.sim.powers.risk(crate::sim::Sim::day(self.time));
        }
        match (by_water(way), north(way), wilds < 25.0) {
            (true, ..) => 0.0,
            (_, false, _) => 0.3,
            (.., true) => 0.0,
            _ => 0.15 + wilds / 300.0,
        }
    }

    pub(super) fn cargo_tick(&mut self, dt: f32) {
        let (px, py) = self.ents[0].tile();
        let here = self.map.trade_region(px, py);
        for k in (0..self.convoys.len()).rev() {
            if here != Some(region_of(self.convoys[k].way.0)) {
                self.convoy_gone(k);
            }
        }
        let Some(here) = here else {
            return;
        };
        let mut ways = self.sim.economy.convoys();
        ways.retain(|w| region_of(w.0) == here);
        // (come into another land, no more than one road is found on the map in
        // a frame: all of them at once is a stumble one can see)
        let mut sought = false;
        for &w in &ways {
            if !(self.convoys.iter()).any(|c| c.way == w && c.own.is_none()) {
                if !self.goods_roads.contains_key(&(w.0, w.1)) && !cfg!(test) {
                    if sought {
                        continue;
                    }
                    sought = true;
                }
                self.convoy_new(w, None);
            }
        }
        // and the player's own
        let own: Vec<(u32, Way)> = (self.pl.vans.iter())
            .filter_map(|v| {
                let (a, b) = v.leg()?;
                let t = v.trip.as_ref()?;
                let w = (a, b, (t.start / DAY).floor() as i64);
                (region_of(a) == here && self.time < t.start + t.dur).then_some((v.id, w))
            })
            .collect();
        for &(id, w) in &own {
            if !self.convoys.iter().any(|c| c.own == Some(id)) {
                self.convoy_new(w, Some(id));
            }
        }
        let mut k = 0;
        while k < self.convoys.len() {
            let c = &self.convoys[k];
            let there = match c.own {
                // (one that is late is still on the road)
                Some(id) => (self.van(id).and_then(|v| v.leg())) == Some((c.way.0, c.way.1)),
                None => ways.contains(&c.way),
            };
            if self.convoy_tick(k, there, dt) {
                k += 1;
            } else {
                self.convoy_gone(k);
            }
        }
    }

    fn convoy_new(&mut self, way: Way, own: Option<u32>) {
        let road = self.goods_road(way);
        if road.len() < 20 {
            return;
        }
        let water = by_water(way);
        let trip = own.and_then(|id| self.van(id)).and_then(|v| v.trip.clone());
        let ambush = match &trip {
            Some(t) => t.risk,
            None => (lot(way, 2) < self.road_risk(way) * self.sim.economy.watched(way.0, way.1))
                .then(|| 0.25 + 0.5 * lot(way, 3)),
        };
        let ambush = ambush
            .map(|a| road.len() as f32 * a)
            .filter(|&a| !water && self.ambush_spot(&road, a));
        let start = trip.map_or(0.0, |t| t.start);
        let units: f32 = match own {
            // (one is one: a wagon, or two camels)
            Some(_) => 1.0,
            None => self.sim.economy.cargo(way).iter().sum(),
        };
        // (the longest stretch of the way that stays where it is)
        let sea = over_sea(way.0, way.1).then(|| {
            let still = |k: &usize| road[*k] == road[*k + 1];
            let n = road.len() - 1;
            let a = (0..n).find(still).unwrap_or(0);
            let b = (0..n).rfind(still).unwrap_or(0);
            (a as f32 - 0.5, b as f32 + 1.5)
        });
        let id = self.nid();
        let mut c = Convoy {
            id,
            way,
            road,
            water,
            sea,
            at: 0.0,
            delay: 0.0,
            hail: 0.0,
            ambush,
            members: vec![],
            camels: if water {
                0
            } else if beast(way) != Beast::Camel {
                // (wagons, there)
                ((units / 7.0).ceil() as usize).clamp(1, 2)
            } else {
                ((units / 2.5).ceil() as usize).clamp(2, 4)
            },
            foes: vec![],
            beset: 0.0,
            hired: None,
            over: None,
            own,
            start,
        };
        // (one come upon half way has its troubles behind it)
        c.at = ((self.time - c.leaves()) * c.pace()).clamp(0.0, c.end());
        if c.ambush.is_some_and(|a| a <= c.at) {
            c.ambush = None;
        }
        self.convoys.push(c);
    }
    /// Bandits keep clear of the guards.
    fn ambush_spot(&self, road: &[(i32, i32)], at: f32) -> bool {
        let t = road[(at as usize).min(road.len() - 1)];
        !self.near_guarded(t, 7)
    }

    /// Its people and beasts are taken off the map.
    fn convoy_hide(&mut self, k: usize) {
        let ids: Vec<u32> = self.convoys[k].members.drain(..).map(|m| m.0).collect();
        self.despawn(&ids);
    }
    fn convoy_gone(&mut self, k: usize) {
        // (one's own goes on out of sight, as late as it is, and with what
        // it has come through behind it)
        let c = &self.convoys[k];
        let (own, late, past) = (c.own, c.delay, c.ambush.is_none());
        let leg = (c.way.0, c.way.1);
        if let Some(v) = (self.pl.vans.iter_mut()).find(|v| Some(v.id) == own) {
            if v.leg() == Some(leg) {
                let t = v.trip.as_mut().unwrap();
                t.start += late;
                if past {
                    t.risk = None;
                }
            }
        }
        self.convoy_hide(k);
        let foes = std::mem::take(&mut self.convoys[k].foes);
        self.despawn(&foes);
        self.convoys.remove(k);
    }

    /// One convoy's turn; false when it is done with.
    fn convoy_tick(&mut self, k: usize, there: bool, dt: f32) -> bool {
        // robbed or lost: its people stand about a while
        if let Some(t) = self.convoys[k].over {
            self.convoys[k].over = Some(t - dt);
            self.convoy_pose(k, false, dt);
            return t > dt;
        }
        let c = &self.convoys[k];
        // the master stops to talk
        let lead = c.members.first().map(|m| m.0);
        let talking = lead.is_some() && matches!(self.win, Win::Ctx(id) if Some(id) == lead);
        let stopped = c.beset > 0.0 || (talking || c.hail > 0.0) && c.delay < 60.0;
        self.convoys[k].hail -= dt;
        if stopped {
            // (lost by the clock, not by the player's watch: or they would
            // be pushed back along the road while they stand)
            self.convoys[k].delay += dt * self.day_pace();
        }
        let c = &self.convoys[k];
        let t = self.time - c.leaves() - c.delay;
        let (was, end) = (c.at, c.end());
        let at = (t * c.pace()).clamp(0.0, end);
        let done = end / c.pace();
        self.convoys[k].at = at;
        let ((x, y), _) = self.convoys[k].place(0.0);
        let away = self.ents[0].dist(x, y);

        if self.convoys[k].hired.is_some() && away > STRAY && !self.pl.ghost {
            self.convoys[k].hired = None;
            self.msg(
                "The caravan has gone on without thee. There will be no pay.",
                C_WARN,
            );
        }
        // in at the other end (or its goods are in the market already)
        if at >= end || !there {
            if let Some(pay) = self.convoys[k].hired.take() {
                self.pl.gold += pay;
                self.pl.karma = (self.pl.karma + 60).min(15000);
                self.sfx_me(sfx::S_COIN);
                if let Some(i) = lead.and_then(|id| self.alive(id)) {
                    self.ents[i].talk("Here we are, and all of it with us.", 0xffffffff);
                }
                let to = economy::name(self.convoys[k].way.1);
                self.msg(
                    &format!("The caravan is safe in {to}. Thou art paid {pay} gold."),
                    C_GOLD,
                );
                self.touch_ui();
            }
        }
        if !there {
            return false;
        }
        if let Some(id) = self.convoys[k].own.filter(|_| at >= end && !stopped) {
            if let Some(i) = lead.and_then(|id| self.alive(id)) {
                self.ents[i].talk("Here we are, and all of it with us.", 0xffffffff);
            }
            // (it is on the way home now, and that is another)
            self.convoys[k].ambush = None;
            self.convoys[k].delay = 0.0;
            self.van_in(id);
            return false;
        }
        // to be seen, or not
        let c = &self.convoys[k];
        let about = t > -c.loads() && t < done + UNLOADS && !c.at_sea();
        let shown = !self.convoys[k].members.is_empty();
        if about && !shown && away < SEEN {
            self.convoy_show(k);
        } else if shown && (!about || away > UNSEEN) {
            self.convoy_hide(k);
        }
        // (those who have the fever are heard before they are asked)
        let beat = (self.clock / COUGH) as i64 != ((self.clock - dt) / COUGH) as i64;
        if shown && beat && self.convoys[k].own.is_none() {
            let way = self.convoys[k].way;
            if let Some(i) = lead.and_then(|id| self.alive(id)) {
                if self.sim.economy.feverish(way) {
                    self.ents[i].talk("*coughs*", 0xd8c878ff);
                }
            }
        }
        if let Some(a) = self.convoys[k].ambush.filter(|&a| was < a && at >= a) {
            self.convoys[k].ambush = None;
            self.convoys[k].at = a;
            self.set_upon(k);
        }
        if self.convoys[k].beset > 0.0 {
            self.beset_tick(k, dt);
        }
        self.convoy_pose(k, t > 0.0 && at < end && !stopped, dt);
        true
    }

    fn convoy_show(&mut self, k: usize) {
        let c = &self.convoys[k];
        let (way, water, camels) = (c.way, c.water, c.camels);
        const MEN: [&str; 6] = ["Luo", "Ma", "Shen", "An", "Kang", "Qin"];
        let man = MEN[(lot(way, 4) * 6.0) as usize % 6];
        const SAILORS: [&str; 6] = ["Bento", "Inês", "Duarte", "Amparo", "Tomé", "Leonor"];
        let sailor = SAILORS[(lot(way, 4) * 6.0) as usize % 6];
        const CARTERS: [&str; 6] = ["Hob", "Edda", "Wat", "Marjory", "Osgar", "Tilde"];
        const ROMANS: [&str; 6] = ["Gaius", "Titus", "Lucius", "Drusilla", "Quintus", "Marcia"];
        const SOUTH: [&str; 6] = ["Ramu", "Gopal", "Lakshmi", "Bhim", "Kesari", "Madhav"];
        const DESERT: [&str; 6] = ["Salim", "Yusuf", "Hamda", "Rashid", "Nasir", "Zahra"];
        const NORSE: [&str; 6] = ["Ketil", "Gudrun", "Skeggi", "Thora", "Ulf", "Asny"];
        const MARCHERS: [&str; 6] = ["Garrick", "Ysolt", "Osk", "Tamar", "Dagr", "Morag"];
        const ERG: [&str; 6] = ["Idris", "Tamimt", "Aghali", "Dassine", "Musa", "Fadma"];
        const ELF: [&str; 6] = [
            "Liriel", "Caladir", "Sorrel", "Ninafel", "Aurelin", "Thessaly",
        ];
        const LAKE: [&str; 6] = ["Tendai", "Rufaro", "Baraka", "Nyasha", "Kito", "Zuri"];
        let pick = |v: [&'static str; 6]| v[(lot(way, 4) * 6.0) as usize % 6];
        let who = match (water, way.0.max(way.1) == PORT) {
            _ if beast(way) == Beast::Stag => format!("{} the wayfarer", pick(ELF)),
            _ if beast(way) == Beast::Mammoth => format!("{} the mammoth-driver", pick(MARCHERS)),
            _ if beast(way) == Beast::Pony => format!("{} the packman", pick(NORSE)),
            _ if beast(way) == Beast::Sledge => format!("{} the sledger", pick(NORSE)),
            _ if north(way) => format!("{} the carter", pick(CARTERS)),
            _ if beast(way) == Beast::PackOx => format!("{} the drover", pick(LAKE)),
            _ if region_of(way.0) == 3 => format!("Caravan master {}", pick(ERG)),
            (true, _) if region_of(way.0) == 2 => format!("Navarch {}", pick(ROMANS)),
            _ if beast(way) == Beast::OxCart => format!("{} the carter", pick(ROMANS)),
            _ if beast(way) == Beast::Elephant => format!("{} the mahout", pick(SOUTH)),
            _ if region_of(way.0) == 2 => format!("Caravan master {}", pick(DESERT)),
            (false, _) => format!("Caravan master {man}"),
            _ if c.sea.is_some() => format!("Captain {sailor}"),
            (_, true) => format!("Shipmaster {man}"),
            _ => format!("Boatman {man}"),
        };
        let mut line = vec![(who, EK::Npc(V_FOLK), 0.0)];
        // (a wagon and its horse are longer than a camel)
        let (each, name) = beast(way).each();
        for j in 0..camels {
            line.push((
                name.into(),
                EK::Mon(mon_idx("camel")),
                0.6 + each * (j + 1) as f32 - (each - LINE) * 0.4,
            ));
        }
        if c.own.and_then(|id| self.van(id)).is_some_and(|v| v.guard) && !water {
            line.push(("a hired guard".into(), EK::Npc(V_FOLK), -1.2));
        }
        if !water {
            line.push((
                if beast(way) == Beast::Stag {
                    "a lantern-bearer".into()
                } else {
                    "a drover".into()
                },
                EK::Npc(V_FOLK),
                0.6 + each * camels as f32 + LINE,
            ));
        }
        let mut members = vec![];
        for (j, (name, kind, behind)) in line.into_iter().enumerate() {
            let ((x, y), _) = self.convoys[k].place(behind);
            let id = self.nid();
            let hp = match (matches!(kind, EK::Npc(_)), beast(way) != Beast::Camel) {
                (true, _) => 500,
                (_, true) => 120,
                _ => 70,
            };
            let mut e = Ent::new(id, kind, name, x as i32, y as i32, hp);
            (e.x, e.y) = (x, y);
            // (in its saddle-cloth, `render::street_look`)
            e.look = (lot(way, 5 + j as u32) * 4096.0) as u32 | 1;
            self.ents.push(e);
            members.push((id, behind));
        }
        self.convoys[k].members = members;
    }

    /// Set everyone where they should be, walking or standing. (They keep
    /// their places on the road themselves: `npc_tick` and `mon_tick` leave
    /// them be.)
    fn convoy_pose(&mut self, k: usize, walking: bool, dt: f32) {
        let pace = self.convoys[k].pace() * self.day_pace();
        for m in 0..self.convoys[k].members.len() {
            let (id, behind) = self.convoys[k].members[m];
            let Some(i) = self.alive(id) else { continue };
            let ((x, y), d) = self.convoys[k].place(behind);
            let waiting = self.convoys[k].at < behind;
            let e = &mut self.ents[i];
            (e.x, e.y) = (x, y);
            e.home = e.tile();
            e.dir8 = dir8_of(d.0, d.1);
            e.path.clear();
            if walking && !waiting {
                e.path.push((x as i32 + d.0 as i32, y as i32 + d.1 as i32));
                e.anim.walk += dt * pace * 3.4;
                if (d.0 - d.1).abs() > 0.01 {
                    e.anim.face = (d.0 - d.1).signum();
                }
                e.anim.back = d.0 + d.1 < 0.0;
            }
        }
    }

    // ---------------------------------------------------------- bandits

    fn set_upon(&mut self, k: usize) {
        let (from, to) = (self.convoys[k].way.0, self.convoys[k].way.1);
        // nobody by to see it: most fight them off
        if self.convoys[k].members.is_empty() {
            let odds = match self.convoys[k].own.and_then(|id| self.van(id)) {
                Some(v) if v.guard => 0.12,
                Some(_) => 0.5,
                None => 0.35,
            };
            if self.rng.chance(odds) {
                self.convoy_lost(k);
            }
            return;
        }
        let ((x, y), _) = self.convoys[k].place(0.0);
        let pos = (x.round() as i32, y.round() as i32);
        let cold = north(self.convoys[k].way);
        let (what, them) = robbers(self.convoys[k].way);
        let n = if cold {
            2 + (self.sim.sites[4].strength / 40.0) as usize
        } else {
            2 + (self.convoys[k].camels > 2) as usize
        };
        // (a guard sees to one of them)
        let own = self.convoys[k].own.and_then(|id| self.van(id));
        let n = n - own.is_some_and(|v| v.guard) as usize;
        for _ in 0..n {
            if let Some(p) = self.free_near(pos, 3, 6) {
                let id = self.add_mon(what, p, 0);
                let i = self.ents.len() - 1;
                self.ents[i].home = pos;
                self.convoys[k].foes.push(id);
            }
        }
        if self.convoys[k].foes.is_empty() {
            return;
        }
        self.convoys[k].beset = BESET;
        let lead = self.convoys[k].members[0].0;
        if let Some(i) = self.alive(lead) {
            self.ents[i].talk(
                &if matches!(what, "wolf" | "lion") {
                    format!("{them}! Help us!")
                } else {
                    format!("{them}! To us! To us!")
                },
                0xffffffff,
            );
        }
        self.msg(
            &format!(
                "{} have fallen on the caravan from {} to {}!",
                them,
                economy::name(from),
                economy::name(to)
            ),
            C_WARN,
        );
    }

    /// The console's: bandits on the nearest caravan that is there to be seen.
    pub(super) fn ambush_now(&mut self) -> String {
        let far = |c: &Convoy| {
            let (x, y) = c.place(0.0).0;
            self.ents[0].dist(x, y)
        };
        let k = (0..self.convoys.len())
            .filter(|&k| {
                let c = &self.convoys[k];
                !c.water && !c.members.is_empty() && c.over.is_none() && c.beset <= 0.0
            })
            .min_by(|&a, &b| far(&self.convoys[a]).total_cmp(&far(&self.convoys[b])));
        let Some(k) = k else {
            return "! no caravan near".into();
        };
        self.set_upon(k);
        if self.convoys[k].foes.is_empty() {
            "! the guards are too near".into()
        } else {
            "bandits!".into()
        }
    }

    fn beset_tick(&mut self, k: usize, dt: f32) {
        let foes: Vec<u32> = (self.convoys[k].foes.iter().copied())
            .filter(|&id| self.alive(id).is_some())
            .collect();
        let clear = foes.is_empty();
        self.convoys[k].foes = foes;
        self.convoys[k].beset -= dt;
        if clear {
            self.convoys[k].beset = 0.0;
            let ((x, y), _) = self.convoys[k].place(0.0);
            if self.ents[0].dist(x, y) > 18.0 || self.pl.ghost {
                return;
            }
            if self.convoys[k].own.is_some() {
                self.msg("They are beaten off, and thy load is safe.", C_GOOD);
                return;
            }
            let worth = economy::worth(&self.aboard(&self.convoys[k]));
            let gold = (30.0 + worth * 0.04).min(250.0) as i64;
            self.pl.gold += gold;
            self.pl.karma = (self.pl.karma + 100).min(15000);
            let lead = self.convoys[k].members.first().map(|m| m.0);
            if let Some(i) = lead.and_then(|id| self.alive(id)) {
                self.ents[i].talk("We'd have lost the lot. Take this, friend.", 0xffffffff);
            }
            self.sfx_me(sfx::S_COIN);
            self.msg(
                &format!("They are beaten off. The master gives thee {gold} gold."),
                C_GOLD,
            );
            self.touch_ui();
        } else if self.convoys[k].beset <= 0.0 {
            self.convoy_lost(k);
        }
    }

    /// Bandits have all of it.
    fn convoy_lost(&mut self, k: usize) {
        let way = self.convoys[k].way;
        if let Some(id) = self.convoys[k].own {
            let foes = std::mem::take(&mut self.convoys[k].foes);
            self.despawn(&foes);
            let at = self.convoys[k].at / self.convoys[k].end();
            self.convoys[k].beset = 0.0;
            self.convoys[k].delay = 0.0;
            self.convoys[k].over = Some(6.0);
            self.van_robbed(id, at);
            return;
        }
        let v = self.sim.economy.rob(way, 1.0);
        if north(way) {
            self.sim.caravan_lost();
        }
        let foes = std::mem::take(&mut self.convoys[k].foes);
        self.despawn(&foes);
        self.news(
            format!(
                "{} the caravan from {} to {}: {}, all gone.",
                match robbers(way).1 {
                    them @ ("Wolves" | "Lions") => format!("{them} scattered"),
                    them => format!("{them} took"),
                },
                economy::name(way.0),
                economy::name(way.1),
                named(&v)
            ),
            C_WARN,
        );
        if self.convoys[k].hired.take().is_some() {
            self.msg("There is no pay for a caravan lost.", C_WARN);
        }
        self.convoys[k].beset = 0.0;
        self.convoys[k].camels = 0;
        // (the beasts are driven off with their loads)
        let beasts: Vec<u32> = (self.convoys[k].members.iter())
            .map(|m| m.0)
            .filter(|&id| {
                self.alive(id)
                    .is_some_and(|i| matches!(self.ents[i].k, EK::Mon(_)))
            })
            .collect();
        if matches!(beast(way), Beast::Wagon | Beast::OxCart) {
            for i in beasts
                .iter()
                .filter_map(|&id| self.alive(id))
                .collect::<Vec<_>>()
            {
                let (x, y) = self.ents[i].tile();
                let id = self.nid();
                self.corpses.push(Corpse {
                    id,
                    x,
                    y,
                    name: WRECK.into(),
                    items: vec![],
                    gold: 0,
                    t: 120.0,
                    player: false,
                    size: 1.0,
                    color: 0x7a5230ff,
                    look: None,
                    dir8: 0,
                    age: 0.0,
                });
            }
        }
        self.despawn(&beasts);
        self.convoys[k].members.retain(|m| !beasts.contains(&m.0));
        self.convoys[k].over = Some(20.0);
    }

    /// A camel of some caravan is dead: what it carried, for the body. The
    /// rest is trampled, or snatched up and carried off.
    pub(super) fn camel_spoils(&mut self, i: usize, by_player: bool) -> Vec<Item> {
        let id = self.ents[i].id;
        let Some(k) = (self.convoys.iter()).position(|c| c.members.iter().any(|m| m.0 == id))
        else {
            return vec![];
        };
        let left = self.convoys[k].camels.max(1);
        let way = self.convoys[k].way;
        self.convoys[k].members.retain(|m| m.0 != id);
        self.convoys[k].camels = left - 1;
        if let Some(id) = self.convoys[k].own {
            // (one's own beast: the load is in the road, all of it)
            let load = self.van(id).map_or(vec![], |v| v.load.clone());
            let at = self.convoys[k].at / self.convoys[k].end();
            self.convoys[k].over = Some(6.0);
            self.van_robbed(id, at);
            return load.into_iter().map(|(ix, n)| Item::new(ix, n)).collect();
        }
        let v = self.sim.economy.rob(way, 1.0 / left as f32);
        let mut out = vec![];
        for (g, &n) in v.iter().enumerate() {
            let ix = item_idx(SPOILS[g]);
            let size = economy::good_of(&ITEMS[ix]).map_or(1.0, |s| s.1);
            let q = ((n / size) as u32).min(8);
            if q > 0 {
                match out.iter_mut().find(|it: &&mut Item| it.id == ix) {
                    Some(it) => it.qty += q,
                    None => out.push(Item::new(ix, q)),
                }
            }
        }
        if by_player {
            self.pl.karma = (self.pl.karma - 200).max(-15000);
            if self.convoys[k].hired.take().is_some() {
                self.msg("Thou wast paid to guard them.", C_WARN);
            }
            let lead = self.convoys[k].members.first().map(|m| m.0);
            if let Some(j) = lead.and_then(|id| self.alive(id)) {
                self.ents[j].talk("Robber! Take it, then, and be cursed!", 0xffffffff);
            }
        }
        if left == 1 {
            self.convoys[k].over = Some(20.0);
            self.news(
                format!(
                    "The caravan from {} to {} was robbed on the road, and came in with nothing.",
                    economy::name(way.0),
                    economy::name(way.1)
                ),
                C_WARN,
            );
        }
        out
    }

    // ------------------------------------------------------------- talk

    /// What the master of a caravan or a boat says, and what may be asked.
    pub fn cargo_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        if let Some(t) = self.post_talk(id) {
            return Some(t);
        }
        if let Some(t) = (self.street_talk(id))
            .or_else(|| self.halls_talk(id))
            .or_else(|| self.met_talk(id))
            .or_else(|| self.rival_talk(id))
         {
            return Some(t);
        }
        if let Some(t) = self.ferry_talk(id) {
            return Some(t);
        }
        let c = self.convoy_of(id)?;
        let to = economy::name(c.way.1);
        if c.over.is_some() {
            return Some((vec!["\"All of it. Every last crate.\"".into()], vec![]));
        }
        if let Some(v) = c.own.and_then(|id| self.van(id)) {
            let line =
                match (c.beset > 0.0, v.trip.as_ref().is_some_and(|t| t.back)) {
                    (true, _) => "\"Later! Look out!\"".to_string(),
                    (_, true) => format!("\"All sold, and the gold in thy bank. Home to {to}.\""),
                    _ => {
                        format!(
                    "\"Thy goods are safe with me. {to} by {}, if nothing eats the horse.\"",
                    if self.time / DAY % 1.0 < 0.3 { "nightfall" } else { "morning" }
                )
                    }
                };
            return Some((vec![line], vec![]));
        }
        let v = self.aboard(c);
        let mut lines = vec![format!(
            "\"{} for {to}, out of {}.\"",
            {
                let n = named(&v);
                n[..1].to_uppercase() + &n[1..]
            },
            economy::name(c.way.0)
        )];
        let mut asks = vec![];
        if c.beset > 0.0 {
            lines.push("\"Later! Look out!\"".into());
        } else if c.sea.is_some() {
            if self.passage_open(c) {
                lines.push(format!(
                    "\"There's a hammock free, if thou'rt going our way. {PASSAGE} gold, and thou bring'st thy own bread.\""
                ));
                asks.push((
                    format!("Take passage to {to} · {PASSAGE} gp"),
                    format!("passage:{id}"),
                ));
            } else {
                lines.push("\"Two nights out. Not a bad crossing, for the time of year.\"".into());
            }
        } else if c.water {
            lines.push("\"The river does the walking.\"".into());
        } else if let Some(pay) = c.hired {
            lines.push(format!("\"Keep close. {pay} gold when we are in.\""));
        } else if beast(c.way) == Beast::Stag {
            lines.push(
                "\"There is no danger. The wolves come out, and look at the lantern; and then they remember something that they had to do.\"".into(),
            );
        } else if c.at < c.end() * 0.5 {
            let pay = self.guard_pay(c);
            lines.push(format!(
                "\"{} Ride with us to the end, and it is {pay} gold.\"",
                if north(c.way) {
                    "The wolves are bold this year."
                } else if beast(c.way) == Beast::PackOx {
                    "There are lions; one hears them at night, talking it over."
                } else {
                    "The road is not safe."
                }
            ));
            asks.push((
                format!("Ride with them to {to} · {pay} gp"),
                format!("cargo:{id}"),
            ));
        } else {
            lines.push("\"Nearly there, and nobody robbed.\"".into());
        }
        if c.beset <= 0.0 && self.sim.economy.feverish(c.way) {
            lines.push(format!(
                "He is wet through, and shaking. \"It is the dust. They all had it, in {}: the dust.\"",
                economy::name(c.way.0)
            ));
            if self.pl.count(item_idx("curepotion")) >= PHYSIC {
                asks.push((
                    format!("Give them {PHYSIC} cure potions"),
                    format!("physic:{id}"),
                ));
            } else {
                lines.push(format!("({PHYSIC} cure potions would see them right.)"));
            }
        }
        Some((lines, asks))
    }
    /// Medicine for the people of a caravan: the fever stays on the road.
    pub(crate) fn physic_convoy(&mut self, id: u32) {
        let Some(way) = (self.convoy_of(id))
            .filter(|c| c.own.is_none() && c.over.is_none() && c.beset <= 0.0)
            .map(|c| c.way)
            .filter(|&w| self.sim.economy.feverish(w))
        else {
            return;
        };
        if self.pl.ghost || !self.pl.take(item_idx("curepotion"), PHYSIC) {
            return;
        }
        self.sim.economy.cure_way(way);
        self.pl.karma = (self.pl.karma + 120).min(15000);
        self.pl.fame += 40;
        if let Some(i) = self.alive(id) {
            self.ents[i].talk("It was not the dust.", 0xffffffff);
        }
        self.msg(
            &format!(
                "They drink, and sit down by the road a while. The fever will not come to {} with these.",
                economy::name(way.1)
            ),
            C_GOOD,
        );
        self.touch_ui();
    }
    /// Will the ship still take one along?
    fn passage_open(&self, c: &Convoy) -> bool {
        c.sea.is_some_and(|(a, _)| c.at < a.min(12.0)) && c.over.is_none()
    }
    /// Over the sea with the ship: two nights, and in at the other port.
    pub(crate) fn take_passage(&mut self, id: u32) {
        let Some(c) = self.convoy_of(id).filter(|c| self.passage_open(c)) else {
            return;
        };
        let (to, quay) = (c.way.1, *c.road.last().unwrap());
        let i = self.find(id).unwrap_or(0);
        if self.pl.ghost || self.ents[0].dist(self.ents[i].x, self.ents[i].y) > 8.0 {
            self.msg("Thou art too far away.", C_WARN);
            return;
        }
        if self.pl.gold < PASSAGE {
            self.msg("Thou hast not so much gold.", C_WARN);
            return;
        }
        if self.foes_near() {
            self.msg("Not with foes at thy heels.", C_WARN);
            return;
        }
        self.pl.gold -= PASSAGE;
        self.sfx_me(sfx::S_COIN);
        self.win = Win::None;
        self.dev_tp(quay.0, quay.1);
        self.time += DAY * 2.0;
        self.msg(
            &format!(
                "Two nights at sea: salt pork, a fiddle, and more stars than thou hast ever seen. Then gulls, and {}.",
                economy::name(to)
            ),
            C_LORE,
        );
        self.touch_ui();
    }
    fn guard_pay(&self, c: &Convoy) -> i64 {
        let worth = economy::worth(&self.aboard(c));
        (40.0 + (c.end() - c.at) * 0.8 + (worth * 0.02).min(80.0)) as i64
    }
    /// Called to: the caravan waits for the player to come up.
    pub(super) fn hail_convoy(&mut self, id: u32) {
        let c = (self.convoys.iter_mut()).find(|c| c.members.iter().any(|m| m.0 == id));
        if let Some(c) = c {
            c.hail = 8.0;
        }
    }
    /// Agreed: the player rides along.
    pub(crate) fn hire_on(&mut self, id: u32) {
        let Some(k) =
            (self.convoys.iter()).position(|c| c.members.first().map(|m| m.0) == Some(id))
        else {
            return;
        };
        let c = &self.convoys[k];
        if c.water
            || beast(c.way) == Beast::Stag
            || c.own.is_some()
            || c.over.is_some()
            || c.hired.is_some()
            || c.at >= c.end() * 0.5
        {
            return;
        }
        if self.convoys.iter().any(|c| c.hired.is_some()) {
            self.msg("Thou hast given thy word to another caravan.", C_WARN);
            return;
        }
        let pay = self.guard_pay(&self.convoys[k]);
        // (they would not pay for nothing: every other time there is someone)
        let c = &self.convoys[k];
        if c.ambush.is_none() && self.rng.chance(0.5) {
            let c = &self.convoys[k];
            let from = c.at + (c.end() - c.at) * 0.2;
            let to = c.at + (c.end() - c.at) * 0.8;
            let at = from + (to - from) * self.rng.f();
            let road = self.convoys[k].road.clone();
            if self.ambush_spot(&road, at) {
                self.convoys[k].ambush = Some(at);
            }
        }
        self.convoys[k].hired = Some(pay);
        let to = economy::name(self.convoys[k].way.1);
        self.msg(
            &format!("Thou ridest with the caravan to {to}: {pay} gold when it is in. Stay close."),
            C_GOOD,
        );
        self.win = Win::None;
        self.touch_ui();
    }

    /// Those on the way, for the Chronicle.
    pub(super) fn cargo_rows(&self) -> Vec<(&'static str, String, (f32, f32))> {
        (self.convoys.iter())
            .filter(|c| c.over.is_none() && c.at < c.end() && c.own.is_none())
            .filter(|c| self.time > c.leaves() - c.loads())
            .map(|c| {
                let what = match (c.sea.is_some(), c.water) {
                    (true, _) => "Ship",
                    (_, true) => "Boat",
                    _ => beast(c.way).word().1,
                };
                let how = match (c.beset > 0.0, c.at <= 0.0) {
                    _ if c.at_sea() => " · at sea",
                    (true, _) => " · beset",
                    (_, true) => " · loading",
                    _ => "",
                };
                let ill = if self.sim.economy.feverish(c.way) {
                    " · 🤒 fever aboard"
                } else {
                    ""
                };
                (
                    match (c.sea.is_some(), c.water) {
                        (true, _) => "🚢",
                        (_, true) => "⛵",
                        _ => beast(c.way).word().0,
                    },
                    format!(
                        "{what}, {} to {}: {}{how}{ill}",
                        economy::name(c.way.0),
                        economy::name(c.way.1),
                        named(&self.sim.economy.cargo(c.way))
                    ),
                    c.place(0.0).0,
                )
            })
            .collect()
    }
    /// Has it been so long that this one is in the market already?
    #[cfg(test)]
    fn way_ends(w: Way) -> f32 {
        (w.2 + economy::Economy::way_days(w) as i64) as f32 * DAY
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{TOWN, VELA};
    use crate::economy::{TOWN_NAMES, VILLAGE};
    use crate::sim::Sim;

    /// In Chang'an, at the dawn of a day, with nothing in wait for anyone.
    fn china() -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        (g.ents[0].x, g.ents[0].y) = (118.0, 1004.0);
        g.time = DAY * 3.01;
        g.update(1.0 / 30.0);
        for c in g.convoys.iter_mut() {
            c.ambush = None;
        }
        g
    }
    /// The first caravan by road, the player beside it as it leaves.
    fn beside(g: &mut Game) -> Way {
        beside_at(g, 0.03)
    }
    fn beside_at(g: &mut Game, part: f32) -> Way {
        let k = (0..g.convoys.len())
            .find(|&k| !g.convoys[k].water && g.convoys[k].way.2 == 3)
            .expect("a caravan today");
        let c = &g.convoys[k];
        let (way, n) = (c.way, c.end() * part);
        let at = c.road[n as usize];
        g.time = c.leaves() + n / c.pace();
        stand(g, at);
        g.update(1.0 / 30.0);
        way
    }
    fn stand(g: &mut Game, at: (i32, i32)) {
        (g.ents[0].x, g.ents[0].y) = (at.0 as f32, at.1 as f32);
        g.ents[0].path.clear();
    }
    fn of(g: &Game, w: Way) -> &Convoy {
        (g.convoys.iter().find(|c| c.way == w && c.own.is_none())).expect("still going")
    }

    #[test]
    fn everything_sent_is_on_a_road_or_a_river_and_in_on_time() {
        let mut g = china();
        assert!(g.convoys.len() > 5, "{}", g.convoys.len());
        assert!(g.convoys.iter().any(|c| c.water));
        for c in &g.convoys {
            assert!(c.leaves() + c.end() / c.pace() < Game::way_ends(c.way));
            assert!(economy::worth(&g.sim.economy.cargo(c.way)) > 0.0);
        }
        // (but for the ships, which lie in port for passengers)
        let rows = g.cargo_rows();
        assert!(
            rows.iter().all(|r| r.1.starts_with("Ship")),
            "nobody else before light"
        );
        g.time += DAY * 0.4;
        g.update(1.0 / 30.0);
        assert!(!g.cargo_rows().is_empty());
    }

    #[test]
    fn a_caravan_is_walked_with_to_the_other_end_for_pay() {
        let mut g = china();
        let w = beside(&mut g);
        let lead = of(&g, w).members[0].0;
        assert!(of(&g, w).members.len() >= 3, "master, camel, drover");
        g.win = Win::Ctx(lead);
        let (lines, asks) = g.cargo_talk(lead).unwrap();
        assert!(lines[0].contains(TOWN_NAMES[w.1]), "{lines:?}");
        let gold = g.pl.gold;
        g.ui_cmd(&asks[0].1);
        let pay = of(&g, w).hired.expect("hired");
        g.convoys.iter_mut().for_each(|c| c.ambush = None);
        let (a, had) = (of(&g, w).at, g.sim.economy.cargo(w));
        for _ in 0..30 * 400 {
            let Some(c) = g.convoys.iter().find(|c| c.way == w) else {
                break;
            };
            let p = c.place(0.0).0;
            stand(&mut g, (p.0 as i32, p.1 as i32));
            g.update(1.0 / 30.0);
            g.convoys.iter_mut().for_each(|c| c.ambush = None);
            if g.pl.gold > gold {
                break;
            }
        }
        assert_eq!(g.pl.gold, gold + pay);
        assert!(of(&g, w).at > a + 40.0);
        assert_eq!(g.sim.economy.cargo(w), had, "all of it with them");
    }

    #[test]
    fn a_feverish_caravan_is_heard_and_can_be_cured() {
        let mut g = china();
        let way = beside(&mut g);
        let lead = of(&g, way).members[0].0;
        let cure = item_idx("curepotion");
        g.pl.pack.push(Item::new(cure, 3));
        // (a sound one wants nothing)
        let physic = format!("physic:{lead}");
        let asked = |g: &Game| g.cargo_talk(lead).unwrap().1.iter().any(|a| a.1 == physic);
        assert!(!asked(&g));
        g.ui_cmd(&physic);
        assert_eq!(g.pl.count(cure), 3);
        for l in g.sim.economy.road.iter_mut() {
            l.fever = (l.from, l.to, l.sent) == way;
        }
        assert!(asked(&g));
        assert!(g.cargo_rows().iter().any(|r| r.1.contains("fever")));
        let mut heard = false;
        for _ in 0..(COUGH as i32 + 2) * 30 {
            g.update(1.0 / 30.0);
            heard |= g
                .ents
                .iter()
                .any(|e| e.id == lead && e.say.text.contains("cough"));
        }
        assert!(heard);
        g.ui_cmd(&physic);
        assert_eq!(g.pl.count(cure), 1);
        assert!(!asked(&g) && !g.sim.economy.feverish(way));
    }

    #[test]
    fn bandits_beaten_off_are_paid_for_and_left_alone_take_it_all() {
        for help in [true, false] {
            let mut g = china();
            let w = beside_at(&mut g, 0.5);
            let k = g.convoys.iter().position(|c| c.way == w).unwrap();
            let gold = g.pl.gold;
            g.set_upon(k);
            assert!(g.convoys[k].beset > 0.0);
            let at = g.convoys[k].at;
            if help {
                for id in g.convoys[k].foes.clone() {
                    let i = g.alive(id).unwrap();
                    g.kill_mon(i, true);
                }
                g.update(1.0 / 30.0);
                assert!(g.pl.gold > gold);
                // (not a step back for having stopped)
                assert!((of(&g, w).at - at).abs() < 0.5);
                for _ in 0..60 {
                    g.update(1.0 / 30.0);
                }
                assert!(of(&g, w).at > at, "and on they go");
                assert!(economy::worth(&g.sim.economy.cargo(w)) > 0.0);
            } else {
                for _ in 0..30 * 62 {
                    // (whoever else may come to help, they are not beaten)
                    for id in g.convoys[k].foes.clone() {
                        let i = g.alive(id).unwrap();
                        g.ents[i].hp = g.ents[i].mhp;
                    }
                    g.update(1.0 / 30.0);
                }
                assert_eq!(g.sim.economy.cargo(w), [0.0; economy::GOODS]);
                assert!(g.sim.events.iter().any(|e| e.1.contains("Bandits took")));
            }
        }
    }

    #[test]
    fn a_robbed_camel_gives_up_its_load_and_the_market_never_sees_it() {
        let mut g = china();
        let w = beside(&mut g);
        let (camels, had) = (of(&g, w).camels, g.sim.economy.cargo(w));
        let karma = g.pl.karma;
        for _ in 0..camels {
            let c = of(&g, w);
            let i = (c.members.iter())
                .filter_map(|m| g.alive(m.0))
                .find(|&i| matches!(g.ents[i].k, EK::Mon(_)))
                .unwrap();
            g.kill_mon(i, true);
        }
        assert_eq!(g.sim.economy.cargo(w), [0.0; economy::GOODS]);
        assert!(had.iter().sum::<f32>() > 0.0);
        assert!(g.corpses.iter().any(|c| !c.items.is_empty()));
        assert!(g.pl.karma <= karma - 200 * camels as i32);
        for _ in 0..30 * 22 {
            g.update(1.0 / 30.0);
        }
        assert!(!g.convoys.iter().any(|c| c.way == w));
    }

    #[test]
    fn a_ship_takes_one_over_the_sea_and_back() {
        let mut g = china();
        let mut gold = 1000;
        g.pl.gold = gold;
        for (from, to) in [(PORT, VELA), (VELA, PORT)] {
            // (a ship goes most days)
            let way = (0..6)
                .find_map(|_| {
                    let w = (g.convoys.iter())
                        .find(|c| (c.way.0, c.way.1) == (from, to) && c.at <= 0.0)
                        .map(|c| c.way);
                    if w.is_none() {
                        g.time = (Sim::day(g.time) + 1) as f32 * DAY + 5.0;
                        g.update(1.0 / 30.0);
                    }
                    w
                })
                .expect("a ship");
            let berth = of(&g, way).road[0];
            g.dev_tp(berth.0, berth.1);
            g.time = of(&g, way).leaves() - 20.0;
            g.update(1.0 / 30.0);
            assert_eq!(g.trade_town(), Some(from));
            let id = of(&g, way).members[0].0;
            assert!(g.cargo_boat(id).is_some());
            assert!(g
                .find(id)
                .is_some_and(|i| g.ents[0].dist(g.ents[i].x, g.ents[i].y) <= 5.0));
            let (_, asks) = g.cargo_talk(id).unwrap();
            let day = Sim::day(g.time);
            for e in g.ents.iter_mut().skip(1) {
                if matches!(e.k, EK::Mon(_)) {
                    e.dead = true;
                }
            }
            g.ui_cmd(&asks[0].1);
            gold -= PASSAGE;
            assert_eq!(g.pl.gold, gold);
            assert_eq!(Sim::day(g.time), day + 2);
            g.update(1.0 / 30.0);
            assert_eq!(g.trade_town(), Some(to));
        }
    }

    #[test]
    fn in_the_north_wagons_go_and_wolves_may_take_them() {
        let mut g = china();
        let town = g.map.city_mid(TOWN);
        stand(&mut g, town);
        g.update(1.0 / 30.0);
        assert!(g.convoys.len() >= 3 && g.convoys.iter().all(|c| north(c.way)));
        let k = (0..g.convoys.len())
            .find(|&k| g.convoys[k].way.0.max(g.convoys[k].way.1) >= VILLAGE)
            .expect("one that goes some way");
        let w = g.convoys[k].way;
        let c = &g.convoys[k];
        let at = c.road[c.road.len() / 2];
        g.time = c.leaves() + c.end() * 0.5 / c.pace();
        stand(&mut g, at);
        g.convoys.iter_mut().for_each(|c| c.ambush = None);
        g.update(1.0 / 30.0);
        let ids = of(&g, w).members.clone();
        assert!(ids.len() >= 3, "a carter, a wagon, a drover");
        assert_eq!(g.cargo_boat(ids[1].0), Some(2 << 8));
        assert_eq!(g.cargo_boat(ids[0].0), None);
        let (trade, k) = (
            g.sim.trade,
            g.convoys.iter().position(|c| c.way == w).unwrap(),
        );
        g.set_upon(k);
        let foe = of(&g, w).foes[0];
        let i = g.alive(foe).unwrap();
        assert!(matches!(g.ents[i].k, EK::Mon(m) if MONS[m].id == "wolf"));
        for _ in 0..30 * 62 {
            g.update(1.0 / 30.0);
        }
        assert_eq!(g.sim.economy.cargo(w), [0.0; economy::GOODS]);
        assert!(g.sim.trade < trade - 8.0);
        assert!(g
            .sim
            .events
            .iter()
            .any(|e| e.1.contains("Wolves scattered")));
        assert!(g.corpses.iter().any(|c| c.name == WRECK));
    }

    #[test]
    fn ponies_go_to_hrimland_and_oxen_round_the_lake() {
        use crate::economy::{DZIMBA, HAJAR, HARG, HRAFN, MILH, SAMAKI, ZHURR};
        for (from, to, pic, foe) in [
            (HRAFN, TOWN, Some(crate::bake::road::PONY), "wolf"),
            (SKARV, HRAFN, Some(crate::bake::road::SLEDGE), "wolf"),
            (HARG, ZHURR, Some(crate::bake::road::MAMMOTH), "bonehound"),
            (MILH, HAJAR, None, "nomad"),
            (HAJAR, DZIMBA, None, "nomad"),
            (SAMAKI, DZIMBA, Some(crate::bake::road::PACKOX), "lion"),
        ] {
            let mut g = china();
            let at = g.map.city_mid(from);
            stand(&mut g, at);
            g.sim.economy.troubles.clear();
            // (one goes most days)
            let w = (0..8)
                .find_map(|_| {
                    let w = (g.convoys.iter())
                        .map(|c| c.way)
                        .find(|w| (w.0, w.1) == (from, to));
                    if w.is_none() {
                        g.time = (Sim::day(g.time) + 1) as f32 * DAY + 5.0;
                    }
                    g.update(1.0 / 30.0);
                    w
                })
                .expect("somebody goes");
            let c = of(&g, w);
            let clear =
                |r: i32| (c.road.len() / 3..c.road.len()).find(|&n| !g.near_guarded(c.road[n], r));
            // (from Hajar to the gate there are guards all the way)
            let wild = clear(9).or(clear(7));
            assert_eq!(wild.is_none(), from == HAJAR);
            let n = wild.unwrap_or(c.road.len() / 3);
            let at = c.road[n];
            let then = c.leaves() + n as f32 / c.pace();
            assert!(
                c.leaves() + c.end() / c.pace() < Game::way_ends(w),
                "in by night"
            );
            g.time = then;
            stand(&mut g, at);
            g.convoys.iter_mut().for_each(|c| c.ambush = None);
            g.update(1.0 / 30.0);
            let ids = of(&g, w).members.clone();
            assert!(ids.len() >= 3, "{from} {to}");
            assert_eq!(g.cargo_boat(ids[1].0), pic.map(|k| 2 << 8 | k));
            let (lines, asks) = g.cargo_talk(ids[0].0).unwrap();
            assert!(
                lines[0].contains(TOWN_NAMES[from])
                    && ([HRAFN, HARG].contains(&from) || asks.len() == 1),
                "{lines:?}"
            );
            if wild.is_none() {
                continue;
            }
            let k = g.convoys.iter().position(|c| c.way == w).unwrap();
            g.set_upon(k);
            let i = g.alive(of(&g, w).foes[0]).unwrap();
            assert!(matches!(g.ents[i].k, EK::Mon(m) if MONS[m].id == foe));
        }
    }

    #[test]
    fn a_ship_is_out_of_sight_on_the_open_sea() {
        let mut g = china();
        let w = (g.convoys.iter().find(|c| c.sea.is_some()).expect("a ship")).way;
        g.time = of(&g, w).leaves() + DAY;
        g.update(1.0 / 30.0);
        assert!(of(&g, w).at_sea());
        let rows = g.cargo_rows();
        assert!(rows.iter().any(|r| r.1.contains("at sea")), "{rows:?}");
        let (x, y) = of(&g, w).road[of(&g, w).at as usize];
        stand(&mut g, (x, y));
        g.update(1.0 / 30.0);
        assert!(of(&g, w).members.is_empty());
    }

    #[test]
    fn out_of_china_there_are_no_caravans_and_a_save_brings_them_back() {
        let mut g = china();
        let w = beside(&mut g);
        let at = of(&g, w).at;
        let save = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&save));
        h.update(1.0 / 30.0);
        assert!((of(&h, w).at - at).abs() < 2.0);
        let ids: Vec<u32> = of(&g, w).members.iter().map(|m| m.0).collect();
        let town = g.map.town;
        stand(&mut g, ((town.0 + town.2) / 2, (town.1 + town.3) / 2));
        g.update(1.0 / 30.0);
        // (the North has its own)
        assert!(!g.convoys.iter().any(|c| c.way.0 < TOWN));
        assert!(ids.iter().all(|&id| g.alive(id).is_none()));
    }

    #[test]
    fn the_elves_have_their_own_beasts_and_fear_nothing() {
        use crate::economy::{HAVEN, VALE, WOOD};
        let mut g = china();
        let town = g.map.town;
        stand(&mut g, ((town.0 + town.2) / 2, (town.1 + town.3) / 2));
        let mut seen = std::collections::BTreeSet::new();
        for day in 3..12 {
            g.time = DAY * (day as f32 + 0.01);
            // (nobody has whistled at a swan)
            g.sim.economy.troubles.clear();
            for _ in 0..12 {
                g.update(1.0 / 30.0);
            }
            for c in &g.convoys {
                if [c.way.0, c.way.1]
                    .iter()
                    .any(|t| (VALE..=HAVEN).contains(t))
                {
                    assert!(beast(c.way) == Beast::Stag && !c.water);
                    assert!(c.ambush.is_none() && c.road.len() > 25, "{:?}", c.way);
                    seen.insert((c.way.0.min(c.way.1), c.way.0.max(c.way.1)));
                }
            }
        }
        let all = [(TOWN, VALE), (TOWN, WOOD), (VALE, HAVEN), (WOOD, HAVEN)];
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), all);
        let k = (g.convoys.iter())
            .position(|c| beast(c.way) == Beast::Stag)
            .unwrap();
        let (w, at) = (g.convoys[k].way, g.convoys[k].end() * 0.2);
        g.time = g.convoys[k].leaves() + at / g.convoys[k].pace();
        let p = g.convoys[k].road[at as usize];
        stand(&mut g, p);
        g.update(1.0 / 30.0);
        let lead = of(&g, w).members[0].0;
        let (lines, asks) = g.cargo_talk(lead).unwrap();
        assert!(asks.is_empty(), "{lines:?} {asks:?}");
        g.hire_on(lead);
        assert!(of(&g, w).hired.is_none());
    }
}
