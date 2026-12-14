//! Vampires, and Castle Morvaine (`world/morvaine.rs`).
//!
//! - **The vampire's nature**: vampires drink as they strike (half of every
//!   blow comes back to them), and the sun burns them: caught out of doors
//!   by day, away from their castle's gloom, they smoulder and die. Thralls,
//!   their grey servants, keep the castle with them, and bats.
//! - **They sleep by day**: in their castle, from first light till evening,
//!   the vampires and their master lie still as the dead (their thralls keep
//!   watch). A sleeper struck wakes. So a bold hand may go in by daylight.
//! - **They hunt by night**: at dusk the lids grate open; at night they come
//!   for anyone within reach of the castle, and walk the land about it: one
//!   may step out of the dark at you (a peril of the night, `night.rs`),
//!   the more often under the red moon.
//! - **Count Vharos** keeps his throne in the keep. Slain, he stays dead,
//!   and his castle's master is gone (its lesser get remain).
//! - **The Vampire's Kiss**: a vampire's bite may pass it on. Untreated, in a
//!   few minutes it turns you: a healer can cleanse the bite (for gold), a
//!   cure potion or the Cure spell draws it out, a prayer at a shrine burns
//!   it away; after it has turned you, only the Count's death frees you.
//! - **Thou art a vampire**: the sun burns you out of doors by day (never
//!   below a tenth of your health: get under a roof); your own blows feed
//!   you (a quarter of each comes back), you see in the dark as if by
//!   nightsight, and the dead take you for their own.
use super::*;

/// The Count's `spawner` mark.
pub const COUNT: i32 = -31;
/// seconds from the Kiss to the turning
pub const TURN_T: f32 = 420.0;
/// what a healer asks to cleanse the bite
pub const CLEANSE: i64 = 80;
/// seconds between the sun's burns
const SUN_T: f32 = 4.0;
/// a sleeper's `down_total`: it lies as one fallen, and does not rise
const SLEEP_MARK: f32 = 100.0;
/// how near the castle's hunters come for the player by night
const HUNT_R: f32 = 22.0;

/// What the folk say of the castle while its master lives.
pub const VAMP_SAYS: [&str; 5] = [
    "Castle Morvaine has a master again. Lights in the keep, and nobody ever seen going in.",
    "Three gone from the south farms this month. They found the last one white as flour, and not a drop in him.",
    "Garlic on the door and a cure potion by the bed. That is what my mother kept, south of the town.",
    "If a pale one kisses thee, see a healer before the bells. After that, only his death will save thee.",
    "The Count of Morvaine. Do not say the name after dark.",
];

impl Game {
    /// One of the vampire's kind.
    pub fn vampire_kind(mi: usize) -> bool {
        matches!(MONS[mi].id, "vampire" | "vampirelord")
    }

    /// Is it day where `(x, y)` lies open to the sky (not under a roof, nor
    /// under the earth, nor in the Void)?
    fn sunlit(&self, x: i32, y: i32) -> bool {
        self.daylight().0 < 0.12 && self.map.outdoors(x, y) && !self.below() && !self.in_void()
    }

    /// A vampire's blow landed on the player: it drinks, and may pass on
    /// the Kiss.
    pub(super) fn vampire_struck(&mut self, i: usize, dmg: i32) {
        let EK::Mon(mi) = self.ents[i].k else { return };
        if !Self::vampire_kind(mi) || dmg <= 0 {
            return;
        }
        let e = &mut self.ents[i];
        e.hp = (e.hp + dmg / 2).min(e.mhp);
        let lord = MONS[mi].id == "vampirelord";
        if self.pl.vampire || self.pl.kiss > 0.0 || self.pl.ghost || self.dev.god {
            return;
        }
        if self.rng.chance(if lord { 0.3 } else { 0.15 }) {
            self.pl.kiss = TURN_T;
            let (x, y) = (self.ents[0].x, self.ents[0].y);
            self.float(x, y, "*bitten*", 0xc01020ff);
            self.msg(
                "Teeth at thy throat, cold as ice! Thou hast been given the Vampire's Kiss. See a healer, drink a cure, or pray, before it turns thee.",
                C_WARN,
            );
            self.hud_ver += 1;
        }
    }

    /// The player's blow landed: a vampire player drinks of it.
    pub(super) fn vampire_feeds(&mut self, dmg: i32) {
        if !self.pl.vampire || dmg <= 0 || self.pl.ghost {
            return;
        }
        let p = &mut self.ents[0];
        p.hp = (p.hp + (dmg / 4).max(1)).min(p.mhp);
        self.hud_ver += 1;
    }

