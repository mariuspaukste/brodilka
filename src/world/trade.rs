//! Where the towns of the economy (`economy.rs`) lie, and the ways goods go
//! between them: found on the map once it is made, by the roads where there
//! are any.
use super::china::*;
use super::vela::{VELA_END, VELA_Y0};
use super::*;
use crate::economy::{DUSKHOLD, PORT, REGIONS, TOWN, VELA, VILLAGE};

/// in Velaquara, the quay by the harbour, and where its ships lie
const VELA_QUAY: (i32, i32) = (227, 846);
const VELA_BERTH: (i32, i32) = (234, 847);

impl Map {
    /// The town whose market a place goes by (its number in
    /// `economy::TOWN_NAMES`): the nearest, and not too far away.
    pub fn trade_town(&self, x: i32, y: i32) -> Option<usize> {
        let land = REGIONS[self.trade_region(x, y)?].clone();
        // (the empire's roads are long; in the North each has its own land)
        let far = if land.contains(&TOWN) { 12 } else { 40 };
        if self.in_vela(x, y) {
            return Some(VELA);
        }
        land.filter(|&t| t != VELA)
            .map(|t| (self.city_away(t, x, y), t))
            .min()
            .filter(|&(d, _)| d <= far)
            .map(|(_, t)| t)
    }
    /// Which part of the world this is, of those that trade within
    /// themselves and are kept account of (`economy::REGIONS`).
    pub fn trade_region(&self, x: i32, y: i32) -> Option<usize> {
        if self.chinese(x, y) || self.in_vela(x, y) {
            Some(0)
        } else {
            (self.realm(x, y) == realms::R_NORTH && inb(x, y)).then_some(1)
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
        let band = if from < TOWN {
            (CH_Y0, CH_Y1)
        } else {
            (0, 200)
        };
        self.way_between(band, a, b, water)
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
                .map(|y| (W - 2, y))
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
        // the nearest place to begin or end, of those one can get to
        let near = |(cx, cy): (i32, i32), got: &dyn Fn(usize) -> bool| {
            let mut best = None;
            for y in (cy - 40).max(y0 + 1)..(cy + 40).min(y1 - 1) {
                for x in (cx - 40).max(1)..(cx + 40).min(W - 1) {
                    if open(x, y)
                        && got(ix(x, y))
                        && (water && seen[ix(x, y)]
                            || !water && (y1 <= 200 || self.road[idx(x, y)]))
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
        cost[ix(a.0, a.1)] = 0;
        heap.push(std::cmp::Reverse((0u32, a)));
        while let Some(std::cmp::Reverse((c, (x, y)))) = heap.pop() {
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
                        !self.road[idx(nx, ny)] && self.t[idx(nx, ny)] != T_COBBLE
                    };
                    let step = if dx != 0 && dy != 0 { 14 } else { 10 };
                    let nc = c + if rough { step * 3 } else { step };
                    if nc < cost[ix(nx, ny)] {
                        cost[ix(nx, ny)] = nc;
                        back[ix(nx, ny)] = ix(x, y);
                        heap.push(std::cmp::Reverse((nc, (nx, ny))));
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
    use crate::economy::KARAK;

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
            assert_eq!(m.trade_region(205, 272), None, "the tropics keep no books");
        }
    }
}
