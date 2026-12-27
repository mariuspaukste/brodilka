//! **The Boar's Table**: what the clan does when somebody has won the
//! mammoth race (`game/race.rs`). It is kept at Hargath, round a fire by the
//! stone, on the first night after it that the winner is there, since it does
//! not begin without them; and is over at first light.
//!
//! One may sit down and eat, say something when they are all looking, dance
//! in the ring, hear how it was with the giants from Old Sunniva, who has it
//! from her grandmother, and drink against Hroc: another horn, or no more?
//! He can take from three to six. How many tonight, he does not know either.
//!
//! The things are drawn in `bake/revel.rs`. It is set out only while the
//! player is near, and nothing of it is saved but what is owed.
use super::*;
use crate::bake::{as_pic, P_FETE, P_MARCH, P_RACE, P_REVEL};
use crate::sim::{Sim, DAY};
use crate::world::march::{M_DRUM, M_SPIT};
use std::f32::consts::TAU;

/// the fire that it is all round
pub const FIRE: (i32, i32) = (54, 1719);
const NEAR: f32 = 30.0;
/// how far out they dance, and how fast they go round
const RING: f32 = 2.3;
const ROUND: f32 = 0.62;
/// how long the player is in it
const DANCE: f32 = 11.0;
const C_HALL: u32 = 0xf0d8a8ff;

enum Post {
    At(f32, f32, f32),
    /// so far round the fire
    Ring(f32),
}
use Post::{At, Ring};

/// Who and what is there: name, kind, picture, look, and where.
/// The first is Hroc; then Sunniva, Dagr, the drum and the pipe.
fn cast() -> Vec<(&'static str, usize, Option<usize>, u32, Post)> {
    let p = |n: usize| Some(as_pic(n));
    let mut v = vec![
        ("Hroc the Younger", V_FOLK, None, 41, At(4.6, 0.9, 1.0)),
        ("Old Sunniva", V_FOLK, None, 40, At(-3.6, -0.8, 1.0)),
        ("Dagr Two-Braids", V_FOLK, None, 45, At(0.6, 3.4, -1.0)),
        (
            "Gudrun, on the great drum",
            V_FOLK,
            None,
            58,
            At(-4.5, 0.9, 1.0),
        ),
        (
            "Pike, on the bone pipe",
            V_MINSTREL,
            None,
            7,
            At(-2.0, 3.4, 1.0),
        ),
    ];
    for j in 0..6 {
        // (a gap is left in it: there is always one more)
        v.push((
            "one of the Boar",
            V_FOLK,
            None,
            90 + 37 * j,
            Ring(j as f32 / 7.0 * TAU),
        ));
    }
    for (j, (x, y)) in [
        (-2.3f32, -3.4f32),
        (2.2, -3.1),
        (4.6, -0.9),
        (3.3, 1.7),
        (-4.6, -2.1),
    ]
    .into_iter()
    .enumerate()
    {
        v.push((
            "one of the Boar",
            V_FOLK,
            None,
            300 + 53 * j as u32,
            At(x, y, 1.0),
        ));
    }
    for (name, k, x, y) in [
        ("the fire", P_FETE + 1, 0.0f32, 0.0f32),
        ("the long table", P_REVEL, 3.6, -2.2),
        ("the long table", P_REVEL, -1.0, 5.0),
        ("the casks", P_REVEL + 1, 6.2, 0.3),
        ("the winner's chair", P_REVEL + 2, 0.2, -3.3),
        ("a rope of shields", P_REVEL + 3, 7.2, -1.0),
        ("a rope of shields", P_REVEL + 3, -1.6, -4.4),
        ("a boar, going round", P_MARCH + M_SPIT, -3.6, 3.6),
        ("the great drum", P_MARCH + M_DRUM, -5.1, 0.2),
        ("a pole with pennants", P_RACE, 2.2, 4.2),
    ] {
        v.push((name, V_FOLK, p(k), 0, At(x, y, 1.0)));
    }
    v
}

