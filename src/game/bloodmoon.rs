//! The Blood Moon: every seventh night the moon rises red.
//!
//! - **The omen**: through the day before it, townsfolk mutter that the moon
//!   will be red tonight; at dusk the sun goes down in blood and the journal
//!   warns you to be under a roof.
//! - **The night**: the dark is red rather than blue, and the night's perils
//!   (`night.rs`) come twice as often, seldom pass you by, bring one more of
//!   their kind, and the dead are the likeliest of them. What the night sends
//!   is blood-mad: half as hardy again. Sleeping rough is a worse gamble.
//! - **The spoils**: what you slay under the red moon gives up twice its
//!   gold, and often a little bloodmoss, still wet.
//! - The console's `bloodmoon` makes tonight one.
//!
//! All of it follows from the day's number, so nothing is saved.
use super::*;
use crate::sim::Sim;

/// The moon rises red on every this many nights.
pub const BLOOD_EVERY: i64 = 7;
/// Night colour of the light under the red moon (`sky.rs`).
pub const BLOOD_NIGHT: u32 = 0x6a0c18ff;

/// What the folk say through the day before a red moon.
pub const BLOOD_SAYS: [&str; 6] = [
    "The moon will rise red tonight. Bar thy door and keep thy fire high.",
    "My grandmother said the dead count the nights to the red moon. It is tonight.",
    "Blood moon tonight. The guards are doubling the watch, and still I would not go out.",
    "The dogs have been howling since noon. They know the moon will be red.",
    "Under the red moon the wolves go mad and the graves will not stay shut.",
    "They say what thou slayest under the red moon gives up more. They say a lot of things.",
];

impl Game {
    /// Tonight the moon rises red (the whole day before it counts, for the
    /// omens).
    pub fn blood_moon_day(&self) -> bool {
        self.dev.blood || Sim::day(self.time).rem_euclid(BLOOD_EVERY) == BLOOD_EVERY - 1
    }

    /// The red moon is up: from the evening of its day until first light.
    pub fn blood_moon(&self) -> bool {
        self.blood_moon_day() && self.evening()
    }

    /// The dusk's warning, on the evening the red moon rises.
    pub(super) fn blood_dusk(&mut self) {
        self.msg(
            "The sun goes down in blood. The moon will rise red tonight: be under a roof, or be ready.",
            C_LORE,
        );
    }

    /// Something slain under the red moon gives up more.
    pub(super) fn blood_spoils(&mut self, gold: &mut i64, items: &mut Vec<Item>) {
        *gold *= 2;
        if self.rng.chance(0.35) {
            let q = self.rng.range(1, 3) as u32;
            items.push(Item::new(item_idx("bm"), q));
        }
    }

    /// A creature the red moon's night sends: blood-mad, half as hardy again.
    pub(super) fn blood_mad(e: &mut Ent) {
        e.mhp = e.mhp * 3 / 2;
        e.hp = e.mhp;
        if !e.name.starts_with("a blood-mad") {
            let bare = e
                .name
                .strip_prefix("a ")
                .or_else(|| e.name.strip_prefix("an "))
                .unwrap_or(&e.name)
                .to_string();
            e.name = format!("a blood-mad {bare}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    #[test]
    fn the_seventh_night_is_red() {
        let mut g = Game::new(1997);
        g.create("Vigil", false, 0, "warrior", [0, 0, 0]);
        let day = Sim::day(g.time);
        let red = day + (BLOOD_EVERY - 1 - day.rem_euclid(BLOOD_EVERY));
        // the day before is quiet but for the omens
        g.time = red as f32 * DAY + 0.2 * DAY;
        assert!(g.blood_moon_day());
        assert!(!g.blood_moon());
        // the night is red
        g.time = red as f32 * DAY + 0.7 * DAY;
        assert!(g.blood_moon());
        assert_eq!(g.daylight().1, BLOOD_NIGHT);
        assert!(g.period_line().contains("Blood Moon"));
        // and the next is not
        g.time += DAY;
        assert!(!g.blood_moon());
        assert_ne!(g.daylight().1, BLOOD_NIGHT);
    }

    #[test]
    fn the_red_night_sends_more_and_fiercer() {
        let mut g = Game::new(1997);
        g.create("Vigil", false, 0, "warrior", [0, 0, 0]);
        let mut e = Ent::new(1, EK::Mon(mon_idx("wolf")), "a grey wolf".into(), 0, 0, 28);
        Game::blood_mad(&mut e);
        assert_eq!(e.mhp, 42);
        assert_eq!(e.name, "a blood-mad grey wolf");
        // the spoils
        let (mut gold, mut items) = (10, vec![]);
        g.blood_spoils(&mut gold, &mut items);
        assert_eq!(gold, 20);
        // the perils seldom pass you by
        g.dev.blood = true;
        g.time = (Sim::day(g.time) as f32 + 0.7) * DAY;
        let quiet = (0..400)
            .filter(|_| g.pick_peril() == night::Peril::Nothing)
            .count();
        assert!(quiet < 20, "{quiet} quiet nights in 400");
    }
}
