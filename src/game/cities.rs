//! The towns, to be followed from afar: a list of them, with who rules each
//! and what it is about, and a page for every one (`economy/polity.rs`,
//! `economy/council.rs`).
//!
//! - **Follow** a town, and a letter comes of whatever is told of it, wherever
//!   one is. (What is told in the part of the world one is in is heard anyway.)
//! - **Back** a house, in the town itself, with gold: once a day.
//! - When a council settles on something in the town one stands in, somebody
//!   there **cries** it out.
use super::*;
use crate::economy::polity::{EMBARGO, HOUSES, N_HOUSES, PACT, SHIELDS, WAR};
use crate::economy::{name, region_of, there, FOUNDED, TOWNS};
use crate::ui::{Row, WinJ};

/// what it costs to be listened to, and how much of the council it is worth
const GIFT: i64 = 100;
const WORTH: f32 = 0.05;
/// how far off a crier is still heard
const EARSHOT: f32 = 12.0;

/// The most that one is told of a morning.
const NEWS: usize = 4;
/// Of all that is told, what is said aloud in that part of the world: when there
/// is too much of it, the day-to-day business of the councils is left out first.
/// (It is all on the towns' own pages.)
pub(super) fn worth_telling(
    told: Vec<crate::economy::Told>,
    here: Option<usize>,
) -> Vec<crate::economy::Told> {
    let mut v: Vec<_> = told.into_iter().filter(|n| Some(n.0) == here).collect();
    let dull = |s: &str| {
        crate::economy::council::MOVES.iter().any(|m| {
            let end = m.comes.rsplit("{t}").next().unwrap_or("");
            !end.is_empty() && s.ends_with(end)
        })
    };
    if v.len() > NEWS {
        let mut spare = v.len() - NEWS;
        v.retain(|n| {
            let out = spare > 0 && dull(&n.1);
            spare -= out as usize;
            !out
        });
        v.truncate(NEWS + 2);
    }
    v
}

impl Game {
    /// The letters about the towns one follows, and the criers.
    pub(super) fn cities_tick(&mut self) {
        let letters = std::mem::take(&mut self.sim.economy.polity.letters);
        let (x, y) = self.ents[0].tile();
        let here = self.map.trade_region(x, y);
        for (n, s) in letters {
            if here != Some(n) {
                self.msg(&format!("✉ A letter: {s}"), C_LORE);
            }
        }
        // (once for each day; none is called out on the first after loading)
        let day = self.sim.economy.day;
        let new = self.cried != day && self.cried != i64::MIN;
        self.cried = day;
        if !new || self.pl.ghost {
            return;
        }
        let Some(t) = self.trade_town() else { return };
        let e = &self.sim.economy;
        let said = (e.polity.notes[t].iter().rev())
            .find(|n| n.day == day)
            .map(|n| e.note_line(t, n));
        let Some(s) = said else { return };
        let near = (1..self.ents.len())
            .filter(|&i| matches!(self.ents[i].k, EK::Npc(_)))
            .filter(|&i| self.ents[0].dist(self.ents[i].x, self.ents[i].y) < EARSHOT)
            .filter(|&i| self.post_of(self.ents[i].id).is_none())
            .filter(|&i| self.convoy_of(self.ents[i].id).is_none())
            .filter(|&i| self.halls_prop(self.ents[i].id).is_none())
            .min_by_key(|&i| (self.ents[0].dist(self.ents[i].x, self.ents[i].y) * 8.0) as i32);
        if let Some(i) = near {
            self.ents[i].talk(&format!("Hear ye! {s}"), 0xf0d890ff);
        }
    }

