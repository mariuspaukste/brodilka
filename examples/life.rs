//! Dev tool: a new character's first days, played by a simple soul, to see
//! what there is to live on: `life SEED [fight|trade|vans] [days] [template]`.
//!
//! The fighter takes the guards' bounties about the town and does them; the
//! trader carries what pays best between the northern towns, on foot; the
//! third trades until there is enough for a caravan, and then keeps as many
//! as may be had. All with the hundred gold one begins with, in the running
//! game: every fight, fall and price is the game's own.
//! `life SEED deeds [days]` is another thing: somebody of `SKILL` (500, if not
//! said) in every skill goes about what a war and a fever give one to do
//! (`game/wars.rs`, `game/mystery.rs`), each a few times on foot between real
//! towns, and it says how long each takes and what it brings.
//! `TALE=1` with any of the first three says what the days have in them
//! (`game/fates.rs`), and has them stop for whoever is met with, and answer them
//! one way or another.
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
    /// how much of the journal has been read; and how often each was answered
    read: u32,
    met: std::collections::BTreeMap<String, u32>,
}

impl Life {
    fn worth(&self) -> i64 {
        self.g.pl.gold + self.g.pl.bank_gold
    }
    fn step(&mut self) {
        self.g.update(DT);
        self.real += DT;
        if std::env::var("TALE").is_ok() {
            self.tale();
        }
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
    /// Say what is told, and answer whoever has something to say.
    fn tale(&mut self) {
        let from = self.read;
        for (id, s, col) in self.g.journal.iter().filter(|j| j.0 > from) {
            self.read = *id;
            if matches!(*col, brodilka::game::C_LORE | brodilka::game::C_GOLD) {
                println!("  {:5.2}  {s}", self.g.time / DAY);
            }
        }
        let met = (self.g.teller.on.as_ref())
            .filter(|m| !m.done && !m.fight)
            .map(|m| m.ents[0]);
        let due = (self.g.rival.as_ref()).and_then(|r| r.due);
        let Some(id) = met.or(self.g.beside.ent.filter(|_| due.is_some())) else {
            return;
        };
        let Some(i) = self.g.find(id) else { return };
        let (x, y) = self.g.ents[i].tile();
        if self.g.ents[0].dist(x as f32, y as f32) > 2.5 {
            if self.g.ents[0].path.is_empty() || self.real % 2.0 < DT {
                self.g.walk_to(x, y, 1);
            }
            return;
        }
        let asks: Vec<String> = (self.g.cargo_talk(id))
            .map_or(vec![], |t| t.1.into_iter().map(|a| a.1).collect());
        if !asks.is_empty() {
            let c = asks[(self.real * 7.0) as usize % asks.len()].clone();
            *self.met.entry(c.clone()).or_default() += 1;
            self.g.ui_cmd(&c);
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

/// What one kind of deed took, and brought.
#[derive(Default)]
struct Tally {
    tries: u32,
    done: u32,
    falls: u32,
    lost: u32,
    mins: f32,
    gold: i64,
}
impl Life {
    fn mid(&self, t: usize) -> (i32, i32) {
        let (x, y) = self.g.map.city_mid(t);
        (0..9)
            .flat_map(|r: i32| (-r..=r).flat_map(move |b| (-r..=r).map(move |a| (x + a, y + b))))
            .find(|p| {
                self.g.map.passable(p.0, p.1) && self.g.map.reach[brodilka::world::idx(p.0, p.1)]
            })
            .unwrap_or((x, y))
    }
    fn put(&mut self, t: usize) {
        let (x, y) = self.mid(t);
        (self.g.ents[0].x, self.g.ents[0].y) = (x as f32, y as f32);
        self.g.ents[0].path.clear();
        self.g.ents[0].hp = self.g.ents[0].mhp;
        self.start = (x, y);
        for _ in 0..40 {
            self.step();
        }
    }
    /// The first button on that town's page whose command begins so.
    fn press(&mut self, t: usize, what: &str) -> bool {
        self.g.ui_cmd(&format!("city:{t}"));
        let page = self.g.ui_json();
        let Some(at) = page.find(what) else {
            return false;
        };
        let cmd: String = page[at..].chars().take_while(|c| *c != '"').collect();
        self.g.ui_cmd(&cmd);
        true
    }
    fn war(&mut self, a: usize, b: usize) {
        let e = &mut self.g.sim.economy;
        let since = e.day - 20;
        e.polity.strife = economy::war::Strife::new();
        (e.polity.strife.wars).push(economy::war::War {
            a,
            b,
            score: 0.0,
            since,
        });
    }
    fn deed(&mut self, what: &str, a: usize, b: usize, n: &mut Tally) {
        self.war(a, b);
        self.fell = false;
        self.put(a);
        let (had, began, falls) = (self.worth(), self.real, self.falls);
        n.tries += 1;
        let (x, y) = self.mid(b);
        let done = match what {
            "fight" => {
                self.press(a, "feud:swear");
                self.g.win = brodilka::game::Win::None;
                for _ in 0..30 {
                    self.step();
                }
                let Some(p) = self.g.field.at else {
                    return;
                };
                let mut won = false;
                self.go(p.0, p.1, 6);
                for _ in 0..12 {
                    // (a breath, while the next are coming)
                    for _ in 0..(7.0 / DT) as i32 {
                        if !self
                            .g
                            .field
                            .foes
                            .iter()
                            .any(|&id| self.g.find(id).is_some_and(|i| !self.g.ents[i].dead))
                            && self.g.field.more + self.g.field.foes.len() > 0
                        {
                            self.step();
                        }
                    }
                    let Some(&id) = (self.g.field.foes.iter())
                        .find(|&&id| self.g.find(id).is_some_and(|i| !self.g.ents[i].dead))
                    else {
                        break;
                    };
                    self.fight(id);
                    if self.fell {
                        break;
                    }
                }
                for _ in 0..40 {
                    self.step();
                }
                won |= self.g.sim.economy.strife().fought >= self.g.sim.economy.day - 1;
                won && !self.fell
            }
            _ => {
                self.press(a, &format!("feud:{what}"));
                self.g.win = brodilka::game::Win::None;
                let mut there = self.go(x, y, 9);
                // (called by a guard: away, and round again)
                for k in 0..6 {
                    if what != "crate" || self.g.field.eyed.is_none_or(|e| e.1 < 0) {
                        break;
                    }
                    let (dx, dy) = [(12, 0), (-12, 0), (0, 12), (0, -12)][k % 4];
                    self.go(x + dx, y + dy, 3);
                    for _ in 0..60 {
                        self.step();
                    }
                    there = self.go(x, y, 9);
                }
                if what == "spy" {
                    for _ in 0..12 {
                        if !self.g.pl.hidden {
                            self.g.pl.war = false;
                            self.g.ui_cmd("hide");
                        }
                        for _ in 0..60 {
                            self.step();
                        }
                    }
                }
                let held = self.g.sim.economy.strife().errand.is_some();
                if there && !held {
                    n.lost += 1;
                }
                let mut ok = there && held && self.press(b, "feud:deliver");
                if what == "spy" && ok {
                    ok = self.g.sim.economy.strife().errand.is_some_and(|e| e.seen);
                    let (x, y) = self.mid(a);
                    ok = ok && self.go(x, y, 9) && self.press(a, "feud:deliver");
                }
                if what == "terms" {
                    ok &= self.g.sim.economy.war_of(a).is_none();
                }
                ok
            }
        };
        self.g.win = brodilka::game::Win::None;
        n.done += done as u32;
        n.falls += self.falls - falls;
        n.mins += (self.real - began) / 60.0;
        n.gold += self.worth() - had;
        self.fell = false;
    }
    /// A case, from a town the fever has come to, to the end of it.
    fn case(&mut self, t: usize, n: &mut Tally) {
        use economy::fever::FEVER;
        let e = &mut self.g.sim.economy;
        e.polity.strife = economy::war::Strife::new();
        e.polity.cases = Default::default();
        e.troubles.clear();
        e.fevers = [economy::fever::Fever::NONE; economy::TOWNS];
        e.begin((FEVER, t, t), 0);
        let day = e.day;
        for d in 1..=14 {
            for t in 0..economy::TOWNS {
                e.towns[t].store[economy::POTIONS] *= 0.5;
            }
            e.run_to(day + d);
        }
        self.g.time += 14.0 * DAY;
        self.end += 14.0 * DAY;
        let Some(c) = self.g.sim.economy.case().cloned() else {
            return;
        };
        // (as far as one can walk)
        let far = (c.spread.iter().rev())
            .find(|s| !economy::by_water(s.0, s.1))
            .map_or(t, |s| s.0);
        self.put(far);
        self.fell = false;
        n.tries += 1;
        let (had, began, falls) = (self.worth(), self.real, self.falls);
        let mut at = far;
        let mut steps = 1;
        loop {
            self.g.ui_cmd(&format!("case:ask:{at}"));
            self.g.win = brodilka::game::Win::None;
            let Some(c) = self.g.sim.economy.case().cloned() else {
                return;
            };
            if !c.taken {
                println!(
                    "    not heard in {}: {:?} ghost {}",
                    economy::name(at),
                    self.g.trade_town(),
                    self.g.pl.ghost
                );
                return;
            }
            if c.traced() {
                break;
            }
            let Some(next) = c.next() else { break };
            let (x, y) = self.mid(next);
            if !self.go(x, y, 8) {
                println!(
                    "    lost the way from {} to {}",
                    economy::name(at),
                    economy::name(next)
                );
                self.fell = false;
                n.mins += (self.real - began) / 60.0;
                n.falls += self.falls - falls;
                return;
            }
            at = next;
            steps += 1;
        }
        for _ in 0..40 {
            self.step();
        }
        let places: Vec<(u32, i32, i32, String)> = (self.g.halls.ents.iter())
            .filter_map(|h| {
                use brodilka::game::halls::Hung;
                let c = match h.1 {
                    Hung::Place(k) => format!("case:look:{k}"),
                    Hung::Witness(k) => format!("case:hear:{k}"),
                    _ => return None,
                };
                let e = &self.g.ents[self.g.find(h.0)?];
                Some((h.0, e.tile().0, e.tile().1, c))
            })
            .collect();
        let mut seen = 0;
        for (_, x, y, c) in &places {
            if !self.go(*x, *y, 2) {
                println!("    cannot get to {c} at {x},{y} in {}", economy::name(at));
                self.fell = false;
                continue;
            }
            if c == "case:look:1" {
                for _ in 0..20 {
                    if self.g.pl.hidden || self.g.lamps_lit() {
                        break;
                    }
                    self.g.pl.war = false;
                    self.g.ui_cmd("hide");
                    for _ in 0..100 {
                        self.step();
                    }
                }
            }
            self.g.ui_cmd(c);
            self.g.win = brodilka::game::Win::None;
            seen += 1;
        }
        let Some(c) = self.g.sim.economy.case().cloned() else {
            return;
        };
        let k = economy::origin::CAUSES
            .iter()
            .position(|x| *x == c.cause)
            .unwrap();
        self.g.ui_cmd(&format!("case:council:{k}"));
        let done = self.g.sim.economy.case().is_none();
        n.done += done as u32;
        n.falls += self.falls - falls;
        n.mins += (self.real - began) / 60.0;
        n.gold += self.worth() - had;
        println!(
            "    {} from {}: {steps} towns, {seen} of {} seen, {:?}, {:.1} min",
            economy::name(t),
            economy::name(far),
            places.len(),
            c.cause,
            (self.real - began) / 60.0
        );
    }
    fn deeds(&mut self) {
        use economy::*;
        let pairs = [
            (TOWN, VILLAGE),
            (TOWN, DUSKHOLD),
            (TOWN, KARAK),
            (KARAK, DUSKHOLD),
            (ROMA, OSTIA),
            (KANAK, SURYA),
        ];
        for what in ["crate", "terms", "spy", "fight"] {
            let mut n = Tally::default();
            for k in 0..12 {
                let (a, b) = pairs[k % pairs.len()];
                let (a, b) = if k >= pairs.len() { (b, a) } else { (a, b) };
                if !self.g.sim.economy.neighbours(a).contains(&b) {
                    println!("    no road from {} to {}", name(a), name(b));
                    continue;
                }
                let (done, mins) = (n.done, n.mins);
                self.g.pl.gold = self.g.pl.gold.max(500);
                self.deed(what, a, b, &mut n);
                println!(
                    "    {what} {} to {}: {} {:.1} min",
                    name(a),
                    name(b),
                    if n.done > done { "done" } else { "not done" },
                    n.mins - mins
                );
            }
            n.tell(what);
        }
        let mut n = Tally::default();
        for t in economy::fever::BEGINS {
            self.case(t, &mut n);
        }
        n.tell("case");
    }
}
impl Tally {
    fn tell(&self, what: &str) {
        println!(
            "{what:6} {}/{} done, {} falls, {} searched; {:.1} min each; {:.0} gold each; {:.0} an hour",
            self.done,
            self.tries,
            self.falls,
            self.lost,
            self.mins / self.tries.max(1) as f32,
            self.gold as f32 / self.tries.max(1) as f32,
            self.gold as f32 / (self.mins / 60.0).max(0.01)
        );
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
    if let Ok(n) = std::env::var("SKILL") {
        let n = n.parse().unwrap();
        g.pl.skills.iter_mut().for_each(|s| *s = (*s).max(n));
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
        read: 0,
        met: Default::default(),
    };
    match arg(1, "fight").as_str() {
        "deeds" => {
            if std::env::var("SKILL").is_err() {
                l.g.pl.skills.iter_mut().for_each(|s| *s = (*s).max(500));
            }
            l.g.pl
                .pack
                .push(brodilka::game::Item::new(item_idx("bandage"), 200));
            l.end = f32::MAX;
            l.deeds();
            return;
        }
        "trade" => l.trader(false),
        "vans" => l.trader(true),
        _ => l.fighter(),
    }
    println!("answered: {:?}\n{}", l.met, l.g.console("fates"));
    let w = l.worth();
    println!(
        "{w} gold after {:.0} minutes: {:.0} an hour",
        l.real / 60.0,
        (w - had) as f32 / (l.real / 3600.0)
    );
}
