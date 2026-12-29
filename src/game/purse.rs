//! What is in a town's purse (`economy::Town::gold`), as it is to be seen in
//! its streets.
//!
//! - In a **rich** town a money-changer has set up his table, who knows how
//!   it stands with the purses of the other towns, and there are bales and
//!   chests in the street that there was no more room for.
//! - In a **poor** one somebody sits on a mat with a bowl, and a stall stands
//!   empty; and by a board with all its debts nailed on it is the town's
//!   steward, to whom one may **lend**. It is paid back into the bank, and a
//!   tenth over, once the town is on its feet.
//!
//! Like the rebels at their barricade (`game/troubles.rs`) they are there
//! while the player is near and follow from the economy's own numbers;
//! nothing of them is saved.
use super::*;
use crate::bake::P_ERG;
use crate::economy::{self, name, BACK, POOR, RICH};
use crate::sim::DAY;

const SEEN: f32 = 26.0;
const UNSEEN: f32 = 34.0;
/// what may be lent at a time
const LOANS: [i64; 3] = [500, 2000, 10_000];

const TABLE: usize = P_ERG + 26;
const BALES: usize = P_ERG + 27;
const STALL: usize = P_ERG + 28;
const MAT: usize = P_ERG + 29;
const BOARD: usize = P_ERG + 30;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who {
    Changer,
    Beggar,
    Steward,
    /// a thing, and which
    Thing(usize),
}
/// The street of the one town the player is in, dressed by its purse.
#[derive(Default)]
pub struct Street {
    /// the town, and whether it is rich or poor
    pub of: Option<(usize, bool)>,
    pub ents: Vec<(u32, Who)>,
    /// so long until it is looked at again
    wait: f32,
    /// the day somebody last put something in the bowl
    alms: i64,
}

/// Rich or poor, if it is either; `was` it so, it takes a little more to
/// change it (or a table would come and go with every caravan).
fn standing(w: f32, was: Option<bool>) -> Option<bool> {
    match was {
        Some(true) if w > RICH - 0.2 => Some(true),
        Some(false) if w < POOR + 0.15 => Some(false),
        _ if w >= RICH => Some(true),
        _ if w < POOR => Some(false),
        _ => None,
    }
}

impl Game {
    fn street(&self, id: u32) -> Option<Who> {
        (self.street.ents.iter()).find(|e| e.0 == id).map(|e| e.1)
    }
    pub(super) fn in_street(&self, id: u32) -> bool {
        self.street(id).is_some()
    }
    /// The picture of a thing that stands there, as `cargo_boat` has them.
    pub(super) fn street_prop(&self, id: u32) -> Option<usize> {
        match self.street(id)? {
            Who::Thing(k) => Some(5 << 8 | (k - 256)),
            _ => None,
        }
    }
    /// Who answers for a thing: whoever is by it.
    pub(super) fn street_voice(&self, id: u32) -> u32 {
        let Some(Who::Thing(k)) = self.street(id) else {
            return id;
        };
        let by = match k {
            TABLE | BALES => Who::Changer,
            MAT => Who::Beggar,
            _ => Who::Steward,
        };
        (self.street.ents.iter())
            .find(|e| e.1 == by)
            .map_or(id, |e| e.0)
    }

    pub(super) fn purse_tick(&mut self, dt: f32) {
        // what has been paid back goes into the bank
        let paid = std::mem::take(&mut self.sim.economy.paid);
        if paid >= 1.0 {
            self.pl.bank_gold += paid as i64;
            self.msg(
                &format!("{paid:.0} gold has been paid back into thy bank."),
                C_GOLD,
            );
            self.touch_ui();
        }
        self.street.wait -= dt;
        if self.street.wait > 0.0 {
            return;
        }
        self.street.wait = 0.7;
        let (px, py) = self.ents[0].tile();
        let t = self.map.trade_town(px, py).filter(|&t| {
            let (x, y) = self.map.city_mid(t);
            let far = self.ents[0].dist(x as f32, y as f32);
            far < if self.street.ents.is_empty() {
                SEEN
            } else {
                UNSEEN
            }
        });
        let now = t.and_then(|t| {
            let was = self.street.of.filter(|o| o.0 == t).map(|o| o.1);
            Some((t, standing(self.sim.economy.wealth(t), was)?))
        });
        if now == self.street.of {
            return;
        }
        let gone: Vec<u32> = self.street.ents.drain(..).map(|e| e.0).collect();
        if matches!(self.win, Win::Ctx(id) if gone.contains(&id)) {
            self.win = Win::None;
        }
        self.despawn(&gone);
        self.street.of = now;
        if let Some((t, rich)) = now {
            self.street_show(t, rich);
        }
    }

