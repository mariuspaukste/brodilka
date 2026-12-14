//! The ankh shrines, for the living: atonement and blessing.
//!
//! - **Atonement**: the fallen (any karma below nought) may give gold at a
//!   shrine to win back karma, a little at a time: 100 gold for 250 karma,
//!   up to five times a day, and never above nought by gold alone. The deeds
//!   must do the rest.
//! - **Prayer**: once a day, a soul not fallen may pray, and is blessed
//!   until the next dawn: wounds close twice as fast, and the dead come for
//!   the blessed half as often in the night. The Dastardly and worse find
//!   the shrine cold.
//! - (Ghosts are raised at a shrine, as before.)
use super::*;
use crate::sim::Sim;

/// gold for one atonement
pub const ATONE_GOLD: i64 = 100;
/// karma it wins back
pub const ATONE_KARMA: i32 = 250;
/// atonements a day
pub const ATONE_DAILY: u8 = 5;

impl Game {
    /// Blessed at a shrine today (until the next dawn: the day changes at
    /// midnight, and the blessing with it)?
    pub fn blessed(&self) -> bool {
        self.pl.blessed_day == Some(Sim::day(self.time))
    }

    fn atoned_today(&self) -> u8 {
        let (d, n) = self.pl.atoned;
        if d == Sim::day(self.time) {
            n
        } else {
            0
        }
    }

    /// The shrine's window, for the living: what may be done there.
    pub(crate) fn shrine_lines(&self) -> (Vec<String>, Vec<(String, String)>) {
        let mut head = vec![];
        let mut foot = vec![];
        if self.fallen() {
            head.push("The stone is cold under thy hand. Whatever listens here has turned its face from thee.".into());
        } else if self.blessed() {
            head.push("The blessing is on thee still. The shrine is quiet.".into());
        } else {
            head.push("Candle-stubs and the old words cut in the stone. Here one may pray.".into());
            foot.push(("Pray".to_string(), "shrine:pray".to_string()));
        }
        if self.pl.karma < 0 {
            let left = ATONE_DAILY.saturating_sub(self.atoned_today());
            if left > 0 {
                head.push(format!(
                    "Gold given here is given to the poor, and something is forgiven ({} more today).",
                    left
                ));
                foot.push((
                    format!("Atone · {ATONE_GOLD} gp"),
                    "shrine:atone".to_string(),
                ));
            } else {
                head.push("Thou hast given enough today. Come again tomorrow.".into());
            }
        }
        foot.push(("Leave".to_string(), "close".to_string()));
        (head, foot)
    }

    pub(crate) fn shrine_cmd(&mut self, what: &str) {
        if self.pl.ghost || !self.near_obj(O_ANKH, 3) {
            return;
        }
        match what {
            "pray" => {
                if self.fallen() || self.blessed() {
                    return;
                }
                self.pl.blessed_day = Some(Sim::day(self.time));
                // a prayer burns away the Vampire's Kiss before it turns
                self.cure_kiss();
                self.sfx_me(sfx::S_BELL);
                self.msg(
                    "Thou kneelest and say the old words. A warmth passes through thee: thou art blessed until the dawn.",
                    C_GOOD,
                );
            }
            "atone" => {
                if self.pl.karma >= 0 || self.atoned_today() >= ATONE_DAILY {
                    return;
                }
                if self.pl.gold < ATONE_GOLD {
                    self.msg("Thou hast not the gold to give.", C_WARN);
                    return;
                }
                self.pl.gold -= ATONE_GOLD;
                self.pl.karma = (self.pl.karma + ATONE_KARMA).min(0);
                let day = Sim::day(self.time);
                self.pl.atoned = (day, self.atoned_today() + 1);
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    "The coins ring in the alms-box. Something in thee is a little lighter.",
                    C_GOOD,
                );
                if self.pl.karma == 0 {
                    self.msg(
                        "Thou art no longer stained. The rest must be earned with deeds.",
                        C_LORE,
                    );
                }
            }
            _ => {}
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fallen_atone_and_the_faithful_are_blessed() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "warrior", [0, 0, 0]);
        let ankh = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .find(|&(x, y)| g.map.obj(x, y) == O_ANKH)
            .expect("a shrine");
        g.ents[0].x = ankh.0 as f32 + 1.0;
        g.ents[0].y = ankh.1 as f32;
        // the fallen: no prayer, but atonement
        g.pl.karma = -3000;
        g.pl.gold = 1000;
        let (_, foot) = g.shrine_lines();
        assert!(!foot.iter().any(|f| f.1 == "shrine:pray"));
        g.shrine_cmd("pray");
        assert!(!g.blessed());
        for _ in 0..8 {
            g.shrine_cmd("atone");
        }
        assert_eq!(g.pl.karma, -3000 + 5 * ATONE_KARMA);
        assert_eq!(g.pl.gold, 1000 - 5 * ATONE_GOLD);
        // never above nought by gold
        g.pl.karma = -100;
        g.pl.atoned = (0, 0);
        g.shrine_cmd("atone");
        assert_eq!(g.pl.karma, 0);
        // the blessed mend faster
        g.shrine_cmd("pray");
        assert!(g.blessed());
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert!(h.blessed());
        g.time += crate::sim::DAY;
        assert!(!g.blessed(), "until the next day");
    }
}
