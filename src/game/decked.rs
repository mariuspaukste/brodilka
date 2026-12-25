//! A town in its best: on the day of a celebration (`fetes.rs`) there is
//! something by every door of the place it is kept in, something on its
//! lamp-posts, and swags along the fronts of its houses.
//!
//! Nothing of it is on the map: it is a list, made when the player comes near
//! and let go when the day is over, and it is in nobody's way. Drawn a tile at
//! a time with what stands there (`render/decked.rs`).
use super::*;
use crate::bake::{P_DECK, P_FETE};
use crate::world::hash;
use std::collections::HashMap;

/// how far from the middle of the celebration a town dresses up, and how much
/// further off the player still sees it
const TOWN: f32 = 42.0;
const SIGHT: f32 = 40.0;

/// What there is on a tile.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Deck {
    /// something standing: which prop
    Stand(usize),
    /// something upon the lamp-post
    Post(usize),
    /// a swag along the wall behind it, of a house to the north of it (`true`)
    /// or to the west; and by which house
    Swag(usize, bool, usize),
}
pub struct Decked {
    /// which celebration, and whether there was snow
    pub k: usize,
    snow: bool,
    pub on: HashMap<(i32, i32), Vec<Deck>>,
}

impl Game {
    /// Put it up or take it down, as the day and the player come and go.
    pub(super) fn decked_look(&mut self) {
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        let k = (0..fetes::FETES.len()).find(|&k| {
            let (x, y) = fetes::FETES[k].town();
            self.map.realm(x, y) == here
                && self.ents[0].dist(x as f32, y as f32) < TOWN + SIGHT
                && self.is_day(k)
        });
        let snow = self.sim.season_ix(crate::sim::Sim::day(self.time)) == 3;
        let now = self.decked.as_ref().map(|d| (d.k, d.snow));
        if now != k.map(|k| (k, snow)) {
            self.decked = k.map(|k| self.deck(k, snow));
        }
    }

    fn deck(&self, k: usize, snow: bool) -> Decked {
        let (cx, cy) = fetes::FETES[k].town();
        let mut on: HashMap<(i32, i32), Vec<Deck>> = HashMap::new();
        let near = |x: i32, y: i32| ((x - cx) as f32).hypot((y - cy) as f32) < TOWN;
        let kind = P_DECK + k * 3;
        // (where one can stand and nothing does)
        let free = |x: i32, y: i32| {
            inb(x, y)
                && self.map.obj(x, y) == O_NONE
                && self.map.passable(x, y)
                && self.map.building_at(x, y).is_none()
        };
        for (bi, b) in self.map.buildings.iter().enumerate() {
            if !near(b.x + b.w / 2, b.y + b.h / 2) || !dressed(b.style) {
                continue;
            }
            // its two fronts that are seen: along x, then along y
            let south = (b.x..b.x + b.w).map(|x| (x, b.y + b.h - 1, true));
            let east = (b.y..b.y + b.h).map(|y| (b.x + b.w - 1, y, false));
            for (x, y, s) in south.chain(east) {
                let (ox, oy) = if s { (x, y + 1) } else { (x + 1, y) };
                if !inb(ox, oy)
                    || self.map.building_at(ox, oy).is_some()
                    || self.map.building_at(x, y) != Some(bi)
                    || self.map.level(ox, oy) != self.map.level(x, y)
                {
                    continue;
                }
                on.entry((ox, oy))
                    .or_default()
                    .push(Deck::Swag(kind + 2, s, bi));
                if self.map.obj(x, y) != O_DOOR {
                    continue;
                }
                // one at either side of the door, or as near as there is room
                for t in [-1, 1] {
                    let at = [1, 2].into_iter().find_map(|n| {
                        let (u, v) = if s {
                            (ox + t * n, oy)
                        } else {
                            (ox, oy + t * n)
                        };
                        let door = [(u, v - 1), (u - 1, v)];
                        let clear = door.iter().all(|d| self.map.obj(d.0, d.1) != O_DOOR);
                        (free(u, v) && clear).then_some((u, v))
                    });
                    let Some(at) = at else {
                        continue;
                    };
                    let man = k == fetes::MIDWINTER && snow && hash(at.0, at.1, 71) < 0.4;
                    let what = if man { P_FETE + 9 } else { kind };
                    let v = on.entry(at).or_default();
                    if !v.iter().any(|d| matches!(d, Deck::Stand(_))) {
                        v.push(Deck::Stand(what));
                    }
                }
            }
        }
        for y in cy - TOWN as i32..=cy + TOWN as i32 {
            for x in cx - TOWN as i32..=cx + TOWN as i32 {
                if inb(x, y) && near(x, y) && self.map.obj(x, y) == O_LAMP {
                    on.entry((x, y)).or_default().push(Deck::Post(kind + 1));
                }
            }
        }
        Decked { k, snow, on }
    }
}

/// Houses put on swags; walls, towers and ruins do not.
fn dressed(style: u8) -> bool {
    !matches!(
        style,
        WALL_TOWER
            | WALL_CASTLE
            | WALL_FORT
            | WALL_BASTION
            | WALL_DROWNED
            | WALL_DROWNED_LOW
            | WALL_MUDWALL
            | WALL_ROMWALL
            | WALL_ROMTOWER
            | WALL_GREATWALL
            | WALL_GREATTOWER
            | WALL_AQUEDUCT
            | WALL_ARENA
            | WALL_GOTHIC
            | WALL_MANDAPA
            | WALL_MOONHALL
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_town_dresses_for_its_day_and_undresses_after() {
        for seed in [640, 1997] {
            let plan = include_str!("../../web/studio/plan.txt");
            assert_eq!(studio::hand_plan(plan, false), "");
            let mut g = Game::new(seed);
            studio::hand_plan("", false);
            g.create("Wren", false, 0, "warrior", [0, 0, 0]);
            g.dev.god = true;
            for k in 0..fetes::FETES.len() {
                let key = fetes::FETES[k].key;
                assert!(!g.console(&format!("festival {key}")).starts_with('!'));
                for _ in 0..60 {
                    g.update(1.0 / 30.0);
                }
                let d = g.decked.as_ref().unwrap_or_else(|| panic!("{seed}: {key}"));
                assert_eq!(d.k, k);
                let all: Vec<Deck> = d.on.values().flatten().copied().collect();
                let swags = all.iter().filter(|d| matches!(d, Deck::Swag(..))).count();
                let stands = all.iter().filter(|d| matches!(d, Deck::Stand(_))).count();
                assert!(swags > 60 && stands > 5, "{seed}: {key} {swags} {stands}");
                // nothing before a door, and nothing on top of something else
                for (&(x, y), v) in &d.on {
                    assert!(g.map.building_at(x, y).is_none());
                    if v.iter().any(|d| matches!(d, Deck::Stand(_))) {
                        assert!(g.map.passable(x, y) && g.map.obj(x, y) == O_NONE);
                        assert!(g.map.obj(x, y - 1) != O_DOOR && g.map.obj(x - 1, y) != O_DOOR);
                    }
                }
                // (and it can be drawn)
                (g.w, g.h) = (390.0, 780.0);
                g.apply_zoom();
                g.snap_camera();
                g.render();
                g.console("festival off");
                g.time = 22.3 * crate::sim::DAY;
                for _ in 0..60 {
                    g.update(1.0 / 30.0);
                }
                assert!(g.decked.is_none(), "{seed}: {key}");
            }
        }
    }
}
