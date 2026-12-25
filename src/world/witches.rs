//! Where the witches live (`game/witches.rs` has their ways, `bake/witch.rs`
//! their things): deep in the woods of the North, away from every road,
//! house and guarded place, each well away from the next.
//!
//! Three have **cottages** that stay where they were put: wattle and thatch,
//! none of it straight, a yard before the door with the pot, the herbs, the
//! broom, and a skull on a post at either side of the way in. Three have a
//! **hut on hen's legs**, which does not stay; what stays is a trodden
//! clearing, with a mortar in it, a tree hung with charms, and a nest.
use super::*;
use crate::bake::P_WITCH;

/// How many of either there are.
const COTTAGES: usize = 3;
const HUTS: usize = 3;
/// how far from one another
const APART: i32 = 34;
/// how far a clearing goes from its middle
const YARD: (i32, i32) = (7, 7);
/// what the plan (`web/studio/plan.txt`) has built or set a quest in, and how
/// wide of it to keep: the Moonwell, Amberwood's hall, a tale or two
const KEEP_OFF: [(i32, i32, i32); 4] =
    [(211, 80, 25), (198, 213, 24), (207, 123, 16), (42, 80, 16)];

/// A witch's place: the middle of its clearing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haunt {
    pub x: i32,
    pub y: i32,
    /// hers is a hut that walks
    pub hut: bool,
    /// where she is to be found, in a cottage
    pub at: (i32, i32),
}

