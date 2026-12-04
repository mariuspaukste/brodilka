//! Bowcraft and Fletching, as in Ultima Online: with a fletcher's kit
//! (from the blacksmith) a woodsman turns logs into arrows and bows. Use the
//! kit from the pack for its window: each thing shows the logs it takes and
//! the chance of it, and the skill decides whether the wood is shaped or
//! spoilt (the logs are spent either way). It rises with the work. So the
//! hatchet feeds the bow.
use super::*;

/// (what is made, how many, logs, the skill ×10 where it starts)
pub const FLETCH: &[(&str, u32, u32, i32)] = &[
    ("arrow", 12, 1, 0),
    ("bow", 1, 6, 300),
    ("longbow", 1, 10, 600),
];

impl Game {
    /// The chance of shaping something wanting `min`.
    pub fn fletch_chance(&self, min: i32) -> f32 {
        ((self.pl.skills[BOWCRAFT] - min + 300) as f32 / 500.0).clamp(0.0, 0.98)
    }

    /// Shape one batch.
    pub(crate) fn fletch(&mut self, id: &str) {
        let Some(&(what, n, logs, min)) = FLETCH.iter().find(|f| f.0 == id) else {
            return;
        };
        if self.pl.count(item_idx("fletchkit")) == 0 {
            self.msg("Thou needest a fletcher's kit.", C_WARN);
            return;
        }
        let log = item_idx("logs");
        if self.pl.count(log) < logs {
            self.msg(&format!("That wants {logs} logs."), C_WARN);
            return;
        }
        let chance = self.fletch_chance(min);
        if chance <= 0.0 {
            self.msg("Thou hast no idea how to make that.", C_WARN);
            return;
        }
        self.pl.take(log, logs);
        self.gain(BOWCRAFT, chance < 0.95);
        self.sfx_me(sfx::S_CHOP);
        if self.rng.chance(chance) {
            let mut it = Item::new(item_idx(what), n);
            // a master's bow is a fine one
            it.exc = n == 1 && self.rng.chance(self.pl.sk(BOWCRAFT) / 400.0);
            let fine = if it.exc { "fine " } else { "" };
            let label = if n > 1 {
                format!("{n} {}s", ITEMS[item_idx(what)].name)
            } else {
                format!("a {fine}{}", ITEMS[item_idx(what)].name)
            };
            self.pl.add(it);
            self.msg(&format!("You shape the wood into {label}."), C_GOOD);
        } else {
            self.msg("The wood splits. Thou hast spoilt it.", C_WARN);
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs_become_arrows_and_bows() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "woodsman", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("fletchkit"), 1));
        g.pl.add(Item::new(item_idx("logs"), 60));
        let a0 = g.pl.count(item_idx("arrow"));
        // a novice spoils two in five: enough tries that the tally doesn't
        // hang on a lucky run of the dice
        for _ in 0..20 {
            g.fletch("arrow");
        }
        assert!(
            g.pl.count(item_idx("arrow")) >= a0 + 60,
            "most batches take"
        );
        assert!(g.pl.skills[BOWCRAFT] > 0);
        g.pl.skills[BOWCRAFT] = 500;
        for _ in 0..4 {
            g.fletch("bow");
        }
        assert!(g.pl.count(item_idx("bow")) >= 1);
        // a longbow is beyond a novice
        g.pl.skills[BOWCRAFT] = 0;
        let logs = g.pl.count(item_idx("logs"));
        g.fletch("longbow");
        assert_eq!(
            g.pl.count(item_idx("logs")),
            logs,
            "no chance, no logs spent"
        );
    }
}
