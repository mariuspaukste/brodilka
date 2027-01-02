//! What the council of a town has settled on, and what a fever does to a town,
//! as one walks through it (`economy/polity.rs`, `council.rs`, `fever.rs`).
//!
//! - **Banners** of the house that rules hang in the middle of every town.
//! - When its **gates are shut** to the fever a pole stands at each road out of
//!   it, a fire of herbs burns by it, and two of the guard look at whoever comes.
//! - A council that **pays for medicine** has a table of it in the street.
//! - In a **fever** there is a yellow flag with a bell on it; when it is bad a
//!   cart goes round. Houses are shut up, a few or a good many, and their windows
//!   dark; and those who are ill keep their beds all day (`rounds.rs`).
//!
//! - A town at **war** has stakes in its square; one that has taken in **refugees**
//!   has them there, with what they could carry; and one with an enemy has three
//!   **strangers**, of whom one is a spy (`wars.rs`): he has not looked at the
//!   banners, and tells one wrong who rules.
//!
//! Like the money-changer (`purse.rs`) all of it is there while the player is in
//! the town, and follows from the economy's numbers; nothing of it is saved.
use super::*;
use crate::bake::{as_pic, P_HALLS};
use crate::economy::council::{PHYSIC, QUARANTINE};
use crate::economy::polity::{EMBARGO, HOUSES, N_HOUSES, WAR};
use crate::economy::war::SPY_AGAIN;
use crate::economy::{by_water, name};
use crate::world::hash;

/// how far from the middle of a town it is still dressed
const FAR: f32 = 75.0;
/// the cart comes out when so many are ill, and goes in when so few are
const CART: (f32, f32) = (0.2, 0.12);
/// the most gates that are manned
const GATES: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hung {
    Banner,
    Gate,
    Fire,
    Flag,
    Cart,
    Table,
    Guard,
    Carter,
    Healer,
    Stakes,
    Barrow,
    Refugee,
    /// which of the three
    Stranger(usize),
    /// (`mystery.rs`)
    Place(usize),
    Witness(usize),
}
use Hung::*;
/// What the street of the town is dressed for.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    town: usize,
    rules: usize,
    shut: bool,
    physic: bool,
    fever: bool,
    cart: bool,
    war: bool,
    refugees: bool,
    /// which of the strangers is the spy, if there are any
    spy: Option<usize>,
    /// what is to be found out here about a fever
    case: bool,
}
#[derive(Default)]
pub struct Halls {
    of: Option<Look>,
    pub ents: Vec<(u32, Hung)>,
    /// the share of the town one is in that is ill
    pub ill: f32,
    wait: f32,
}

impl Game {
    fn hung(&self, id: u32) -> Option<Hung> {
        (self.halls.ents.iter()).find(|e| e.0 == id).map(|e| e.1)
    }
    pub(super) fn in_halls(&self, id: u32) -> bool {
        self.hung(id).is_some()
    }
    /// The picture of a thing that stands there, as `cargo_boat` has them.
    pub(super) fn halls_prop(&self, id: u32) -> Option<usize> {
        let k = match self.hung(id)? {
            Banner => self.halls.of?.rules,
            Gate => N_HOUSES,
            Fire => 5,
            Flag => 6,
            Cart => 7,
            Table => 8,
            Stakes => 9,
            Barrow => 10,
            Place(k) => 11 + k,
            _ => return None,
        };
        Some(as_pic(P_HALLS + k))
    }
    /// What one sees in it who only looks on (`crow.rs`).
    pub(super) fn halls_seen(&self, id: u32) -> Option<(&'static str, &'static str)> {
        Some(match self.hung(id)? {
            Gate | Guard => ("The gate is shut", "Whoever comes has to put out their tongue."),
            Fire | Banner | Flag => return None,
            Cart | Carter => ("The cart has come round", "He does not knock. He rings, and waits, and looks at his boots."),
            Table | Healer => ("Medicine, at the council's cost", "One takes it with one's eyes shut."),
            Stakes => ("Stakes in the square", "They were somebody's fence. Before that they were an orchard."),
            Barrow | Refugee => ("People from elsewhere", "They have brought a door. There is no house to it now."),
            Stranger(_) => ("A stranger", "Sells buttons. Has been looking at the walls."),
            Place(_) | Witness(_) => return None,
        })
    }
    /// Is the house at (x, y) shut up for the fever?
    pub(crate) fn shut_up(&self, x: i32, y: i32) -> bool {
        self.halls.ill > 0.0
            && self.map.building_at(x, y).is_some_and(|b| {
                let b = &self.map.buildings[b];
                hash(b.x, b.y, 0x5e1c) < 0.12 + self.halls.ill * 1.7
            })
    }
    /// Is this one of those who are in bed with it? (Whoever keeps a shop goes
    /// on keeping it: somebody has to.)
    pub(super) fn poorly(&self, i: usize) -> bool {
        let e = &self.ents[i];
        self.halls.ill > 0.0
            && matches!(e.k, EK::Npc(V_FOLK | V_VILLAGER))
            && hash(e.id as i32, 7, 0x5e1d) < 0.1 + self.halls.ill * 1.5
            && self.map.trade_town(e.home.0, e.home.1) == self.halls.of.map(|o| o.town)
    }

