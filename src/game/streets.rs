//! What goes on in the streets while nobody is asking for anything.
//!
//! **Talk.** Every so often two of the townsfolk near the player stop, turn
//! to one another, and have a few words: of what is dear in the market, what
//! the council is about, the weather, the celebration that is coming; of a
//! quest that this player has seen through, and how it ended, or of somebody
//! who is still looking for help; and of the player, when either of them has
//! an opinion (`hearts.rs`). Or of nothing in particular, each land in its
//! own way (`TALK`).
//!
//! **Children.** By day, in a town, there are children in the street. They
//! play tag, or bowl a hoop, or fly a kite, of the sort that is flown there.
//! One may join in the tag. At dusk they are called in; when a monster comes
//! they run like everybody else.
//!
//! All of it is only while the player is by, and nothing of it is saved.
use super::script::ledger::Stands;
use super::*;
use crate::economy::{self, GOOD_NAMES};

/// how near the player people are heard, and how far two of them will walk
const HEARD: f32 = 8.5;
const APART: f32 = 6.0;
/// where children come into being, out of sight, and where they are let go
const KIDS_AT: (f32, f32) = (12.0, 18.0);
const KIDS_GONE: f32 = 26.0;
/// how far from the middle of their game they go
const YARD: i32 = 4;
const C_SAY: u32 = 0xe8e4d4ff;
const C_KID: u32 = 0xffe8b0ff;

/// Two people, and what they have to say to each other by turns.
struct Chat {
    who: [u32; 2],
    lines: Vec<String>,
    at: usize,
    /// until the next line; before the first, how long they may take to meet
    t: f32,
    met: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Play {
    Tag,
    Hoop,
    Kite,
}
struct Yard {
    kids: Vec<u32>,
    game: Play,
    mid: (i32, i32),
    /// whose turn it is to catch: one of them, or the player's id
    it: u32,
    /// nobody is caught again at once
    safe: f32,
    think: f32,
    corner: usize,
    /// the player plays too
    joined: bool,
    home: bool,
}
#[derive(Default)]
pub struct Streets {
    chat: Option<Chat>,
    next: f32,
    yard: Option<Yard>,
    look: f32,
    /// what has been talked of lately
    said: std::collections::VecDeque<u32>,
}

/// What people say to one another, where there is nothing to say: by turns.
type Talk = &'static [&'static str];
const ANY: &[Talk] = &[
    &[
        "Hast thou got my ladder?",
        "Which ladder?",
        "Thou hast got my ladder.",
    ],
    &[
        "How is thy mother?",
        "Better. Worse. She is up.",
        "Give her my best.",
    ],
    &[
        "I had a dream about thee.",
        "Was I well?",
        "Thou wast a goose. But well.",
    ],
    &["Thou art looking tired.", "I am not tired. It is my face."],
    &["What day is it?", "The same as yesterday, only later."],
];
const NORTH: &[Talk] = &[
    &[
        "Is that thy pig?",
        "It is nobody's pig.",
        "It has been in my kitchen.",
        "Then it is thine.",
    ],
    &[
        "The roof is leaking again.",
        "Put a bucket under it.",
        "The bucket is leaking.",
    ],
    &[
        "They say there were wolves on the Road.",
        "They say that every year.",
        "They were asking the way to thy house.",
    ],
    &[
        "What is for supper?",
        "Turnip.",
        "And after?",
        "The other turnip.",
    ],
    &[
        "My boy wants to be a knight.",
        "Has he a horse?",
        "He has a stick. He is very good to it.",
    ],
    &[
        "Was that thunder?",
        "That was my stomach.",
        "Then it is going to rain in thy stomach.",
    ],
];
const TROPICS: &[Talk] = &[
    &[
        "The monkey has got my hat.",
        "He looks well in it.",
        "That is not the point!",
    ],
    &["Is it hot, or is it I?", "It is hot, and it is also thou."],
    &[
        "How much for the mango?",
        "For thee, four.",
        "And for him?",
        "For him, three. I do not like thee.",
    ],
    &[
        "The elephant has remembered me.",
        "What didst thou do to it?",
        "Nothing! In the year of the flood. A bun.",
    ],
];
const DESERT: &[Talk] = &[
    &[
        "Thou owest me a camel.",
        "I owe thee a SMALL camel.",
        "It has grown.",
    ],
    &[
        "Have some tea.",
        "I have had tea.",
        "That was this morning. This is other tea.",
    ],
    &[
        "Which way is the wind?",
        "Into my eyes.",
        "It was in mine all yesterday. I sent it over.",
    ],
    &[
        "How deep is thy well?",
        "Deep.",
        "How deep?",
        "I dropped my brother's hat in it. He is still listening.",
    ],
];
const ROME: &[Talk] = &[
    &[
        "They are building another arch.",
        "What for?",
        "To go through, on the way to the other arch.",
    ],
    &[
        "Hast thou been to the baths?",
        "Why, dost thou think I should?",
        "I only asked.",
    ],
    &[
        "My cousin is standing for aedile.",
        "What will he do?",
        "Stand, mostly.",
    ],
    &[
        "That road goes to everywhere, they say.",
        "I have a cart in it that goes nowhere.",
    ],
];
const CHINA: &[Talk] = &[
    &[
        "How is the boy's examination?",
        "He has written eight pages.",
        "On what?",
        "On paper. We are waiting to hear about the rest.",
    ],
    &[
        "Have you eaten?",
        "I have eaten.",
        "Eat a little more. You are only being polite.",
    ],
    &[
        "The cricket has stopped singing.",
        "Perhaps it has finished.",
    ],
    &[
        "That is a new teapot.",
        "It is an old teapot.",
        "Then it is a very GOOD teapot.",
    ],
];
const VELA: &[Talk] = &[
    &["Is thy cellar dry?", "It is, on the outside."],
    &[
        "He asked me to marry him.",
        "What didst thou say?",
        "I said, mind the canal. But by then he had stepped back.",
    ],
    &[
        "Who is singing?",
        "My husband.",
        "Is he unhappy?",
        "Not yet.",
    ],
    &["They have painted the bridge.", "What colour?", "Wet."],
    &[
        "I shall never drink again.",
        "It is not yet noon.",
        "Then I shall begin at noon.",
    ],
];
const NORSE: &[Talk] = &[
    &[
        "Cold.",
        "It is.",
        "Colder than yesterday.",
        "Do not chatter so.",
    ],
    &[
        "My brother has come back from the sea.",
        "What did he bring?",
        "A cough, and a spoon.",
    ],
    &[
        "Thou hast salted the fish twice.",
        "Once for thee, and once for me.",
    ],
    &[
        "Hast thou heard the new saga?",
        "Who dies?",
        "Everybody.",
        "Ah. A good one.",
    ],
];
const ERG: &[Talk] = &[
    &["The dune has moved.", "It was tired of the neighbours."],
    &[
        "Walk softly. There is a worm about.",
        "I am walking softly.",
        "Thou art BREATHING like a drum.",
    ],
    &[
        "What does it taste of, the spice?",
        "Of next week.",
        "And the week after?",
        "I could not afford that.",
    ],
];
const NYANZA: &[Talk] = &[
    &[
        "The hippo is in the garden.",
        "Tell it to go.",
        "Thou tell it.",
    ],
    &["Has the lake gone down?", "It has only stepped out."],
    &[
        "Thy goat has eaten my washing.",
        "All of it?",
        "It left the buttons. It is an honest goat.",
    ],
];
const ISLES: &[Talk] = &[
    &["Is it paid?", "It is LISTED."],
    &[
        "There was a sail this morning.",
        "What colour?",
        "I did not like to look.",
    ],
    &[
        "They have put a lamp in the harbour.",
        "Whose?",
        "It does not say. It is only a lamp.",
    ],
    &[
        "Dost thou know the one about the pearl?",
        "The one that stopped the clock?",
        "I always cry at the arithmetic.",
    ],
    &["What is it all FOR, the sea?", "To keep them apart."],
];
const MARCH: &[Talk] = &[
    &["Who won?", "The bear.", "Again?", "It trains."],
    &[
        "I nearly lifted it, this morning.",
        "How nearly?",
        "I had my arms ROUND it.",
    ],
    &[
        "Is that a hill, or a hip?",
        "Do not say hip where it can hear.",
    ],
    &[
        "He says that he is not afraid of anything.",
        "Hast thou told him about the bill?",
    ],
];
const ELVES: &[Talk] = &[
    &[
        "I saw a leaf fall.",
        "This morning?",
        "This century. I have been meaning to tell thee.",
    ],
    &[
        "Is that a new song?",
        "It is the old one. I have found the end.",
    ],
    &[
        "Thou art late.",
        "By how much?",
        "By the oak. It was an acorn when I sat down.",
    ],
    &[
        "The dwarf has asked me what I do all day.",
        "What didst thou say?",
        "I am still thinking about it.",
    ],
];
const DWARVES: &[Talk] = &[
    &[
        "That beam is out of true.",
        "By how much?",
        "By the look of it, a hair.",
        "Take it DOWN.",
    ],
    &[
        "How is the beard?",
        "It has been in the soup.",
        "It suits thee.",
    ],
];

