//! Lockpicking, as in Ultima Online. The strongboxes of the Undercroft and
//! the iron-bound chests dug up with treasure maps are locked; a pick (sold
//! by the provisioner) and a steady hand open them. Each try takes a few
//! seconds by the chest; the skill against the lock decides whether it
//! clicks open, and a failed try may snap the pick. It rises with the work.
use super::*;

/// How long one try at a lock takes, in seconds.
pub const PICK_T: f32 = 2.5;

impl Game {
    /// Lock a chest, `diff` in tenths of skill.
    pub(crate) fn lock_chest(&mut self, id: u32, diff: i32) {
        self.locks.retain(|l| l.0 != id);
        self.locks.push((id, diff));
    }

    pub fn locked(&self, id: u32) -> Option<i32> {
        self.locks.iter().find(|l| l.0 == id).map(|l| l.1)
    }

    /// The chance of opening a lock of `diff` at the player's skill.
    pub fn pick_chance(&self, diff: i32) -> f32 {
        ((self.pl.skills[LOCKPICK] - diff + 350) as f32 / 600.0).clamp(0.0, 0.95)
    }

    /// The player came to a locked chest: set to picking it, if they can.
    pub(crate) fn start_pick(&mut self, id: u32) {
        let Some(diff) = self.locked(id) else {
            return;
        };
        if self.pl.ghost {
            return;
        }
        if self.pl.count(item_idx("lockpick")) == 0 {
            self.msg(
                "The chest is locked. Thou needest lockpicks to open it.",
                C_WARN,
            );
            return;
        }
        if self.pick_chance(diff) <= 0.0 {
            self.msg("This lock is beyond thy skill.", C_WARN);
            return;
        }
        self.cancel_activity();
        self.ents[0].path.clear();
        self.pl.action = Action::Pick { id, t: PICK_T };
        self.msg("You set to work on the lock...", C_SYS);
        self.touch_ui();
    }

    pub(crate) fn pick_tick(&mut self, id: u32, t: f32, dt: f32) {
        let near = self.corpses.iter().find(|c| c.id == id).map(|c| {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            (c.x as f32 - px).abs().max((c.y as f32 - py).abs()) <= 1.8
        });
        if near != Some(true) {
            self.pl.action = Action::None;
            self.msg("You stop picking the lock.", C_WARN);
            return;
        }
        let t = t - dt;
        if t > 0.0 {
            self.pl.action = Action::Pick { id, t };
            return;
        }
        self.pl.action = Action::None;
        let Some(diff) = self.locked(id) else {
            return;
        };
        let chance = self.pick_chance(diff);
        self.gain(LOCKPICK, chance < 0.95);
        if self.rng.chance(chance) {
            self.locks.retain(|l| l.0 != id);
            self.msg("The lock clicks open.", C_SYS);
            let (x, y) = self
                .corpses
                .iter()
                .find(|c| c.id == id)
                .map_or((0, 0), |c| (c.x, c.y));
            self.sfx(sfx::S_CREAK, x as f32, y as f32);
            self.win = Win::Loot(id);
        } else if self.rng.chance(0.3) {
            self.pl.take(item_idx("lockpick"), 1);
            self.msg("Thy lockpick snaps in the lock.", C_WARN);
        } else {
            self.msg("You fail to pick the lock.", C_WARN);
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_chests_take_a_pick() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let c = g
            .corpses
            .iter()
            .find(|c| c.name == treasure::CHEST && g.map.in_under(c.x, c.y))
            .map(|c| (c.id, c.x, c.y))
            .expect("an Undercroft chest");
        assert!(
            g.locked(c.0).is_some(),
            "the Undercroft's chests are locked"
        );
        // the Undercroft's dead cleared off first, so no zombie wanders up
        // and breaks off the picking (what lives where shifts with the world)
        let (cx, cy) = (c.1 as f32, c.2 as f32);
        g.ents
            .retain(|e| !matches!(e.k, EK::Mon(_)) || e.dist(cx, cy) > 16.0);
        let p = &mut g.ents[0];
        p.x = c.1 as f32;
        p.y = c.2 as f32 + 1.0;
        // no picks: it stays shut
        g.arrive(Pending::Loot(c.0));
        assert_ne!(g.win, Win::Loot(c.0));
        // with picks and time, it opens, and the skill rises
        g.pl.add(Item::new(item_idx("lockpick"), 40));
        g.pl.skills[LOCKPICK] = 400;
        for _ in 0..40 {
            if g.locked(c.0).is_none() {
                break;
            }
            g.arrive(Pending::Loot(c.0));
            for _ in 0..30 {
                g.update(0.1);
                g.ents[0].path.clear();
            }
        }
        assert!(g.locked(c.0).is_none(), "picked at last");
        assert_eq!(g.win, Win::Loot(c.0));
        assert!(g.pl.skills[LOCKPICK] > 400 || g.pl.count(item_idx("lockpick")) < 40);
    }
}