impl Map {
    /// About a witch's place, her hens and all.
    pub fn by_witch(&self, x: i32, y: i32) -> bool {
        (self.haunts.iter()).any(|h| (h.x - x).abs() < 12 && (h.y - y).abs() < 12)
    }
    fn hex_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let i = idx(x, y);
        self.o[i] = if k == 4 { O_PROP_SOFT } else { O_PROP };
        self.style[i] = PAGE_TWO | if turn { FACE_S } else { 0 };
        self.res[i] = (P_WITCH + k - 256) as u8;
    }

    /// Set down the witches' places.
    pub(super) fn witches(&mut self, seed: u32) {
        // room for a yard, as good as level, and trees all about it
        let (hw, hh) = YARD;
        let mut found: Vec<(i32, i32, i32)> = vec![];
        let far =
            |a: (i32, i32), b: (i32, i32), d: i32| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2) >= d * d;
        // every house, and what has a wall round it
        let walls: Vec<(i32, i32, i32, i32)> = (self.buildings.iter())
            .map(|b| (b.x, b.y, b.w, b.h))
            .chain([GLOAM, MORV, HOLLOW])
            .collect();
        let clear = |&(x, y, w, h): &(i32, i32, i32, i32), c: (i32, i32), d: i32| {
            c.0 < x - d || c.1 < y - d || c.0 >= x + w + d || c.1 >= y + h + d
        };
        // (what roams about there, and how far it does)
        let dens: Vec<(i32, i32, i32)> = (self.spawns.iter())
            .filter(|s| self.realm(s.1, s.2) == R_NORTH)
            .filter(|s| !matches!(s.0, "deer" | "hen" | "cat" | "rat" | "pigeon" | "sheep"))
            .map(|s| (s.1, s.2, s.3))
            .collect();
        for cy in (hh + 4..NORTH_H - hh - 4).step_by(2) {
            for cx in (hw + 4..W - hw - 4).step_by(2) {
                let i = idx(cx, cy);
                if self.realm(cx, cy) != R_NORTH || !self.reach[i] {
                    continue;
                }
                let lv = self.lv[i];
                let (mut ok, mut trees, mut off) = (true, 0, 0);
                'look: for y in cy - hh - 2..=cy + hh + 2 {
                    for x in cx - hw - 2..=cx + hw + 2 {
                        let i = idx(x, y);
                        trees += self.in_wood(x, y) as i32;
                        let yard = (x - cx).abs() <= hw && (y - cy).abs() <= hh;
                        ok = !self.road[i]
                            && self.o[i] != O_CROP
                            && !matches!(self.t[i], T_FLOOR | T_COBBLE | T_BRIDGE)
                            && !matches!(self.o[i], O_WALL | O_DOOR)
                            && !self.guarded(x, y)
                            && (!yard
                                || self.lv[i].abs_diff(lv) <= 1
                                    && !matches!(
                                        self.t[i],
                                        T_WATER | T_MOUNT | T_VOID | T_FLOOR | T_BRIDGE
                                    ));
                        off += (yard && self.lv[i] != lv) as i32;
                        if !ok {
                            break 'look;
                        }
                    }
                }
                let c = (cx, cy);
                ok = ok
                    && trees >= 14
                    && self.old_woods.iter().all(|&w| far(w, c, 15))
                    && KEEP_OFF.iter().all(|&(x, y, r)| far((x, y), c, r))
                    && dens.iter().all(|&(x, y, _)| far((x, y), c, 10))
                    && self.pois.iter().all(|p| far((p.1, p.2), c, 11))
                    && walls.iter().all(|b| clear(b, c, 10));
                if ok {
                    // (better not by a field, or a keep, or where the trolls
                    // go about; but some worlds have only so much wood)
                    let farm = self.farms.iter().any(|&(x0, y0, x1, y1)| {
                        cx > x0 - 13 && cy > y0 - 13 && cx < x1 + 13 && cy < y1 + 13
                    });
                    let den = dens.iter().any(|&(x, y, r)| !far((x, y), c, 9 + r));
                    let keep = walls.iter().any(|b| !clear(b, c, 20));
                    let bad = 90 * den as i32 + 60 * farm as i32 + 60 * keep as i32;
                    found.push((trees - off / 3 - bad, cx, cy));
                }
            }
        }
        // the deepest of the woods first
        found.sort_by_key(|f| (-f.0, f.2, f.1));
        let mut rng = Rng::new(seed as u64 ^ 0x0ba_baba);
        for apart in [APART, APART * 2 / 3, APART / 2] {
            for &(_, x, y) in &found {
                let n = self.haunts.len();
                if n >= COTTAGES + HUTS {
                    return;
                }
                if self.haunts.iter().any(|h| !far((h.x, h.y), (x, y), apart)) {
                    continue;
                }
                self.level_yard(x, y);
                if n % 2 == 0 {
                    self.hut_glade(x, y, &mut rng);
                } else {
                    self.witch_cottage(x, y, &mut rng);
                }
            }
        }
    }

    /// Make a yard level, with a slope wherever the ground about it is a step
    /// higher or lower.
    fn level_yard(&mut self, x: i32, y: i32) {
        let (hw, hh) = YARD;
        let lv = self.lv[idx(x, y)];
        for yy in y - hh..=y + hh {
            for xx in x - hw..=x + hw {
                let i = idx(xx, yy);
                self.lv[i] = lv;
                self.ramp[i] = false;
            }
        }
        for k in -hw..=hw {
            for (dx, dy, ox, oy) in [
                (k, -hh, 0, -1),
                (k, hh, 0, 1),
                (-hw, k, -1, 0),
                (hw, k, 1, 0),
            ] {
                let (a, b) = (idx(x + dx, y + dy), idx(x + dx + ox, y + dy + oy));
                if matches!(self.t[b], T_WATER | T_MOUNT) {
                    continue;
                }
                if self.lv[b] == lv + 1 {
                    self.ramp[a] = true;
                } else if self.lv[b] + 1 == lv {
                    self.ramp[b] = true;
                }
            }
        }
    }

    /// Fell what stands within `rx`, `ry` of (x, y), and tread the ground
    /// bare in the midst of it.
    fn glade(&mut self, x: i32, y: i32, rx: i32, ry: i32, rng: &mut Rng) {
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let d = (dx as f32 / rx as f32).powi(2) + (dy as f32 / ry as f32).powi(2);
                let i = idx(x + dx, y + dy);
                if d < 1.05 {
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    self.t[i] = if d < 0.3 + 0.25 * rng.f() {
                        T_DIRT
                    } else {
                        T_GRASS
                    };
                }
            }
        }
    }

    /// What goes about on hen's legs goes about here.
    fn hut_glade(&mut self, x: i32, y: i32, rng: &mut Rng) {
        self.glade(x, y, 6, 6, rng);
        for (dx, dy, k, turn) in [
            (-4, -3, 9, false),
            (-1, -5, 10, false),
            (4, -3, 6, false),
            (-5, 1, 3, true),
            (4, 3, 7, false),
            (-3, 4, 1, false),
            (2, 5, 1, true),
            (-1, 5, 4, false),
            (5, 0, 4, true),
        ] {
            self.hex_put(x + dx, y + dy, k, turn);
        }
        self.haunts.push(Haunt {
            x,
            y,
            hut: true,
            at: (x, y),
        });
    }

    fn witch_cottage(&mut self, x: i32, y: i32, rng: &mut Rng) {
        self.glade(x, y + 3, 6, 4, rng);
        let (bx, by) = (x - 4, y - 6);
        for yy in by - 1..=by + 7 {
            for xx in bx - 1..=bx + 8 {
                let i = idx(xx, yy);
                self.o[i] = O_NONE;
                self.style[i] = 0;
            }
        }
        self.emp_home(bx, by, WALL_CROOK, 0);
        // (it is not one of the townsfolk who lives here)
        self.npcs.pop();
        // what she has in the house, where there is room for it
        let mut free: Vec<(i32, i32)> = vec![];
        for yy in by + 1..by + 5 {
            for xx in bx + 1..bx + 7 {
                if self.o[idx(xx, yy)] == O_NONE {
                    free.push((xx, yy));
                }
            }
        }
        if let Some(&(xx, yy)) = free.iter().find(|f| f.1 == by + 1) {
            self.hex_put(xx, yy, 8, true);
        }
        // and she, where one can walk in to her
        free.sort_by_key(|&(xx, yy)| (xx - bx - 3).pow(2) + (yy - by - 3).pow(2));
        let at = (free.into_iter())
            .find(|&(xx, yy)| {
                let i = idx(xx, yy);
                self.o[i] == O_NONE && self.find_path(bx + 3, by + 6, xx, yy, 0).is_some()
            })
            .unwrap_or((bx + 3, by + 4));
        for (dx, dy, k, turn) in [
            (-2, 3, 0, false),
            (-5, 3, 2, false),
            (3, 2, 5, true),
            (-2, 7, 1, false),
            (2, 7, 1, true),
            (5, 4, 3, false),
            (4, 5, 4, false),
            (-4, 6, 4, true),
            (-5, 1, 9, true),
        ] {
            let i = idx(x + dx, y + dy);
            if self.o[i] == O_NONE && self.t[i] != T_FLOOR {
                self.hex_put(x + dx, y + dy, k, turn);
            }
        }
        self.haunts.push(Haunt {
            x,
            y: y + 4,
            hut: false,
            at,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_witches_live_deep_in_the_woods_and_can_be_come_to() {
        for seed in [1, 42, 640, 1997, 7] {
            let mut m = generate(seed);
            let v = m.haunts.clone();
            assert_eq!(v.len(), COTTAGES + HUTS, "seed {seed}: {v:?}");
            assert_eq!(v.iter().filter(|h| h.hut).count(), HUTS);
            for (k, h) in v.iter().enumerate() {
                assert_eq!(m.realm(h.x, h.y), R_NORTH);
                assert!(!m.guarded(h.x, h.y) && m.passable(h.x, h.y), "{seed} {h:?}");
                for o in &v[..k] {
                    assert!((h.x - o.x).abs() + (h.y - o.y).abs() >= 16, "{seed} {h:?}");
                }
                // she can be spoken to from the clearing, and it be come to
                // from the wild about it
                let (x, y) = h.at;
                let ways = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b)));
                let open = ways
                    .filter(|&w| w != (0, 0))
                    .filter(|&(a, b)| {
                        let from = m.nearest_open(h.x + a * 11, h.y + b * 11, 4);
                        from.is_some_and(|f| m.find_path(f.0, f.1, h.x, h.y, 1).is_some())
                    })
                    .count();
                assert!(open >= 3, "{seed} {h:?}: {open}");
                if !h.hut {
                    let b = &m.buildings[m.building_at(x, y).unwrap()];
                    assert_eq!(b.style & 0x7f, WALL_CROOK);
                    assert!(m.find_path(h.x, h.y, x, y, 0).is_some(), "{seed} {h:?}");
                }
            }
        }
    }
}
