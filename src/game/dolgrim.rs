//! Dolgrim, the forgotten dwarf city (`world/dolgrim.rs` hews it): the
//! Dimgate's stair down and up, the deep veins and what they give, smelting
//! it, and the strongboxes of the dead kings.
//!
//! The veins want a pickaxe and skill: iron any miner can hew, silver wants
//! 40 Mining, gold 60, and mythril, which runs only in the Pit of Flame
//! where the Bane of Dolgrim lairs, 85. At a forge, silver smelts to bars,
//! gold straight to coin, and mythril to ingots, which a smith of 85 can
//! work into a mythril sword or a mythril shirt (`data::RECIPES`).
use super::*;

/// the light in Dolgrim: dark, but less than the Undercroft's
pub const DEEP_LIGHT: (f32, u32) = (0.42, 0x05040aff);

/// the Mining each vein wants, by `VEIN_*`
pub const VEIN_NEED: [f32; 4] = [0.0, 40.0, 60.0, 85.0];
/// the ore each vein gives
pub const VEIN_ORE: [&str; 4] = ["ore", "silverore", "goldore", "mythrilore"];
const VEIN_NAME: [&str; 4] = ["iron", "silver", "gold", "mythril"];

impl Game {
    /// Is the player in Dolgrim?
    pub fn in_deep(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        self.map.in_deep(x, y)
    }

    /// Is the player under the ground (the Undercroft or Dolgrim)?
    pub fn below(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        self.map.below(x, y)
    }

    /// The Dimgate, or the stair up to it from below, if the player stands
    /// by one: true when taken.
    pub(crate) fn take_deep_door(&mut self) -> bool {
        let (up, down) = self.map.deep_door;
        let near = |g: &Game, p: (i32, i32)| g.ents[0].dist(p.0 as f32, p.1 as f32) <= 2.5;
        if near(self, up) && !self.in_deep() {
            self.step_through(
                down,
                "The Dimgate grinds open on its hidden hinges. A stair goes down and down into the \
                 roots of the mountain, to a hall where no dwarf has walked in a thousand years.",
            );
            self.msg("Far off in the dark, drums. Drums in the deep.", C_WARN);
            true
        } else if near(self, down) && self.in_deep() {
            self.step_through(
                up,
                "You climb the long stair and come out by the Dimgate into the mountain air.",
            );
            true
        } else {
            false
        }
    }

    /// Mine a vein of the deep: true if (x, y) is one, and this was done.
    pub(crate) fn mine_vein(&mut self, x: i32, y: i32) -> bool {
        if self.map.obj(x, y) != O_VEIN {
            return false;
        }
        let i = idx(x, y);
        let kind = (self.map.style[i] as usize).min(3);
        let s = self.pl.sk(MINING);
        let need = VEIN_NEED[kind];
        if s < need {
            self.msg(
                &format!(
                    "Thou lackest the skill to mine {} (it wants {:.0} Mining).",
                    VEIN_NAME[kind], need
                ),
                C_WARN,
            );
            return true;
        }
        self.gain(MINING, true);
        let chance = ((s - need + 35.0) / 100.0).clamp(0.12, 0.95);
        if !self.rng.chance(chance) {
            self.msg(
                &format!(
                    "You chip at the {} vein but break nothing useful from it.",
                    VEIN_NAME[kind]
                ),
                C_SYS,
            );
            return true;
        }
        let n = if kind == 0 { self.rng.range(1, 3) } else { 1 } as u32;
        let ore = item_idx(VEIN_ORE[kind]);
        self.pl.add(Item::new(ore, n));
        self.map.res[i] = self.map.res[i].saturating_sub(n as u8 * 2);
        if self.map.res[i] == 0 {
            // worked out for now; the vein shows again in a while
            self.map.regrow.push((i, 900.0));
            self.msg("The vein is worked out, for now.", C_SYS);
        }
        self.msg(
            &format!(
                "You dig some {} and put it in your backpack. ({})",
                ITEMS[ore].name,
                self.pl.count(ore)
            ),
            if kind == 3 { C_GOLD } else { C_SYS },
        );
        if kind >= 2 && self.rng.chance(0.05) {
            let g = *self.rng.pick(&GEMS);
            self.pl.add(Item::new(item_idx(g), 1));
            self.msg(&format!("You found a {}!", ITEMS[item_idx(g)].name), C_GOLD);
        }
        true
    }

