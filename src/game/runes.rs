//! Mark and Recall, as in Ultima Online. A recall rune (from the mage) is
//! marked with a place by casting **Mark** where one stands; **Recall** then
//! carries the caster back to the place on the rune from anywhere, even out
//! of another realm. One rune is kept marked at a time (marking again moves
//! it). A home with a marked rune in it is a home one can always get back
//! to. Riders go with their horse, and following pets come along.
use super::*;

impl Game {
    /// The spells of travel, after the casting has taken: true if `sp` was
    /// one of them.
    pub(crate) fn travel_spell(&mut self, sp: usize) -> bool {
        match SPELLS[sp].id {
            "mark" => {
                self.mark_rune();
                true
            }
            "recall" => {
                self.recall();
                true
            }
            _ => false,
        }
    }

    fn mark_rune(&mut self) {
        if self.pl.count(item_idx("rune")) == 0 {
            self.msg("Thou needest a recall rune to mark.", C_WARN);
            return;
        }
        let (x, y) = self.ents[0].tile();
        if self.ents[0].fl > 0 {
            self.msg("The rune will not take a place above the ground.", C_WARN);
            return;
        }
        self.pl.rune = Some((x, y));
        self.sfx_me(sfx::S_SPELL);
        let here = self
            .map
            .pois
            .iter()
            .min_by_key(|p| (p.1 - x).abs() + (p.2 - y).abs())
            .filter(|p| (p.1 - x).abs() + (p.2 - y).abs() < 24)
            .map(|p| crate::pack::t(p.0))
            .unwrap_or_else(|| "the wilds".into());
        self.msg(
            &format!("The rune glows and takes the place: near {here}."),
            C_GOOD,
        );
        self.touch_ui();
    }

    fn recall(&mut self) {
        if self.pl.count(item_idx("rune")) == 0 {
            self.msg("Thou needest a recall rune.", C_WARN);
            return;
        }
        let Some((x, y)) = self.pl.rune else {
            self.msg(
                "Thy rune is blank. Cast Mark where thou wouldst return to.",
                C_WARN,
            );
            return;
        };
        let to = [(0, 0), (0, 1), (1, 0), (-1, 0), (0, -1), (1, 1), (-1, -1)]
            .into_iter()
            .map(|(dx, dy)| (x + dx, y + dy))
            .find(|&(x, y)| self.map.passable(x, y) && !self.occupied(x, y, 0))
            .unwrap_or((x, y));
        let followers: Vec<usize> = self
            .pets()
            .into_iter()
            .filter(|&i| self.ents[i].pet == pets::P_FOLLOW)
            .collect();
        let realm_before = self.map.realm(self.ents[0].tile().0, self.ents[0].tile().1);
        self.cancel_activity();
        self.sfx_me(sfx::S_GATE);
        self.fold_boat();
        let (fx0, fy0) = (self.ents[0].x, self.ents[0].y);
        let p = &mut self.ents[0];
        p.x = to.0 as f32;
        p.y = to.1 as f32;
        p.fl = 0;
        p.path.clear();
        p.combat.target = 0;
        self.pl.chase = false;
        self.pl.pending = Pending::None;
        self.snap_camera();
        for i in followers {
            self.heel(i);
        }
        for (x, y) in [(fx0, fy0), (to.0 as f32, to.1 as f32)] {
            self.fx.push(Fx {
                kind: FX_RES,
                x0: x,
                y0: y,
                x1: x,
                y1: y,
                tgt: 0,
                t: 0.0,
                dur: 1.2,
                dmg: 0,
                by_player: true,
            });
        }
        self.msg(
            "The world folds, and thou art where the rune remembers.",
            C_LORE,
        );
        let realm = self.map.realm(to.0, to.1);
        if realm != realm_before || self.mini_realm != realm {
            self.build_minimap();
            self.mini_ver += 1;
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_a_rune_and_recall_to_it() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        let mark = SPELLS.iter().position(|s| s.id == "mark").unwrap();
        let recall = SPELLS.iter().position(|s| s.id == "recall").unwrap();
        // no rune: nothing happens
        assert!(g.travel_spell(mark));
        assert!(g.pl.rune.is_none());
        g.pl.add(Item::new(item_idx("rune"), 1));
        let home = g.ents[0].tile();
        g.travel_spell(mark);
        assert_eq!(g.pl.rune, Some(home));
        // far off, even in another realm
        let (x, y) = g.map.way_in(crate::world::R_TROPICS);
        g.ents[0].x = x as f32;
        g.ents[0].y = (y + 3) as f32;
        g.travel_spell(recall);
        let at = g.ents[0].tile();
        assert!(
            (at.0 - home.0).abs() <= 1 && (at.1 - home.1).abs() <= 1,
            "{at:?} {home:?}"
        );
        // saved
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.pl.rune, Some(home));
    }
}
