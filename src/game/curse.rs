//! Cursed arms: not every virtue worked into steel was worked kindly.
//!
//! - **Where they come from**: any magic weapon or armour (`magic.rs`) may
//!   carry a curse, and those taken from the dead (skeletons, zombies,
//!   liches, wraiths) more often. Nothing shows it: a cursed blade looks
//!   like any blade of power.
//! - **Wearing one**: put it on and the curse wakes. It will not come off,
//!   nor let anything else take its place; every so often it drinks of you
//!   (never below a quarter of your health), and out in the night the dead
//!   are drawn to you. Its virtue still works.
//! - **Lifting it**: a healer can lift it, for gold by the strength of the
//!   virtue; and what is left behind burns cleaner, a step stronger than it
//!   was. So a cursed find is a gamble that may pay.
//! - Death strips it off with everything else; on the corpse it is still
//!   cursed, and known to be.
use super::*;

/// a curse not yet woken: it looks like any magic piece
pub const CURSE_HIDDEN: u8 = 1;
/// a curse that has shown itself
pub const CURSE_KNOWN: u8 = 2;
/// seconds between the curse's draughts
const DRINK_T: f32 = 25.0;

const UNDEAD: [&str; 6] = [
    "draugr",
    "skeleton",
    "zombie",
    "lich",
    "voidwraith",
    "saltfolk",
];

impl Game {
    /// A magic piece found: perhaps cursed (more likely off the dead).
    pub(crate) fn maybe_curse(&mut self, it: &mut Item, of_the_dead: bool) {
        if it.magic == 0 || it.cursed != 0 {
            return;
        }
        if self.rng.chance(if of_the_dead { 0.45 } else { 0.18 }) {
            it.cursed = CURSE_HIDDEN;
        }
    }

    /// Is this creature one of the dead, whose arms are more often cursed?
    pub fn of_the_dead(mon: usize) -> bool {
        UNDEAD.contains(&MONS[mon].id)
    }

    /// The cursed pieces the player wears.
    pub fn worn_cursed(&self) -> Vec<&Item> {
        [&self.pl.weapon, &self.pl.shield, &self.pl.armor]
            .into_iter()
            .flatten()
            .filter(|it| it.cursed != 0)
            .collect()
    }

    /// Something cursed holds one of these slots: say so, and refuse.
    pub(crate) fn curse_holds(&mut self, slots: &[&str]) -> bool {
        let held = slots.iter().find_map(|&s| {
            match s {
                "weapon" => self.pl.weapon.as_ref(),
                "shield" => self.pl.shield.as_ref(),
                _ => self.pl.armor.as_ref(),
            }
            .filter(|it| it.cursed != 0)
            .map(|it| it.label())
        });
        match held {
            Some(name) => {
                self.msg(
                    &format!("The {name} will not leave thee. Only a healer's rite can lift such a curse."),
                    C_WARN,
                );
                true
            }
            None => false,
        }
    }

    /// Just put on: a hidden curse wakes.
    pub(crate) fn curse_wakes(&mut self, slot: &str) {
        let it = match slot {
            "weapon" => self.pl.weapon.as_mut(),
            "shield" => self.pl.shield.as_mut(),
            _ => self.pl.armor.as_mut(),
        };
        let Some(it) = it else { return };
        if it.cursed != CURSE_HIDDEN {
            return;
        }
        it.cursed = CURSE_KNOWN;
        let name = it.label();
        let line = if slot == "weapon" {
            format!(
                "A chill runs up thine arm and the hilt grows to thy palm. The {name} is cursed!"
            )
        } else {
            format!("It closes on thee like a cold hand. The {name} is cursed!")
        };
        self.msg(&line, C_WARN);
        self.sfx_me(sfx::S_HURT);
        self.curse_t = DRINK_T;
    }