    /// Open places about the middle of a town, one for each group.
    pub(super) fn street_spots(&self, t: usize, n: usize) -> Vec<(i32, i32)> {
        let (cx, cy) = self.map.city_mid(t);
        let mut out: Vec<(i32, i32)> = vec![];
        for r in 2..20i32 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r || out.len() == n {
                        continue;
                    }
                    let (x, y) = (cx + dx, cy + dy);
                    // (room for one to stand by, and for others to go by)
                    let open = (-1..=2).all(|b| {
                        (-1..=2).all(|a| {
                            let (x, y) = (x + a, y + b);
                            self.map.passable(x, y)
                                && self.map.reach[idx(x, y)]
                                && self.map.obj(x, y) == 0
                                && self.map.building_at(x, y).is_none()
                        })
                    });
                    let clear = |p: &(i32, i32)| (p.0 - x).abs().max((p.1 - y).abs()) >= 5;
                    let post = |p: &super::troubles::Post| clear(&p.spot);
                    if open && out.iter().all(clear) && self.posts.iter().all(post) {
                        out.push((x, y));
                    }
                }
            }
        }
        out
    }

    fn street_show(&mut self, t: usize, rich: bool) {
        let spots = self.street_spots(t, 3);
        let put = |g: &mut Game, what: Who, name: &str, (x, y): (i32, i32)| {
            let id = g.nid();
            let mut e = Ent::new(id, EK::Npc(V_FOLK), name.into(), x, y, 500);
            e.look = (crate::world::hash(x, y, t as u32 + 901) * 4096.0) as u32 | 1;
            g.ents.push(e);
            g.street.ents.push((id, what));
        };
        let own = |names: [&'static str; 11]| names[economy::land_of(t)];
        let at = |k: usize| spots.get(k).copied();
        if rich {
            if let Some((x, y)) = at(0) {
                put(self, Who::Thing(TABLE), "a money-changer's table", (x, y));
                let who = own([
                    "Master Qian",
                    "Senhor Baltazar",
                    "Aldous Pennyweight",
                    "Seth Jagat",
                    "Ezra the changer",
                    "Crassus Minor",
                    "Hallbera Ring-hand",
                    "Uncle Mardoch",
                    "Baba Zuberi",
                    "Ninniel Weighs-the-Rain",
                    "Mother Kopek",
                ]);
                put(self, Who::Changer, who, (x - 1, y));
            }
            for k in 1..3 {
                if let Some(p) = at(k) {
                    put(self, Who::Thing(BALES), "bales and chests", p);
                }
            }
        } else {
            if let Some((x, y)) = at(0) {
                put(self, Who::Thing(BOARD), "the board of debts", (x, y));
                let who = own([
                    "Under-prefect Kong",
                    "Treasurer Dona Inácia",
                    "Reeve Godric",
                    "Munshi Lal",
                    "Shaykha Bilqis",
                    "Quaestor Fabia",
                    "Lawspeaker Hild",
                    "Qadi Yunan",
                    "Elder Mwanaisha",
                    "Faelar, who was asked to",
                    "Bailiff Skarn, who writes small",
                ]);
                put(self, Who::Steward, who, (x + 1, y));
            }
            if let Some((x, y)) = at(1) {
                put(self, Who::Thing(MAT), "a mat and a bowl", (x, y));
                put(self, Who::Beggar, "a beggar", (x, y - 1));
            }
            if let Some(p) = at(2) {
                put(self, Who::Thing(STALL), "an empty stall", p);
            }
        }
    }

    /// What they say, and what may be asked.
    pub(super) fn street_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let who = self.street(id)?;
        let (t, _) = self.street.of?;
        let e = &self.sim.economy;
        let list = |f: &dyn Fn(f32) -> bool| {
            let v: Vec<String> = economy::towns_of(economy::region_of(t))
                .into_iter()
                .filter(|&o| o != t && f(e.wealth(o)))
                .map(name)
                .collect();
            match v.split_last() {
                None => None,
                Some((l, [])) => Some(l.clone()),
                Some((l, rest)) => Some(format!("{} and {l}", rest.join(", "))),
            }
        };
        let day = crate::sim::Sim::day(self.time);
        Some(match who {
            Who::Changer => {
                let mut lines =
                    vec!["\"I change money. I do not make it; people ask.\"".to_string()];
                lines.push(match list(&|w| w >= RICH * 0.85) {
                    Some(v) => format!(
                        "\"Where is there gold to be had? Here. And in {v}. They pay over the price there, and do not look at the scales.\""
                    ),
                    None => "\"There is no gold anywhere just now but here. Sell to us, friend.\"".into(),
                });
                if let Some(v) = list(&|w| w < POOR) {
                    lines.push(format!(
                        "\"I take no notes on {v}. But one buys cheap there. One feels a little ashamed, and one buys cheap.\""
                    ));
                }
                (lines, vec![])
            }
            Who::Beggar if self.street.alms == day + 1 => (
                vec!["\"Thou hast been already. I do keep accounts.\"".into()],
                vec![],
            ),
            Who::Beggar => (
                vec![
                    "\"I had that stall. It was a good stall; one could have eaten off it. One did.\""
                        .into(),
                    "\"I am not begging. I am resting, next to a bowl.\"".into(),
                ],
                [5, 50]
                    .into_iter()
                    .filter(|&n| self.pl.gold >= n)
                    .map(|n| (format!("Put {n} gp in the bowl"), format!("purse:alms:{id}:{n}")))
                    .collect(),
            ),
            Who::Steward => {
                let (town, par) = (&e.towns[t], e.towns[t].gold / e.wealth(t));
                let mut lines = vec![if town.gold < 0.0 {
                    format!(
                        "\"We owe {} gold, up and down the roads. It is all on the board. The nails are borrowed.\"",
                        round(-town.gold)
                    )
                } else {
                    format!(
                        "\"There are {} gold in the chest, and there should be {}. One can hear the difference when one walks past it.\"",
                        round(town.gold),
                        round(par)
                    )
                }];
                if town.owed > 0.0 {
                    lines.push(format!(
                        "\"And {:.0} of what we owe is thine. I say it over at night.\"",
                        town.owed
                    ));
                }
                lines.push(
                    "\"If somebody were to lend us a little, it would go back to their bank with a tenth on top, once we are on our feet.\""
                        .into(),
                );
                let asks = LOANS
                    .into_iter()
                    .filter(|&n| self.pl.gold >= n)
                    .map(|n| (format!("Lend them {n} gp"), format!("purse:lend:{id}:{n}")))
                    .collect();
                (lines, asks)
            }
            Who::Thing(_) => (vec!["There is nobody by it.".into()], vec![]),
        })
    }

    pub(crate) fn purse_cmd(&mut self, what: &str, id: u32, n: i64) {
        let (Some(who), Some((t, _))) = (self.street(id), self.street.of) else {
            return;
        };
        let near = (self.alive(id))
            .is_some_and(|i| self.ents[0].dist(self.ents[i].x, self.ents[i].y) <= 6.0);
        if !near || self.pl.ghost || self.pl.gold < n {
            return;
        }
        match (what, who) {
            ("alms", Who::Beggar) if [5, 50].contains(&n) => {
                self.pl.gold -= n;
                self.sim.economy.towns[t].gold += n as f32;
                self.pl.karma = (self.pl.karma + 5 + n as i32 / 2).min(15000);
                self.street.alms = (self.time / DAY).floor() as i64 + 1;
                self.sfx_me(sfx::S_COIN);
                self.msg("He looks at it; and moves the bowl a little to one side, so that it is out of the wind.", C_LORE);
            }
            ("lend", Who::Steward) if LOANS.contains(&n) => {
                self.pl.gold -= n;
                self.sim.economy.lend(t, n as f32);
                self.pl.fame += (n / 50) as i32;
                self.pl.karma = (self.pl.karma + (n / 40) as i32).min(15000);
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    &format!(
                        "Lent to {}: {n} gold. {:.0} will come back to thy bank, a little at a time, when the town has it.",
                        name(t),
                        n as f32 * BACK
                    ),
                    C_GOLD,
                );
            }
            _ => return,
        }
        self.touch_ui();
    }
}