/// What Old Sunniva tells, a night each.
const TALES: [[&str; 3]; 3] = [
    [
        "\"There were seven of them, and they were tired. They had been walking since before there was anywhere to go. And the first of them said: I shall only sit down for a moment.\"",
        "\"That was the hills. Thou canst see where his back was. And the others as_pic about, as one does. And one by one they thought: well; if HE is.\"",
        "\"They are not dead, my grandmother said. They have only sat down. That is why we do not shout, near the Ribs. We shout everywhere else, to make up for it.\"",
    ],
    [
        "\"The mammoths were theirs. They had them as we have dogs. They sat at the door, and looked up, and were told that they were good.\"",
        "\"And when the big ones lay down the mammoths waited; a year, and ten years. And then came some very small people, out of the south, with cold feet. And the mammoths looked at us. And they looked at one another.\"",
        "\"We say that we tamed them. Dost thou know how one gets up on a mammoth? She kneels. Nobody taught her that. Somebody had asked it of her before, who was a great deal bigger, and had a kind voice.\"",
    ],
    [
        "\"The stone? That is not a stone. That was in somebody's shoe.\"",
        "\"She sat down upon the hill to take it out. The seventh, who was the youngest, and complained. She said: that is better! And she got up again, and went on. She is the only one of them that did.\"",
        "\"So it is no great thing, to have it over one's head. We tell them so. It is only that somebody carried it for a very long way, and did not know what was the matter; and it is as well to have felt how heavy that was.\"",
    ],
];

/// What Hroc says to each horn.
const HORNS: [&str; 7] = [
    "\"One! That is not one. That is for the dust.\"",
    "\"Two! Now we have begun.\"",
    "\"Three. My father stopped at three. We do not speak of him.\"",
    "\"Four! Which of thee said that?\"",
    "\"Five. I love this table. I want everybody to know it.\"",
    "\"Six,\" says Hroc, to somebody who is not there.",
    "Hroc says nothing. He is thinking about a mammoth.",
];

#[derive(Default)]
pub struct Horns {
    /// how many so far, and how many he can take
    pub n: u32,
    pub his: u32,
}

#[derive(Default)]
pub struct Revel {
    /// they are waiting for the winner to come; and the night it is kept
    pub owed: bool,
    pub night: Option<i64>,
    /// how many there have been, and how often Hroc has gone under
    pub kept: u32,
    pub under: u32,
    /// eaten, spoken, drunk, heard the tale: once in a night
    had: [bool; 4],
    told: bool,
    /// the horns, while it is to be decided; and the toast, to be chosen
    pub horns: Option<Horns>,
    asked: bool,
    tale: usize,
    cast: Vec<(u32, Option<usize>)>,
    posts: Vec<Post>,
    /// the player is in the ring, for so long yet
    pub dance: f32,
    beat: u32,
    next: f32,
    look_t: f32,
}
impl Revel {
    pub(super) fn has(&self, id: u32) -> bool {
        self.cast.iter().any(|c| c.0 == id)
    }
    pub(super) fn prop(&self, id: u32) -> Option<usize> {
        self.cast.iter().find(|c| c.0 == id)?.1
    }
    pub fn on(&self) -> bool {
        !self.cast.is_empty()
    }
}

impl Game {
    /// Somebody has won: there will be a table for them.
    pub(super) fn revel_owed(&mut self) {
        self.revel.owed = true;
        self.revel.told = false;
        self.msg(
            "\"Hargath eats tonight!\" That is Hroc, from the back. \"Come when it is dark! It does not begin without thee! We have TRIED!\"",
            C_GOLD,
        );
    }
    /// Is it going on tonight, wherever the player is?
    fn revel_now(&self) -> bool {
        self.evening() && self.revel.night == Some(Sim::day(self.time))
    }
    fn hroc(&self) -> Option<usize> {
        self.alive(self.revel.cast.first()?.0)
    }