    fn city_row(&self, t: usize) -> Row {
        let e = &self.sim.economy;
        let hall = &e.polity.halls[t];
        let house = &HOUSES[hall.rules];
        let mut sub = format!("{} · {}", cap(house.name), {
            let on = e.council(t);
            crate::economy::council::MOVES[on].name
        });
        if e.ill(t) > 0.0 {
            sub.push_str(" · 🤒 fever");
        }
        for o in e.neighbours(t) {
            match e.tie(t, o) {
                PACT => sub.push_str(&format!(" · 🤝 {}", name(o))),
                EMBARGO => sub.push_str(&format!(" · 🚫 {}", name(o))),
                WAR => sub.push_str(&format!(" · ⚔️ {}", name(o))),
                _ if e.lord_of(t) == Some(o) => sub.push_str(&format!(" · ⛓️ held by {}", name(o))),
                _ => {}
            }
        }
        let star = if e.follows(t) { "★ " } else { "" };
        let row = Row::new(house.icon, &format!("{star}{}", cap(&name(t))), &sub);
        row.btn("Look on", &format!("crow:to:{t}"))
            .btn("Open", &format!("city:{t}"))
    }
    /// The list: those followed, those of this part of the world, the rest.
    pub(crate) fn cities_window(&self) -> WinJ {
        let mut w = WinJ::new("map", "Cities");
        w.tabs.push(("Places".into(), "open:map".into(), false));
        w.tabs
            .push(("Chronicle".into(), "open:chronicle".into(), false));
        w.tabs.push(("Cities".into(), "open:cities".into(), true));
        w.head.push(
            "Every town has its council, and somebody rules it. Follow one, and letters will come of it."
                .into(),
        );
        w.head.push(
            "Or look on: lie down where thou art, and see it as a crow does, and whatever goes on in it."
                .into(),
        );
        let (x, y) = self.ents[0].tile();
        let here = self.map.trade_region(x, y);
        let e = &self.sim.economy;
        let mut v: Vec<usize> = (0..TOWNS).filter(|&t| there(t)).collect();
        v.sort_by_key(|&t| (!e.follows(t), here != Some(region_of(t)), region_of(t), t));
        w.rows = v.into_iter().map(|t| self.city_row(t)).collect();
        w
    }
    /// The page of one town.
    pub(crate) fn city_window(&self, t: usize) -> Option<WinJ> {
        if !there(t) {
            return None;
        }
        let e = &self.sim.economy;
        let mut w = WinJ::new("map", &cap(&name(t)));
        w.head = e.town_page(t);
        if e.standing(t) != 0.0 {
            w.head.push(e.standing_word(t).into());
        }
        let hall = &e.polity.halls[t];
        let mine = self.trade_town() == Some(t) && !self.pl.ghost;
        // (a war, and what one has undertaken, before all else)
        w.rows.extend(self.case_rows(t));
        w.rows.extend(self.war_rows(t));
        for h in 0..N_HOUSES {
            let part = hall.part[h];
            let rules = if h == hall.rules { " · rules" } else { "" };
            let mut r = Row::new(
                HOUSES[h].icon,
                &cap(HOUSES[h].name),
                &format!("{:.0}% of the council{rules}", part * 100.0),
            );
            r.bar = part;
            if mine && hall.backed < e.day {
                r = r.btn(&format!("Back · {GIFT} gp"), &format!("back_house:{t}:{h}"));
            }
            w.rows.push(r);
        }
        for o in e.neighbours(t) {
            let feel = e.feeling(t, o);
            let icon = match e.tie(t, o) {
                PACT => "🤝",
                EMBARGO => "🚫",
                WAR => "⚔️",
                _ if e.lord_of(o) == Some(t) || e.lord_of(t) == Some(o) => "⛓️",
                _ if feel > 0.15 => "🙂",
                _ if feel < -0.15 => "😠",
                _ => "😐",
            };
            let mut r = Row::new(icon, &cap(&name(o)), &cap(e.feeling_word(t, o)));
            r.bar = (feel + 1.0) / 2.0;
            w.rows.push(r.btn("Open", &format!("city:{o}")));
        }
        w.rows.extend(self.life_rows(t));
        let notes = &e.polity.notes[t];
        if notes.is_empty() {
            w.rows
                .push(Row::new("📜", "Nothing is written of it yet.", ""));
        }
        for (k, n) in notes.iter().enumerate().rev() {
            w.rows.push(Row::new(
                "📜",
                &e.note_line(t, n),
                &format!("{} · {}", self.sim.date_str(n.day), e.came_of(t, k)),
            ));
        }
        if mine && e.may_speak(t) {
            w.foot("Speak to the council", &format!("speak:{t}"));
        }
        let what = if e.follows(t) { "Leave off" } else { "Follow" };
        w.foot("🐦‍⬛ Look on", &format!("crow:to:{t}"));
        w.foot(what, &format!("follow:{t}"));
        w.foot("All cities", "open:cities");
        Some(w)
    }
    pub(crate) fn follow_city(&mut self, t: usize) {
        if t < TOWNS && there(t) {
            self.sim.economy.follow(t);
            self.touch_ui();
        }
    }
    /// Gold for a house, in the town where one stands.
    pub(crate) fn back_house(&mut self, t: usize, h: usize) {
        if self.trade_town() != Some(t) || self.pl.ghost || h >= N_HOUSES {
            return;
        }
        if self.pl.gold < GIFT {
            self.msg("Thou hast not so much gold.", C_WARN);
            return;
        }
        if !self.sim.economy.back(t, h, WORTH) {
            self.msg("They have heard enough of thee for one day.", C_WARN);
            return;
        }
        self.pl.gold -= GIFT;
        // (it stays in the town)
        self.sim.economy.towns[t].gold += GIFT as f32;
        if let Some(k) = t.checked_sub(FOUNDED) {
            self.sim.economy.fortune(k, 0.1);
        }
        self.sfx_me(sfx::S_COIN);
        let s = if h == SHIELDS {
            "The Shields take thy gold, and count it twice, and salute.".to_string()
        } else {
            format!(
                "{} thank thee. Thou wilt be spoken of at the council.",
                cap(HOUSES[h].name)
            )
        };
        self.msg(&s, C_GOLD);
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{ROMA, TOWN};

    fn at(t: usize) -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let (x, y) = g.map.city_mid(t);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.update(1.0 / 30.0);
        g
    }

