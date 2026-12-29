//! To speak before a council (`economy/plea.rs`): what one would have it do, and
//! which of three reasons one gives. Whether a reason is true is for the speaker
//! to know: it is written on the town's page (`cities.rs`), and in its streets.
use super::*;
use crate::economy::plea::{reasons, Ask, Heard};
use crate::economy::polity::{EMBARGO, HOUSES, PACT, RELIEF, TERMS, WAR};
use crate::economy::{name, there, TOWNS};
use crate::ui::{Row, WinJ};

/// what one asks for, in words, and its picture
fn asked(ask: Ask) -> (&'static str, String) {
    use crate::economy::council::*;
    match ask {
        Ask::Move(m) => {
            let (icon, s) = match m {
                GUARDS => ("🛡️", "Put guards on the roads"),
                GRANARY => ("🌾", "Fill the granaries"),
                FIELDS => ("🌱", "Clear new fields"),
                WORKS => ("🔨", "Lend to the workshops"),
                FEAST => ("🍖", "Keep open table"),
                TOLLS => ("🪙", "Raise the tolls"),
                FREE => ("🚪", "Ask no tolls"),
                QUARANTINE => ("🚧", "Shut the gates to the fever"),
                PHYSIC => ("🧪", "Pay for medicine"),
                _ => ("🪑", MOVES[m].name),
            };
            (icon, s.into())
        }
        Ask::Envoy(k, o) => {
            let o = name(o);
            match k {
                PACT => ("🤝", format!("Make a pact with {o}")),
                EMBARGO => ("🚫", format!("Shut out {o}")),
                RELIEF => ("🧺", format!("Send help to {o}")),
                WAR => ("⚔️", format!("Declare war on {o}")),
                TERMS => ("🕊️", format!("Make peace with {o}")),
                _ => ("🪑", format!("Leave {o} alone")),
            }
        }
    }
}

