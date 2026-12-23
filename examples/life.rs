//! Dev tool: a new character's first days, played by a simple soul, to see
//! what there is to live on: `life SEED [fight|trade|vans] [days] [template]`.
//!
//! The fighter takes the guards' bounties about the town and does them; the
//! trader carries what pays best between the northern towns, on foot; the
//! third trades until there is enough for a caravan, and then keeps as many
//! as may be had. All with the hundred gold one begins with, in the running
//! game: every fight, fall and price is the game's own.
//! (`GOLD=900` begins with so much and unhurtable, to see trade alone;
//! `TALK=1` tells of every fight and fall.)
use brodilka::data::{item_idx, ITEMS, MONS};
use brodilka::economy;
use brodilka::game::{Game, Pending, EK};
use brodilka::sim::DAY;
use brodilka::world::inb;

const DT: f32 = 1.0 / 20.0;

struct Life {
    g: Game,
    real: f32,
    falls: u32,
    kills: u32,
    bounties: u32,
    trips: u32,
    end: f32,
    shown: i32,
    start: (i32, i32),
    fell: bool,
}

impl Life {
    fn worth(&self) -> i64 {
        self.g.pl.gold + self.g.pl.bank_gold
    }
    fn step(&mut self) {
        self.g.update(DT);
        self.real += DT;
        let q = (self.g.time / DAY * 4.0) as i32;
        if q != self.shown {
            self.shown = q;
            println!(
                "day {:5.2}  {:5.1} min  worth {:5}  kills {:3} bounties {:2} falls {:2} trips {:2}  troubles {}",
                self.g.time / DAY,
                self.real / 60.0,
                self.worth(),
                self.kills,
                self.bounties,
                self.falls,
                self.trips,
                self.g.sim.economy.troubles.len(),
            );
        }
        if self.g.pl.ghost {
            let j: Vec<_> = self
                .g
                .journal
                .iter()
                .rev()
                .take(9)
                .map(|j| j.1.clone())
                .collect();
            if std::env::var("TALK").is_ok() {
                println!(
                    "    FELL at {:?}, hour {:.0}: {j:#?}",
                    self.g.ents[0].tile(),
                    self.g.hour()
                );
            }
            // (the walk to a healer, more or less)
            self.falls += 1;
            for _ in 0..(60.0 / DT) as i32 {
                self.g.update(DT);
                self.real += DT;
            }
            let (x, y) = self.start;
            (self.g.ents[0].x, self.g.ents[0].y) = (x as f32, y as f32);
            self.g.ents[0].path.clear();
            self.g.pl.war = false;
            self.g.resurrect();
            self.fell = true;
        }
    }
    fn over(&self) -> bool {
        self.g.time > self.end
    }
    fn hp(&self) -> f32 {
        self.g.ents[0].hp as f32 / self.g.ents[0].mhp as f32
    }
    fn heal(&mut self) {
        let mut t = 0.0;
        while self.hp() < 0.9 && t < 60.0 && !self.over() {
            if t % 5.0 < DT && self.g.pl.count(item_idx("bandage")) > 0 {
                self.g.bandage();
            }
            self.step();
            t += DT;
        }
    }
    /// Walk there, stopping for whoever attacks. False if it cannot be got to.
    fn go(&mut self, x: i32, y: i32, near: i32) -> bool {
        let mut still = 0.0;
        for k in 0..20000 {
            let (px, py) = self.g.ents[0].tile();
            if (px - x).abs().max((py - y).abs()) <= near {
                return true;
            }
            if self.over() || self.fell {
                return false;
            }
            if self.g.ents[0].path.is_empty() {
                still += DT;
                if k % 10 == 0 && !self.g.walk_to(x, y, near) {
                    // (too far for the one path: some of the way, then)
                    let mut ok = false;
                    'way: for (f, side) in [
                        (0.5, 0.0),
                        (0.3, 0.0),
                        (0.5, 0.25),
                        (0.5, -0.25),
                        (0.3, 0.3),
                        (0.3, -0.3),
                        (0.2, 0.0),
                        (0.2, 0.4),
                        (0.2, -0.4),
                        (0.1, 0.1),
                        (0.1, -0.1),
                        (0.05, 0.3),
                        (0.05, -0.3),
                    ] {
                        let (dx, dy) = ((x - px) as f32, (y - py) as f32);
                        let (mx, my) = (
                            px + (dx * f - dy * side) as i32,
                            py + (dy * f + dx * side) as i32,
                        );
                        if self.g.walk_to(mx, my, 5) {
                            ok = !self.g.ents[0].path.is_empty();
                            if ok {
                                break 'way;
                            }
                        }
                    }
                    if !ok && still > 3.0 {
                        return false;
                    }
                }
            } else {
                still = 0.0;
            }
            if let Some(id) = self.foe(3.5, None) {
                self.fight(id);
                self.heal();
            }
            self.step();
        }
        false
    }
    /// To the healer's, to be tended.
    fn mend(&mut self) {
        if self
            .call(brodilka::data::V_HEALER, Some(economy::TOWN))
            .is_some()
        {
            self.g.ui_cmd("tend");
        }
    }
    /// The deep of the night is spent by the healer's.
    fn night(&mut self) {
        while self.g.deep_night() && !self.over() {
            if let Some((_, x, y)) = self.keeper(brodilka::data::V_HEALER, Some(economy::TOWN)) {
                self.go(x, y, 2);
            }
            for _ in 0..200 {
                self.step();
            }
        }
    }
    fn foe(&self, r: f32, what: Option<usize>) -> Option<u32> {
        let (px, py) = (self.g.ents[0].x, self.g.ents[0].y);
        (self.g.ents.iter().skip(1))
            .filter(|e| !e.dead && e.pet == 0 && e.dist(px, py) < r && e.fl == self.g.ents[0].fl)
            .filter(|e| match e.k {
                EK::Mon(m) => what.map_or(!MONS[m].passive && !MONS[m].domestic, |w| w == m),
                _ => false,
            })
            .filter(|e| e.hp <= 60 + self.g.pl.total_skill() / 50)
            .min_by(|a, b| a.dist(px, py).total_cmp(&b.dist(px, py)))
            .map(|e| e.id)
    }
    fn fight(&mut self, id: u32) {
        if std::env::var("TALK").is_ok() {
            let e = &self.g.ents[self.g.find(id).unwrap()];
            println!(
                "    {:.1} min: fights {} ({} hp) at {:?} with {} hp, ar {}, {:?}, {} bandages",
                self.real / 60.0,
                e.name,
                e.hp,
                e.tile(),
                self.g.ents[0].hp,
                self.g.pl.ar(),
                self.g.pl.weapon.as_ref().map(|w| w.def().id),
                self.g.pl.count(item_idx("bandage"))
            );
        }
        self.g.enter_war();
        self.g.ents[0].combat.target = id;
        self.g.pl.chase = true;
        self.g.pl.repath_t = 0.0;
        let mut t = 0.0;
        let mut at = (0, 0);
        while t < 45.0 && !self.over() {
            if self.hp() < 0.5 && (t % 4.0) < DT && self.g.pl.count(item_idx("bandage")) > 0 {
                self.g.bandage();
            }
            let falls = self.falls;
            self.step();
            if self.falls > falls {
                return;
            }
            t += DT;
            match self.g.find(id) {
                Some(i) if !self.g.ents[i].dead => at = self.g.ents[i].tile(),
                _ => {
                    self.kills += 1;
                    break;
                }
            }
            if self.g.ents[0].combat.target != id {
                self.g.ents[0].combat.target = id;
                self.g.pl.chase = true;
            }
        }
        // what it had
        let c = (self.g.corpses.iter())
            .filter(|c| !c.player && (c.x as i32 - at.0).abs().max((c.y as i32 - at.1).abs()) < 3)
            .map(|c| (c.id, c.x as i32, c.y as i32))
            .last();
        if let Some((cid, x, y)) = c {
            self.g.walk_to(x, y, 1);
            for _ in 0..60 {
                self.step();
            }
            self.g.arrive(Pending::Loot(cid));
            self.g.ui_cmd("lootall");
        }
    }
    /// After a fall: healed, and back for what was dropped there.
    fn recover(&mut self) {
        while self.fell && !self.over() {
            self.fell = false;
            self.mend();
            let c = self.g.corpses.iter().filter(|c| c.player).last();
            let Some((id, x, y)) = c.map(|c| (c.id, c.x as i32, c.y as i32)) else {
                return;
            };
            if self.go(x, y, 1) {
                self.g.arrive(Pending::Loot(id));
                self.g.ui_cmd("lootall");
                for k in (0..self.g.pl.pack.len()).rev() {
                    if [
                        "axe",
                        "sword",
                        "longsword",
                        "mace",
                        "leather",
                        "chain",
                        "shield",
                    ]
                    .iter()
                    .any(|w| {
                        self.g
                            .pl
                            .pack
                            .get(k)
                            .is_some_and(|i| i.def().id.contains(w))
                    }) {
                        self.g.equip(k);
                    }
                }
            }
        }
    }
    fn keeper(&self, want: usize, town: Option<usize>) -> Option<(u32, i32, i32)> {
        let (px, py) = (self.g.ents[0].x, self.g.ents[0].y);
        (self.g.ents.iter())
            .filter(|e| matches!(e.k, EK::Npc(v) if v == want) && !e.dead)
            .filter(|e| {
                town.map_or(true, |t| {
                    self.g.map.trade_town(e.home.0, e.home.1) == Some(t)
                })
            })
            .min_by(|a, b| a.dist(px, py).total_cmp(&b.dist(px, py)))
            .map(|e| (e.id, e.tile().0, e.tile().1))
    }
    fn call(&mut self, want: usize, town: Option<usize>) -> Option<u32> {
        for _ in 0..6 {
            let (id, x, y) = self.keeper(want, town)?;
            if !self.go(x, y, 1) {
                return None;
            }
            self.g.arrive(Pending::Talk(id));
            let i = self.g.find(id)?;
            if self.g.ents[i].dist(self.g.ents[0].x, self.g.ents[0].y) < 2.5 {
                return Some(id);
            }
        }
        None
    }

    fn sell_loot(&mut self) {
        for v in [
            brodilka::data::V_SMITH,
            brodilka::data::V_PROV,
            brodilka::data::V_MAGE,
        ] {
            if let Some(id) = self.call(v, Some(economy::TOWN)) {
                self.g.ui_cmd(&format!("vendor:{id}:sell"));
                for k in (0..self.g.pl.pack.len()).rev() {
                    let it = &self.g.pl.pack[k];
                    if !["bandage", "logs"].contains(&it.def().id) {
                        let q = it.qty;
                        self.g.ui_cmd(&format!("sell:{k}:{q}"));
                    }
                }
            }
        }
        if let Some(id) = self.call(brodilka::data::V_HEALER, Some(economy::TOWN)) {
            self.g.ui_cmd(&format!("vendor:{id}:buy"));
            for _ in 0..30 {
                if self.g.pl.count(item_idx("bandage")) < 30 && self.g.pl.gold > 40 {
                    self.g.ui_cmd("buy:bandage:1");
                }
            }
        }
    }

    fn fighter(&mut self) {
        while !self.over() {
            self.night();
            self.recover();
            if self
                .call(brodilka::data::V_GUARD, Some(economy::TOWN))
                .is_none()
            {
                self.step();
                continue;
            }
            let had = self.g.pl.gold;
            self.g.ui_cmd("quest:bounty");
            if self.g.pl.gold > had || self.g.quests.bounty.is_none() {
                self.bounties += 1;
                self.g.ui_cmd("quest:bounty");
            }
            self.sell_loot();
            let Some((what, want, _, pay)) = self.g.quests.bounty.clone() else {
                continue;
            };
            println!("  bounty: {want} {what} for {pay}");
            let m = MONS.iter().position(|d| d.id == what).unwrap();
            let began = self.real;
            let Some(((x, y), _)) = self.g.bounty_lair(&what) else {
                continue;
            };
            while !self.over() && self.real - began < 1500.0 {
                self.night();
                self.recover();
                match &self.g.quests.bounty {
                    Some((_, w, got, _)) if got < w => {}
                    _ => break,
                }
                // (about the place, not only in the middle of it)
                let k = (self.real / 15.0) as usize % 4;
                self.go(x + [0, 6, 0, -6][k], y + [-6, 0, 6, 0][k], 3);
                if self.hp() < 0.5 && self.g.pl.count(item_idx("bandage")) < 3 {
                    self.mend();
                }
                self.heal();
                for _ in 0..8 {
                    match self.foe(14.0, Some(m)).or_else(|| self.foe(6.0, None)) {
                        Some(id) => {
                            self.fight(id);
                            self.heal();
                        }
                        None => break,
                    }
                }
                self.step();
            }
            if self.g.quests.bounty.as_ref().is_some_and(|b| b.2 < b.1) {
                println!("  given up");
                self.g.quests.bounty = None;
            }
        }
    }

    /// The best thing to carry from here with the gold in hand.
    fn best(&self, from: usize) -> Option<(i64, usize, usize, u32)> {
        let e = &self.g.sim.economy;
        let mut best: Option<(i64, usize, usize, u32)> = None;
        for to in brodilka::game::vans::ways_from(from) {
            if to == economy::VELA {
                continue;
            }
            for id in e.wares(from) {
                let ix = item_idx(id);
                let d = &ITEMS[ix];
                let Some((g, s)) = economy::good_of(d) else {
                    continue;
                };
                if !economy::deals(to, g) {
                    continue;
                }
                for n in 1..=e.left(from, g, s).min(200) {
                    let cost = (d.price as f32 * e.quote(from, g, s, n as i32)).ceil() as i64;
                    if cost > self.g.pl.gold {
                        break;
                    }
                    let won = (d.price as f32 * 0.8 * e.quote(to, g, s, -(n as i32))) as i64 - cost;
                    if won > best.map_or(0, |b| b.0) {
                        best = Some((won, ix, to, n));
                    }
                }
            }
        }
        best
    }

    fn trader(&mut self, vans: bool) {
        let prov = brodilka::data::V_PROV;
        let mut at = economy::TOWN;
        while !self.over() {
            self.night();
            self.recover();
            if self.hp() < 0.6 {
                self.mend();
            }
            let Some(id) = self.call(prov, Some(at)) else {
                println!("  cannot reach {}", economy::name(at));
                at = economy::TOWN;
                for _ in 0..200 {
                    self.step();
                }
                continue;
            };
            self.g.ui_cmd(&format!("vendor:{id}:sell"));
            for k in (0..self.g.pl.pack.len()).rev() {
                let it = &self.g.pl.pack[k];
                if economy::TRADE_WARES.contains(&it.def().id) {
                    let q = it.qty;
                    self.g.ui_cmd(&format!("sell:{k}:{q}"));
                }
            }
            if vans {
                self.vans(at, id);
            }
            let Some((won, ix, to, n)) = self.best(at) else {
                let to = brodilka::game::vans::ways_from(at)
                    .into_iter()
                    .filter(|&t| t != economy::VELA)
                    .max_by_key(|&t| self.best(t).map_or(0, |b| b.0))
                    .unwrap();
                println!(
                    "  nothing to carry from {}; on to {}",
                    economy::name(at),
                    economy::name(to)
                );
                at = to;
                self.trips += 1;
                continue;
            };
            self.g.ui_cmd(&format!("vendor:{id}:buy"));
            let had = self.g.pl.gold;
            self.g.ui_cmd(&format!("buy:{}:{n}", ITEMS[ix].id));
            println!(
                "  {:5.1} min: {n} {} from {} to {} for {} hoping to win {won}",
                self.real / 60.0,
                ITEMS[ix].id,
                economy::name(at),
                economy::name(to),
                had - self.g.pl.gold,
            );
            at = to;
            self.trips += 1;
        }
    }

    fn vans(&mut self, at: usize, id: u32) {
        self.g.ui_cmd(&format!("van:open:{id}"));
        // (the takings, out of the bank: as if the banker were by)
        self.g.pl.gold += std::mem::take(&mut self.g.pl.bank_gold);
        if self.g.pl.gold > 600 && self.g.pl.vans.len() < 3 {
            self.g.ui_cmd("van:new");
            println!("  {:5.1} min: a caravan bought", self.real / 60.0);
        }
        while self.g.van_at(at).is_some() {
            let e = &self.g.sim.economy;
            let mut best = (0i64, 0usize, 0usize, 0u32);
            for to in brodilka::game::vans::ways_from(at) {
                for w in self.g.van_wares(at) {
                    let ix = item_idx(w);
                    let (g, s) = economy::good_of(&ITEMS[ix]).unwrap();
                    let most = ((8.0 / s) as u32).min(e.left(at, g, s));
                    for n in 1..=most {
                        let cost = (ITEMS[ix].price as f32 * 0.95 * e.quote(at, g, s, n as i32))
                            .ceil() as i64;
                        let won = self.g.fetches_in(to, ix, n) - cost - 15;
                        if cost < self.g.pl.gold - 15 && won > best.0 {
                            best = (won, ix, to, n);
                        }
                    }
                }
            }
            if best.0 < 20 {
                break;
            }
            self.g.ui_cmd(&format!("van:to:{}", best.2));
            self.g
                .ui_cmd(&format!("van:buy:{}:{}", ITEMS[best.1].id, best.3));
            self.g.ui_cmd("van:send:");
            println!(
                "  {:5.1} min: caravan with {} {} to {}, hoping to win {}",
                self.real / 60.0,
                best.3,
                ITEMS[best.1].id,
                economy::name(best.2),
                best.0
            );
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |k: usize, d: &str| a.get(k).cloned().unwrap_or(d.to_string());
    let mut g = Game::new(arg(0, "640").parse().unwrap());
    g.create("Life", false, 0, &arg(3, "warrior"), [0, 0, 0]);
    if let Ok(n) = std::env::var("GOLD") {
        g.pl.gold = n.parse().unwrap();
        g.dev.god = true;
    }
    let had = g.pl.gold;
    let end = g.time + DAY * arg(2, "3").parse::<f32>().unwrap();
    let (x, y) = g.ents[0].tile();
    assert!(inb(x, y));
    println!(
        "begins at {x},{y} on day {:.2} with {} gold and {}",
        g.time / DAY,
        g.pl.gold,
        g.pl.pack
            .iter()
            .map(|i| i.label())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut l = Life {
        g,
        real: 0.0,
        falls: 0,
        kills: 0,
        bounties: 0,
        trips: 0,
        end,
        shown: -1,
        start: (x, y),
        fell: false,
    };
    match arg(1, "fight").as_str() {
        "trade" => l.trader(false),
        "vans" => l.trader(true),
        _ => l.fighter(),
    }
    let w = l.worth();
    println!(
        "{w} gold after {:.0} minutes: {:.0} an hour",
        l.real / 60.0,
        (w - had) as f32 / (l.real / 3600.0)
    );
}
