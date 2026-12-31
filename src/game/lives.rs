//! **What becomes of the townsfolk, between themselves**: they make friends, and
//! court, and marry; they fall out, and make up; and now and then one of two
//! who cannot bear each other goes off to another town for a while.
//!
//! In every town the player comes to there are some pairs who see one another
//! every day, being neighbours (`Bond`). Three of them a day come to a head, in
//! the town the player was in last, and what comes of it is one of a few moves
//! (`fates.rs`), by how they are and how the town does: where bread is short or
//! there is war at the door they fall out the sooner. The decision server has a
//! say in it. All that comes of it can be undone again, and nobody dies of it.
//!
//! It is to be seen and heard: two who are something to one another stop for a
//! word the oftener, and it is about that (`streets.rs`); either will say how it
//! is, if greeted; on the day of a wedding they stand in the square, and there
//! are petals; and the town's own page has what is told of it (`cities.rs`).
//!
//! And one can meddle: carry a word between two who have fallen out, or a
//! flower between two who have not yet dared to ask, or wish them joy.
use super::*;
use crate::economy::{name, there, TOWNS};
use crate::fates::{Odds, BOND, MOST};
use crate::sim::Sim;
use crate::ui::Row;
use crate::world::hash;

const NOTHING: usize = 0;
const BEFRIEND: usize = 1;
const COURT: usize = 2;
const WED: usize = 3;
const QUARREL: usize = 4;
const MEND: usize = 5;
const PART: usize = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tie {
    Known,
    Friends,
    Courting,
    Married,
    Fallen,
}
use Tie::*;
const TIES: [Tie; 5] = [Known, Friends, Courting, Married, Fallen];

/// pairs in a town; of how many the day settles something; and in all
const PAIRS: usize = 9;
const A_DAY: usize = 3;
const ALL: usize = 72;
/// days till they may marry; and till one who has fallen out may leave
const ENGAGED: i64 = 4;
const SULKED: i64 = 3;
/// days they stay away
const GONE: i64 = 6;
/// neighbours live this near
const NEAR: f32 = 26.0;
const NOTES: usize = 40;
const JOY: i64 = 20;
const C_LIFE: u32 = 0xf0ead8ff;

#[derive(Clone, Debug, PartialEq)]
pub struct Bond {
    pub id: u32,
    pub a: String,
    pub b: String,
    pub town: usize,
    pub tie: Tie,
    /// what it was before they fell out
    was: Tie,
    pub since: i64,
    /// the day it was last settled
    last: i64,
}
#[derive(Default)]
pub struct Lives {
    pub bonds: Vec<Bond>,
    /// who has gone away, and till what day
    pub away: Vec<(String, i64)>,
    /// the town whose people it is about
    town: Option<usize>,
    /// something carried from one of two to the other: whose, and to whom
    carry: Option<(u32, String)>,
    /// what is told, by day and town
    pub notes: Vec<(i64, usize, String)>,
    next: u32,
    wait: f32,
    petals: f32,
    /// where the wedding is: the day, the town, and the spot
    spot: Option<(i64, usize, (i32, i32))>,
    /// those who are away have been put out of sight
    seen_to: bool,
}

fn who(key: &str) -> &str {
    key.split('@').next().unwrap_or(key)
}
/// As one of their neighbours would call them.
fn short(key: &str) -> &str {
    let n = who(key);
    n.split(" the ").next().unwrap_or(n)
}