    pub(super) fn revel_tick(&mut self, dt: f32) {
        if self.revel.on() {
            let far = self.ents[0].dist(FIRE.0 as f32, FIRE.1 as f32) > NEAR + 10.0;
            if far || !self.revel_now() {
                self.revel_clear();
            } else {
                self.revel_goes(dt);
            }
            return;
        }
        self.revel.look_t -= dt;
        if self.revel.look_t > 0.0 || !self.created {
            return;
        }
        self.revel.look_t = 0.8;
        if !self.revel.owed && !self.revel_now() {
            return;
        }
        if self.ents[0].dist(FIRE.0 as f32, FIRE.1 as f32) > NEAR || self.pl.ghost {
            return;
        }
        if !self.evening() {
            if !self.revel.told {
                self.revel.told = true;
                self.msg("They are carrying tables out by the stone, and a boar, and another boar. It will be when it is dark.", C_LORE);
            }
            return;
        }
        if self.revel.owed {
            let r = &mut self.revel;
            (r.owed, r.night, r.had) = (false, Some(Sim::day(self.time)), [false; 4]);
            (r.horns, r.asked, r.tale) = (None, false, 0);
            r.kept += 1;
            self.msg("There is a fire by the stone at Hargath, and everybody that there is. Somebody sees thee. \"THERE!\"", C_GOLD);
            self.sfx_me(sfx::S_TRUMPET);
        }
        self.revel_set();
    }
    fn revel_clear(&mut self) {
        let ids: Vec<u32> = self.revel.cast.drain(..).map(|c| c.0).collect();
        self.revel.posts.clear();
        self.revel.dance = 0.0;
        self.revel.horns = None;
        self.despawn(&ids);
    }
    fn revel_set(&mut self) {
        let (fx, fy) = (FIRE.0 as f32, FIRE.1 as f32);
        for (name, v, prop, look, post) in cast() {
            let id = self.nid();
            let mut e = Ent::new(id, EK::Npc(v), name.into(), FIRE.0, FIRE.1, 400);
            e.look = look;
            if let At(x, y, dy) = post {
                (e.x, e.y) = (fx + x, fy + y);
                e.home = e.tile();
                // (they look at the fire)
                let (dx, dy) = if prop.is_some() { (0.0, dy) } else { (-x, -y) };
                e.dir8 = dir8_of(dx, dy);
                e.anim.vdir = e.dir8;
                e.anim.face = if prop.is_some() || dx - dy >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                e.anim.back = prop.is_none() && dx + dy < 0.0;
            }
            self.ents.push(e);
            self.revel.cast.push((id, prop));
            self.revel.posts.push(post);
        }
        self.revel.next = 0.5;
        self.revel_goes(0.0);
    }

    /// Someone in the ring, at `a` round it.
    fn revel_step(&mut self, i: usize, a: f32, dt: f32) {
        let (s, c) = a.sin_cos();
        let e = &mut self.ents[i];
        // (and in and out, all together, as it goes)
        let r = RING + 0.28 * (self.clock * 2.85).sin();
        (e.x, e.y) = (FIRE.0 as f32 + c * r, FIRE.1 as f32 + s * r);
        e.path.clear();
        if i > 0 {
            e.home = e.tile();
            e.path.push((e.x.round() as i32, e.y.round() as i32));
        }
        e.dir8 = dir8_of(-s, c);
        e.anim.vdir = e.dir8;
        e.anim.walk += dt * RING * ROUND * 4.2;
        e.anim.face = if -s - c >= 0.0 { 1.0 } else { -1.0 };
        e.anim.back = c - s < 0.0;
    }

