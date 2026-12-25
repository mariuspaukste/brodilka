//! Something for the dancers, and the dance one would like. Whoever dances,
//! or drums for them, can be spoken to: each has a word of her own; a coin or
//! a handful is thrown upon the stage; and they may be asked for another of
//! their acts, which they change into there and then, or, where there is but
//! the one, for a tale to be danced while it is sung. A house that has had
//! `REGULAR` gold of thee knows thee, and dances what it is asked for nothing.
use super::*;

/// how many houses have dancers
pub const HOUSES: usize = 5;
const REGULAR: u32 = 100;
const ASK: i64 = 15;

pub(super) const TALES: [(&str, [&str; 3]); 3] = [
    (
        "The River",
        [
            "She is the river; and now she is the girl who has to cross it.",
            "It is at her knee. It is at her waist. She holds the lamp up.",
            "And there is the other bank; and he has not even waited!",
        ],
    ),
    (
        "The Butter-Thief",
        [
            "Hush! He is at the pot. He is four years old, and a god.",
            "What butter? THIS butter? He has never seen any butter.",
            "She opens his mouth, to look; and all the stars are in it.",
        ],
    ),
    (
        "The Peacock",
        [
            "One cloud; no bigger than a hand.",
            "He opens his tail. He shuts it. Was that a drop?",
            "Rain! And he has forgotten that anybody was looking.",
        ],
    ),
];

/// What each of them has to say.
fn word(name: &str) -> &'static str {
    match name {
        "Rosalva" => "Eleven pounds of feathers; and I must look as though I had grown them.",
        "Iracema" => "They shout my name, and I cannot see one of them: it is the lamps. I blow the kiss at the lamps.",
        "Celeste" => "I count. If thou seest my lips move, it is not a prayer. It is four.",
        "Yasmina" => "The veil does the work. I only go where it is going.",
        "Dalva" => "Everybody asks how one does not tread on the veil. Ask Samira.",
        "Samira" => "I trod on it ONCE.",
        "Marina" => "No shoes, upon these boards. I am the bravest woman in Velaquara.",
        "Jaciara" => "The flowers are real. By the last turn, there are bees.",
        "Luzinete" => "It goes out, and it comes in. That is all that a tide is. The rest is practice.",
        "Kalyani" => "A hundred bells to a foot; and Savitri Amma can hear which of them was late.",
        "Meenakshi" => "Tonight I am the river. Yesterday I was the boat.",
        "Tara" => "It is not my feet that ache. It is my eyebrows.",
        "Ambika" => "The Rao comes every evening, in a plain coat. So we bow to the coat.",
        "Rukmini" => "Seven years, before one is let on the stone. I counted them.",
        "Leela" => "When I smile, that is the dance. When I grin, Rukmini has missed a beat.",
        "Chandni" => "Nine turns. One leaves one's head behind, and lets it catch up.",
        "Roshni" => "There are four hundred mirrors on this skirt. I have seen thee in every one.",
        "Bijli" => "My mother named me for the lightning. The next one she called Peace.",
        "Megha" => "It DID rain. Once. I have never heard the end of it.",
        "Saloni" => "Coins on a belt! They throw more, to see whether those will stick.",
        "Varsha" => "The silk is so light that it gets there a little after I do.",
        "Sivaine" => "One lets go. That is the whole of it. It takes about two hundred years.",
        "Ysolin" => "I am the last leaf of the autumn. The others make me go last BECAUSE I hurry.",
        "Maruelle" => "I sneeze, when it is real blossom. In the third turn I have made a step of it.",
        "Evenna" => "I hold up the sky. Then my arms ache, and it is night: so that is why.",
        "Corisande" => "There is a star missing from my left sleeve. If thou shouldst look up, and there is one too many, say nothing.",
        "Liswyn" => "I am the youngest. They still tell people that I am only three hundred.",
        "Pippa" => "It is much easier without the pails.",
        "Old Linnet" => "They lift; I say oh. At my age one is glad of a speaking part.",
        _ => "They dance; I count; and nobody ever throws a flower at the drum.",
    }
}

impl Game {
    /// Which show they are in, as a dancer or the drummer, and which house
    /// it is.
    fn dancer(&self, id: u32) -> Option<(usize, usize, &'static Troupe)> {
        self.shows.iter().enumerate().find_map(|(k, s)| {
            let m = s.cast.iter().position(|c| c.0 == id)?;
            if s.what == What::Feast {
                // (the temple's three, and the Hall's six)
                return match m {
                    0..3 => Some((k, 1, &TEMPLE)),
                    3..9 => Some((k, 3, &MIRRORS)),
                    _ => None,
                };
            }
            let t = s.what.troupe()?;
            let house = [
                What::Revue,
                What::Kanakpur,
                What::Suryagarh,
                What::Mirrors,
                What::Star,
            ];
            let h = house.iter().position(|w| *w == s.what)?;
            // (or the fourth of the elves', who came last)
            (m < 4 || m == t.places.len()).then_some((k, h, t))
        })
    }
    /// The act that is on, or that they are changing for.
    fn act_on(&self, k: usize, t: &Troupe) -> usize {
        let beat = self.shows[k].blows;
        t.act(beat).or(t.act(beat + CHANGE)).unwrap_or(0)
    }

