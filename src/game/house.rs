//! A house of one's own, as in Ultima Online: a deed bought from a
//! provisioner, used on open ground, raises a small timber house there with
//! the player north of its door. One house to a player. Its strongbox opens
//! on the bank box, so what is kept at home is kept at the bank too. Its
//! place is saved, and the house is put up again when the world is loaded.
use super::*;
use crate::world::house::{HOUSE_W, PLOT_H};

/// a house's price, as the deed
pub const DEED_PRICE: i32 = 2500;

impl Game {
    /// The player's house, if they have one: its corner.
    pub fn house_at(&self) -> Option<(i32, i32)> {
        self.pl.house
    }

    /// The garden gate before the player's house, where one comes home:
    /// the tile the deed's user stood on.
    pub fn house_gate(&self) -> Option<(i32, i32)> {
        self.pl.house.map(|(bx, by)| (bx + 4, by + PLOT_H + 1))
    }

    /// Standing in the player's own house?
    pub fn in_own_house(&self) -> bool {
        let Some((bx, by)) = self.pl.house else {
            return false;
        };
        let (x, y) = self.ents[0].tile();
        self.map.in_house((bx, by), x, y)
    }

    /// The deed used: find the ground and raise the house.
    pub(crate) fn use_deed(&mut self) {
        if self.pl.house.is_some() {
            self.msg("Thou hast a house already.", C_WARN);
            return;
        }
        if self.pl.ghost || self.ents[0].fl > 0 {
            return;
        }
        let (px, py) = self.ents[0].tile();
        // the garden gate a step in front of the player, the garden and the
        // house beyond it; else anywhere close about
        let mut tries = vec![(px - 4, py - PLOT_H - 1)];
        for dy in -PLOT_H - 6..=4 {
            for dx in -HOUSE_W..=1 {
                tries.push((px + dx, py + dy));
            }
        }
        let Some(&(bx, by)) = tries.iter().find(|&&(x, y)| self.map.house_fits(x, y)) else {
            // say where the nearest ground for one lies
            let realm = self.map.realm(px, py);
            let near = (1..60).find_map(|r| {
                (-r..=r)
                    .flat_map(|d| {
                        [
                            (px + d, py - r),
                            (px + d, py + r),
                            (px - r, py + d),
                            (px + r, py + d),
                        ]
                    })
                    .find(|&(x, y)| {
                        inb(x, y)
                            && self.map.realm(x, y) == realm
                            && self.map.house_fits(x - 4, y - PLOT_H - 1)
                    })
                    .map(|p| (r, p))
            });
            let line = match near {
                Some((r, p)) => format!(
                    "There is no room for a house here: it wants open, level ground away from towns and roads. The nearest such ground lies some {r} paces to the {}.",
                    self.compass_to(p)
                ),
                None => "There is no room for a house anywhere near: it wants open, level ground away from towns and roads.".to_string(),
            };
            self.msg(&line, C_WARN);
            return;
        };
        self.pl.take(item_idx("deed"), 1);
        self.raise_house(bx, by);
        self.pl.house = Some((bx, by));
        self.sfx_me(sfx::S_BELL);
        self.msg(
            "Carpenters come at a run. Before long a snug house stands there, with a garden before it, and it is thine: a hall with a great fireplace, a kitchen and a bedroom. The strongbox by thy bed opens on thy bank box.",
            C_GOOD,
        );
        self.touch_ui();
    }

    /// Put the house up on the map (on placing, and on loading a save).
    pub(crate) fn raise_house(&mut self, bx: i32, by: i32) {
        self.map.raise_house(bx, by);
        // the ground there drawn afresh
        for y in by - 2..by + PLOT_H + 3 {
            for x in bx - 2..bx + HOUSE_W + 2 {
                self.ground.stale_tiles(&[(x, y)]);
            }
        }
        self.build_minimap();
        self.mini_ver += 1;
    }

