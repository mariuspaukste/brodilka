//! Where the towns of the economy (`economy.rs`) lie, and the ways goods go
//! between them: found on the map once it is made, by the roads where there
//! are any.
use super::china::*;
use super::empires::{EMP_END, EMP_Y0, ROMA as ROMA_AT};
use super::erg::{ERG_END, ERG_Y0, HAJAR as HAJAR_AT, MILH as MILH_AT, ZAFARAN as ZAFARAN_AT};
use super::march::{HARGATH, KILN as KILN_AT, MAR_END, MAR_Y0, ZHURR as ZHURR_AT};
use super::norse::{HRAFNVIK, NOR_END, NOR_Y0};
use super::nyanza::{DZIMBA as DZIMBA_AT, NYA_END, NYA_Y0, SAMAKI as SAMAKI_AT};
use super::ostia::OSTIA as OSTIA_AT;
use super::skarvik::SKARVIK;
use super::south::{KANAK as KANAK_AT, SURYA as SURYA_AT};
use super::vela::{VELA_END, VELA_Y0};
use super::*;
use crate::economy::{
    book, land_of, there, towns_of, DESERT, DUSKHOLD, DZIMBA, ELVES, ERG, FOUNDED, GATED, HAJAR,
    HARG, HAVEN, HRAFN, HRIM, KANAK, KILN, LANDS, MARCH, MILH, NYANZA, OSTIA, PORT, ROMA, SAMAKI,
    SHABWA, SKARV, SURYA, TOWN, TOWNS, VALE, VELA, VILLAGE, ZAFARAN, ZHURR,
};

/// in Velaquara, the quay by the harbour, and where its ships lie
const VELA_QUAY: (i32, i32) = (227, 846);
const VELA_BERTH: (i32, i32) = (234, 847);