    /// Each frame: a worn curse drinks of the player now and then.
    pub(super) fn curse_tick(&mut self, dt: f32) {
        if self.pl.ghost || self.sleep.is_some() {
            return;
        }
        let Some(name) = self.worn_cursed().first().map(|it| it.label()) else {
            return;
        };
        self.curse_t -= dt;
        if self.curse_t > 0.0 {
            return;
        }
        self.curse_t = DRINK_T;
        let p = &self.ents[0];
        let floor = p.mhp / 4;
        let sip = (p.mhp / 20).max(2).min(p.hp - floor);
        if sip <= 0 {
            return;
        }
        self.ents[0].hp -= sip;
        self.hud_ver += 1;
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        self.float(x, y, &sip.to_string(), 0xa02040ff);
        self.msg(&format!("The {name} drinks of thee."), C_WARN);
    }

    /// What the healer asks to lift the curses the player wears.
    pub fn lift_price(&self) -> Option<i64> {
        let w = self.worn_cursed();
        if w.is_empty() {
            return None;
        }
        Some(w.iter().map(|it| 100 + 100 * it.magic as i64).sum())
    }

    /// The healer's rite: the curses lifted, and what is left a step
    /// stronger.
    pub(crate) fn lift_curse(&mut self) {
        let Some(price) = self.lift_price() else {
            self.msg("\"There is no curse on thee that I can see.\"", C_SYS);
            return;
        };
        if self.pl.gold < price {
            self.msg(
                &format!("\"Such a rite costs {price} gold, and thou hast not got it.\""),
                C_WARN,
            );
            return;
        }
        self.pl.gold -= price;
        for slot in [&mut self.pl.weapon, &mut self.pl.shield, &mut self.pl.armor] {
            if let Some(it) = slot {
                if it.cursed != 0 {
                    it.cursed = 0;
                    it.magic = (it.magic + 1).min(5);
                }
            }
        }
        self.sfx_me(sfx::S_BELL);
        self.msg(
            "The healer chants over thee in the old tongue, and something cold lets go. What was worked into the steel remains, and burns the cleaner for it.",
            C_GOOD,
        );
        self.touch_ui();
    }

    /// Out in the night, the dead are drawn to whoever wears a curse.
    pub fn curse_draws_dead(&self) -> bool {
        !self.worn_cursed().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursed_blade_binds_drinks_and_is_lifted_for_the_better() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let mut sword = Item::new(item_idx("longsword"), 1);
        sword.magic = 2;
        sword.cursed = CURSE_HIDDEN;
        assert_eq!(sword.label(), "longsword of might", "a curse doesn't show");
        g.pl.pack.push(sword);
        let k = g.pl.pack.len() - 1;
        g.equip(k);
        let w = g.pl.weapon.clone().unwrap();
        assert_eq!(w.cursed, CURSE_KNOWN);
        assert!(w.label().starts_with("cursed "));
        // it won't come off, nor give way to another
        g.unequip("weapon");
        assert!(g.pl.weapon.is_some());
        g.pl.pack.push(Item::new(item_idx("dagger"), 1));
        let k = g.pl.pack.len() - 1;
        g.equip(k);
        assert_eq!(g.pl.weapon.as_ref().unwrap().def().id, "longsword");
        // it drinks, but never below a quarter
        let hp = g.ents[0].hp;
        g.curse_tick(30.0);
        assert!(g.ents[0].hp < hp);
        for _ in 0..200 {
            g.curse_tick(30.0);
        }
        assert!(g.ents[0].hp >= g.ents[0].mhp / 4);
        // saved and loaded, still cursed
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.pl.weapon.as_ref().unwrap().cursed, CURSE_KNOWN);
        // the healer lifts it, and it is the better for it
        assert_eq!(g.lift_price(), Some(300));
        g.pl.gold = 50;
        g.lift_curse();
        assert!(g.pl.weapon.as_ref().unwrap().cursed != 0, "too poor");
        g.pl.gold = 500;
        g.lift_curse();
        let w = g.pl.weapon.clone().unwrap();
        assert_eq!((w.cursed, w.magic, g.pl.gold), (0, 3, 200));
        g.unequip("weapon");
        assert!(g.pl.weapon.is_none());
    }
}