    /// The strongbox in the player's own house: their bank box.
    pub(crate) fn open_strongbox(&mut self) {
        self.tab = 0;
        self.win = Win::Bank;
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_console_raises_a_house_and_goes_home() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        assert!(g.console("house").starts_with('!'));
        // not in the town
        assert!(g.console("house build").starts_with('!'));
        assert_eq!(g.pl.count(item_idx("deed")), 0, "no deed left over");
        let spot = (0..crate::world::N)
            .map(|i| {
                (
                    (i % crate::world::W as usize) as i32,
                    (i / crate::world::W as usize) as i32,
                )
            })
            .filter(|&(_, y)| y < 200)
            .find(|&(x, y)| g.map.house_fits(x - 4, y - PLOT_H - 1))
            .expect("somewhere to build");
        g.ents[0].x = spot.0 as f32;
        g.ents[0].y = spot.1 as f32;
        let r = g.console("house build");
        assert!(!r.starts_with('!'), "{r}");
        assert_eq!(g.house_gate(), Some(spot));
        assert!(g.console("house").contains("gate"));
        g.console("tp town");
        assert_ne!(g.ents[0].tile(), spot);
        g.console("house go");
        assert_eq!(g.ents[0].tile(), spot);
    }

    #[test]
    fn a_deed_raises_a_house_that_is_saved_and_holds_the_bank() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        // in town: no room
        g.pl.add(Item::new(item_idx("deed"), 1));
        g.use_deed();
        assert!(g.pl.house.is_none(), "not in the guarded town");
        // out on open land
        let spot = (0..crate::world::N)
            .map(|i| {
                (
                    (i % crate::world::W as usize) as i32,
                    (i / crate::world::W as usize) as i32,
                )
            })
            .filter(|&(x, y)| y < 200)
            .find(|&(x, y)| g.map.house_fits(x - 4, y - PLOT_H - 1))
            .expect("somewhere to build");
        g.ents[0].x = spot.0 as f32;
        g.ents[0].y = spot.1 as f32;
        g.use_deed();
        let (bx, by) = g.pl.house.expect("a house");
        assert_eq!(g.pl.count(item_idx("deed")), 0);
        assert!(g.map.building_at(bx + 3, by + 2).is_some());
        use crate::world::house::HOUSE_H;
        let chest = |g: &Game| {
            (by..by + HOUSE_H).any(|y| (bx..bx + HOUSE_W).any(|x| g.map.obj(x, y) == O_CHEST))
        };
        assert!(chest(&g), "a strongbox");
        // a second is refused
        g.pl.add(Item::new(item_idx("deed"), 1));
        g.use_deed();
        assert_eq!(g.pl.count(item_idx("deed")), 1);
        // through the garden gate and the front door: the fireside, the
        // kitchen's range, the bed and the strongbox beside it are all to
        // be reached
        let w = g.walker(0);
        for (gx, gy, what) in [
            (bx + 4, by + 7, "the bear rug"),
            (bx + 3, by + 2, "the kitchen, by the range"),
            (bx + 7, by + 1, "the bedside"),
            (bx + 8, by + 2, "the strongbox"),
            (bx + 6, by + 14, "the garden bench"),
        ] {
            assert!(
                g.map.find_path_as(spot.0, spot.1, gx, gy, 0, w).is_some()
                    || g.map.find_path_as(spot.0, spot.1, gx, gy, 1, w).is_some(),
                "{what} out of reach"
            );
        }
        for o in [
            O_FIREPLACE,
            O_TIGERHEAD,
            O_BEARRUG,
            O_STOVE,
            O_BIGBED,
            O_ROSES,
            O_PAINT_SHIP,
        ] {
            assert!(
                (by..by + PLOT_H).any(|y| (bx..bx + HOUSE_W).any(|x| g.map.obj(x, y) == o)),
                "{o} in the house"
            );
        }
        g.ents[0].x = (bx + 3) as f32;
        g.ents[0].y = (by + 2) as f32;
        assert!(g.in_own_house());
        g.open_strongbox();
        assert!(matches!(g.win, Win::Bank));
        // saved, and put up again on load
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.pl.house, Some((bx, by)));
        assert!(h.map.building_at(bx + 3, by + 2).is_some());
        assert!(chest(&h));
    }
}