    /// Smelt the deep ores in the pack: silver to bars, gold to coin and
    /// mythril to ingots. What came of it, for the journal (none if there
    /// was none).
    pub(crate) fn smelt_deep_ores(&mut self) -> Vec<String> {
        let mut said = vec![];
        let s = self.pl.sk(MINING);
        for (kind, into) in [(1usize, "silver"), (2, ""), (3, "mythril")] {
            let ore = item_idx(VEIN_ORE[kind]);
            let n = self.pl.count(ore);
            if n == 0 {
                continue;
            }
            self.pl.take(ore, n);
            let ch = ((s - VEIN_NEED[kind] + 50.0) / 100.0).clamp(0.2, 1.0);
            let ok = (0..n).filter(|_| self.rng.chance(ch)).count() as u32;
            for _ in 0..n.min(4) {
                self.gain(MINING, true);
            }
            if into.is_empty() {
                let gold: i64 = (0..ok).map(|_| self.rng.range(8, 16) as i64).sum();
                self.pl.gold += gold;
                said.push(format!("{n} gold ore into {gold} gold coins"));
            } else {
                if ok > 0 {
                    self.pl.add(Item::new(item_idx(into), ok));
                }
                said.push(format!(
                    "{n} {} into {ok} {}s",
                    ITEMS[ore].name,
                    ITEMS[item_idx(into)].name
                ));
            }
        }
        said
    }

    /// What one of Dolgrim's strongboxes holds: the last king's tomb (the
    /// first) and the hoard in the Pit.
    pub(crate) fn deep_hoard(&mut self, k: usize) -> (Vec<Item>, i64) {
        let mut items = vec![Item::new(
            item_idx(self.rng.pick(&GEMS)),
            self.rng.range(2, 4) as u32,
        )];
        if k == 0 {
            let gold = self.rng.range(400, 900) as i64;
            items.push(Item::new(item_idx("mythril"), self.rng.range(2, 4) as u32));
            if self.rng.chance(0.35) {
                let mut it = Item::new(item_idx("mythrilmail"), 1);
                it.exc = self.rng.chance(0.3);
                items.push(it);
            }
            let it = self.magic_item(4);
            items.push(it);
            (items, gold)
        } else {
            let gold = self.rng.range(1000, 2000) as i64;
            items.push(Item::new(
                item_idx("mythrilore"),
                self.rng.range(6, 10) as u32,
            ));
            if self.rng.chance(0.35) {
                items.push(Item::new(item_idx("mythrilsword"), 1));
            }
            (items, gold)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dimgate_leads_down_and_up() {
        let mut g = Game::new(1997);
        g.create("Durin", false, 0, "warrior", [0, 0, 0]);
        let (up, down) = g.map.deep_door;
        g.ents[0].x = up.0 as f32 + 1.0;
        g.ents[0].y = up.1 as f32 + 1.0;
        assert!(g.take_deep_door());
        assert!(g.in_deep() && g.below());
        assert_eq!(g.view_realm(), R_DEEP);
        assert!(g.ents[0].dist(down.0 as f32, down.1 as f32) <= 2.5);
        assert!(g.take_deep_door());
        assert!(!g.in_deep());
    }

    #[test]
    fn the_bane_waits_in_its_pit() {
        let g = Game::new(1997);
        let bane: Vec<_> = g
            .ents
            .iter()
            .filter(|e| matches!(e.k, EK::Mon(m) if MONS[m].id == "deepbane"))
            .collect();
        assert_eq!(bane.len(), 1);
        let (x, y) = bane[0].tile();
        assert!(g.map.in_pit(x, y));
    }

    #[test]
    fn veins_want_skill_and_give_their_ore() {
        let mut g = Game::new(1997);
        g.create("Gimra", false, 0, "warrior", [0, 0, 0]);
        let i = (VOID_N..N)
            .find(|&i| g.map.o[i] == O_VEIN && g.map.style[i] == VEIN_MYTHRIL)
            .unwrap();
        let (x, y) = ((i % W as usize) as i32, (i / W as usize) as i32);
        g.pl.skills[MINING] = 300;
        assert!(g.mine_vein(x, y));
        assert_eq!(
            g.pl.count(item_idx("mythrilore")),
            0,
            "too green for mythril"
        );
        g.pl.skills[MINING] = 1000;
        for _ in 0..20 {
            g.mine_vein(x, y);
        }
        let got = g.pl.count(item_idx("mythrilore"));
        assert!(got > 0);
        // and it smelts to ingots
        let said = g.smelt_deep_ores();
        assert_eq!(said.len(), 1);
        assert!(g.pl.count(item_idx("mythril")) > 0);
        assert_eq!(g.pl.count(item_idx("mythrilore")), 0);
    }
}
