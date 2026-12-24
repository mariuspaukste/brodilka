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

/// the way the war-band goes: out of the Old Delvings, through the
/// Pillared Hall and up the Deep Street to the Hall of Kings (and back)
const ROUTE: [(i32, i32); 7] = [
    (73, 561),
    (90, 561),
    (108, 561),
    (126, 561),
    (146, 561),
    (163, 550),
    (163, 541),
];
/// seconds between the drums and the war-band coming up out of the mines
const WARNING: f32 = 14.0;

/// The orcs' war-band. They keep to the Old Delvings, but every few minutes
/// a band comes up out of them on its round of the city, drums beating
/// before it, and goes back down again.
#[derive(Default)]
pub struct Patrol {
    /// seconds till the drums (the first comes a while after arriving)
    pub t: f32,
    /// the drums are beating: seconds till the band comes up
    pub drums: f32,
    pub members: Vec<u32>,
    /// the step of its round it is heading for (out along `ROUTE`, then
    /// back)
    pub wp: usize,
}

impl Patrol {
    /// Is a war-band out, or coming?
    pub fn abroad(&self) -> bool {
        self.drums > 0.0 || !self.members.is_empty()
    }
}

/// where the band is heading at step `wp` of its round
fn waypoint(wp: usize) -> (i32, i32) {
    let n = ROUTE.len();
    if wp < n {
        ROUTE[wp]
    } else {
        ROUTE[(2 * n - 2).saturating_sub(wp).min(n - 1)]
    }
}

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

    /// The doorway in the pyramid's face: whoever walks into it is in.
    pub(super) fn tomb_tick(&mut self) {
        let (door, to) = self.map.tomb_door;
        if self.ents[0].tile() == door && self.ents[0].path.is_empty() && !self.pl.ghost {
            self.step_through(
                to,
                "It is cool, all at once. The passage goes in, and down, between walls that somebody took a great deal of trouble over; and there are lights, at the end, that nobody has any business to have lit.",
            );
        }
    }

    /// The Dimgate, or the stair up to it from below, if the player stands
    /// by one: true when taken.
    pub(crate) fn take_deep_door(&mut self) -> bool {
        let (up, down) = self.map.deep_door;
        let near = |g: &Game, p: (i32, i32)| g.ents[0].dist(p.0 as f32, p.1 as f32) <= 2.5;
        // the stair out of the pyramid
        let (px, py) = self.ents[0].tile();
        if self.map.in_tomb(px, py) {
            let ((x, y), _) = self.map.tomb_door;
            self.step_through(
                (x + 2, y),
                "Up, and round, and there is a line of light; and then all of it at once.",
            );
            return true;
        }
        if near(self, up) && !self.in_deep() {
            self.step_through(
                down,
                "The Dimgate grinds open on its hidden hinges. A stair goes down and down into the \
                 roots of the mountain, to a hall where no dwarf has walked in a thousand years.",
            );
            self.msg(
                "The halls are still. But the orcs that hold the Delvings below come up on their rounds: \
                 shutter thy lantern and keep to the shadows, for they see well only what is lit.",
                C_LORE,
            );
            self.patrol.t = 50.0 + self.rng.f() * 40.0;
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

    /// In Dolgrim, is the player in the light (their lantern, or near a
    /// fire, a shaft of daylight, the molten rock or a mythril vein), where
    /// the orcs see them as anywhere? None outside Dolgrim.
    pub fn deep_lit(&self) -> Option<bool> {
        if !self.in_deep() {
            return None;
        }
        if self.lamp_lit() {
            return Some(true);
        }
        let (px, py) = self.ents[0].tile();
        let r = 4;
        for y in py - r..=py + r {
            for x in px - r..=px + r {
                let d = (x - px).abs().max((y - py).abs());
                let lit = match self.map.obj(x, y) {
                    O_FIRE | O_FORGE | O_LAMP => d <= 4,
                    O_SHAFT => d <= 3,
                    O_FISSURE => d <= 2,
                    O_VEIN => d <= 1 && self.map.style[idx(x, y)] & 3 == VEIN_MYTHRIL,
                    _ => false,
                };
                if lit {
                    return Some(true);
                }
            }
        }
        Some(false)
    }

    /// The war-band's round: the drums, the band coming up out of the
    /// Delvings, its march through the city and back down.
    pub(crate) fn dolgrim_tick(&mut self, dt: f32) {
        let pid = self.ents[0].id;
        let alive: Vec<usize> = self
            .patrol
            .members
            .iter()
            .filter_map(|&id| self.ents.iter().position(|e| e.id == id && !e.dead))
            .collect();
        if !self.in_deep() {
            // gone back down while no one was there to see it
            let ids = std::mem::take(&mut self.patrol.members);
            for e in self.ents.iter_mut() {
                if ids.contains(&e.id) {
                    e.dead = true;
                }
            }
            self.patrol.drums = 0.0;
            self.patrol.t = 40.0 + self.rng.f() * 30.0;
            return;
        }
        if self.patrol.drums > 0.0 {
            self.patrol.drums -= dt;
            if self.patrol.drums <= 0.0 {
                self.patrol.drums = 0.0;
                self.muster();
            }
            return;
        }
        if self.patrol.members.is_empty() {
            self.patrol.t -= dt;
            if self.patrol.t <= 0.0 {
                self.patrol.drums = WARNING;
                self.msg(
                    "Drums! Drums in the deep. A war-band is coming up out of the Delvings. Hide, or keep to the shadows.",
                    C_WARN,
                );
                self.sfx_me(sfx::S_ROAR);
            }
            return;
        }
        if alive.is_empty() {
            self.patrol.members.clear();
            self.patrol.t = 120.0 + self.rng.f() * 90.0;
            return;
        }
        // on along the round; those not after the player keep together
        let (gx, gy) = waypoint(self.patrol.wp);
        let lead = alive
            .iter()
            .filter(|&&i| self.ents[i].combat.target != pid)
            .map(|&i| self.ents[i].dist(gx as f32, gy as f32))
            .fold(f32::MAX, f32::min);
        if lead < 3.0 {
            self.patrol.wp += 1;
            if self.patrol.wp >= 2 * ROUTE.len() - 1 {
                // home again: they go back down into the dark, unless the
                // player is right there to see it
                let near = alive
                    .iter()
                    .any(|&i| self.ents[i].dist(self.ents[0].x, self.ents[0].y) < 10.0);
                if !near {
                    for &i in &alive {
                        self.ents[i].dead = true;
                    }
                    self.patrol.members.clear();
                    self.patrol.t = 120.0 + self.rng.f() * 90.0;
                    return;
                }
                self.patrol.wp -= 1;
            }
        }
        let (gx, gy) = waypoint(self.patrol.wp);
        for (k, &i) in alive.iter().enumerate() {
            if self.ents[i].combat.target == pid {
                continue;
            }
            // in file, a pace or two apart
            let (tx, ty) = (gx - (k as i32 % 2), gy + (k as i32 / 2) - 1);
            self.ents[i].home = (tx, ty);
            if self.ents[i].path.is_empty() && self.ents[i].dist(tx as f32, ty as f32) > 1.5 {
                let (sx, sy) = self.ents[i].tile();
                if let Some(mut p) = self.map.find_path(sx, sy, tx, ty, 1) {
                    p.truncate(8);
                    self.ents[i].path = p;
                }
            }
        }
    }

    /// The war-band comes up out of the Delvings: three or four orcs and an
    /// archer, now and then under an orc lord.
    fn muster(&mut self) {
        let mut band = vec!["orc", "orc", "orcarcher", "orc"];
        if self.rng.chance(0.4) {
            band.push("orclord");
        } else if self.rng.chance(0.5) {
            band.push("orcarcher");
        }
        // out of the dark of the galleries, never at the player's elbow
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let from = [(66, 561), (58, 561), (74, 561)]
            .into_iter()
            .find(|&(x, y)| ((x as f32 - px).powi(2) + (y as f32 - py).powi(2)).sqrt() > 9.0)
            .unwrap_or((50, 561));
        let mut members = vec![];
        for (k, m) in band.into_iter().enumerate() {
            let mi = mon_idx(m);
            let d = &MONS[mi];
            let Some((x, y)) = self.map.nearest_open(from.0 - k as i32, from.1, 3) else {
                continue;
            };
            let id = self.nid();
            let mut e = Ent::new(id, EK::Mon(mi), d.name.to_string(), x, y, d.hp);
            e.ai_t = self.rng.f();
            if !d.caster.is_empty() {
                e.mana = 200;
                e.mmana = 200;
            }
            self.ents.push(e);
            members.push(id);
        }
        self.patrol.members = members;
        self.patrol.wp = 0;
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
    fn a_war_band_comes_up_after_the_drums_and_makes_its_round() {
        let mut g = Game::new(1997);
        g.create("Nori", false, 0, "warrior", [0, 0, 0]);
        // in the Hall of Kings, out of the band's way
        g.ents[0].x = 160.0;
        g.ents[0].y = 545.0;
        // the city is still
        let orcs = |g: &Game| {
            g.ents
                .iter()
                .filter(|e| {
                    !e.dead
                        && matches!(e.k, EK::Mon(m) if MONS[m].id.starts_with("orc"))
                        && e.x > 80.0
                        && g.map.in_deep(e.x as i32, e.y as i32)
                })
                .count()
        };
        assert_eq!(orcs(&g), 0, "no orcs in the city");
        g.patrol.t = 0.1;
        g.dolgrim_tick(0.2);
        assert!(g.patrol.drums > 0.0, "the drums first");
        assert!(g.patrol.members.is_empty());
        g.dolgrim_tick(WARNING + 0.1);
        assert!(g.patrol.members.len() >= 4, "then the band");
        let start: f32 = g
            .patrol
            .members
            .iter()
            .map(|&id| g.ents.iter().find(|e| e.id == id).unwrap().x)
            .sum();
        for _ in 0..600 {
            g.update(0.1);
        }
        let now: f32 = g
            .patrol
            .members
            .iter()
            .filter_map(|&id| g.ents.iter().find(|e| e.id == id && !e.dead))
            .map(|e| e.x)
            .sum();
        assert!(g.patrol.wp > 1, "on its round: {}", g.patrol.wp);
        assert!(now > start || g.patrol.members.is_empty());
    }

    #[test]
    fn in_the_dark_the_orcs_see_only_close_to() {
        let mut g = Game::new(1997);
        g.create("Ori", false, 0, "warrior", [0, 0, 0]);
        g.ents[0].x = 140.0;
        g.ents[0].y = 563.0;
        g.pl.lamp_off = true;
        assert_eq!(
            g.deep_lit(),
            Some(false),
            "a dark corner of the Deep Street"
        );
        let mi = mon_idx("orc");
        let id = g.nid();
        g.ents
            .push(Ent::new(id, EK::Mon(mi), "an orc".into(), 145, 563, 40));
        let i = g.ents.len() - 1;
        for _ in 0..30 {
            g.ents[i].notice_t = 0.0;
            assert!(!g.notices(i, 5.0), "unseen at five paces in the dark");
        }
        g.pl.lamp_off = false;
        assert_eq!(g.deep_lit(), Some(true), "the lantern gives one away");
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
