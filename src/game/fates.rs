//! What is settled once a day, at dawn (`crate::fates`): what the player's own
//! tale has in it (`teller.rs`), what the one who goes the same roads does
//! (`rival.rs`), what becomes of the townsfolk (`lives.rs`), and what the two thrones do (`powers.rs`).
//!
//! In the second half of each day the page may ask the decision server about
//! the next, all of it in one question.
use super::*;
use crate::fates::{asked, Word, COUNTED, KINDS, LOTUS, RIVAL, TALE};
use crate::sim::{Sim, DAY};

#[derive(Default)]
pub struct Fates {
    pub word: Word,
    /// the day it was last settled for
    pub day: Option<i64>,
}

impl Game {
    pub(super) fn fates_tick(&mut self, dt: f32) {
        let day = Sim::day(self.time);
        let new = self.fates.day.is_some_and(|d| d < day);
        self.fates.day = Some(day);
        if new {
            self.fates_settle(day);
        }
        if self.crow.is_none() {
            self.teller_tick(dt);
            self.rival_tick(dt);
        }
        self.lives_tick(dt);
    }
    fn fates_settle(&mut self, day: i64) {
        let p = &mut self.sim.powers;
        self.teller.price |= std::mem::take(&mut p.price);
        self.teller.thanks |= std::mem::take(&mut p.thanks);
        let (may, own) = (self.tale_may(), self.tale_own());
        let lot = self.rng.f();
        if let Some(m) = (self.fates.word).settle((TALE, 0, day), &may, &own, lot) {
            self.tale_begins(m, day);
        }
        self.rival_day(day);
        self.lives_day(day);
    }

    /// What the server is to be asked about tomorrow; once a day, in the
    /// second half of it.
    pub fn fates_ask(&mut self) -> Option<String> {
        let day = Sim::day(self.time);
        let next = day + 1;
        if Sim::day(self.time + DAY * 0.5) == day
            || self.fates.word.asked == Some(next)
            || self.in_scene()
        {
            return None;
        }
        self.fates.word.asked = Some(next);
        let mut v: Vec<String> = vec![];
        v.extend(asked(TALE, 0, &self.tale_facts(), &self.tale_may()));
        v.extend(asked(RIVAL, 0, &self.rival_facts(), &self.rival_may()));
        v.extend(self.lives_asked(next));
        let (p, e) = (&self.sim.powers, &self.sim.economy);
        for (kind, side) in [(LOTUS, crate::powers::LOTUS), (COUNTED, crate::powers::COUNTED)] {
            if p.moves_on(next, side) {
                v.extend(asked(kind, 0, &p.facts(side, e), &p.may(side, e)));
            }
        }
        (!v.is_empty()).then(|| format!("{{\"day\":{next},\"fates\":[{}]}}", v.join(",")))
    }
    /// What it answered: `day;id:move=0.4,…`. How many it was about.
    pub fn fates_hear(&mut self, s: &str) -> usize {
        let n = self.fates.word.hear(s);
        let Some(day) = s.split(';').next().and_then(|d| d.parse().ok()) else {
            return 0;
        };
        // (those two are reckoned elsewhere: `powers.rs`)
        for (kind, side) in [(LOTUS, 0), (COUNTED, 1)] {
            if let Some(o) = (self.fates.word.of(kind, 0, day)).filter(|_| day > self.sim.powers.sworn)
            {
                self.sim.powers.plan[side] = Some((day, o));
            }
        }
        n
    }
    pub(super) fn fates_console(&mut self, a: &[&str]) -> String {
        let day = Sim::day(self.time);
        if let ["tale", m] = a[..] {
            let Some(m) = KINDS[TALE].1.iter().position(|x| *x == m) else {
                return format!("one of: {}", KINDS[TALE].1.join(" "));
            };
            self.tale_begins(m, day);
            self.teller.hurry();
        }
        if let ["rival", m] = a[..] {
            if self.rival.is_none() {
                self.rival_day(day.max(1));
            }
            let Some(m) = KINDS[RIVAL].1.iter().position(|x| *x == m) else {
                return format!("one of: {}", KINDS[RIVAL].1.join(" "));
            };
            self.rival_does(m, day);
        }
        let t = &self.teller;
        if let ["bond", m] = a[..] {
            let Some(m) = KINDS[crate::fates::BOND].1.iter().position(|x| *x == m) else {
                return format!("one of: {}", KINDS[crate::fates::BOND].1.join(" "));
            };
            return self.lives_console(m);
        }
        let (told, own) = self.fates.word.drawn;
        let tale = KINDS[TALE].1;
        let rival = self.rival.as_ref().map_or(String::new(), |r| {
            format!(" · {}, {} ({}), last: {}", r.name, r.word(), r.regard, KINDS[RIVAL].1[r.last[0]])
        });
        format!(
            "strain {:.2} · {} idle days · the last three: {} · due: {} · {told} settled on the server's word, {own} by the dice{rival}",
            t.strain,
            t.idle,
            t.last.map(|m| tale[m]).join(", "),
            t.due.map_or("nobody", |d| tale[d.0]),
        )
    }
}
