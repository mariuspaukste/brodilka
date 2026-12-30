//! **What is decided once a day, by whoever decides it**: the teller of the
//! player's own tale, the two thrones, the one who goes the same roads as the
//! player, and the townsfolk about one another.
//!
//! Each has a few moves, by the names the decision server knows them by
//! (`server/src/index.js`). How likely each is comes from the server, asked in
//! the second half of a day about the next: one question a day for all of them
//! (`game/fates.rs`). Where it has not answered, whoever decides goes by their
//! own reckoning. Which it is is drawn by lot, either way.
use std::collections::BTreeMap;

pub const TALE: usize = 0;
pub const LOTUS: usize = 1;
pub const COUNTED: usize = 2;
pub const RIVAL: usize = 3;
pub const BOND: usize = 4;

/// the most moves any of them has
pub const MOST: usize = 10;
pub type Odds = [f32; MOST];

pub const KINDS: [(&str, &[&str]); 5] = [
    (
        "tale",
        &[
            "quiet", "beset", "hurt", "hungry", "gift", "omen", "robbers", "woe", "plenty", "raid",
        ],
    ),
    (
        "lotus",
        &[
            "rice", "ships", "pay", "lamps", "host", "thank", "truce", "rest",
        ],
    ),
    (
        "counted",
        &[
            "buy", "letters", "corner", "whisper", "levy", "price", "truce", "rest",
        ],
    ),
    (
        "rival",
        &[
            "road",
            "deed",
            "join",
            "gift",
            "boast",
            "slander",
            "challenge",
            "rob",
            "mend",
        ],
    ),
    (
        "bond",
        &[
            "nothing", "befriend", "court", "wed", "quarrel", "mend", "part",
        ],
    ),
];
/// the numbers they go by: so many of each kind at most
const EACH: u32 = 1000;

/// One of `may`, by lot (0 to 1): as `odds` has it. The last of them if the
/// odds come to nothing.
pub fn draw(may: &[usize], odds: &Odds, lot: f32) -> Option<usize> {
    let w = |m: usize| odds[m].max(0.0);
    let all: f32 = may.iter().map(|&m| w(m)).sum();
    let mut left = lot.clamp(0.0, 0.999_9) * all;
    for &m in may {
        if w(m) > 0.0 && left < w(m) {
            return Some(m);
        }
        left -= w(m);
    }
    may.last().copied()
}

/// One question, as JSON: who it is about, what is known, what they may do.
pub fn asked(kind: usize, n: u32, facts: &[String], may: &[usize]) -> Option<String> {
    if may.len() < 2 {
        return None;
    }
    let q = |v: Vec<&str>| v.into_iter().map(crate::ui::esc).collect::<Vec<_>>();
    let facts = q(facts.iter().map(|s| s.as_str()).collect());
    let may = q(may.iter().map(|&m| KINDS[kind].1[m]).collect());
    Some(format!(
        "{{\"id\":{},\"of\":\"{}\",\"facts\":[{}],\"may\":[{}]}}",
        kind as u32 * EACH + n % EACH,
        KINDS[kind].0,
        facts.join(","),
        may.join(",")
    ))
}

/// What the server has said, and for which day.
#[derive(Default)]
pub struct Word {
    said: BTreeMap<(usize, u32), (i64, Odds)>,
    /// the day it was last asked about
    pub asked: Option<i64>,
    /// how many lots were drawn on its word, and how many without
    pub drawn: (u32, u32),
}

impl Word {
    /// `day;id:move=0.4,move=0.6;…`: how many it was about.
    pub fn hear(&mut self, s: &str) -> usize {
        let mut p = s.trim().split(';');
        let Some(day) = p.next().and_then(|d| d.parse::<i64>().ok()) else {
            return 0;
        };
        self.said.retain(|_, v| v.0 >= day - 1);
        let mut n = 0;
        for one in p {
            let Some((id, odds)) = one.split_once(':') else {
                continue;
            };
            let Ok(id) = id.parse::<u32>() else { continue };
            let kind = (id / EACH) as usize;
            let Some((_, moves)) = KINDS.get(kind) else {
                continue;
            };
            let mut o: Odds = [0.0; MOST];
            for (m, v) in odds.split(',').filter_map(|x| x.split_once('=')) {
                let v = v.parse::<f32>().ok().filter(|v| v.is_finite());
                if let (Some(m), Some(v)) = (moves.iter().position(|x| *x == m), v) {
                    o[m] = v.clamp(0.0, 1.0);
                }
            }
            if o.iter().sum::<f32>() > 0.01 {
                self.said.insert((kind, id % EACH), (day, o));
                n += 1;
            }
        }
        n
    }
    pub fn of(&self, kind: usize, n: u32, day: i64) -> Option<Odds> {
        (self.said.get(&(kind, n % EACH)))
            .filter(|v| v.0 == day)
            .map(|v| v.1)
    }
    /// What is done on `day`: on its word if it has said anything about what
    /// may still be done, and else by `own`.
    pub fn settle(
        &mut self,
        (kind, n, day): (usize, u32, i64),
        may: &[usize],
        own: &Odds,
        lot: f32,
    ) -> Option<usize> {
        let told = (self.of(kind, n, day)).filter(|o| may.iter().any(|&m| o[m] > 0.0));
        match told {
            Some(_) => self.drawn.0 += 1,
            None => self.drawn.1 += 1,
        }
        draw(may, &told.unwrap_or(*own), lot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_servers_word_is_taken_for_its_day_and_no_other() {
        let mut w = Word::default();
        assert_eq!(
            w.hear("7;0:quiet=0.2,omen=0.8,gold=1;3000:rob=1;9000:x=1;x:quiet=1;0"),
            2
        );
        let mut own = [0.0; MOST];
        own[0] = 1.0;
        assert_eq!(w.settle((TALE, 0, 7), &[0, 5], &own, 0.9), Some(5));
        assert_eq!(w.settle((TALE, 0, 8), &[0, 5], &own, 0.9), Some(0));
        assert_eq!(w.drawn, (1, 1));
        // (what it said may not be done any more)
        assert_eq!(w.settle((RIVAL, 0, 7), &[0, 1], &own, 0.5), Some(0));
        assert_eq!(w.hear("rubbish"), 0);
    }

    #[test]
    fn the_lot_falls_as_the_odds_are() {
        let mut o = [0.0; MOST];
        (o[1], o[4]) = (3.0, 1.0);
        let n = (0..100)
            .filter(|k| draw(&[0, 1, 4], &o, *k as f32 / 100.0) == Some(1))
            .count();
        assert_eq!(n, 75);
        assert_eq!(draw(&[], &o, 0.5), None);
        assert!(asked(TALE, 0, &[], &[0]).is_none());
        let q = asked(BOND, 12, &["They \"like\" it".into()], &[0, 3]).unwrap();
        assert_eq!(
            q,
            r#"{"id":4012,"of":"bond","facts":["They \"like\" it"],"may":["nothing","wed"]}"#
        );
    }

    /// Both sides call the moves the same.
    #[test]
    fn the_server_knows_every_move() {
        let js = include_str!("../server/src/index.js");
        for (kind, moves) in KINDS {
            let from = js.find(&format!("\n  {kind}: {{\n    ask:")).expect(kind);
            let part = &js[from..][..js[from + 1..].find("\n  },").unwrap() + 1];
            for m in moves {
                assert!(part.contains(&format!("\n      {m}: '")), "{kind}: {m}");
            }
            assert!(moves.len() <= MOST);
        }
    }
}
