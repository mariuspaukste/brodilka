//! Treasure maps, as in Ultima Online.
//!
//! The strong creatures of the land (an orc lord, a troll, a lich, a dragon,
//! a dacoit chief and the like) now and then carry a tattered map. Read from
//! the pack, it shows a spot in the realm where the player stands, marked on
//! the big map and in the journal. Stand there with a pickaxe and dig (the
//! journal's Dig button, or use the pickaxe from the pack): a chest comes up
//! out of the earth, full of gold and gems and things of worth, and what
//! guards it comes up too. A map's level (1-3) says how rich, and how
//! guarded. One map is followed at a time.
use super::*;

/// the chest's name, which also tells the renderer to draw a chest
pub const CHEST: &str = "a treasure chest";
/// how near the spot one must stand to dig
const NEAR: f32 = 1.9;

impl Game {
    /// A map, now and then, from a strong creature.
    pub(crate) fn treasure_drop(&mut self, mi: usize) -> Vec<Item> {
        let d = &MONS[mi];
        if d.fame >= 100 && !d.domestic && self.rng.chance(0.08 + d.fame as f32 / 6000.0) {
            vec![Item::new(item_idx("tmap"), 1)]
        } else {
            vec![]
        }
    }

    /// The map read from the pack: a spot in this realm, far enough off.
    pub(crate) fn read_map(&mut self) {
        if let Some((x, y, _)) = self.quests.tmap {
            self.msg(
                &format!(
                    "Thou art already following a map: the spot lies to the {}.",
                    self.compass_to((x, y))
                ),
                C_SYS,
            );
            return;
        }
        let (px, py) = self.ents[0].tile();
        let realm = self.map.realm(px, py);
        if realm == R_VOID {
            self.msg(
                "The map shows nothing of the Void. Read it on the land.",
                C_WARN,
            );
            return;
        }
        let mut spots = vec![];
        for _ in 0..400 {
            let x = px + self.rng.range(-70, 70);
            let y = py + self.rng.range(-70, 70);
            let d = ((x - px).pow(2) + (y - py).pow(2)) as f32;
            if d < 30.0 * 30.0
                || !inb(x, y)
                || self.map.realm(x, y) != realm
                || !self.map.passable(x, y)
                || !self.map.reach[idx(x, y)]
                || self.map.guarded(x, y)
                || !self.map.outdoors(x, y)
                || !matches!(self.map.tile(x, y), T_GRASS | T_DIRT | T_SAND)
            {
                continue;
            }
            spots.push((x, y));
            if spots.len() > 20 {
                break;
            }
        }
        let Some(&at) = spots.first() else {
            self.msg("Thou canst make nothing of the map here.", C_WARN);
            return;
        };
        self.pl.take(item_idx("tmap"), 1);
        let level = 1 + (self.rng.f() * 3.0).min(2.99) as u8;
        self.quests.tmap = Some((at.0, at.1, level));
        let paces = (((at.0 - px).pow(2) + (at.1 - py).pow(2)) as f32)
            .sqrt()
            .round();
        self.msg(
            &format!(
                "The map shows a spot some {paces} paces to the {}, marked with a cross. Thou wilt need a pickaxe to dig.",
                self.compass_to(at)
            ),
            C_LORE,
        );
        self.touch_ui();
    }

    /// Standing where the map shows?
    pub fn at_treasure(&self) -> bool {
        self.quests
            .tmap
            .is_some_and(|(x, y, _)| self.ents[0].dist(x as f32, y as f32) <= NEAR)
    }

