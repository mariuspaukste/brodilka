//! The old woods of the North, where the walking trees still go about
//! (`game/treefolk.rs` has their ways, `bake/treefolk.rs` their figure).
//!
//! An old wood is a stretch of the North thick with trees, in the wild and
//! away from any guarded place or building: the one nearest the orc camp
//! (but not on top of it), whose trees have a long quarrel with the orcs,
//! and the deepest few others, far apart. Each keeps two or three of the
//! tree-folk.

use super::*;

/// how many old woods, how far apart at least, and the radius their trees
/// wander and are counted over
const WOODS: usize = 4;
const APART: i32 = 36;
const R: i32 = 5;
/// how thick with trees (of the 121 tiles round it) a wood must be
const THICK: i32 = 40;

impl Map {
    pub(super) fn old_woods(&mut self) {
        let open = |m: &Map, x: i32, y: i32| {
            let i = idx(x, y);
            inb(x, y)
                && m.realm(x, y) == R_NORTH
                && m.reach[i]
                && m.passable(x, y)
                && m.bld[i] == 0
                && !m.guarded(x, y)
                && !m.road[i]
        };
        // the buildings, and room round them: a wood with a house in it is
        // no longer an old one
        let near_building = |m: &Map, x: i32, y: i32| {
            m.buildings
                .iter()
                .any(|b| x > b.x - 8 && x < b.x + b.w + 8 && y > b.y - 8 && y < b.y + b.h + 8)
        };
        let mut woods: Vec<(i32, i32, i32)> = vec![];
        for cy in (R..NORTH_H - R).step_by(3) {
            for cx in (R..W - R).step_by(3) {
                if !open(self, cx, cy) || near_building(self, cx, cy) {
                    continue;
                }
                let mut n = 0;
                for y in cy - R..=cy + R {
                    for x in cx - R..=cx + R {
                        if self.in_wood(x, y) {
                            n += 1;
                        }
                    }
                }
                if n >= THICK {
                    woods.push((n, cx, cy));
                }
            }
        }
        let far =
            |a: (i32, i32), b: (i32, i32), d: i32| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2) >= d * d;
        let mut chosen: Vec<((i32, i32), usize)> = vec![];
        // the wood by the orc camp: near enough for the orcs to stray into
        let orcs = self
            .spawns
            .iter()
            .find(|s| s.0 == "orc" && self.realm(s.1, s.2) == R_NORTH)
            .map(|s| (s.1, s.2));
        if let Some(o) = orcs {
            if let Some(&(_, x, y)) = woods
                .iter()
                .filter(|w| far((w.1, w.2), o, 14))
                .min_by_key(|w| (w.1 - o.0).pow(2) + (w.2 - o.1).pow(2))
            {
                chosen.push(((x, y), 3));
            }
        }
        // and the deepest of the rest
        woods.sort_by_key(|w| (-w.0, w.2, w.1));
        for &(_, x, y) in &woods {
            if chosen.len() >= WOODS {
                break;
            }
            if chosen.iter().all(|&(c, _)| far(c, (x, y), APART)) {
                chosen.push(((x, y), 2));
            }
        }
        for ((x, y), n) in chosen {
            self.spawns.push(("walkingtree", x, y, R - 1, n));
            self.old_woods.push((x, y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_north_has_old_woods_and_one_by_the_orcs() {
        for seed in [1, 42, 1997] {
            let m = generate(seed);
            assert!(m.old_woods.len() >= 3, "seed {seed}");
            for &(x, y) in &m.old_woods {
                assert_eq!(m.realm(x, y), R_NORTH);
                assert!(!m.guarded(x, y));
                assert!(m
                    .spawns
                    .iter()
                    .any(|s| s.0 == "walkingtree" && (s.1, s.2) == (x, y)));
            }
        }
        let m = generate(1997);
        let orcs = m.spawns.iter().find(|s| s.0 == "orc").unwrap();
        let (x, y) = m.old_woods[0];
        let d = (((x - orcs.1).pow(2) + (y - orcs.2).pow(2)) as f32).sqrt();
        assert!((14.0..40.0).contains(&d), "{d}");
    }
}
