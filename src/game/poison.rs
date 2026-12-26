//! Poison, as in Ultima Online. Spiders, scorpions and the Queen of the
//! Dunes carry venom, and a bite may poison: it eats at the hit points every
//! few seconds, ignoring armour, until it wears off or is cured. A cure
//! potion (the healer sells them; an alchemist brews them from garlic and
//! spider's silk) draws it out. The other way about, the Poisoning skill
//! coats a blade with a poison potion (nightshade, twice distilled): the
//! next few strikes may poison what they cut, and the more skill the
//! deadlier the poison.
use super::*;

/// The poisons by level: name, seconds between bites, damage range.
pub const POISONS: [(&str, f32, (i32, i32)); 4] = [
    ("", 0.0, (0, 0)),
    ("lesser", 2.5, (1, 3)),
    ("regular", 2.0, (2, 6)),
    ("deadly", 2.0, (4, 10)),
];

impl Game {
    /// Poison `i` at `lvl` (a weaker poison does not displace a stronger).
    pub(crate) fn poison(&mut self, i: usize, lvl: u8) {
        if self.is_child(self.ents[i].id) {
            return;
        }
        let lvl = lvl.clamp(1, 3);
        let e = &mut self.ents[i];
        if e.dead || e.combat.poison > lvl {
            return;
        }
        e.combat.poison = lvl;
        e.combat.poison_t = 8.0 + 6.0 * lvl as f32;
        e.combat.poison_bite = POISONS[lvl as usize].1;
        let (x, y) = (e.x, e.y);
        self.float(x, y, "*poisoned*", 0x70e050ff);
        if i == 0 {
            self.msg(
                &format!(
                    "You have been poisoned ({} poison)!",
                    POISONS[lvl as usize].0
                ),
                C_WARN,
            );
            self.hud_ver += 1;
        }
    }

    pub fn poisoned(&self) -> bool {
        self.ents[0].combat.poison > 0
    }

    /// A venomous monster's bite landed on the player.
    pub(crate) fn venom_bite(&mut self, i: usize) {
        let v = self.ents[i].mon().map_or(0, |d| d.venom);
        if v > 0 && !self.pl.ghost && self.rng.chance(0.3) {
            self.poison(0, v);
        }
    }

    /// The player's blade struck `ti`: a coat of poison may take.
    pub(crate) fn blade_strike(&mut self, ti: usize) {
        if self.pl.venom == 0 || self.ents[ti].dead {
            return;
        }
        self.pl.venom -= 1;
        let sk = self.pl.sk(POISONING);
        let ch = 0.35 + sk / 200.0;
        self.gain(POISONING, true);
        if self.rng.chance(ch) {
            let lvl = 1 + (sk / 40.0) as u8;
            self.poison(ti, lvl);
        }
        if self.pl.venom == 0 {
            self.msg("The poison on thy blade is spent.", C_SYS);
        }
        self.hud_ver += 1;
    }

    /// Each frame: poison eats at whoever carries it.
    pub(crate) fn poison_tick(&mut self, dt: f32) {
        for i in 0..self.ents.len() {
            let lvl = self.ents[i].combat.poison;
            if lvl == 0 {
                continue;
            }
            if self.ents[i].dead || (i == 0 && self.pl.ghost) {
                self.ents[i].combat.poison = 0;
                continue;
            }
            let c = &mut self.ents[i].combat;
            c.poison_t -= dt;
            c.poison_bite -= dt;
            if c.poison_t <= 0.0 {
                c.poison = 0;
                if i == 0 {
                    self.msg("The poison has worn off.", C_SYS);
                    self.hud_ver += 1;
                }
                continue;
            }
            if c.poison_bite > 0.0 {
                continue;
            }
            let (period, (lo, hi)) = (POISONS[lvl as usize].1, POISONS[lvl as usize].2);
            c.poison_bite += period;
            let dmg = self.rng.range(lo, hi);
            let (x, y) = (self.ents[i].x, self.ents[i].y);
            self.float(x, y, &dmg.to_string(), 0x70e050ff);
            self.ents[i].hp -= dmg;
            self.hud_ver += 1;
            if self.ents[i].hp <= 0 {
                if i == 0 {
                    self.msg("The poison has done its work.", C_WARN);
                    self.kill_player();
                } else if matches!(self.ents[i].k, EK::Mon(_)) {
                    self.kill_mon(i, true);
                } else {
                    self.ents[i].hp = 1;
                }
            }
        }
    }

