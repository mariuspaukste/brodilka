//! The Nemesis: the thing that slew you remembers you.
//!
//! - **The slaying**: when a creature of the wild brings the player down
//!   (not a fall, the cold or a tale's own monster), it takes a name and an
//!   epithet, carries off half the gold on the corpse, and keeps the place of
//!   the killing as its haunt. Only one at a time: until it is slain, it is
//!   the player's bane.
//! - **It grows**: each time it kills the player again it grows stronger
//!   (up to five times): hardier, and its blows land heavier; and it learns
//!   something of the killing: to poison its blows (*venomous*), to heal on
//!   your blood (*ravenous*), to shrug off blows (*thick-hided*), or to hunt
//!   you the more often (*relentless*). On a newcomer it does not grow so
//!   (`Game::mettle`): killing them teaches it nothing.
//! - **It goes off with its prize**: for a while after a killing it is not
//!   there, and what the player dropped may be fetched.
//! - **It waits, and it hunts**: it is always found about its haunt when you
//!   come near; and out in the night, far from it, it may pick up your trail
//!   and come for you wherever you are (sooner under the red moon).
//! - **It is talked of**: the folk know its name and which way it prowls,
//!   and the big map marks its haunt.
//! - **Its end**: slay it and the gold it took is on its corpse, with a
//!   trophy, and great fame and karma for it.
//!
//! Its name, strength, gold and haunt are kept in the save.
use super::*;

/// The `spawner` mark of the Nemesis's body in the world.
pub const NEMESIS: i32 = -30;
/// How many times it may grow.
pub const MAX_LEVEL: u32 = 5;
/// It is about its haunt whenever the player is this near.
const HAUNT_R: f32 = 30.0;
/// It goes back to its haunt when the player is this far off.
const LOSE_R: f32 = 45.0;

/// How long it leaves the place alone after a killing, from when the player
/// is alive again: time to fetch what one dropped.
const TRUCE: f32 = 150.0;

/// What it may learn, as bits of `Nemesis::traits`.
pub const VENOMOUS: u8 = 1;
pub const RAVENOUS: u8 = 2;
pub const THICK: u8 = 4;
pub const RELENTLESS: u8 = 8;
const TRAITS: [(u8, &str, &str); 4] = [
    (
        VENOMOUS,
        "venomous",
        "Its blows have begun to fester. It has learned poison.",
    ),
    (
        RAVENOUS,
        "ravenous",
        "It licked thy blood from the ground. Now it heals on it.",
    ),
    (
        THICK,
        "thick-hided",
        "Its hide has grown thick with the scars thou gavest it.",
    ),
    (
        RELENTLESS,
        "relentless",
        "It has learned thy scent. It will hunt thee the more often.",
    ),
];

/// The player's bane.
#[derive(Clone, Debug, PartialEq)]
pub struct Nemesis {
    /// what kind of creature it is (`MONS`)
    pub mon: usize,
    pub name: String,
    /// times it has slain the player
    pub level: u32,
    /// the gold it carries off
    pub gold: i64,
    /// where it killed the player last
    pub haunt: (i32, i32),
    /// what it has learned (`VENOMOUS`...)
    pub traits: u8,
    /// seconds of open night till it may find the player's trail
    pub hunt_t: f32,
    /// the player has been told they are near its haunt
    pub warned: bool,
    /// seconds it keeps away, gone off with what it took (`TRUCE`)
    pub sated: f32,
}

const FIRST: [&str; 14] = [
    "Gor", "Ulm", "Vesk", "Mor", "Skrag", "Thul", "Grim", "Nagh", "Ruk", "Ash", "Varg", "Hesk",
    "Draum", "Kel",
];
const LAST: [&str; 10] = [
    "ak", "oth", "ul", "rag", "esh", "mund", "gar", "ith", "ok", "ra",
];
const EPITHET: [&str; 12] = [
    "the Corpse-Robber",
    "Thy Bane",
    "the Grave-Fattened",
    "Who Laughed",
    "the Unforgiving",
    "Gold-Gut",
    "the Bone-Picker",
    "Red-Maw",
    "the Widow-Maker",
    "of the Long Night",
    "the Patient",
    "Eater of Heroes",
];

