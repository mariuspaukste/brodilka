//! Going down into the Undercroft and back up, and what waits there
//! (`world/under.rs` hews it).
//!
//! Once the thing that came up through Gloamhold's hatch is dead, the hatch
//! leads down: steps into the dark, to the Undercroft's first hall, where a
//! hatch leads back up. It is never day there: a lantern (or a nightsight
//! potion) is the only light. Its strongboxes hold gold and gems and a fine
//! thing or two, and are full again each time the world is loaded.
use super::*;
use crate::world::{GLOAM, HATCH};

/// the light underground: a night with no moon
const UNDER_LIGHT: (f32, u32) = (0.62, 0x000000ff);

/// In-game days between the Undercroft's strongboxes being filled again.
pub const RESTOCK_DAYS: i64 = 3;

impl Game {
    /// Is the player in the Undercroft?
    pub fn in_under(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        self.map.in_under(x, y)
    }

    /// The light under the ground, if that is where the player is.
    pub fn under_light(&self) -> Option<(f32, u32)> {
        if self.in_deep() {
            // Dolgrim's halls are vast, and a little grey light comes down
            // its old shafts from the mountain tops: the dark is not so deep
            return Some(super::dolgrim::DEEP_LIGHT);
        }
        self.below().then_some(UNDER_LIGHT)
    }

    /// The crypt stair by the old graveyard, or its foot below, if the
    /// player stands by one: true when taken.
    pub(crate) fn take_crypt(&mut self) -> bool {
        let (up, down) = self.map.crypt;
        let near = |g: &Game, p: (i32, i32)| g.ents[0].dist(p.0 as f32, p.1 as f32) <= 2.5;
        if near(self, up) && !self.in_under() {
            self.go_through(down, true);
            true
        } else if near(self, down) && self.in_under() {
            self.go_through(up, false);
            true
        } else {
            false
        }
    }

    /// Down through Gloamhold's hatch, or up through the Undercroft's.
    pub(crate) fn take_hatch(&mut self, down: bool) {
        let (gx, gy) = (GLOAM.0 + HATCH.0, GLOAM.1 + HATCH.1);
        let to = if down { self.map.under_hatch } else { (gx, gy) };
        self.go_through(to, down);
    }

    fn go_through(&mut self, to: (i32, i32), down: bool) {
        let say = match (down, self.map.in_gloam(to.0, to.1)) {
            (true, _) => "You go down the steps into the dark. The air is cold and smells of old stone and older things.",
            (false, true) => "You climb back up into Gloamhold's hall. Someone has laid the table again.",
            (false, false) => "You climb the crypt stair and push up a slab into the grey air of the graveyard.",
        };
        self.step_through(to, say);
    }

