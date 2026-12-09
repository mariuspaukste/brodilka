//! Bounties: the guards of each realm's towns pay for the beasts and
//! brigands that trouble the roads. Ask a guard, and they set a bounty on
//! some creature of that realm: slay so many and come back to any guard for
//! the purse. One at a time; once claimed, another may be asked for. A
//! repeatable errand to give the wild a purpose between tales.
use super::*;

/// (creature, how many, gold for the lot, what the guard says of them)
const NORTH: &[(&str, u32, i64, &str)] = &[
    ("wolf", 6, 180, "Wolves have been at the farms' flocks."),
    (
        "spider",
        4,
        260,
        "Great spiders have been taking travellers in the deep woods.",
    ),
    ("orc", 6, 360, "The orcs are bold this season. Thin them."),
    (
        "orcarcher",
        4,
        320,
        "Orc archers shoot at the carts from the trees.",
    ),
    ("skeleton", 8, 300, "The graveyard will not keep its dead."),
    (
        "zombie",
        6,
        280,
        "The dead walk out of the graveyard. Put them back.",
    ),
    ("troll", 2, 420, "Trolls have come down from the hills."),
    (
        "mongbat",
        6,
        150,
        "Mongbats in the eaves of every barn. Clear them.",
    ),
];
const TROPICS: &[(&str, u32, i64, &str)] = &[
    (
        "tiger",
        2,
        380,
        "A tiger has taken goats at the edge of the jungle.",
    ),
    ("spider", 4, 260, "Spiders big as carts in the wet jungle."),
    ("slime", 5, 200, "Slimes in the wells. Burn them out."),
];
const DESERT: &[(&str, u32, i64, &str)] = &[
    (
        "scorpion",
        5,
        240,
        "Scorpions in the caravans' bedrolls. Kill them.",
    ),
    ("jackal", 8, 200, "Jackals worry the camels at night."),
];

const ROME: &[(&str, u32, i64, &str)] = &[
    (
        "barbarian",
        5,
        340,
        "Barbarians are camped under the Alps. The legate wants them gone.",
    ),
    (
        "brigand",
        5,
        260,
        "Brigands on the Via Appia. Make the road safe for honest folk.",
    ),
    (
        "wolf",
        5,
        160,
        "Wolves among the shepherds' flocks. Thin them out.",
    ),
];
const CHINA: &[(&str, u32, i64, &str)] = &[
    (
        "nomad",
        5,
        360,
        "Riders from the steppe shoot at the Wall's sentries. Drive them off.",
    ),
    (
        "bandit",
        5,
        260,
        "Bandits rob the silk carts in the hills. Bring them to justice.",
    ),
    (
        "tiger",
        2,
        380,
        "A tiger has been taking oxen in the southern woods.",
    ),
];

/// A bounty set: (creature id, wanted, slain so far, gold).
pub type Bounty = (String, u32, u32, i64);

impl Game {
    fn bounty_board(&self) -> &'static [(&'static str, u32, i64, &'static str)] {
        let (px, py) = self.ents[0].tile();
        match self.map.realm(px, py) {
            R_TROPICS => TROPICS,
            R_DESERT => DESERT,
            R_ROME => ROME,
            R_CHINA => CHINA,
            _ => NORTH,
        }
    }

    /// A guard asked for work: a bounty, or the purse for one done.
    pub(crate) fn ask_bounty(&mut self) {
        if let Some((id, want, got, gold)) = self.quests.bounty.clone() {
            let name = MONS[mon_idx(&id)].name;
            if got >= want {
                self.quests.bounty = None;
                self.pl.gold += gold;
                self.pl.fame = (self.pl.fame + 40).min(15000);
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    &format!("\"Well done.\" The guard counts out {gold} gold."),
                    C_GOLD,
                );
            } else {
                self.msg(
                    &format!("\"The bounty stands: {got} of {want}, {name} or its like. Come back when it is done.\""),
                    C_SYS,
                );
            }
            self.touch_ui();
            return;
        }
        let board = self.bounty_board();
        let (id, want, gold, why) = board[self.rng.range(0, board.len() as i32) as usize];
        self.quests.bounty = Some((id.to_string(), want, 0, gold));
        self.msg(
            &format!("\"{why} Slay {want} and there's {gold} gold in it for thee.\""),
            C_LORE,
        );
        self.touch_ui();
    }

    /// A creature slain by the player (or their beast): it counts toward
    /// the bounty if it is the one wanted.
    pub(crate) fn bounty_kill(&mut self, mi: usize) {
        let Some((id, want, got, _)) = self.quests.bounty.as_mut() else {
            return;
        };
        if MONS[mi].id != id.as_str() || *got >= *want {
            return;
        }
        *got += 1;
        let (g, w) = (*got, *want);
        if g == w {
            self.msg(
                "The bounty is done. Go back to a guard for thy purse.",
                C_GOOD,
            );
        } else {
            self.msg(&format!("Bounty: {g} of {w}."), C_SYS);
        }
    }

    /// The bounty's line and button for a guard's window.
    pub(crate) fn bounty_talk(&self) -> (Option<String>, (String, String)) {
        match &self.quests.bounty {
            None => (None, ("Ask for work".into(), "bounty".into())),
            Some((id, want, got, gold)) if got >= want => (
                Some(format!(
                    "\"Thou hast done it: {want} {}. {gold} gold is thine.\"",
                    plural_of(id)
                )),
                ("Claim the bounty".into(), "bounty".into()),
            ),
            Some((id, want, got, _)) => (
                Some(format!(
                    "\"The bounty on {}: {got} of {want}.\"",
                    plural_of(id)
                )),
                ("Ask about it".into(), "bounty".into()),
            ),
        }
    }
}

/// "wolves", "orc archers" and the like, for a creature id.
fn plural_of(id: &str) -> String {
    let n = MONS[mon_idx(id)].name;
    let n = n
        .trim_start_matches("a ")
        .trim_start_matches("an ")
        .trim_start_matches("the ");
    match n {
        "wolf" => "wolves".into(),
        "great spider" => "great spiders".into(),
        _ if n.ends_with('s') => n.to_string(),
        _ => format!("{n}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guard_sets_a_bounty_and_pays_it() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.ask_bounty();
        let (id, want, got, gold) = g.quests.bounty.clone().expect("a bounty");
        assert_eq!(got, 0);
        // the wrong creature does not count
        let other = if id == "wolf" { "rabbit" } else { "wolf" };
        g.bounty_kill(mon_idx(other));
        assert_eq!(g.quests.bounty.as_ref().unwrap().2, 0);
        for _ in 0..want + 2 {
            g.bounty_kill(mon_idx(&id));
        }
        assert_eq!(
            g.quests.bounty.as_ref().unwrap().2,
            want,
            "counted up to the mark"
        );
        // saved midway
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.quests.bounty, g.quests.bounty);
        let before = g.pl.gold;
        g.ask_bounty();
        assert_eq!(g.pl.gold, before + gold);
        assert!(g.quests.bounty.is_none());
        assert!(g.tale_rows().iter().all(|r| !r.0.starts_with("Bounty")));
    }
}
