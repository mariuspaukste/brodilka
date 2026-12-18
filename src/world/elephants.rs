//! The elephant herds of the tropics (`game/elephant.rs` has their ways,
//! `bake/elephant.rs` their figure).
//!
//! Made after the rest of the land, they take nothing from its stream of
//! chance: three herds on the low, open grass of the tropics, away from the
//! guarded cities and the bamboo groves, where there is the most room and
//! water near at hand. Each herd is a bull, cows and a calf.

use super::*;

/// how many herds, how far apart their grounds at least, and the reach of
/// each ground
const HERDS: usize = 3;
const APART: i32 = 36;
const R: i32 = 8;
/// elephants to a herd: the bull, the calf, and the rest cows
const HERD: usize = 4;

impl Map {
    pub(super) fn elephant_herds(&mut self) {
        // open low grass the wild may have
        let open = |m: &Map, x: i32, y: i32| {
            let i = idx(x, y);
            m.tropic(x, y)
                && m.t[i] == T_GRASS
                && m.lv[i] <= 1
                && m.reach[i]
                && !m.road[i]
                && m.bld[i] == 0
                && !m.guarded(x, y)
                && matches!(m.o[i], O_NONE | O_BUSH | O_FLOWERS)
        };
        let groves = self.groves.clone();
        let mut best: Vec<(i32, i32, i32)> = vec![];
        for cy in (NORTH_H..TROPIC_H - R).step_by(3) {
            for cx in (R..W - R).step_by(3) {
                if !open(self, cx, cy)
                    || groves
                        .iter()
                        .any(|&(gx, gy)| (gx - cx).abs().max((gy - cy).abs()) < 2 * R + 6)
                {
                    continue;
                }
                let (mut room, mut water) = (0, 0);
                for y in cy - R - 3..=cy + R + 3 {
                    for x in cx - R - 3..=cx + R + 3 {
                        if !inb(x, y) {
                            continue;
                        }
                        let inner = (x - cx).abs().max((y - cy).abs()) <= R;
                        if inner && open(self, x, y) {
                            room += 1;
                        } else if self.t[idx(x, y)] == T_WATER {
                            water = 1;
                        }
                    }
                }
                best.push((room + water * 40, cx, cy));
            }
        }
        best.sort_by(|a, b| b.0.cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        let mut chosen: Vec<(i32, i32)> = vec![];
        for (_, x, y) in best {
            if chosen.len() == HERDS {
                break;
            }
            if chosen
                .iter()
                .all(|&(cx, cy)| (cx - x).abs().max((cy - y).abs()) >= APART)
            {
                chosen.push((x, y));
            }
        }
        for &(cx, cy) in &chosen {
            self.spawns.push(("elephant", cx, cy, R - 2, HERD));
        }
        self.herds = chosen;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tropics_have_elephant_herds_on_open_grass() {
        for seed in [1997, 42, 7] {
            let m = generate(seed);
            assert_eq!(m.herds.len(), HERDS, "seed {seed}");
            for &(x, y) in &m.herds {
                assert!(m.tropic(x, y));
                assert!(!m.guarded(x, y));
                assert!(m
                    .spawns
                    .iter()
                    .any(|s| s.0 == "elephant" && (s.1, s.2) == (x, y)));
                // room to roam
                let open = (y - 4..=y + 4)
                    .flat_map(|yy| (x - 4..=x + 4).map(move |xx| (xx, yy)))
                    .filter(|&(xx, yy)| m.passable(xx, yy) && m.reach[idx(xx, yy)])
                    .count();
                assert!(open >= 40, "seed {seed}: only {open} open about {x},{y}");
                // away from the pandas' groves
                for &(gx, gy) in &m.groves {
                    assert!((gx - x).abs().max((gy - y).abs()) >= 2 * R);
                }
            }
        }
    }
}