    pub(super) fn halls_tick(&mut self, dt: f32) {
        self.halls.wait -= dt;
        if self.halls.wait > 0.0 {
            return;
        }
        self.halls.wait = 0.9;
        self.halls_dress();
    }
    /// See how the town one is in stands, and dress it so.
    pub fn halls_dress(&mut self) {
        let t = self.trade_town().filter(|&t| {
            let (x, y) = self.map.city_mid(t);
            self.ents[0].dist(x as f32, y as f32) < FAR
        });
        let e = &self.sim.economy;
        let ill = t.map_or(0.0, |t| e.ill(t));
        // (the windows are nailed up in every street of it, however far out:
        // Velaquara is long)
        self.halls.ill = self.trade_town().map_or(0.0, |t| e.ill(t));
        let now = t.map(|t| {
            let had = self.halls.of.is_some_and(|o| o.town == t && o.cart);
            Look {
                town: t,
                rules: e.polity.halls[t].rules,
                shut: e.council(t) == QUARANTINE,
                physic: e.council(t) == PHYSIC,
                fever: ill > 0.0,
                cart: ill > if had { CART.1 } else { CART.0 },
                war: e.war_of(t).is_some(),
                refugees: e.strife().shelter[t] > e.day,
                spy: ((e.neighbours(t).iter()).any(|&o| matches!(e.tie(t, o), EMBARGO | WAR))
                    && e.day - e.strife().caught[t] >= SPY_AGAIN)
                    .then(|| {
                        (hash(t as i32, (e.day / SPY_AGAIN) as i32, 0x5b1e) * 3.0) as usize % 3
                    }),
                case: self.case_stands(t),
            }
        });
        if now == self.halls.of {
            return;
        }
        let gone: Vec<u32> = self.halls.ents.drain(..).map(|e| e.0).collect();
        if matches!(self.win, Win::Ctx(id) if gone.contains(&id)) {
            self.win = Win::None;
        }
        self.despawn(&gone);
        self.halls.of = now;
        if let Some(o) = now {
            self.halls_show(o);
        }
    }
    fn halls_put(&mut self, what: Hung, called: &str, at: (i32, i32), turned: bool) {
        let id = self.nid();
        let k = if what == Guard { V_GUARD } else { V_FOLK };
        let mut e = Ent::new(id, EK::Npc(k), called.into(), at.0, at.1, 500);
        e.look = (hash(at.0, at.1, 0x4a11) * 4096.0) as u32 | 1;
        e.anim.face = if turned { -1.0 } else { 1.0 };
        self.ents.push(e);
        self.halls.ents.push((id, what));
    }
    /// Places for sixteen things. (The first three open ones are the purse's:
    /// `purse.rs`; and where there are no more, as under the mountain, any
    /// corner will do that nobody has to squeeze by.)
    fn halls_spots(&self, t: usize) -> Vec<(i32, i32)> {
        let open = self.street_spots(t, 19);
        let mut out: Vec<(i32, i32)> = open.iter().copied().skip(3).collect();
        let (cx, cy) = self.map.city_mid(t);
        for r in 2..24i32 {
            for (dx, dy) in (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy))) {
                if out.len() >= 16 {
                    return out;
                }
                let (x, y) = (cx + dx, cy + dy);
                let clear = |p: &(i32, i32)| (p.0 - x).abs().max((p.1 - y).abs()) >= 3;
                if dx.abs().max(dy.abs()) == r
                    && (-1..=1).all(|b| (-1..=1).all(|a| self.map.passable(x + a, y + b)))
                    && self.map.reach[idx(x, y)]
                    && self.map.obj(x, y) == 0
                    && out.iter().chain(open.iter().take(3)).all(clear)
                    && self.posts.iter().all(|p| clear(&p.spot))
                {
                    out.push((x, y));
                }
            }
        }
        out
    }
    fn halls_show(&mut self, o: Look) {
        let mut spots = self.halls_spots(o.town).into_iter();
        let banner = format!("the banner of {}", HOUSES[o.rules].name);
        for turned in [false, true] {
            if let Some(at) = spots.next() {
                self.halls_put(Banner, &banner, at, turned);
            }
        }
        if o.fever {
            if let Some(at) = spots.next() {
                self.halls_put(Flag, "the fever flag", at, false);
            }
        }
        if o.physic {
            if let Some((x, y)) = spots.next() {
                self.halls_put(Table, "a table of medicine", (x, y), false);
                self.halls_put(Healer, "a healer", (x - 1, y), false);
            }
        }
        if o.cart {
            if let Some((x, y)) = spots.next() {
                self.halls_put(Cart, "a cart with a sheet over it", (x, y), false);
                self.halls_put(Carter, "the man with the cart", (x + 1, y), false);
            }
        }
        if o.war {
            if let Some(at) = spots.next() {
                self.halls_put(Stakes, "stakes", at, false);
            }
        }
        if o.refugees {
            if let Some((x, y)) = spots.next() {
                self.halls_put(Barrow, "a barrow, with a door on it", (x, y), false);
                self.halls_put(Refugee, "a refugee", (x + 1, y), false);
                self.halls_put(Refugee, "a refugee", (x, y + 1), true);
            }
        }
        if o.spy.is_some() {
            let at: Vec<(i32, i32)> = spots.by_ref().take(3).collect();
            if at.len() == 3 {
                for (k, at) in at.into_iter().enumerate() {
                    self.halls_put(Stranger(k), "a stranger", at, k == 1);
                }
            }
        }
        if o.case {
            for k in 0..3 {
                if let Some((x, y)) = spots.next() {
                    self.halls_put(Place(k), mystery::PLACES[k].1, (x, y), false);
                }
            }
            for k in 0..3 {
                if let Some(at) = spots.next() {
                    self.halls_put(Witness(k), mystery::WITNESSES[k], at, k == 1);
                }
            }
        }
        if o.shut {
            for (at, dir) in self.gates_of(o.town) {
                self.gate_show(at, dir);
            }
        }
    }
    /// Where the roads leave a town, and which way they go there.
    fn gates_of(&mut self, t: usize) -> Vec<((i32, i32), (i32, i32))> {
        let mut out: Vec<((i32, i32), (i32, i32))> = vec![];
        for o in self.sim.economy.neighbours(t) {
            if by_water(t, o) || out.len() == GATES {
                continue;
            }
            let road = self.goods_road((t, o, 0));
            let k = (0..road.len().saturating_sub(1)).find(|&k| {
                let (x, y) = road[k];
                self.map.city_away(t, x, y) >= 1 && self.map.building_at(x, y).is_none()
            });
            let Some(k) = k else { continue };
            let (p, q) = (road[k], road[k + 1]);
            if out
                .iter()
                .all(|g| (g.0 .0 - p.0).abs().max((g.0 .1 - p.1).abs()) > 6)
            {
                out.push((p, (q.0 - p.0, q.1 - p.1)));
            }
        }
        out
    }
    fn gate_show(&mut self, (x, y): (i32, i32), dir: (i32, i32)) {
        let free = |g: &Game, (x, y): (i32, i32)| {
            g.map.passable(x, y) && g.map.obj(x, y) == 0 && g.map.building_at(x, y).is_none()
        };
        // (the pole is made to reach over the road from its south or east side)
        let turned = dir.0.abs() < dir.1.abs();
        let by = |n: i32, on: i32| {
            if turned {
                (x + n, y + on)
            } else {
                (x + on, y + n)
            }
        };
        let at = |g: &Game, v: &[(i32, i32)]| v.iter().map(|v| by(v.0, v.1)).find(|&p| free(g, p));
        if let Some(p) = at(self, &[(1, 0), (2, 0), (1, 1), (2, 1), (1, -1)]) {
            self.halls_put(Gate, "a shut gate", p, turned);
        }
        if let Some(p) = at(self, &[(2, 2), (1, 2), (2, 3), (-2, 2)]) {
            self.halls_put(Fire, "a fire of herbs", p, false);
        }
        for v in [[(2, -1), (1, -2), (2, -2)], [(-1, 0), (-2, 0), (-1, 1)]] {
            if let Some(p) = at(self, &v) {
                self.halls_put(Guard, "a guard at the gate", p, v[0].0 < 0);
            }
        }
    }

    pub(crate) fn spy_cmd(&mut self, t: usize, k: usize) {
        let there = self.halls.ents.iter().any(|e| e.1 == Stranger(k));
        if let Some(o) = self.halls.of.filter(|o| o.town == t && there) {
            self.spy_named(t, o.spy == Some(k));
            self.halls_dress();
        }
    }
    /// What there is to say of it, or to read on it.
    pub(super) fn halls_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let what = self.hung(id)?;
        let t = self.halls.of?.town;
        let e = &self.sim.economy;
        let hall = &e.polity.halls[t];
        let house = &HOUSES[hall.rules];
        let mut lines = match what {
            Banner => vec![
                format!("The banner of {}, who rule in {}.", house.name, name(t))
                    .replace("the Guild, who rule in", "the Guild, which rules in"),
                format!("They want {}.", house.creed),
            ],
            Gate | Guard => vec![
                "\"Put out thy tongue. Farther. ...No, I do not know what I am looking for, either. Go in.\"".into(),
                "\"It is for the fever. Carts are let through when nobody on them coughs; so nobody on them breathes.\"".into(),
            ],
            Fire => vec!["Rue, and sage, and something that was a cat. It is said to help.".into()],
            Flag => vec!["A yellow flag, and a bell. One rings it when the cart is to come to the door.".into()],
            Cart | Carter => vec![
                "\"I come when they ring. I was a baker. It is the same hours.\"".into(),
                "\"Do not lift the sheet. They are neighbours of thine, or they are not; and either way.\"".into(),
            ],
            Stakes => vec!["Stakes, with the bark on. They were a fence; and before that, an orchard.".into()],
            Barrow | Refugee => vec![
                "\"We had a house. That is the door of it. One feels foolish; but it is a good door.\"".into(),
                "\"They say here that we may stay till it is over. They did not say what.\"".into(),
            ],
            // (two of them have eyes in their heads)
            Stranger(k) => {
                let spy = self.halls.of?.spy == Some(k);
                let who = if spy {
                    (hall.rules + 1 + k % (N_HOUSES - 1)) % N_HOUSES
                } else {
                    hall.rules
                };
                let rule = if who == 0 { "rules" } else { "rule" };
                let asks = [
                    "How many go on watch of a night, dost thou know? I sleep badly.",
                    "Is there a back way to the granary? I am fond of granaries.",
                    "Does that gate shut all the way? I only ask because of the draught.",
                ][k % 3];
                vec![
                    format!("\"I have been here a week. {} {rule} here; one sees that at once. I sell buttons.\"", cap(HOUSES[who].name)),
                    format!("\"{asks}\""),
                ]
            }
            Place(k) => vec![mystery::PLACES[k].2.into()],
            Witness(k) => {
                vec![e.case().map_or(String::new(), |c| format!("\"{}\"", c.says(k)))]
            }
            Table | Healer => vec![
                "\"The council pays. Take it with water. If there is no water, take it with thy eyes shut.\"".into(),
                "\"We grind all night. My arm goes round by itself now; at supper, too.\"".into(),
            ],
        };
        let mut asks = vec![("How the council stands".into(), format!("city:{t}"))];
        match what {
            Stranger(k) => {
                asks = vec![("Guard! This one is a spy!".into(), format!("spy:{t}:{k}"))]
            }
            Place(k) => asks = vec![("Look into it".into(), format!("case:look:{k}"))],
            Witness(k) => asks = vec![("Bear it in mind".into(), format!("case:hear:{k}"))],
            Flag | Healer if e.case_at(t).is_some() => {
                lines.extend(e.fever_said(t));
                let ask = "Where did it come from?".into();
                asks.insert(0, (ask, format!("case:ask:{t}")));
            }
            Stakes | Barrow | Refugee => lines.extend(e.war_said(t)),
            _ => lines.extend(e.fever_said(t)),
        }
        Some((lines, asks))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::council::Seat;
    use crate::economy::fever::FEVER;
    use crate::economy::{FOUNDED, TOWN};

    fn at(g: &mut Game, t: usize) {
        let (x, y) = g.map.city_mid(t);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.halls_dress();
    }
    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Hall", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g
    }
    fn settle(g: &mut Game, t: usize, on: usize) {
        g.sim.economy.seats[t] = Seat {
            on,
            until: g.sim.economy.day + 99,
            advised: false,
        };
    }
    fn n(g: &Game, w: Hung) -> usize {
        g.halls.ents.iter().filter(|e| e.1 == w).count()
    }

    #[test]
    fn every_town_hangs_out_its_banners_and_has_gates_to_shut() {
        let mut g = game();
        for t in 0..FOUNDED {
            at(&mut g, t);
            assert_eq!(n(&g, Banner), 2, "{}", name(t));
            let rules = g.sim.economy.polity.halls[t].rules;
            let id = g.halls.ents[0].0;
            assert_eq!(g.cargo_boat(id), Some(as_pic(P_HALLS + rules)));
            let (lines, asks) = g.cargo_talk(id).unwrap();
            assert!(lines[0].contains(HOUSES[rules].name) && asks[0].1 == format!("city:{t}"));
            settle(&mut g, t, QUARANTINE);
            g.halls_dress();
            let roads = (g.sim.economy.neighbours(t).into_iter()).any(|o| !by_water(t, o));
            assert_eq!(n(&g, Gate) > 0, roads, "{}", name(t));
            assert!(n(&g, Guard) >= n(&g, Gate), "{}", name(t));
            // (nobody stands in the road)
            for p in g.gates_of(t) {
                let on = |e: &(u32, Hung)| g.ents[g.alive(e.0).unwrap()].tile() == p.0;
                assert!(!g.halls.ents.iter().any(on), "{}", name(t));
            }
        }
        // and all of it is gone when one has gone
        let had: Vec<u32> = g.halls.ents.iter().map(|e| e.0).collect();
        (g.ents[0].x, g.ents[0].y) = (2.0, 2.0);
        g.halls_dress();
        assert!(
            g.halls.ents.is_empty(),
            "{:?} {:?}",
            g.trade_town(),
            g.halls.of
        );
        assert!(had.iter().all(|&id| g.alive(id).is_none()));
    }

    #[test]
    fn a_fever_shuts_the_houses_and_empties_the_street() {
        let mut g = game();
        let out = |g: &Game| (1..g.ents.len()).filter(|&i| g.poorly(i)).count();
        let shut = |g: &Game, t: usize| {
            (g.map.buildings.iter())
                .filter(|b| g.map.trade_town(b.x, b.y) == Some(t))
                .filter(|b| g.shut_up(b.x, b.y))
                .count()
        };
        at(&mut g, TOWN);
        assert_eq!((out(&g), shut(&g, TOWN), n(&g, Flag)), (0, 0, 0));
        g.sim.economy.begin((FEVER, TOWN, TOWN), 0);
        settle(&mut g, TOWN, PHYSIC);
        g.halls_dress();
        let few = (out(&g), shut(&g, TOWN));
        assert_eq!((n(&g, Flag), n(&g, Cart), n(&g, Table)), (1, 0, 1));
        g.sim.economy.fevers[TOWN].ill = 0.35;
        g.halls_dress();
        let many = (out(&g), shut(&g, TOWN));
        assert_eq!(n(&g, Cart), 1);
        println!("{few:?} {many:?}");
        assert!(
            many.0 > few.0 && many.1 > few.1 && few.1 > 0,
            "{few:?} {many:?}"
        );
        // it is as it was when the fever has gone
        g.sim.economy.troubles.clear();
        g.halls_dress();
        assert_eq!((out(&g), shut(&g, TOWN), n(&g, Flag)), (0, 0, 0));
    }

    #[test]
    fn one_of_three_strangers_has_not_looked_at_the_banners() {
        for right in [true, false] {
            let mut g = game();
            at(&mut g, TOWN);
            assert_eq!((n(&g, Stakes), n(&g, Stranger(0))), (0, 0));
            let e = &mut g.sim.economy;
            e.polity.strife.wars.push(crate::economy::war::War {
                a: TOWN,
                b: 7,
                score: 0.0,
                since: 0,
            });
            e.polity.strife.shelter[TOWN] = e.day + 5;
            g.halls_dress();
            assert_eq!((n(&g, Stakes), n(&g, Barrow), n(&g, Refugee)), (1, 1, 2));
            let rules = HOUSES[g.sim.economy.polity.halls[TOWN].rules].name;
            let who: Vec<u32> = (0..3)
                .map(|k| g.halls.ents.iter().find(|e| e.1 == Stranger(k)).unwrap().0)
                .collect();
            let knows = |g: &Game, id: u32| g.cargo_talk(id).unwrap().0[0].contains(&cap(rules));
            let liars: Vec<u32> = who.iter().copied().filter(|&id| !knows(&g, id)).collect();
            assert_eq!(liars.len(), 1);
            let id = who
                .into_iter()
                .find(|&id| (id == liars[0]) == right)
                .unwrap();
            let (gold, was) = (g.pl.gold, g.sim.economy.standing(TOWN));
            let cmd = g.cargo_talk(id).unwrap().1[0].1.clone();
            g.ui_cmd(&cmd);
            assert_eq!(g.pl.gold > gold, right);
            assert_eq!(g.sim.economy.standing(TOWN) > was, right);
            assert_eq!(n(&g, Stranger(0)), 0, "gone, for some days");
        }
    }

    #[test]
    fn it_can_be_played_through() {
        let mut g = game();
        g.w = 390.0;
        g.h = 780.0;
        at(&mut g, TOWN);
        g.sim.economy.begin((FEVER, TOWN, TOWN), 0);
        g.sim.economy.fevers[TOWN].ill = 0.4;
        settle(&mut g, TOWN, QUARANTINE);
        for k in 0..400 {
            g.update(0.05);
            if k % 40 == 0 {
                g.render();
            }
        }
        for (id, _) in g.halls.ents.clone() {
            g.win = Win::Ctx(id);
            assert!(g.ui_json().contains("city:"));
        }
    }
}
