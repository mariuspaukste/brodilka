//! The list of quests: every quest of the plan, where it begins, and which of
//! its endings have been found. A quest says this of itself (`about(…)` in
//! its script). The endings found are remembered for all the characters
//! played here, not for one: the page keeps them beside the saves.
use super::*;
use std::cell::RefCell;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct About {
    /// who begins it, and where they are
    pub from: String,
    pub place: String,
    pub text: String,
    pub ends: Vec<End>,
}
/// One way for a quest to end: what `keep.ending` is then, what it is called,
/// and its picture, if it has one.
#[derive(Clone, Debug)]
pub struct End {
    pub key: String,
    name: String,
    plate: Option<String>,
}
impl End {
    pub(super) fn parse(s: &str) -> Result<End, String> {
        let mut f = s.split('=').map(|f| f.trim().to_string());
        let (Some(key), Some(name)) = (f.next(), f.next()) else {
            return Err(format!("an ending is \"key=What it is called\", not '{s}'"));
        };
        let plate = f.next();
        if let Some(p) = plate.as_ref().filter(|p| !crate::bake::plates::known(p)) {
            return Err(format!("there is no picture called '{p}'"));
        }
        Ok(End { key, name, plate })
    }
}
/// what is sought from here on is no quest but a celebration (`fetes.rs`)
pub(crate) const FETE: u16 = 60000;
/// what a quest with one ending has found when it is over
const TOLD: &str = "told";

thread_local! {
    /// quest and ending, and whether there is anything the page has not kept
    static FOUND: RefCell<(BTreeSet<(String, String)>, bool)> = const { RefCell::new((BTreeSet::new(), false)) };
}
/// What the page has kept: a line for each, the ending's key, then the quest.
pub fn hand_found(text: &str) {
    let all = (text.lines()).filter_map(|l| l.split_once(' '));
    FOUND.with(|f| (f.borrow_mut().0).extend(all.map(|(k, t)| (t.into(), k.into()))));
}
/// All that has been found, if there is something new in it.
pub fn take_found() -> Option<String> {
    FOUND.with(|f| {
        let mut f = f.borrow_mut();
        std::mem::take(&mut f.1).then(|| f.0.iter().map(|(t, k)| format!("{k} {t}\n")).collect())
    })
}
fn is_found(title: &str, key: &str) -> bool {
    FOUND.with(|f| f.borrow().0.contains(&(title.into(), key.into())))
}
fn find(title: &str, key: &str) {
    FOUND.with(|f| {
        let mut f = f.borrow_mut();
        if f.0.insert((title.into(), key.into())) {
            f.1 = true;
        }
    })
}

impl Tale {
    /// It has ended so; what is wrong with that, if anything is.
    pub(super) fn found(&self, how: &str) -> Option<String> {
        if self.about.ends.is_empty() {
            find(&self.title, TOLD);
        } else if self.about.ends.iter().any(|e| e.key == how) {
            find(&self.title, how);
        } else {
            return Some(format!("! {}: about() has no ending '{how}'", self.title));
        }
        None
    }
    /// How many endings it has, and how many of them have been found.
    fn endings(&self) -> (usize, usize) {
        if self.about.ends.is_empty() {
            return (1, is_found(&self.title, TOLD) as usize);
        }
        let n = (self.about.ends.iter()).filter(|e| is_found(&self.title, &e.key));
        (self.about.ends.len(), n.count())
    }
}

/// How a quest stands, for the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stands {
    UnderWay,
    New,
    Told,
}
/// A line of the list.
pub struct Entry {
    pub id: u16,
    pub title: String,
    pub sub: String,
    pub stands: Stands,
}
/// One quest's own page.
pub struct Leaf {
    pub title: String,
    pub plate: Option<String>,
    pub head: Vec<String>,
    /// its endings: what each is called, if it has been found, and whether
    /// it is this character's own
    pub ends: Vec<(Option<String>, bool)>,
    pub stands: Stands,
    pub sought: bool,
}

