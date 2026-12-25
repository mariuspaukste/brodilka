//! The studio's *Trade*: what each town makes and wants, its people, the
//! roads between the towns, what goes wrong, and market towns founded where
//! there were none. What is changed is kept in the plan (`Plan::trade`) and
//! goes into the economy's book (`economy::Book`) at once; troubles begun
//! here are of the game being played, not of the plan.
use super::*;
use crate::economy::{self, Book, Changes, FOUNDED, GOODS, KINDS, TOWNS, TOWN_WORDS};

/// the quarter (`QUARTERS`) a town founded in each of the `LANDS` is built as
const BUILT_AS: [usize; 10] = [3, 7, 0, 6, 6, 2, 8, 9, 10, 1];
/// The walls houses have in one of the `LANDS`.
pub(in crate::game) fn walls_of(land: usize) -> &'static [u8] {
    QUARTERS[BUILT_AS[land]].1
}
/// how wide a founded town is, and how far from the next
const WIDE: i32 = 24;
const APART: i32 = 14;

impl Game {
    /// The economy goes by these changes from now on.
    pub(super) fn sync_trade(&mut self, changes: &Changes) {
        let was = economy::book();
        economy::open_book(changes);
        let now = economy::book();
        if *was != *now {
            self.sim.economy.rebook(&was);
            self.goods_roads.clear();
        }
    }
    /// The changes of both plans.
    fn trade_all(&self) -> Changes {
        let mut c = self.studio.base.trade.clone();
        c.extend(self.studio.meta.trade.clone());
        c
    }

    pub(super) fn trade_cmd(&mut self, s: &str) -> Res {
        let (word, rest) = s.split_once(':').unwrap_or((s, ""));
        match word {
            "set" => {
                let (k, v) = rest.split_once('=').ok_or("That is no change.")?;
                self.trade_set(&[(k.trim().into(), v.trim().into())])
            }
            // (all as the game has it)
            "plain" => self.change((0, 0, 0, 0), |g| {
                g.studio.meta.trade.clear();
                Ok(())
            }),
            "found" => {
                let v: Vec<&str> = rest.splitn(3, ':').collect();
                let [x, y, name] = v[..] else {
                    return Err("Found what, and where?".into());
                };
                let (x, y) = (x.parse().unwrap_or(-1), y.parse().unwrap_or(-1));
                self.found_market((x, y), name)
            }
            "unfound" => {
                let t: usize = rest.parse().unwrap_or(0);
                if !(FOUNDED..TOWNS).contains(&t) {
                    return Err("Only a market founded here can be given up.".into());
                }
                let w = TOWN_WORDS[t];
                let of = |k: &str| k.split(' ').any(|p| p == w);
                let (x, y) = self.map.city_mid(t);
                self.change((0, 0, 0, 0), |g| {
                    let base = g.studio.base.trade.contains_key(&format!("market {w}"));
                    let m = &mut g.studio.meta.trade;
                    m.retain(|k, _| !of(k));
                    g.studio.meta.places.retain(|o| (o.0, o.1) != (x, y));
                    if base {
                        g.studio.meta.places.push((x, y, String::new()));
                        m.insert(format!("market {w}"), "none".into());
                    }
                    Ok(())
                })
            }
            // (begin one, or put an end to it)
            "trouble" => {
                let v: Vec<usize> = rest.split(':').filter_map(|v| v.parse().ok()).collect();
                let known = |v: &[usize]| KINDS[v[0]].at.contains(&(v[1], v[2]));
                if v.len() != 3 || v[0] >= KINDS.len() || !known(&v) {
                    return Err("There can be no such trouble there.".into());
                }
                let key = (v[0], v[1], v[2]);
                let e = &mut self.sim.economy;
                let told = (e.end(key))
                    .or_else(|| e.begin(key, KINDS[key.0].days.1))
                    .ok_or("They have trouble of that kind already.")?;
                self.studio_note(&told);
                Ok(())
            }
            "calm" => {
                self.sim.economy.troubles.clear();
                self.studio_note("All is well everywhere.");
                Ok(())
            }
            "days" => {
                let n = rest.parse::<i64>().unwrap_or(1).clamp(1, 100);
                let told = self.sim.economy.ahead(n);
                let last = told.last().map_or(String::new(), |t| format!(" {t}"));
                self.studio_note(&format!("{n} days on.{last}"));
                Ok(())
            }
            _ => Err("The books know nothing of that.".into()),
        }
    }