impl Nemesis {
    /// One line of the save: mon|name|level|gold|x|y|traits
    pub fn save_line(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}",
            MONS[self.mon].id,
            self.name.replace('|', " "),
            self.level,
            self.gold,
            self.haunt.0,
            self.haunt.1,
            self.traits
        )
    }
    pub fn has(&self, t: u8) -> bool {
        self.traits & t != 0
    }
    /// The words for what it has learned, for the folk and the map.
    pub fn trait_words(&self) -> Vec<&'static str> {
        TRAITS
            .iter()
            .filter(|t| self.has(t.0))
            .map(|t| t.1)
            .collect()
    }
    pub fn load_line(v: &str) -> Option<Nemesis> {
        let f: Vec<&str> = v.split('|').collect();
        if f.len() != 6 && f.len() != 7 {
            return None;
        }
        let mon = MONS.iter().position(|m| m.id == f[0])?;
        Some(Nemesis {
            mon,
            name: f[1].to_string(),
            level: f[2].parse().ok()?,
            gold: f[3].parse().ok()?,
            haunt: (f[4].parse().ok()?, f[5].parse().ok()?),
            traits: f.get(6).and_then(|t| t.parse().ok()).unwrap_or(0),
            hunt_t: 240.0,
            warned: false,
            sated: 0.0,
        })
    }
}

impl Game {
    /// The Nemesis's body in the world, if it is about.
    pub fn nemesis_ent(&self) -> Option<usize> {
        self.ents
            .iter()
            .position(|e| !e.dead && e.spawner == NEMESIS)
    }

    /// Its blows land harder as it grows.
    pub fn nemesis_dmg(&self, i: usize, dmg: i32) -> i32 {
        match &self.nemesis {
            Some(n) if self.ents[i].spawner == NEMESIS => {
                (dmg as f32 * (1.0 + 0.2 * n.level as f32)).round() as i32
            }
            _ => dmg,
        }
    }

    /// The Nemesis has struck the player for `dmg`: what it has learned
    /// comes into it.
    pub(super) fn nemesis_struck(&mut self, i: usize, dmg: i32) {
        if dmg <= 0 || self.ents[i].spawner != NEMESIS {
            return;
        }
        let Some(n) = &self.nemesis else { return };
        let (venom, raven) = (n.has(VENOMOUS), n.has(RAVENOUS));
        if venom && self.rng.chance(0.35) {
            self.poison(0, 2);
        }
        if raven {
            let e = &mut self.ents[i];
            e.hp = (e.hp + (dmg / 3).max(1)).min(e.mhp);
        }
    }

    /// Blows on the Nemesis, softened if it has grown thick-hided.
    pub fn nemesis_hide(&self, i: usize, dmg: i32) -> i32 {
        match &self.nemesis {
            Some(n) if n.has(THICK) && self.ents[i].spawner == NEMESIS => dmg * 3 / 4,
            _ => dmg,
        }
    }

    /// Who brought the player down: whoever struck last, a moment ago, or
    /// else the nearest thing of the wild that was after them.
    fn slayer(&self) -> Option<usize> {
        let pid = self.ents[0].id;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let fit = |e: &Ent| {
            !e.dead
                && e.pet == 0
                && matches!(e.k, EK::Mon(m) if !MONS[m].domestic && !MONS[m].passive)
                // a tale's own monsters have their own names
                && (e.spawner > quests::HOLLOW_DEAD || e.spawner == NEMESIS)
        };
        let (id, at) = self.last_foe;
        if self.clock - at < 3.0 {
            if let Some(i) = self.find(id) {
                if fit(&self.ents[i]) {
                    return Some(i);
                }
            }
        }
        (1..self.ents.len())
            .filter(|&i| fit(&self.ents[i]) && self.ents[i].combat.target == pid)
            .filter(|&i| self.ents[i].dist(px, py) < 12.0)
            .min_by(|&a, &b| {
                self.ents[a]
                    .dist(px, py)
                    .total_cmp(&self.ents[b].dist(px, py))
            })
    }