    /// What is said to who speaks to one, and what may be answered.
    pub fn dance_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let (k, h, t) = self.dancer(id)?;
        let name = &self.ents[self.find(id)?].name;
        let mut lines = vec![format!("\"{}\"", word(name))];
        let regular = self.pl.tips[h] >= REGULAR;
        if regular {
            let me = &self.ents[0].name;
            lines.push(format!(
                "\"There thou art, {me}! What shall we dance for thee?\""
            ));
        }
        let mut asks = vec![
            (
                "Throw a coin \u{b7} 5 gp".into(),
                format!("dance:{id}:tip:5"),
            ),
            (
                "Throw a handful \u{b7} 25 gp".into(),
                format!("dance:{id}:tip:25"),
            ),
        ];
        if self.shows[k].what == What::Feast {
            return Some((lines, asks));
        }
        let price = if regular {
            String::new()
        } else {
            format!(" \u{b7} {ASK} gp")
        };
        let on = self.act_on(k, t);
        for (a, (name, _)) in t.acts.iter().enumerate() {
            if t.acts.len() > 1 && a != on {
                let name = name.trim_end_matches('!');
                asks.push((
                    format!("Ask for {name}{price}"),
                    format!("dance:{id}:ask:{a}"),
                ));
            }
        }
        for (a, (name, _)) in t.tales.iter().enumerate() {
            if self.shows[k].tale != a + 1 {
                asks.push((
                    format!("Ask for {name}{price}"),
                    format!("dance:{id}:ask:{a}"),
                ));
            }
        }
        Some((lines, asks))
    }

    pub(crate) fn dance_cmd(&mut self, id: u32, what: &str, n: usize) {
        let (Some((k, h, t)), Some(i)) = (self.dancer(id), self.alive(id)) else {
            self.win = Win::None;
            return;
        };
        let near = self.ents[0].dist(self.ents[i].x, self.ents[i].y) < TALK_REACH + 2.0;
        if self.pl.ghost || !near {
            return;
        }
        let regular = self.pl.tips[h] >= REGULAR;
        let cost = match (what, n) {
            ("tip", 5 | 25) => n as i64,
            ("ask", a)
                if self.shows[k].what != What::Feast && a < t.acts.len().max(t.tales.len()) =>
            {
                if regular {
                    0
                } else {
                    ASK
                }
            }
            _ => return,
        };
        if self.pl.gold < cost {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= cost;
        self.pl.tips[h] = self.pl.tips[h].saturating_add(cost as u32);
        if cost > 0 {
            self.sfx_me(sfx::S_COIN);
        }
        if what == "tip" {
            self.thrown(i, k, n >= 25);
        } else {
            self.asked(k, t, n);
        }
        if !regular && self.pl.tips[h] >= REGULAR {
            self.pl.fame += 25;
            self.msg(
                "They know thee here, now. Whatever thou askest for, they will dance it, and take nothing.",
                C_GOLD,
            );
        }
        self.touch_ui();
    }

    /// Coins upon the stage, and flowers too if it was a handful: and one of
    /// them comes back.
    fn thrown(&mut self, i: usize, k: usize, handful: bool) {
        self.spell_fx(FX_PETALS, i, i, 0, handful);
        let line = *self.rng.pick(if handful {
            &[
                "For ME? Thou art very good!",
                "Look at that! It is a feast-day!",
                "Oh! Here: catch!",
            ]
        } else {
            &[
                "Thank thee, kind heart.",
                "I saw that. Bless thee.",
                "That is my supper. Thank thee!",
            ]
        });
        self.ents[i].talk(line, 0xffd0e0ff);
        if !handful {
            return;
        }
        self.pl.add(Item::new(item_idx("hairflower"), 1));
        self.msg("A flower comes back to thee, out of her hair.", C_GOLD);
        let feast = self.shows[k].what == What::Feast;
        let t = self.shows[k].what.troupe().unwrap_or(&TEMPLE);
        let (from, to, drum) = if feast {
            feast::CROWD
        } else {
            (5, t.places.len(), 3)
        };
        for _ in 0..2 {
            let m = self.rng.range(from as i32, to as i32 - 1) as usize;
            if let Some(j) = self.alive(self.shows[k].cast[m].0) {
                self.ents[j].talk(if feast { "Wah! Wah!" } else { t.lines[0] }, 0xf0ead8ff);
            }
        }
        if let Some(j) = self.alive(self.shows[k].cast[drum].0) {
            self.sfx_at(sfx::S_SHOUT, j);
        }
    }

    /// They go and change for act `a`; or they begin upon tale `a`.
    fn asked(&mut self, k: usize, t: &Troupe, a: usize) {
        let s = &mut self.shows[k];
        if t.tales.is_empty() {
            let n = t.acts.len() as u32;
            s.blows = (a as u32 + n) * (ACT + CHANGE) - CHANGE;
        } else {
            s.tale = a + 1;
            s.blows = 0;
        }
        s.next = 0.0;
        self.win = Win::None;
    }

    /// The tale that was asked for: how it is danced, and what is sung.
    pub(super) fn tale_told(&mut self, k: usize, beat: u32) {
        let (t, tale) = (self.shows[k].what.troupe().unwrap(), self.shows[k].tale);
        if tale == 0 {
            return;
        }
        if beat == 0 || beat >= ACT {
            if beat >= ACT {
                self.shows[k].tale = 0;
            }
            for j in 0..3 {
                self.shows[k].cast[j].3 = Some(t.picture(Some(0), j, self.shows[k].tale));
            }
        }
        let (name, sung) = t.tales[tale - 1];
        let line = match beat {
            0 => name,
            6 => sung[0],
            26 => sung[1],
            46 => sung[2],
            ACT => t.lines[1],
            _ => return,
        };
        let m = if beat == ACT { 6 } else { 4 };
        if let Some(i) = self.alive(self.shows[k].cast[m].0) {
            self.ents[i].talk(line, if m == 4 { 0xffd870ff } else { 0xf0ead8ff });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::show;
    use super::*;

    fn at(hour: f32, (x, y): (i32, i32)) -> Game {
        let plan = include_str!("../../../web/studio/plan.txt");
        assert_eq!(studio::hand_plan(plan, false), "");
        let mut g = Game::new(640);
        studio::hand_plan("", false);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.time = crate::sim::DAY * (3.0 + hour);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        beats(&mut g, 0.3);
        g
    }

    fn asks(g: &Game, id: u32) -> Vec<String> {
        g.dance_talk(id)
            .unwrap()
            .1
            .into_iter()
            .map(|a| a.0)
            .collect()
    }
    fn beats(g: &mut Game, s: f32) {
        for _ in 0..(s * 30.0) as usize {
            g.update(1.0 / 30.0);
        }
    }

    #[test]
    fn the_dancers_take_a_coin_and_dance_what_they_are_asked() {
        // (more than one act: they change for it, and go on from there)
        let mut g = at(0.4, (150, 841));
        g.pl.gold = 200;
        let id = show(&g, What::Revue).cast[0].0;
        assert!(g.ents[g.find(id).unwrap()].name == "Rosalva");
        assert!(!asks(&g, id).iter().any(|a| a.contains("The Plumes")));
        g.ui_cmd(&format!("dance:{id}:tip:25"));
        assert_eq!((g.pl.gold, g.pl.tips[0]), (175, 25));
        assert_eq!(g.pl.count(item_idx("hairflower")), 1);
        assert!(g.fx.iter().any(|f| f.kind == FX_PETALS));
        assert!(asks(&g, id).contains(&"Ask for The Low Tide \u{b7} 15 gp".to_string()));
        g.ui_cmd(&format!("dance:{id}:ask:2"));
        beats(&mut g, 5.0);
        assert_eq!(g.ents[g.find(id).unwrap()].name, "Marina");
        assert_eq!((g.pl.gold, g.pl.tips[0]), (160, 40));
        // the house comes to know them; and it is in what is saved
        for n in [25, 25, 5, 5] {
            g.ui_cmd(&format!("dance:{id}:tip:{n}"));
        }
        assert_eq!((g.pl.gold, g.pl.tips[0]), (100, 100));
        g.ui_cmd(&format!("dance:{id}:ask:0"));
        beats(&mut g, 5.0);
        assert_eq!((g.pl.gold, g.pl.tips[0]), (100, 100));
        assert_eq!(g.ents[g.find(id).unwrap()].name, "Rosalva");
        assert!(g.save().contains("tips=100,0,0,0"));
        // nothing for nothing, nor from the other end of the street
        g.pl.gold = 3;
        g.ui_cmd(&format!("dance:{id}:tip:5"));
        assert_eq!((g.pl.gold, g.pl.tips[0]), (3, 100));
        let patron = show(&g, What::Revue).cast[6].0;
        assert!(g.dance_talk(patron).is_none());
    }

    #[test]
    fn a_tale_is_danced_at_the_temple_and_then_the_dance_goes_on() {
        let mut g = at(0.3, (145, 269));
        g.pl.gold = 50;
        let id = show(&g, What::Kanakpur).cast[1].0;
        let step = |g: &Game| show(g, What::Kanakpur).cast[1].3.unwrap() >> 4 & 7;
        assert_eq!((asks(&g, id).len(), step(&g)), (5, 0));
        g.ui_cmd(&format!("dance:{id}:ask:1"));
        beats(&mut g, 1.0);
        assert_eq!((step(&g), g.pl.gold), (2, 35));
        assert!(!asks(&g, id).iter().any(|a| a.contains("Butter")));
        beats(&mut g, 42.0);
        assert_eq!((step(&g), show(&g, What::Kanakpur).tale), (0, 0));
    }
}