    /// Each frame: the sun burns vampires caught in it, the Kiss turns the
    /// bitten, the Count waits before his throne.
    pub(super) fn vampire_tick(&mut self, dt: f32) {
        self.sun_t -= dt;
        if self.sun_t <= 0.0 {
            self.sun_t = SUN_T;
            self.sun_burns();
        }
        if self.pl.kiss > 0.0 && !self.pl.ghost {
            let before = self.pl.kiss;
            self.pl.kiss -= dt;
            if before > TURN_T / 2.0 && self.pl.kiss <= TURN_T / 2.0 {
                self.msg(
                    "Thy reflection in the water is faint, and food tastes of ash. The Kiss is working in thee.",
                    C_WARN,
                );
            }
            if self.pl.kiss <= 0.0 {
                self.pl.kiss = 0.0;
                self.pl.vampire = true;
                self.sfx_me(sfx::S_GROAN);
                self.msg(
                    "Thy heart beats once, and stops. Thou art a vampire. The sun will burn thee now; blood will feed thee. Only the death of Count Vharos can free thee.",
                    C_LORE,
                );
                self.hud_ver += 1;
            }
        }
        self.count_tick();
        self.sleep_and_hunt();
    }

    /// In their castle by day they sleep; at night they wake and hunt.
    fn sleep_and_hunt(&mut self) {
        let night = self.evening();
        let pid = self.ents[0].id;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let prey = !self.pl.ghost && !self.pl.vampire;
        let mut woke = false;
        for e in self.ents.iter_mut().skip(1) {
            let EK::Mon(mi) = e.k else { continue };
            if e.dead || !Self::vampire_kind(mi) {
                continue;
            }
            let (x, y) = e.tile();
            let home = self.map.in_morv(x, y) || self.map.in_morv(e.home.0, e.home.1);
            let asleep = !night && home && !e.combat.provoked;
            if asleep {
                // lying as the dead, till evening or a blow
                e.down_total = SLEEP_MARK;
                e.down_t = SLEEP_MARK / 2.0;
                e.combat.target = 0;
                e.path.clear();
                continue;
            }
            if e.down_total == SLEEP_MARK {
                // rising: the getting-up end of a fall
                e.down_total = 2.0;
                e.down_t = 0.8;
                woke = true;
            }
            if night && prey && e.combat.target == 0 && home && e.dist(px, py) < HUNT_R {
                e.combat.target = pid;
            }
        }
        // the dusk's warning, near the castle
        if night && !self.vamps_awake {
            let (tx, ty) = self.ents[0].tile();
            if woke && self.map.near_morv(tx, ty, 30) {
                self.msg(
                    "From Castle Morvaine, the grate of stone lids in the dark. The vampires are awake, and hungry.",
                    C_WARN,
                );
            }
            self.vamps_awake = true;
        } else if !night {
            self.vamps_awake = false;
        }
    }

    /// A sleeping vampire struck: it wakes.
    pub(super) fn vampire_wakes(&mut self, i: usize) {
        let e = &mut self.ents[i];
        let EK::Mon(mi) = e.k else { return };
        if !Self::vampire_kind(mi) || e.down_total != SLEEP_MARK {
            return;
        }
        e.combat.provoked = true;
        e.down_total = 2.0;
        e.down_t = 0.8;
        if MONS[mi].id == "vampirelord" {
            self.msg(
                "Count Vharos opens his eyes. \"A guest. How thoughtful, to come by day.\"",
                C_WARN,
            );
        } else {
            self.msg("The sleeper's eyes snap open, red as coals.", C_WARN);
        }
    }