    /// The Cure spell landed on `ti`.
    pub(crate) fn cure_spell(&mut self, ti: usize) {
        let (x, y) = (self.ents[ti].x, self.ents[ti].y);
        self.fx.push(Fx {
            kind: FX_HEAL,
            x0: x,
            y0: y,
            x1: x,
            y1: y,
            tgt: 0,
            t: 0.0,
            dur: 0.8,
            dmg: 0,
            by_player: true,
        });
        if ti == 0 {
            self.cure_rot();
            self.cure_kiss();
        }
        if self.ents[ti].combat.poison > 0 {
            self.ents[ti].combat.poison = 0;
            self.float(x, y, "cured", 0x70ff90ff);
            if ti == 0 {
                self.msg("The poison is drawn out of thee.", C_GOOD);
            }
        } else if ti == 0 {
            self.msg("Thou art not poisoned.", C_SYS);
        }
    }

    /// A cure potion drunk.
    pub(crate) fn drink_cure(&mut self) {
        if !self.pl.take(item_idx("curepotion"), 1) {
            return;
        }
        self.sfx_me(sfx::S_GULP);
        let rot = self.cure_rot();
        let rot = self.cure_kiss() || rot;
        if self.poisoned() {
            self.ents[0].combat.poison = 0;
            self.msg("The poison is drawn out of thee.", C_GOOD);
        } else if !rot {
            self.msg("Thou feelest no different.", C_SYS);
        }
        self.touch_ui();
    }

    /// A poison potion used: coat the weapon in hand.
    pub(crate) fn coat_blade(&mut self) {
        let wd = self.pl.weapon_def();
        if self.pl.weapon.is_none() || wd.skill == ARCHERY {
            self.msg("Thou needest a blade or a club in hand to poison.", C_WARN);
            return;
        }
        if !self.pl.take(item_idx("poisonpotion"), 1) {
            return;
        }
        let sk = self.pl.sk(POISONING);
        let ch = (0.45 + sk / 120.0).min(0.97);
        self.gain(POISONING, true);
        if self.rng.chance(ch) {
            self.pl.venom = 5 + (sk / 20.0) as u8;
            self.msg("You coat thy weapon with poison.", C_GOOD);
        } else {
            self.msg("Thy hand slips and the poison is spilt.", C_WARN);
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn venom_and_cure_and_blades() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let hp = g.ents[0].hp;
        g.poison(0, 2);
        assert!(g.poisoned());
        for _ in 0..30 {
            g.poison_tick(0.1);
        }
        assert!(g.ents[0].hp < hp, "the poison bites");
        g.pl.add(Item::new(item_idx("curepotion"), 1));
        g.drink_cure();
        assert!(!g.poisoned(), "cured");
        g.poison(0, 1);
        g.cure_spell(0);
        assert!(!g.poisoned(), "cured by the spell");
        assert_eq!(spell_idx("cure"), Some(11));
        assert_eq!(ITEMS[item_idx("scroll_cure")].spell, 11);
        // a poisoned blade
        g.pl.add(Item::new(item_idx("poisonpotion"), 3));
        g.pl.skills[POISONING] = 800;
        for _ in 0..3 {
            if g.pl.venom == 0 {
                g.coat_blade();
            }
        }
        assert!(g.pl.venom > 0, "the blade is coated");
        let mi = mon_idx("orc");
        let id = g.nid();
        let (x, y) = g.ents[0].tile();
        let mut e = Ent::new(id, EK::Mon(mi), "an orc".into(), x + 1, y, 500);
        e.mhp = 500;
        g.ents.push(e);
        let ti = g.ents.len() - 1;
        for _ in 0..10 {
            g.blade_strike(ti);
        }
        assert!(
            g.ents[ti].combat.poison >= 2,
            "a skilled poisoner's coat takes"
        );
        let ohp = g.ents[ti].hp;
        for _ in 0..40 {
            g.poison_tick(0.1);
        }
        assert!(g.ents[ti].hp < ohp);
        // it wears off
        for _ in 0..400 {
            g.poison_tick(0.1);
        }
        assert_eq!(g.ents[ti].combat.poison, 0);
    }
}
