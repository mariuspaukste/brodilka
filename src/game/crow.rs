//! **The crow**: a way to look on. The player's body lies down where it is, and
//! what they see is what a crow sees, over any town there is.
//!
//! Left to itself the crow goes where something is going on (`sights`): a doing
//! in the street (`doings.rs`), a wedding, two who are talking, children at play,
//! a cart that has come out, or merely somebody, about whom it is told what they
//! are at and what there is to know of them. It stays till that is over, and
//! goes on to something it has not just seen. Tap somebody and it keeps to them,
//! into the inn and home to bed; drag, and it goes where it is dragged.
//! *Elsewhere* takes it to a town that there is news of; and the hours can be
//! let fly, to see what becomes of it all.
//!
//! The one who looks on is still where everything else goes by (who is near,
//! what is seen): their place in the world is the crow's (`Crow::back` is where
//! the body is). They cannot be seen, struck, met or robbed meanwhile, and no
//! quest goes on. What is saved is where the body is.
use super::rounds::Whereabouts;
use super::streets::Play;
use super::*;
use crate::economy::council::MOVES;
use crate::economy::polity::HOUSES;
use crate::economy::{name, there, GRAIN, TOWNS};
use crate::world::hash;
use std::collections::VecDeque;

/// how much faster the hours go when they are let fly
const FLY: f32 = 10.0;
/// how far from where it is the crow looks for something
const EYES: f32 = 26.0;
/// how long it stays by somebody, seconds
const STAY: (f32, f32) = (9.0, 6.0);
/// a way longer than this is not flown but simply over (tiles)
const LEAP: f32 = 30.0;
/// how many sights it remembers, and towns
const SEEN: usize = 14;
const TOURED: usize = 6;
/// how long a piece of news is shown
const TELL: f32 = 9.0;

#[derive(Clone, Debug, PartialEq)]
enum On {
    Soul(u32),
    Spot(i32, i32),
    /// what there is in the street now (`doings.rs`)
    Doing,
    /// the island that walks (`hill.rs`)
    Hill,
}
#[derive(Clone)]
struct Sight {
    worth: f32,
    key: u32,
    on: On,
    title: String,
    now: String,
}

pub struct Crow {
    /// where the body lies, and whether it was hiding
    pub back: (f32, f32, u8),
    hid: bool,
    on: On,
    key: u32,
    /// it goes where it likes
    pub led: bool,
    /// the hours fly
    pub fast: bool,
    pub title: String,
    pub now: String,
    pub know: String,
    dwell: f32,
    think: f32,
    /// how long it has been on the wing; None: it is there
    wing: Option<f32>,
    seen: VecDeque<u32>,
    toured: VecDeque<usize>,
    /// the finger on the glass, and where it was
    drag: Option<(f32, f32)>,
    /// what is told meanwhile, up to which line, and for how long
    told: u32,
    news: String,
    news_t: f32,
}

/// What there is to know of somebody of whom nobody has asked. It is always the
/// same about the same person.
const KNOWN: [&str; 40] = [
    "Has never seen the sea, and does not believe in it.",
    "Counts the stairs. There are nine. One day there were ten.",
    "Was left at the altar once. Kept the cake.",
    "Is saving up for a bell. Has not said what for.",
    "Can whistle two notes at once, and has been asked not to.",
    "Buries a coin under the step each winter, and has forgotten which step.",
    "Tells everybody the same secret, one at a time.",
    "Is afraid of geese, with reason.",
    "Has a brother in another town, and says that he is dead. He is only dull.",
    "Won a pig, once. Still speaks of it. So, it is said, does the pig.",
    "Talks to the well. Lowers the voice when somebody comes.",
    "Sleeps with one shoe on, since the fire.",
    "Knows who took the candlesticks. Has bought new curtains lately.",
    "Has written half a song. It is the second half.",
    "Leaves a light in the window for somebody who is not coming.",
    "Has the only umbrella in town, and will not say what it is.",
    "Was a soldier for eleven days. It has been enough to talk about since.",
    "Bakes when it cannot be borne. There is a good deal of bread.",
    "Believes that the moon follows them home. It does.",
    "Has not been out of town since the year of the flood.",
    "Is owed an apology by a man who has been dead for six years.",
    "Reads the same page every night. It is a good page.",
    "Has a wooden tooth, and thinks that nobody knows.",
    "Laughs at funerals. It is a kind of cough.",
    "Learned to swim at fifty, by accident.",
    "Keeps a list of those who did not say good morning.",
    "Once found a purse, and gave it back; and has regretted it on Fridays.",
    "Is thinking of a word. Has been since Sunday.",
    "Could have been a priest. It was the hat.",
    "Puts out crumbs for a crow, and has named it.",
    "Is older than the inn, and says that the beer was better before there was one.",
    "Dreams of a staircase that goes down, and has begun to count that too.",
    "Never says the name of the North wind out of doors.",
    "Has a good hand at dice, and a bad one at stopping.",
    "Is learning to read, in secret, from a barrel.",
    "Mends what is not broken, so as to have a reason to call.",
    "Carries a stone from the old house in the left pocket.",
    "Has been about to leave for the coast for thirty years.",
    "Knows all the graves by their first names.",
    "Has forgiven everybody but the miller.",
];
/// What they dream of, who are asleep.
const DREAMS: [&str; 10] = [
    "Dreams of a door in a field.",
    "Dreams of soup.",
    "Dreams that the bell is ringing, and that it is for somebody else.",
    "Dreams of the sea, which is green, and has a staircase.",
    "Dreams nothing, and works hard at it.",
    "Dreams of being late.",
    "Dreams of somebody who used to live here.",
    "Dreams that all the hens can talk, and that they are kind.",
    "Dreams of winning the argument.",
    "Dreams of a crow at the window.",
];

