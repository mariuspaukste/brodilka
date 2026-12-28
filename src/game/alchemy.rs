//! Alchemy, as in Ultima Online: grind reagents in a mortar and pestle into
//! potions. Use the mortar from the pack for its window; the skill decides
//! whether a mixture takes or curdles (what went into it is spent either way),
//! and rises with brewing, fastest at the edge of what the brewer can do. By a
//! cauldron it goes better.
//!
//! **Six mixtures everybody knows**: heal (ginseng and garlic), cure, mana (blue),
//! nightsight (green: for about a night the dark thins, as if one's eyes were a
//! cat's), poison, and the purple that is thrown (`game/blast.rs`).
//!
//! **Seven are to be found out.** Put up to three things into the mortar and
//! grind them. If that is a mixture, one has it from then on (`Pl::recipes`); if
//! not, there is something to learn from the smell of it: how many of what went
//! in belong together. They want more than reagents: pepper, tea, salt, wine,
//! emberspice and moonpetals, that come from the other side of the world. And
//! some things do not like to be ground.
//!
//! **The alchemists** of the trading towns sell reagents and what has been brewed
//! there, buy what others brew, and teach, each of them two mixtures. They put up
//! a card for whatever the town is short of, and pay over the price for it. All
//! that is on the towns' books (`economy.rs`: herbs, potions): a fever makes
//! draughts dear, a blight in the hills makes herbs so, and what one brings in
//! is there the next day, and cheaper.
use super::*;
use crate::economy::{self, DUSKHOLD, KANAK, POTIONS, ROMA, SAMAKI, TOWN, VELA, ZAFARAN};
use crate::sim::Sim;

/// (potion, what goes into it, the skill ×10 where it starts to be possible)
pub const BREWS: &[(&str, &[&str], i32)] = &[
    ("healpotion", &["gi", "ga"], 0),
    ("manapotion", &["bp", "ns"], 200),
    ("nightsight", &["mr", "ss"], 300),
    ("curepotion", &["ga", "ss"], 100),
    ("poisonpotion", &["ns", "ns"], 250),
    // the purple, as in Ultima Online: sulphurous ash ground fine and
    // sealed in glass (`game/blast.rs`)
    ("explopotion", &["sa", "sa", "sa"], 350),
    // and those that have to be found out, or paid for
    ("swiftness", &["bm", "bm", "tea"], 300),
    ("strength", &["mr", "mr", "pepper"], 350),
    ("stoneskin", &["bp", "mr", "salt"], 450),
    ("greaterheal", &["gi", "ga", "moonpetal"], 500),
    ("silvertongue", &["gi", "bp", "wine"], 500),
    ("unseen", &["bm", "ns", "ss"], 550),
    ("foresight", &["ns", "emberspice", "moonpetal"], 650),
];
/// how many of them everybody knows
pub const COMMON: usize = 6;
/// what each does; and what is said of those one has not got yet
const DOES: [(&str, &str); 13] = [
    ("closes wounds", ""),
    ("gives back mana", ""),
    ("thins the dark, for a night", ""),
    ("cleans the blood of poison", ""),
    ("goes on a blade", ""),
    ("is thrown", ""),
    (
        "quickens the arm, for two minutes",
        "It is for people who are late. There is a leaf in it, that one drinks.",
    ),
    (
        "one strikes harder, for three minutes",
        "Two of the same root; and something that makes one sneeze.",
    ),
    (
        "armour, for two minutes and a half",
        "The sea has been in it twice.",
    ),
    (
        "closes deep wounds",
        "As the red one: but there is something in it that opens at night.",
    ),
    (
        "everything is a little cheaper, for five minutes",
        "One root, one stone; and one glass, for the talking.",
    ),
    (
        "one is not there",
        "Three things that grow, or are spun, where nobody looks.",
    ),
    (
        "shows where a load would fetch most",
        "It wants the desert, and the moon, and something that one ought not to eat.",
    ),
];
/// What may go into the mortar.
pub const MIXABLE: [&str; 14] = [
    "ga",
    "gi",
    "mr",
    "ns",
    "bm",
    "bp",
    "ss",
    "sa",
    "salt",
    "pepper",
    "tea",
    "wine",
    "emberspice",
    "moonpetal",
];
/// Where the alchemists are, and the two mixtures each will teach.
pub const SHOPS: [(usize, [usize; 2]); 8] = [
    (0, [6, 8]),
    (VELA, [6, 10]),
    (TOWN, [7, 9]),
    (DUSKHOLD, [7, 11]),
    (KANAK, [7, 10]),
    (ROMA, [8, 10]),
    (ZAFARAN, [12, 7]),
    (SAMAKI, [11, 6]),
];
/// seconds a nightsight potion lasts: about a night
pub const NIGHTSIGHT: f32 = 220.0;