impl Game {
    fn person_of(&self, key: &str) -> Option<usize> {
        let name = who(key);
        (1..self.ents.len()).find(|&i| {
            let e = &self.ents[i];
            matches!(e.k, EK::Npc(_)) && !e.dead && e.name == name && self.heart_key(i) == key
        })
    }
    /// Those of a town who may have something between them: everybody who lives
    /// there with a name of their own, but for its lords, its guards, and those
    /// who are only passing through.
    fn neighbours_in(&self, t: usize) -> Vec<usize> {
        let mut v: Vec<usize> = vec![];
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let EK::Npc(k) = e.k else { continue };
            let plain = matches!(
                k,
                V_FOLK | V_VILLAGER | V_ELF | V_SMITH | V_MAGE | V_PROV | V_HEALER
                    | V_BANKER | V_BARKEEP
            );
            if plain
                && !(1..76).contains(&e.size)
                && e.march == 0
                && e.guise.is_none()
                && self.convoy_of(e.id).is_none()
                && !self.posts.iter().any(|p| p.ents.contains(&e.id))
                && !(self.fair.iter()).any(|f| f.cast.iter().any(|c| c.0 == e.id))
                && !self.moss.ents.contains(&e.id)
                && self.map.trade_town(e.home.0, e.home.1) == Some(t)
                && !self.is_child(e.id)
                && !self.is_rival(e.id)
                && !self.is_met(e.id)
                && !self.in_halls(e.id)
                && !self.in_street(e.id)
                && !self.throne_holds(e.id)
                && self.info(i).is_none_or(|f| f.name.is_empty())
                && !v.iter().any(|&j| self.ents[j].name == e.name)
            {
                v.push(i);
            }
        }
        v
    }
    /// (Those who have taken vows are not asked.)
    fn free_to_love(&self, key: &str) -> bool {
        let vows = ["Brother ", "Sister ", "Abbot ", "Flamen ", "Acharya "];
        !vows.iter().any(|v| key.contains(v)) && !(self.lives.bonds.iter()).any(|b| {
            (b.a == key || b.b == key)
                && (matches!(b.tie, Courting | Married)
                    || b.tie == Fallen && matches!(b.was, Courting | Married))
        })
    }
    /// See that there are pairs enough in town `t`.
    fn pair_up(&mut self, t: usize, day: i64) {
        let have = self.lives.bonds.iter().filter(|b| b.town == t).count();
        if have >= PAIRS {
            return;
        }
        let folk = self.neighbours_in(t);
        let mut pairs: Vec<(f32, usize, usize)> = vec![];
        for (n, &a) in folk.iter().enumerate() {
            for &b in &folk[n + 1..] {
                let (p, q) = (self.ents[a].home, self.ents[b].home);
                let d = ((p.0 - q.0) as f32).hypot((p.1 - q.1) as f32);
                // (two of one name would be told of as if they were one)
                let same = short(&self.ents[a].name) == short(&self.ents[b].name);
                if d < NEAR && !same {
                    pairs.push((d + 12.0 * self.rng.f(), a, b));
                }
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, a, b) in pairs {
            let n = self.lives.bonds.iter().filter(|b| b.town == t).count();
            if n >= PAIRS {
                break;
            }
            let (a, b) = (self.heart_key(a), self.heart_key(b));
            let many = |k: &str| {
                (self.lives.bonds.iter())
                    .filter(|x| x.a == k || x.b == k)
                    .count()
            };
            if many(&a) > 1 || many(&b) > 1 || self.bond_of(&a, &b).is_some() {
                continue;
            }
            // (they did not all meet this morning)
            let free = self.free_to_love(&a) && self.free_to_love(&b);
            let tie = match self.rng.range(0, 9) {
                0..=1 => Friends,
                2 if free => Courting,
                3 => Fallen,
                4 if free => Married,
                _ => Known,
            };
            self.lives.next = (self.lives.next + 1) % 1000;
            self.lives.bonds.push(Bond {
                id: self.lives.next,
                a,
                b,
                town: t,
                tie,
                was: Known,
                since: day - self.rng.range(1, 9) as i64,
                last: day - 1,
            });
        }
        // (those of towns long left behind are forgotten first)
        while self.lives.bonds.len() > ALL {
            let k = (0..self.lives.bonds.len())
                .filter(|&k| self.lives.bonds[k].town != t)
                .min_by_key(|&k| self.lives.bonds[k].last)
                .unwrap_or(0);
            self.lives.bonds.remove(k);
        }
    }
    pub(super) fn bond_of(&self, a: &str, b: &str) -> Option<&Bond> {
        (self.lives.bonds.iter())
            .find(|x| x.a == a && x.b == b || x.a == b && x.b == a)
    }
    /// What comes to a head next, by its place in the list.
    fn bonds_due(&self) -> Vec<usize> {
        let Some(t) = self.lives.town else {
            return vec![];
        };
        let mut v: Vec<usize> = (0..self.lives.bonds.len())
            .filter(|&k| self.lives.bonds[k].town == t)
            .filter(|&k| {
                let b = &self.lives.bonds[k];
                !(self.lives.away.iter()).any(|x| x.0 == b.a || x.0 == b.b)
            })
            .collect();
        v.sort_by_key(|&k| {
            let b = &self.lives.bonds[k];
            (b.last, b.id)
        });
        v.truncate(A_DAY);
        v
    }
    /// One of the two who could go away: somebody without a shop to mind.
    fn could_leave(&self, b: &Bond) -> Option<String> {
        [&b.b, &b.a].into_iter().find_map(|k| {
            let i = self.person_of(k)?;
            (matches!(self.ents[i].k, EK::Npc(V_FOLK | V_VILLAGER | V_ELF))
                && self.wares(i).is_empty())
            .then(|| k.clone())
        })
    }
    fn bond_may(&self, k: usize, day: i64) -> Vec<usize> {
        let b = &self.lives.bonds[k];
        let old = day - b.since;
        let free = self.free_to_love(&b.a) && self.free_to_love(&b.b);
        let mut v = vec![NOTHING];
        match b.tie {
            // (nobody falls out who has only just made up)
            Known | Friends | Courting | Married if old >= SULKED => v.push(QUARREL),
            _ => {}
        }
        match b.tie {
            Known => v.push(BEFRIEND),
            Courting => {
                if old >= ENGAGED {
                    v.push(WED);
                }
            }
            Friends | Married => {}
            Fallen => {
                v.push(MEND);
                if old >= SULKED && self.lives.away.len() < 4 && self.could_leave(b).is_some() {
                    v.push(PART);
                }
            }
        }
        // (one pair at a time: the town can only talk of so much)
        let other = (self.lives.bonds.iter()).any(|x| x.town == b.town && x.tie == Courting);
        if free && !other && matches!(b.tie, Known | Friends) {
            v.push(COURT);
        }
        v
    }
    /// How hard the times are in town `t`, 0 to 1.
    fn hard_times(&self, t: usize) -> f32 {
        let e = &self.sim.economy;
        let mut v = 2.0 * e.towns[t].short[crate::economy::GRAIN] + e.ill(t);
        if e.war_of(t).is_some() {
            v += 0.3;
        }
        if e.wealth(t) < 0.5 {
            v += 0.2;
        }
        v.min(1.0)
    }
    fn bond_own(&self, k: usize, day: i64) -> Odds {
        let b = &self.lives.bonds[k];
        let hard = self.hard_times(b.town);
        let old = (day - b.since).clamp(0, 12) as f32;
        let mut o = [0.0; MOST];
        o[NOTHING] = 2.4;
        o[BEFRIEND] = 1.0;
        o[COURT] = if b.tie == Friends { 0.9 } else { 0.3 };
        o[WED] = 0.3 * (old - ENGAGED as f32 + 1.0).max(0.0);
        o[QUARREL] = if b.tie == Married { 0.12 } else { 0.25 } + 1.2 * hard;
        o[MEND] = 0.35 + 0.12 * old;
        o[PART] = 0.25 + 0.5 * hard;
        o
    }
    fn bond_facts(&self, k: usize, day: i64) -> Vec<String> {
        let b = &self.lives.bonds[k];
        let (x, y) = (who(&b.a), who(&b.b));
        let e = &self.sim.economy;
        let mut v = vec![format!(
            "{x} and {y} live in {}. {}, for {} days now.",
            name(b.town),
            match b.tie {
                Known => "They are neighbours, and know one another by sight",
                Friends => "They are friends",
                Courting => "They are courting",
                Married => "They are married",
                Fallen => "They have fallen out, and do not speak",
            },
            (day - b.since).max(0)
        )];
        if b.tie == Fallen && b.was != Known {
            v.push(
                if b.was == Friends {
                    "Before that they were friends."
                } else {
                    "Before that they were sweethearts."
                }
                .into(),
            );
        }
        if e.towns[b.town].short[crate::economy::GRAIN] > 0.05 {
            v.push("Bread is short in the town.".into());
        }
        if e.ill(b.town) > 0.0 {
            v.push("There is a fever in the town.".into());
        }
        if let Some(w) = e.war_of(b.town) {
            v.push(format!("The town is at war with {}.", name(w.foe(b.town))));
        }
        if v.len() < 3 {
            v.push("The town does well enough.".into());
        }
        v
    }
    /// What the server is to be asked of them, for the day that comes.
    pub(super) fn lives_asked(&self, day: i64) -> Vec<String> {
        (self.bonds_due().into_iter())
            .filter_map(|k| {
                crate::fates::asked(
                    BOND,
                    self.lives.bonds[k].id,
                    &self.bond_facts(k, day),
                    &self.bond_may(k, day),
                )
            })
            .collect()
    }

    pub(super) fn lives_day(&mut self, day: i64) {
        // who comes home
        let home: Vec<String> = (self.lives.away.iter())
            .filter(|a| a.1 <= day)
            .map(|a| a.0.clone())
            .collect();
        if !home.is_empty() {
            self.lives.away.retain(|a| a.1 > day);
            self.lives.seen_to = false;
            for k in home {
                let t = (self.lives.bonds.iter())
                    .find(|b| b.a == k || b.b == k)
                    .map(|b| b.town);
                if let Some(t) = t {
                    let s = format!("{} has come home, and says that it is the same everywhere, only with other soup.", who(&k));
                    self.life_told(day, t, s, true);
                }
            }
        }
        if self.trade_town().is_some() {
            self.lives.town = self.trade_town();
        }
        let Some(t) = self.lives.town else { return };
        self.pair_up(t, day);
        for k in self.bonds_due() {
            let (may, own) = (self.bond_may(k, day), self.bond_own(k, day));
            let lot = self.rng.f();
            let id = self.lives.bonds[k].id;
            self.lives.bonds[k].last = day;
            if let Some(m) = (self.fates.word).settle((BOND, id, day), &may, &own, lot) {
                self.bond_does(k, m, day);
            }
        }
    }
    fn life_told(&mut self, day: i64, t: usize, s: String, aloud: bool) {
        if aloud && self.trade_town() == Some(t) {
            self.msg(&s, C_LORE);
        }
        self.lives.notes.push((day, t, s));
        if self.lives.notes.len() > NOTES {
            self.lives.notes.remove(0);
        }
    }
    /// What they fell out about.
    fn bone(&mut self, t: usize) -> String {
        let e = &self.sim.economy;
        if e.towns[t].short[crate::economy::GRAIN] > 0.05 && self.rng.chance(0.7) {
            return "about who had the last loaf".into();
        }
        if e.ill(t) > 0.0 && self.rng.chance(0.6) {
            return "about whose cough it was".into();
        }
        if let Some(w) = e.war_of(t).filter(|_| self.rng.chance(0.6)) {
            return format!("about {}, and whose fault it is", name(w.foe(t)));
        }
        let old: Vec<String> = (self.lives.notes.iter().rev())
            .filter(|n| n.2.contains("fallen out"))
            .take(6)
            .map(|n| n.2.clone())
            .collect();
        let all = [
            "about a ladder that was lent, and what came back",
            "about a goose. Both of them say that it was not about the goose",
            "about something that was said in the year of the flood",
            "about a wall, and which side of it is the front",
            "about who sang flat",
            "about a debt of four copper pieces. It has been counted, by both, and it is four",
            "about the pig, and what it ate, and whose it was when it ate it",
            "about a joke. It was explained; and that was the end of it",
            "about who was to have asked whom to the harvest supper",
            "about a recipe for pickled eggs, which one of them has given away",
            "about a hat. It did look better on the other one",
            "about something that one of them dreamt that the other had done",
        ];
        let new: Vec<&str> = (all.into_iter())
            .filter(|s| !old.iter().any(|o| o.contains(s)))
            .collect();
        (*self.rng.pick(&new)).into()
    }
    fn bond_does(&mut self, k: usize, m: usize, day: i64) {
        let b = self.lives.bonds[k].clone();
        let (x, y) = (who(&b.a).to_string(), who(&b.b).to_string());
        let mut to = |tie: Tie| {
            let b = &mut self.lives.bonds[k];
            (b.tie, b.since) = (tie, day);
        };
        let (s, aloud) = match m {
            BEFRIEND => {
                to(Friends);
                (format!("{x} and {y} have begun to sit on the same bench."), false)
            }
            COURT => {
                to(Courting);
                let s = match self.rng.range(0, 3) {
                    0 => format!("{x} has been seen with a clean collar, outside where {y} lives."),
                    1 => format!("{x} has bought a ribbon, and has asked three people what colour {y} likes."),
                    2 => format!("{y} and {x} were seen by the well. The buckets were empty when they came home."),
                    _ => format!("{x} has written a poem. {y} has read it, and has come out of the house again all the same."),
                };
                (s, true)
            }
            WED => {
                to(Married);
                (format!("{x} and {y} are to be married today, in the square."), true)
            }
            QUARREL => {
                to(Fallen);
                let was = b.tie;
                self.lives.bonds[k].was = was;
                let what = self.bone(b.town);
                (format!("{x} and {y} have fallen out. It was {what}."), true)
            }
            MEND => {
                let was = b.was;
                to(if was == Known { Friends } else { was });
                (format!("{x} and {y} are speaking again. Nobody remembers who began."), false)
            }
            PART => {
                let Some(goes) = self.could_leave(&b) else { return };
                let to = (self.sim.economy.neighbours(b.town).into_iter())
                    .find(|&o| there(o))
                    .map_or("the hills".into(), name);
                let from = if goes == b.a { &y } else { &x };
                let s = format!("{} has shut the door, and gone to a cousin in {to}, to be where {from} is not.", who(&goes));
                self.lives.away.push((goes, day + GONE));
                self.lives.seen_to = false;
                (s, true)
            }
            _ => return,
        };
        if self.lives.carry.as_ref().is_some_and(|c| c.0 == b.id) {
            self.lives.carry = None;
        }
        self.life_told(day, b.town, s, aloud);
    }

    // ------------------------------------------------------------- seen

    /// The two who are being married today, if the player is there to see it.
    fn wedding(&self) -> Option<&Bond> {
        let t = self.trade_town()?;
        let day = Sim::day(self.time);
        (self.lives.bonds.iter())
            .find(|b| b.town == t && b.tie == Married && b.since == day && b.last == day)
    }
    /// Is this one of them, and standing up to it? (By day, and in the square.)
    pub(super) fn weds(&self, id: u32) -> bool {
        self.lives.petals > 0.0
            && self.find(id).is_some_and(|i| {
                let key = self.heart_key(i);
                self.wedding().is_some_and(|b| b.a == key || b.b == key)
            })
    }
    pub(super) fn lives_tick(&mut self, dt: f32) {
        self.lives.wait -= dt;
        if self.lives.wait > 0.0 {
            return;
        }
        self.lives.wait = 1.5;
        if !self.lives.seen_to {
            self.lives.seen_to = true;
            self.tales_away();
        }
        self.lives.petals = 0.0;
        if self.lamps_lit() || self.in_scene() {
            return;
        }
        let Some(b) = self.wedding().cloned() else { return };
        let (x, y) = self.map.city_mid(b.town);
        if self.ents[0].dist(x as f32, y as f32) > 26.0 || self.foes_near() {
            return;
        }
        let (Some(i), Some(j)) = (self.person_of(&b.a), self.person_of(&b.b)) else {
            return;
        };
        if self.abed(self.ents[i].id) || self.abed(self.ents[j].id) {
            return;
        }
        // (one clear spot, and the same all day)
        let day = b.since;
        if self.lives.spot.is_none_or(|s| s.0 != day || s.1 != b.town) {
            self.lives.spot = self.rival_spot(b.town).map(|at| (day, b.town, at));
        }
        let Some((_, _, at)) = self.lives.spot else {
            return;
        };
        self.lives.petals = 1.0;
        for (n, k) in [i, j].into_iter().enumerate() {
            let to = (at.0 + n as i32, at.1);
            let (kx, ky) = self.ents[k].tile();
            if (kx, ky) != to && self.ents[k].path.is_empty() {
                // (out of sight they are there already)
                let w = self.walker(k);
                let far = self.ents[k].dist(self.ents[0].x, self.ents[0].y);
                match self.map.find_path_as(kx, ky, to.0, to.1, 1, w) {
                    Some(p) if far < 24.0 => self.ents[k].path = p,
                    None if far < 13.0 => {}
                    _ => (self.ents[k].x, self.ents[k].y) = (to.0 as f32, to.1 as f32),
                }
            }
        }
        if self.ents[i].dist(self.ents[j].x, self.ents[j].y) < 2.5 && self.rng.chance(0.4) {
            self.spell_fx(FX_PETALS, i, j, 0, false);
            let near: Vec<usize> = (1..self.ents.len())
                .filter(|&k| k != i && k != j && self.at_large(k))
                .filter(|&k| self.ents[k].dist(at.0 as f32, at.1 as f32) < 10.0)
                .collect();
            if !near.is_empty() {
                let k = *self.rng.pick(&near);
                let line = *self.rng.pick(&[
                    "Long may they live!",
                    "I give it a year. Hurrah!",
                    "I am not crying. It is the petals.",
                    "Kiss! Kiss! There is soup!",
                ]);
                self.ents[k].talk(line, C_LIFE);
            }
        }
    }
    /// Where the wedding is, for the map.
    pub(super) fn wedding_mark(&self) -> Option<(&'static str, String, (f32, f32))> {
        let b = self.wedding().filter(|_| self.lives.petals > 0.0)?;
        let at = self.lives.spot?.2;
        let s = format!("The wedding of {} and {}", short(&b.a), short(&b.b));
        Some(("💐", s, (at.0 as f32, at.1 as f32)))
    }
    /// Is there a wedding in town `t` today?
    pub(super) fn wedding_in(&self, t: usize) -> bool {
        let day = Sim::day(self.time);
        (self.lives.bonds.iter()).any(|b| b.town == t && b.tie == Married && b.since == day)
    }
    /// The town that the crow has come to is looked at as if one had walked in:
    /// who is what to whom.
    pub(super) fn lives_look(&mut self) {
        if let Some(t) = self.trade_town() {
            self.lives.town = Some(t);
            self.pair_up(t, Sim::day(self.time));
        }
    }
    /// Those who have gone off for a while, for `tales_away`.
    pub(super) fn gone_off(&self) -> Vec<u32> {
        (self.lives.away.iter())
            .filter_map(|a| self.person_of(&a.0))
            .map(|i| self.ents[i].id)
            .collect()
    }

    // ------------------------------------------------------------ heard

    /// The nearest thing to their heart: whose, and how it is.
    fn dearest(&self, key: &str) -> Option<&Bond> {
        (self.lives.bonds.iter())
            .filter(|b| (b.a == key || b.b == key) && b.tie != Known)
            .max_by_key(|b| (b.tie == Fallen, b.tie == Courting, b.since))
    }
    /// How it is between them and somebody, if they are greeted.
    pub(super) fn life_says(&self, i: usize) -> Option<String> {
        if self.lives.bonds.is_empty() {
            return None;
        }
        let key = self.heart_key(i);
        let b = self.dearest(&key)?;
        let o = short(if b.a == key { &b.b } else { &b.a });
        if self.lives.away.iter().any(|a| a.0 == b.a || a.0 == b.b) {
            return Some(format!("{o} has gone. I had a thing to say to {o}. It was quite short."));
        }
        let new = Sim::day(self.time) - b.since < 2;
        Some(match (b.tie, new) {
            (Friends, _) => format!("If thou seest {o}, say that I have kept the seat."),
            (Courting, true) => format!("Dost thou know {o}? No reason. Do I look well?"),
            (Courting, _) => format!("{o} laughed at something I said. I have been trying to remember what it was."),
            (Married, true) => format!("I am married! To {o}! Since breakfast!"),
            (Married, _) => format!("{o} says that I snore. I have never heard it."),
            (Fallen, _) if b.was == Married => format!("{o} sleeps at the front now, and I at the back. The cat goes between us."),
            (Fallen, _) => format!("I do not speak to {o}. Thou mayest say so. Say it LOUDLY."),
            _ => return None,
        })
    }
    /// What two of them talk of, who are something to one another.
    pub(super) fn bond_words(&self, a: usize, b: usize) -> Option<Vec<String>> {
        let (ka, kb) = (self.heart_key(a), self.heart_key(b));
        let x = self.bond_of(&ka, &kb)?;
        let (na, nb) = (short(&ka).to_string(), short(&kb).to_string());
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let n = (hash(x.id as i32, self.clock as i32 / 40, 0x11fe) * 2.0) as usize;
        Some(match (x.tie, n) {
            (Known, _) => return None,
            (Friends, 0) => own(&["I kept thee half.", "Half of what?", "It WAS a pie."]),
            (Friends, _) => own(&[
                "Dost thou remember when we were young?",
                "That was on Tuesday.",
                "We were younger.",
            ]),
            (Courting, 0) => vec![
                format!("{nb}."),
                format!("{na}."),
                "It is a fine evening.".into(),
                "It is the morning.".into(),
                "It is a fine one of those, too.".into(),
            ],
            (Courting, _) => own(&[
                "I made thee this.",
                "Oh! It is a... It is lovely.",
                "It is a spoon.",
                "I KNEW it was a spoon.",
            ]),
            (Married, 0) => own(&[
                "Thou hast left the door open again.",
                "I like to hear thee say it.",
            ]),
            (Married, _) => own(&["What are we having?", "Soup.", "With what in it?", "Hope."]),
            (Fallen, 0) => own(&["...", "...", "I said NOTHING.", "I heard thee say it."]),
            (Fallen, _) => own(&[
                "Tell them that they are standing in my way.",
                "There is nobody else here.",
                "Then tell NOBODY.",
            ]),
        })
    }
    /// Two near the player who have fallen out, and two who are courting: by
    /// their places among all, and the number of the bond.
    #[allow(clippy::type_complexity)]
    pub(super) fn ties_near(
        &self,
        r: f32,
    ) -> (Option<(usize, usize, u32)>, Option<(usize, usize, u32)>) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let find = |tie: Tie| {
            (self.lives.bonds.iter())
                .filter(|b| b.tie == tie && Some(b.town) == self.lives.town)
                .find_map(|b| {
                    let (i, j) = (self.person_of(&b.a)?, self.person_of(&b.b)?);
                    let near = |i: usize| {
                        self.ents[i].dist(px, py) < r
                            && self.at_large(i)
                            && !self.occupied_in_street(self.ents[i].id)
                    };
                    (near(i) && near(j)).then_some((i, j, b.id))
                })
        };
        (find(Fallen), find(Courting))
    }
    /// They have had it out in the street, and are the better for it.
    pub(super) fn bond_mends(&mut self, id: u32) {
        let day = Sim::day(self.time);
        if let Some(k) = (self.lives.bonds.iter()).position(|b| b.id == id && b.tie == Fallen) {
            self.lives.bonds[k].last = day;
            self.bond_does(k, MEND, day);
        }
    }
    /// They have been for a walk: so much the sooner will they dare to ask.
    pub(super) fn bond_closer(&mut self, id: u32) {
        let day = Sim::day(self.time);
        if let Some(b) = (self.lives.bonds.iter_mut()).find(|b| b.id == id && b.tie == Courting) {
            b.since = (b.since - 1).max(day - ENGAGED);
        }
    }
    /// What there is to know of somebody's heart, for one who looks on.
    pub(super) fn heart_told(&self, i: usize) -> Option<String> {
        if self.lives.bonds.is_empty() {
            return None;
        }
        let key = self.heart_key(i);
        let b = self.dearest(&key)?;
        let o = short(if b.a == key { &b.b } else { &b.a });
        let n = (Sim::day(self.time) - b.since).max(0);
        let k = (hash(self.ents[i].id as i32, b.id as i32, 0x11ed) * 4.0) as usize % 4;
        let days = match n {
            0 => "since today".to_string(),
            1 => "since yesterday".into(),
            n => format!("these {n} days"),
        };
        Some(match b.tie {
            Friends => format!("A friend of {o}, {days}. {}", [
                "They sit on the same bench.",
                "Neither has ever said so.",
                "They have a joke about a bucket, which nobody else understands.",
                "It began with a borrowed spade.",
            ][k]),
            Courting => format!("Courting {o}, {days}. {}", [
                "Nobody is supposed to know. Everybody does.",
                "Has practised what to say, on the goat.",
                "Has washed twice this week.",
                "Goes the long way round, past a certain window.",
            ][k]),
            Married => format!("Married to {o}, {days}. {}", [
                "There has been one quarrel, about a spoon.",
                "Still says the name for no reason.",
                "Has learned to like cabbage.",
                "They have bought a clock. It does not go.",
            ][k]),
            Fallen => format!("Has not spoken to {o}, {days}. {}", [
                "Has thought of nine things to say.",
                "Would, if the other began.",
                "Looks up whenever the door goes.",
                "Tells everybody that it does not matter.",
            ][k]),
            Known => return None,
        })
    }
    /// How much the sooner these two stop for a word.
    pub(super) fn drawn_to(&self, a: usize, b: usize) -> f32 {
        if self.lives.bonds.is_empty() {
            return 0.0;
        }
        match self.bond_of(&self.heart_key(a), &self.heart_key(b)) {
            Some(x) if x.tie != Known => 5.0,
            _ => 0.0,
        }
    }
    /// What one may do for them.
    pub(crate) fn life_asks(&self, i: usize) -> Vec<(String, String)> {
        if self.lives.bonds.is_empty() || !self.at_large(i) {
            return vec![];
        }
        let (key, id) = (self.heart_key(i), self.ents[i].id);
        let mut v = vec![];
        let mut ask = |l: String, c: &str, n: u32| v.push((l, format!("life:{c}:{n}:{id}")));
        if let Some((n, to)) = &self.lives.carry {
            if *to == key {
                if let Some(b) = self.lives.bonds.iter().find(|b| b.id == *n) {
                    let from = short(if b.a == key { &b.b } else { &b.a });
                    if b.tie == Fallen {
                        ask(format!("{from} says that it has gone on long enough"), "word", *n);
                    } else {
                        ask(format!("This is from {from}"), "flower", *n);
                    }
                }
            }
        }
        let day = Sim::day(self.time);
        for b in (self.lives.bonds.iter()).filter(|b| b.a == key || b.b == key) {
            let other = if b.a == key { &b.b } else { &b.a };
            let gone = self.lives.away.iter().any(|a| a.0 == *other);
            let carried = self.lives.carry.as_ref().is_some_and(|c| c.0 == b.id);
            match b.tie {
                Fallen if !gone && !carried => {
                    ask(format!("Shall I speak to {} for thee?", short(other)), "carry", b.id)
                }
                Courting if !gone && !carried && day - b.since < ENGAGED => {
                    ask(format!("Shall I take {} a flower from thee?", short(other)), "carry", b.id)
                }
                Married if b.since == day && b.last == day && self.pl.gold >= JOY => {
                    ask(format!("I wish you both joy · {JOY} gp"), "joy", b.id)
                }
                _ => {}
            }
        }
        v
    }
    pub(crate) fn life_cmd(&mut self, what: &str, n: u32, id: u32) {
        let Some(i) = self.find(id).filter(|_| !self.pl.ghost) else {
            return;
        };
        let cmd = format!("life:{what}:{n}:{id}");
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0
            || !self.life_asks(i).iter().any(|a| a.1 == cmd)
        {
            return;
        }
        let day = Sim::day(self.time);
        let key = self.heart_key(i);
        let Some(k) = self.lives.bonds.iter().position(|b| b.id == n) else {
            return;
        };
        let b = self.lives.bonds[k].clone();
        let other = if b.a == key { b.b.clone() } else { b.a.clone() };
        let (o, t) = (short(&other).to_string(), b.town);
        let line = match what {
            "carry" => {
                self.lives.carry = Some((n, other.clone()));
                if b.tie == Fallen {
                    self.msg(&format!("Thou art to tell {} that it has gone on long enough. ({} is in {}.)", o, who(&other), name(b.town)), C_GOOD);
                    "Say that it was not MY fault. No. Leave that out.".to_string()
                } else {
                    self.msg(&format!("Thou hast a flower, somewhat sat upon, for {}.", who(&other)), C_GOOD);
                    "Do not say that I was nervous. Was I nervous?".into()
                }
            }
            "word" => {
                self.lives.carry = None;
                // (they listen to somebody they like)
                let r = self.regard(i) as f32 / 100.0;
                if self.rng.f() < (0.6 + 0.6 * r).clamp(0.15, 0.95) {
                    let b = &mut self.lives.bonds[k];
                    b.tie = if b.was == Known { Friends } else { b.was };
                    (b.since, b.last) = (day - 1, day);
                    self.regard_by(i, 12);
                    if let Some(j) = self.person_of(&other) {
                        self.regard_by(j, 12);
                    }
                    self.pl.karma = (self.pl.karma + 150).min(15000);
                    let s = format!("{} and {} are speaking again; and it was a stranger who saw to it.", who(&key), who(&other));
                    self.life_told(day, t, s, true);
                    format!("Did {o} say that? In those words? ... Well. I was on my way there anyway.")
                } else {
                    self.lives.bonds[k].last = day;
                    format!("{o} may say it again, in the square, on both knees.")
                }
            }
            "flower" => {
                self.lives.carry = None;
                // (and so it is sooner)
                self.lives.bonds[k].since = b.since.min(day - ENGAGED);
                self.regard_by(i, 10);
                if let Some(j) = self.person_of(&other) {
                    self.regard_by(j, 10);
                }
                self.spell_fx(FX_PETALS, i, i, 0, true);
                format!("From {o}? For ME? Turn round. I am going to smile, and I do not want it seen.")
            }
            "joy" => {
                self.pl.gold -= JOY;
                self.lives.bonds[k].last = day - 1; // (once)
                self.regard_by(i, 20);
                if let Some(j) = self.person_of(&other) {
                    self.regard_by(j, 20);
                }
                self.sfx_me(sfx::S_COIN);
                self.spell_fx(FX_PETALS, i, i, 0, true);
                "Thou shalt be asked to the christening! Of the goose; we have a goose.".into()
            }
            _ => return,
        };
        self.ents[i].talk(&line, C_LIFE);
        self.touch_ui();
    }

    // --------------------------------------------------- shown, and kept

    /// For the page of a town: what is told of its people.
    pub(super) fn life_rows(&self, t: usize) -> Vec<Row> {
        (self.lives.notes.iter().rev())
            .filter(|n| n.1 == t)
            .take(5)
            .map(|n| Row::new("💬", &n.2, &self.sim.date_str(n.0)))
            .collect()
    }
    pub fn lives_line(&self) -> String {
        let l = &self.lives;
        let kept = crate::economy::kept_as;
        let bonds: Vec<String> = (l.bonds.iter())
            .map(|b| {
                let ix = |t: Tie| TIES.iter().position(|x| *x == t).unwrap_or(0);
                format!(
                    "{},{},{},{},{},{},{},{}",
                    b.id, kept(b.town), ix(b.tie), ix(b.was), b.since, b.last, b.a, b.b
                )
            })
            .collect();
        let away: Vec<String> = l.away.iter().map(|a| format!("{},{}", a.1, a.0)).collect();
        let notes: Vec<String> = (l.notes.iter())
            .map(|n| format!("{},{},{}", n.0, kept(n.1), n.2.replace(['|', '~', '\n'], " ")))
            .collect();
        format!(
            "{}|{}|{}|{}|{}",
            l.next,
            l.town.map_or(-1, |t| kept(t) as i64),
            bonds.join(";"),
            away.join(";"),
            notes.join("~")
        )
    }
    pub fn lives_from(s: &str) -> Lives {
        let v: Vec<&str> = s.splitn(5, '|').collect();
        let [next, town, bonds, away, notes] = v[..] else {
            return Lives::default();
        };
        let town_of = |s: &str| {
            (s.parse::<usize>().ok())
                .map(crate::economy::kept_town)
                .filter(|&t| t < TOWNS && there(t))
        };
        let tie = |s: &str| s.parse().ok().and_then(|n: usize| TIES.get(n)).copied();
        Lives {
            next: next.parse().unwrap_or(0),
            town: town_of(town),
            bonds: (bonds.split(';'))
                .filter_map(|b| {
                    let v: Vec<&str> = b.splitn(8, ',').collect();
                    let [id, town, t, was, since, last, a, b] = v[..] else {
                        return None;
                    };
                    Some(Bond {
                        id: id.parse().ok()?,
                        town: town_of(town)?,
                        tie: tie(t)?,
                        was: tie(was)?,
                        since: since.parse().ok()?,
                        last: last.parse().ok()?,
                        a: a.into(),
                        b: b.into(),
                    })
                })
                .take(ALL)
                .collect(),
            away: (away.split(';'))
                .filter_map(|a| a.split_once(','))
                .filter_map(|(d, k)| Some((k.to_string(), d.parse().ok()?)))
                .collect(),
            notes: (notes.split('~'))
                .filter_map(|n| {
                    let v: Vec<&str> = n.splitn(3, ',').collect();
                    let [d, t, s] = v[..] else { return None };
                    Some((d.parse().ok()?, town_of(t)?, s.to_string()))
                })
                .take(NOTES)
                .collect(),
            ..Default::default()
        }
    }
    pub(super) fn lives_console(&mut self, m: usize) -> String {
        let day = Sim::day(self.time);
        self.lives.town = self.trade_town().or(self.lives.town);
        let Some(t) = self.lives.town else {
            return "not in a town".into();
        };
        self.pair_up(t, day);
        let k = (0..self.lives.bonds.len())
            .find(|&k| self.lives.bonds[k].town == t && self.bond_may(k, day + ENGAGED).contains(&m));
        match k {
            Some(k) => {
                self.lives.bonds[k].last = day;
                self.bond_does(k, m, day);
                self.lives.notes.last().map_or(String::new(), |n| n.2.clone())
            }
            None => "there is nobody here for whom it is time for that".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{DUSKHOLD, TOWN};
    use crate::sim::DAY;

    fn at(t: usize) -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        g.update(0.05);
        go(&mut g, t);
        g
    }
    fn go(g: &mut Game, t: usize) {
        let (x, y) = g.map.city_mid(t);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.ents[0].path.clear();
    }
    fn stand_by(g: &mut Game, key: &str) -> u32 {
        let i = g.person_of(key).unwrap();
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x + 1.0, g.ents[i].y);
        g.ents[i].id
    }

    #[test]
    fn every_town_has_pairs_and_much_becomes_of_them() {
        let mut g = at(TOWN);
        let mut lone = vec![];
        for t in (0..TOWNS).filter(|&t| there(t)) {
            g.pair_up(t, 1);
            let n = g.lives.bonds.iter().filter(|b| b.town == t).count();
            assert!(n <= PAIRS);
            if n < 3 {
                lone.push((name(t), n));
            }
        }
        println!("few in {lone:?}");
        assert!(lone.len() < 4, "{lone:?}");
        assert!(g.lives.bonds.len() <= ALL);
        go(&mut g, DUSKHOLD);
        let mut seen = std::collections::BTreeMap::new();
        for day in 2..200 {
            g.lives_day(day);
            for b in g.lives.bonds.iter().filter(|b| b.town == DUSKHOLD && b.since == day) {
                *seen.entry(format!("{:?}", b.tie)).or_insert(0) += 1;
            }
            for k in g.bonds_due() {
                assert!(g.bond_facts(k, day).iter().all(|s| s.len() < 160));
            }
            // nobody is promised to two
            for b in g.lives.bonds.iter().filter(|b| matches!(b.tie, Courting | Married)) {
                for k in [&b.a, &b.b] {
                    let n = (g.lives.bonds.iter())
                        .filter(|x| (x.a == *k || x.b == *k) && matches!(x.tie, Courting | Married))
                        .count();
                    assert_eq!(n, 1, "{k}");
                }
            }
        }
        println!("{seen:?}, away {}", g.lives.away.len());
        for n in &g.lives.notes[..12] {
            println!("  {}", n.2);
        }
        assert!(["Friends", "Courting", "Married", "Fallen"].iter().all(|k| seen[*k] > 2));
        assert!(g.lives.notes.iter().any(|n| n.2.contains("has come home")));
        let l = Game::lives_from(&g.lives_line());
        assert_eq!((&l.bonds, &l.away, l.town), (&g.lives.bonds, &g.lives.away, g.lives.town));
        assert_eq!(l.notes.len(), g.lives.notes.len());
        assert!(Game::lives_from("x").bonds.is_empty());
    }

    #[test]
    fn one_carries_a_word_and_it_is_well_again() {
        let mut g = at(TOWN);
        let day = Sim::day(g.time);
        g.pair_up(TOWN, day);
        g.lives.bonds.truncate(1);
        let b = g.lives.bonds[0].clone();
        (g.lives.bonds[0].tie, g.lives.bonds[0].was) = (Fallen, Courting);
        let id = stand_by(&mut g, &b.a);
        assert!(g.life_says(g.find(id).unwrap()).unwrap().contains("do not speak"));
        g.ui_cmd(&format!("life:carry:{}:{id}", b.id));
        assert!(g.lives.carry.is_some());
        let id = stand_by(&mut g, &b.b);
        let i = g.find(id).unwrap();
        for _ in 0..60 {
            g.lives.carry = Some((b.id, b.b.clone()));
            if g.lives.bonds[0].tie == Fallen {
                g.life_cmd("word", b.id, id);
            }
        }
        assert_eq!(g.lives.bonds[0].tie, Courting);
        assert!(g.regard(i) > 0);
        // then a flower; and then they may marry
        g.lives.bonds[0].since = day;
        g.lives.carry = Some((b.id, b.b.clone()));
        g.life_cmd("flower", b.id, id);
        assert!(g.lives.carry.is_none() && g.bond_may(0, day).contains(&WED));
    }

    #[test]
    fn a_wedding_is_held_in_the_square_and_joy_is_wished_once() {
        let mut g = at(TOWN);
        g.time = DAY * 3.4;
        let day = Sim::day(g.time);
        g.pair_up(TOWN, day);
        g.lives.bonds.truncate(1);
        g.lives.bonds[0].last = day;
        g.bond_does(0, WED, day);
        let b = g.lives.bonds[0].clone();
        go(&mut g, TOWN);
        g.pl.gold = 100;
        for _ in 0..(50.0 / 0.05) as i32 {
            g.update(0.05);
        }
        let (i, j) = (g.person_of(&b.a).unwrap(), g.person_of(&b.b).unwrap());
        let d = g.ents[i].dist(g.ents[j].x, g.ents[j].y);
        assert!(g.weds(g.ents[i].id) && d < 6.0, "{d} {:?} {:?} {:?}", g.ents[i].path, g.ents[j].path, (g.ents[i].tile(), g.ents[j].tile(), g.ents[0].tile()));
        assert!(g.wedding_mark().is_some());
        let id = stand_by(&mut g, &b.a);
        let i = g.find(id).unwrap();
        g.life_cmd("joy", b.id, id);
        assert_eq!((g.pl.gold, g.regard(i)), (80, 20));
        assert!(!g.life_asks(i).iter().any(|a| a.1.contains("joy")));
        assert!(!g.life_rows(TOWN).is_empty());
    }

    #[test]
    fn one_goes_away_and_is_not_there_and_comes_back() {
        let mut g = at(TOWN);
        g.pair_up(TOWN, 5);
        let k = (0..g.lives.bonds.len())
            .find(|&k| g.could_leave(&g.lives.bonds[k]).is_some())
            .unwrap();
        g.lives.town = Some(TOWN);
        g.lives.bonds[k].tie = Fallen;
        g.bond_does(k, PART, 5);
        let gone = g.lives.away[0].0.clone();
        g.lives.wait = 0.0;
        g.lives_tick(0.1);
        let id = g.ents[g.person_of(&gone).unwrap()].id;
        assert!(g.tales.away.contains(&id));
        g.lives_day(5 + GONE);
        g.lives.wait = 0.0;
        g.lives_tick(0.1);
        assert!(!g.tales.away.contains(&id) || !g.lives.away.is_empty());
    }
}