    /// The player has just died with `gold` on them: their slayer may
    /// become (or grow as) their bane, and takes half of it. Returns what
    /// is left for the corpse.
    pub(super) fn nemesis_on_death(&mut self, gold: i64) -> i64 {
        let Some(i) = self.slayer() else {
            return gold;
        };
        let take = gold / 2;
        let (x, y) = self.ents[0].tile();
        // (how much there is to be learned from killing this one)
        let most = [1, 3, MAX_LEVEL][self.mettle() as usize];
        if self.ents[i].spawner == NEMESIS {
            let n = self.nemesis.as_mut().unwrap();
            let grows = n.level < most;
            n.level = n.level.max((n.level + 1).min(most));
            n.gold += take;
            n.haunt = (x, y);
            n.sated = TRUCE;
            let (name, level) = (n.name.clone(), n.level);
            Self::nemesis_body(&mut self.ents[i], level);
            self.msg(
                &if grows {
                    format!(
                        "{name} stands over thy body and laughs. It grows stronger for thy death."
                    )
                } else {
                    format!("{name} stands over thy body and laughs.")
                },
                C_WARN,
            );
            // and it learns something it hasn't yet
            let traits = self.nemesis.as_ref().unwrap().traits;
            let new: Vec<_> = TRAITS.iter().filter(|t| traits & t.0 == 0).collect();
            if !new.is_empty() && most > 1 {
                let &&(bit, _, line) = self.rng.pick(&new);
                self.nemesis.as_mut().unwrap().traits |= bit;
                self.msg(line, C_WARN);
            }
        } else if self.nemesis.is_none() {
            let mon = match self.ents[i].k {
                EK::Mon(m) => m,
                _ => return gold,
            };
            let name = format!(
                "{}{} {}",
                self.rng.pick(&FIRST),
                self.rng.pick(&LAST),
                self.rng.pick(&EPITHET)
            );
            self.nemesis = Some(Nemesis {
                mon,
                name: name.clone(),
                level: 1,
                gold: take,
                haunt: (x, y),
                traits: 0,
                hunt_t: 240.0,
                warned: true,
                sated: TRUCE,
            });
            let id = self.ents[i].id;
            self.night_folk.retain(|&f| f != id);
            let e = &mut self.ents[i];
            e.name = name.clone();
            e.spawner = NEMESIS;
            e.home = (x, y);
            Self::nemesis_body(e, 1);
            self.msg(
                &format!(
                    "The thing that slew thee will not be forgotten, nor will it forget thee. Men will call it {name}."
                ),
                C_LORE,
            );
        } else {
            return gold;
        }
        if take > 0 {
            let name = self.nemesis.as_ref().unwrap().name.clone();
            self.msg(
                &format!("{name} tears {take} gold from thy corpse and carries it off."),
                C_WARN,
            );
        }
        gold - take
    }

    /// The Nemesis's body at `level`: hardier each time, and whole again.
    fn nemesis_body(e: &mut Ent, level: u32) {
        let base = match e.k {
            EK::Mon(m) => MONS[m].hp,
            _ => e.mhp,
        };
        e.mhp = (base as f32 * (1.5 + 0.5 * level as f32)).round() as i32;
        e.hp = e.mhp;
    }

