//! What goes wrong in China (`economy::KINDS`), where one can walk up to it.
//!
//! - **Rebels** across a road: a barricade, their captain and his men, half
//!   way between the two towns. Pay them, or fight them, and the road opens.
//! - **A relief officer** by his stall, in a town in trouble, who says what
//!   is wanted: bread in a drought, logs for the dyke in a flood. Bring it
//!   and it is over the sooner, and he pays.
//! - A **fever** is not over for one basket of potions: each that the officer
//!   is brought goes to the sickest, and takes some of it away
//!   (`economy/fever.rs`); he takes as many as one has.
//! - The **sky** over a flood and over the sea in a storm is as it should be.
//!
//! Like the caravans, they are there while the player is near, and follow
//! from the economy's own list; nothing of them is saved.
use super::*;
use crate::economy::fever::FEVER;
use crate::economy::{
    name, region_of, Key, Trouble, DUSKHOLD, DZIMBA, FLOOD, HAJAR, HARG, HAVEN, HRAFN, HURRICANE,
    KANAK, KARAK, KILN, KINDS, MILH, OSTIA, ROMA, SAMAKI, SHABWA, SKARV, SNOW, STORMS, SURYA, TOWN,
    VALE, VELA, VILLAGE, WOOD, ZAFARAN, ZHURR,
};
use crate::sim::DAY;

const SEEN: f32 = 30.0;
const UNSEEN: f32 = 38.0;
/// what the rebels want for going home
const TOLL: i64 = 250;
/// what the merchants give whoever drives them off
const THANKS: i64 = 220;

pub struct Post {
    pub key: Key,
    pub spot: (i32, i32),
    /// the way the road goes there
    dir: (i32, i32),
    /// the one who talks first, then the thing they stand by, then the rest
    pub ents: Vec<u32>,
    /// it has come to blows
    pub fight: bool,
}

impl Game {
    /// The rebels or the officer that someone is one of, while they stand.
    pub fn post_of(&self, id: u32) -> Option<&Post> {
        (self.posts.iter()).find(|p| !p.fight && p.ents.contains(&id))
    }
    /// Who answers for a thing they stand by: the captain for his barricade,
    /// the officer for his stall. (Anyone else for themselves.)
    pub(super) fn post_voice(&self, id: u32) -> u32 {
        (self.posts.iter())
            .find(|p| p.ents.get(1) == Some(&id) && p.ents[0] != 0)
            .map_or(id, |p| p.ents[0])
    }
    /// The picture of a thing they stand by.
    pub(super) fn post_prop(&self, id: u32) -> Option<usize> {
        let p = self.posts.iter().find(|p| p.ents.get(1) == Some(&id))?;
        Some(if KINDS[p.key.0].camp {
            crate::bake::china::C_BARRICADE
        } else {
            crate::bake::china::C_RELIEF
        })
    }
    /// What it is about.
    fn trouble(&self, key: Key) -> Option<Trouble> {
        (self.sim.economy.troubles.iter().copied()).find(|t| t.key == key)
    }

    pub(super) fn troubles_tick(&mut self) {
        let (px, py) = self.ents[0].tile();
        let here = self.map.trade_region(px, py);
        // what is over is cleared away
        for k in (0..self.posts.len()).rev() {
            let key = self.posts[k].key;
            if here != Some(region_of(key.1)) || self.trouble(key).is_none() {
                let ids = std::mem::take(&mut self.posts[k].ents);
                self.despawn(&ids);
                self.posts.remove(k);
            }
        }
        for t in self.sim.economy.troubles.clone() {
            if here != Some(region_of(t.key.1)) {
                continue;
            }
            let stands = t.kind().camp || t.kind().help.is_some();
            if stands && !self.posts.iter().any(|p| p.key == t.key) {
                if let Some((spot, dir)) = self.post_spot(t.key) {
                    self.posts.push(Post {
                        key: t.key,
                        spot,
                        dir,
                        ents: vec![],
                        fight: false,
                    });
                }
            }
        }
        for k in 0..self.posts.len() {
            let (x, y) = self.posts[k].spot;
            let away = self.ents[0].dist(x as f32, y as f32);
            if self.posts[k].ents.is_empty() {
                if away < SEEN {
                    self.post_show(k);
                }
            } else if away > UNSEEN {
                let ids = std::mem::take(&mut self.posts[k].ents);
                self.despawn(&ids);
                self.posts[k].fight = false;
            } else if KINDS[self.posts[k].key.0].camp {
                self.rebels_tick(k);
            }
        }
    }