    #[test]
    fn one_reads_of_a_town_and_follows_it() {
        let mut g = at(TOWN);
        g.ui_cmd("open:cities");
        assert_eq!(g.win, Win::Cities);
        assert!(g.ui_json().contains(&format!("city:{ROMA}")));
        let day = g.sim.economy.day;
        g.sim.economy.run_to(day + 60);
        g.ui_cmd(&format!("city:{ROMA}"));
        let s = g.ui_json();
        assert!(s.contains("of the council") && s.contains("→") && !s.contains("back_house"));
        g.ui_cmd(&format!("follow:{ROMA}"));
        assert!(g.sim.economy.follows(ROMA));
        assert!(g.cities_window().rows[0].text.starts_with('★'));
        // a letter comes, from another part of the world
        let mut letters = 0;
        for d in 61..140 {
            g.sim.economy.run_to(day + d);
            letters += g.sim.economy.polity.letters.len();
            g.cities_tick();
        }
        assert!(letters > 3, "{letters}");
        assert!(g
            .journal
            .iter()
            .any(|j| format!("{j:?}").contains("A letter")));
        g.ui_cmd("city:99");
        let _ = g.ui_json();
    }

    #[test]
    fn a_house_is_backed_in_its_own_town_once_a_day() {
        let mut g = at(TOWN);
        g.pl.gold = 250;
        let part = |g: &Game| g.sim.economy.polity.halls[TOWN].part[2];
        let was = part(&g);
        g.ui_cmd(&format!("back_house:{ROMA}:2"));
        assert_eq!(g.pl.gold, 250);
        g.ui_cmd(&format!("back_house:{TOWN}:2"));
        g.ui_cmd(&format!("back_house:{TOWN}:2"));
        assert_eq!(g.pl.gold, 150);
        assert!(part(&g) > was + 0.03);
    }

    #[test]
    fn what_is_settled_is_cried_in_the_street() {
        let mut g = at(TOWN);
        let day = g.sim.economy.day;
        g.sim.economy.day = day + 1;
        g.sim.economy.begin((49, TOWN, TOWN), 0);
        let (x, y) = (g.ents[0].x, g.ents[0].y);
        let id = g.nid();
        let e = Ent::new(
            id,
            EK::Npc(V_FOLK),
            "Ada".into(),
            x as i32 + 1,
            y as i32,
            50,
        );
        g.ents.push(e);
        g.cities_tick();
        assert!(g.ents.iter().any(|e| e.say.text.starts_with("Hear ye!")));
    }
}