    /// Take a stair or a hatch to `(tx, ty)`, followers at heel, and say how
    /// it went.
    pub(crate) fn step_through(&mut self, (tx, ty): (i32, i32), say: &str) {
        let to = [(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (-1, 1), (1, -1)]
            .into_iter()
            .map(|(dx, dy)| (tx + dx, ty + dy))
            .find(|&(x, y)| self.map.passable(x, y) && !self.occupied(x, y, 0))
            .unwrap_or((tx + 1, ty));
        let followers: Vec<usize> = self
            .pets()
            .into_iter()
            .filter(|&i| self.ents[i].pet == pets::P_FOLLOW)
            .collect();
        if self.pl.riding {
            let w = self.steed_word();
            self.msg(
                &format!("Thy {w} will not take the steps. Get down first."),
                C_WARN,
            );
            return;
        }
        self.cancel_activity();
        self.sfx_me(sfx::S_CREAK);
        let p = &mut self.ents[0];
        p.x = to.0 as f32;
        p.y = to.1 as f32;
        p.path.clear();
        p.combat.target = 0;
        self.pl.chase = false;
        self.pl.pending = Pending::None;
        self.snap_camera();
        for i in followers {
            self.heel(i);
        }
        self.msg(say, C_LORE);
        self.build_minimap();
        self.mini_ver += 1;
        self.touch_ui();
    }

    /// Which of the Undercroft's strongboxes have been emptied, by their
    /// place in the map's list (kept in the save, so a reload does not
    /// fill them again).
    pub fn emptied_under_chests(&self) -> Vec<usize> {
        self.map
            .strongboxes()
            .iter()
            .enumerate()
            .filter(|(_, &(x, y))| {
                !self.corpses.iter().any(|c| {
                    c.name == treasure::CHEST
                        && c.x == x
                        && c.y == y
                        && (c.gold > 0 || !c.items.is_empty())
                })
            })
            .map(|(k, _)| k)
            .collect()
    }

    /// After a load: the strongboxes the player emptied stand empty again.
    pub(crate) fn empty_under_chests(&mut self, which: &[usize]) {
        for &k in which {
            let Some(&(x, y)) = self.map.strongboxes().get(k) else {
                continue;
            };
            if let Some(c) = self
                .corpses
                .iter_mut()
                .find(|c| c.name == treasure::CHEST && c.x == x && c.y == y)
            {
                c.items.clear();
                c.gold = 0;
                let id = c.id;
                self.locks.retain(|l| l.0 != id);
            }
        }
    }

    /// The Undercroft's strongboxes, filled (at the start of a world).
    /// What one of the Undercroft's strongboxes holds when filled.
    fn under_hoard(&mut self, k: usize) -> (Vec<Item>, i64) {
        // Dolgrim's come after the Undercroft's (`game/dolgrim.rs`)
        if let Some(d) = k.checked_sub(self.map.under_chests.len()) {
            return self.deep_hoard(d);
        }
        let gold = self.rng.range(120, 400) as i64;
        let mut items = vec![Item::new(
            item_idx(self.rng.pick(&GEMS)),
            self.rng.range(1, 3) as u32,
        )];
        if k % 2 == 0 {
            items.push(Item::new(item_idx("healpotion"), 2));
        }
        if self.rng.chance(0.4) {
            let w = *self
                .rng
                .pick(&["longsword", "warhammer", "longbow", "chainmail", "heater"]);
            let mut it = Item::new(item_idx(w), 1);
            it.exc = self.rng.chance(0.4);
            items.push(it);
        }
        // and now and then arms with a virtue in them
        if self.rng.chance(0.3) {
            let it = self.magic_item(3);
            items.push(it);
        }
        if self.rng.chance(0.25) {
            items.push(Item::new(item_idx("tmap"), 1));
        }
        (items, gold)
    }

    pub(crate) fn fill_under_chests(&mut self) {
        let spots = self.map.strongboxes();
        for (k, (x, y)) in spots.into_iter().enumerate() {
            let (items, gold) = self.under_hoard(k);
            let id = self.nid();
            let lock = self.rng.range(150, 650);
            self.lock_chest(id, lock);
            self.corpses.push(Corpse {
                id,
                x,
                y,
                name: treasure::CHEST.into(),
                items,
                gold,
                t: f32::INFINITY,
                player: false,
                size: 1.0,
                color: 0x6a4628ff,
                look: None,
                dir8: 3,
                age: 10.0,
            });
        }
    }

    /// Every few days whoever keeps the Undercroft fills its strongboxes
    /// again, and locks them (unless the player is standing in the room).
    pub(crate) fn restock_tick(&mut self) {
        let day = crate::sim::Sim::day(self.time);
        if self.restock_day == i64::MIN {
            self.restock_day = day;
        }
        if day < self.restock_day + RESTOCK_DAYS {
            return;
        }
        self.restock_day = day;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        for k in self.emptied_under_chests() {
            let (x, y) = self.map.strongboxes()[k];
            if self.ents[0].fl == 0 && ((x as f32 - px).abs()).max((y as f32 - py).abs()) < 10.0 {
                continue;
            }
            let (items, gold) = self.under_hoard(k);
            let lock = self.rng.range(150, 650);
            let Some(c) = self
                .corpses
                .iter_mut()
                .find(|c| c.name == treasure::CHEST && c.x == x && c.y == y)
            else {
                continue;
            };
            c.items = items;
            c.gold = gold;
            let id = c.id;
            self.lock_chest(id, lock);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emptied_strongboxes_stay_empty_through_a_save() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let (x, y) = g.map.under_chests[0];
        let c = g.corpses.iter_mut().find(|c| c.x == x && c.y == y).unwrap();
        c.items.clear();
        c.gold = 0;
        assert_eq!(g.emptied_under_chests(), vec![0]);
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        let c = h.corpses.iter().find(|c| c.x == x && c.y == y).unwrap();
        assert!(c.items.is_empty() && c.gold == 0, "not filled again");
        assert_eq!(h.emptied_under_chests(), vec![0]);
        // until the keepers of the place fill it again, days later
        h.update(0.05);
        h.time += crate::sim::DAY * RESTOCK_DAYS as f32 + 1.0;
        h.restock_tick();
        assert!(h.emptied_under_chests().is_empty(), "filled again");
    }

    #[test]
    fn down_the_hatch_and_back_up() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        assert!(g
            .corpses
            .iter()
            .any(|c| c.name == treasure::CHEST && g.map.in_under(c.x, c.y)));
        // before its thing is slain, the hatch only lets it up
        let (hx, hy) = (GLOAM.0 + HATCH.0, GLOAM.1 + HATCH.1);
        g.ents[0].x = hx as f32;
        g.ents[0].y = (hy + 1) as f32;
        g.quests.cellar = 3;
        g.open_hatch();
        assert!(g.in_under(), "down");
        assert_eq!(g.view_realm(), R_UNDER);
        assert!(g.under_light().is_some());
        // dark at noon, so the lantern burns
        g.time = 0.25 * crate::sim::DAY;
        assert!(g.lamp_lit());
        assert_eq!(g.weather().0, sky::Weather::Clear);
        // and back up by its own hatch
        g.open_hatch();
        assert!(!g.in_under());
        assert!(g.ents[0].dist(hx as f32, hy as f32) < 2.0);
    }
}