impl Game {
    /// Does the crow fly? (The player's body is not where they look on from.)
    pub fn crow_on(&self) -> bool {
        self.crow.is_some()
    }
    /// How fast the hours go.
    pub(super) fn crow_pace(&self) -> f32 {
        if self.crow.as_ref().is_some_and(|c| c.fast) {
            FLY
        } else {
            1.0
        }
    }
    /// Is there anything against it just now?
    fn crow_may(&self) -> Result<(), &'static str> {
        if self.pl.ghost {
            Err("Thou art out of thy body as it is.")
        } else if self.in_scene() || self.sleep.is_some() || self.studio.on || self.race.heat.is_some() {
            Err("Not now.")
        } else if self.pl.sailing || self.pl.driving.is_some() || self.pl.climb.is_some() {
            Err("One lies down for it, and there is nowhere to lie down here.")
        } else if self.foes_near() || self.beside.foe.is_some() {
            Err("Not with somebody at thy throat.")
        } else {
            Ok(())
        }
    }
    /// `crow:up`, `crow:to:<town>`, `crow:next`, `crow:else`, `crow:fast`,
    /// `crow:down`.
    pub(crate) fn crow_cmd(&mut self, what: &str, n: usize) {
        match what {
            "up" | "to" => {
                let t = if what == "to" {
                    (n < TOWNS && there(n)).then_some(n)
                } else {
                    self.trade_town().or_else(|| self.nearest_town())
                };
                let Some(t) = t else {
                    self.msg("There is no town here to look at.", C_SYS);
                    return;
                };
                if self.crow.is_none() {
                    if let Err(why) = self.crow_may() {
                        self.msg(why, C_WARN);
                        return;
                    }
                    self.crow_up();
                }
                self.crow_over(t);
            }
            _ if self.crow.is_none() => return,
            "next" => {
                if let Some(c) = &mut self.crow {
                    c.led = true;
                    c.dwell = 0.0;
                    c.think = 0.0;
                }
                // (whatever it is that they are at, it has seen that now)
                self.crow_look(true);
            }
            "else" => {
                if let Some(t) = self.town_of_note() {
                    self.crow_over(t);
                }
            }
            "fast" => {
                if let Some(c) = &mut self.crow {
                    c.fast = !c.fast;
                }
            }
            "down" => self.crow_down(),
            _ => return,
        }
        self.touch_ui();
    }
    fn crow_up(&mut self) {
        self.cancel_activity();
        self.win = Win::None;
        self.ptr_down = false;
        self.steering = false;
        self.keys = 0;
        self.pl.targeting = -1;
        self.pl.tool_target = None;
        self.pl.war = false;
        self.pl.chase = false;
        self.pl.pending = Pending::None;
        self.dest = None;
        let p = &mut self.ents[0];
        p.path.clear();
        p.combat.target = 0;
        p.say.t = 0.0;
        let back = (p.x.round(), p.y.round(), p.fl);
        self.crow = Some(Crow {
            back,
            hid: std::mem::replace(&mut self.pl.hidden, true),
            on: On::Spot(back.0 as i32, back.1 as i32),
            key: 0,
            led: true,
            fast: false,
            title: String::new(),
            now: String::new(),
            know: String::new(),
            dwell: 0.0,
            think: 0.0,
            wing: None,
            seen: VecDeque::new(),
            toured: VecDeque::new(),
            drag: None,
            told: self.journal.iter().last().map_or(0, |j| j.0),
            news: String::new(),
            news_t: 0.0,
        });
        self.doing_stop();
        self.sfx_me(sfx::S_WIND);
    }
    /// Back into the body.
    pub(crate) fn crow_down(&mut self) {
        let Some(c) = self.crow.take() else { return };
        self.pl.hidden = c.hid;
        let p = &mut self.ents[0];
        (p.x, p.y, p.fl) = c.back;
        p.path.clear();
        self.crow_leapt();
        self.doing_stop();
        self.touch_ui();
    }
    /// The one who looks on is somewhere else at once: it is dark for a moment.
    fn crow_leapt(&mut self) {
        self.snap_camera();
        self.scene_shade = 1.0;
        let (x, y) = self.ents[0].tile();
        if self.map.realm(x, y) != self.mini_realm {
            self.build_minimap();
            self.mini_ver += 1;
        }
        self.isle_seen = None;
    }
    /// Over town `t`.
    fn crow_over(&mut self, t: usize) {
        let (x, y) = self.map.city_mid(t);
        let (x, y) = self.map.nearest_open(x, y, 9).unwrap_or((x, y));
        let p = &mut self.ents[0];
        (p.x, p.y, p.fl) = (x as f32, y as f32, 0);
        self.doing_stop();
        self.crow_leapt();
        let news = self.town_news(t);
        let line = self.sim.date_str(self.sim.economy.day);
        if let Some(c) = &mut self.crow {
            c.on = On::Spot(x, y);
            c.key = 0;
            c.led = true;
            c.title = cap(&name(t));
            c.now = cap(&news.1);
            c.know = line;
            c.dwell = 7.0;
            c.wing = None;
            c.toured.push_back(t);
            if c.toured.len() > TOURED {
                c.toured.pop_front();
            }
        }
        // (the town is dressed for how it stands before anybody sees it)
        self.halls_dress();
        self.lives_look();
        self.touch_ui();
    }
    /// How much there is to be seen in town `t`, and what it is.
    fn town_news(&self, t: usize) -> (f32, String) {
        let e = &self.sim.economy;
        let mut v: Vec<(f32, String)> = vec![];
        if let Some(w) = e.war_of(t) {
            v.push((5.0, format!("it is at war with {}", name(w.foe(t)))));
        }
        let ill = e.ill(t);
        if ill > 0.0 {
            let s = if ill > 0.2 { "the fever is in every other house" } else { "there is a fever in it" };
            v.push((4.0 + 4.0 * ill, s.into()));
        }
        if self.fete_in(t) {
            v.push((4.5, "it is keeping a feast today".into()));
        }
        if e.towns[t].short[GRAIN] > 0.05 || e.bread_days(t) < 3.0 {
            v.push((3.5, "there is hardly any bread left".into()));
        }
        if let Some(x) = e.troubles.iter().find(|x| x.key.1 == t) {
            v.push((3.0, first_low(&x.told(x.kind().name))));
        }
        if self.wedding_in(t) {
            v.push((3.2, "there is to be a wedding".into()));
        }
        if e.wealth(t) < 0.12 {
            v.push((2.4, "it owes more than it has, and shops are shut".into()));
        }
        // (what has been told of it these days: `economy/polity.rs`)
        if let Some(n) = e.polity.notes[t].last().filter(|n| e.day - n.day <= 3) {
            v.push((2.2, e.note_line(t, n)));
        }
        let hall = &e.polity.halls[t];
        let on = e.council(t);
        v.push((1.0 + 0.6 * (on != 0) as i32 as f32, format!("{} {} there, and the council {}", HOUSES[hall.rules].name, if hall.rules == 0 { "rules" } else { "rule" }, MOVES[on].name)));
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let all = v[0].0 + 0.3 * v.get(1).map_or(0.0, |x| x.0);
        (all, v.swap_remove(0).1)
    }
    /// Where the crow goes, if it is to go elsewhere.
    fn town_of_note(&mut self) -> Option<usize> {
        let here = self.trade_town();
        let mut v: Vec<(f32, usize)> = (0..TOWNS)
            .filter(|&t| there(t) && Some(t) != here)
            .filter(|t| !self.crow.as_ref().is_some_and(|c| c.toured.contains(t)))
            .map(|t| (self.town_news(t).0, t))
            .collect();
        for x in v.iter_mut() {
            x.0 += self.rng.f() * 2.0;
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.first().map(|x| x.1)
    }

    // ------------------------------------------------------ what it sees

    /// What one is at just now, as one sees it who looks on.
    pub(super) fn soul_doing(&self, i: usize) -> String {
        let e = &self.ents[i];
        let n = |v: &[&'static str]| {
            v[(hash(e.id as i32, self.clock as i32 / 60, 0xc0a1) * v.len() as f32) as usize % v.len()]
        };
        match self.whereabouts(i) {
            Whereabouts::Abed => return "Is asleep.".into(),
            Whereabouts::Table => return n(&["At the inn, over a bowl of something.", "At the inn. It is the third one, or the fourth.", "At the inn, listening to somebody."]).into(),
            Whereabouts::ToTable => return "On the way to the inn.".into(),
            Whereabouts::ToBed => return "On the way home.".into(),
            Whereabouts::About => {}
        }
        if let Some(who) = self.chatting().filter(|w| w.contains(&e.id)) {
            let o = if who[0] == e.id { who[1] } else { who[0] };
            if let Some(j) = self.find(o) {
                return format!("Has stopped for a word with {}.", self.ents[j].name);
            }
        }
        if e.march != 0 {
            return "On the road, and not there yet.".into();
        }
        let EK::Npc(v) = e.k else {
            return "Going about its business.".into();
        };
        match v {
            V_GUARD => n(&["On watch. Nothing has happened. It has been happening all day.", "On watch, and thinking of supper.", "Looks at everybody twice."]),
            V_SMITH => n(&["At the anvil.", "Waits for the iron. It is not a thing to hurry."]),
            V_HEALER => n(&["Rolls bandages.", "Looks into a cup, and does not like it."]),
            V_BANKER => n(&["Counts it.", "Counts it again."]),
            V_MAGE => n(&["Is looking for a word in a book, and has found three others.", "Has burnt a sleeve."]),
            V_PROV | V_STALL => n(&["Minds the shop.", "Moves the good apples to the front."]),
            V_BARKEEP => n(&["Wipes a cup with a cloth. The cloth is the dirtier.", "Knows what everybody will have."]),
            V_MONK => n(&["Is praying, or has sat down.", "Sweeps a step that has been swept."]),
            _ => n(&["Is about in the street.", "Has come out for some air, and to see who else has.", "Looks at the sky, and says so to nobody.", "Is going somewhere, and has forgotten why.", "Carries something from one place to the other."]),
        }
        .into()
    }
    /// And what there is to know of them.
    pub(super) fn soul_known(&self, i: usize) -> String {
        let e = &self.ents[i];
        let r = |k: i32, n: usize| (hash(e.id as i32, k, 0xc0a7) * n as f32) as usize % n;
        if self.whereabouts(i) == Whereabouts::Abed {
            return DREAMS[r(self.sim.economy.day as i32, DREAMS.len())].into();
        }
        if !matches!(e.k, EK::Npc(_)) {
            return String::new();
        }
        if let Some(s) = self.heart_told(i) {
            return s;
        }
        // (what weighs on all of them weighs on some of them)
        let eco = &self.sim.economy;
        if let Some(t) = self.map.trade_town(e.home.0, e.home.1).filter(|_| r(3, 2) == 0) {
            if eco.towns[t].short[GRAIN] > 0.05 {
                return "Has bread for tomorrow, and has told nobody.".into();
            }
            if eco.ill(t) > 0.0 {
                return "Has begun to cough, and says that it is the dust.".into();
            }
            if let Some(w) = eco.war_of(t) {
                return format!("Has a sister in {}. One does not say so now.", name(w.foe(t)));
            }
        }
        let k = (hash(e.home.0, e.home.1, e.name.len() as u32 ^ 0xc0b3) * KNOWN.len() as f32) as usize;
        KNOWN[k % KNOWN.len()].into()
    }

    /// Everything that there is to look at near the crow.
    fn sights(&self) -> Vec<Sight> {
        let mut v: Vec<Sight> = vec![];
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        if let Some(d) = &self.doings.on {
            v.push(Sight {
                worth: 80.0,
                key: 0x4000_0000 + self.doings.count,
                on: On::Doing,
                title: d.title.clone(),
                now: d.now.clone(),
            });
        }
        if let Some(w) = (self.hill.on.as_ref()).filter(|w| (w.x - px).hypot(w.y - py) < EYES * 2.0) {
            v.push(Sight {
                worth: 130.0,
                key: 0x5000_0005,
                on: On::Hill,
                title: "The island of Grumholm".into(),
                now: match w.way {
                    super::hill::Way::Sit => "It has sat down, and is listening for another bell.",
                    _ if w.lulled() => "It is going home on the tips of its feet. Somebody has played to it.",
                    _ => "It has got up, and is going to see who is ringing. It does not look where it treads.",
                }
                .into(),
            });
        }
        if let Some((_, called, (x, y))) = self.wedding_mark() {
            v.push(Sight {
                worth: 90.0,
                key: 0x5000_0001,
                on: On::Spot(x as i32, y as i32),
                title: called,
                now: "They are standing up in the square, and everybody who has a hat has it on.".into(),
            });
        }
        if let Some(b) = (self.blaze.burning.iter())
            .find(|b| (b.x as f32 - px).hypot(b.y as f32 - py) < EYES * 1.5)
        {
            v.push(Sight {
                worth: 95.0,
                key: 0x5000_0002,
                on: On::Spot(b.x, b.y),
                title: "Fire".into(),
                now: "It is burning, and there are buckets, and too few of them.".into(),
            });
        }
        if let Some((at, game)) = self.playing() {
            let what = match game {
                Play::Tag => "They are playing at tag. The rules are being made as they go.",
                Play::Hoop => "There is one hoop, and it is always somebody else's turn.",
                Play::Kite => "The kite is up. So, nearly, is the smallest of them.",
            };
            v.push(Sight {
                worth: 34.0,
                key: 0x5000_0003,
                on: On::Spot(at.0, at.1),
                title: "Children".into(),
                now: what.into(),
            });
        }
        if let Some(who) = self.chatting() {
            if let (Some(i), Some(j)) = (self.find(who[0]), self.find(who[1])) {
                v.push(Sight {
                    worth: 50.0,
                    key: who[0] ^ who[1] << 12,
                    on: On::Soul(who[1]),
                    title: format!("{} and {}", self.ents[i].name, self.ents[j].name),
                    now: "They have stopped for a word.".into(),
                });
            }
        }
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            if e.dead || e.dist(px, py) > EYES || self.tales.away.contains(&e.id) {
                continue;
            }
            let mut put = |worth: f32, title: &str, now: String| {
                v.push(Sight {
                    worth,
                    key: e.id,
                    on: On::Soul(e.id),
                    title: cap(title),
                    now,
                })
            };
            if let Some((title, now)) = self.halls_seen(e.id) {
                put(26.0, title, now.into());
                continue;
            }
            match e.k {
                // (a stranger, or a thief at a window)
                EK::Npc(_) if self.is_thief(e.id) => {
                    put(85.0, "Somebody at a window", "It is not their window.".into())
                }
                EK::Npc(_) if self.is_rival(e.id) => {
                    put(30.0, &e.name, "Is telling somebody about it. It gets larger.".into())
                }
                EK::Npc(_) if self.convoy_of(e.id).is_some() => {
                    put(24.0, "A caravan", "Come from elsewhere, and glad of it.".into());
                    // (it is one thing to look at, however many go with it)
                    if let Some(s) = v.last_mut() {
                        s.key = 0x5000_0004;
                    }
                }
                EK::Npc(_) if self.is_child(e.id) || self.halls_prop(e.id).is_some() => {}
                EK::Npc(_) if self.soul_there(i) => {
                    let w = match self.whereabouts(i) {
                        Whereabouts::Abed => 6.0,
                        Whereabouts::Table => 14.0,
                        Whereabouts::ToTable | Whereabouts::ToBed => 17.0,
                        Whereabouts::About => 12.0,
                    };
                    let tied = self.heart_told(i).is_some() as i32 as f32;
                    put(w + 7.0 * tied, &e.name, self.soul_doing(i));
                }
                EK::Mon(m) if !MONS[m].passive && !MONS[m].domestic && e.pet == 0 => {
                    let near = e.dist(px, py) < 14.0;
                    if near {
                        put(60.0, &e.name, "It should not be here.".into());
                    }
                }
                EK::Mon(m) if MONS[m].domestic && e.id % 5 == 0 => {
                    put(5.0, &e.name, "Has the street to itself, and knows it.".into())
                }
                _ => {}
            }
        }
        v
    }
    /// Somebody who is there, and no garland or bale that goes by a name.
    fn soul_there(&self, i: usize) -> bool {
        let id = self.ents[i].id;
        self.at_large(i) || self.whereabouts(i) == Whereabouts::Abed && self.ents[i].guise.is_none() && !self.is_lost_soul(id)
    }

    /// Go on to the best that has not just been seen. With `on`, whatever it is
    /// that it looks at now, it goes on.
    fn crow_look(&mut self, on: bool) {
        let Some(c) = &self.crow else { return };
        let (key, seen) = (c.key, c.seen.clone());
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let mut v = self.sights();
        if on {
            v.retain(|s| s.key != key);
        }
        for s in v.iter_mut() {
            if let Some(k) = seen.iter().rev().position(|k| *k == s.key) {
                s.worth *= if s.worth > 70.0 { 0.25 } else { 0.05 + 0.03 * k as f32 };
            }
            // (it is lazy, as crows are)
            if let On::Soul(id) = s.on {
                if let Some(i) = self.find(id) {
                    s.worth -= 0.25 * self.ents[i].dist(px, py);
                }
            }
            s.worth += 5.0 * self.rng.f();
        }
        let Some(s) = v.into_iter().max_by(|a, b| a.worth.total_cmp(&b.worth)) else {
            return;
        };
        let stay = STAY.0 + STAY.1 * self.rng.f();
        self.crow_to(s.on, s.key, s.title, s.now, stay);
    }
    fn crow_to(&mut self, on: On, key: u32, title: String, now: String, stay: f32) {
        let know = match &on {
            On::Soul(id) => (self.find(*id))
                .filter(|&i| self.soul_there(i))
                .map_or(String::new(), |i| self.soul_known(i)),
            _ => String::new(),
        };
        let Some(c) = &mut self.crow else { return };
        c.wing = Some(0.0);
        c.on = on;
        c.key = key;
        (c.title, c.now, c.know) = (title, now, know);
        c.dwell = stay;
        c.seen.push_back(key);
        if c.seen.len() > SEEN {
            c.seen.pop_front();
        }
        self.crow_place(true);
        self.touch_ui();
    }
    /// Be where that is which it looks at.
    fn crow_place(&mut self, new: bool) {
        let Some(c) = &self.crow else { return };
        let at = match &c.on {
            On::Soul(id) => self.find(*id).map(|i| {
                let e = &self.ents[i];
                (e.x, e.y, e.fl)
            }),
            On::Spot(..) => None,
            On::Doing => (self.doings.on.as_ref()).map(|d| (d.at.0 as f32, d.at.1 as f32, 0)),
            On::Hill => self.hill.on.as_ref().map(|w| (w.x, w.y, 0)),
        };
        let at = match (&c.on, at) {
            (On::Spot(x, y), _) if new => Some((*x as f32, *y as f32, 0)),
            (_, at) => at,
        };
        let Some((x, y, fl)) = at else { return };
        let p = &mut self.ents[0];
        let far = (p.x - x).hypot(p.y - y);
        (p.x, p.y, p.fl) = (x, y, fl);
        if new && far > LEAP {
            self.crow_leapt();
        }
    }

    /// Each frame that it flies.
    pub(super) fn crow_tick(&mut self, dt: f32) {
        if self.crow.is_none() {
            return;
        }
        self.pl.hidden = true;
        self.scene_shade = (self.scene_shade - dt * 1.1).max(0.0);
        self.crow_drag();
        self.crow_place(false);
        self.crow_news(dt);
        let gone = match &self.crow.as_ref().unwrap().on {
            On::Soul(id) => self.find(*id).is_none_or(|i| self.ents[i].dead),
            On::Doing => self.doings.on.is_none(),
            On::Hill => self.hill.on.is_none(),
            On::Spot(..) => false,
        };
        let c = self.crow.as_mut().unwrap();
        c.dwell -= dt;
        c.think -= dt;
        if c.think > 0.0 && !gone {
            return;
        }
        c.think = 0.5;
        let (led, key, over) = (c.led, c.key, c.dwell <= 0.0);
        // what it looks at has gone on, meanwhile
        match c.on.clone() {
            On::Soul(id) if !gone => {
                let i = self.find(id).unwrap();
                let hall = self.halls_seen(id).is_some() || !matches!(self.ents[i].k, EK::Npc(_));
                // (a talk is looked at as one, till it is over)
                let talk = self.crow.as_ref().unwrap().title.contains(" and ");
                if !hall && !(talk && self.chatting().is_some()) && self.soul_there(i) {
                    let (now, know) = (self.soul_doing(i), self.soul_known(i));
                    let title = cap(&self.ents[i].name);
                    self.crow_says(title, now, know);
                }
            }
            On::Doing if !gone => {
                let d = self.doings.on.as_ref().unwrap();
                let (title, now) = (d.title.clone(), d.now.clone());
                self.crow_says(title, now, String::new());
                return;
            }
            _ => {}
        }
        if !led {
            // (whom it kept to is gone: it stays there, and looks about)
            if gone {
                let (x, y) = self.ents[0].tile();
                let c = self.crow.as_mut().unwrap();
                c.on = On::Spot(x, y);
                c.led = true;
                c.dwell = 3.0;
            }
            return;
        }
        // something better than what it has
        let better = self.sights().into_iter().any(|s| {
            s.worth > 70.0 && s.key != key && !self.crow.as_ref().unwrap().seen.contains(&s.key)
        });
        if over || gone || (better && key < 0x4000_0000) {
            self.crow_look(false);
        }
    }
    fn crow_says(&mut self, title: String, now: String, know: String) {
        let Some(c) = &mut self.crow else { return };
        if (&c.title, &c.now, &c.know) != (&title, &now, &know) {
            (c.title, c.now, c.know) = (title, now, know);
            self.touch_ui();
        }
    }
    /// What is told in the world meanwhile.
    fn crow_news(&mut self, dt: f32) {
        let Some(c) = &mut self.crow else { return };
        c.news_t -= dt;
        if c.news_t > 0.0 {
            return;
        }
        let next = (self.journal.iter())
            .find(|j| j.0 > c.told && j.2 == C_LORE)
            .map(|j| (j.0, j.1.clone()));
        let had = !c.news.is_empty();
        match next {
            Some((id, s)) => {
                (c.told, c.news, c.news_t) = (id, s, if c.fast { TELL * 0.6 } else { TELL });
                self.touch_ui();
            }
            None if had => {
                c.news.clear();
                self.touch_ui();
            }
            None => {}
        }
    }
    /// Drawn along by a finger (or the arrows), it goes that way.
    fn crow_drag(&mut self) {
        let (mut dx, mut dy) = (0.0, 0.0);
        let Some(c) = &mut self.crow else { return };
        if self.ptr_down {
            let (x, y) = (self.ptr_x, self.ptr_y);
            let far = (x - self.ptr_x0).hypot(y - self.ptr_y0) > 12.0;
            if let Some((a, b)) = c.drag {
                (dx, dy) = ((a - x) / self.zoom, (b - y) / self.zoom);
                c.drag = Some((x, y));
            } else if far {
                c.drag = Some((x, y));
            }
        } else {
            c.drag = None;
        }
        if self.keys != 0 {
            let on = |b: u8| (self.keys & b != 0) as i32 as f32;
            dx += (on(2) - on(8)) * 7.0;
            dy += (on(4) - on(1)) * 5.0;
        }
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        // (from the glass to the ground)
        let p = &self.ents[0];
        let (mx, my) = ((dx / 32.0 + dy / 16.0) / 2.0, (dy / 16.0 - dx / 32.0) / 2.0);
        let (x, y) = (p.x + mx, p.y + my);
        let realm = self.map.realm(p.tile().0, p.tile().1);
        let to = (x.round() as i32, y.round() as i32);
        if !inb(to.0 - 1, to.1 - 1) || !inb(to.0 + 1, to.1 + 1) || self.map.realm(to.0, to.1) != realm {
            return;
        }
        let p = &mut self.ents[0];
        (p.x, p.y, p.fl) = (x, y, 0);
        let town = self.trade_town().map_or("The country round about".into(), |t| cap(&name(t)));
        let c = self.crow.as_mut().unwrap();
        c.on = On::Spot(to.0, to.1);
        c.key = 0;
        c.led = false;
        c.wing = None;
        self.crow_says(town, "Tap somebody, and the crow will keep to them.".into(), String::new());
    }
    /// A tap: whom it is to keep to; or where it is to go.
    pub fn crow_tap(&mut self, sx: f32, sy: f32) {
        if self.crow.as_ref().is_none_or(|c| c.drag.is_some()) {
            return;
        }
        let mut best: Option<(f32, usize)> = None;
        for (i, e) in self.ents.iter().enumerate().skip(1) {
            if e.dead || !self.ent_visible(e) {
                continue;
            }
            let k = self.ent_size(e);
            let (ex, ey) = self.scr_h(e.x, e.y, e.anim.vz);
            let (dx, dy) = ((sx - ex).abs(), (sy - ey + 16.0 * k * self.zoom).abs());
            let (rw, rh) = ((16.0 * k + 8.0) * self.zoom, (19.0 * k + 8.0) * self.zoom);
            if dx < rw && dy < rh && best.is_none_or(|b| dx / rw + dy / rh < b.0) {
                best = Some((dx / rw + dy / rh, i));
            }
        }
        let Some((_, i)) = best else { return };
        let (id, called) = (self.ents[i].id, cap(&self.ents[i].name));
        let now = match self.halls_seen(id) {
            Some((_, s)) => s.to_string(),
            None => self.soul_doing(i),
        };
        self.crow_to(On::Soul(id), id, called, now, 0.0);
        self.crow.as_mut().unwrap().led = false;
    }

    /// The view on its way after it. True once it is there, and keeps with it.
    pub(super) fn crow_cam_go(&mut self, dt: f32) {
        let (tx, ty) = self.cam_target();
        let (ex, ey) = (tx - self.camx, ty - self.camy);
        let far = ex.hypot(ey);
        let Some(c) = &mut self.crow else { return };
        let Some(t) = &mut c.wing else {
            (self.camx, self.camy) = (tx, ty);
            return;
        };
        *t += dt;
        // (the longer it takes, the closer it comes to whoever walks on)
        let step = (far * (1.5 + *t * 1.5) * dt).max(50.0 * dt).min(far);
        if far <= 1.5 {
            c.wing = None;
            (self.camx, self.camy) = (tx, ty);
        } else {
            self.camx += ex / far * step;
            self.camy += ey / far * step;
        }
    }
    /// How far on the wing it is, for whoever draws it: seconds, and whether it
    /// is on its way still.
    pub(crate) fn crow_wing(&self) -> Option<f32> {
        let c = self.crow.as_ref()?;
        let (tx, ty) = self.cam_target();
        let far = (tx - self.camx).hypot(ty - self.camy);
        c.wing.filter(|_| far > 24.0)
    }

    /// For the host: what is looked at, and what can be done; null when it does
    /// not fly.
    pub(crate) fn crow_json(&self) -> String {
        use crate::ui::esc;
        let Some(c) = &self.crow else {
            return "null".into();
        };
        let t = crate::pack::t;
        let h = self.clock_hour();
        let at = self.trade_town().map_or(String::new(), |t| cap(&name(t)));
        let hour = format!("{:02}:{:02}", h as i32, (h.fract() * 6.0) as i32 * 10);
        format!(
            "[{},{},{},{},{},{},{},{}]",
            esc(&t(&at)),
            esc(&hour),
            esc(&t(&c.title)),
            esc(&t(&c.now)),
            esc(&t(&c.know)),
            esc(&t(&c.news)),
            c.led,
            c.fast
        )
    }
    pub(super) fn crow_console(&mut self, a: &[&str]) -> String {
        let what = a.first().copied().unwrap_or("");
        match what {
            "" => {}
            "up" | "next" | "else" | "fast" | "down" => self.crow_cmd(what, 0),
            _ => {
                let want = a.join(" ").to_lowercase();
                let Some(t) = (0..TOWNS).find(|&t| there(t) && name(t).to_lowercase().contains(&want)) else {
                    return "no such town; or: up next else fast down".into();
                };
                self.crow_cmd("to", t);
            }
        }
        match &self.crow {
            Some(c) => format!("{}: {} {}", c.title, c.now, c.know),
            None => "no crow flies".into(),
        }
    }
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
fn first_low(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::TOWN;
    use crate::sim::DAY;

    fn game(hour: f32) -> Game {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "warrior", [0, 0, 0]);
        // (the day begins at six)
        g.time = DAY * (2.0 + (hour - 6.0) / 24.0);
        g.update(0.05);
        g
    }

    #[test]
    fn the_body_stays_where_it_is_and_nothing_befalls_it() {
        let mut g = game(10.0);
        let body = g.ents[0].tile();
        g.ui_cmd("crow:up");
        assert!(g.crow_on() && g.pl.hidden);
        for _ in 0..1200 {
            g.update(0.05);
        }
        g.damage_player_for_test(10_000);
        assert!(!g.pl.ghost);
        // it is saved where the body is, and loaded without a crow
        g.crow_over((0..TOWNS).rev().find(|&t| there(t)).unwrap());
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert!(!h.crow_on() && h.ents[0].tile() == body);
        // (and no two of a town go by one name)
        let mut names: Vec<_> = (h.ents.iter())
            .filter(|e| matches!(e.k, EK::Npc(V_FOLK)) && h.map.trade_town(e.home.0, e.home.1) == Some(TOWN))
            .map(|e| e.name.clone())
            .collect();
        let n = names.len();
        names.sort();
        names.dedup();
        assert!(n > 4 && names.len() == n, "{names:?}");
        // no other command goes through; and then back
        g.ui_cmd("open:pack");
        assert_eq!(g.win, Win::None);
        g.ui_cmd("crow:down");
        assert!(!g.crow_on() && !g.pl.hidden && g.ents[0].tile() == body);
        assert_eq!(g.crow_json(), "null");
        g.pl.ghost = true;
        g.ui_cmd("crow:up");
        assert!(!g.crow_on());
    }

    #[test]
    fn it_finds_something_to_look_at_in_every_town_by_day_and_by_night() {
        for hour in [11.0, 19.5, 26.0] {
            let mut g = game(hour);
            g.ui_cmd("crow:up");
            let mut dull = vec![];
            for t in (0..TOWNS).filter(|&t| there(t)) {
                g.crow_over(t);
                let mut seen = std::collections::BTreeSet::new();
                for _ in 0..(110.0 / 0.1) as i32 {
                    g.update(0.1);
                    let c = g.crow.as_ref().unwrap();
                    assert!(!c.title.is_empty() && !c.now.is_empty());
                    seen.insert(c.title.clone());
                }
                if seen.len() < 3 {
                    dull.push((name(t), seen));
                }
            }
            println!("{hour}: {} acts; dull: {dull:?}", g.doings.count);
            assert!(dull.len() < 4, "{dull:?}");
        }
    }

    #[test]
    fn it_goes_elsewhere_and_keeps_to_whom_it_is_told() {
        let mut g = game(12.0);
        g.ui_cmd("crow:up");
        let mut towns = std::collections::BTreeSet::new();
        for _ in 0..5 {
            g.ui_cmd("crow:else");
            towns.insert(g.trade_town());
        }
        assert_eq!(towns.len(), 5);
        g.crow_over(TOWN);
        let i = (1..g.ents.len())
            .find(|&i| g.at_large(i) && g.map.trade_town(g.ents[i].home.0, g.ents[i].home.1) == Some(TOWN))
            .unwrap();
        let id = g.ents[i].id;
        g.crow_to(On::Soul(id), id, "x".into(), "y".into(), 0.0);
        g.crow.as_mut().unwrap().led = false;
        for _ in 0..1500 {
            g.update(0.05);
        }
        let i = g.find(id).unwrap();
        assert_eq!(g.ents[0].tile(), g.ents[i].tile());
        assert_eq!(g.crow.as_ref().unwrap().on, On::Soul(id));
        assert!(!g.crow.as_ref().unwrap().know.is_empty());
        // the hours fly
        let was = g.time;
        g.ui_cmd("crow:fast");
        for _ in 0..200 {
            g.update(0.05);
        }
        assert!(g.time - was > 25.0, "{}", g.time - was);
    }

    #[test]
    fn a_tap_and_a_finger_drawn_across() {
        let mut g = game(12.0);
        (g.w, g.h) = (390.0, 780.0);
        g.ui_cmd("crow:up");
        g.crow_over(TOWN);
        // somebody alone, so that it can only be them
        let i = (1..g.ents.len())
            .find(|&i| {
                g.at_large(i)
                    && g.map.building_at(g.ents[i].tile().0, g.ents[i].tile().1).is_none()
                    && g.map.trade_town(g.ents[i].tile().0, g.ents[i].tile().1) == Some(TOWN)
                    && (1..g.ents.len())
                        .all(|j| j == i || g.ents[j].dist(g.ents[i].x, g.ents[i].y) > 3.0)
            })
            .unwrap();
        let id = g.ents[i].id;
        (g.ents[0].x, g.ents[0].y) = (g.ents[i].x, g.ents[i].y);
        g.snap_camera();
        let (sx, sy) = g.scr_h(g.ents[i].x, g.ents[i].y, g.ents[i].anim.vz);
        g.crow_tap(sx, sy - 16.0 * g.zoom);
        let c = g.crow.as_ref().unwrap();
        assert_eq!(c.on, On::Soul(id));
        assert!(!c.led && !c.title.is_empty());
        // drawn to the left, what lies to the right comes into view
        let was = (g.ents[0].x, g.ents[0].y);
        g.ptr_down = true;
        (g.ptr_x0, g.ptr_y0, g.ptr_x, g.ptr_y) = (300.0, 300.0, 300.0, 300.0);
        for k in 0..12 {
            g.ptr_x = 300.0 - 10.0 * k as f32;
            g.crow_tick(0.03);
        }
        let now = (g.ents[0].x, g.ents[0].y);
        assert!(now.0 > was.0 + 0.5 && now.1 < was.1 - 0.5, "{was:?} {now:?}");
        assert!(matches!(g.crow.as_ref().unwrap().on, On::Spot(..)));
        // (and the finger lifted from that is no tap)
        g.crow_tap(sx, sy - 16.0 * g.zoom);
        assert!(matches!(g.crow.as_ref().unwrap().on, On::Spot(..)));
    }
}
