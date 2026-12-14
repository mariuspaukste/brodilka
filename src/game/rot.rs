//! Grave Rot: a sickness of the dead.
//!
//! - **Caught**: from a zombie's blow now and then, and from breaking open
//!   graves (the foul air in the box, or the hand that closes on yours);
//!   twice as readily under the red moon.
//! - **It worsens**: a fever at first, then the rot spreads, then it is deep
//!   (three stages, a few minutes each). While you have it your wounds do
//!   not close by themselves; once it spreads it eats at you (never below a
//!   tenth of your health), the deeper the faster.
//! - **Cured**: a healer cures it at any stage, for gold; a cure potion or
//!   the Cure spell burns out the fever and only beats the deeper rot back a
//!   stage; a night's rest under a roof (an inn, your own house) sweats out
//!   the fever, but not the rot.
use super::*;

/// seconds the rot takes to worsen by a stage
const WORSEN_T: f32 = 240.0;
/// the deepest it goes
pub const DEEP: f32 = 3.0;
/// what a healer asks to cure it
pub const CURE_PRICE: i64 = 60;

impl Game {
    /// The stage of the rot: 0 healthy, 1 the fever, 2 spreading, 3 deep.
    pub fn rot_stage(&self) -> u8 {
        self.pl.rot.ceil().clamp(0.0, DEEP) as u8
    }

    /// The HUD's word for it, if the player has it.
    pub fn rot_word(&self) -> Option<&'static str> {
        match self.rot_stage() {
            0 => None,
            1 => Some("fevered"),
            2 => Some("Grave Rot"),
            _ => Some("deep Rot"),
        }
    }

    /// A chance of catching it (doubled under the red moon).
    pub(crate) fn catch_rot(&mut self, chance: f32) {
        if self.pl.ghost || self.pl.rot > 0.0 || self.dev.god {
            return;
        }
        let chance = if self.blood_moon() {
            chance * 2.0
        } else {
            chance
        };
        if !self.rng.chance(chance) {
            return;
        }
        self.pl.rot = 0.01;
        self.pl.rot_t = 0.0;
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        self.float(x, y, "*fevered*", 0x90a040ff);
        self.msg(
            "A chill, then a sweat. Thou hast caught something from the dead: the Grave Rot.",
            C_WARN,
        );
        self.hud_ver += 1;
    }

    /// Each frame: the rot worsens, and once it spreads it eats.
    pub(super) fn rot_tick(&mut self, dt: f32) {
        if self.pl.rot <= 0.0 || self.pl.ghost || self.sleep.is_some() {
            return;
        }
        let before = self.rot_stage();
        self.pl.rot = (self.pl.rot + dt / WORSEN_T).min(DEEP);
        let stage = self.rot_stage();
        if stage != before {
            self.msg(
                match stage {
                    2 => "The fever breaks into sores. The rot is spreading through thee.",
                    _ => "The rot is deep in thee now. Find a healer while thou canst still walk.",
                },
                C_WARN,
            );
            self.hud_ver += 1;
        }
        if stage < 2 {
            return;
        }
        self.pl.rot_t += dt;
        let every = if stage >= 3 { 12.0 } else { 25.0 };
        if self.pl.rot_t < every {
            return;
        }
        self.pl.rot_t = 0.0;
        let p = &self.ents[0];
        let floor = (p.mhp / 10).max(1);
        let bite = (stage as i32 - 1).min(p.hp - floor);
        if bite > 0 {
            self.ents[0].hp -= bite;
            let (x, y) = (self.ents[0].x, self.ents[0].y);
            self.float(x, y, &bite.to_string(), 0x90a040ff);
            self.hud_ver += 1;
        }
    }

    /// A cure (potion or spell) on the rot: the fever burned out, the rot
    /// beaten back a stage. True if it did anything.
    pub(crate) fn cure_rot(&mut self) -> bool {
        match self.rot_stage() {
            0 => false,
            1 => {
                self.pl.rot = 0.0;
                self.msg("The fever leaves thee.", C_GOOD);
                true
            }
            s => {
                self.pl.rot = (s - 1) as f32 - 0.5;
                self.msg(
                    "The rot is beaten back a little, but it is still in thee. A healer could draw it out.",
                    C_SYS,
                );
                true
            }
        }
    }

    /// A night's rest under a roof sweats out the fever.
    pub(crate) fn rest_rot(&mut self) {
        if self.rot_stage() == 1 {
            self.pl.rot = 0.0;
            self.msg("The fever has broken in the night.", C_GOOD);
        }
    }

    /// The healer cures it outright.
    pub(crate) fn healer_cure_rot(&mut self) {
        if self.pl.rot <= 0.0 {
            return;
        }
        if self.pl.gold < CURE_PRICE {
            self.msg(
                &format!(
                    "\"{CURE_PRICE} gold for the herbs and the knife. Thou hast not got it.\""
                ),
                C_WARN,
            );
            return;
        }
        self.pl.gold -= CURE_PRICE;
        self.pl.rot = 0.0;
        self.sfx_me(sfx::S_HEAL);
        self.msg(
            "The healer cuts away what has gone bad, packs the wounds with bitter herbs, and burns the rest out of thee. Thou art clean.",
            C_GOOD,
        );
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rot_worsens_eats_and_is_cured() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "warrior", [0, 0, 0]);
        g.catch_rot(1.0);
        assert_eq!(g.rot_stage(), 1);
        // the fever stops the wounds closing
        g.ents[0].hp = g.ents[0].mhp - 10;
        let hp = g.ents[0].hp;
        for _ in 0..300 {
            g.update(0.1);
        }
        assert_eq!(g.ents[0].hp, hp, "no mending with the fever");
        // a potion burns out the fever
        g.pl.add(Item::new(item_idx("curepotion"), 1));
        g.drink_cure();
        assert_eq!(g.rot_stage(), 0);
        // the deep rot eats, but not to death
        g.pl.rot = DEEP;
        for _ in 0..200 {
            g.rot_tick(13.0);
        }
        assert_eq!(g.ents[0].hp, (g.ents[0].mhp / 10).max(1));
        assert!(g.period_line().contains("Rot"));
        // saved
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.rot_stage(), 3);
        // a potion only beats it back
        g.pl.add(Item::new(item_idx("curepotion"), 1));
        g.drink_cure();
        assert_eq!(g.rot_stage(), 2);
        // a healer cures it outright
        g.pl.gold = 100;
        g.healer_cure_rot();
        assert_eq!((g.rot_stage(), g.pl.gold), (0, 100 - CURE_PRICE));
    }
}
