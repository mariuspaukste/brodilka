//! Magic weapons and armour, as in Ultima Online: the fiercer creatures, and
//! the strongboxes of the Undercroft and the chests dug up with treasure
//! maps, sometimes give up arms with a virtue worked into them. A weapon's
//! virtue adds to every blow (of ruin, of might, of force, of power, of
//! vanquishing); armour's and a shield's adds to its armour (of defence, of
//! guarding, of hardening, of fortification, of invulnerability). They are
//! worth much more to a merchant.
use super::*;

pub const WEAPON_WORDS: [&str; 6] = ["", "ruin", "might", "force", "power", "vanquishing"];
pub const ARMOUR_WORDS: [&str; 6] = [
    "",
    "defence",
    "guarding",
    "hardening",
    "fortification",
    "invulnerability",
];

/// What a magic weapon or armour may be.
pub const MAGIC_WEAPONS: &[&str] = &[
    "dagger",
    "katana",
    "broadsword",
    "longsword",
    "mythrilsword",
    "mace",
    "warhammer",
    "greataxe",
    "bow",
    "longbow",
];
pub const MAGIC_ARMOUR: &[&str] = &[
    "leather",
    "furmantle",
    "ringmail",
    "chainmail",
    "mythrilmail",
    "platemail",
    "buckler",
    "heater",
];

/// Damage a weapon's virtue adds to each blow.
pub fn magic_dmg(tier: u8) -> i32 {
    [0, 1, 3, 5, 7, 9][tier.min(5) as usize]
}

/// Armour a piece's virtue adds.
pub fn magic_ar(tier: u8) -> i32 {
    3 * tier.min(5) as i32
}

/// The word of a magic item's virtue, if it has one.
pub fn virtue(it: &Item) -> Option<&'static str> {
    if it.magic == 0 {
        return None;
    }
    let t = it.magic.min(5) as usize;
    match it.def().k {
        K::Weapon => Some(WEAPON_WORDS[t]),
        K::Armor | K::Shield => Some(ARMOUR_WORDS[t]),
        _ => None,
    }
}

impl Game {
    /// A magic weapon or piece of armour of up to `max` tier.
    pub(crate) fn magic_item(&mut self, max: u8) -> Item {
        let id = if self.rng.chance(0.5) {
            *self.rng.pick(MAGIC_WEAPONS)
        } else {
            *self.rng.pick(MAGIC_ARMOUR)
        };
        let mut it = Item::new(item_idx(id), 1);
        // the higher tiers come more rarely
        let mut t = 1u8;
        while t < max.min(5) && self.rng.chance(0.45) {
            t += 1;
        }
        it.magic = t;
        self.maybe_curse(&mut it, false);
        it
    }

    /// What a slain creature of this fame may carry of magic arms.
    pub(crate) fn magic_drop(&mut self, fame: i32) -> Option<Item> {
        if fame < 150 {
            return None;
        }
        let chance = (fame as f32 / 4000.0).clamp(0.04, 0.45);
        if !self.rng.chance(chance) {
            return None;
        }
        let max = (1 + fame / 500).clamp(1, 5) as u8;
        Some(self.magic_item(max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_arms_strike_harder_and_ward_better_and_keep() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let mut sword = Item::new(item_idx("longsword"), 1);
        sword.magic = 5;
        assert_eq!(sword.label(), "longsword of vanquishing");
        let mut plate = Item::new(item_idx("platemail"), 1);
        let plain = plate.ar();
        plate.magic = 4;
        assert_eq!(plate.ar(), plain + 12);
        assert!(plate.label().ends_with("of fortification"));
        assert!(plate.sell_price() > Item::new(item_idx("platemail"), 1).sell_price());
        // saved and loaded with their virtue
        g.pl.add(sword.clone());
        g.pl.add(plate.clone());
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert!(h
            .pl
            .pack
            .iter()
            .any(|i| i.magic == 5 && i.def().id == "longsword"));
        assert!(h
            .pl
            .pack
            .iter()
            .any(|i| i.magic == 4 && i.def().id == "platemail"));
        // a dragon is good for one now and then
        let n = (0..400).filter_map(|_| g.magic_drop(2500)).count();
        assert!(n > 60 && n < 250, "{n}");
        assert!(g.magic_drop(20).is_none());
    }
}
