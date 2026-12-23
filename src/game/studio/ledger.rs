//! The studio's *Trade*: what each town makes and wants, its people, the
//! roads between the towns, what goes wrong, and market towns founded where
//! there were none. What is changed is kept in the plan (`Plan::trade`) and
//! goes into the economy's book (`economy::Book`) at once; troubles begun
//! here are of the game being played, not of the plan.
use super::*;
use crate::economy::{self, Book, Changes, FOUNDED, GOODS, KINDS, TOWNS, TOWN_WORDS};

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
                self.trade_set(&[(k.trim().into(), v.trim().into())], None)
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
    /// (With a name for the map, for a place founded.)
    fn trade_set(&mut self, new: &[(String, String)], place: Option<(i32, i32, String)>) -> Res {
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
        self.change((0, 0, 0, 0), |g| {
            g.studio.meta.trade = mine;
            if let Some(p) = place {
                g.studio.meta.places.retain(|o| (o.0, o.1) != (p.0, p.1));
                g.studio.meta.places.push(p);
            }
            Ok(())
        })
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
        self.trade_set(&new, Some((x, y, short.clone())))?;
        let seen = (near.first()).is_some_and(|n| !self.map.goods_way(t, n.1, false).is_empty());
        self.studio_note(&if seen {
            format!("{short} is in the books. Set a Provisioner down there to trade with.")
        } else {
            format!("{short} is in the books, but no road leads there: no carts will be seen.")
        });
        Ok(())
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
                    "{{\"t\":{t},\"word\":{},\"name\":{},\"land\":{},\"new\":{},\"x\":{x},\"y\":{y},\"people\":{},\"hands\":{},\"goods\":[{}],\"roads\":[{}],\"bad\":[{}]}}",
                    esc(w),
                    esc(&cap(&economy::name(t))),
                    economy::land_of(t),
                    t >= FOUNDED,
                    (me.people * 100.0).round(),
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
        assert!(g.studio.note.starts_with("Fernhollow"), "{}", g.studio.note);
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
    }
}
