//! Finding out where a fever came from (`economy/origin.rs`).
//!
//! 1. In any town that has the fever one may ask **where it came from**: by its
//!    yellow flag, or on the town's page. A caravan brought it; out of such a town;
//!    and so back, from town to town, to where nobody brought it.
//! 2. There, three **places** can be looked into (the alchemist's cellar only by
//!    night, or hidden), and three **witnesses** heard, of whom one lies.
//! 3. And then one says what it was, to the council or to the street; or is paid
//!    to say nothing.
//!
//! All that one knows is on one page (`Win::Case`).
use super::*;
use crate::economy::origin::{Cause, Ear, Verdict, CAUSES, CELLAR};
use crate::economy::{name, region_of, TOWNS};
use crate::ui::{Row, WinJ};

const REWARD: i64 = 400;
pub const PLACES: [(&str, &str, &str); 3] = [
    (
        "🪣",
        "the well",
        "The well has been boarded over, and one of the boards is loose.",
    ),
    (
        "🧪",
        "the alchemist's cellar",
        "A hatch, and a lock that has been oiled lately.",
    ),
    (
        "🪦",
        "the new graves",
        "The earth is fresh. There is a bell on a string, for whoever should wake.",
    ),
];
pub const WITNESSES: [&str; 3] = [
    "the well-keeper",
    "the alchemist's clerk",
    "the porter of the gate",
];

impl Game {
    /// Is there anything of it to be asked in town `t`?
    fn case_here(&self, t: usize) -> bool {
        self.sim.economy.case_at(t).is_some()
    }
    /// The places and witnesses are out, in the town where it began, once one
    /// knows that it did.
    pub(super) fn case_stands(&self, t: usize) -> bool {
        (self.sim.economy.case()).is_some_and(|c| c.taken && c.origin == t && c.traced())
    }
    /// On a town's page.
    pub(super) fn case_rows(&self, t: usize) -> Vec<Row> {
        let mut v = vec![];
        let Some(c) = self.sim.economy.case_at(t) else {
            return v;
        };
        let here = self.trade_town() == Some(t) && !self.pl.ghost;
        if !c.known.contains(&t) && here {
            v.push(
                Row::new(
                    "🔎",
                    "Where did the fever come from?",
                    "Somebody will know who brought it",
                )
                .btn("Ask", &format!("case:ask:{t}")),
            );
        }
        if c.taken {
            v.push(
                Row::new("🔎", "Whence the fever", &self.case_next())
                    .btn("What I know", "case:open"),
            );
        }
        v
    }
    /// What there is to do next.
    fn case_next(&self) -> String {
        let Some(c) = self.sim.economy.case() else {
            return String::new();
        };
        if c.traced() {
            let left = c.found.iter().chain(&c.heard).filter(|b| !**b).count();
            return match left {
                0 => format!(
                    "It began in {}. There is nothing left to ask",
                    name(c.origin)
                ),
                n => format!("It began in {}: {n} more to see or hear", name(c.origin)),
            };
        }
        c.next()
            .map_or(String::new(), |t| format!("Ask in {}", name(t)))
    }
    /// For the Chronicle.
    pub(super) fn case_marks(&self) -> Vec<(&'static str, String, (f32, f32))> {
        let Some(c) = (self.sim.economy.case()).filter(|c| c.taken) else {
            return vec![];
        };
        let t = if c.traced() { Some(c.origin) } else { c.next() };
        let (x, y) = self.ents[0].tile();
        let Some(t) = t.filter(|&t| self.map.trade_region(x, y) == Some(region_of(t))) else {
            return vec![];
        };
        let p = self.map.city_mid(t);
        let s = format!("Whence the fever: {}", self.case_next());
        vec![("🔎", s, (p.0 as f32, p.1 as f32))]
    }
    fn cause_said(&self, c: Cause, suspect: usize) -> (&'static str, String) {
        match c {
            Cause::Spy => (
                "🗡️",
                format!("{} did it", cap(&name(suspect.min(TOWNS - 1)))),
            ),
            Cause::Alchemist => ("🧪", "It was the alchemist, for the money".into()),
            Cause::Well => ("🪣", "It was the well, and nobody's doing".into()),
            Cause::Chance => ("🎲", "A stranger brought it. It was chance".into()),
        }
    }
    /// All that one knows.
    pub(crate) fn case_window(&self) -> Option<WinJ> {
        let e = &self.sim.economy;
        let c = e.case().filter(|c| c.taken)?;
        let mut w = WinJ::new("map", "Whence the fever");
        w.head.push(format!("{}.", self.case_next()));
        for &t in &c.known {
            let s = match c.brought_to(t) {
                Some(f) => format!("To {} it came with a caravan, out of {}.", name(t), name(f)),
                None => format!("To {} nobody brought it. It began there.", name(t)),
            };
            w.rows.push(Row::new("🐫", &s, ""));
        }
        if c.traced() {
            for k in 0..3 {
                if c.found[k] {
                    w.rows
                        .push(Row::new(PLACES[k].0, &c.finds(k), &cap(PLACES[k].1)));
                }
            }
            for k in 0..3 {
                if c.heard[k] {
                    let s = format!("\"{}\"", c.says(k));
                    w.rows.push(Row::new("💬", &s, &cap(WITNESSES[k])));
                }
            }
            if self.trade_town() == Some(c.origin) && !self.pl.ghost {
                w.rows.push(Row::new(
                    "⚖️",
                    "And what wilt thou say that it was?",
                    "The council pays, and wants to be shown. The street believes anything",
                ));
                for (k, x) in CAUSES.into_iter().enumerate() {
                    if x == Cause::Spy && c.suspect >= TOWNS {
                        continue;
                    }
                    let (icon, s) = self.cause_said(x, c.suspect);
                    w.rows.push(
                        Row::new(icon, &s, "")
                            .btn("Council", &format!("case:council:{k}"))
                            .btn("Street", &format!("case:street:{k}")),
                    );
                }
                if let Some(gold) = e.hush() {
                    w.rows.push(
                        Row::new(
                            "🤫",
                            "Say nothing",
                            &format!("Somebody would give {gold} gold for that. It would not be the last fever"),
                        )
                        .btn("Take it", "case:hush"),
                    );
                }
            }
        }
        w.foot("Let it be", "case:drop");
        Some(w)
    }

