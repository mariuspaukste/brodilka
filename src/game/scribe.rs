//! Inscription, as in Ultima Online: with a scribe's pen and blank scrolls
//! (both from the librarian) a mage writes out the spells in their book as
//! scrolls, spending the spell's reagents and mana. The skill against the
//! spell's circle decides whether the words take or the scroll is spoilt;
//! it rises with the writing. The librarian buys the scrolls.
use super::*;

impl Game {
    /// The chance of writing out spell `sp`.
    pub fn scribe_chance(&self, sp: usize) -> f32 {
        let min = CIRCLE_MIN[SPELLS[sp].circle];
        ((self.pl.skills[INSCRIBE] - min + 300) as f32 / 500.0).clamp(0.0, 0.97)
    }

    pub(crate) fn scribe(&mut self, id: &str) {
        let Some(sp) = spell_idx(id) else {
            return;
        };
        if self.pl.count(item_idx("scribepen")) == 0 {
            self.msg("Thou needest a scribe's pen.", C_WARN);
            return;
        }
        if self.pl.spells & (1 << sp) == 0 {
            self.msg("That spell is not in thy book.", C_WARN);
            return;
        }
        let s = &SPELLS[sp];
        if self.pl.count(item_idx("blankscroll")) == 0 {
            self.msg("Thou hast no blank scrolls.", C_WARN);
            return;
        }
        if s.regs.iter().any(|r| self.pl.count(item_idx(r)) == 0) {
            self.msg("More reagents are needed to write that.", C_WARN);
            return;
        }
        let mana = CIRCLE_MANA[s.circle];
        if self.ents[0].mana < mana {
            self.msg("Insufficient mana to write that.", C_WARN);
            return;
        }
        let chance = self.scribe_chance(sp);
        if chance <= 0.0 {
            self.msg("Thou hast no hope of writing that.", C_WARN);
            return;
        }
        self.pl.take(item_idx("blankscroll"), 1);
        for r in s.regs {
            self.pl.take(item_idx(r), 1);
        }
        self.pm().mana -= mana;
        self.gain(INSCRIBE, chance < 0.95);
        if self.rng.chance(chance) {
            self.pl.add(Item::new(item_idx(&format!("scroll_{id}")), 1));
            self.msg(&format!("You inscribe a {} scroll.", s.name), C_GOOD);
        } else {
            self.msg(
                "The ink blots and the words do not take. The scroll is spoilt.",
                C_WARN,
            );
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mage_writes_scrolls() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        // every spell has its scroll
        for s in SPELLS.iter() {
            let d = &ITEMS[item_idx(&format!("scroll_{}", s.id))];
            assert_eq!(SPELLS[d.spell as usize].id, s.id);
        }
        g.pl.add(Item::new(item_idx("scribepen"), 1));
        g.pl.add(Item::new(item_idx("blankscroll"), 20));
        g.pl.add(Item::new(item_idx("ga"), 40));
        g.pl.add(Item::new(item_idx("gi"), 40));
        g.pl.add(Item::new(item_idx("ss"), 40));
        g.pl.spells |= 1 << spell_idx("heal").unwrap();
        let before = g.pl.count(item_idx("scroll_heal"));
        for _ in 0..10 {
            let p = g.pm();
            p.mana = p.mmana;
            g.scribe("heal");
        }
        assert!(g.pl.count(item_idx("scroll_heal")) > before);
        assert_eq!(g.pl.count(item_idx("blankscroll")), 10);
        assert!(g.pl.skills[INSCRIBE] > 0);
    }
}