    /// Put the Nemesis into the world at (x, y), hunting the player or not.
    fn nemesis_rise(&mut self, x: i32, y: i32, hunting: bool) -> bool {
        let Some(n) = self.nemesis.clone() else {
            return false;
        };
        let Some((x, y)) = self.map.nearest_open(x, y, 8) else {
            return false;
        };
        let d = &MONS[n.mon];
        let id = self.nid();
        let mut e = Ent::new(id, EK::Mon(n.mon), n.name.clone(), x, y, d.hp);
        e.spawner = NEMESIS;
        e.home = if hunting { (x, y) } else { n.haunt };
        e.ai_t = self.rng.f();
        if !d.caster.is_empty() {
            e.mana = 200;
            e.mmana = 200;
        }
        if hunting {
            e.combat.target = self.ents[0].id;
        }
        Self::nemesis_body(&mut e, n.level);
        self.ents.push(e);
        true
    }

    /// Each frame: the Nemesis about its haunt when the player comes near,
    /// on the player's trail in the night, back to its haunt when they are
    /// far off.
    pub(super) fn nemesis_tick(&mut self, dt: f32) {
        let Some(n) = &self.nemesis else {
            return;
        };
        if !self.created || self.pl.ghost {
            return;
        }
        let (hx, hy) = n.haunt;
        if n.sated > 0.0 {
            let said = n.sated == TRUCE;
            let name = n.name.clone();
            self.nemesis.as_mut().unwrap().sated -= dt;
            if let Some(i) = self.nemesis_ent() {
                // (unless it is about the player's ears already)
                if self.ents[i].combat.target != self.ents[0].id {
                    self.ents[i].dead = true;
                }
            }
            if said {
                self.msg(
                    &format!("{name} has gone off for now. What thou didst drop still lies where thou didst fall: fetch it while thou canst."),
                    C_LORE,
                );
            }
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (tx, ty) = self.ents[0].tile();
        let same_realm = self.map.realm(hx, hy) == self.map.realm(tx, ty);
        let near_haunt = same_realm && self.ents[0].dist(hx as f32, hy as f32) < HAUNT_R;
        match self.nemesis_ent() {
            Some(i) => {
                // far off, it slinks back to its haunt (nothing is lost)
                if self.ents[i].dist(px, py) > LOSE_R
                    || self.map.realm(self.ents[i].tile().0, self.ents[i].tile().1)
                        != self.map.realm(tx, ty)
                {
                    self.ents[i].dead = true;
                }
            }
            None if near_haunt && self.ents[0].fl == 0 => {
                let name = n.name.clone();
                let warned = n.warned;
                if self.nemesis_rise(hx, hy, false) && !warned {
                    self.msg(
                        &format!("Thou art near the place where {name} slew thee. Something watches from the dark."),
                        C_WARN,
                    );
                }
                if let Some(n) = self.nemesis.as_mut() {
                    n.warned = true;
                }
            }
            None => {
                if !near_haunt {
                    if let Some(n) = self.nemesis.as_mut() {
                        n.warned = false;
                    }
                }
                // out in the night it may find the player's trail
                if !self.exposed() {
                    return;
                }
                let red = self.blood_moon();
                let n = self.nemesis.as_mut().unwrap();
                n.hunt_t -= dt * if red { 2.5 } else { 1.0 };
                if n.hunt_t > 0.0 {
                    return;
                }
                let keen = n.has(RELENTLESS);
                n.hunt_t = if keen { 160.0 } else { 300.0 };
                let name = n.name.clone();
                let chance = if red { 0.7 } else { 0.4 } + if keen { 0.25 } else { 0.0 };
                if !self.rng.chance(chance) {
                    return;
                }
                let a = self.rng.f() * std::f32::consts::TAU;
                let d = self.rng.range(8, 11) as f32;
                let (x, y) = (
                    tx + (a.cos() * d).round() as i32,
                    ty + (a.sin() * d).round() as i32,
                );
                if inb(x, y) && !self.map.homely(x, y) && self.nemesis_rise(x, y, true) {
                    self.msg(
                        &format!("{name} has found thy trail. It is coming for thee!"),
                        C_WARN,
                    );
                    self.sfx_me(sfx::S_BELL);
                }
            }
        }
    }

    /// Call the Nemesis to the player now, from a little way off (a
    /// bane-lure: `peddler.rs`).
    pub(crate) fn nemesis_summon(&mut self, x: i32, y: i32) -> bool {
        for _ in 0..40 {
            let a = self.rng.f() * std::f32::consts::TAU;
            let d = self.rng.range(6, 9) as f32;
            let (sx, sy) = (
                x + (a.cos() * d).round() as i32,
                y + (a.sin() * d).round() as i32,
            );
            if inb(sx, sy) && self.map.passable(sx, sy) && !self.map.homely(sx, sy) {
                return self.nemesis_rise(sx, sy, true);
            }
        }
        self.nemesis_rise(x, y, true)
    }

    /// The Nemesis is slain: what its corpse holds, and the fame of it.
    pub(super) fn nemesis_slain(&mut self, by_player: bool, gold: &mut i64) -> Vec<Item> {
        let Some(n) = self.nemesis.take() else {
            return vec![];
        };
        *gold += n.gold;
        if by_player {
            let fame = 300 * n.level as i32;
            self.pl.fame = (self.pl.fame + fame).min(15000);
            self.pl.karma = (self.pl.karma + 150 * n.level as i32).min(15000);
            self.msg(
                &format!(
                    "{} falls, and the shame of thy death with it. What it took from thee lies on its corpse.",
                    n.name
                ),
                C_GOOD,
            );
            self.msg("Thou hast gained great fame and karma.", C_GOOD);
        } else {
            self.msg(
                &format!("{} is slain, though not by thy hand.", n.name),
                C_LORE,
            );
        }
        vec![Item::new(item_idx("banetrophy"), 1)]
    }

    /// What the folk say of the player's bane, and which way it prowls.
    pub fn nemesis_rumour(&mut self, from: (i32, i32)) -> Option<String> {
        let n = self.nemesis.as_ref()?;
        let (hx, hy) = n.haunt;
        let dir = compass(hx - from.0, hy - from.1);
        let what = n.trait_words();
        let lines = [
            if what.is_empty() {
                format!("They say {} prowls the land to the {dir}, fat on a dead man's gold.", n.name)
            } else {
                format!(
                    "They say {} prowls the land to the {dir}, and that it is {} now.",
                    n.name,
                    what.join(" and ")
                )
            },
            format!("Hast heard of {}? It killed some fool to the {dir} of here, and they say it waits for him to come back.", n.name),
            format!("A hunter came back from the {dir} white as milk. He would only say one name: {}.", n.name),
        ];
        Some(self.rng.pick(&lines).clone())
    }
}

/// One of eight ways, for a step (dx, dy) on the map (north is -x-y: up
/// the screen).
fn compass(dx: i32, dy: i32) -> &'static str {
    // screen across and down
    let (sx, sy) = ((dx - dy) as f32, (dx + dy) as f32 * 0.5);
    if sx.abs() < 0.5 && sy.abs() < 0.5 {
        return "near";
    }
    let a = sy.atan2(sx).to_degrees();
    const W: [&str; 8] = [
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
        "north",
        "north-east",
    ];
    W[(((a + 360.0 + 22.5) % 360.0) / 45.0) as usize % 8]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wild_game() -> Game {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let (x, y) = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(x, y)| y < 200 && x > 10)
            .find(|&(x, y)| {
                g.map.passable(x, y)
                    && g.map.reach[idx(x, y)]
                    && g.map.outdoors(x, y)
                    && !g.map.homely(x, y)
                    && g.map.building_at(x, y).is_none()
            })
            .unwrap();
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        g
    }

    fn wolf_at(g: &mut Game, dx: i32) -> usize {
        let (x, y) = g.ents[0].tile();
        let id = g.nid();
        let mut e = Ent::new(
            id,
            EK::Mon(mon_idx("wolf")),
            "a grey wolf".into(),
            x + dx,
            y,
            28,
        );
        e.combat.target = g.ents[0].id;
        g.ents.push(e);
        g.ents.len() - 1
    }

    #[test]
    fn the_slayer_becomes_a_bane_that_grows_and_is_brought_down() {
        let mut g = wild_game();
        g.pl.gold = 400;
        let w = wolf_at(&mut g, 1);
        g.last_foe = (g.ents[w].id, g.clock);
        g.damage_player_for_test(10_000);
        assert!(g.pl.ghost);
        let n = g.nemesis.clone().expect("a nemesis");
        assert_eq!((n.level, n.gold), (1, 200));
        assert_eq!(g.ents[w].spawner, NEMESIS);
        assert_eq!(g.ents[w].mhp, 56);
        let corpse = g.corpses.iter().find(|c| c.player).unwrap();
        assert_eq!(corpse.gold, 200);
        // it goes off for a while, and the corpse may be come back to
        g.resurrect();
        g.nemesis_tick(0.1);
        assert!(g.nemesis_ent().is_none(), "gone off with its prize");
        for _ in 0..(TRUCE * 10.0) as i32 + 2 {
            g.nemesis_tick(0.1);
        }
        let w = g.nemesis_ent().expect("back at its haunt");
        // from a newcomer it learns nothing
        g.last_foe = (g.ents[w].id, g.clock);
        g.damage_player_for_test(10_000);
        let n = g.nemesis.clone().unwrap();
        assert_eq!((n.level, n.traits), (1, 0));
        // it kills one who knows how to fight, and grows
        g.resurrect();
        g.pl.skills[SWORDS] = 900;
        g.pl.skills[TACTICS] = 600;
        g.pl.gold = 100;
        g.ents[0].hp = g.ents[0].mhp;
        g.last_foe = (g.ents[w].id, g.clock);
        g.damage_player_for_test(10_000);
        let n = g.nemesis.clone().unwrap();
        assert_eq!((n.level, n.gold), (2, 250));
        assert_eq!(n.traits.count_ones(), 1, "it learned something");
        assert_eq!(g.ents[w].mhp, 70);
        assert!(g.nemesis_dmg(w, 10) > 10);
        // saved and loaded
        assert_eq!(Nemesis::load_line(&n.save_line()).unwrap().name, n.name);
        // and slain at last
        g.resurrect();
        let fame = g.pl.fame;
        g.damage(w, 10_000, true);
        assert!(g.nemesis.is_none());
        assert!(g.pl.fame >= fame + 600);
        let c = g.corpses.last().unwrap();
        assert!(c.gold >= 250, "its gold on its corpse: {}", c.gold);
        assert!(c.items.iter().any(|it| it.id == item_idx("banetrophy")));
    }

    #[test]
    fn it_waits_at_its_haunt_and_slinks_off_when_you_go() {
        let mut g = wild_game();
        let (x, y) = g.ents[0].tile();
        g.nemesis = Some(Nemesis {
            mon: mon_idx("wolf"),
            name: "Skragoth Red-Maw".into(),
            level: 1,
            gold: 50,
            haunt: (x + 5, y),
            traits: 0,
            hunt_t: 240.0,
            warned: false,
            sated: 0.0,
        });
        g.nemesis_tick(0.1);
        let i = g.nemesis_ent().expect("about its haunt");
        assert_eq!(g.ents[i].name, "Skragoth Red-Maw");
        // gone off far away: it goes back
        g.ents[i].x += 60.0;
        g.nemesis_tick(0.1);
        assert!(g.nemesis_ent().is_none());
        assert!(g.nemesis.is_some(), "but not forgotten");
        let save = g.save();
        assert!(save.contains("nemesis=wolf|Skragoth Red-Maw|1|50|"));
        // an older save's line, without traits, still loads
        assert_eq!(Nemesis::load_line("wolf|A B|1|5|3|4").unwrap().traits, 0);
    }
}
