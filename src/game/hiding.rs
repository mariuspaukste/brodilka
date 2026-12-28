//! Hiding, as in Ultima Online: at peace and with no creature close by, the
//! player may slip out of sight. Hidden, creatures do not spot them and those
//! that were after them lose them; the player shows only as a faint shape.
//! Walking (not running, nor riding) they may stay hidden, though each step
//! risks showing themselves, the less so the better they hide; going to war,
//! casting, speaking to someone or taking a blow brings them out at once.
use super::*;

impl Game {
    pub fn hide_chance(&self) -> f32 {
        // (Dolgrim's shadows hide anyone who keeps out of the light)
        let dark = if self.deep_lit() == Some(false) {
            0.3
        } else {
            0.0
        };
        ((self.pl.skills[HIDING] + 300) as f32 / 800.0 + dark).clamp(0.1, 0.95)
    }

    /// The Hide command (the X key, or the Hiding skill's button).
    pub(crate) fn hide(&mut self) {
        if self.pl.ghost || self.pl.hidden {
            return;
        }
        if self.pl.war {
            self.msg("Thou canst not hide in the thick of a fight.", C_WARN);
            return;
        }
        if self.pl.riding {
            self.msg("Thou canst not hide on horseback.", C_WARN);
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pid = self.ents[0].id;
        let watched = self.ents.iter().skip(1).any(|e| {
            !e.dead
                && matches!(e.k, EK::Mon(_))
                && e.pet == 0
                && e.combat.target == pid
                && e.dist(px, py) < 2.5
        });
        if watched {
            self.msg("Thou art being watched too closely to hide.", C_WARN);
            return;
        }
        let chance = self.hide_chance();
        self.gain(HIDING, chance < 0.95);
        if !self.rng.chance(chance) {
            self.msg("You can't seem to hide here.", C_WARN);
            return;
        }
        self.vanish("You have hidden yourself well.");
    }

    /// Out of sight, however it was come by.
    pub(crate) fn vanish(&mut self, said: &str) {
        let pid = self.ents[0].id;
        self.pl.hidden = true;
        self.ents[0].path.clear();
        // those that were after the player lose them
        for e in self.ents.iter_mut().skip(1) {
            if e.combat.target == pid && matches!(e.k, EK::Mon(_)) && e.pet == 0 {
                e.combat.target = 0;
                e.combat.provoked = false;
                e.path.clear();
            }
        }
        self.msg(said, C_GOOD);
        self.hud_ver += 1;
        self.touch_ui();
    }

    /// Out of hiding, for `why`.
    pub(crate) fn reveal(&mut self, why: &str) {
        if !self.pl.hidden {
            return;
        }
        self.pl.hidden = false;
        self.msg(why, C_WARN);
        self.hud_ver += 1;
        self.touch_ui();
    }

    /// A step taken while hidden: it may give the player away.
    pub(crate) fn hidden_step(&mut self) {
        if !self.pl.hidden {
            return;
        }
        if self.ents[0].running || self.pl.riding {
            self.reveal("You can't move that fast and stay hidden.");
            return;
        }
        let mut risk = (0.35 - self.pl.skills[HIDING] as f32 / 4000.0).clamp(0.05, 0.35);
        if self.deep_lit() == Some(false) {
            risk *= 0.4;
        }
        self.gain(HIDING, true);
        if self.rng.chance(risk) {
            self.reveal("You have revealed yourself.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_the_wild_does_not_see_you() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "rogue", [0, 0, 0]);
        g.pl.skills[HIDING] = 1000;
        // out in the wild, where no guard strikes the wolf down
        let (x, y) = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(_, y)| y > 100 && y < 200)
            .find(|&(x, y)| {
                (-6..=6).all(|d| g.map.passable(x + d, y) && !g.map.guarded(x + d, y))
                    && g.map.reach[idx(x, y)]
            })
            .expect("open wild ground");
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        let pid = g.ents[0].id;
        let id = g.nid();
        let mut e = Ent::new(id, EK::Mon(mon_idx("wolf")), "a wolf".into(), x + 5, y, 30);
        e.combat.target = pid;
        g.ents.push(e);
        let w = g.ents.len() - 1;
        for _ in 0..10 {
            g.hide();
        }
        assert!(g.pl.hidden);
        assert_eq!(g.ents[w].combat.target, 0, "the wolf lost the player");
        // it does not spot them again
        for _ in 0..100 {
            g.ents[0].x = x as f32;
            g.ents[0].y = y as f32;
            g.update(0.05);
            if !g.pl.hidden {
                break;
            }
        }
        assert!(g.pl.hidden, "still hidden standing still");
        let w = g.find(id).expect("the wolf");
        assert_ne!(g.ents[w].combat.target, pid);
        // to war, and out
        g.enter_war();
        assert!(!g.pl.hidden);
    }
}
