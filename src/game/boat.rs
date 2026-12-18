//! A small boat, to go by water where the land gives out. Bought from a
//! provisioner and carried folded in the pack (as in Ultima Online, a boat
//! is a deed until it is launched), it is launched from the pack onto open
//! water beside the player, who is then afloat: water is the way and the
//! land is not, and a tap on the shore rows there and steps off, the boat
//! coming back into the pack. Rivers, lakes and the sea, but the realms'
//! waters do not run together: the current turns a boat back at the edge
//! of its realm. No rider can launch one (the horse will not board).
use super::*;

impl Game {
    /// Launch the boat onto water beside the player.
    pub(crate) fn launch_boat(&mut self) {
        if self.pl.sailing {
            self.msg("Thou art already afloat.", C_SYS);
            return;
        }
        if self.pl.count(item_idx("boat")) == 0 {
            self.msg("Thou hast no boat.", C_WARN);
            return;
        }
        if self.pl.riding {
            let w = self.steed_word();
            self.msg(
                &format!("Thy {w} will not board a boat. Get down first."),
                C_WARN,
            );
            return;
        }
        if self.pl.ghost || self.ents[0].fl > 0 {
            return;
        }
        let (px, py) = self.ents[0].tile();
        let realm = self.map.realm(px, py);
        let Some(at) = [
            (0, 1),
            (1, 0),
            (-1, 0),
            (0, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ]
        .into_iter()
        .map(|(dx, dy)| (px + dx, py + dy))
        .find(|&(x, y)| {
            inb(x, y)
                && self.map.tile(x, y) == T_WATER
                && !blocks(self.map.obj(x, y))
                && self.map.realm(x, y) == realm
        }) else {
            self.msg(
                "There is no open water beside thee to launch it on.",
                C_WARN,
            );
            return;
        };
        self.pl.take(item_idx("boat"), 1);
        self.cancel_activity();
        self.pl.sailing = true;
        let p = &mut self.ents[0];
        p.x = at.0 as f32;
        p.y = at.1 as f32;
        p.path.clear();
        self.sfx_me(sfx::S_SPLASH);
        self.msg(
            "You push the boat out and climb aboard. Tap the shore to land.",
            C_SYS,
        );
        self.touch_ui();
    }

    /// A tap on land while afloat: row to the shore by it, and step off.
    /// True when it was taken that way.
    pub(crate) fn tap_while_sailing(&mut self, tx: i32, ty: i32) -> bool {
        if !self.pl.sailing {
            return false;
        }
        if self.map.tile(tx, ty) == T_WATER {
            return false;
        }
        if !self.map.passable(tx, ty) {
            self.msg("Thou canst not land there.", C_WARN);
            return true;
        }
        if self.ents[0].dist(tx as f32, ty as f32) <= 1.5 {
            self.land(tx, ty);
        } else if self.walk_to(tx, ty, 1) {
            self.pl.pending = Pending::Land(tx, ty);
        } else {
            self.msg("Thou canst not row there.", C_WARN);
        }
        true
    }

    /// Step off onto (x, y), the boat back in the pack.
    pub(crate) fn land(&mut self, x: i32, y: i32) {
        if !self.pl.sailing || !self.map.passable(x, y) {
            return;
        }
        if self.ents[0].dist(x as f32, y as f32) > 1.6 {
            return;
        }
        self.pl.sailing = false;
        let p = &mut self.ents[0];
        p.x = x as f32;
        p.y = y as f32;
        p.path.clear();
        self.pl.add(Item::new(item_idx("boat"), 1));
        self.sfx_me(sfx::S_SPLASH);
        self.msg(
            "You run the boat up the shore, step off and fold it away.",
            C_SYS,
        );
        self.touch_ui();
    }

    /// Carried off by magic or a gate while afloat: the boat folds back into
    /// the pack.
    pub(crate) fn fold_boat(&mut self) {
        if self.pl.sailing {
            self.pl.sailing = false;
            self.pl.add(Item::new(item_idx("boat"), 1));
        }
    }

    /// The edge of a realm's waters: a boat goes no further.
    pub(crate) fn sail_bounds(&mut self) {
        if !self.pl.sailing {
            return;
        }
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        if let Some(&(nx, ny)) = self.ents[0].path.first() {
            if self.map.realm(nx, ny) != here {
                self.ents[0].path.clear();
                self.msg(
                    "The current turns thee back: these waters run no further.",
                    C_SYS,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drowned_at_sea_the_body_washes_ashore() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let sea = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .find(|&(x, y)| {
                g.map.realm(x, y) == R_NORTH
                    && (-3..=3).all(|d| {
                        (-3..=3).all(|e| inb(x + d, y + e) && g.map.tile(x + d, y + e) == T_WATER)
                    })
            })
            .expect("open sea");
        g.ents[0].x = sea.0 as f32;
        g.ents[0].y = sea.1 as f32;
        g.pl.sailing = true;
        g.kill_player();
        assert!(g.pl.ghost && !g.pl.sailing);
        let (x, y) = g.ents[0].tile();
        assert!(g.map.passable(x, y), "the ghost stands ashore");
        let c = g.corpses.iter().find(|c| c.player).expect("the body");
        assert!(g.map.passable(c.x, c.y));
        assert!(
            c.items.iter().any(|i| i.def().id == "boat"),
            "the boat lies with the body"
        );
    }

    #[test]
    fn a_boat_launches_rows_and_lands() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "woodsman", [0, 0, 0]);
        // a shore: land beside open water, with more water beyond
        let shore = (0..crate::world::N)
            .map(|i| {
                (
                    (i % crate::world::W as usize) as i32,
                    (i / crate::world::W as usize) as i32,
                )
            })
            .filter(|&(x, y)| y < 200)
            .find(|&(x, y)| {
                g.map.passable(x, y)
                    && g.map.reach[idx(x, y)]
                    && g.map.tile(x, y + 1) == T_WATER
                    && (2..8).all(|k| g.map.tile(x, y + k) == T_WATER)
            })
            .expect("a shore");
        g.ents[0].x = shore.0 as f32;
        g.ents[0].y = shore.1 as f32;
        // no boat
        g.launch_boat();
        assert!(!g.pl.sailing);
        g.pl.add(Item::new(item_idx("boat"), 1));
        g.launch_boat();
        assert!(g.pl.sailing);
        assert_eq!(g.map.tile(g.ents[0].tile().0, g.ents[0].tile().1), T_WATER);
        assert_eq!(g.pl.count(item_idx("boat")), 0);
        // afloat, the water is the way
        let w = g.walker(0);
        let (x, y) = g.ents[0].tile();
        assert!(g
            .map
            .find_path_as(x, y, shore.0, shore.1 + 5, 0, w)
            .is_some());
        assert!(
            !g.map.passable_as(shore.0, shore.1, w),
            "and the land is not"
        );
        // a tap on the shore beside: step off
        assert!(g.tap_while_sailing(shore.0, shore.1));
        assert!(!g.pl.sailing);
        assert_eq!(g.ents[0].tile(), shore);
        assert_eq!(g.pl.count(item_idx("boat")), 1);
        // a save afloat is loaded afloat
        g.launch_boat();
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert!(h.pl.sailing);
    }
}