/// What a potion does for a while (`Pl::tonics`): its potion, the seconds of it,
/// what is said when it begins and when it is over.
pub const STRONG: usize = 0;
pub const SWIFT: usize = 1;
pub const STONE: usize = 2;
pub const SILVER: usize = 3;
pub const TONICS: usize = 4;
const TONIC: [(&str, f32, &str, &str); TONICS] = [
    ("strength", 180.0, "It goes down like a hot brick. Thou couldst lift an ox. Thou shouldst not.", "The strength goes out of thine arms."),
    ("swiftness", 120.0, "Everything has become rather slow, and very clear.", "The world catches up with thee."),
    ("stoneskin", 150.0, "Thy skin goes grey, and creaks a little at the elbows.", "Thou art soft again, all over."),
    ("silvertongue", 300.0, "It tastes of nothing. It is the best nothing that thou hast ever tasted; and thou couldst say so for an hour.", "Thou hearest thyself say \"um\"."),
];

/// The card in an alchemist's window: the town, the day it was put up, the potion
/// (its place in `BREWS`), how many, and what is paid for each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub town: usize,
    pub what: usize,
    pub n: u32,
    pub pay: i64,
}

impl Pl {
    /// Does one know the mixture for this?
    pub fn knows(&self, k: usize) -> bool {
        k < COMMON || self.recipes >> k & 1 == 1
    }
    pub fn tonic(&self, k: usize) -> bool {
        self.tonics[k] > 0.0
    }
}

impl Game {
    /// The chance of a brew wanting `min`, for the player's skill; by a
    /// cauldron it is better.
    pub fn brew_chance(&self, min: i32) -> f32 {
        let c = (self.pl.skills[ALCHEMY] - min + 350) as f32 / 500.0;
        if c <= 0.0 {
            return 0.0;
        }
        (c + if self.at_cauldron() { 0.12 } else { 0.0 }).clamp(0.0, 0.98)
    }
    /// Is there a cauldron to work at?
    pub fn at_cauldron(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        (-3..=3).any(|dy| {
            (-3..=3).any(|dx| {
                inb(x + dx, y + dy) && self.map.obj(x + dx, y + dy) == crate::world::O_CAULDRON
            })
        })
    }
    /// How many more of an ingredient are in the pack than in the mortar.
    fn spare(&self, id: &str) -> usize {
        let used = self.pl.mortar.iter().filter(|m| **m == id).count();
        (self.pl.count(item_idx(id)) as usize).saturating_sub(used)
    }
    /// Can one of these be made of what is in the pack? How many?
    pub fn brews_left(&self, regs: &[&str]) -> u32 {
        (regs.iter())
            .map(|r| {
                let each = regs.iter().filter(|q| q == &r).count() as u32;
                self.pl.count(item_idx(r)) as u32 / each
            })
            .min()
            .unwrap_or(0)
    }

    /// Grind and mix so many of a potion one knows how to make.
    pub(crate) fn brew(&mut self, id: &str, n: u32) {
        let Some(k) = BREWS.iter().position(|b| b.0 == id) else {
            return;
        };
        let (_, regs, min) = BREWS[k];
        if self.pl.ghost || !self.pl.knows(k) {
            return;
        }
        if self.pl.count(item_idx("mortar")) == 0 {
            self.msg("Thou needest a mortar and pestle.", C_WARN);
            return;
        }
        let n = n.min(self.brews_left(regs));
        if n == 0 {
            self.msg("Thou hast not what goes into that.", C_WARN);
            return;
        }
        if self.brew_chance(min) <= 0.0 {
            self.msg("Thou hast no idea how to make that.", C_WARN);
            return;
        }
        let mut got = 0;
        for _ in 0..n {
            let chance = self.brew_chance(min);
            for r in regs {
                self.pl.take(item_idx(r), 1);
            }
            // the edge of one's art teaches most
            self.gain(ALCHEMY, chance < 0.95);
            got += self.rng.chance(chance) as u32;
        }
        self.sfx_me(sfx::S_MINE);
        if got > 0 {
            let it = Item::new(item_idx(id), got);
            let what = it.label();
            self.pl.add(it);
            let lost = match n - got {
                0 => String::new(),
                m => format!(" ({m} curdled.)"),
            };
            self.msg(
                &format!("You grind, and mix, and pour: {what}.{lost}"),
                C_GOOD,
            );
        } else {
            self.msg("The mixture curdles. You toss it out.", C_WARN);
        }
        self.touch_ui();
    }

