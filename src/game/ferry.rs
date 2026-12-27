//! The longship to Hrimland and home (`world/norse.rs`): it lies at a jetty
//! on the North's northern shore, and at Hrafnvik's long pier, and its
//! master takes whoever pays across in a night and a day. The caravans go
//! the same way between Shabwa and Zafaran, over the Burning Sea
//! (`world/erg.rs`).
use super::*;
use crate::sim::DAY;

/// what a crossing costs
const FARE: i64 = 40;
/// the masters of the two ships, by `Map::ferry`
pub(super) const MASTERS: [&str; 8] = [
    "Yngvar, master of the Grey Goose",
    "Dagny, master of the Wave-Wolf",
    "Ilyas, master of caravans",
    "Tamezret, master of caravans",
    "Moussa of the long road",
    "Tendai of the long road",
    "Perpetua, who knows a man",
    "Quill, with the boat",
];

impl Game {
    /// Which of the ships' masters this is, if one.
    fn ferry_of(&self, id: u32) -> Option<usize> {
        let e = &self.ents[self.find(id)?];
        if !matches!(e.k, EK::Npc(V_FOLK)) {
            return None;
        }
        self.map
            .ferry
            .iter()
            .position(|&f| f == e.home && f != (0, 0))
    }
    /// What the master says, and what may be asked.
    pub(super) fn ferry_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let k = self.ferry_of(id)?;
        let (line, to) = [
            (
                "\"Hrafnvik, in Hrimland. North of here. Yes, there is a north of here. A night and a day, if the ice lets us.\"",
                "Hrimland",
            ),
            (
                "\"Back to the South? Where the grass is? A night and a day, and thou bailest when I say so.\"",
                "the North",
            ),
            (
                "\"Into the Burning Sea? To Zafaran, then. A night and a day. Walk where I walk, and do not run. I will tell thee why when we are across.\"",
                "Zafaran",
            ),
            (
                "\"Back to Shabwa, and roads that stay where they are put? A night and a day.\"",
                "Shabwa",
            ),
            (
                "\"South? There is a south, yes. Grass, and a lake like a sea, and beasts to frighten a poet. A night and a day, once one knows the pass.\"",
                "Dzimba",
            ),
            (
                "\"Back over the pass, to the sand? Drink first. Then drink again. A night and a day.\"",
                "Hajar",
            ),
            (
                "\"The Sundered Sea? It is not on the chart. It is only that one end of the chart is always damp. A night and a day; I put thee down at Port Sorrow. Keep thy hands in thy pockets, and thy pockets in thy hands.\"",
                "Port Sorrow",
            ),
            (
                "\"Home to the North? A night and a day.\"",
                "the North",
            ),
        ][k];
        let go = if k < 2 || k > 5 { "Sail" } else { "Ride" };
        Some((
            vec![line.into()],
            vec![(
                format!("{go} to {to} · {FARE} gp"),
                format!("longship:{id}"),
            )],
        ))
    }
    /// Over the sea: a night and a day, and in at the other jetty.
    pub(crate) fn take_longship(&mut self, id: u32) {
        let Some(k) = self.ferry_of(id) else {
            return;
        };
        let i = self.find(id).unwrap_or(0);
        if self.pl.ghost || self.ents[0].dist(self.ents[i].x, self.ents[i].y) > 8.0 {
            self.msg("Thou art too far away.", C_WARN);
            return;
        }
        if self.pl.gold < FARE {
            self.msg("Thou hast not so much gold.", C_WARN);
            return;
        }
        if self.foes_near() {
            self.msg("Not with foes at thy heels.", C_WARN);
            return;
        }
        self.pl.gold -= FARE;
        self.sfx_me(sfx::S_COIN);
        self.win = Win::None;
        let (x, y) = self.map.ferry[k ^ 1];
        self.dev_tp(x, if k == 6 { y - 1 } else { y + 1 });
        self.time += DAY;
        self.msg(
            [
                "Thirty oars, and a grey sea standing up on end. By night the sky burns green from side to side, and nobody aboard looks up. Then cliffs, and smoke, and dogs: Hrafnvik.",
                "South, with the wind behind and the ice falling astern. On the second morning somebody says that he can smell cows.",
                "Camels, one behind another, and nobody speaks. In the night the whole line stops, for no reason thou canst see, and far off a dune gets up and moves. Then they go on. In the morning there are domes: Zafaran.",
                "The sand thins to stone, the stone to a road. Ilyas's men begin to sing. They have not sung till now.",
                "Up, all one day, through red rock. Over the top the wind smells of rain. In the morning there is grass to the edge of the world, and it is moving, and then thou seest that it is not the grass that moves.",
                "Up through the pass, the green going out behind like a lamp. At the top Tendai pours a little water on the ground. Then down, into the heat, and Hajar.",
                "No lights, she says, and no singing. In the night something goes by with black sails, near enough to smell the supper. In the morning there is rum on the wind, and a great many flags, none of them anybody's: Port Sorrow.",
                "North, with the wind on the wrong side and nobody complaining. A white ship passes, and dips her flag. On the second morning there is a jetty, and a goose on it.",
            ][k],
            C_LORE,
        );
        // (they may look in, on the way)
        let risk = self.sim.powers.risk(crate::sim::Sim::day(self.time));
        if k >= 6 && self.rng.chance(risk * 0.8) {
            let took = (self.pl.gold / 5).min(250);
            if took > 0 {
                self.pl.gold -= took;
                self.msg(&format!("Halfway over, pirates came aboard. They were quite civil about it, and it cost thee {took} gold. There is a captain in Port Sorrow whom one can pay not to."), C_WARN);
            }
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longship_goes_over_and_comes_home() {
        let mut g = Game::new(640);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        for (k, land) in [
            (0, crate::world::R_NORSE),
            (1, crate::world::R_NORTH),
            (2, crate::world::R_ERG),
            (3, crate::world::R_DESERT),
            (4, crate::world::R_NYANZA),
            (5, crate::world::R_ERG),
            (6, crate::world::R_ISLES),
            (7, crate::world::R_NORTH),
        ] {
            let (x, y) = g.map.ferry[k];
            g.dev_tp(x, if k == 7 { y - 1 } else { y + 1 });
            g.sim.powers.sea = 0.0;
            g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
            let id = (g.ents.iter())
                .find(|e| e.home == (x, y) && matches!(e.k, EK::Npc(_)))
                .expect("a master")
                .id;
            let (_, asks) = g.ferry_talk(id).unwrap();
            assert_eq!(asks[0].1, format!("longship:{id}"));
            g.pl.gold = FARE - 1;
            g.take_longship(id);
            assert_eq!(g.pl.gold, FARE - 1, "none sails for less");
            g.pl.gold = FARE;
            let then = g.time;
            g.take_longship(id);
            let (px, py) = g.ents[0].tile();
            assert_eq!((g.map.realm(px, py), g.pl.gold), (land, 0));
            assert!(g.time > then);
        }
    }
}
