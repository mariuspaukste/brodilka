//! The market in Duskhold's square: six stalls round the fountain, each
//! with its keeper beside the counter crying the wares, and a crowd of
//! townsfolk going from stall to stall, looking things over, haggling and
//! buying. The market keeps daylight hours: after dusk the stalls are covered
//! and the crowd drifts about the square.
//!
//! The player can buy from any keeper; each sells only what is on their own
//! stall (`data::STALL_WARES`).
use super::*;

/// facing the stall, from the place before it
const FACE_STALL: u8 = 0;
/// facing the square, from beside the counter
const FACE_FRONT: u8 = 3;

impl Game {
    /// the stalls are open by day
    pub fn market_open(&self) -> bool {
        self.daylight().0 < 0.3
    }

    /// What a trader sells: a stallholder only their own stall's wares.
    pub fn wares(&self, i: usize) -> Vec<&'static str> {
        // someone given wares of their own in the studio
        if let Some(f) = self.info(i).filter(|f| !f.sells.is_empty()) {
            let ids = f.sells.iter().filter_map(|s| try_item_idx(s));
            return ids.map(|k| ITEMS[k].id).collect();
        }
        match self.ents[i].k {
            EK::Npc(V_STALL) => {
                let (hx, hy) = self.ents[i].home;
                STALL_WARES[self.map.stall_kind(hx + 1, hy).unwrap_or(0)].to_vec()
            }
            EK::Npc(V_PROV) if self.trade_town().is_some() => {
                let mut v = self.sim.economy.wares(self.trade_town().unwrap());
                v.extend(VENDORS[V_PROV].sells);
                v
            }
            EK::Npc(V_ALCHEMIST) => {
                // (and what they are known for)
                let mut v = VENDORS[V_ALCHEMIST].sells.to_vec();
                v.extend(self.known_for(i));
                v
            }
            EK::Npc(v) => VENDORS[v].sells.to_vec(),
            _ => vec![],
        }
    }

    /// someone other than `me` stands on `t` or is on the way there
    fn taken(&self, t: (i32, i32), me: usize) -> bool {
        self.ents
            .iter()
            .enumerate()
            .any(|(j, e)| j != me && !e.dead && (e.tile() == t || e.path.last() == Some(&t)))
    }

    /// A stallholder keeps to the end of the counter, answers the customer
    /// before it and otherwise cries the wares across the square.
    pub(super) fn keeper_tick(&mut self, i: usize, pd: f32) {
        let (hx, hy) = self.ents[i].home;
        if self.ents[i].tile() != (hx, hy) {
            if self.ents[i].path.is_empty() {
                let (sx, sy) = self.ents[i].tile();
                let w = self.walker(i);
                if let Some(p) = self.map.find_path_as(sx, sy, hx, hy, 0, w) {
                    self.ents[i].path = p;
                }
            }
            return;
        }
        self.ents[i].dir8 = FACE_FRONT;
        self.ents[i].ai_t = 2.0 + self.rng.f() * 4.0;
        if !self.market_open() || pd > 12.0 {
            return;
        }
        let kind = self.map.stall_kind(hx + 1, hy).unwrap_or(0);
        let customer = [(hx + 1, hy + 1), (hx + 2, hy + 1)].iter().any(|&t| {
            self.ents
                .iter()
                .any(|e| e.k == EK::Npc(V_FOLK) && e.path.is_empty() && e.tile() == t)
        });
        if customer && self.rng.chance(0.5) {
            let line = *self.rng.pick(&KEEP_REPLY);
            self.ents[i].talk(line, 0xffffffff);
        } else if self.rng.chance(0.3) {
            let line = *self.rng.pick(STALL_CRIES[kind]);
            self.ents[i].talk(line, 0xffe8b0ff);
        }
    }

    /// A shopper at the market: to a free stall, a while looking it over
    /// (and a word with the keeper), then on to the next; now and then a
    /// stroll across the square instead.
    pub(super) fn shopper_tick(&mut self, i: usize, pd: f32) {
        if !self.ents[i].path.is_empty() {
            self.ents[i].ai_t = 0.5;
            return;
        }
        let here = self.ents[i].tile();
        if self.map.stalls.contains(&here) {
            self.ents[i].dir8 = FACE_STALL;
            if pd < 10.0 && self.rng.chance(0.35) {
                let line = *self.rng.pick(&SHOP_TALK);
                self.ents[i].talk(line, 0xffffffff);
            }
            self.ents[i].ai_t = 2.5 + self.rng.f() * 5.0;
            if self.rng.chance(0.5) {
                return;
            }
        }
        // the stalls of their own market (Duskhold's, or the souq)
        let (hx, hy) = self.ents[i].home;
        let Some((x0, y0, x1, y1)) = self.map.market_at(hx, hy) else {
            return;
        };
        let target = if self.rng.chance(0.8) {
            let free: Vec<(i32, i32)> = self
                .map
                .stalls
                .iter()
                .copied()
                .filter(|&(sx, sy)| {
                    sx >= x0 - 1 && sy >= y0 - 1 && sx <= x1 && sy <= y1 && !self.taken((sx, sy), i)
                })
                .collect();
            (!free.is_empty()).then(|| *self.rng.pick(&free))
        } else {
            Some((self.rng.range(x0, x1 - 1), self.rng.range(y0, y1 - 1)))
        };
        let Some((tx, ty)) = target else {
            return;
        };
        let w = self.walker(i);
        if !self.map.passable_as(tx, ty, w) || self.taken((tx, ty), i) {
            return;
        }
        if let Some(p) = self.map.find_path_as(here.0, here.1, tx, ty, 0, w) {
            if p.len() < 30 {
                self.ents[i].path = p;
                self.ents[i].ai_t = 0.6;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Before the provisioner of a city of China.
    fn at_prov(g: &mut Game, town: usize) -> u32 {
        let i = (0..g.ents.len())
            .find(|&i| {
                let (x, y) = g.ents[i].home;
                matches!(g.ents[i].k, EK::Npc(V_PROV)) && g.map.trade_town(x, y) == Some(town)
            })
            .expect("a provisioner");
        let (x, y) = g.ents[i].tile();
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32 + 1.0);
        g.ents[i].id
    }

    #[test]
    fn every_town_that_trades_has_a_shop_one_can_walk_to() {
        for seed in [1, 42, 640, 1997] {
            let g = Game::new(seed);
            for t in 0..crate::economy::FOUNDED {
                let shop = g.ents.iter().any(|e| {
                    let (x, y) = e.home;
                    e.k == EK::Npc(V_PROV)
                        && g.map.trade_town(x, y) == Some(t)
                        && (t < crate::economy::TOWN || g.map.reach[idx(x, y)])
                });
                assert!(shop, "seed {seed}: none in {}", crate::economy::name(t));
            }
        }
    }

    #[test]
    fn porcelain_bought_at_the_kilns_sells_dearer_in_the_capital() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.pl.pack.clear();
        g.pl.gold = 5000;
        let vase = item_idx("porcelain");
        let id = at_prov(&mut g, 2);
        g.ui_cmd(&format!("vendor:{id}:buy"));
        let first = g.buy_price(&ITEMS[vase]);
        g.ui_cmd("buy:porcelain:10");
        assert_eq!(g.pl.count(vase), 10);
        let paid = 5000 - g.pl.gold;
        assert!(paid > first as i64 * 10, "the tenth is dearer: {paid}");
        assert!(g.buy_price(&ITEMS[vase]) > first);
        // back over the same counter there is nothing in it
        let k = g.pl.pack.iter().position(|i| i.id == vase).unwrap();
        assert!(g.sell_gain(&g.pl.pack[k].clone(), 10) < paid);
        // in Chang'an there is
        let id = at_prov(&mut g, 0);
        g.ui_cmd(&format!("vendor:{id}:sell"));
        g.ui_cmd(&format!("sell:{k}:10"));
        assert_eq!(g.pl.count(vase), 0);
        let won = g.pl.gold - 5000;
        assert!(won > paid / 10, "{won} on {paid}");
        // and no more is sold than there is
        g.pl.gold = 1_000_000;
        g.ui_cmd(&format!("vendor:{id}:buy"));
        for _ in 0..100 {
            g.ui_cmd("buy:porcelain:10");
        }
        let (t, good, size) = g.market_of(&ITEMS[vase]).unwrap();
        assert!(g.sim.economy.left(t, good, size) < 10);
        assert!(g.pl.count(vase) < 200);
    }

    #[test]
    fn magic_and_the_rest_of_the_world_keep_to_their_own_prices() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let sword = &ITEMS[item_idx("longsword")];
        // (the tropics keep no books)
        (g.ents[0].x, g.ents[0].y) = (100.0, 262.0);
        assert!(g.market_of(sword).is_none(), "nothing of it there");
        assert_eq!(g.buy_price(sword), sword.price);
        at_prov(&mut g, 0);
        assert!(g.market_of(sword).is_some());
        assert!(g.buy_price(sword) < sword.price, "Chang'an makes them well");
        for id in ["mythrilsword", "jian", "scroll_recall", "spellbook", "ruby"] {
            assert!(g.market_of(&ITEMS[item_idx(id)]).is_none(), "{id}");
        }
        let mut it = Item::new(item_idx("longsword"), 1);
        it.magic = 2;
        assert_eq!(g.sell_for(&it), it.sell_price());
    }
}