    /// One more thing into the mortar; or all of it out again.
    pub(crate) fn mortar_add(&mut self, id: &str) {
        let Some(id) = MIXABLE.iter().find(|m| **m == id) else {
            return;
        };
        if self.pl.mortar.len() < 3 && self.spare(id) > 0 {
            self.pl.mortar.push(id);
        }
        self.touch_ui();
    }
    pub(crate) fn mortar_empty(&mut self) {
        self.pl.mortar.clear();
        self.touch_ui();
    }
    /// Grind whatever is in it, and see.
    pub(crate) fn grind(&mut self) {
        let mut mix = std::mem::take(&mut self.pl.mortar);
        self.touch_ui();
        if self.pl.ghost || mix.len() < 2 || self.pl.count(item_idx("mortar")) == 0 {
            return;
        }
        mix.sort_unstable();
        let sorted = |v: &[&'static str]| {
            let mut v = v.to_vec();
            v.sort_unstable();
            v
        };
        let have = |g: &Game, id: &str| {
            g.pl.count(item_idx(id)) as usize >= mix.iter().filter(|m| **m == id).count()
        };
        if !mix.iter().all(|m| have(self, m)) {
            return;
        }
        if let Some(k) = BREWS.iter().position(|b| sorted(b.1) == mix) {
            let (id, _, min) = BREWS[k];
            let name = ITEMS[item_idx(id)].name;
            if self.brew_chance(min) <= 0.0 {
                // (nothing is spent: one sees that much)
                self.msg(
                    "There is something in this. It moves. But thou hast not the hand for it yet, and tippest it back.",
                    C_GOLD,
                );
                return;
            }
            if !self.pl.knows(k) {
                self.pl.recipes |= 1 << k;
                self.msg(&format!("It clears, all at once, from the bottom up. Thou hast found out how one makes a {name}!"), C_GOLD);
                self.sfx_me(sfx::S_GAIN);
                self.gain(ALCHEMY, true);
            }
            self.brew(id, 1);
            return;
        }
        for m in &mix {
            self.pl.take(item_idx(m), 1);
        }
        self.gain(ALCHEMY, self.pl.skills[ALCHEMY] < 400);
        self.sfx_me(sfx::S_MINE);
        // sulphur does not like to be ground with just anything
        if mix.contains(&"sa") && self.rng.chance(0.3) {
            let n = self.rng.range(2, 6);
            let p = self.pm();
            p.hp = (p.hp - n).max(1);
            let (x, y) = (p.x, p.y);
            self.float(x, y, &format!("-{n}"), 0xff7050ff);
            self.msg(
                "BANG. Thou hast now rather less in the way of eyebrows.",
                C_WARN,
            );
            return;
        }
        // the nearest to it of what one does not know
        let like = |b: &[&str]| {
            let mut left = b.to_vec();
            mix.iter()
                .filter(|m| match left.iter().position(|l| l == *m) {
                    Some(i) => {
                        left.remove(i);
                        true
                    }
                    None => false,
                })
                .count()
        };
        let near = (COMMON..BREWS.len())
            .filter(|&k| !self.pl.knows(k))
            .map(|k| like(BREWS[k].1))
            .max()
            .unwrap_or(0);
        self.msg(
            match (near, mix.len()) {
                (0, _) => "It is mud. It was always going to be mud: there is nothing in that which belongs with anything.",
                (1, _) => "It goes brown, and sulks. One of those is good for something; but not in this company.",
                (_, 2) => "It nearly turns. Those two belong together; and there is something wanting.",
                _ => "It nearly turns! It goes clear, and thinks better of it. Two of those belong together; and the third is a mistake.",
            },
            if near >= 2 { C_GOLD } else { C_SYS },
        );
    }

    /// A bundle from the hills, sorted on the table.
    pub(crate) fn sort_herbs(&mut self) {
        if !self.pl.take(item_idx("herbs"), 1) {
            return;
        }
        let n = 6 + self.pl.skills[ALCHEMY] / 250;
        let mut got: Vec<(&str, u32)> = vec![];
        for _ in 0..n {
            let id = *self.rng.pick(&["ga", "gi", "mr", "ns", "bm"]);
            match got.iter_mut().find(|g| g.0 == id) {
                Some(g) => g.1 += 1,
                None => got.push((id, 1)),
            }
        }
        let mut said = vec![];
        for (id, n) in got {
            let it = Item::new(item_idx(id), n);
            said.push(it.label());
            self.pl.add(it);
        }
        self.msg(
            &format!("You sort the bundle: {}; and some grass.", said.join(", ")),
            C_GOOD,
        );
        self.touch_ui();
    }

    // ------------------------------------------------------------ to drink