    /// Dig where the map shows: the chest, and its guardians.
    pub(crate) fn dig_treasure(&mut self) {
        let Some((x, y, level)) = self.quests.tmap else {
            self.msg("Thou hast no map to follow.", C_WARN);
            return;
        };
        if !self.at_treasure() {
            self.msg(
                &format!(
                    "This is not the spot. It lies to the {}.",
                    self.compass_to((x, y))
                ),
                C_WARN,
            );
            return;
        }
        let pick = item_idx("pickaxe");
        let armed = self.pl.weapon.as_ref().is_some_and(|w| w.id == pick);
        if self.pl.count(pick) == 0 && !armed {
            self.msg("Thou needest a pickaxe to dig.", C_WARN);
            return;
        }
        if self.pl.ghost {
            return;
        }
        self.quests.tmap = None;
        for k in 0..3 {
            let _ = k;
            self.sfx(sfx::S_MINE, x as f32, y as f32);
        }
        // the hoard
        let lv = level as i64;
        let gold = self.rng.range(150, 300) as i64 * lv + 100;
        let mut items = vec![];
        for _ in 0..(1 + level as usize * 2) {
            items.push(Item::new(
                item_idx(self.rng.pick(&GEMS)),
                self.rng.range(1, 3) as u32,
            ));
        }
        for _ in 0..level {
            let sp = self.rng.pick(&SPELLS).id;
            items.push(Item::new(item_idx(&format!("scroll_{sp}")), 1));
        }
        items.push(Item::new(
            item_idx("healpotion"),
            self.rng.range(1, 2 + level as i32) as u32,
        ));
        if level >= 2 {
            let w = *self
                .rng
                .pick(&["longsword", "warhammer", "longbow", "platemail", "heater"]);
            let mut it = Item::new(item_idx(w), 1);
            it.exc = self.rng.chance(0.5);
            items.push(it);
        }
        // the deeper the map, the stronger the virtue in what lies buried
        let it = self.magic_item((level + 1).min(5) as u8);
        items.push(it);
        let id = self.nid();
        self.lock_chest(id, 100 + 200 * level as i32);
        self.corpses.push(Corpse {
            id,
            x,
            y,
            name: CHEST.into(),
            items,
            gold,
            t: 900.0,
            player: false,
            size: 1.0,
            color: 0x6a4628ff,
            look: None,
            dir8: 3,
            age: 10.0,
        });
        self.msg(
            "Thy pickaxe strikes wood. Thou haulest up a chest bound in iron, and the earth about it stirs!",
            C_LORE,
        );
        self.sfx(sfx::S_CREAK, x as f32, y as f32);
        // its guardians
        let guards: &[&str] = match (level, self.map.realm(x, y)) {
            (1, _) => &["skeleton", "skeleton"],
            (2, R_TROPICS) => &["dacoit", "dacoit", "dacoitchief"],
            (2, R_ROME) => &["brigand", "brigand", "barbarian"],
            (2, R_CHINA) => &["bandit", "bandit", "nomad"],
            (2, R_NORSE) => &["skeleton", "skeleton", "wolf"],
            (2, crate::world::R_ISLES) => &["corsair", "corsair"],
            (2, R_MARCH) => &["bonehound", "bonehound", "claysoldier"],
            (_, crate::world::R_ISLES) => &["corsair", "corsair", "corsairmate"],
            (_, R_MARCH) => &["stonewight", "claysoldier", "claysoldier", "bonehound"],
            (2, _) => &["skeleton", "zombie", "orc"],
            (_, R_TROPICS) => &["tiger", "dacoitchief", "dacoit", "dacoit"],
            (_, R_ROME) => &["barbarian", "barbarian", "brigand", "wolf"],
            (_, R_CHINA) => &["tiger", "bandit", "bandit", "nomad"],
            (_, R_NORSE) => &["troll", "skeleton", "skeleton", "skeleton"],
            _ => &["lich", "skeleton", "skeleton", "orclord"],
        };
        let me = self.ents[0].id;
        for (k, g) in guards.iter().enumerate() {
            let a = k as f32 / guards.len() as f32 * std::f32::consts::TAU;
            let (gx, gy) = (
                x + (a.cos() * 2.5).round() as i32,
                y + (a.sin() * 2.5).round() as i32,
            );
            let (gx, gy) = if self.map.passable(gx, gy) {
                (gx, gy)
            } else {
                (x, y)
            };
            let mi = mon_idx(g);
            let d = &MONS[mi];
            let nid = self.nid();
            let mut e = Ent::new(nid, EK::Mon(mi), d.name.to_string(), gx, gy, d.hp);
            e.combat.target = me;
            e.combat.provoked = true;
            if !d.caster.is_empty() {
                e.mana = 200;
                e.mmana = 200;
            }
            self.ents.push(e);
        }
        self.reward_quietly();
        self.touch_ui();
    }

    fn reward_quietly(&mut self) {
        self.pl.fame = (self.pl.fame + 60).min(15000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_leads_to_a_chest_and_its_guardians() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("tmap"), 1));
        g.read_map();
        let (x, y, level) = g.quests.tmap.expect("the map is read");
        assert!((1..=3).contains(&level));
        assert_eq!(g.pl.count(item_idx("tmap")), 0);
        assert!(
            g.tale_marks().iter().any(|m| (m.1, m.2) == (x, y)),
            "marked on the map"
        );
        assert!(g.tale_rows().iter().any(|r| r.0.contains("treasure")));
        // not here: told where
        g.dig_treasure();
        assert!(g.quests.tmap.is_some());
        // there, but no pickaxe
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        g.pl.weapon = None;
        g.dig_treasure();
        assert!(g.quests.tmap.is_some());
        // with one
        g.pl.add(Item::new(item_idx("pickaxe"), 1));
        let n = g.ents.len();
        g.dig_treasure();
        assert!(g.quests.tmap.is_none());
        let c = g.corpses.iter().find(|c| c.name == CHEST).expect("a chest");
        assert!(c.gold > 0 && !c.items.is_empty());
        assert!(g.ents.len() > n, "guardians rise");
        let me = g.ents[0].id;
        assert!(g.ents[n..].iter().all(|e| e.combat.target == me));
        // and a save keeps a map being followed
        g.pl.add(Item::new(item_idx("tmap"), 1));
        g.read_map();
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.quests.tmap, g.quests.tmap);
    }

    #[test]
    fn fish_is_cooked_by_a_fire_and_eaten_raw_away_from_one() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "woodsman", [0, 0, 0]);
        let fish = item_idx("fish");
        let cooked = item_idx("cookedfish");
        // away from a fire: eaten raw
        g.pl.add(Item::new(fish, 1));
        if !g.near_fire() {
            let k = g.pl.pack.iter().position(|it| it.id == fish).unwrap();
            let n = g.pl.count(fish);
            g.use_item(k);
            assert_eq!(g.pl.count(fish), n - 1);
            assert_eq!(g.pl.count(cooked), 0);
        }
        // by the forge: cooked (or burnt)
        let forge = (0..crate::world::N)
            .find(|&i| g.map.o[i] == O_FORGE)
            .map(|i| {
                (
                    (i % crate::world::W as usize) as i32,
                    (i / crate::world::W as usize) as i32,
                )
            })
            .expect("a forge");
        g.ents[0].x = forge.0 as f32;
        g.ents[0].y = (forge.1 + 1) as f32;
        assert!(g.near_fire());
        g.pl.add(Item::new(fish, 20));
        for _ in 0..20 {
            let k = g.pl.pack.iter().position(|it| it.id == fish).unwrap();
            g.use_item(k);
        }
        assert_eq!(g.pl.count(fish), 0);
        assert!(g.pl.count(cooked) >= 6, "most come off done");
        assert!(g.pl.skills[COOKING] > 0, "and the cook learns");
    }
}