    /// Write changes into the player's plan; one with nothing for a value is
    /// taken out again, and so is one that changes nothing.
    fn trade_set(&mut self, new: &[(String, String)]) -> Res {
        let mine = self.trade_with(new)?;
        self.change((0, 0, 0, 0), |g| {
            g.studio.meta.trade = mine;
            Ok(())
        })
    }
    /// The player's changes with these among them.
    fn trade_with(&self, new: &[(String, String)]) -> Result<Changes, String> {
        let mut mine = self.studio.meta.trade.clone();
        for (k, v) in new {
            // (a road is the same there and back)
            let p: Vec<&str> = k.split(' ').collect();
            if let ["road", a, b] = p[..] {
                mine.remove(&format!("road {b} {a}"));
            }
            mine.remove(k);
            if v.is_empty() {
                continue;
            }
            let mut c = self.studio.base.trade.clone();
            c.extend(mine.clone());
            let without = Book::with(&c).0;
            c.insert(k.clone(), v.clone());
            let (with, bad) = Book::with(&c);
            if bad.iter().any(|b| b.starts_with(k.as_str())) {
                return Err("That cannot be.".into());
            }
            if with != without {
                mine.insert(k.clone(), v.clone());
            }
        }
        Ok(mine)
    }

    fn found_market(&mut self, (x, y): (i32, i32), name: &str) -> Res {
        let name = name.trim();
        if name.is_empty() {
            return Err("A town wants a name.".into());
        }
        let land = (self.map.trade_land(x, y)).ok_or("There is no trade in these parts.")?;
        let region = economy::LANDS[land];
        let towns = economy::towns_of(region);
        if let Some(&t) = towns.iter().find(|&&t| self.map.city_away(t, x, y) < APART) {
            return Err(format!("That is too near {}.", economy::name(t)));
        }
        let t = (FOUNDED..TOWNS)
            .find(|&t| !economy::there(t))
            .ok_or("There is room in the books for four new towns, no more.")?;
        // (it has the two nearest to trade with, by land)
        let mut near: Vec<(i32, usize)> = (towns.iter())
            .filter(|&&o| economy::land_of(o) == land)
            .map(|&o| (self.map.city_away(o, x, y), o))
            .collect();
        near.sort();
        let w = TOWN_WORDS[t];
        let (x0, y0) = (x - WIDE / 2, y - WIDE / 2);
        let short: String = name.chars().filter(|c| !c.is_control()).take(30).collect();
        let mut new = vec![(
            format!("market {w}"),
            format!("{land} {x0} {y0} {WIDE} {WIDE} {short}"),
        )];
        new.extend(economy::new_market(t));
        for &(d, o) in near.iter().take(2) {
            let days = (1 + d / 70).min(9);
            let freight = 0.04 + d as f32 * 0.0006;
            new.push((
                format!("road {w} {}", TOWN_WORDS[o]),
                format!("{freight:.3} {days}"),
            ));
        }
        let mine = self.trade_with(&new)?;
        // (one may have built there already: then it is that town)
        let r = (x0, y0 + 4, x0 + WIDE - 1, y0 + 21);
        let there: Vec<usize> = (self.map.buildings.iter().enumerate())
            .filter(|(_, b)| b.x <= r.2 && b.y <= r.3 && b.x + b.w > r.0 && b.y + b.h > r.1)
            .map(|(k, _)| k)
            .collect();
        let own = |k: &usize| self.studio.meta.houses.contains(k);
        let stands = there.len() >= 3 || there.iter().any(own);
        let to = near.first().map(|n| n.1);
        let (mut built, mut way) = (0, None);
        self.change((r.0 - 2, r.1 - 2, r.2 + 2, r.3 + 2), |g| {
            if !stands {
                let trades = vec![V_PROV, V_BARKEEP, V_SMITH];
                built = g.lay_quarter(r, BUILT_AS[land], trades, 0)?;
            }
            way = to.filter(|&o| g.lay_road((x, y), o, land));
            g.studio.meta.trade = mine;
            let m = &mut g.studio.meta.places;
            m.retain(|o| (o.0, o.1) != (x, y));
            m.push((x, y, short.clone()));
            Ok(())
        })?;
        let shop = (self.studio.meta.folk.iter().chain(&self.studio.base.folk))
            .any(|f| f.who == format!("npc:{V_PROV}") && self.map.city_away(t, f.x, f.y) == 0);
        let mut said = match built {
            0 => format!("{short} is in the books."),
            1 => format!("{short} is founded: there was room for but one house."),
            n => format!("{short} is founded: {n} houses and shops."),
        };
        said += &match way {
            Some(o) => format!(" Its road goes to {}.", economy::name(o)),
            None => " No road could be laid to it: no carts will be seen.".into(),
        };
        if !shop {
            said += " Set a Provisioner down there to trade with.";
        }
        self.studio_note(&said);
        Ok(())
    }

