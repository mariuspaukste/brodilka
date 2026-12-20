//! Alchemy, as in Ultima Online: grind reagents in a mortar and pestle into
//! potions. Use the mortar from the pack for its window; each recipe shows
//! what it takes and the chance of it, and the skill decides whether the
//! mixture takes or curdles (the reagents are spent either way). The skill
//! rises with brewing, fastest at the edge of what the brewer can do.
//!
//! - a **heal potion** from ginseng and garlic;
//! - a **mana potion** (blue) from black pearl and nightshade: mana back;
//! - a **nightsight potion** (green) from mandrake root and spiders' silk:
//!   for about a night the dark thins about the drinker, as if their eyes
//!   were a cat's.
//! - an **explosion potion** (purple) from three of sulphurous ash: thrown
//!   with its fuse lit (`game/blast.rs`).
use super::*;

/// (potion, reagents, the skill ×10 where it starts to be possible)
pub const BREWS: &[(&str, &[&str], i32)] = &[
    ("healpotion", &["gi", "ga"], 0),
    ("manapotion", &["bp", "ns"], 200),
    ("nightsight", &["mr", "ss"], 300),
    ("curepotion", &["ga", "ss"], 100),
    ("poisonpotion", &["ns", "ns"], 250),
    // the purple, as in Ultima Online: sulphurous ash ground fine and
    // sealed in glass (`game/blast.rs`)
    ("explopotion", &["sa", "sa", "sa"], 350),
];
/// seconds a nightsight potion lasts: about a night
pub const NIGHTSIGHT: f32 = 220.0;

impl Game {
    /// The chance of a brew wanting `min`, for the player's skill.
    pub fn brew_chance(&self, min: i32) -> f32 {
        ((self.pl.skills[ALCHEMY] - min + 350) as f32 / 500.0).clamp(0.0, 0.98)
    }

    /// Grind and mix one potion.
    pub(crate) fn brew(&mut self, id: &str) {
        let Some(&(pot, regs, min)) = BREWS.iter().find(|b| b.0 == id) else {
            return;
        };
        if self.pl.count(item_idx("mortar")) == 0 {
            self.msg("Thou needest a mortar and pestle.", C_WARN);
            return;
        }
        if regs.iter().any(|r| self.pl.count(item_idx(r)) == 0) {
            self.msg("Thou hast not the reagents for that.", C_WARN);
            return;
        }
        let chance = self.brew_chance(min);
        if chance <= 0.0 {
            self.msg("Thou hast no idea how to make that.", C_WARN);
            return;
        }
        for r in regs {
            self.pl.take(item_idx(r), 1);
        }
        // the edge of one's art teaches most
        self.gain(ALCHEMY, chance < 0.95);
        self.sfx_me(sfx::S_MINE);
        let name = ITEMS[item_idx(pot)].name;
        if self.rng.chance(chance) {
            self.pl.add(Item::new(item_idx(pot), 1));
            self.msg(
                &format!("You grind the reagents and pour a {name}."),
                C_GOOD,
            );
        } else {
            self.msg("The mixture curdles. You toss it out.", C_WARN);
        }
        self.touch_ui();
    }

    /// A mana potion drunk.
    pub(crate) fn drink_mana(&mut self) {
        if self.pl.potion_cd > 0.0 {
            self.msg("Thou must wait before drinking another potion.", C_WARN);
            return;
        }
        if !self.pl.take(item_idx("manapotion"), 1) {
            return;
        }
        self.pl.potion_cd = 8.0;
        self.sfx_me(sfx::S_GULP);
        let p = self.pm();
        let back = 25.min(p.mmana - p.mana);
        p.mana += back;
        let (x, y) = (p.x, p.y);
        self.float(x, y, &format!("+{back}"), 0x70a0ffff);
        self.touch_ui();
    }

    /// A nightsight potion drunk: the dark thins for about a night.
    pub(crate) fn drink_nightsight(&mut self) {
        if !self.pl.take(item_idx("nightsight"), 1) {
            return;
        }
        self.sfx_me(sfx::S_GULP);
        self.pl.nightsight = NIGHTSIGHT;
        self.msg(
            "Thine eyes prickle; the dark draws back from them like a tide.",
            C_GOOD,
        );
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brews_take_reagents_and_make_potions() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("mortar"), 1));
        for r in ["gi", "ga", "bp", "ns", "mr", "ss"] {
            g.pl.add(Item::new(item_idx(r), 40));
        }
        let h0 = g.pl.count(item_idx("healpotion"));
        for _ in 0..30 {
            g.brew("healpotion");
        }
        assert!(
            g.pl.count(item_idx("healpotion")) > h0 + 10,
            "most heal potions take"
        );
        assert!(g.pl.skills[ALCHEMY] > 0, "and the skill rises");
        // nightsight wants more skill than a beginner has... but not none
        g.pl.skills[ALCHEMY] = 400;
        for _ in 0..20 {
            g.brew("nightsight");
        }
        let ns = g.pl.count(item_idx("nightsight"));
        assert!(ns > 0);
        g.drink_nightsight();
        assert!(g.pl.nightsight > 0.0);
        g.pl.skills[ALCHEMY] = 0;
        g.pl.skills[ALCHEMY] = 300;
        g.brew("manapotion");
        g.pl.add(Item::new(item_idx("manapotion"), 1));
        g.ents[0].mana = 0;
        g.pl.potion_cd = 0.0;
        g.drink_mana();
        assert!(g.ents[0].mana > 0);
    }
}