    pub(crate) fn case_cmd(&mut self, what: &str, n: usize) {
        if self.pl.ghost {
            return;
        }
        let here = self.trade_town();
        match what {
            "open" if self.sim.economy.case().is_some_and(|c| c.taken) => self.win = Win::Case,
            "drop" => {
                if let Some(c) = &mut self.sim.economy.polity.cases.open {
                    (c.taken, c.known) = (false, vec![]);
                }
                self.win = Win::None;
            }
            "ask" if here == Some(n) && self.case_here(n) => {
                if !self.sim.economy.take_up(n) {
                    self.msg("One thing at a time: there is another fever that thou art asking after. (The Chronicle knows; and it can be let be.)", C_WARN);
                    self.win = Win::Case;
                    self.touch_ui();
                    return;
                }
                let Some(c) = &mut self.sim.economy.polity.cases.open else {
                    return;
                };
                c.taken = true;
                if !c.known.contains(&n) {
                    c.known.push(n);
                }
                let s = match c.brought_to(n) {
                    Some(f) => format!("\"It came in with a caravan, out of {}. The drover is in the third row, by the wall. Ask there.\"", name(f)),
                    None => "\"Nobody brought it. It was here one morning. Ask at the well; ask the alchemist's clerk, and the porter. And look at the graves: they lie in the order they came.\"".into(),
                };
                self.msg(&s, C_LORE);
                self.win = Win::Case;
                self.halls_dress();
            }
            "hear" | "look" if n < 3 && here.is_some_and(|t| self.case_stands(t)) => {
                if what == "look" && n == CELLAR && !self.lamps_lit() && !self.pl.hidden {
                    self.msg("The clerk is standing on it. By night he goes home; or he might not see thee.", C_WARN);
                    return;
                }
                let Some(c) = &mut self.sim.economy.polity.cases.open else {
                    return;
                };
                if what == "look" {
                    c.found[n] = true;
                    let s = c.finds(n);
                    self.msg(&s, C_LORE);
                } else {
                    c.heard[n] = true;
                }
                self.win = Win::Case;
            }
            "council" | "street" if n < CAUSES.len() => {
                let Some(c) = (self.sim.economy.case()).filter(|c| here == Some(c.origin)) else {
                    self.msg("That is to be said where it began.", C_WARN);
                    return;
                };
                let ear = if what == "council" {
                    Ear::Council
                } else {
                    Ear::Street
                };
                // (does he know better?)
                let knows = c.found[c.cause.proof()];
                let lot = self.rng.f();
                let Some(v) = self.sim.economy.tell(CAUSES[n], ear, lot) else {
                    return;
                };
                self.case_told(v, ear, CAUSES[n], knows);
            }
            "hush" => {
                if (self.sim.economy.case()).is_none_or(|c| here != Some(c.origin)) {
                    return;
                }
                let Some(gold) = self.sim.economy.hushed() else {
                    return;
                };
                self.pl.gold += gold;
                self.pl.karma -= 400;
                self.sfx_me(sfx::S_COIN);
                self.msg(&format!("A purse is left where thou canst find it: {gold} gold. Nobody thanks thee; that is what it is for."), C_GOLD);
                self.win = Win::None;
                self.halls_dress();
            }
            _ => return,
        }
        self.touch_ui();
    }
    fn case_told(&mut self, v: Verdict, ear: Ear, said: Cause, knows: bool) {
        match v {
            Verdict::Show => {
                self.msg("\"It may be so. Hast thou seen it with thine own eyes? No? Then go and look.\"", C_WARN);
                return;
            }
            Verdict::Not(last) => {
                self.msg(
                    if last {
                        "\"First the one thing, and now the other.\" They will hear no more of it from thee."
                    } else {
                        "They send somebody to see. He comes back, and shakes his head. Thou mayest be wrong once more."
                    },
                    C_WARN,
                );
                if last {
                    self.win = Win::None;
                }
            }
            Verdict::Believed(so) => {
                self.win = Win::None;
                let s = match (said, ear) {
                    (Cause::Spy, Ear::Council) => "The council reads it aloud, and nobody sits down again. There will be no trade with them after this; if there is nothing worse.",
                    (Cause::Spy, _) => "By evening they are breaking the windows of everybody who has an aunt there.",
                    (Cause::Alchemist, Ear::Council) => "They open his cellar, and give out what was in it. He asks for a receipt.",
                    (Cause::Alchemist, _) => "They go to his shop with torches. The medicine burns blue, and then green. It had been for them.",
                    (Cause::Well, Ear::Council) => "They dig a new one. The Healers bless it, and then boil it.",
                    (Cause::Well, _) => "They fill it in with their hands, that same night. It is a mile to the next.",
                    (Cause::Chance, Ear::Council) => "It is quiet for a while. \"Nobody, then,\" says somebody. It seems to be harder than the other thing.",
                    (Cause::Chance, _) => "They hear thee out, and go home. One of them lays a flower on the rat-catcher.",
                };
                self.msg(s, C_LORE);
                if ear == Ear::Council {
                    self.pl.gold += REWARD;
                    self.sfx_me(sfx::S_COIN);
                    self.msg(&format!("The town gives thee {REWARD} gold."), C_GOLD);
                }
                self.pl.fame += if ear == Ear::Street { 300 } else { 150 };
                // (whoever says what he knows is not so)
                if so {
                    self.pl.karma = (self.pl.karma + 300).min(15000);
                } else if knows {
                    self.pl.karma -= 500;
                }
                self.halls_dress();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::fever::{BEGINS, FEVER};
    use crate::economy::{OSTIA, ROMA};
    use crate::game::halls::Hung;

    fn at(g: &mut Game, t: usize) {
        let (x, y) = g.map.city_mid(t);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.halls_dress();
    }
    fn game(t: usize) -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.sim.economy.begin((FEVER, t, t), 0);
        g
    }
    fn id(g: &Game, h: Hung) -> u32 {
        let e = g.halls.ents.iter().find(|e| e.1 == h);
        e.unwrap_or_else(|| panic!("no {h:?}")).0
    }

    #[test]
    fn one_goes_back_and_looks_and_listens_and_says_it() {
        let mut g = game(ROMA);
        g.sim.economy.begin((FEVER, OSTIA, OSTIA), 0);
        let c = g.sim.economy.polity.cases.open.as_mut().unwrap();
        (c.origin, c.spread, c.cause) = (ROMA, vec![(OSTIA, ROMA)], Cause::Alchemist);
        c.liar = crate::economy::origin::CLERK;
        at(&mut g, OSTIA);
        // by the flag, or on the page
        let flag = g.cargo_talk(id(&g, Hung::Flag)).unwrap();
        assert!(flag.1.iter().any(|a| a.1 == format!("case:ask:{OSTIA}")));
        g.ui_cmd(&format!("case:ask:{OSTIA}"));
        assert_eq!(g.win, Win::Case);
        assert!(g.ui_json().contains(&format!("Ask in {}", name(ROMA))));
        assert!(!g.case_marks().is_empty() && !g.case_stands(OSTIA));
        // (nobody can say it from here)
        g.ui_cmd("case:council:1");
        assert!(g.sim.economy.case().is_some());
        at(&mut g, ROMA);
        assert!(!g.case_stands(ROMA));
        g.ui_cmd(&format!("case:ask:{ROMA}"));
        assert!(g.case_stands(ROMA));
        // the cellar is watched by day
        g.time = crate::sim::DAY * 2.5;
        let cellar = g.cargo_talk(id(&g, Hung::Place(1))).unwrap().1[0].1.clone();
        g.ui_cmd(&cellar);
        assert!(!g.sim.economy.case().unwrap().found[1]);
        g.ui_cmd("case:council:1");
        assert!(g.sim.economy.case().is_some(), "they want to be shown");
        g.pl.hidden = true;
        g.ui_cmd(&cellar);
        for k in 0..3 {
            let c = g.cargo_talk(id(&g, Hung::Witness(k))).unwrap().1[0]
                .1
                .clone();
            g.ui_cmd(&c);
        }
        let s = g.ui_json();
        assert!(s.contains("sixty") && s.contains("nothing laid in") && s.contains("case:hush"));
        let gold = g.pl.gold;
        g.ui_cmd("case:council:1");
        assert_eq!(g.pl.gold, gold + REWARD);
        assert!(g.sim.economy.case().is_none() && g.win == Win::None);
        assert!(!g
            .halls
            .ents
            .iter()
            .any(|e| matches!(e.1, Hung::Place(_) | Hung::Witness(_))));
        let _ = g.ui_json();
    }

    #[test]
    fn wherever_it_begins_there_is_everything_to_be_found() {
        for t in BEGINS {
            let mut g = game(t);
            let e = &mut g.sim.economy;
            // (in the worst of times, with everything else in the street)
            e.fevers[t].ill = 0.35;
            e.polity.strife.shelter[t] = e.day + 9;
            let o = e.neighbours(t)[0];
            let war = crate::economy::war::War {
                a: t,
                b: o,
                score: 0.0,
                since: e.day,
            };
            e.polity.strife.wars.push(war);
            at(&mut g, t);
            g.ui_cmd(&format!("case:ask:{t}"));
            for k in 0..3 {
                for h in [Hung::Place(k), Hung::Witness(k)] {
                    let e = g.halls.ents.iter().find(|e| e.1 == h);
                    let id = e.unwrap_or_else(|| panic!("{} {h:?}", name(t))).0;
                    // (and one can walk up to it)
                    let p = g.ents[g.alive(id).unwrap()].tile();
                    let flag = g.halls.ents.iter().find(|e| e.1 == Hung::Flag).unwrap().0;
                    let from = g.ents[g.alive(flag).unwrap()].tile();
                    (g.ents[0].x, g.ents[0].y) = (from.0 as f32, from.1 as f32);
                    g.ents[0].path.clear();
                    assert!(
                        g.walk_to(p.0, p.1, 2),
                        "{} {h:?} at {p:?} from {from:?}",
                        name(t)
                    );
                }
            }
        }
    }
}