    /// Where: on the road, clear of the guards; or by the road's end, in the
    /// middle of the town.
    fn post_spot(&mut self, key: Key) -> Option<((i32, i32), (i32, i32))> {
        let (kind, a, b) = key;
        if KINDS[kind].camp {
            let road = self.goods_road((a, b, 0));
            let n = road.len();
            // about the middle of the road, clear of the guards if it can
            // be, and in the open, to be seen
            let mid = [8, 5, 2].into_iter().find_map(|far| {
                (n / 5..n * 4 / 5)
                    .filter(|&k| {
                        let (x, y) = road[k];
                        self.map.obj(x, y) == 0
                            && self.map.t[idx(x, y)] != T_BRIDGE
                            && !self.near_guarded(road[k], far)
                    })
                    .min_by_key(|&k| {
                        let (x, y) = road[k];
                        let hid = (-2..=4)
                            .flat_map(|dy| (-2..=4).map(move |dx| (x + dx, y + dy)))
                            .filter(|&(x, y)| self.map.obj(x, y) != 0)
                            .count();
                        hid * 4 + k.abs_diff(n / 2)
                    })
            })?;
            let (p, q) = (road[mid], road[mid + 1]);
            return Some((p, (q.0 - p.0, q.1 - p.1)));
        }
        // (every city has a road to some other, but Velaquara: there it is by
        // the harbour)
        let end = if a == VELA {
            self.map.city_mid(a)
        } else {
            let to = match a {
                2 => 0,
                TOWN => VILLAGE,
                VILLAGE | KARAK | HRAFN | VALE | WOOD => TOWN,
                HAVEN => WOOD,
                SKARV => HRAFN,
                HARG | KILN => ZHURR,
                ZHURR => HARG,
                DUSKHOLD => KARAK,
                SURYA => KANAK,
                KANAK | SHABWA => SURYA,
                ROMA => OSTIA,
                OSTIA => ROMA,
                ZAFARAN => MILH,
                MILH | SAMAKI => {
                    if a == MILH {
                        HAJAR
                    } else {
                        DZIMBA
                    }
                }
                HAJAR => MILH,
                DZIMBA => SAMAKI,
                _ => 2,
            };
            *self.goods_road((a, to, 0)).first()?
        };
        let spot = (2..10i32).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (end.0 + dx, end.1 + dy)))
                .find(|&(x, y)| {
                    (x - end.0).abs().max((y - end.1).abs()) == r
                        && [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|d| {
                            let (x, y) = (x + d.0, y + d.1);
                            self.map.passable(x, y)
                                && self.map.reach[idx(x, y)]
                                && self.map.building_at(x, y).is_none()
                                && self.map.obj(x, y) == 0
                        })
                })
        })?;
        Some((spot, (1, 0)))
    }

    fn post_show(&mut self, k: usize) {
        let Post { key, spot, dir, .. } = self.posts[k];
        let (x, y) = spot;
        let mut ids = vec![];
        let mut put = |g: &mut Game, name: &str, kind: EK, at: (i32, i32), hp: i32, turned| {
            let id = g.nid();
            let mut e = Ent::new(id, kind, name.into(), at.0, at.1, hp);
            if matches!(kind, EK::Npc(_)) {
                let h = crate::world::hash(at.0, at.1, key.0 as u32 + 77);
                e.look = (h * 4096.0) as u32 | 1;
            }
            e.anim.face = if turned { -1.0 } else { 1.0 };
            g.ents.push(e);
            ids.push(id);
        };
        // (a barricade is across the road, whichever way that goes)
        let turned = dir.0.abs() < dir.1.abs();
        if KINDS[key.0].camp {
            let k = key.1 + key.2 & 3;
            let (who, man, m) = match region_of(key.1) {
                0 => {
                    let captain = ["Fang", "Huang", "Zhu", "Lin"][k];
                    (format!("Rebel captain {captain}"), "a rebel", "bandit")
                }
                1 => {
                    let who = ["Black Hob", "Meg Thorn", "Long Wat", "Redcap Nan"][k];
                    (who.to_string(), "an outlaw", "bandit")
                }
                2 => {
                    let who = ["Bhawani", "Thakur Singh", "Kalua", "Phulmati"][k];
                    (who.to_string(), "a dacoit", "dacoit")
                }
                _ => {
                    let who = ["Aghilas", "Tin Hinan", "Bakka", "Uncle Amastan"][k];
                    (who.to_string(), "a raider", "nomad")
                }
            };
            let near = |g: &mut Game, r: (i32, i32)| g.free_near(spot, r.0, r.1).unwrap_or(spot);
            let at = near(self, (1, 2));
            put(self, &who, EK::Npc(V_FOLK), at, 500, false);
            put(self, "a barricade", EK::Npc(V_FOLK), spot, 500, turned);
            for _ in 0..3 {
                let at = near(self, (1, 3));
                let m = mon_idx(m);
                put(self, man, EK::Mon(m), at, MONS[m].hp, false);
            }
        } else {
            let man = [
                "Wen",
                "Song",
                "Pei",
                "Du",
                "Dona Rosa",
                "Reeve Aldith",
                "Steward Osric",
                "Goodwife Ansa",
                "Borin the tallyman",
                "Diwan Hari",
                "Pandit Madhu",
                "Shaykh Umar",
                "Aedile Cornelia",
                "Harbourmaster Varro",
                "Sigrid Two-Ledgers",
                "Lady Yasmin of the Wells",
                "Haddu the salt-reeve",
                "Old Anir",
                "Chief Steward Tapiwa",
                "Mama Asha",
                "Ilvar the patient",
                "Rowan-in-the-Leaves",
                "Shipmistress Elowyn",
                "Boatswain Gro",
                "Torvald the Small",
                "Bailiff Yolanta",
                "Dunya's aunt Praskovya",
            ][key.1];
            put(
                self,
                &if key.1 >= TOWN {
                    man.to_string()
                } else if key.1 == VELA {
                    format!("{man} of the Relief")
                } else {
                    format!("Relief officer {man}")
                },
                EK::Npc(V_FOLK),
                (x + 1, y + 1),
                500,
                false,
            );
            put(self, "the relief stall", EK::Npc(V_FOLK), spot, 500, false);
        }
        self.posts[k].ents = ids;
    }

    fn rebels_tick(&mut self, k: usize) {
        let men: Vec<usize> = (self.posts[k].ents.iter().skip(2))
            .filter_map(|&id| self.alive(id))
            .collect();
        if !self.posts[k].fight {
            // a blow struck, or one about to be, is answer enough
            let aim = self.ents[0].combat.target;
            let hit = men
                .iter()
                .any(|&i| self.ents[i].hp < self.ents[i].mhp || self.ents[i].id == aim);
            if hit || men.len() < 3 {
                self.rebels_rise(k);
            }
        } else if men.is_empty() {
            let key = self.posts[k].key;
            self.pl.gold += THANKS;
            self.pl.karma = (self.pl.karma + 200).min(15000);
            self.pl.fame += 100;
            self.sfx_me(sfx::S_COIN);
            self.msg(
                &format!("They are beaten. The merchants of both towns send thee {THANKS} gold."),
                C_GOLD,
            );
            self.trouble_over(key);
        }
    }
    /// It comes to blows: the captain is one of those to be fought.
    fn rebels_rise(&mut self, k: usize) {
        if self.posts[k].fight {
            return;
        }
        self.posts[k].fight = true;
        let lead = self.posts[k].ents[0];
        if let Some(i) = self.alive(lead) {
            let m = mon_idx("bandit");
            let e = &mut self.ents[i];
            e.k = EK::Mon(m);
            (e.hp, e.mhp) = (110, 110);
            e.talk("Cut them down!", 0xffffffff);
            // (he counts among the men, and nobody is left to talk)
            self.posts[k].ents[0] = 0;
            self.posts[k].ents.push(lead);
        }
        let pid = self.ents[0].id;
        for id in self.posts[k].ents.clone().into_iter().skip(2) {
            if let Some(i) = self.alive(id) {
                self.ents[i].home = self.ents[i].tile();
                if !self.pl.ghost {
                    self.ents[i].combat.target = pid;
                }
            }
        }
        if matches!(self.win, Win::Ctx(id) if self.posts[k].ents.contains(&id)) {
            self.win = Win::None;
        }
        self.msg("They take up their arms!", C_WARN);
        self.touch_ui();
    }
    fn trouble_over(&mut self, key: Key) {
        if let Some(s) = self.sim.economy.end(key) {
            self.news(s, C_LORE);
        }
        self.touch_ui();
    }

    // ------------------------------------------------------------- talk

    /// What a rebel captain or a relief officer says, and what may be asked.
    pub(super) fn post_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let p = self.post_of(id)?;
        let t = self.trouble(p.key)?;
        let (_, a, b) = p.key;
        if KINDS[p.key.0].camp {
            return Some((
                vec![
                    if region_of(a) == 3 {
                        format!(
                            "\"No camels from {} to {}. These were our wells before they were anybody's road.\"",
                            name(a),
                            name(b)
                        )
                    } else if a >= TOWN {
                        format!(
                            "\"No wagons from {} to {}. The Shadow had our farms, and the lords sent us nothing.\"",
                            name(a),
                            name(b)
                        )
                    } else {
                        format!(
                            "\"No carts from {} to {}. Not while the tax men take the seed corn.\"",
                            name(a),
                            name(b)
                        )
                    },
                    format!("\"{TOLL} gold would see us home for the winter.\""),
                ],
                vec![
                    (format!("Give them {TOLL} gp"), format!("trouble:pay:{id}")),
                    ("Clear the road!".into(), format!("trouble:fight:{id}")),
                ],
            ));
        }
        let (item, n) = t.kind().help?;
        let ix = item_idx(item);
        let have = self.pl.count(ix);
        let what = &ITEMS[ix].name;
        let left = t.until - self.sim.economy.day;
        if p.key.0 == FEVER {
            let mut lines = vec![
                format!(
                    "\"{}\"",
                    self.sim.economy.fever_said(a).unwrap_or_default()
                ),
                format!(
                    "\"It will be {left} more day{} as we are. Every {n} {what}s go to the {n} worst houses, and I pay {}. Bring as many as thou canst; or sell them to the alchemist, it is all one.\"",
                    if left == 1 { "" } else { "s" },
                    Self::relief_pay(item, n)
                ),
            ];
            let mut asks = vec![];
            if have >= n {
                asks.push((format!("Give {n} {what}s"), format!("trouble:give:{id}")));
            } else if have > 0 {
                lines.push(format!("\"Thou hast {have}. It wants {n}.\""));
            }
            return Some((lines, asks));
        }
        let mut lines = vec![
            format!("\"{}\"", t.said_in(a).unwrap_or_default()),
            format!(
                "\"Bring me {n} {what} and we'll be over it tomorrow, not in {left} days. I pay {}.\"",
                Self::relief_pay(item, n)
            ),
        ];
        let mut asks = vec![];
        if have >= n {
            asks.push((format!("Give {n} {what}"), format!("trouble:give:{id}")));
        } else if have > 0 {
            lines.push(format!("\"Thou hast {have}. It wants {n}.\""));
        }
        Some((lines, asks))
    }
    fn relief_pay(item: &str, n: u32) -> i64 {
        let worth = ITEMS[item_idx(item)].price as i64 * n as i64;
        // (potions are asked for over and over: a fair price, and no prize)
        if item == "curepotion" {
            worth * 6 / 5
        } else {
            worth * 3 / 2 + 80
        }
    }
    pub(crate) fn trouble_cmd(&mut self, what: &str, id: u32) {
        let Some(k) = (self.posts.iter()).position(|p| !p.fight && p.ents.contains(&id)) else {
            return;
        };
        let key = self.posts[k].key;
        match what {
            "fight" if KINDS[key.0].camp => self.rebels_rise(k),
            "pay" if KINDS[key.0].camp => {
                if self.pl.gold < TOLL {
                    self.msg("Thou hast not so much gold.", C_WARN);
                    return;
                }
                self.pl.gold -= TOLL;
                self.sfx_me(sfx::S_COIN);
                self.win = Win::None;
                self.msg("They take the gold, and the barricade with it.", C_LORE);
                self.trouble_over(key);
            }
            "give" => {
                let Some((item, n)) = self.trouble(key).and_then(|t| t.kind().help) else {
                    return;
                };
                if !self.pl.take(item_idx(item), n) {
                    return;
                }
                let pay = Self::relief_pay(item, n);
                self.pl.gold += pay;
                if key.0 == FEVER {
                    self.pl.karma = (self.pl.karma + 60).min(15000);
                    self.pl.fame += 15;
                    self.sfx_me(sfx::S_COIN);
                    let sooner = match self.sim.economy.nurse(key.1, n) {
                        i64::MIN..=0 => "There are a few up again already".to_string(),
                        1 => "It will be over a day sooner".to_string(),
                        d => format!("It will be over {d} days sooner"),
                    };
                    self.msg(
                        &format!("The officer sends them round to the worst houses, and pays thee {pay} gold. {sooner}."),
                        C_GOLD,
                    );
                    self.touch_ui();
                    return;
                }
                self.pl.karma = (self.pl.karma + 150).min(15000);
                self.pl.fame += 50;
                self.sfx_me(sfx::S_COIN);
                self.win = Win::None;
                self.msg(
                    &format!("The officer counts them, and pays thee {pay} gold."),
                    C_GOLD,
                );
                // (what was given goes into the store, too)
                if let Some((g, size)) = crate::economy::good_of(&ITEMS[item_idx(item)]) {
                    self.sim.economy.trade(key.1, g, size * n as f32);
                }
                self.trouble_over(key);
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------- else

    /// The sky over a town under water, or by a sea nobody sails: how it is,
    /// and how much so.
    pub(super) fn trouble_sky(&self) -> Option<(sky::Weather, f32)> {
        if self.sim.economy.troubles.is_empty() {
            return None;
        }
        let (x, y) = self.ents[0].tile();
        self.sim
            .economy
            .troubles
            .iter()
            .filter_map(|t| {
                let (w, towns) = match t.key.0 {
                    FLOOD => (sky::Weather::Rain, [t.key.1, t.key.1]),
                    HURRICANE => (sky::Weather::Storm, [t.key.1, t.key.1]),
                    SNOW => (sky::Weather::Snow, [t.key.1, t.key.2]),
                    STORMS => (sky::Weather::Storm, [t.key.1, t.key.2]),
                    _ => match t.kind().id {
                        "monsoon" => (sky::Weather::Rain, [t.key.1, t.key.1]),
                        "cyclone" => (sky::Weather::Storm, [t.key.1, t.key.2]),
                        // (the sand in the air: one sees as far as in a fog)
                        "sandstorm" if t.key.2 == SHABWA => (sky::Weather::Fog, [SHABWA, SHABWA]),
                        "sandstorm" => (sky::Weather::Fog, [t.key.1, t.key.2]),
                        "drifts" => (sky::Weather::Snow, [t.key.2, t.key.2]),
                        _ => return None,
                    },
                };
                // it comes in as one nears, and with the first hours of it
                let away = towns.iter().map(|&t| self.map.city_away(t, x, y)).min()?;
                let near = ((34 - away) as f32 / 14.0).clamp(0.0, 1.0);
                let since = self.time / DAY - t.start as f32;
                let k = near * (since * 12.0).clamp(0.0, 1.0);
                (k > 0.0 && self.map.trade_region(x, y) == Some(region_of(t.key.1)))
                    .then_some((w, k))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The troubles, for the Chronicle.
    pub(super) fn trouble_rows(&self) -> Vec<(&'static str, String, (f32, f32))> {
        let (x, y) = self.ents[0].tile();
        let here = self.map.trade_region(x, y);
        (self.sim.economy.troubles.iter())
            .filter(|t| here == Some(region_of(t.key.1)))
            .map(|t| {
                let k = t.kind();
                let left = t.until - self.sim.economy.day;
                let at = (self.posts.iter())
                    .find(|p| p.key == t.key)
                    .map_or(self.map.city_mid(t.key.1), |p| p.spot);
                (
                    k.icon,
                    format!(
                        "{} · {left} day{} more",
                        t.told(k.name),
                        if left == 1 { "" } else { "s" }
                    ),
                    (at.0 as f32, at.1 as f32),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{BURNT, REBELS};

    fn with(key: Key) -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        let (x, y) = g.map.city_mid(key.1);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.sim.economy.troubles.clear();
        g.sim.economy.begin(key, 12).unwrap();
        g.update(1.0 / 30.0);
        g
    }
    fn go(g: &mut Game) {
        let (x, y) = g.posts[0].spot;
        (g.ents[0].x, g.ents[0].y) = (x as f32 + 2.0, y as f32 + 2.0);
        g.ents[0].path.clear();
        g.update(1.0 / 30.0);
    }

    #[test]
    fn every_trouble_that_wants_help_has_someone_who_says_so() {
        for (k, kind) in KINDS.iter().enumerate() {
            for &(a, b) in kind.at {
                let mut g = with((k, a, b));
                if k == FEVER {
                    // (that is a longer business: below)
                    go(&mut g);
                    assert!(g.cargo_talk(g.posts[0].ents[0]).is_some());
                    continue;
                }
                assert_eq!(g.trouble_rows().len(), 1);
                let Some((item, n)) = kind.help else {
                    assert_eq!(g.posts.len(), kind.camp as usize, "{}", kind.id);
                    continue;
                };
                go(&mut g);
                let id = g.posts[0].ents[0];
                let (lines, asks) = g.cargo_talk(id).expect("someone to talk to");
                assert!(lines[1].contains(&n.to_string()) && asks.is_empty());
                g.pl.pack.push(Item::new(item_idx(item), n));
                let (_, asks) = g.cargo_talk(id).unwrap();
                let gold = g.pl.gold;
                g.ui_cmd(&asks[0].1);
                assert!(g.pl.gold > gold && g.pl.count(item_idx(item)) == 0);
                assert!(g.sim.economy.troubles.is_empty(), "{}", kind.id);
                g.update(1.0 / 30.0);
                assert!(g.posts.is_empty() && g.alive(id).is_none());
            }
        }
    }

    #[test]
    fn each_basket_of_potions_takes_something_off_a_fever() {
        let mut g = with((FEVER, KILN, KILN));
        go(&mut g);
        let id = g.posts[0].ents[0];
        let (lines, asks) = g.cargo_talk(id).unwrap();
        assert!(
            lines[0].contains("down with it") && asks.is_empty(),
            "{lines:?}"
        );
        let cure = item_idx("curepotion");
        g.pl.pack.push(Item::new(cure, 60));
        let give = g.cargo_talk(id).unwrap().1[0].1.clone();
        let (gold, ill) = (g.pl.gold, g.sim.economy.ill(KILN));
        g.ui_cmd(&give);
        assert!(g.pl.gold > gold && g.pl.count(cure) == 55);
        let now = g.sim.economy.ill(KILN);
        assert!(now < ill && now > 0.0, "{ill} {now}");
        for _ in 0..11 {
            g.ui_cmd(&give);
        }
        assert_eq!(g.sim.economy.troubles[0].until, g.sim.economy.day + 1);
        let day = g.sim.economy.day;
        g.sim.economy.run_to(day + 1);
        assert_eq!(g.sim.economy.ill(KILN), 0.0);
    }

    #[test]
    fn rebels_are_paid_off_or_driven_off() {
        let camps = (KINDS.iter().enumerate()).filter(|k| k.1.camp);
        for (n, a, b) in camps.flat_map(|(n, k)| k.at.iter().map(move |a| (n, a.0, a.1))) {
            for fight in [false, true] {
                let mut g = with((n, a, b));
                go(&mut g);
                assert!(g.sim.economy.closed(a, b));
                let ents = g.posts[0].ents.clone();
                assert_eq!(ents.len(), 5);
                assert!(g.post_prop(ents[1]).is_some());
                // they stand, and let one come up to them
                for _ in 0..90 {
                    g.update(1.0 / 30.0);
                }
                assert!(!g.posts[0].fight);
                assert_eq!(g.post_voice(ents[1]), ents[0]);
                g.win = Win::Ctx(ents[0]);
                let (_, asks) = g.cargo_talk(ents[0]).unwrap();
                g.pl.gold = 1000;
                g.ui_cmd(&asks[fight as usize].1);
                if fight {
                    assert!(g.posts[0].fight && g.cargo_talk(ents[0]).is_none());
                    for id in [ents[0], ents[2], ents[3], ents[4]] {
                        assert!(g.sim.economy.closed(a, b));
                        let i = g.alive(id).unwrap();
                        assert!(matches!(g.ents[i].k, EK::Mon(_)));
                        g.kill_mon(i, true);
                    }
                    g.update(1.0 / 30.0);
                    assert!(g.pl.gold >= 1000 + THANKS);
                } else {
                    assert_eq!(g.pl.gold, 1000 - TOLL);
                }
                assert!(!g.sim.economy.closed(a, b));
                assert!(g.win == Win::None);
                g.update(1.0 / 30.0);
                assert!(g.alive(ents[1]).is_none(), "the barricade is gone");
            }
        }
    }

    #[test]
    fn a_raid_burns_the_corn_and_logs_mend_it() {
        let mut g = with((REBELS, 0, 2));
        g.sim.economy.troubles.clear();
        let bread = g.sim.economy.towns[TOWN].store[0];
        g.sim.raid_hit(1, TOWN, 1, "Burnt.".into());
        assert!(g.sim.economy.towns[TOWN].store[0] < bread * 0.5);
        assert_eq!(g.sim.economy.troubles[0].key, (BURNT, TOWN, TOWN));
        // told of in the town, by its reeve and by its shops
        let (x, y) = g.map.city_mid(TOWN);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.update(1.0 / 30.0);
        go(&mut g);
        let (lines, _) = g.cargo_talk(g.posts[0].ents[0]).unwrap();
        assert!(lines[0].contains("barns"), "{lines:?}");
        assert!(g.sim.economy.talk(TOWN).contains("barns"));
    }

    #[test]
    fn it_rains_on_a_flood_and_nowhere_else() {
        let mut g = with((FLOOD, 0, 0));
        g.time += DAY * 0.3;
        assert_eq!(g.weather(), (sky::Weather::Rain, 1.0));
        let (x, y) = g.map.city_mid(3);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        assert!(g.trouble_sky().is_none());
    }
}