impl Game {
    /// What is thought of one anywhere, 0 to 1.
    fn renown(&self) -> f32 {
        let fame = self.pl.fame as f32 / 6000.0;
        let karma = self.pl.karma as f32 / 8000.0;
        (fame * 0.5 + karma * 0.5).clamp(0.0, 1.0)
    }
    /// What there is to ask for, and then why.
    pub(crate) fn speak_window(&self, t: usize, of: Option<usize>) -> Option<WinJ> {
        if !there(t) {
            return None;
        }
        let e = &self.sim.economy;
        let mut w = WinJ::new("map", &format!("Before the council of {}", name(t)));
        let rules = &HOUSES[e.polity.halls[t].rules];
        w.head.push(format!(
            "{} rule{} here, and want{} {}. {}",
            cap(rules.name),
            if rules.id == "guild" { "s" } else { "" },
            if rules.id == "guild" { "s" } else { "" },
            rules.creed,
            e.standing_word(t)
        ));
        let asks = e.asks(t);
        match of.and_then(|k| Some((k, *asks.get(k)?))) {
            None => {
                w.head.push(
                    "Thou mayest speak once before they sit. What wouldst thou have them do?"
                        .into(),
                );
                for (k, a) in asks.iter().enumerate() {
                    let (icon, s) = asked(*a);
                    w.rows
                        .push(Row::new(icon, &s, "").btn("Say why", &format!("speak:{t}:{k}")));
                }
            }
            Some((k, a)) => {
                let (icon, s) = asked(a);
                w.head.push(format!(
                    "{icon} {s}. And why? They will know whether it is so."
                ));
                let o = if let Ask::Envoy(_, o) = a { o } else { TOWNS };
                for (n, c) in reasons(a).into_iter().enumerate() {
                    w.rows.push(
                        Row::new("💬", &format!("\"{}\"", c.says(t, o)), "")
                            .btn("Say it", &format!("speak:{t}:{k}:{n}")),
                    );
                }
                w.foot("Something else", &format!("speak:{t}"));
            }
        }
        w.foot("The town", &format!("city:{t}"));
        Some(w)
    }
    pub(crate) fn speak_cmd(&mut self, t: usize, k: Option<usize>, why: Option<usize>) {
        if self.trade_town() != Some(t) || self.pl.ghost {
            self.msg("Thou must be in the town, to be heard there.", C_WARN);
            return;
        }
        if !self.sim.economy.may_speak(t) {
            self.msg(
                "They have heard thee. Now they must be let alone to sit.",
                C_WARN,
            );
            return;
        }
        self.win = Win::Speak(t, k);
        let (Some(k), Some(why)) = (k, why) else {
            return;
        };
        let Some(&ask) = self.sim.economy.asks(t).get(k) else {
            return;
        };
        let days = self.sim.economy.next_sitting(t) - self.sim.economy.day;
        let when = match days {
            ..=1 => "tomorrow".to_string(),
            d => format!("in {d} days"),
        };
        match self.sim.economy.speak(t, ask, why, self.renown()) {
            Heard::Not => {}
            Heard::Laughed => {
                self.msg("Somebody at the back says that it is not so; and it is not. They laugh for some time.", C_WARN);
            }
            Heard::Listened(w) => {
                self.pl.fame += 10;
                let how = match w {
                    w if w > 0.7 => "They are nodding before thou hast done. One of them has written it down.",
                    w if w > 0.45 => "They listen, and look at one another.",
                    _ => "They hear thee out. It is true, and they know it; but they do not look at thee.",
                };
                self.msg(&format!("{how} They sit {when}."), C_GOOD);
            }
        }
        self.win = Win::City(t);
        self.touch_ui();
    }
    /// How the councils took what was said to them.
    pub(super) fn answers_tick(&mut self) {
        for s in std::mem::take(&mut self.sim.economy.polity.word.answers) {
            self.msg(&format!("✉ {s}"), C_LORE);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{GRAIN, TOWN};

    #[test]
    fn one_speaks_and_is_heard_or_laughed_at() {
        for so in [true, false] {
            let mut g = Game::new(1997);
            g.create("Sim", false, 0, "warrior", [0, 0, 0]);
            let (x, y) = g.map.city_mid(TOWN);
            (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
            g.update(1.0 / 30.0);
            let e = &mut g.sim.economy;
            e.towns[TOWN].store[GRAIN] = if so { 1.0 } else { 3000.0 };
            e.towns[TOWN].gold = crate::economy::book().par(TOWN);
            let k = (e.asks(TOWN).iter())
                .position(|a| *a == Ask::Move(crate::economy::council::GRANARY))
                .unwrap();
            assert!(g
                .city_window(TOWN)
                .unwrap()
                .foot
                .iter()
                .any(|f| f.1 == format!("speak:{TOWN}")));
            g.ui_cmd(&format!("speak:{TOWN}"));
            assert!(g.ui_json().contains("Fill the granaries"));
            g.ui_cmd(&format!("speak:{TOWN}:{k}"));
            assert!(g.ui_json().contains("not bread enough"));
            let was = g.sim.economy.standing(TOWN);
            g.ui_cmd(&format!("speak:{TOWN}:{k}:0"));
            assert_eq!(g.win, Win::City(TOWN));
            assert_eq!(g.sim.economy.standing(TOWN) < was, !so);
            // once
            g.ui_cmd(&format!("speak:{TOWN}:{k}:0"));
            assert_eq!(g.win, Win::City(TOWN));
            let day = g.sim.economy.next_sitting(TOWN);
            g.sim.economy.run_to(day);
            assert_eq!(g.sim.economy.polity.word.answers.len(), so as usize);
            g.answers_tick();
            // (and not in a town where one is not)
            g.ui_cmd("speak:12:0:0");
            assert!(g.win != Win::Speak(12, Some(0)));
        }
    }
}
