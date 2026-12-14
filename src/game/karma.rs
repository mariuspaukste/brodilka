//! What the world makes of your karma, as in Ultima Online: the titles go
//! down as well as up, and the folk and the dark both take note.
//!
//! - **Titles**: below nought, *Dishonorable*, *Dastardly*, *Wicked*, and at
//!   the bottom *Dread*.
//! - **The fallen** (Dastardly and worse): merchants ask a quarter more of
//!   the likes of you, and healers will not raise you (an ankh shrine
//!   still will). But the dead begin to take you for kin: out in the night
//!   they come for you less often, and graves wake less when you rob them.
//!   The Wicked and the Dread are left alone by them almost wholly.
//! - **The virtuous** (Honorable and better): the will-o'-the-wisps do not
//!   lead you astray, and the Noble pay half for a room at an inn.
use super::*;

/// From here down (Dastardly), the world turns against you.
pub const FALLEN: i32 = -2500;
/// From here down (Wicked), the dead take you for their own.
pub const KIN_OF_THE_DEAD: i32 = -5000;
/// From here up (Honorable), the wisps let you be.
pub const VIRTUOUS: i32 = 2500;
/// From here up (Noble), a room costs half.
pub const NOBLE: i32 = 5000;

/// The word before the name for a karma, good or ill.
pub fn karma_word(karma: i32) -> &'static str {
    match karma {
        10000.. => "Glorious ",
        5000.. => "Noble ",
        2500.. => "Honorable ",
        1000.. => "Good ",
        ..=-10000 => "Dread ",
        ..=-5000 => "Wicked ",
        ..=-2500 => "Dastardly ",
        ..=-1000 => "Dishonorable ",
        _ => "",
    }
}

impl Game {
    pub fn fallen(&self) -> bool {
        self.pl.karma <= FALLEN
    }

    /// What merchants make of the player: a quarter more for the fallen.
    pub fn karma_price(&self, p: i32) -> i32 {
        if self.fallen() {
            (p as f32 * 1.25).round() as i32
        } else {
            p
        }
    }

    /// A room at an inn: half for the noble.
    pub fn room_price(&self) -> i64 {
        if self.pl.karma >= NOBLE {
            night::ROOM / 2
        } else {
            night::ROOM
        }
    }

    /// How much less the dead come for the player (1 is not at all less).
    pub fn dead_kinship(&self) -> f32 {
        match self.pl.karma {
            k if k <= KIN_OF_THE_DEAD => 0.1,
            k if k <= FALLEN => 0.45,
            _ => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fallen_and_the_virtuous_are_known() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "warrior", [0, 0, 0]);
        g.pl.karma = -6000;
        assert!(g.pl.title().starts_with("The Wicked Crow"));
        assert_eq!(g.karma_price(100), 125);
        assert!(g.dead_kinship() < 0.2);
        // the dead seldom come for the wicked
        g.time = (crate::sim::Sim::day(g.time) as f32 + 0.7) * crate::sim::DAY;
        g.dev.blood = false;
        let dead = (0..600)
            .filter(|_| g.pick_peril() == night::Peril::Dead)
            .count();
        g.pl.karma = 0;
        let dead0 = (0..600)
            .filter(|_| g.pick_peril() == night::Peril::Dead)
            .count();
        assert!(dead * 3 < dead0, "{dead} vs {dead0}");
        // the virtuous
        g.pl.karma = 6000;
        assert!(g.pl.title().starts_with("The Noble Crow"));
        assert_eq!(g.room_price(), night::ROOM / 2);
        assert!((0..600).all(|_| g.pick_peril() != night::Peril::Wisp));
        g.pl.karma = -12000;
        assert!(g.pl.title().starts_with("The Dread Crow"));
    }
}