impl Map {
    /// The town whose market a place goes by (its number in
    /// `economy::TOWN_NAMES`): the nearest, and not too far away.
    pub fn trade_town(&self, x: i32, y: i32) -> Option<usize> {
        let land = towns_of(self.trade_region(x, y)?);
        // (a market founded in the studio, before its neighbours)
        let own = |t: &&usize| **t >= FOUNDED && self.city_away(**t, x, y) == 0;
        if let Some(&t) = land.iter().find(own) {
            return Some(t);
        }
        // (the empire's roads are long; in the North each has its own land)
        let far = if land.contains(&0) { 40 } else { 12 };
        if self.in_vela(x, y) {
            return Some(VELA);
        }
        land.into_iter()
            .filter(|&t| t != VELA)
            .map(|t| (self.city_away(t, x, y), t))
            .min()
            .filter(|&(d, _)| d <= far)
            .map(|(_, t)| t)
    }
    /// Which part of the world this is, of those that trade within
    /// themselves and are kept account of (`economy::REGIONS`).
    pub fn trade_region(&self, x: i32, y: i32) -> Option<usize> {
        self.trade_land(x, y).map(|l| LANDS[l])
    }
    /// And which of its lands (`economy::LANDS`).
    pub fn trade_land(&self, x: i32, y: i32) -> Option<usize> {
        if self.in_vela(x, y) {
            return Some(1);
        }
        if self.chinese(x, y) {
            return Some(0);
        }
        match self.realm(x, y) {
            _ if !inb(x, y) => None,
            _ if self.in_elf(x, y) => Some(ELVES),
            realms::R_NORTH => Some(2),
            realms::R_TROPICS => Some(3),
            realms::R_DESERT => Some(DESERT),
            realms::R_ROME => Some(5),
            realms::R_NORSE => Some(HRIM),
            realms::R_ERG => Some(ERG),
            realms::R_NYANZA => Some(NYANZA),
            realms::R_MARCH => Some(MARCH),
            _ => None,
        }
    }
    /// The bounds of a town: x, y, width and height.
    fn trade_rect(&self, t: usize) -> (i32, i32, i32, i32) {
        let r = |(x0, y0, x1, y1): (i32, i32, i32, i32)| (x0, y0, x1 - x0, y1 - y0);
        match t {
            0 => CHANGAN,
            1 => SUZHOU,
            2 => JINGDEZHEN,
            PORT => QUANZHOU,
            VELA => (6, 770, 224, 120),
            TOWN => r(self.town),
            DUSKHOLD => r(self.city),
            VILLAGE => (19, 68, 26, 26),
            SURYA => SURYA_AT,
            KANAK => KANAK_AT,
            SHABWA => r(self.shabwa),
            ROMA => ROMA_AT,
            OSTIA => OSTIA_AT,
            HRAFN => HRAFNVIK,
            SKARV => SKARVIK,
            ZAFARAN => ZAFARAN_AT,
            MILH => MILH_AT,
            HAJAR => HAJAR_AT,
            DZIMBA => DZIMBA_AT,
            SAMAKI => SAMAKI_AT,
            HARG => HARGATH,
            ZHURR => ZHURR_AT,
            KILN => KILN_AT,
            VALE..=HAVEN => self.elves.get(t - VALE).map_or((0, 0, 1, 1), |&e| r(e)),
            FOUNDED.. => (book().found[t - FOUNDED].as_ref()).map_or((0, 0, 1, 1), |m| m.rect),
            _ => r(self.hold),
        }
    }
    /// How many tiles a place is outside a city (by its number, as above).
    pub fn city_away(&self, t: usize, x: i32, y: i32) -> i32 {
        let (x0, y0, w, h) = self.trade_rect(t);
        let dx = (x0 - x).max(x - (x0 + w - 1)).max(0);
        let dy = (y0 - y).max(y - (y0 + h - 1)).max(0);
        dx.max(dy)
    }
    /// And the middle of one.
    pub fn city_mid(&self, t: usize) -> (i32, i32) {
        if t == VELA {
            return VELA_QUAY;
        }
        let (x, y, w, h) = self.trade_rect(t);
        (x + w / 2, y + h / 2)
    }
    /// The way goods go from one city to another (numbers as in
    /// `economy::TOWN_NAMES`), square to the streets and by the roads where
    /// there are any; or by water, for those that send by boat.
    pub fn goods_way(&self, from: usize, to: usize, water: bool) -> Vec<(i32, i32)> {
        let (a, b) = (self.city_mid(from), self.city_mid(to));
        let band = |t: usize| match land_of(t) {
            0 | 1 => (CH_Y0, CH_Y1),
            // (the elves' wood is the last of it)
            2 | ELVES => (0, 218),
            3 => (205, 340),
            DESERT => (326, LAND_H),
            HRIM => (NOR_Y0, NOR_END),
            ERG => (ERG_Y0, ERG_END),
            NYANZA => (NYA_Y0, NYA_END),
            MARCH => (MAR_Y0, MAR_END),
            _ => (EMP_Y0, EMP_END),
        };
        // (to the desert and back, to Hrimland, to Nyanza and to the
        // Bonemarch it is through the moongate)
        let (la, lb) = (land_of(from), land_of(to));
        if GATED.contains(&(la.min(lb), la.max(lb))) {
            let pair = self.gates.chunks(2).find_map(|g| {
                let (p, q) = (*g.first()?, *g.get(1)?);
                let r = (self.trade_land(p.0, p.1)?, self.trade_land(q.0, q.1)?);
                if r == (la, lb) {
                    Some((p, q))
                } else {
                    (r == (lb, la)).then_some((q, p))
                }
            });
            let Some((go, come)) = pair else {
                return vec![];
            };
            let mut w = self.way_between(band(from), a, go, false);
            let on = self.way_between(band(to), come, b, false);
            if w.is_empty() || on.is_empty() {
                return vec![];
            }
            w.extend(on);
            return w;
        }
        self.way_between(band(from), a, b, water)
    }
    /// The ways over the open sea (`economy::SEAS`), as `sea_way` has them.
    pub fn sea_way_of(&self, a: usize, _b: usize) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        if a == PORT {
            return self.sea_way();
        }
        // (from the ghats down the river to the eastern sea; and out of the
        // western one to the mole of Ostia)
        let (x, y) = self.city_mid(KANAK);
        let band = (205, 340);
        let end = (330..340)
            .rev()
            .chain(300..330)
            .map(|y| (W - 2, y))
            .find(|&(x, y)| self.t[idx(x, y)] == T_WATER)
            .unwrap_or((W - 2, 312));
        (
            self.way_between(band, (x + 6, y + 19), end, true),
            self.way_between(
                (EMP_Y0, EMP_END),
                (2, EMP_END - 6),
                super::ostia::BERTH,
                true,
            ),
        )
    }
    /// The way of the ships between Quanzhou and Velaquara: out to the edge
    /// of the one sea, and from the edge of the other in to the harbour. The
    /// open sea between is not on any map.
    pub fn sea_way(&self) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        // (a berth of their own, along the quay from the junks')
        let (x, y) = self.city_mid(PORT);
        let port = (x - 13, y + 14);
        (
            self.way_between((CH_Y0, CH_Y1), port, (W - 2, CH_Y1 - 30), true),
            self.way_between((VELA_Y0, VELA_END), (W - 2, VELA_END - 3), VELA_BERTH, true),
        )
    }
    /// The cheapest way between the open places nearest to two others, in a
    /// band of rows.
    fn way_between(
        &self,
        (y0, y1): (i32, i32),
        from: (i32, i32),
        to: (i32, i32),
        water: bool,
    ) -> Vec<(i32, i32)> {
        let n = (W * (y1 - y0)) as usize;
        let ix = |x: i32, y: i32| ((y - y0) * W + x) as usize;
        let open = |x: i32, y: i32| {
            if x < 1 || y < y0 + 1 || x >= W - 1 || y >= y1 - 1 {
                return false;
            }
            let i = idx(x, y);
            if water {
                self.t[i] == T_BRIDGE || self.t[i] == T_WATER && !blocks(self.o[i])
            } else {
                self.passable(x, y) && self.reach[i] && self.building_at(x, y).is_none()
            }
        };
        // out from where it starts, cheapest first
        let mut cost = vec![u32::MAX; n];
        let mut back = vec![usize::MAX; n];
        let mut heap = std::collections::BinaryHeap::new();
        // (the sea and all that runs into it is one water)
        let sea = || {
            let mut seen = vec![false; n];
            let mut next: Vec<(i32, i32)> = ((y0 + y1) / 2..y1 - 1)
                .flat_map(|y| [(W - 2, y), (1, y)])
                .filter(|&(x, y)| open(x, y))
                .collect();
            while let Some((x, y)) = next.pop() {
                if !open(x, y) || std::mem::replace(&mut seen[ix(x, y)], true) {
                    continue;
                }
                next.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
            seen
        };
        let seen = if water { sea() } else { vec![] };
        // (a town founded in the studio has but its own streets)
        let founded = |p| (FOUNDED..TOWNS).any(|t| there(t) && self.city_mid(t) == p);
        // the nearest place to begin or end, of those one can get to
        let near = |(cx, cy): (i32, i32), got: &dyn Fn(usize) -> bool| {
            let mut best = None;
            let own = founded((cx, cy));
            for y in (cy - 40).max(y0 + 1)..(cy + 40).min(y1 - 1) {
                for x in (cx - 40).max(1)..(cx + 40).min(W - 1) {
                    if open(x, y)
                        && got(ix(x, y))
                        && (water && seen[ix(x, y)]
                            || !water
                                && (y0 < CH_Y0
                                    || self.road[idx(x, y)]
                                    || own && matches!(self.t[idx(x, y)], T_DIRT | T_COBBLE)))
                    {
                        let d = (x - cx).pow(2) + (y - cy).pow(2);
                        if best.is_none_or(|(b, _)| d < b) {
                            best = Some((d, (x, y)));
                        }
                    }
                }
            }
            best.map(|(_, p)| p)
        };
        let Some(a) = near(from, &|_| true) else {
            return vec![];
        };
        // (toward the open place nearest its end, which is as a rule where it
        // goes; if there is no way there, every place has been looked at)
        let aim = near(to, &|_| true);
        let ahead = |x: i32, y: i32| {
            aim.map_or(0, |(p, q)| {
                let (u, v) = (x.abs_diff(p), y.abs_diff(q));
                10 * u.max(v) + 4 * u.min(v)
            })
        };
        cost[ix(a.0, a.1)] = 0;
        heap.push(std::cmp::Reverse((ahead(a.0, a.1), 0u32, a)));
        while let Some(std::cmp::Reverse((_, c, (x, y)))) = heap.pop() {
            if aim == Some((x, y)) {
                break;
            }
            if c > cost[ix(x, y)] {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if (dx, dy) == (0, 0) || !open(nx, ny) || !open(nx, y) || !open(x, ny) {
                        continue;
                    }
                    if !water && !self.edges_clear(x, y, dx, dy, 0) {
                        continue;
                    }
                    // off the road is slow going; a boat keeps off the banks
                    let rough = if water {
                        (-1..=1).any(|v| (-1..=1).any(|u| !open(nx + u, ny + v)))
                    } else {
                        !self.road[idx(nx, ny)] && !matches!(self.t[idx(nx, ny)], T_COBBLE | T_DIRT)
                    };
                    let step = if dx != 0 && dy != 0 { 14 } else { 10 };
                    let nc = c + if rough { step * 3 } else { step };
                    if nc < cost[ix(nx, ny)] {
                        cost[ix(nx, ny)] = nc;
                        back[ix(nx, ny)] = ix(x, y);
                        heap.push(std::cmp::Reverse((nc + ahead(nx, ny), nc, (nx, ny))));
                    }
                }
            }
        }
        let Some(b) = near(to, &|i| cost[i] != u32::MAX) else {
            return vec![];
        };
        let mut k = ix(b.0, b.1);
        let mut way = vec![b];
        while back[k] != usize::MAX {
            k = back[k];
            way.push((k as i32 % W, k as i32 / W + y0));
        }
        way.reverse();
        way
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{KARAK, WOOD};

    #[test]
    fn wagons_go_between_the_towns_of_the_north() {
        for seed in [1, 42, 1997, 640] {
            let m = generate(seed);
            for (a, b) in [
                (TOWN, DUSKHOLD),
                (TOWN, VILLAGE),
                (TOWN, KARAK),
                (DUSKHOLD, KARAK),
            ] {
                let w = m.goods_way(a, b, false);
                assert!((25..260).contains(&w.len()), "{seed} {a} {b}: {}", w.len());
                for (t, end) in [(a, w[0]), (b, w[w.len() - 1])] {
                    assert_eq!(m.trade_town(end.0, end.1), Some(t), "{seed} {end:?}");
                }
            }
            assert_eq!(m.trade_region(120, 1140), Some(0));
        }
    }

    #[test]
    fn salt_goes_one_way_over_the_burning_sea_and_gold_the_other() {
        for seed in [1, 42, 1997, 640] {
            let m = generate(seed);
            for (a, b, gates) in [
                (TOWN, HRAFN, 1),
                (HRAFN, SKARV, 0),
                (TOWN, ZHURR, 1),
                (ZHURR, HARG, 0),
                (ZHURR, KILN, 0),
                (TOWN, VALE, 0),
                (TOWN, WOOD, 0),
                (VALE, HAVEN, 0),
                (WOOD, HAVEN, 0),
                (ZAFARAN, MILH, 0),
                (ZAFARAN, HAJAR, 0),
                (MILH, HAJAR, 0),
                (HAJAR, DZIMBA, 1),
                (DZIMBA, SAMAKI, 0),
            ] {
                let w = m.goods_way(a, b, false);
                assert!((25..420).contains(&w.len()), "{seed} {a} {b}: {}", w.len());
                for (t, end) in [(a, w[0]), (b, w[w.len() - 1])] {
                    assert_eq!(m.trade_town(end.0, end.1), Some(t), "{seed} {end:?}");
                }
                let far = (w.windows(2))
                    .filter(|p| (p[0].0 - p[1].0).abs().max((p[0].1 - p[1].1).abs()) > 1)
                    .count();
                assert_eq!(far, gates, "{seed} {a} {b}");
            }
        }
    }

    #[test]
    fn camels_go_to_the_desert_and_ships_to_rome() {
        for seed in [1, 42, 1997, 640] {
            let m = generate(seed);
            for (a, b) in [(SURYA, KANAK), (SURYA, SHABWA), (ROMA, OSTIA)] {
                let w = m.goods_way(a, b, false);
                assert!((25..260).contains(&w.len()), "{seed} {a} {b}: {}", w.len());
                for (t, end) in [(a, w[0]), (b, w[w.len() - 1])] {
                    assert_eq!(m.trade_town(end.0, end.1), Some(t), "{seed} {end:?}");
                }
                // on foot all the way, but for the one step through the gate
                let far = (w.windows(2))
                    .filter(|p| (p[0].0 - p[1].0).abs().max((p[0].1 - p[1].1).abs()) > 1)
                    .count();
                assert_eq!(far, (b == SHABWA) as usize, "{seed} {a} {b}");
            }
            let (out, home) = m.sea_way_of(KANAK, OSTIA);
            for (t, w, end) in [(KANAK, &out, 0), (OSTIA, &home, home.len() - 1)] {
                assert!(w.len() > 20, "{seed} {t}: {}", w.len());
                assert_eq!(m.trade_town(w[end].0, w[end].1), Some(t), "{seed}");
                assert!(w
                    .iter()
                    .all(|&(x, y)| matches!(m.t[idx(x, y)], T_WATER | T_BRIDGE)));
            }
        }
    }
}