    fn revel_goes(&mut self, dt: f32) {
        let clock = self.clock;
        for n in 0..self.revel.cast.len() {
            let Ring(from) = self.revel.posts[n] else {
                continue;
            };
            if let Some(i) = self.alive(self.revel.cast[n].0) {
                self.revel_step(i, from + clock * ROUND, dt);
            }
        }
        if self.revel.dance > 0.0 {
            self.revel.dance -= dt;
            let off = self.keys != 0 || self.steering || !self.pl.held.is_empty();
            if off || self.revel.dance <= 0.0 || self.pl.ghost || !self.ents[0].path.is_empty() {
                self.revel.dance = 0.0;
                self.dance_ends();
            } else {
                self.revel_step(0, 6.0 / 7.0 * TAU + clock * ROUND, dt);
            }
        }
        self.revel.next -= dt;
        if self.revel.next > 0.0 {
            return;
        }
        self.revel.next = 0.55;
        let beat = self.revel.beat;
        self.revel.beat = beat.wrapping_add(1);
        let near = |g: &Game, m: usize| {
            (g.alive(g.revel.cast[m].0))
                .filter(|&i| g.ents[0].dist(g.ents[i].x, g.ents[i].y) < 14.0)
        };
        if beat % 4 != 3 {
            if let Some(i) = near(self, 3) {
                self.sfx_at(sfx::S_DRUM, i);
                self.ents[i].anim.ready = 1.0;
            }
        }
        if beat % 8 == 0 {
            if let Some(i) = near(self, 4) {
                self.sfx_at(sfx::S_LUTE, i);
            }
        }
        if beat % 14 == 9 {
            let m = [1, 2, 5, 7, 9, 11, 12, 13, 14, 15][self.rng.range(0, 9) as usize];
            let line = *self.rng.pick(&[
                "Who has the salt? No: who HAD the salt?",
                "Avalanche has got her head in at the kitchen. She has not got it out.",
                "I had two on Grandmother. I always have two on Grandmother.",
                "This is the good end of the boar.",
                "Louder! They can still hear us in Zhurr, but only just!",
                "She had flowers on her. She has eaten them now.",
                "I was in that race! I was the one shouting!",
                "Do not sit on that. That is Durn.",
                "Again! The one with the stamping!",
                "Mind the baby. No, the other baby. That one is a cheese.",
            ]);
            if let Some(i) = near(self, m) {
                self.ents[i].talk(line, 0xf0ead8ff);
            }
        }
    }
    fn dance_ends(&mut self) {
        self.msg(
            "Thou art let go of, all at once, as one is. The hill goes round once more by itself.",
            C_LORE,
        );
    }