    /// One of the new ones. (True if it was drunk.)
    fn quaff(&mut self, id: &str) -> bool {
        if self.pl.ghost {
            return false;
        }
        if self.pl.potion_cd > 0.0 {
            self.msg("Thou must wait before drinking another potion.", C_WARN);
            return false;
        }
        if !self.pl.take(item_idx(id), 1) {
            return false;
        }
        self.pl.potion_cd = 8.0;
        self.sfx_me(sfx::S_GULP);
        self.touch_ui();
        true
    }
    pub(crate) fn drink_tonic(&mut self, id: &str) {
        let Some(k) = TONIC.iter().position(|t| t.0 == id) else {
            return;
        };
        if self.quaff(id) {
            self.pl.tonics[k] = TONIC[k].1;
            self.msg(TONIC[k].2, C_GOOD);
        }
    }
    /// They wear off.
    pub(crate) fn tonics_tick(&mut self, dt: f32) {
        for k in 0..TONICS {
            if self.pl.tonics[k] > 0.0 {
                self.pl.tonics[k] -= dt;
                if self.pl.tonics[k] <= 0.0 {
                    self.pl.tonics[k] = 0.0;
                    self.msg(TONIC[k].3, C_SYS);
                    self.touch_ui();
                }
            }
        }
    }
    pub(crate) fn drink_greater(&mut self) {
        if !self.quaff("greaterheal") {
            return;
        }
        let amt = self.rng.range(45, 65);
        let p = self.pm();
        let healed = amt.min(p.mhp - p.hp);
        p.hp += healed;
        let (x, y) = (p.x, p.y);
        self.float(x, y, &format!("+{healed}"), 0x70ff90ff);
    }
    pub(crate) fn drink_unseen(&mut self) {
        if self.quaff("unseen") {
            self.vanish("Thou lookest at thy hand; and there is a wall there. Walk softly.");
        }
    }
    /// Where a load bought here would fetch most: what a merchant would give an
    /// arm to know.
    pub(crate) fn drink_foresight(&mut self) {
        let Some(t) = self.trade_town() else {
            self.msg(
                "One sees what the nearest market will do. There is none near.",
                C_WARN,
            );
            return;
        };
        if !self.quaff("foresight") {
            return;
        }
        let e = &self.sim.economy;
        let mut best: Vec<(f32, usize, usize)> = vec![];
        for g in (0..economy::GOODS).filter(|&g| economy::deals(t, g)) {
            // (there has to be some of it to buy)
            if e.towns[t].store[g] < 1.0 {
                continue;
            }
            let to = (0..economy::TOWNS)
                .filter(|&o| o != t && economy::there(o) && economy::deals(o, g))
                .filter(|&o| economy::region_of(o) == economy::region_of(t) && !e.shut[o])
                .map(|o| (e.towns[o].price[g] / e.towns[t].price[g].max(0.01), g, o))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            best.extend(to);
        }
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        let said: Vec<String> = (best.iter().take(3))
            .map(|&(k, g, o)| {
                format!(
                    "{} in {}, at {:.1} times what it is here",
                    economy::GOOD_NAMES[g],
                    economy::name(o),
                    k
                )
            })
            .collect();
        self.msg(
            &format!(
                "Thine eyes go out like lamps; and thou seest scales, a long way off. {}.",
                said.join("; ")
            ),
            C_GOLD,
        );
    }

    // -------------------------------------------------------- the alchemists

