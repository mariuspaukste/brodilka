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
    (
        "slime",
        5,
        160,
        "Slimes have come up out of the ditches. They take the lambs.",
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
        400,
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
const NYANZA: &[(&str, u32, i64, &str)] = &[
    (
        "crocodile",
        2,
        300,
        "Two jars and a cousin gone from the landing at Samaki. Thin out the crocodiles.",
    ),
    (
        "lioness",
        1,
        260,
        "A lioness has got into the way of coming over the wall by night. She must not.",
    ),
];
const MARCH: &[(&str, u32, i64, &str)] = &[
    (
        "bonehound",
        5,
        240,
        "The hounds are out on the road under the Ribs again. They were quiet when they had skins.",
    ),
    (
        "claysoldier",
        3,
        330,
        "Three men of clay have been seen on the south road, marching. Nobody told them to stop. Do.",
    ),
    (
        "stonewight",
        1,
        380,
        "Something got up in Ummat. It must be got to sit down.",
    ),
];
const ISLES: &[(&str, u32, i64, &str)] = &[
    ("corsair", 4, 280, "Some of the captain's people have stopped coming home. They sleep on the beaches, and rob us as well. It is not done."),
    ("crab", 5, 150, "The crabs have got at the biscuit. They are as big as the barrel now."),
    ("skeleton", 5, 240, "The Drowned Men walk at low water. One would like them to go back to being drowned."),
];

const HRIMLAND: &[(&str, u32, i64, &str)] = &[
    (
        "wolf",
        6,
        200,
        "The wolves have come down out of the pines, and are at the reindeer.",
    ),
    (
        "troll",
        2,
        420,
        "Trolls sit in the passes, and nobody has come over from the east since the first snow.",
    ),
];

/// What a creature asks of whoever goes after it, as `Game::mettle` has it.
/// (`examples/duel.rs` shows how newcomers fare against each.)
fn hardness(id: &str) -> u8 {
    match id {
        "tiger" | "troll" => 2,
        "spider" | "orc" | "orcarcher" | "scorpion" | "barbarian" | "nomad" | "bandit" => 1,
        _ => 0,
    }
}

/// A bounty set: (creature id, wanted, slain so far, gold).
pub type Bounty = (String, u32, u32, i64);

impl Game {
    fn bounty_board(&self) -> &'static [(&'static str, u32, i64, &'static str)] {
        let (px, py) = self.ents[0].tile();
        match self.map.realm(px, py) {
            R_TROPICS => TROPICS,
            R_DESERT | R_ERG => DESERT,
            R_ROME => ROME,
            R_CHINA => CHINA,
            R_NORSE => HRIMLAND,
            R_NYANZA => NYANZA,
            R_MARCH => MARCH,
            R_ISLES => ISLES,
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
        // what they may be trusted with, of what is to be found hereabouts
        // (and the first errand of all is never a pack of wolves)
        let mettle = self.mettle();
        let new = mettle == 0 && self.pl.fame < 80;
        let board = self.bounty_board();
        let mut may: Vec<_> = (board.iter())
            .filter(|b| {
                // (with a lich over them, even bones are no work for a
                // newcomer)
                !(new && b.0 == "wolf")
                    && self
                        .bounty_lair(b.0)
                        .is_some_and(|(_, bad)| hardness(b.0).max(bad as u8) <= mettle)
            })
            .collect();
        if may.is_empty() {
            may = board.iter().collect();
            may.sort_by_key(|b| hardness(b.0));
            may.truncate(1);
        }
        let (id, want, gold, why) = **self.rng.pick(&may);
        self.quests.bounty = Some((id.to_string(), want, 0, gold));
        let at = (self.bounty_lair(id))
            .map(|(at, _)| format!(" Look to the {}.", self.compass_to(at)))
            .unwrap_or_default();
        self.msg(
            &format!("\"{why} Slay {want} and there's {gold} gold in it for thee.{at}\""),
            C_LORE,
        );
        self.touch_ui();
    }
    /// It is not for them: another may be asked for.
    pub(crate) fn leave_bounty(&mut self) {
        if self.quests.bounty.take().is_some() {
            self.msg("\"As thou wilt. Somebody else shall see to it.\"", C_SYS);
            self.touch_ui();
        }
    }

    /// How far a guard trusts the player to come back alive: 0 for a
    /// newcomer, 1, or 2 for one who may be sent after trolls.
    pub(super) fn mettle(&self) -> u8 {
        let pl = &self.pl;
        let arm = [SWORDS, MACE, WRESTLING, ARCHERY, MAGERY]
            .map(|s| pl.sk(s))
            .into_iter()
            .fold(0.0, f32::max);
        let all = arm + pl.sk(TACTICS) / 3.0 + pl.mhp() as f32 / 4.0 + pl.ar() as f32 / 2.0;
        (all >= 95.0) as u8 + (all >= 125.0) as u8
    }
    /// The nearest place where such a creature lives without anything much
    /// worse beside it or on the way; or, if there is none, the nearest, and
    /// true.
    pub fn bounty_lair(&self, id: &str) -> Option<((i32, i32), bool)> {
        let (mi, (px, py)) = (mon_idx(id), self.ents[0].tile());
        let here = self.map.realm(px, py);
        (self.spawners.iter())
            .filter(|s| s.mon == mi && self.map.realm(s.x, s.y) == here)
            .map(|s| {
                // (nor any on the way there)
                let bad = self.spawners.iter().any(|o| {
                    let d = &MONS[o.mon];
                    let worse = !d.passive
                        && !d.domestic
                        && (d.hp > MONS[mi].hp.max(50) || hardness(d.id) > hardness(id));
                    let near = |x: i32, y: i32, r: i32| (o.x - x).pow(2) + (o.y - y).pow(2) < r * r;
                    worse
                        && (near(s.x, s.y, 16)
                            || (3..=10).any(|k| {
                                near(px + (s.x - px) * k / 10, py + (s.y - py) * k / 10, 16)
                            }))
                });
                ((s.x, s.y), bad)
            })
            .min_by_key(|&((x, y), bad)| (bad, (x - px).pow(2) + (y - py).pow(2)))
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
        let ask = "quest:bounty".to_string();
        match &self.quests.bounty {
            None => (None, ("Ask for work".into(), ask)),
            Some((id, want, got, gold)) if got >= want => (
                Some(format!(
                    "\"Thou hast done it: {want} {}. {gold} gold is thine.\"",
                    plural_of(id)
                )),
                ("Claim the bounty".into(), ask),
            ),
            Some((id, want, got, _)) => {
                let at = (self.bounty_lair(id))
                    .map(|(at, _)| format!(" Look to the {}.", self.compass_to(at)))
                    .unwrap_or_default();
                (
                    Some(format!(
                        "\"The bounty on {}: {got} of {want}.{at}\"",
                        plural_of(id)
                    )),
                    ("It is not for me".into(), "quest:nobounty".into()),
                )
            }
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
        // as the player does it, by the button in a guard's window
        let i = g.teller(V_GUARD).unwrap_or_else(|| {
            let i = g.ents.iter().position(|e| {
                let (x, y) = e.home;
                e.k == EK::Npc(V_GUARD) && g.map.trade_town(x, y) == Some(crate::economy::TOWN)
            });
            i.expect("a guard")
        });
        let (x, y) = g.ents[i].tile();
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32 + 1.0);
        let press = |g: &mut Game| {
            let (_, asks) = g.quest_talk(i, V_GUARD);
            g.ui_cmd(&asks[0].1);
        };
        press(&mut g);
        assert!(g.quests.bounty.is_some(), "the button does nothing");
        press(&mut g);
        assert!(g.quests.bounty.is_none(), "it can be left");
        press(&mut g);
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
        press(&mut g);
        assert_eq!(g.pl.gold, before + gold);
        assert!(g.quests.bounty.is_none());
        assert!(g.tale_rows().iter().all(|r| !r.0.starts_with("Bounty")));
    }

    #[test]
    fn a_newcomer_is_not_sent_after_trolls() {
        for who in ["warrior", "mage", "rogue", "ranger"] {
            let mut g = Game::new(640);
            g.create("New", false, 0, who, [0, 0, 0]);
            let mut asked = std::collections::BTreeSet::new();
            for _ in 0..60 {
                g.quests.bounty = None;
                g.ask_bounty();
                asked.insert(g.quests.bounty.clone().unwrap().0);
            }
            assert!(asked.iter().all(|id| hardness(id) == 0), "{who}: {asked:?}");
            assert!(asked.len() >= 2, "{who}: {asked:?}");
            // one who has been about is trusted with worse
            g.pl.skills[SWORDS] = 900;
            g.pl.skills[TACTICS] = 800;
            g.pl.str_ = 80;
            for _ in 0..60 {
                g.quests.bounty = None;
                g.ask_bounty();
                asked.insert(g.quests.bounty.clone().unwrap().0);
            }
            assert!(asked.contains("troll"), "{asked:?}");
        }
    }

    #[test]
    fn a_healer_mends_the_poor_for_nothing() {
        let mut g = Game::new(640);
        g.create("New", false, 0, "warrior", [0, 0, 0]);
        let i = (g.ents.iter())
            .position(|e| e.k == EK::Npc(V_HEALER))
            .unwrap();
        let (x, y) = g.ents[i].tile();
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32 + 1.0);
        g.pl.pack.clear();
        g.pl.gold = 3;
        g.ents[0].hp = 10;
        g.ui_cmd("tend");
        assert_eq!((g.ents[0].hp, g.pl.gold), (g.ents[0].mhp, 3));
        assert_eq!(g.pl.count(item_idx("bandage")), 6);
        g.pl.gold = 500;
        g.ents[0].hp = 10;
        g.ui_cmd("tend");
        assert!(g.ents[0].hp == g.ents[0].mhp && g.pl.gold < 500);
        assert_eq!(g.pl.count(item_idx("bandage")), 6);
    }
}