    // ------------------------------------------------------------ what is said
    pub fn revel_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let r = &self.revel;
        let n = r.cast.iter().position(|c| c.0 == id)?;
        let ask = |l: &str, w: &str| (l.to_string(), format!("revel:{id}:{w}"));
        let say = |s: &str, v: Vec<(String, String)>| Some((vec![s.to_string()], v));
        if n == 0 {
            if let Some(h) = &r.horns {
                let line = HORNS[(h.n.max(1) as usize - 1).min(6)];
                return say(
                    line,
                    vec![ask("Another", "drink"), ask("I have had enough", "stop")],
                );
            }
            if r.asked {
                return say(
                    "He hits the table with a cup until it is quiet. It takes a while, and two cups. They are all looking at thee.",
                    vec![
                        ask("\"To her who did the running.\"", "t0"),
                        ask("\"To those who came in after.\"", "t1"),
                        ask("\"To those who are only sitting down.\"", "t2"),
                        ask("\"To me!\"", "t3"),
                    ],
                );
            }
            let mut v = vec![];
            if !r.had[0] {
                v.push(ask("Sit down and eat", "eat"));
            }
            if !r.had[1] {
                v.push(ask("I will say something", "toast"));
            }
            if !r.had[2] {
                v.push(ask("Drink with me", "drink"));
            }
            return say(
                if r.under > 0 {
                    "\"HERE it is! Thy chair is that one. The one with the flowers. We had to stop somebody eating them. And thou and I have a matter of a horn between us.\""
                } else {
                    "\"HERE it is! Thy chair is that one. The one with the flowers. We had to stop somebody eating them.\""
                },
                v,
            );
        }
        match n {
            1 if r.had[3] => say("\"That was all of it, dear. There are others. There is always another night.\"", vec![]),
            1 if r.tale > 0 => {
                let t = &TALES[self.revel_tale()];
                let more = ["Go on", "And then?", "I see"][r.tale - 1];
                say(t[r.tale - 1], vec![ask(more, "tale")])
            }
            1 => say(
                "\"Sit by me, dear. It is out of the smoke, and one hears less of Hroc.\"",
                vec![ask("How was it with the giants?", "tale")],
            ),
            2 => say(
                if r.dance > 0.0 {
                    "\"Left! The OTHER left!\""
                } else {
                    "\"They have left a gap in it. They always do. Well? I waited until the Ribs; thou needst not.\""
                },
                if r.dance > 0.0 || self.pl.riding { vec![] } else { vec![ask("Dance", "dance")] },
            ),
            3 => say("\"I hit it,\" says Gudrun, \"and they go round. I have never seen the other side of this fire.\"", vec![]),
            4 => say("He does not take it out of his mouth. He raises both his eyebrows at thee, in time.", vec![]),
            _ if r.cast[n].1.is_some() => say(self.revel_thing(n), vec![]),
            _ => {
                let s = ["\"That was thee? On THAT one? Up there? Well!\"", "\"Eat! Eat. One runs on what one had yesterday.\"", "\"I had money on Dagr. But I shouted for thee. One can do both.\""];
                say(s[n % 3], vec![])
            }
        }
    }
    fn revel_thing(&self, n: usize) -> &'static str {
        match self.revel.cast[n].1 {
            Some(p) if p == as_pic(P_REVEL) => "A boar's head, with an apple; bread, a cheese, another cheese. Somebody small is under the table with a third.",
            Some(p) if p == as_pic(P_REVEL + 1) => "Mead. The great cask has a mark on its side for how far down they got last year, and a line under it that says: HA.",
            Some(p) if p == as_pic(P_REVEL + 2) => "Two tusks, a bear and a great many flowers. It is wider than thou art. It was made for whoever might win.",
            Some(p) if p == as_pic(P_REVEL + 3) => "Every one of the shields has been hit with something. They are proud of that.",
            _ => "It is warm here. That is most of what a feast is.",
        }
    }
    /// Which tale it is tonight.
    fn revel_tale(&self) -> usize {
        self.revel.kept.saturating_sub(1) as usize % TALES.len()
    }

    pub(crate) fn revel_cmd(&mut self, id: u32, what: &str) {
        let cmd = format!("revel:{id}:{what}");
        let offered = (self.revel_talk(id)).is_some_and(|t| t.1.iter().any(|a| a.1 == cmd));
        if !offered || self.pl.ghost {
            self.win = Win::None;
            self.touch_ui();
            return;
        }
        self.touch_ui();
        self.win = Win::None;
        let hroc = self.hroc();
        let hroc_says = |g: &mut Game, s: &str| {
            if let Some(i) = hroc {
                g.ents[i].talk(s, C_HALL);
            }
        };
        match what {
            "eat" => {
                self.revel.had[0] = true;
                let p = self.pm();
                (p.hp, p.mana) = (p.mhp, p.mmana);
                p.combat.poison = 0;
                self.pl.add(Item::new(item_idx("bread"), 2));
                self.pl.add(Item::new(item_idx("cookedfish"), 2));
                self.msg("The chair is warm; somebody has been sitting in it, and says so. Boar, and bread to put it on, and a thing with honey. It goes on for some time. When thou canst not any more they put the rest in thy pack.", C_GOOD);
            }
            "toast" => {
                self.revel.asked = true;
                self.win = Win::Ctx(id);
            }
            "t0" | "t1" | "t2" | "t3" => {
                self.revel.asked = false;
                self.revel.had[1] = true;
                let (karma, fame, line, cry) = match what {
                    "t0" => (20, 40, "It is quiet; and then all of them turn round to look at her, out there in the dark. She stops chewing. The noise that they make then has never been measured.", "TO HER!"),
                    "t1" => (60, 20, "Old Sunniva is the first one up. \"Now THAT,\" she says, \"is somebody who has been last.\" Dagr wipes his eye with one braid, and then with the other.", "AFTER! AFTER!"),
                    "t2" => (30, 30, "Nobody shouts. They turn to the hills, all together, and lift the horns; and they drink that one without a word. Then Hroc says, very low: \"Who told thee about that?\"", "..."),
                    _ => (-10, 60, "There is a silence. And then such a roar that a shield falls down. \"At LAST!\" cries Hroc. \"They all think it! They all say something about the MAMMOTH!\"", "TO THEE!"),
                };
                self.pl.karma += karma;
                self.pl.fame = (self.pl.fame + fame).min(15000);
                self.msg(line, C_GOLD);
                for m in [2, 11, 13, 15] {
                    if let Some(i) = self.alive(self.revel.cast[m].0) {
                        self.ents[i].talk(cry, 0xffffffff);
                    }
                }
                self.sfx_me(sfx::S_TRUMPET);
            }
            "tale" => {
                self.revel.tale += 1;
                if self.revel.tale > 3 {
                    self.revel.tale = 0;
                    self.revel.had[3] = true;
                    self.pl.karma += 15;
                    self.msg("She pats thy hand, twice, and looks at the fire. The hills are very dark up there, and very large.", C_LORE);
                } else {
                    self.win = Win::Ctx(id);
                }
            }
            "dance" => {
                self.cancel_activity();
                self.revel.dance = DANCE;
                self.msg("Somebody has thee by the one hand, and somebody by the other. (Walk, and thou art out of it.)", C_LORE);
            }
            "drink" => self.a_horn(id),
            _ => {
                // enough
                self.revel.horns = None;
                self.revel.had[2] = true;
                self.pl.karma += 5;
                hroc_says(self, "Wise! Wise. I have never tried it.");
                self.msg("Thou turnest the horn over, as one does, and there is only a little in it. Nobody thinks the less of thee; Sunniva thinks rather more.", C_LORE);
            }
        }
    }

    /// The chance of going under with the `n`th.
    pub fn horn_risk(&self, n: u32) -> f32 {
        if n < 3 {
            return 0.0;
        }
        let head = (self.pl.str_ - 40) as f32 / 300.0;
        ((n - 2) as f32 * 0.13 - head).clamp(0.03, 0.85)
    }
    fn a_horn(&mut self, id: u32) {
        if self.revel.horns.is_none() {
            // (three to six; four or five for the most part)
            let his = 3 + (self.rng.f() + self.rng.f()) as u32 + self.rng.range(0, 1) as u32;
            self.revel.horns = Some(Horns { n: 0, his });
        }
        let h = self.revel.horns.as_mut().unwrap();
        h.n += 1;
        let (n, his) = (h.n, h.his);
        self.sfx_me(sfx::S_GULP);
        if self.rng.chance(self.horn_risk(n)) {
            self.revel.horns = None;
            self.revel.had[2] = true;
            self.goes_under(n);
        } else if n > his {
            self.revel.horns = None;
            self.revel.had[2] = true;
            self.revel.under += 1;
            self.pl.fame = (self.pl.fame + 60).min(15000);
            if let Some(i) = self.hroc() {
                self.ents[i].talk("I am going to sit down for a moment.", C_HALL);
            }
            self.sfx_me(sfx::S_GAIN);
            if self.revel.under == 1 {
                self.pl.add(Item::new(item_idx("drinkhorn"), 1));
                self.msg("Hroc looks at his horn, and it is empty; and then he is not there. \"HE IS UNDER!\" They carry thee once round the fire, and put the horn in thy hands. It is his own. He says so himself, from below: it is thine.", C_GOLD);
            } else {
                self.pl.gold += 60;
                self.msg("Under he goes. Sixty gold changes hands, and the hands are thine. \"I let thee,\" says the table.", C_GOLD);
            }
        } else {
            self.shake = 0.12 * n as f32;
            self.win = Win::Ctx(id);
        }
    }
    /// One horn too many: and it is morning.
    fn goes_under(&mut self, n: u32) {
        let day = Sim::day(self.time) as f32;
        self.time = self.time.max((day + night::WAKE) * DAY);
        self.wake_shade = 1.0;
        let p = self.pm();
        p.hp = (p.hp * 3 / 4).max(1);
        self.revel_clear();
        self.pl.add(Item::new(item_idx("hairflower"), 1));
        self.msg(
            &format!(
                "The {} horn has a hill in it. The hill gets up.",
                ["first", "second", "third", "fourth", "fifth", "sixth", "seventh"]
                    [(n as usize - 1).min(6)]
            ),
            C_WARN,
        );
        self.msg("It is morning. Thou art lying in the straw, against something warm that breathes; and it has been breathing very carefully, so as not to wake thee. Somebody has put a flower behind thine ear. By the length of the reach, it was she.", C_LORE);
    }

    // ------------------------------------------------------------ kept, and called for
    pub fn revel_line(&self) -> String {
        let r = &self.revel;
        let had = r
            .had
            .iter()
            .enumerate()
            .map(|(k, &h)| (h as u32) << k)
            .sum::<u32>();
        format!(
            "{} {} {} {} {had}",
            r.owed as u8,
            r.night.unwrap_or(-1),
            r.kept,
            r.under
        )
    }
    pub fn revel_from(s: &str) -> Revel {
        let mut n = s.split(' ').map(|v| v.parse::<i64>().unwrap_or(0));
        let mut n = || n.next().unwrap_or(0);
        let mut r = Revel {
            owed: n() == 1,
            night: Some(n()).filter(|&d| d >= 0),
            kept: n().clamp(0, 99999) as u32,
            under: n().clamp(0, 99999) as u32,
            ..Default::default()
        };
        let had = n();
        for k in 0..4 {
            r.had[k] = had >> k & 1 == 1;
        }
        r
    }
    /// `revel`: as if a race had been won, and it were dark.
    pub(super) fn revel_console(&mut self) -> String {
        self.revel_clear();
        self.revel.owed = true;
        self.time = (Sim::day(self.time) as f32 + 0.62) * DAY;
        self.revel.look_t = 0.0;
        let went = self.dev_tp(FIRE.0 - 1, FIRE.1 + 4);
        if went.starts_with('!') {
            return went;
        }
        "The Boar's Table, at Hargath. Hroc is by the casks; Sunniva and Dagr are at the fire"
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(seed: u32) -> Game {
        let mut g = Game::new(seed);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g
    }
    fn run(g: &mut Game, s: f32) {
        for _ in 0..(s * 30.0) as usize {
            g.update(1.0 / 30.0);
        }
    }
    fn who(g: &Game, name: &str) -> u32 {
        let c = g
            .revel
            .cast
            .iter()
            .find(|c| g.ents[g.alive(c.0).unwrap()].name.contains(name));
        c.unwrap_or_else(|| panic!("no {name}")).0
    }
    fn does(g: &mut Game, name: &str, what: &str) {
        let id = who(g, name);
        let cmd = format!("revel:{id}:{what}");
        let t = g.revel_talk(id).unwrap();
        assert!(t.1.iter().any(|a| a.1 == cmd), "{name} {what}: {t:?}");
        g.ui_cmd(&cmd);
    }

    #[test]
    fn it_waits_for_the_winner_and_for_the_dark() {
        for seed in [640, 1997] {
            let mut g = game(seed);
            g.time = 3.3 * DAY;
            g.dev_tp(FIRE.0 - 1, FIRE.1 + 4);
            run(&mut g, 2.0);
            assert!(!g.revel.on() && !g.revel.told, "nobody has won");
            g.revel_owed();
            run(&mut g, 2.0);
            assert!(!g.revel.on() && g.revel.told, "by day");
            // not there that night: they wait for the next
            g.dev_tp(150, 150);
            g.time = 3.6 * DAY;
            run(&mut g, 2.0);
            assert!(g.revel.owed && !g.revel.on());
            g.time = 4.6 * DAY;
            g.dev_tp(FIRE.0 - 1, FIRE.1 + 4);
            run(&mut g, 2.0);
            assert!(g.revel.on() && !g.revel.owed && g.revel.kept == 1);
            // all of them where one can stand
            for (n, (id, prop)) in g.revel.cast.clone().into_iter().enumerate() {
                let e = &g.ents[g.alive(id).unwrap()];
                let (x, y) = e.tile();
                assert!(
                    (x, y) == FIRE || g.map.passable(x, y) && g.map.building_at(x, y).is_none(),
                    "{seed}: {} at {x},{y}",
                    e.name
                );
                assert_eq!(prop.is_some(), n >= 16);
                assert_eq!(g.show_prop(id), prop);
                assert!(g.revel_talk(id).is_some());
            }
            // away and back again, and loaded: it is the same night
            does(&mut g, "Hroc", "eat");
            let line = g.save();
            g.dev_tp(150, 150);
            run(&mut g, 1.0);
            assert!(!g.revel.on());
            let mut h = Game::new(seed);
            assert!(h.load(&line));
            run(&mut h, 2.0);
            assert!(h.revel.on() && h.revel.kept == 1);
            let id = who(&h, "Hroc");
            assert!(!h
                .revel_talk(id)
                .unwrap()
                .1
                .iter()
                .any(|a| a.1.ends_with("eat")));
            // and over by morning
            h.time = 4.98 * DAY;
            run(&mut h, 1.0);
            assert!(!h.revel.on() && !h.revel.owed);
        }
    }

    #[test]
    fn one_eats_speaks_dances_and_hears_the_tale() {
        let mut g = game(1997);
        assert!(!g.console("revel").starts_with('!'));
        run(&mut g, 1.5);
        g.ents[0].hp = 5;
        does(&mut g, "Hroc", "eat");
        assert_eq!(g.ents[0].hp, g.ents[0].mhp);
        let karma = g.pl.karma;
        does(&mut g, "Hroc", "toast");
        does(&mut g, "Hroc", "t1");
        assert_eq!(g.pl.karma, karma + 60);
        for _ in 0..4 {
            does(&mut g, "Sunniva", "tale");
        }
        let id = who(&g, "Sunniva");
        assert!(g.revel_talk(id).unwrap().1.is_empty());
        does(&mut g, "Dagr", "dance");
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..90 {
            run(&mut g, 0.1);
            let d = g.ents[0].dist(FIRE.0 as f32, FIRE.1 as f32);
            assert!((1.7..3.0).contains(&d), "{d}");
            seen.insert(g.ents[0].tile());
        }
        assert!(seen.len() > 6);
        // (left of one's own will, or at the end of it)
        g.walk_to(FIRE.0, FIRE.1 + 4, 0);
        run(&mut g, 2.0);
        assert!(g.revel.dance <= 0.0);
        assert!(g.ents[0].dist(FIRE.0 as f32, FIRE.1 as f32) > 3.0);
    }

    #[test]
    fn a_horn_too_many() {
        let (mut won, mut under) = (0, 0);
        let mut g = game(1997);
        for n in 0..120u64 {
            g.rng = Rng::new(n * 13 + 5);
            g.console("revel");
            run(&mut g, 1.0);
            let before = g.revel.under;
            for _ in 0..9 {
                does(&mut g, "Hroc", "drink");
                if g.revel.horns.is_none() {
                    break;
                }
            }
            assert!(g.revel.horns.is_none());
            if g.revel.under > before {
                won += 1;
                assert!(g.revel.on());
            } else {
                under += 1;
                assert!(g.hour() >= night::WAKE && !g.revel.on());
            }
        }
        println!("won {won}, under {under}");
        assert!(won > 25 && under > 25, "{won} {under}");
        assert_eq!(g.pl.count(item_idx("drinkhorn")), 1);
        // or one stops
        g.console("revel");
        run(&mut g, 1.0);
        does(&mut g, "Hroc", "drink");
        does(&mut g, "Hroc", "stop");
        let id = who(&g, "Hroc");
        assert!(!g
            .revel_talk(id)
            .unwrap()
            .1
            .iter()
            .any(|a| a.1.ends_with("drink")));
    }
}