/// "12,400": as it would be said, and no nearer.
fn round(v: f32) -> String {
    let n = ((v / 100.0).round() * 100.0).max(0.0) as i64;
    if n >= 1000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{DUSKHOLD, DZIMBA, FOUNDED, TOWN};

    fn at(t: usize, wealth: f32) -> Game {
        let mut g = Game::new(640);
        g.create("Purse", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        in_town(&mut g, t, wealth);
        g
    }
    fn in_town(g: &mut Game, t: usize, wealth: f32) {
        let (x, y) = g.map.city_mid(t);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        let par = g.sim.economy.towns[t].gold / g.sim.economy.wealth(t);
        g.sim.economy.towns[t].gold = par * wealth;
        g.purse_tick(1.0);
    }
    fn who(g: &Game, w: Who) -> Option<u32> {
        (g.street.ents.iter()).find(|e| e.1 == w).map(|e| e.0)
    }

    #[test]
    fn every_town_has_room_for_its_purse_to_be_seen() {
        let mut g = at(TOWN, 1.0);
        for seed in [640, 1997] {
            if seed != 640 {
                g = Game::new(seed);
                g.create("Purse", false, 0, "warrior", [0, 0, 0]);
            }
            for t in 0..FOUNDED {
                assert_eq!(g.street_spots(t, 3).len(), 3, "{seed} {}", name(t));
                in_town(&mut g, t, 2.5);
                assert!(who(&g, Who::Changer).is_some(), "{seed} {}", name(t));
                in_town(&mut g, t, -0.2);
                assert!(who(&g, Who::Changer).is_none());
                assert!(who(&g, Who::Steward).is_some(), "{seed} {}", name(t));
                in_town(&mut g, t, 1.0);
                assert!(g.street.ents.is_empty() && g.street.of.is_none());
            }
        }
    }

    #[test]
    fn a_town_is_lent_to_and_pays_it_back() {
        let mut g = at(DUSKHOLD, -0.3);
        g.pl.gold = 2600;
        let id = who(&g, Who::Steward).unwrap();
        assert_eq!(g.street_voice(who(&g, Who::Thing(BOARD)).unwrap()), id);
        let (lines, asks) = g.cargo_talk(id).unwrap();
        assert!(lines[0].contains("We owe"), "{lines:?}");
        assert_eq!(asks.len(), 2, "what he can afford: {asks:?}");
        let i = g.alive(id).unwrap();
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x + 1.0, g.ents[i].y);
        g.ui_cmd(&asks[1].1);
        assert_eq!(g.pl.gold, 600);
        assert_eq!(g.sim.economy.towns[DUSKHOLD].owed, 2200.0);
        // (kept in a save)
        let mut h = Game::new(640);
        assert!(h.load(&g.save()));
        assert_eq!(h.sim.economy.towns[DUSKHOLD].owed, 2200.0);
        // and all of it comes back in time
        let bank = g.pl.bank_gold;
        for _ in 0..400 {
            let day = g.sim.economy.day;
            g.sim.economy.run_to(day + 1);
            g.purse_tick(0.0);
        }
        assert_eq!(g.pl.bank_gold, bank + 2200);
        assert_eq!(g.sim.economy.towns[DUSKHOLD].owed, 0.0);
    }

    #[test]
    fn a_coin_in_the_bowl_once_a_day_and_news_for_whoever_sells() {
        let mut g = at(DZIMBA, 0.1);
        g.pl.gold = 100;
        let id = who(&g, Who::Beggar).unwrap();
        let i = g.alive(id).unwrap();
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x + 1.0, g.ents[i].y);
        let karma = g.pl.karma;
        g.ui_cmd(&format!("purse:alms:{id}:50"));
        assert!(g.pl.gold == 50 && g.pl.karma > karma);
        assert!(g.street_talk(id).unwrap().1.is_empty());
        in_town(&mut g, DZIMBA, 3.0);
        let id = who(&g, Who::Changer).unwrap();
        let hajar = economy::HAJAR;
        g.sim.economy.towns[hajar].gold = -100.0;
        let (lines, _) = g.street_talk(id).unwrap();
        assert!(
            lines
                .iter()
                .any(|l| l.contains("no notes") && l.contains("Hajar")),
            "{lines:?}"
        );
    }
}