    /// The sun on vampires out of doors by day (not in their castle's gloom),
    /// and on a vampire player.
    fn sun_burns(&mut self) {
        let day = self.daylight().0 < 0.12;
        if !day {
            return;
        }
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let EK::Mon(mi) = e.k else { continue };
            if e.dead || !Self::vampire_kind(mi) {
                continue;
            }
            let (x, y) = e.tile();
            if self.map.in_morv(x, y) || !self.map.outdoors(x, y) {
                continue;
            }
            let burn = (e.mhp / 6).max(8);
            let (fx, fy) = (e.x, e.y);
            self.float(fx, fy, "*smoulders*", 0xff8030ff);
            self.damage(i, burn, false);
        }
        if self.pl.vampire && !self.pl.ghost && self.sleep.is_none() {
            let (x, y) = self.ents[0].tile();
            if self.sunlit(x, y) {
                let p = &self.ents[0];
                let floor = (p.mhp / 10).max(1);
                let burn = (p.mhp / 25).max(1).min(p.hp - floor);
                if burn > 0 {
                    self.ents[0].hp -= burn;
                    let (fx, fy) = (self.ents[0].x, self.ents[0].y);
                    self.float(fx, fy, &burn.to_string(), 0xff8030ff);
                    self.hud_ver += 1;
                    if self.rng.chance(0.3) {
                        self.msg("The sun burns thee! Get under a roof!", C_WARN);
                    }
                }
            }
        }
    }

    /// The Count before his throne, while he lives and the player comes near.
    fn count_tick(&mut self) {
        if self.count_slain || self.pl.ghost {
            return;
        }
        let alive = self.ents.iter().any(|e| !e.dead && e.spawner == COUNT);
        let (x0, y0, w, h) = MORV;
        let (px, py) = self.ents[0].tile();
        let near = self.map.near_morv(px, py, 25);
        if let Some(i) = self.ents.iter().position(|e| !e.dead && e.spawner == COUNT) {
            if !near {
                self.ents[i].dead = true;
            }
            return;
        }
        if alive || !near {
            return;
        }
        let (tx, ty) = (x0 + THRONE.0, y0 + THRONE.1);
        let _ = (w, h);
        let mi = mon_idx("vampirelord");
        let d = &MONS[mi];
        let id = self.nid();
        let mut e = Ent::new(id, EK::Mon(mi), d.name.to_string(), tx, ty, d.hp);
        e.spawner = COUNT;
        e.home = (tx, ty);
        e.mana = 300;
        e.mmana = 300;
        e.ai_t = 1.0;
        self.ents.push(e);
    }

    /// The Count is slain: he stays dead, and his get are freed.
    pub(super) fn count_slain_now(&mut self, by_player: bool) {
        self.count_slain = true;
        self.msg(
            "Count Vharos falls, and is dust before he reaches the floor. A wind goes through Castle Morvaine, and something old goes out of it.",
            C_LORE,
        );
        if self.pl.vampire || self.pl.kiss > 0.0 {
            self.pl.vampire = false;
            self.pl.kiss = 0.0;
            self.msg(
                "Thy heart beats again, hard, painfully. The curse of his blood is lifted from thee.",
                C_GOOD,
            );
        }
        if by_player {
            self.pl.karma = (self.pl.karma + 2000).min(15000);
            self.msg("Thou hast gained much karma.", C_GOOD);
        }
        self.hud_ver += 1;
    }

    /// Drawing out the Kiss (a cure potion, the Cure spell, a prayer) before
    /// it turns the player. True if there was one.
    pub(crate) fn cure_kiss(&mut self) -> bool {
        if self.pl.kiss <= 0.0 {
            return false;
        }
        self.pl.kiss = 0.0;
        self.msg("The cold goes out of the bite on thy throat.", C_GOOD);
        self.hud_ver += 1;
        true
    }

    /// The healer cleanses the bite.
    pub(crate) fn healer_cleanse(&mut self) {
        if self.pl.kiss <= 0.0 {
            return;
        }
        if self.pl.gold < CLEANSE {
            self.msg(
                &format!(
                    "\"{CLEANSE} gold for the silver and the holy water. Thou hast not got it.\""
                ),
                C_WARN,
            );
            return;
        }
        self.pl.gold -= CLEANSE;
        self.sfx_me(sfx::S_HEAL);
        self.cure_kiss();
        self.touch_ui();
    }

    /// The HUD's word: bitten, or a vampire.
    pub fn vampire_word(&self) -> Option<&'static str> {
        if self.pl.vampire {
            Some("vampire")
        } else if self.pl.kiss > 0.0 {
            Some("bitten")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Sim, DAY};

    fn at_castle(g: &mut Game) {
        let (x0, y0, w, _) = MORV;
        g.ents[0].x = (x0 + w + 2) as f32;
        g.ents[0].y = (y0 + 9) as f32;
    }

    #[test]
    fn the_count_waits_and_his_death_frees_his_get() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "warrior", [0, 0, 0]);
        at_castle(&mut g);
        g.update(0.1);
        let c = g
            .ents
            .iter()
            .position(|e| !e.dead && e.spawner == COUNT)
            .expect("the Count");
        assert_eq!(g.ents[c].name, "Count Vharos");
        // bitten, and turned
        g.pl.kiss = 1.0;
        g.vampire_tick(2.0);
        assert!(g.pl.vampire);
        assert!(g.period_line().contains("vampire"));
        // the sun burns a vampire player, but not to death
        g.time = (Sim::day(g.time) as f32 + 0.25) * DAY;
        let (x0, y0, w, h) = MORV;
        let open = (y0 - 10..y0 + h + 10)
            .flat_map(|y| (x0 - 10..x0 + w + 10).map(move |x| (x, y)))
            .find(|&(x, y)| g.map.outdoors(x, y) && g.map.passable(x, y) && !g.map.in_morv(x, y))
            .unwrap();
        g.ents[0].x = open.0 as f32;
        g.ents[0].y = open.1 as f32;
        let hp = g.ents[0].hp;
        for _ in 0..300 {
            g.sun_burns();
        }
        assert!(g.ents[0].hp < hp);
        assert!(g.ents[0].hp >= g.ents[0].mhp / 10);
        // blows feed a vampire
        g.vampire_feeds(40);
        assert!(g.ents[0].hp > g.ents[0].mhp / 10);
        // saved
        let s = g.save();
        let mut h2 = Game::new(1997);
        assert!(h2.load(&s));
        assert!(h2.pl.vampire);
        // slay the Count: freed, and he stays dead
        at_castle(&mut g);
        let c = g
            .ents
            .iter()
            .position(|e| !e.dead && e.spawner == COUNT)
            .expect("the Count");
        g.damage(c, 100_000, true);
        assert!(g.count_slain && !g.pl.vampire);
        g.update(0.1);
        assert!(!g.ents.iter().any(|e| !e.dead && e.spawner == COUNT));
        let s = g.save();
        let mut h3 = Game::new(1997);
        assert!(h3.load(&s));
        assert!(h3.count_slain);
    }

    #[test]
    fn they_sleep_by_day_and_hunt_by_night() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "warrior", [0, 0, 0]);
        at_castle(&mut g);
        // by day: the Count lies asleep before his throne
        g.time = (Sim::day(g.time) as f32 + 0.2) * DAY;
        g.update(0.1);
        g.update(0.1);
        let c = g
            .ents
            .iter()
            .position(|e| !e.dead && e.spawner == COUNT)
            .unwrap();
        assert_eq!(g.ents[c].down_total, SLEEP_MARK);
        assert!(g.ents[c].down_t > 0.0);
        assert_eq!(g.ents[c].combat.target, 0);
        // struck, he wakes
        g.damage(c, 5, true);
        assert_ne!(g.ents[c].down_total, SLEEP_MARK);
        // and at night all of them rise and hunt whoever is near
        g.ents[c].combat.provoked = false;
        g.ents[c].combat.target = 0;
        g.time = (Sim::day(g.time) as f32 + 0.7) * DAY;
        let (x0, y0, ..) = MORV;
        g.ents[0].x = (x0 + 12) as f32;
        g.ents[0].y = (y0 + 11) as f32;
        g.update(0.1);
        assert_eq!(g.ents[c].combat.target, g.ents[0].id);
    }

    #[test]
    fn the_kiss_is_cured_in_time_and_the_sun_burns_the_get() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "warrior", [0, 0, 0]);
        g.pl.kiss = TURN_T;
        g.pl.add(Item::new(item_idx("curepotion"), 1));
        g.drink_cure();
        assert_eq!(g.pl.kiss, 0.0);
        g.pl.kiss = TURN_T;
        g.pl.gold = 100;
        g.healer_cleanse();
        assert_eq!((g.pl.kiss, g.pl.gold), (0.0, 100 - CLEANSE));
        // a vampire out in the sun, away from the castle
        g.time = (Sim::day(g.time) as f32 + 0.25) * DAY;
        let (px, py) = g.ents[0].tile();
        let spot = (1..10)
            .map(|d| (px + d, py))
            .find(|&(x, y)| g.map.outdoors(x, y) && g.map.passable(x, y))
            .unwrap();
        let mi = mon_idx("vampire");
        let id = g.nid();
        g.ents.push(Ent::new(
            id,
            EK::Mon(mi),
            "a vampire".into(),
            spot.0,
            spot.1,
            95,
        ));
        for _ in 0..20 {
            g.sun_burns();
        }
        assert!(g.ents.iter().all(|e| e.id != id || e.dead));
    }
}
