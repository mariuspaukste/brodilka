//! Musicianship and Peacemaking, as in Ultima Online: a lute or a drum
//! (from the barkeep) played for a few seconds. Played well, its music
//! calms the creatures about the player: they forget their quarrel with
//! them for a while, unless struck again. Some, the mindless dead and
//! slimes, will not hear it, and the fiercer a beast the harder it is to
//! soothe. Played at the pub, it earns a few coins from the drinkers now
//! and then. The skill rises with playing.
use super::*;
use dice::mindless;

/// Seconds one tune takes.
pub const TUNE_T: f32 = 3.0;
/// Seconds before the drinkers pay for another tune.
pub const TIPS_T: f32 = 90.0;

impl Game {
    /// The player's instrument, if they carry one.
    pub(super) fn instrument(&self) -> Option<&'static str> {
        ["lute", "drum"]
            .into_iter()
            .find(|i| self.pl.count(item_idx(i)) > 0)
    }

    pub fn play_chance(&self) -> f32 {
        ((self.pl.skills[MUSIC] + 300) as f32 / 700.0).clamp(0.1, 0.97)
    }

    /// Start a tune on an instrument from the pack.
    pub(crate) fn start_play(&mut self, what: &str) {
        if self.pl.ghost || self.pl.count(item_idx(what)) == 0 {
            return;
        }
        self.cancel_activity();
        self.ents[0].path.clear();
        self.pl.action = Action::Play { t: TUNE_T };
        self.sfx_me(if what == "drum" {
            sfx::S_DRUM
        } else {
            sfx::S_LUTE
        });
        self.msg(
            if what == "drum" {
                "You beat out a rhythm on the drum..."
            } else {
                "You strike up a tune on the lute..."
            },
            C_SYS,
        );
        self.touch_ui();
    }

    pub(crate) fn play_tick(&mut self, t: f32, dt: f32) {
        let t = t - dt;
        if t > 0.0 {
            self.pl.action = Action::Play { t };
            return;
        }
        self.pl.action = Action::None;
        if self.instrument().is_none() {
            return;
        }
        let chance = self.play_chance();
        self.gain(MUSIC, chance < 0.95);
        if !self.rng.chance(chance) {
            self.msg("You play poorly, and the tune falls apart.", C_WARN);
            self.touch_ui();
            return;
        }
        // (one of them is a good deal larger than the rest: `hill.rs`)
        if self.hill_hears() {
            return;
        }
        // the creatures about the player are soothed
        let sk = self.pl.skills[MUSIC];
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pid = self.ents[0].id;
        let mut calmed = 0;
        let mut deaf = 0;
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let EK::Mon(m) = e.k else {
                continue;
            };
            let d = &MONS[m];
            if e.dead || d.passive || d.domestic || e.pet != 0 || e.dist(px, py) > 10.0 {
                continue;
            }
            let hostile = e.combat.target == pid || e.combat.provoked;
            if mindless(d.id) || e.calm_t < 0.0 {
                deaf += hostile as i32;
                continue;
            }
            let each = ((sk / 10 + 50 - d.skill / 2) as f32 / 100.0).clamp(0.15, 0.95);
            if self.rng.chance(each) {
                let e = &mut self.ents[i];
                e.calm_t = 20.0 + sk as f32 / 50.0;
                e.combat.target = 0;
                e.combat.provoked = false;
                e.path.clear();
                e.talk("*calmed*", 0xa0d0ffff);
                calmed += hostile as i32;
            } else {
                deaf += hostile as i32;
            }
        }
        if calmed > 0 {
            self.msg(
                "Thy music soothes the creatures about thee. They forget their quarrel.",
                C_GOOD,
            );
        } else if deaf > 0 {
            self.msg("The creatures do not heed thy music.", C_WARN);
        } else {
            self.msg("You finish the tune.", C_SYS);
        }
        // and at the pub, a coin or two
        let pub_near = self
            .ents
            .iter()
            .any(|e| e.k == EK::Npc(V_BARKEEP) && e.dist(px, py) < 9.0);
        if pub_near && self.pl.tips_t <= 0.0 && !self.pl.war {
            let n = 4 + sk / 60;
            self.pl.gold += n as i64;
            self.pl.tips_t = TIPS_T;
            self.sfx_me(sfx::S_COIN);
            self.msg(
                &format!("The drinkers toss thee {n} gold for the tune."),
                C_GOLD,
            );
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_soothes_the_wild() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("lute"), 1));
        g.pl.skills[MUSIC] = 900;
        let (x, y) = g.ents[0].tile();
        let pid = g.ents[0].id;
        let mut wolves = vec![];
        for k in 0..4 {
            let id = g.nid();
            let mut e = Ent::new(
                id,
                EK::Mon(mon_idx("wolf")),
                "a wolf".into(),
                x + 2,
                y + k - 2,
                30,
            );
            e.combat.target = pid;
            g.ents.push(e);
            wolves.push(g.ents.len() - 1);
        }
        g.start_play("lute");
        assert!(matches!(g.pl.action, Action::Play { .. }));
        for _ in 0..40 {
            g.play_tick(
                match g.pl.action {
                    Action::Play { t } => t,
                    _ => break,
                },
                0.1,
            );
        }
        let calm = wolves.iter().filter(|&&i| g.ents[i].calm_t > 0.0).count();
        assert!(calm >= 1, "a master's tune calms some");
        assert!(g.pl.skills[MUSIC] >= 900);
    }
}