    /// A dirt road from a new town to town `o`, within a change: by the old
    /// roads as far as they go, over water by a bridge, round rock and
    /// houses. Whether there is a way.
    fn lay_road(&mut self, from: (i32, i32), o: usize, land: usize) -> bool {
        let made = |t: u8| matches!(t, T_DIRT | T_COBBLE | T_FLOOR | T_BRIDGE);
        let wild = |o: u8| matches!(o, O_TREE | O_BUSH | O_BOULDER | O_FLOWERS);
        // what a step onto a tile costs, where there can be one
        let cost = |g: &Game, x: i32, y: i32| {
            if !inb(x, y) || g.map.building_at(x, y).is_some() {
                return None;
            }
            let (t, o) = (g.map.tile(x, y), g.map.obj(x, y));
            if matches!(t, T_MOUNT | T_VOID)
                || crate::world::blocks(o) && !wild(o)
                || g.map.trade_land(x, y) != Some(land)
                || g.may_build(x, y).is_err()
            {
                return None;
            }
            Some(match t {
                T_WATER => 140,
                _ if made(t) => 10,
                _ if o != O_NONE => 40,
                _ => 30,
            })
        };
        let near = tiles((from.0 - 8, from.1 - 8, from.0 + 8, from.1 + 8))
            .filter(|&(x, y)| self.map.tile(x, y) != T_WATER && cost(self, x, y).is_some())
            .min_by_key(|&(x, y)| {
                let far = (x - from.0).pow(2) + (y - from.1).pow(2);
                (!made(self.map.tile(x, y)), far)
            });
        let Some(a) = near else {
            return false;
        };
        let mut best = vec![u32::MAX; (W * H) as usize];
        let mut back = vec![usize::MAX; (W * H) as usize];
        let mut heap = std::collections::BinaryHeap::new();
        best[idx(a.0, a.1)] = 0;
        heap.push(std::cmp::Reverse((0u32, a)));
        let mut end = None;
        while let Some(std::cmp::Reverse((c, (x, y)))) = heap.pop() {
            let i = idx(x, y);
            if c > best[i] {
                continue;
            }
            if self.map.city_away(o, x, y) == 0 && self.map.reach[i] && made(self.map.t[i]) {
                end = Some(i);
                break;
            }
            for d in DIRS.iter().step_by(2) {
                let (nx, ny) = (x + d.0, y + d.1);
                let Some(n) = cost(self, nx, ny) else {
                    continue;
                };
                let j = idx(nx, ny);
                if c + n < best[j] {
                    (best[j], back[j]) = (c + n, i);
                    heap.push(std::cmp::Reverse((c + n, (nx, ny))));
                }
            }
        }
        let Some(mut k) = end else {
            return false;
        };
        // where it leaves the made roads it is laid, as wide as they are
        let mut new = vec![];
        loop {
            let (x, y) = (k as i32 % W, k as i32 / W);
            if !made(self.map.t[k]) {
                for (x, y) in [(x, y), (x + 1, y), (x, y + 1)] {
                    if cost(self, x, y).is_some() && !made(self.map.tile(x, y)) {
                        new.push(idx(x, y));
                    }
                }
            }
            if back[k] == usize::MAX {
                break;
            }
            k = back[k];
        }
        new.sort();
        new.dedup();
        for &i in &new {
            let (x, y) = (i as i32 % W, i as i32 / W);
            self.clear_whole(x, y);
            let c = self.map.cell(i);
            let wet = c.t == T_WATER;
            let t = if wet { T_BRIDGE } else { T_DIRT };
            // (the banks go down to the bridge)
            let bank =
                |d: &(i32, i32)| matches!(self.map.tile(x + d.0, y + d.1), T_WATER | T_BRIDGE);
            let low = wet || c.lv == 1 && DIRS.iter().step_by(2).any(bank);
            let lv = if low { 0 } else { c.lv };
            let was = Cell {
                t,
                lv,
                ramp: false,
                style: 0,
                ..c
            };
            self.write(i, was);
        }
        // and slopes where it climbs
        for &i in &new {
            let (x, y) = (i as i32 % W, i as i32 / W);
            let lv = self.map.lv[i];
            for d in DIRS.iter().step_by(2) {
                let (p, q) = (x + d.0, y + d.1);
                if !inb(p, q) || !made(self.map.tile(p, q)) {
                    continue;
                }
                let j = idx(p, q);
                let up = match self.map.lv[j] {
                    n if n == lv + 1 => i,
                    n if n + 1 == lv && self.map.building_at(p, q).is_none() => j,
                    _ => continue,
                };
                let c = self.map.cell(up);
                if c.t != T_BRIDGE {
                    self.write(up, Cell { ramp: true, ..c });
                }
            }
        }
        true
    }