    /// The town whose alchemist this is.
    fn alchemist_of(&self, i: usize) -> Option<usize> {
        if self.ents[i].k != EK::Npc(V_ALCHEMIST) {
            return None;
        }
        let (x, y) = self.ents[i].home;
        self.map.trade_town(x, y)
    }
    /// The potions an alchemist is known for, and sells.
    pub fn known_for(&self, i: usize) -> Vec<&'static str> {
        let t = self.alchemist_of(i);
        (SHOPS.iter().filter(|s| Some(s.0) == t))
            .flat_map(|s| s.1.map(|k| BREWS[k].0))
            .collect()
    }
    /// What an alchemist will teach: the mixture, and the price of it.
    pub fn teaches(&self, i: usize) -> Vec<(usize, i64)> {
        let Some(t) = self.alchemist_of(i) else {
            return vec![];
        };
        (SHOPS
            .iter()
            .find(|s| s.0 == t)
            .map_or([7, 9], |s| s.1)
            .into_iter())
        .filter(|&k| !self.pl.knows(k))
        .map(|k| (k, ITEMS[item_idx(BREWS[k].0)].price as i64 * 5))
        .collect()
    }
    /// The card in the window, if it has not been done.
    pub fn card(&self, i: usize) -> Option<Card> {
        let town = self.alchemist_of(i)?;
        let day = Sim::day(self.time);
        // (a new one every three days; at once, if the last was brought)
        let round = (day + town as i64) / 3;
        if self.pl.carded.contains(&(town, round)) {
            return None;
        }
        let lot = |salt: i32| crate::world::hash(round as i32, salt, town as u32 ^ 0xa1c4);
        // (what they ask for is what can be made by somebody with a mortar)
        let kinds = [0usize, 3, 1, 2, 0, 3, 7, 9];
        let most = if self.pl.skills[ALCHEMY] >= 500 { 8 } else { 6 };
        let what = kinds[(lot(1) * most as f32) as usize % most];
        let price = ITEMS[item_idx(BREWS[what].0)].price as f32;
        // (the shorter the town is of them, the better it pays)
        let e = &self.sim.economy;
        let dear =
            (e.towns[town].price[POTIONS] / economy::book().cost[town][POTIONS]).clamp(0.7, 2.6);
        Some(Card {
            town,
            what,
            n: 3 + (lot(2) * 4.0) as u32,
            pay: (price * (0.75 + 0.35 * dear)).round() as i64,
        })
    }
    /// What there is to ask an alchemist, and what they have to say first.
    pub fn alchemy_asks(&self, i: usize) -> (Vec<String>, Vec<(String, String)>) {
        let (mut lines, mut asks) = (vec![], vec![]);
        let id = self.ents[i].id;
        if let Some(c) = self.card(i) {
            let one = Item::new(item_idx(BREWS[c.what].0), c.n).label();
            lines.push(format!(
                "There is a card in the window: \"WANTED: {one}. {} gp each.\"",
                c.pay
            ));
            asks.push((
                format!("Wanted: {one} · {} gp", c.pay * c.n as i64),
                format!("card:{id}"),
            ));
        }
        for (k, gp) in self.teaches(i) {
            let name = ITEMS[item_idx(BREWS[k].0)].name;
            asks.push((
                format!("Learn: {name} · {gp} gp"),
                format!("learnmix:{id}:{k}"),
            ));
        }
        (lines, asks)
    }
    pub(crate) fn bring_card(&mut self, id: u32) {
        let Some(i) = self.find(id).filter(|&i| self.within_reach(i)) else {
            return;
        };
        let Some(c) = self.card(i) else { return };
        let d = item_idx(BREWS[c.what].0);
        let have = self.pl.count(d) as u32;
        if have < c.n || !self.pl.take(d, c.n) {
            let has = match have {
                0 => "not one".to_string(),
                n => format!("only {n}"),
            };
            let what = Item::new(d, c.n).label();
            self.msg(&format!("\"{what}, at {} gold each; and the town would bless thee. Thou hast {has}. There is the cauldron.\"", c.pay), C_SYS);
            return;
        }
        let round = (Sim::day(self.time) + c.town as i64) / 3;
        self.pl.carded.retain(|p| p.0 != c.town);
        self.pl.carded.push((c.town, round));
        let gold = c.pay * c.n as i64;
        self.pl.gold += gold;
        // (it goes on the town's shelf; the gold for it is the town's too)
        if let Some((g, size)) = economy::good_of(&ITEMS[d]) {
            self.sim.economy.trade(c.town, g, size * c.n as f32);
        }
        self.pl.karma += 10;
        self.gain(ALCHEMY, true);
        self.sfx_me(sfx::S_COIN);
        self.msg(&format!("\"Every one of them clear! I could kiss thee. I shall not.\" You are paid {gold} gold."), C_GOLD);
        self.touch_ui();
    }
    pub(crate) fn learn_mix(&mut self, id: u32, k: usize) {
        let Some(i) = self.find(id).filter(|&i| self.within_reach(i)) else {
            return;
        };
        let Some(&(_, gp)) = self.teaches(i).iter().find(|t| t.0 == k) else {
            return;
        };
        if self.pl.gold < gp {
            self.msg(
                "\"I had to buy it too,\" says the alchemist. Thou hast not the gold.",
                C_WARN,
            );
            return;
        }
        self.pl.gold -= gp;
        self.pl.recipes |= 1 << k;
        let (pot, regs, _) = BREWS[k];
        let of: Vec<&str> = regs.iter().map(|r| ITEMS[item_idx(r)].name).collect();
        self.sfx_me(sfx::S_COIN);
        self.msg(
            &format!(
                "The alchemist writes it down, reads it over, and eats the pen: {}: {}.",
                ITEMS[item_idx(pot)].name,
                of.join(", ")
            ),
            C_GOLD,
        );
        self.touch_ui();
    }
    fn within_reach(&self, i: usize) -> bool {
        self.ents[i].dist(self.ents[0].x, self.ents[0].y) < 6.0
    }

    /// The mortar's window.
    pub(crate) fn alchemy_window(&self) -> crate::ui::WinJ {
        use crate::ui::{icon, Row, WinJ};
        let pl = &self.pl;
        let mut w = WinJ::new("alchemy", "Alchemy");
        let found = (COMMON..BREWS.len()).filter(|&k| pl.knows(k)).count();
        w.head.push(format!(
            "Alchemy {:.1} · {found} of {} secret mixtures found{}",
            pl.sk(ALCHEMY),
            BREWS.len() - COMMON,
            if self.at_cauldron() {
                " · there is a cauldron here: it goes better"
            } else {
                ""
            }
        ));
        let on: Vec<String> = (0..TONICS)
            .filter(|&k| pl.tonic(k))
            .map(|k| {
                format!(
                    "{}: {} s",
                    ITEMS[item_idx(TONIC[k].0)].name,
                    pl.tonics[k].ceil()
                )
            })
            .collect();
        if !on.is_empty() {
            w.head.push(format!("In thy blood: {}.", on.join(", ")));
        }
        w.tabs.push(("Recipes".into(), "alch:0".into(), !pl.mixing));
        w.tabs
            .push(("Mix something".into(), "alch:1".into(), pl.mixing));
        if pl.mixing {
            let names: Vec<&str> = pl.mortar.iter().map(|m| ITEMS[item_idx(m)].name).collect();
            w.head.push(if names.is_empty() {
                "The mortar is empty. Put in two things, or three, and grind.".into()
            } else {
                format!("In the mortar: {}.", names.join(" + "))
            });
            if names.len() >= 2 {
                w.foot("Grind it", "grind");
            }
            if !names.is_empty() {
                w.foot("Tip it out", "mortar:");
            }
            let mut any = false;
            for id in MIXABLE {
                let n = self.spare(id);
                if pl.count(item_idx(id)) == 0 {
                    continue;
                }
                any = true;
                let d = &ITEMS[item_idx(id)];
                let mut r = Row::new(&icon(d), d.name, &format!("{n} left"))
                    .btn("Put in", &format!("mortar:{id}"));
                r.dim = n == 0 || pl.mortar.len() >= 3;
                w.rows.push(r);
            }
            if !any {
                w.head.push("Thou hast nothing to grind. Reagents are to be had from a mage, or an alchemist; and salt, tea, pepper, wine, emberspice and moonpetals go in too.".into());
            }
            return w;
        }
        for (k, &(id, regs, min)) in BREWS.iter().enumerate() {
            let d = &ITEMS[item_idx(id)];
            if !pl.knows(k) {
                let mut r = Row::new("❔", "Something not yet found", DOES[k].1);
                r.dim = true;
                w.rows.push(r);
                continue;
            }
            let ch = self.brew_chance(min);
            let names: Vec<&str> = regs.iter().map(|r| ITEMS[item_idx(r)].name).collect();
            let n = self.brews_left(regs);
            let mut r = Row::new(
                &icon(d),
                d.name,
                &format!(
                    "{} · {} · {:.0}% success",
                    DOES[k].0,
                    names.join(" + "),
                    ch * 100.0
                ),
            )
            .btn("Brew", &format!("brew:{id}:1"));
            if n >= 2 {
                r = r.btn(
                    &format!("×{}", n.min(5)),
                    &format!("brew:{id}:{}", n.min(5)),
                );
            }
            r.dim = n == 0 || ch <= 0.0;
            w.rows.push(r);
        }
        w
    }

    /// `<recipes>|<tonics>|<cards brought>`, for the save.
    pub(crate) fn alchemy_line(&self) -> String {
        let pl = &self.pl;
        format!(
            "{}|{}|{}",
            pl.recipes,
            pl.tonics.map(|t| format!("{t:.0}")).join(","),
            pl.carded
                .iter()
                .map(|(t, r)| format!("{}:{r}", economy::kept_as(*t)))
                .collect::<Vec<_>>()
                .join(",")
        )
    }
    pub(crate) fn alchemy_from(pl: &mut Pl, s: &str) {
        let mut p = s.split('|');
        pl.recipes = p.next().and_then(|n| n.parse().ok()).unwrap_or(0);
        for (t, s) in pl.tonics.iter_mut().zip(p.next().unwrap_or("").split(',')) {
            *t = s.parse::<f32>().unwrap_or(0.0).clamp(0.0, 600.0);
        }
        pl.carded = (p.next().unwrap_or("").split(','))
            .filter_map(|c| {
                let (t, r) = c.split_once(':')?;
                let t = economy::kept_town(t.parse().ok()?);
                (t < economy::TOWNS).then_some((t, r.parse().ok()?))
            })
            .collect();
    }

    /// A mana potion drunk.
    pub(crate) fn drink_mana(&mut self) {
        if self.pl.potion_cd > 0.0 {
            self.msg("Thou must wait before drinking another potion.", C_WARN);
            return;
        }
        if !self.pl.take(item_idx("manapotion"), 1) {
            return;
        }
        self.pl.potion_cd = 8.0;
        self.sfx_me(sfx::S_GULP);
        let p = self.pm();
        let back = 25.min(p.mmana - p.mana);
        p.mana += back;
        let (x, y) = (p.x, p.y);
        self.float(x, y, &format!("+{back}"), 0x70a0ffff);
        self.touch_ui();
    }

    /// A nightsight potion drunk: the dark thins for about a night.
    pub(crate) fn drink_nightsight(&mut self) {
        if !self.pl.take(item_idx("nightsight"), 1) {
            return;
        }
        self.sfx_me(sfx::S_GULP);
        self.pl.nightsight = NIGHTSIGHT;
        self.msg(
            "Thine eyes prickle; the dark draws back from them like a tide.",
            C_GOOD,
        );
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brews_take_reagents_and_make_potions() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("mortar"), 1));
        for r in ["gi", "ga", "bp", "ns", "mr", "ss"] {
            g.pl.add(Item::new(item_idx(r), 40));
        }
        let h0 = g.pl.count(item_idx("healpotion"));
        for _ in 0..30 {
            g.brew("healpotion", 1);
        }
        assert!(
            g.pl.count(item_idx("healpotion")) > h0 + 10,
            "most heal potions take"
        );
        assert!(g.pl.skills[ALCHEMY] > 0, "and the skill rises");
        // nightsight wants more skill than a beginner has... but not none
        g.pl.skills[ALCHEMY] = 400;
        for _ in 0..20 {
            g.brew("nightsight", 1);
        }
        let ns = g.pl.count(item_idx("nightsight"));
        assert!(ns > 0);
        g.drink_nightsight();
        assert!(g.pl.nightsight > 0.0);
        g.pl.skills[ALCHEMY] = 0;
        g.pl.skills[ALCHEMY] = 300;
        g.brew("manapotion", 1);
        g.pl.add(Item::new(item_idx("manapotion"), 1));
        g.ents[0].mana = 0;
        g.pl.potion_cd = 0.0;
        g.drink_mana();
        assert!(g.ents[0].mana > 0);
    }

    /// A game with the world as it is shipped, and its alchemists in it.
    fn world() -> Game {
        let plan = include_str!("../../web/studio/plan.txt");
        assert_eq!(studio::hand_plan(plan, false), "");
        let mut g = Game::new(1997);
        studio::hand_plan("", false);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("mortar"), 1));
        g
    }
    fn put(g: &mut Game, ids: &[&str]) {
        for id in ids {
            g.pl.add(Item::new(item_idx(id), 1));
            g.ui_cmd(&format!("mortar:{id}"));
        }
        assert_eq!(g.pl.mortar.len(), ids.len());
        g.ui_cmd("grind");
        assert!(g.pl.mortar.is_empty());
    }

    #[test]
    fn a_mixture_is_found_out_by_trying() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("mortar"), 1));
        g.pl.pack.retain(|i| i.def().k != K::Reagent);
        g.pl.skills[ALCHEMY] = 700;
        let k = BREWS.iter().position(|b| b.0 == "strength").unwrap();
        // (not by asking for it)
        assert!(!g.pl.knows(k));
        g.brew("strength", 1);
        assert_eq!(g.pl.recipes, 0);
        // near it: and one is told so
        put(&mut g, &["mr", "mr", "salt"]);
        assert_eq!((g.pl.recipes, g.pl.count(item_idx("mr"))), (0, 0));
        // in whatever order
        put(&mut g, &["mr", "pepper", "mr"]);
        assert!(g.pl.knows(k) && g.pl.count(item_idx("pepper")) == 0);
        // it is kept
        g.pl.tonics[STONE] = 40.0;
        g.pl.carded.push((TOWN, 7));
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert!(h.pl.knows(k) && !h.pl.knows(k + 1) && h.pl.tonic(STONE));
        assert_eq!(h.pl.carded, [(TOWN, 7)]);
        // what is beyond one is not wasted
        g.pl.skills[ALCHEMY] = 100;
        put(&mut g, &["ns", "emberspice", "moonpetal"]);
        assert_eq!(g.pl.count(item_idx("moonpetal")), 1);
        // no two mixtures are the same, and all can be put in
        for (a, x) in BREWS.iter().enumerate() {
            assert!(x.1.iter().all(|i| MIXABLE.contains(i)));
            let sorted = |v: &[&'static str]| {
                let mut v = v.to_vec();
                v.sort();
                v
            };
            assert!(!BREWS[..a].iter().any(|y| sorted(y.1) == sorted(x.1)));
        }
        // nor can one put in what is not there
        g.ui_cmd("mortar:");
        g.ui_cmd("mortar:pepper");
        g.ui_cmd("mortar:katana");
        assert!(g.pl.mortar.is_empty());
        for page in ["alch:0", "alch:1"] {
            g.ui_cmd(page);
            g.win = Win::Alchemy;
            assert!(g.ui_json().contains("Alchemy"));
        }
    }

    #[test]
    fn what_is_drunk_does_what_it_says_for_a_while() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        for d in [
            "strength",
            "swiftness",
            "stoneskin",
            "silvertongue",
            "unseen",
            "greaterheal",
            "foresight",
            "herbs",
        ] {
            g.pl.add(Item::new(item_idx(d), 1));
        }
        let drink = |g: &mut Game, id: &str| {
            g.pl.potion_cd = 0.0;
            let k = g.pl.pack.iter().position(|i| i.def().id == id).unwrap();
            g.ui_cmd(&format!("use:{k}"));
            assert_eq!(g.pl.count(item_idx(id)), 0, "{id}");
        };
        let ar = g.pl.ar();
        drink(&mut g, "stoneskin");
        assert_eq!(g.pl.ar(), ar + 12);
        let d = &ITEMS[item_idx("platemail")];
        let was = g.buy_price(d);
        drink(&mut g, "silvertongue");
        assert!(g.buy_price(d) < was);
        // (and there is nothing to be made by going round in a ring)
        for id in economy::TRADE_WARES {
            let d = item_idx(id);
            if g.market_of(&ITEMS[d]).is_some() {
                assert!(
                    g.sell_gain(&Item::new(d, 5), 5) <= g.buy_cost(&ITEMS[d], 5),
                    "{id}"
                );
            }
        }
        drink(&mut g, "strength");
        drink(&mut g, "swiftness");
        g.pm().hp = 5;
        drink(&mut g, "greaterheal");
        assert!(g.ents[0].hp > 30 || g.ents[0].hp == g.ents[0].mhp);
        drink(&mut g, "unseen");
        assert!(g.pl.hidden);
        drink(&mut g, "foresight");
        let had: i32 = ["ga", "gi", "mr", "ns", "bm"]
            .iter()
            .map(|r| g.pl.count(item_idx(r)) as i32)
            .sum();
        drink(&mut g, "herbs");
        let has: i32 = ["ga", "gi", "mr", "ns", "bm"]
            .iter()
            .map(|r| g.pl.count(item_idx(r)) as i32)
            .sum();
        assert!(has >= had + 6);
        for _ in 0..700 {
            g.tonics_tick(0.5);
        }
        assert!((0..TONICS).all(|k| !g.pl.tonic(k)) && g.pl.ar() == ar);
    }

    #[test]
    fn the_alchemists_teach_and_ask_and_what_is_brought_is_on_the_shelf() {
        let mut g = world();
        for (t, two) in SHOPS {
            let i = (1..g.ents.len())
                .find(|&i| g.alchemist_of(i) == Some(t))
                .unwrap_or_else(|| panic!("no alchemist in {}", economy::name(t)));
            let id = g.ents[i].id;
            let (x, y) = g.ents[i].home;
            // one can walk in, and there is a cauldron
            let door = (x, y + 4);
            assert!(g.map.reach[idx(door.0, door.1)], "{t}: {door:?}");
            let w = g.walker(0);
            let p = g.map.find_path_as(door.0, door.1, x, y + 1, 0, w);
            assert!(p.is_some_and(|p| p.len() < 12), "{t}");
            g.dev_tp(x, y + 1);
            assert!(
                g.at_cauldron() && g.trade_town() == Some(t),
                "{t} {:?} {:?} {} {:?}",
                g.ents[0].tile(),
                (x, y),
                g.at_cauldron(),
                g.trade_town()
            );
            let wares = g.wares(i);
            assert!(wares.contains(&BREWS[two[0]].0) && wares.contains(&"mortar"));
            // (all of it is on the town's books)
            for w in ["healpotion", "ga", "herbs", BREWS[two[1]].0] {
                assert!(g.market_of(&ITEMS[item_idx(w)]).is_some(), "{t} {w}");
            }
            assert!(g.map.guarded(x, y) && g.map.guarded(x, y + 4), "{t}");
            g.win = Win::Ctx(id);
            let said = g.ui_json();
            assert!(
                said.contains("WANTED") && said.contains("portrait:"),
                "{said}"
            );
            let c = g.card(i).unwrap();
            let pot = item_idx(BREWS[c.what].0);
            let list = ITEMS[pot].price as i64;
            assert!(c.pay >= list * 9 / 10 && c.pay <= list * 2, "{c:?}");
            let had = g.sim.economy.towns[t].store[POTIONS];
            // (nothing for nothing)
            let gold = g.pl.gold;
            g.pl.take(pot, g.pl.count(pot) as u32);
            g.ui_cmd(&format!("card:{id}"));
            assert_eq!(g.pl.gold, gold);
            g.pl.add(Item::new(pot, c.n));
            g.ui_cmd(&format!("card:{id}"));
            assert_eq!(g.pl.gold, gold + c.pay * c.n as i64);
            let on_books = economy::good_of(&ITEMS[pot]).is_some();
            assert!(!on_books || g.sim.economy.towns[t].store[POTIONS] > had);
            assert!(g.card(i).is_none(), "one card, once");
            // and for gold, one is taught
            g.pl.gold = 0;
            let (k, _) = g.teaches(i).first().copied().unwrap_or((two[0], 0));
            let knew = g.pl.knows(k);
            g.ui_cmd(&format!("learnmix:{id}:{k}"));
            assert_eq!(g.pl.knows(k), knew);
            g.pl.gold = 5000;
            for k in two {
                g.ui_cmd(&format!("learnmix:{id}:{k}"));
                assert!(g.pl.knows(k));
            }
            assert!(g.teaches(i).is_empty());
        }
        // between them they know all there is
        assert!((0..BREWS.len()).all(|k| g.pl.knows(k)));
    }

    #[test]
    fn a_fever_makes_draughts_dear() {
        let mut e = economy::Economy::new(0);
        let k = economy::KINDS.iter().position(|k| k.id == "fever").unwrap();
        let was = e.towns[DUSKHOLD].price[POTIONS];
        e.begin((k, DUSKHOLD, DUSKHOLD), 10).unwrap();
        e.ahead(5);
        assert!(
            e.towns[DUSKHOLD].price[POTIONS] > was * 1.25,
            "{was} {}",
            e.towns[DUSKHOLD].price[POTIONS]
        );
    }
}