impl Game {
    /// The plan's quests (not those of the founded towns), and what this
    /// character has made of them.
    fn plan_tales(&self) -> impl Iterator<Item = (&Tale, Option<&Kept>, Stands)> {
        let t = &self.tales;
        (t.list.iter())
            .filter(|q| t.want.iter().any(|w| w.id == q.id))
            .map(|q| {
                let k = t.kept.get(&q.id);
                let s = match k {
                    Some(k) if k.done => Stands::Told,
                    Some(k) if k.begun => Stands::UnderWay,
                    _ => Stands::New,
                };
                (q, k, s)
            })
    }
    /// Where whoever begins a quest is.
    fn giver_at(&self, t: &Tale) -> Option<(i32, i32)> {
        Some(self.ents[self.person(&t.about.from)?].tile())
    }
    fn giver_place(&self, t: &Tale) -> String {
        if !t.about.place.is_empty() {
            return t.about.place.clone();
        }
        // (a quest that does not say: by the nearest place with a name)
        let Some((x, y)) = self.giver_at(t) else {
            return String::new();
        };
        let r = self.map.realm(x, y);
        let far = |p: &&(&'static str, i32, i32)| (p.1 - x).pow(2) + (p.2 - y).pow(2);
        let p = (self.map.pois.iter())
            .filter(|p| self.map.realm(p.1, p.2) == r)
            .min_by_key(far);
        p.map_or(String::new(), |p| {
            format!("near {}, in {}", crate::pack::t(p.0), self.realm_name(r))
        })
    }
    fn realm_name(&self, r: u8) -> &'static str {
        use crate::world::*;
        match r {
            R_NORTH => "the North",
            R_TROPICS => "the Tropics",
            R_DESERT => "the Desert",
            R_ROME => "the Roman Empire",
            R_CHINA => "the Chinese Empire",
            R_VELA => "Velaquara",
            R_NORSE => "Hrimland",
            R_ERG => "the Burning Sea",
            R_NYANZA => "Nyanza",
            R_MARCH => "the Bonemarch",
            R_ISLES => "the Sundered Sea",
            R_TOMB => "the King's House",
            _ => "the Void",
        }
    }
    /// The quests of this part of the world that stand so: who began each, or
    /// would, where, and what its end is called. (What is said of them in the
    /// street: `streets.rs`.)
    pub(in crate::game) fn quest_news(
        &self,
        realm: u8,
        stands: Stands,
    ) -> Vec<(String, String, Option<String>)> {
        self.plan_tales()
            .filter(|t| t.2 == stands && !t.0.about.from.is_empty())
            .filter(|t| (self.giver_at(t.0)).is_some_and(|(x, y)| self.map.realm(x, y) == realm))
            .map(|(t, k, _)| {
                let vals = self.tale_vals(t);
                let v = match (&t.lua, k) {
                    (None, Some(k)) => &k.vals,
                    _ => &vals,
                };
                let how = v.iter().find(|v| v.0 == "ending").map(|v| &v.1);
                let end = (t.about.ends.iter())
                    .find(|e| matches!(how, Some(Plain::Str(s)) if *s == e.key))
                    .map(|e| e.name.clone());
                (t.about.from.clone(), self.giver_place(t), end)
            })
            .collect()
    }
    /// The list: the quests under way, those not begun, the nearest first,
    /// and those told. And how many are told, and endings found, of how many.
    pub(crate) fn ledger(&self) -> (Vec<Entry>, [usize; 4]) {
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        let mut n = [0; 4];
        let mut v = vec![];
        for (t, k, stands) in self.plan_tales() {
            let (all, found) = t.endings();
            n[0] += (stands == Stands::Told) as usize;
            n[1] += 1;
            n[2] += found;
            n[3] += all;
            let far = self.giver_at(t).map_or(i32::MAX, |(x, y)| {
                let away = (self.map.realm(x, y) != here) as i32 * 1_000_000;
                away + (x - px).pow(2) + (y - py).pow(2)
            });
            let ends = match all {
                1 => String::new(),
                _ => format!(" \u{b7} {found} of {all} endings"),
            };
            let sub = match (stands, k) {
                (Stands::UnderWay, Some(k)) => k.journal.clone(),
                (Stands::Told, _) => format!("Told{ends}"),
                _ if t.about.from.is_empty() => "Nobody will say where it begins".into(),
                _ => format!("{}, {}{ends}", t.about.from, self.giver_place(t)),
            };
            let e = Entry {
                id: t.id,
                title: t.title.clone(),
                sub,
                stands,
            };
            v.push(((stands, if stands == Stands::New { far } else { 0 }), e));
        }
        v.sort_by_key(|e| e.0);
        (v.into_iter().map(|e| e.1).collect(), n)
    }
    /// The page of one quest.
    pub(crate) fn leaf(&self, id: u16) -> Option<Leaf> {
        let (t, k, stands) = self.plan_tales().find(|t| t.0.id == id)?;
        let mut head = vec![];
        if !t.about.text.is_empty() {
            head.push(t.about.text.clone());
        }
        match stands {
            // (a quest made here, that says nothing of itself)
            Stands::New if t.about.from.is_empty() => {
                head.push("Nobody will say where it begins. Ask about.".into())
            }
            Stands::New => {
                let on = self.way_to(t).map_or(String::new(), |(what, at)| {
                    let to = self.compass_to(at);
                    if what == t.title {
                        format!(" It is {to} of here.")
                    } else {
                        format!(" First take the {what}, {to} of here.")
                    }
                });
                head.push(format!(
                    "Speak with {}, {}.{on}",
                    t.about.from,
                    self.giver_place(t)
                ));
            }
            _ => head.extend(k.map(|k| k.journal.clone()).filter(|j| !j.is_empty())),
        }
        let mut mine = String::new();
        if let (Stands::Told, Some(l)) = (stands, k) {
            let vals = self.tale_vals(t);
            let v = if t.lua.is_some() { &vals } else { &l.vals };
            if let Some((_, Plain::Str(s))) = v.iter().find(|v| v.0 == "ending") {
                mine = s.clone();
            }
        }
        let ends = (t.about.ends.iter())
            .map(|e| {
                let had = e.key == mine;
                let known = had || is_found(&t.title, &e.key);
                (known.then(|| e.name.clone()), had)
            })
            .collect();
        let own = t.about.ends.iter().find(|e| e.key == mine);
        Some(Leaf {
            title: t.title.clone(),
            plate: own.and_then(|e| e.plate.clone()),
            head,
            ends,
            stands,
            sought: self.tales.seek == Some(id),
        })
    }
    /// The next place on the way to a quest's beginning: whoever begins it,
    /// or, from another realm, the moongate to take.
    fn way_to(&self, t: &Tale) -> Option<(String, (i32, i32))> {
        self.way(&t.title, self.giver_at(t)?)
    }
    /// The next place on the way to `at`, and what to call it.
    pub(crate) fn way(&self, name: &str, at: (i32, i32)) -> Option<(String, (i32, i32))> {
        let to = self.map.realm(at.0, at.1);
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        if here == to {
            return Some((name.to_string(), at));
        }
        // (no gate opens on the Sundered Sea: there is a boat, from the North)
        use crate::world::{R_ISLES, R_NORTH};
        let to = match (here, to) {
            (R_ISLES, _) => return Some(("ship home to the North".into(), self.map.ferry[7])),
            (R_NORTH, R_ISLES) => {
                return Some(("ship to the Sundered Sea".into(), self.map.ferry[6]))
            }
            (_, R_ISLES) => R_NORTH,
            _ => to,
        };
        // how many gates each realm is from there; the Void is not gone
        // through, for its gates are shut by night
        let gates = &self.map.gates;
        let from = |k: usize| self.map.realm(gates[k].0, gates[k].1);
        let mut far = [u8::MAX; 256];
        far[to as usize] = 0;
        for n in 1..8 {
            for k in 0..gates.len() {
                let (a, b) = (from(k), self.map.gate_leads_to(k));
                if (a != crate::world::R_VOID || a == here) && far[b as usize] == n - 1 {
                    far[a as usize] = far[a as usize].min(n);
                }
            }
        }
        let k = (0..gates.len())
            .filter(|&k| from(k) == here && far[here as usize] != u8::MAX)
            .filter(|&k| far[self.map.gate_leads_to(k) as usize] == far[here as usize] - 1)
            .min_by_key(|&k| (gates[k].0 - px).pow(2) + (gates[k].1 - py).pow(2))?;
        let name = crate::world::gate_name(self.map.gate_leads_to(k));
        Some((crate::pack::t(name), gates[k]))
    }
    /// What is marked for the quest that is looked for.
    pub(crate) fn sought(&self) -> Option<(String, i32, i32)> {
        let id = self.tales.seek?;
        if let Some(k) = id.checked_sub(FETE) {
            let (what, (x, y)) = self.fete_way(k as usize)?;
            return Some((what, x, y));
        }
        let (t, _, s) = self.plan_tales().find(|t| t.0.id == id)?;
        let (_, (x, y)) = self.way_to(t).filter(|_| s == Stands::New)?;
        Some((t.title.clone(), x, y))
    }
    /// A quest that has been told, to be told again, from the beginning: its
    /// people go back to where they were and to what they thought, and what it
    /// built is gone. The endings found stay found, and it pays nothing twice.
    pub(crate) fn play_again(&mut self, id: u16) {
        self.tales.sure = None;
        let told = (self.plan_tales()).any(|t| t.0.id == id && t.2 == Stands::Told);
        if !told || self.in_scene() {
            return;
        }
        let was = self.tales.kept.get(&id).cloned().unwrap_or_default();
        let sent: Vec<String> = self.tales.sent.keys().cloned().collect();
        self.tales.forget(id);
        let k = self.tales.kept.entry(id).or_default();
        k.again = true;
        self.tales_begin();
        for n in &was.felt {
            if let Some(i) = self.person(n) {
                self.regard_by(i, -self.regard(i));
            }
        }
        // (one with no day of their own does not find the way back alone)
        for n in sent {
            let Some(i) = self
                .person(&n)
                .filter(|_| !self.tales.sent.contains_key(&n))
            else {
                continue;
            };
            let (home, e) = (self.ents[i].home, &self.ents[i]);
            if self.post(i).is_none() && e.dist(home.0 as f32, home.1 as f32) > 6.0 {
                self.ents[i].path.clear();
                self.set_at(i, home);
            }
        }
        if let Some(t) = self.tales.at(id) {
            let t = self.tales.list[t].title.clone();
            self.msg(&format!("{t}: from the beginning."), C_GOOD);
        }
        self.sfx_me(sfx::S_BELL);
        self.touch_ui();
    }
    /// Mark where a quest begins, or do so no longer.
    pub(crate) fn seek(&mut self, id: u16) {
        if self.tales.seek == Some(id) {
            self.tales.seek = None;
        } else {
            self.tales.seek = Some(id);
            let way = match id.checked_sub(FETE) {
                Some(k) => self.fete_way(k as usize),
                None => (self.plan_tales())
                    .find(|t| t.0.id == id && t.2 == Stands::New)
                    .and_then(|t| self.way_to(t.0)),
            };
            if let Some((what, at)) = way {
                let to = self.compass_to(at);
                self.msg(&format!("Marked on thy map: {what}, {to} of here."), C_GOOD);
                self.win = Win::None;
            } else {
                self.tales.seek = None;
            }
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(seed: u32) -> Game {
        let plan = include_str!("../../web/studio/plan.txt");
        assert_eq!(studio::hand_plan(plan, false), "");
        let mut g = Game::new(seed);
        studio::hand_plan("", false);
        g.create("Tess", false, 0, "warrior", [0, 0, 0]);
        for _ in 0..10 {
            g.update(1.0 / 30.0);
        }
        g
    }

    #[test]
    fn every_quest_is_in_the_list_and_can_be_found() {
        for seed in [640, 1997] {
            let mut g = game(seed);
            let (v, n) = g.ledger();
            assert_eq!((v.len(), n[0], n[1], n[2]), (39, 0, 39, 0));
            assert!(n[3] > 50, "{n:?}");
            for e in &v {
                assert!(e.sub.len() > 20, "{}: {}", e.title, e.sub);
                let l = g.leaf(e.id).unwrap();
                assert!(
                    l.head.len() == 2 && l.head[1].contains("of here"),
                    "{:?}",
                    l.head
                );
                assert!(l.plate.is_none() && l.ends.iter().all(|e| e.0.is_none()));
            }
            // from each realm there is a way to every one of them, that ends
            let places = [
                (80, 90),
                (138, 290),
                (112, 365),
                (60, 676),
                (118, 1002),
                (153, 784),
                (120, 1890),
            ];
            for (x, y) in places {
                for e in &v {
                    (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
                    let mut hops = 0;
                    loop {
                        let t = g.plan_tales().find(|t| t.0.id == e.id).unwrap().0;
                        let (what, at) = g.way_to(t).unwrap_or_else(|| panic!("{}", e.title));
                        if what == e.title {
                            break;
                        }
                        let sea = [g.map.ferry[6], g.map.ferry[7]];
                        let (x, y) = match sea.iter().position(|&p| p == at) {
                            Some(k) => sea[k ^ 1],
                            None => {
                                let k = g.map.gates.iter().position(|&p| p == at).unwrap();
                                g.map.gates[k ^ 1]
                            }
                        };
                        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
                        hops += 1;
                        assert!(hops < 5, "{} from {x}, {y}", e.title);
                    }
                }
            }
        }
    }

    #[test]
    fn what_scripts_call_their_endings_is_in_the_list() {
        let g = game(640);
        for q in &g.tales.want {
            let t = g.tales.list.iter().find(|t| t.id == q.id).unwrap();
            for how in ["keep.ending = \"", "finale(\"", " close(\""] {
                for s in q.lua.split(how).skip(1) {
                    let key = s.split('"').next().unwrap();
                    assert!(
                        t.about.ends.iter().any(|e| e.key == key),
                        "{}: {key}",
                        t.title
                    );
                }
            }
            for e in &t.about.ends {
                assert!(q.lua.matches(&e.key).count() > 1, "{}: {}", t.title, e.key);
            }
        }
    }

    #[test]
    fn a_quest_is_marked_and_its_ending_kept_for_the_next_character() {
        let mut g = game(640);
        g.ui_cmd("open:quests");
        assert_eq!(g.win, Win::Quests);
        assert!(g.ui_json().contains("0 of 39 told"));
        g.ui_cmd("leaf:20");
        assert_eq!(g.win, Win::Quest(20));
        assert!(g.ui_json().contains("Moongate to China"));
        g.ui_cmd("seek:20");
        let marked = |g: &Game| {
            g.tale_marks()
                .iter()
                .any(|m| m.0.contains("A Lamp and a Cloth"))
        };
        assert!(marked(&g) && g.win == Win::None);
        // it is kept with the character
        let mut h = game(640);
        assert!(!marked(&h) && h.load(&g.save()));
        h.update(1.0 / 30.0);
        assert!(marked(&h));
        assert!(take_found().is_none());
        let k = h.tales.at(20).unwrap();
        assert!(h.tales.list[k].found("nowhere").is_some());
        assert!(h.tales.list[k].found("socks").is_none());
        let all = take_found().unwrap();
        assert_eq!(all, "socks A Lamp and a Cloth\n");
        assert!(take_found().is_none());
        hand_found("hers A Star by Appointment\ntold A Letter to Velaquara\n");
        assert!(take_found().is_none());
        assert_eq!(h.ledger().1[2], 3);
        let l = h.leaf(20).unwrap();
        assert_eq!(l.ends.iter().filter(|e| e.0.is_some()).count(), 1);
        // the picture is for whoever has seen it through
        assert!(l.plate.is_none());
        h.tales.kept.get_mut(&20).unwrap().begun = true;
        assert!(!marked(&h));
    }
}