    /// The books, for the panel.
    pub fn trade_json(&self) -> String {
        let (b, e) = (economy::book(), &self.sim.economy);
        let all = self.trade_all();
        let mine = &self.studio.meta.trade;
        let is = |k: String| all.contains_key(&k) as u8;
        let r2 = |v: f32| (v * 100.0).round() / 100.0;
        let towns: Vec<String> = (0..TOWNS)
            .filter(|&t| economy::there(t))
            .map(|t| {
                let (w, me) = (TOWN_WORDS[t], &e.towns[t]);
                let goods: Vec<String> = (0..GOODS)
                    .map(|g| {
                        let n = economy::GOOD_WORDS[g];
                        format!(
                            "[{},{},{},{},{},{},{}]",
                            r2(b.cap[t][g]),
                            r2(b.want[t][g]),
                            (me.price[g] / b.cost[t][g] * 100.0).round(),
                            me.store[g].round(),
                            r2(me.made[g]),
                            (me.short[g] * 100.0).round(),
                            is(format!("make {w} {n}")) | is(format!("want {w} {n}"))
                        )
                    })
                    .collect();
                let roads: Vec<String> = (0..TOWNS)
                    .filter(|&o| economy::there(o) && economy::may_road(t, o))
                    .map(|o| {
                        let (f, d) = b.road[t][o];
                        let (p, q) = (TOWN_WORDS[t], TOWN_WORDS[o]);
                        let new = is(format!("road {p} {q}")) | is(format!("road {q} {p}"));
                        format!("[{o},{f:.3},{d},{},{new}]", d > 0 && e.closed(t, o))
                    })
                    .collect();
                let bad: Vec<String> = (KINDS.iter().enumerate())
                    .flat_map(|(k, kind)| kind.at.iter().map(move |at| (k, kind, *at)))
                    .filter(|(_, _, at)| at.0 == t || at.1 == t)
                    .map(|(k, kind, (p, q))| {
                        let on = e.troubles.iter().find(|x| x.key == (k, p, q));
                        let as_if = economy::Trouble {
                            key: (k, p, q),
                            start: 0,
                            until: 0,
                        };
                        format!(
                            "[{k},{p},{q},{},{}]",
                            esc(&as_if.told(kind.name)),
                            on.map_or(0, |x| (x.until - e.day).max(1))
                        )
                    })
                    .collect();
                let (x, y) = self.map.city_mid(t);
                format!(
                    "{{\"t\":{t},\"word\":{},\"name\":{},\"land\":{},\"new\":{},\"grown\":{},\"x\":{x},\"y\":{y},\"people\":{},\"gold\":{},\"purse\":{},\"hands\":{},\"goods\":[{}],\"roads\":[{}],\"bad\":[{}]}}",
                    esc(w),
                    esc(&cap(&economy::name(t))),
                    economy::land_of(t),
                    t >= FOUNDED,
                    (t.checked_sub(FOUNDED)).map_or(0, |k| e.growth[k].size),
                    (me.people * 100.0).round(),
                    me.gold.round(),
                    (e.wealth(t) * 100.0).round(),
                    r2(b.hands[t]),
                    goods.join(","),
                    roads.join(","),
                    bad.join(",")
                )
            })
            .collect();
        let list = |v: &[&str]| v.iter().map(|s| esc(s)).collect::<Vec<_>>().join(",");
        format!(
            "{{\"every\":{},\"mine\":{},\"room\":{},\"goods\":[{}],\"words\":[{}],\"towns\":[{}]}}",
            b.every,
            mine.len(),
            (FOUNDED..TOWNS).any(|t| !economy::there(t)),
            list(&economy::GOOD_NAMES),
            list(&economy::GOOD_WORDS),
            towns.join(",")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::TOWN;

    fn open() -> Game {
        hand_plan("", true);
        let mut g = Game::new(640);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.studio_cmd("enter");
        assert!(g.studio.on, "{}", g.studio.note);
        g
    }

    #[test]
    fn the_books_are_changed_kept_and_undone() {
        let mut g = open();
        let plain = economy::book();
        g.studio_cmd("trade:set:make town grain=70");
        assert_eq!(economy::book().cap[TOWN][0], 70.0);
        g.studio_cmd("trade:set:road town city=none");
        assert_eq!(economy::book().road[TOWN][6].1, 0);
        assert!(g.sim.economy.closed(6, TOWN));
        // there and back are one road
        g.studio_cmd("trade:set:road city town=0.1 3");
        assert_eq!(economy::book().road[TOWN][6], (0.1, 3));
        let text = g.studio_text(false);
        assert_eq!(text.matches("trade road").count(), 1, "{text}");
        assert!(text.contains("trade make town grain = 70"), "{text}");
        // nonsense is refused
        g.studio_cmd("trade:set:make town grain=lots");
        assert_eq!(g.studio.note, "That cannot be.");
        assert_eq!(g.studio_text(false), text);
        // back, and there again
        for _ in 0..3 {
            g.studio_cmd("undo");
        }
        assert_eq!(*economy::book(), *plain);
        for _ in 0..3 {
            g.studio_cmd("redo");
        }
        assert_eq!(g.studio_text(false), text);
        // a new game with the plan has it, and one without has not
        hand_plan(&text, true);
        let _ = Game::new(640);
        assert_eq!(economy::book().cap[TOWN][0], 70.0);
        hand_plan("", true);
        let _ = Game::new(640);
        assert_eq!(*economy::book(), *plain);
        // as it was: nothing to keep
        let own = plain.cap[TOWN][0];
        let mut g = open();
        g.studio_cmd("trade:set:make town grain=70");
        g.studio_cmd(&format!("trade:set:make town grain={own}"));
        assert!(!g.studio_text(false).contains("trade"));
        g.studio_cmd("trade:trouble:0:5:5");
        g.studio_cmd("trade:days:10");
        assert!(
            g.studio.note.starts_with("10 days on."),
            "{}",
            g.studio.note
        );
    }

    #[test]
    fn a_market_is_founded_in_the_wilds() {
        let mut g = open();
        let far = |g: &Game, x, y| {
            (g.map.trade_land(x, y) == Some(2))
                && (5..9).all(|t| g.map.city_away(t, x, y) >= APART + 10)
                && g.map.passable(x, y)
                && g.map.reach[idx(x, y)]
        };
        let at = (20..W - 20)
            .flat_map(|x| (20..180).map(move |y| (x, y)))
            .find(|&(x, y)| far(&g, x, y))
            .unwrap();
        let (x, y) = at;
        g.studio_cmd(&format!("trade:found:{x}:{y}:Fernhollow"));
        assert!(
            g.studio.note.starts_with("Fernhollow is founded")
                && g.studio.note.contains("road goes"),
            "{}",
            g.studio.note
        );
        assert!(!g.studio.note.contains("Set a Provisioner"));
        // one can walk in, and the carts do; to trade there
        let o = *(economy::towns_of(1).iter())
            .filter(|&&o| o < FOUNDED)
            .min_by_key(|&&o| (g.map.city_away(o, x, y), o))
            .unwrap();
        assert!(g.map.goods_way(FOUNDED, o, false).len() > 10);
        let text = g.studio_text(false);
        let prov = |g: &Game| {
            (g.ents.iter()).any(|e| {
                e.k == EK::Npc(V_PROV)
                    && !e.dead
                    && g.map.trade_town(e.home.0, e.home.1) == Some(FOUNDED)
            })
        };
        assert!(prov(&g));
        assert_eq!(g.map.trade_town(x, y), Some(FOUNDED));
        assert!(g.trade_json().contains("Fernhollow"));
        for _ in 0..6 {
            g.studio_cmd("trade:days:100");
        }
        let e = &g.sim.economy;
        assert!(e.towns[FOUNDED].people > 0.8, "{}", e.table(Some(FOUNDED)));
        assert!(!crate::game::vans::ways_from(FOUNDED).is_empty());
        // not on top of another, nor in a town
        g.studio_cmd(&format!("trade:found:{}:{y}:Two", x + 2));
        assert_eq!(g.studio.note, "That is too near Fernhollow.");
        g.studio_cmd(&format!("trade:unfound:{FOUNDED}"));
        assert!(!economy::there(FOUNDED));
        assert!(!g.studio_text(false).contains("Fernhollow"));
        assert!(!g.studio_text(false).contains("trade"));
        assert!(!(g.sim.economy.road.iter()).any(|l| l.to == FOUNDED || l.from == FOUNDED));
        g.studio_cmd("undo");
        assert!(economy::there(FOUNDED));
        // it is all one step
        g.studio_cmd("undo");
        assert_eq!(g.studio_text(false).lines().count(), 1);
        // and there in another game, road and all
        hand_plan(&text, true);
        let h = Game::new(640);
        hand_plan("", true);
        assert!(prov(&h) && h.map.goods_way(FOUNDED, o, false).len() > 10);
    }

    #[test]
    fn a_town_can_be_founded_in_every_land() {
        for land in [0, 2, 3, 4, 5, 6, 7, 8] {
            let mut g = open();
            let (mut tried, mut well) = (0, 0);
            let mut at: Vec<(i32, i32)> = (16..W - 16)
                .step_by(9)
                .flat_map(|x| (16..H - 16).step_by(9).map(move |y| (x, y)))
                .filter(|&(x, y)| {
                    g.map.trade_land(x, y) == Some(land)
                        && (0..FOUNDED).all(|t| g.map.city_away(t, x, y) >= APART)
                        && g.map.passable(x, y)
                        && g.map.reach[idx(x, y)]
                })
                .collect();
            at.sort_by_key(|&(x, y)| (x * 7919 + y * 104_729) % 1009);
            for (x, y) in at {
                if tried == 8 {
                    break;
                }
                g.studio_cmd(&format!("look:{x}:{y}"));
                g.studio_cmd(&format!("trade:found:{x}:{y}:Far"));
                println!("{land} {x} {y}: {}", g.studio.note);
                if !economy::there(FOUNDED) {
                    continue;
                }
                tried += 1;
                let carts = (0..FOUNDED).any(|o| {
                    economy::land_of(o) == land && !g.map.goods_way(FOUNDED, o, false).is_empty()
                });
                well += (carts && g.studio.note.contains("road goes")) as u32;
                g.studio_cmd("undo");
            }
            println!("land {land}: {well} of {tried}");
            assert!(
                well * 3 >= tried * 2 && well > 0,
                "land {land}: {well} of {tried}"
            );
        }
    }
}