fn talk_of(m: &Map, (x, y): (i32, i32)) -> &'static [Talk] {
    if m.in_elf(x, y) {
        return ELVES;
    }
    if m.in_hold(x, y) {
        return DWARVES;
    }
    match m.realm(x, y) {
        R_NORTH => NORTH,
        R_TROPICS => TROPICS,
        R_DESERT => DESERT,
        R_ROME => ROME,
        R_CHINA => CHINA,
        R_VELA => VELA,
        R_NORSE => NORSE,
        R_ERG => ERG,
        R_NYANZA => NYANZA,
        R_MARCH => MARCH,
        R_ISLES => ISLES,
        _ => ANY,
    }
}
fn mark(s: &str) -> u32 {
    s.bytes().fold(7, |h: u32, b| h.wrapping_mul(31) ^ b as u32)
}
fn own(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

impl Game {
    // -------------------------------------------------------------- talk

    /// In the midst of a word with a neighbour, or of a game.
    pub(super) fn occupied_in_street(&self, id: u32) -> bool {
        (self.streets.chat.as_ref()).is_some_and(|c| c.who.contains(&id)) || self.is_child(id)
            || self.in_doing(id)
    }
    /// Is there a talk going on for others to be quiet for?
    pub(super) fn hush(&self) -> bool {
        self.streets.chat.is_some() || self.doings.on.is_some()
    }
    /// (one thing at a time)
    pub(super) fn streets_busy(&self) -> bool {
        self.streets.chat.is_some()
    }
    /// The two who are talking, for one who looks on (`crow.rs`).
    pub(super) fn chatting(&self) -> Option<[u32; 2]> {
        (self.streets.chat.as_ref()).filter(|c| c.met).map(|c| c.who)
    }
    /// The middle of the children's game, and what it is.
    pub(super) fn playing(&self) -> Option<((i32, i32), Play)> {
        (self.streets.yard.as_ref())
            .filter(|y| !y.home)
            .map(|y| (y.mid, y.game))
    }

    pub(super) fn streets_tick(&mut self, dt: f32) {
        self.chat_tick(dt);
        self.yard_tick(dt);
        self.streets.look -= dt;
        if self.streets.look > 0.0 {
            return;
        }
        self.streets.look = 1.0;
        if self.in_scene() || self.sleep.is_some() || self.pl.ghost || self.studio.bright() {
            return;
        }
        if self.streets.chat.is_none() && self.doings.on.is_none() {
            self.streets.next -= 1.0;
            if self.streets.next <= 0.0 {
                self.streets.next = 9.0 + self.rng.f() * 12.0;
                self.chat_begin();
            }
        }
        if self.streets.yard.is_none() && self.rng.chance(0.25) {
            self.yard_begin(None);
        }
    }

    /// One who may stop for a word: of the town, with nothing to do, and
    /// nobody in particular (those have their own things to say).
    fn idles(&self, i: usize) -> bool {
        let e = &self.ents[i];
        matches!(e.k, EK::Npc(V_FOLK | V_VILLAGER | V_ELF | V_GUARD | V_MONK))
            && e.fl == self.ents[0].fl
            && e.say.t <= 0.0
            && self.at_large(i)
            && self.info(i).is_none_or(|f| f.name.is_empty())
            && !self.frightened(e.id)
            && !self.is_child(e.id)
            && !self.in_doing(e.id)
            && self.win != Win::Ctx(e.id)
    }
    fn chat_begin(&mut self) -> bool {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let near: Vec<usize> = (1..self.ents.len())
            .filter(|&i| self.ents[i].dist(px, py) < HEARD && self.idles(i))
            .collect();
        // the two who are nearest to each other
        let mut best: Option<(f32, usize, usize)> = None;
        for (n, &a) in near.iter().enumerate() {
            for &b in &near[n + 1..] {
                let d = self.ents[a].dist(self.ents[b].x, self.ents[b].y);
                // (the sooner, if they are something to one another: `lives.rs`)
                if d < APART && best.is_none_or(|q| d < q.0 + 5.0) {
                    let d = d - self.drawn_to(a, b);
                    if best.is_none_or(|q| d < q.0) {
                        best = Some((d, a, b));
                    }
                }
            }
        }
        let Some((_, a, b)) = best else { return false };
        let (from, to) = (self.ents[a].tile(), self.ents[b].tile());
        let w = self.walker(a);
        let Some(p) = (self.map).find_path_as(from.0, from.1, to.0, to.1, 1, w) else {
            return false;
        };
        if p.len() > APART as usize + 3 {
            return false;
        }
        let theirs = self.bond_words(a, b).filter(|_| self.rng.chance(0.75));
        let lines = theirs.unwrap_or_else(|| self.words(a, b));
        self.ents[a].path = p;
        self.ents[b].path.truncate(1);
        let who = [self.ents[a].id, self.ents[b].id];
        self.streets.chat = Some(Chat {
            who,
            lines,
            at: 0,
            t: 6.0,
            met: false,
        });
        true
    }
    fn chat_tick(&mut self, dt: f32) {
        let Some(mut c) = self.streets.chat.take() else {
            return;
        };
        let two = c
            .who
            .map(|id| self.find(id).filter(|&i| !self.ents[i].dead));
        let [Some(a), Some(b)] = two else { return };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let broken = c
            .who
            .iter()
            .any(|&id| self.frightened(id) || self.win == Win::Ctx(id))
            || self.ents[b].dist(px, py) > HEARD + 6.0
            || self.in_scene();
        if broken {
            return;
        }
        c.t -= dt;
        let (ax, ay, bx, by) = (
            self.ents[a].x,
            self.ents[a].y,
            self.ents[b].x,
            self.ents[b].y,
        );
        if !c.met {
            if (ax - bx).hypot(ay - by) < 1.7 || (self.ents[a].path.is_empty() && c.t < 5.0) {
                // (he could not get there: another time)
                if (ax - bx).hypot(ay - by) > 2.9 {
                    return;
                }
                c.met = true;
                c.t = 0.3;
                self.ents[a].path.truncate(1);
            } else if c.t <= 0.0 {
                return;
            }
        } else if c.t <= 0.0 {
            let Some(line) = c.lines.get(c.at) else {
                return;
            };
            self.face_to(a, bx, by);
            self.face_to(b, ax, ay);
            let who = [a, b][c.at % 2];
            self.ents[[b, a][c.at % 2]].say.t = 0.0;
            self.ents[who].talk(line, C_SAY);
            c.t = self.ents[who].say.t.min(5.5) - 0.9;
            c.at += 1;
        }
        self.streets.chat = Some(c);
    }

    /// What two of them talk of just now.
    fn words(&mut self, a: usize, b: usize) -> Vec<String> {
        let mut all: Vec<Vec<String>> = vec![];
        let at = self.ents[b].tile();
        // the player, of whom one of them thinks something
        let r = self.regard(a) + self.regard(b);
        if r >= 25 {
            all.push(own(&[
                "That is the one I told thee of.",
                "With the boots?",
                "The very same. Do not stare.",
            ]));
            all.push(own(&[
                "I would not say it to their face...",
                "Say what?",
                "That I am glad they came.",
            ]));
        } else if r <= -25 {
            all.push(own(&[
                "Do not look round.",
                "Why? Who is it?",
                "I said do not LOOK.",
            ]));
        }
        // (of the night just gone: `thieves.rs`)
        all.extend(self.thief_word());
        // what they have done, or might
        let here = self.map.realm(at.0, at.1);
        all.extend(self.word_of(here, Stands::Told));
        all.extend(self.word_of(here, Stands::New));
        // what is dear, what is done about it, what troubles them
        if let Some(t) = self.map.trade_town(at.0, at.1) {
            let e = &self.sim.economy;
            let by = |g: &usize| e.scarcity(t, *g);
            let sold = || (0..economy::GOODS).filter(|&g| economy::deals(t, g));
            if let Some(g) = sold().max_by(|a, b| by(a).total_cmp(&by(b))) {
                let what = GOOD_NAMES[g];
                if by(&g) > 1.5 {
                    all.push(vec![
                        format!("Hast thou seen what they ask for {what}?"),
                        "I have. I put it back.".into(),
                        "I put it back too. It was the SAME one.".into(),
                    ]);
                }
            }
            if let Some(g) = sold().min_by(|a, b| by(a).total_cmp(&by(b))) {
                let what = GOOD_NAMES[g];
                if by(&g) < 0.6 {
                    all.push(vec![
                        format!("They are giving {what} away."),
                        "What is wrong with it?".into(),
                        "There is only too much of it. Like my cousin.".into(),
                    ]);
                }
            }
            if let Some(s) = e.council_said(t) {
                all.push(vec![
                    s.into(),
                    "And who is to pay for that?".into(),
                    "Thou.".into(),
                ]);
            }
            for s in e.polity_said(t) {
                all.push(vec![
                    s,
                    "Not so loud.".into(),
                    "I AM not loud. That is only my voice.".into(),
                ]);
            }
            for x in e.troubles.iter().filter_map(|x| x.said_in(t)).take(2) {
                all.push(vec![
                    x,
                    "It will be worse before it is better.".into(),
                    "Thou sayest that about breakfast.".into(),
                ]);
            }
        }
        all.extend(self.rival_gossip());
        // (what the two thrones are about, and why: `powers.rs`)
        let side = self.rng.range(0, 1) as usize;
        let why = &self.sim.powers.why[side];
        if !why.is_empty() {
            let who = ["the Empress", "the Emperor"][side];
            all.push(vec![
                format!("I heard why {who} did it."),
                "Did what?".into(),
                why.clone(),
                "And who told thee that?".into(),
                "Everybody. Separately.".into(),
            ]);
        }
        let day = crate::sim::Sim::day(self.time);
        let pick = self.rng.next_u32();
        if let Some(s) = self.sim.rumour(day, pick) {
            all.push(vec![
                "Hast thou heard?".into(),
                "No. What?".into(),
                s.to_string(),
            ]);
        }
        match self.weather().0 {
            sky::Weather::Rain => all.push(own(&[
                "It is only a shower.",
                "Thou saidst that on Tuesday.",
                "It is the same shower.",
            ])),
            sky::Weather::Storm => all.push(own(&[
                "We should go in.",
                "In a moment. I want to see whose roof it is.",
            ])),
            sky::Weather::Fog => all.push(own(&[
                "Is that thou?",
                "It is. Is that thou?",
                "I think so.",
            ])),
            sky::Weather::Snow => all.push(own(&["It is snowing.", "I had put it down to age."])),
            sky::Weather::Clear => {}
        }
        if self.blood_moon_day() {
            all.push(own(&[
                "Be in before dark tonight.",
                "Is it the moon?",
                "It is the moon. Bar the door. Bar the cat.",
            ]));
        }
        for (k, _, now) in self.fetes_ahead().into_iter().take(1) {
            let f = &fetes::FETES[k];
            if now && self.map.realm(f.town().0, f.town().1) == here {
                all.push(vec![
                    format!("Art thou going to {}?", f.name),
                    "I went last year.".into(),
                    "And?".into(),
                    "I am going again.".into(),
                ]);
            }
        }
        // and nothing in particular: twice as likely as any of those
        let idle: Vec<Talk> = (talk_of(&self.map, at).iter().chain(ANY))
            .copied()
            .collect();
        for _ in 0..all.len().max(2) {
            all.push(own(self.rng.pick(&idle)));
        }
        // (what was said a moment ago is not said again)
        let old = &self.streets.said;
        let fresh: Vec<Vec<String>> = (all.iter())
            .filter(|l| !old.contains(&mark(&l.concat())))
            .cloned()
            .collect();
        let from = if fresh.is_empty() { all } else { fresh };
        let l = self.rng.pick(&from).clone();
        self.streets.said.push_back(mark(&l.concat()));
        if self.streets.said.len() > 14 {
            self.streets.said.pop_front();
        }
        l
    }
    /// A word of a quest in this part of the world: of one that is over, and
    /// what is said of its end; or of whoever waits for somebody to begin one.
    fn word_of(&mut self, realm: u8, stands: Stands) -> Option<Vec<String>> {
        let v = self.quest_news(realm, stands);
        if v.is_empty() {
            return None;
        }
        let (who, place, end) = self.rng.pick(&v).clone();
        let n = self.rng.range(0, 2);
        Some(match (stands, end) {
            (Stands::Told, Some(end)) => match n {
                0 => vec![
                    format!("Thou knowest {who}?"),
                    "I have heard that it is all over. How did it end?".into(),
                    format!("They call it '{end}'."),
                    "That does not sound like an end to me.".into(),
                ],
                1 => vec![
                    format!("I was by {who}'s, yesterday."),
                    "And is it true, what they say?".into(),
                    format!("'{end}'. Every word."),
                ],
                _ => vec![
                    format!("That is who helped {who}."),
                    "THAT? I thought they would be taller.".into(),
                ],
            },
            _ if n == 0 => vec![
                format!("{} is still asking for somebody.", cap(&who)),
                "Where?".into(),
                format!("{}.", cap(&place)),
                "Somebody ought to go.".into(),
            ],
            _ => vec![
                format!("Hast thou seen {who}?"),
                "Not since yesterday. Why?".into(),
                "There is something the matter there.".into(),
                format!("{}? I would not be surprised.", cap(&place)),
            ],
        })
    }

    // ---------------------------------------------------------- children

    pub fn is_child(&self, id: u32) -> bool {
        (self.streets.yard.as_ref()).is_some_and(|y| y.kids.contains(&id))
    }
    /// A place for a game: open ground in a town, out of doors.
    fn yard_spot(&mut self, near: Option<(i32, i32)>) -> Option<(i32, i32)> {
        let (px, py) = self.ents[0].tile();
        for _ in 0..12 {
            let (x, y) = near.unwrap_or_else(|| {
                let a = self.rng.f() * std::f32::consts::TAU;
                let r = KIDS_AT.0 + self.rng.f() * (KIDS_AT.1 - KIDS_AT.0);
                (px + (a.cos() * r) as i32, py + (a.sin() * r) as i32)
            });
            if !inb(x - YARD, y - YARD) || !inb(x + YARD, y + YARD) {
                continue;
            }
            let m = &self.map;
            let lv = m.level(x, y);
            let open = |x: i32, y: i32| {
                m.passable(x, y)
                    && m.reach[idx(x, y)]
                    && m.guarded(x, y)
                    && m.level(x, y) == lv
                    && m.building_at(x, y).is_none()
            };
            let n = (-YARD + 1..YARD)
                .flat_map(|b| (-YARD + 1..YARD).map(move |a| (x + a, y + b)))
                .filter(|&(x, y)| open(x, y))
                .count();
            // (seven by seven, and nearly all of it clear)
            if n >= 40 && open(x, y) && m.realm(x, y) == m.realm(px, py) {
                return Some((x, y));
            }
        }
        None
    }
    fn yard_begin(&mut self, want: Option<(Play, (i32, i32))>) -> bool {
        let (w, much) = self.weather();
        let foul = !matches!(w, sky::Weather::Clear | sky::Weather::Snow) && much > 0.3;
        let (px, py) = self.ents[0].tile();
        if want.is_none()
            && (self.lamps_lit()
                || foul
                || self.blood_moon()
                || self.ents[0].fl != 0
                || !self.map.guarded(px, py))
        {
            return false;
        }
        let Some(mid) = self.yard_spot(want.map(|w| w.1)) else {
            return false;
        };
        let game = want.map_or_else(
            || {
                *self
                    .rng
                    .pick(&[Play::Tag, Play::Tag, Play::Hoop, Play::Kite])
            },
            |w| w.0,
        );
        let elf = self.map.in_elf(mid.0, mid.1);
        let mut kids = vec![];
        for k in 0..if game == Play::Kite { 2 } else { 3 } {
            let (x, y) = (mid.0 + [0, 2, -2][k], mid.1 + [0, 1, 1][k]);
            let Some((x, y)) = self.map.nearest_open(x, y, 2) else {
                continue;
            };
            let id = self.nid();
            let v = if elf { V_ELF } else { V_FOLK };
            let name = ["a girl", "a boy", "a small boy"][k];
            let mut e = Ent::new(id, EK::Npc(v), name.into(), x, y, 500);
            // (three of them, whoever they are: three pictures to be made)
            e.look = [2, 5, 9][k];
            e.size = [63, 67, 56][k];
            e.dress = [
                [0xa83c50ff, 0x7c4824ff],
                [0x3c6c94ff, 0xc89850ff],
                [0x688c3cff, 0x3c2818ff],
            ][k];
            self.ents.push(e);
            kids.push(id);
        }
        let Some(&it) = kids.first() else {
            return false;
        };
        self.streets.yard = Some(Yard {
            kids,
            game,
            mid,
            it,
            safe: 2.0,
            think: 0.0,
            corner: 0,
            joined: false,
            home: false,
        });
        true
    }
    fn yard_end(&mut self) {
        if let Some(y) = self.streets.yard.take() {
            if matches!(self.win, Win::Ctx(id) if y.kids.contains(&id)) {
                self.win = Win::None;
                self.touch_ui();
            }
            self.despawn(&y.kids);
        }
    }
    fn yard_tick(&mut self, dt: f32) {
        let Some(mut y) = self.streets.yard.take() else {
            return;
        };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let far = (px - y.mid.0 as f32).hypot(py - y.mid.1 as f32);
        y.safe -= dt;
        y.think -= dt;
        let over = far > KIDS_GONE || self.ents[0].fl != 0;
        if over || (y.home && (y.think < -8.0 || far > 14.0)) {
            self.streets.yard = Some(y);
            self.yard_end();
            return;
        }
        if y.think > 0.0 || y.home || self.in_scene() {
            self.streets.yard = Some(y);
            return;
        }
        // (called in: they go, one way and another, and are not there)
        if self.lamps_lit() {
            y.home = true;
            for (k, &id) in y.kids.iter().enumerate() {
                let Some(i) = self.find(id) else { continue };
                if k == 0 {
                    self.ents[i].talk("We have to go in!", C_KID);
                }
                let (dx, dy) = DIRS[(k * 3 + 1) % 8];
                self.kid_to(i, (y.mid.0 + dx * 9, y.mid.1 + dy * 9), 14);
            }
            self.streets.yard = Some(y);
            return;
        }
        y.think = 0.45;
        let kids: Vec<usize> = (y.kids.iter()).filter_map(|&id| self.find(id)).collect();
        let calm =
            |g: &Game, i: usize| !g.frightened(g.ents[i].id) && g.win != Win::Ctx(g.ents[i].id);
        match y.game {
            Play::Tag => {
                if far > 11.0 && y.joined {
                    y.joined = false;
                    if y.it == self.ents[0].id {
                        y.it = y.kids[0];
                    }
                }
                let me = self.ents[0].id;
                let mut all = kids.clone();
                if y.joined {
                    all.push(0);
                }
                let Some(it) = self.find(y.it).or(kids.first().copied()) else {
                    self.streets.yard = Some(y);
                    return;
                };
                let (ix, iy) = (self.ents[it].x, self.ents[it].y);
                let near = (all.iter().copied()).filter(|&i| i != it).min_by(|&a, &b| {
                    let d = |i: usize| self.ents[i].dist(ix, iy);
                    d(a).total_cmp(&d(b))
                });
                if let Some(n) = near {
                    if y.safe <= 0.0 && self.ents[n].dist(ix, iy) < 1.6 {
                        // caught!
                        y.it = self.ents[n].id;
                        y.safe = 1.8;
                        let says = if n == 0 {
                            "THOU art it! Thou art it!"
                        } else {
                            ["Thou art it!", "Got thee!", "It! It! It!"]
                                [self.rng.range(0, 2) as usize]
                        };
                        if it == 0 {
                            let cry = *self
                                .rng
                                .pick(&["Not fair! Thy legs are longer!", "I was not READY!"]);
                            self.ents[n].talk(cry, C_KID);
                        } else if n == 0 || self.rng.chance(0.4) {
                            self.ents[it].talk(says, C_KID);
                        }
                        self.sfx_at(sfx::S_GAIN, n);
                    } else if it != 0 && calm(self, it) {
                        let to = self.ents[n].tile();
                        self.kid_to(it, to, 14);
                        // (no way to him: then let him do the running)
                        if self.ents[it].path.is_empty() && y.safe < -3.0 && n != 0 {
                            y.it = self.ents[n].id;
                            y.safe = 1.0;
                        }
                    }
                }
                for &i in &kids {
                    if self.ents[i].id == y.it || !calm(self, i) {
                        continue;
                    }
                    let d = self.ents[i].dist(ix, iy);
                    if d > 4.5 && y.it != me {
                        continue;
                    }
                    // off, to wherever in the yard is farthest from him
                    let mut best = (0.0, y.mid);
                    for (k, (dx, dy)) in DIRS.into_iter().enumerate() {
                        let p = (y.mid.0 + dx * (YARD - 1), y.mid.1 + dy * (YARD - 1));
                        let f = (p.0 as f32 - ix).hypot(p.1 as f32 - iy)
                            - 0.3 * self.ents[i].dist(p.0 as f32, p.1 as f32)
                            + ((k as u32 * 7 + self.ents[i].id) % 5) as f32 * 0.2;
                        if f > best.0 && self.map.passable(p.0, p.1) {
                            best = (f, p);
                        }
                    }
                    if self.ents[i].path.len() < 2 {
                        self.kid_to(i, best.1, 12);
                    }
                }
            }
            Play::Hoop => {
                // round and round; and the others after it
                let r = YARD - 1;
                let post = |k: usize| {
                    let (a, b) = [(-r, -r), (r, -r), (r, r), (-r, r)][k % 4];
                    (y.mid.0 + a, y.mid.1 + b)
                };
                if let Some(&i) = kids.first().filter(|&&i| calm(self, i)) {
                    if self.ents[i].path.len() < 2 {
                        y.corner += 1;
                        let to = post(y.corner);
                        self.kid_to(i, to, 14);
                        if self.rng.chance(0.2) {
                            self.ents[i].talk("Mind! MIND!", C_KID);
                        }
                    }
                    let to = self.ents[i].tile();
                    for &k in &kids[1..] {
                        let d = self.ents[k].dist(to.0 as f32, to.1 as f32);
                        if d > 2.2 && calm(self, k) {
                            self.kid_to(k, to, 12);
                            if self.rng.chance(0.05) {
                                self.ents[k].talk("It is MY turn!", C_KID);
                            }
                        }
                    }
                }
            }
            Play::Kite => {
                if let Some(&i) = kids.first().filter(|&&i| calm(self, i)) {
                    if self.ents[i].path.is_empty() && self.rng.chance(0.12) {
                        let (a, b) = (self.rng.range(-2, 2), self.rng.range(-2, 2));
                        self.kid_to(i, (y.mid.0 + a, y.mid.1 + b), 6);
                        self.ents[i].running = false;
                    }
                }
                if let Some(&k) = kids.get(1) {
                    if self.ents[k].say.t <= 0.0 && self.rng.chance(0.03) {
                        let cry = *self.rng.pick(&[
                            "Higher!",
                            "Let ME!",
                            "It can see the sea from there!",
                            "Do not let GO!",
                        ]);
                        self.ents[k].talk(cry, C_KID);
                    }
                }
            }
        }
        self.streets.yard = Some(y);
    }
    fn kid_to(&mut self, i: usize, (x, y): (i32, i32), most: usize) {
        let (a, b) = self.ents[i].tile();
        let w = self.walker(i);
        if let Some(p) = self.map.find_path_as(a, b, x, y, 1, w) {
            if p.len() <= most {
                self.ents[i].path = p;
                self.ents[i].running = true;
            }
        }
    }
    /// What one of them says when spoken to.
    pub(super) fn child_says(&mut self, id: u32) -> Option<&'static str> {
        let y = self
            .streets
            .yard
            .as_ref()
            .filter(|y| y.kids.contains(&id))?;
        let v: &[&'static str] = match y.game {
            Play::Tag => &[
                "Thou canst play too, if thou art not too OLD.",
                "He was OUT! He was!",
                "I am the fastest. Ask anybody but her.",
            ],
            Play::Hoop => &[
                "It goes by itself. One only runs.",
                "It was a barrel, before.",
                "It has been in the well twice.",
            ],
            Play::Kite => &[
                "I made it. My uncle held the glue.",
                "It wants to go home. Look at it pull.",
                "If one lets go, one has to MOVE HOUSE.",
            ],
        };
        let n = self.rng.range(0, v.len() as i32 - 1) as usize;
        Some(v[n])
    }
    pub(crate) fn child_asks(&self, id: u32) -> Option<Vec<(String, String)>> {
        let y = self
            .streets
            .yard
            .as_ref()
            .filter(|y| y.kids.contains(&id))?;
        let may = y.game == Play::Tag && !self.pl.riding && self.pl.driving.is_none();
        Some(if may && !y.joined {
            vec![("May I play?".into(), format!("street:join:{id}"))]
        } else if may {
            vec![("I have to go".into(), format!("street:leave:{id}"))]
        } else {
            vec![]
        })
    }
    pub(crate) fn street_cmd(&mut self, what: &str, id: u32) {
        let asked = format!("street:{what}:{id}");
        if !(self.child_asks(id)).is_some_and(|a| a.iter().any(|a| a.1 == asked)) {
            return;
        }
        let (me, i) = (self.ents[0].id, self.find(id));
        let Some(y) = &mut self.streets.yard else {
            return;
        };
        y.joined = what == "join";
        y.safe = 2.0;
        if y.joined {
            y.it = me;
        } else if y.it == me {
            y.it = y.kids[0];
        }
        let says = if y.joined {
            "Then THOU art it! RUN!"
        } else {
            "They always have to go."
        };
        if let Some(i) = i {
            self.ents[i].talk(says, C_KID);
        }
        self.win = Win::None;
        self.touch_ui();
    }
    /// What one of them has in hand, for the picture: the hoop, or the kite
    /// of this land.
    pub fn plaything(&self, id: u32) -> Option<(Play, u8)> {
        let y = self.streets.yard.as_ref()?;
        let holds = y.kids.first() == Some(&id) && y.game != Play::Tag && !y.home;
        holds.then(|| {
            let (a, b) = y.mid;
            let kind = if self.map.in_elf(a, b) {
                3
            } else {
                match self.map.realm(a, b) {
                    R_CHINA => 1,
                    R_TROPICS | R_NYANZA | R_VELA => 2,
                    _ => 0,
                }
            };
            (y.game, kind)
        })
    }

    pub(super) fn streets_console(&mut self, a: &[&str]) -> String {
        let game = match a.first() {
            Some(&"tag") => Play::Tag,
            Some(&"hoop") => Play::Hoop,
            Some(&"kite") => Play::Kite,
            _ => {
                self.streets.chat = None;
                return if self.chat_begin() {
                    let c = self.streets.chat.as_ref().unwrap();
                    format!("two of them:\n{}", c.lines.join("\n"))
                } else {
                    "! there are not two people near by with nothing to do".into()
                };
            }
        };
        self.yard_end();
        let (px, py) = self.ents[0].tile();
        for r in 0..9 {
            for (dx, dy) in DIRS {
                if self.yard_begin(Some((game, (px + dx * r, py + dy * r)))) {
                    return "there they are".into();
                }
            }
        }
        "! there is no room for it here (in a town, in the open)".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rowan", false, 0, "warrior", [0, 0, 0]);
        g.time = 0.15 * crate::sim::DAY;
        g.force_weather = Some(sky::Weather::Clear);
        g
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs / 0.05) as usize {
            g.ents[0].hp = g.ents[0].mhp;
            g.update(0.05);
        }
    }

    #[test]
    fn two_stop_for_a_word_and_go_their_ways() {
        let mut g = game();
        let mut heard = 0;
        for k in 0..24 {
            run(&mut g, 2.0);
            g.streets.chat = None;
            if !g.chat_begin() {
                // (nobody about here: where somebody else is, then)
                let folk: Vec<(i32, i32)> = (g.ents.iter())
                    .filter(|e| matches!(e.k, EK::Npc(V_FOLK)) && e.fl == 0)
                    .map(|e| e.tile())
                    .filter(|t| g.map.guarded(t.0, t.1) && t.1 < 200)
                    .collect();
                let t = folk[k * 7 % folk.len()];
                g.dev_tp(t.0, t.1 + 1);
                continue;
            }
            let c = g.streets.chat.as_ref().unwrap();
            let (who, n) = (c.who, c.lines.len());
            assert!((2..=4).contains(&n));
            let mut most = 0;
            for _ in 0..800 {
                g.update(0.05);
                let Some(c) = &g.streets.chat else { break };
                if c.met {
                    // (one at a time)
                    let i = who.map(|id| g.find(id).unwrap());
                    assert!(i.iter().filter(|&&i| g.ents[i].say.t > 0.0).count() <= 1);
                }
                most = most.max(c.at);
            }
            assert!(!g.occupied_in_street(who[0]) || g.streets.chat.is_some());
            heard += (most == n) as i32;
        }
        assert!(heard >= 3, "{heard} talks came to an end");
    }

    #[test]
    fn they_talk_of_what_the_player_has_done() {
        assert_eq!(
            studio::hand_plan(include_str!("../../web/studio/plan.txt"), false),
            ""
        );
        let mut g = game();
        studio::hand_plan("", false);
        run(&mut g, 0.3);
        let told = |g: &mut Game| g.word_of(R_NORTH, Stands::Told);
        assert!(told(&mut g).is_none());
        let new = g.word_of(R_NORTH, Stands::New).unwrap();
        assert!(new.len() == 4, "{new:?}");
        g.console("quest end it has sat down chain");
        run(&mut g, 0.3);
        let all: Vec<String> = (0..30).filter_map(|_| told(&mut g)).flatten().collect();
        assert!(all.iter().any(|l| l.contains("Reeve Stott")));
        assert!(all.iter().any(|l| l.contains("On the chain")), "{all:?}");
        assert!(g.word_of(R_CHINA, Stands::Told).is_none());
    }

    #[test]
    fn children_play_by_day_and_are_called_in() {
        for what in ["tag", "hoop", "kite"] {
            let mut g = game();
            let r = g.console(&format!("streets {what}"));
            assert!(r.contains("there they are"), "{what}: {r}");
            let ids = g.streets.yard.as_ref().unwrap().kids.clone();
            let at = |g: &Game| {
                (ids.iter())
                    .map(|&id| g.ents[g.find(id).unwrap()].tile())
                    .collect::<Vec<_>>()
            };
            let (was, mut its) = (at(&g), std::collections::BTreeSet::new());
            let mut moved = false;
            for _ in 0..40 {
                run(&mut g, 0.5);
                moved |= at(&g) != was;
                its.insert(g.streets.yard.as_ref().unwrap().it);
            }
            assert!(moved, "{what}");
            let mid = g.streets.yard.as_ref().unwrap().mid;
            for (x, y) in at(&g) {
                assert!(
                    (x - mid.0).abs().max((y - mid.1).abs()) <= 8,
                    "{what}: strayed"
                );
            }
            assert_eq!(its.len() > 1, what == "tag");
            assert_eq!(g.plaything(ids[0]).is_some(), what != "tag");
            // (nobody buys them a drink, nor asks them to fight)
            let i = g.find(ids[0]).unwrap();
            assert!(!g.heart_asks(i).iter().any(|a| a.1.contains("drink")));
            // at dusk they go
            g.time = 0.62 * crate::sim::DAY;
            run(&mut g, 12.0);
            assert!(ids.iter().all(|&id| g.find(id).is_none()), "{what}");
        }
    }

    /// Nobody is left standing with the game undecided.
    #[test]
    fn the_tag_does_not_come_to_a_stand() {
        for (x, y) in [(100, 78), (88, 78), (96, 84)] {
            let mut g = game();
            (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
            assert!(!g.streets_console(&["tag"]).starts_with('!'));
            let mut had = g.streets.yard.as_ref().unwrap().it;
            let mut since = 0;
            for _ in 0..60 {
                run(&mut g, 1.0);
                let now = g.streets.yard.as_ref().expect("still at it").it;
                since = if now == had { since + 1 } else { 0 };
                had = now;
                assert!(since < 25, "{x} {y}: the same one for {since} s");
            }
        }
    }

    #[test]
    fn nothing_harms_a_child() {
        let mut g = game();
        (g.ents[0].x, g.ents[0].y) = (88.0, 78.0);
        assert!(!g.streets_console(&["tag"]).starts_with('!'));
        for id in g.streets.yard.as_ref().unwrap().kids.clone() {
            let i = g.find(id).unwrap();
            let was = g.ents[i].hp;
            g.damage(i, 9999, true);
            g.knock_down(i, 2.0);
            g.poison(i, 3);
            assert!(!g.ents[i].dead && g.ents[i].hp == was);
            assert!(g.ents[i].down_t <= 0.0 && g.ents[i].combat.poison == 0);
        }
    }

    #[test]
    fn one_may_join_in_the_tag() {
        let mut g = game();
        g.console("streets tag");
        let y = g.streets.yard.as_ref().unwrap();
        let (kids, mid, me) = (y.kids.clone(), y.mid, g.ents[0].id);
        (g.ents[0].x, g.ents[0].y) = (mid.0 as f32, mid.1 as f32);
        assert!(g.child_asks(kids[0]).unwrap()[0].1.contains("join"));
        g.street_cmd("join", kids[0]);
        assert_eq!(g.streets.yard.as_ref().unwrap().it, me);
        run(&mut g, 3.0);
        // one of them is caught, and does the catching
        let i = g.find(kids[1]).unwrap();
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x + 0.3, g.ents[i].y);
        g.ents[0].path.clear();
        run(&mut g, 0.6);
        assert_ne!(g.streets.yard.as_ref().unwrap().it, me);
        let mut caught = false;
        for _ in 0..60 {
            run(&mut g, 0.5);
            caught |= g.streets.yard.as_ref().unwrap().it == me;
        }
        assert!(caught, "nobody came after the player");
        // who goes away is out of it
        g.console("tp 120 100");
        run(&mut g, 1.0);
        assert!(g.streets.yard.is_none());
    }
}
