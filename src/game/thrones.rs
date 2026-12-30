//! The two thrones and the pirates (`crate::powers`), where one can walk up
//! to them (`world/isles.rs`).
//!
//! - **Sujavani** and **Ozmar Vanth** give audience. Either has an errand for
//!   whoever asks: hers are rice to a hungry town, the pirates, the people in
//!   the Locker; his are papers to nail to doors, and sums to be checked. One
//!   errand at a time, and what is done for the one is held against one by
//!   the other.
//! - **Bettany Fathom** takes money not to rob one's ships, and for people.
//! - Her **quay** sells what was taken (`Win::Quay`): it is what is short in
//!   the towns, and it is cheap; and it was somebody's.
//! - The **Locker** can be opened: when nobody is left standing by it.
//! - A town that is the one's or the other's has an **envoy** in its square,
//!   and its people talk like it. The Emperor's towns can be bought free.
//! - **Boatmen** at every quay, and a ship to the North.
use super::*;
use crate::economy::{self, good_of, name, region_of, there, GRAIN, TOWNS};
use crate::powers::{COUNTED, LOTUS, NOBODY};
use crate::sim::{Sim, DAY};
use crate::world::isles as w;

/// what the Captain wants, to let one's ships by for so long; and for a head
pub const PASS: i64 = 250;
const PASS_DAYS: i64 = 12;
pub const HEAD: i64 = 30;
/// what a thing costs on her quay, of what it costs in the towns
const CHEAP: f32 = 0.55;
const LOAVES: u32 = 15;
const HUNT: u32 = 6;
const HOP: i64 = 5;
const NEAR: f32 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    /// loaves to a town's envoy
    Rice(usize),
    /// so many corsairs yet
    Hunt(u32),
    /// the Locker
    Free,
    /// a paper to be nailed up in a town
    Writ(usize),
    /// two towns to be looked at, and counted
    Audit(usize, Option<usize>),
}

#[derive(Default)]
pub struct Thrones {
    pub task: Option<Task>,
    /// how much has been done for the one, and for the other
    pub deeds: [u32; 2],
    /// the last answer, and whose
    say: Option<(u32, String)>,
    /// who stands in the square, of which town
    envoy: Option<usize>,
    ents: Vec<u32>,
    look_t: f32,
}

/// Those with a post of their own in the Sundered Sea.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Who {
    Sujavani,
    Vanth,
    Fathom,
    Fence,
    Elder,
    Boatman(usize),
    Envoy(usize, u8),
}

impl Game {
    pub fn throne_who(&self, i: usize) -> Option<Who> {
        let e = &self.ents[i];
        if self.thrones.ents.first() == Some(&e.id) {
            let t = self.thrones.envoy?;
            return Some(Who::Envoy(t, self.sim.powers.sway[t]));
        }
        match e.k {
            EK::Npc(V_RAJA) => match e.home {
                w::EMPRESS_POST => Some(Who::Sujavani),
                w::VANTH_POST => Some(Who::Vanth),
                w::FATHOM_POST => Some(Who::Fathom),
                w::FENCE_POST => Some(Who::Fence),
                w::ELDER_POST => Some(Who::Elder),
                _ => None,
            },
            EK::Npc(V_FOLK) => (w::DOCKS.iter())
                .position(|&d| d == e.home)
                .map(Who::Boatman),
            _ => None,
        }
    }
    /// The picture held up when one speaks with them.
    pub fn throne_plate(&self, who: Who) -> Option<String> {
        Some(match who {
            Who::Sujavani => "portrait:sujavani".into(),
            Who::Vanth => "portrait:vanth".into(),
            Who::Fathom => "portrait:fathom".into(),
            _ => return None,
        })
    }
    /// Dressed for whom? (`render.rs`)
    pub fn throne_livery(&self, id: u32) -> Option<u8> {
        if !self.thrones.ents.contains(&id) {
            return None;
        }
        self.thrones.envoy.map(|t| self.sim.powers.sway[t])
    }
    pub(super) fn throne_prop(&self, id: u32) -> Option<usize> {
        (self.thrones.ents.get(1) == Some(&id)).then(|| {
            let k = match self.thrones.envoy.map(|t| self.sim.powers.sway[t]) {
                Some(LOTUS) => w::I_LOTUSFLAG,
                _ => w::I_TALLYFLAG,
            };
            5 << 8 | (crate::bake::P_ISLE + k - 256)
        })
    }
    pub(super) fn throne_holds(&self, id: u32) -> bool {
        self.thrones.ents.contains(&id)
    }

    /// What they say, and what may be asked.
    pub fn throne_talk(&self, i: usize) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let who = self.throne_who(i)?;
        let id = self.ents[i].id;
        let p = &self.sim.powers;
        let ask = |l: String, c: &str| (l, format!("throne:{c}:{id}"));
        let mut asks = vec![];
        let mut lines = match &self.thrones.say {
            Some((n, s)) if *n == id => vec![s.clone()],
            _ => vec![],
        };
        let fresh = lines.is_empty();
        // (the hour that was between them has been found: a quest)
        let hour = self.tale_is_done("The Hour That Was Struck Out");
        match who {
            Who::Sujavani => {
                if fresh {
                    lines.push(match (p.stand, self.thrones.deeds[0]) {
                        _ if hour && self.clock as i64 / 5 % 2 == 0 => "\"There thou art. Bhanu rang all of them this morning; I counted, out of politeness. Sit. There is rice.\"",
                        (s, _) if s < -20.0 => "\"I know whose papers thou hast been carrying. Sit down anyway. Thou lookest tired; it is tiring work, being counted.\"",
                        (_, 0) => "\"Come up out of the sun. I am Sujavani Lilavati. They will have told thee to bow, and thou hast forgotten, and I am glad; one gets so tired of the tops of heads.\"",
                        (_, 1..=2) => "\"It is thee. They wrote to me from there. They said that somebody came, and that it was enough. It nearly always is.\"",
                        _ => "\"Sit by me. There is a cushion there that is thine now. The ambassadors are all wondering about it.\"",
                    }.into());
                }
                asks.push(ask("How goes the war?".into(), "war"));
                asks.push(ask("Who is the Emperor?".into(), "foe"));
                asks.push(ask("What hast thou done of late?".into(), "why"));
                match &self.thrones.task {
                    None => asks.push(ask("What can I do?".into(), "serve")),
                    Some(t) if t.of() == LOTUS => {
                        asks.push(ask("What was I to do?".into(), "what"))
                    }
                    _ => {}
                }
            }
            Who::Vanth => {
                if fresh {
                    lines.push(match (p.stand, self.thrones.deeds[1]) {
                        _ if hour && self.clock as i64 / 5 % 2 == 0 => "\"I have thee down as owing nothing. I have looked at it from both sides. It is most irregular. ... Thou mayest sit.\"",
                        (s, _) if s > 20.0 => "\"Ah. The one with the rice. Do sit. I bear no grudge; I bear a column for it.\"",
                        (_, 0) => "\"One moment. ... There. Thou art entered. Ozmar Vanth; they say Emperor. I do not shout, so thou wilt have to listen. What dost thou owe, and to whom?\"",
                        (_, 1..=2) => "\"Punctual. I have put that down to thy credit. It is a real thing, credit. One can stand on it, until it is called in.\"",
                        _ => "\"My dear friend. I have thee on a page of thy own. There are kings who have to share.\"",
                    }.into());
                }
                asks.push(ask("How goes the war?".into(), "war"));
                asks.push(ask("Why dost thou do it?".into(), "foe"));
                asks.push(ask("What art thou about now?".into(), "why"));
                match &self.thrones.task {
                    None => asks.push(ask("What dost thou pay?".into(), "serve")),
                    Some(t) if t.of() == COUNTED => {
                        asks.push(ask("What was I to do?".into(), "what"))
                    }
                    _ => {}
                }
            }
            Who::Fathom => {
                if fresh {
                    lines.push("\"Welcome aboard! It is a house, but one keeps one's habits. Bettany Fathom, of the Unpaid Debt. Hold on to thy purse; no, I say that to everybody. It shows me where it is.\"".into());
                }
                let day = Sim::day(self.time);
                if day < p.paid {
                    asks.push(ask("Is my money still good?".into(), "paid"));
                } else {
                    asks.push(ask(format!("Leave my ships alone · {PASS} gp"), "pay"));
                }
                if p.held > 0 {
                    let n = p.held.min(5);
                    asks.push(ask(
                        format!("I will buy {n} people free · {} gp", n as i64 * HEAD),
                        "ransom",
                    ));
                }
                asks.push(ask("Whose side art thou on?".into(), "war"));
                asks.push(ask("Who taught thee this trade?".into(), "foe"));
            }
            Who::Fence => {
                if fresh {
                    lines.push("\"Finest goods, from all over. How they come to be here is a story, and the story costs extra.\"".into());
                }
                asks.push(("What is there today?".into(), format!("quay:open:{id}")));
            }
            Who::Elder => {
                if fresh {
                    lines.push(format!(
                        "\"Forty of us were going to Ostia. That was eleven years ago. The pirates put us ashore here till somebody should pay, and nobody did, and by then we had planted beans. There are {} in the Locker as we speak. It is east of here; one can hear them singing, when the wind is right.\"",
                        p.held
                    ));
                }
                asks.push(ask("Dost thou not want to go home?".into(), "home"));
            }
            Who::Boatman(k) => {
                if fresh {
                    lines.push("\"Mind the wet bit. All of it is the wet bit. Where to?\"".into());
                }
                for (j, n) in [
                    "Port Sorrow",
                    "the Lotus Isle",
                    "Reckoning",
                    "Halcyon",
                    "the Locker",
                    "the Drowned Men",
                ]
                .iter()
                .enumerate()
                {
                    if j != k {
                        asks.push(ask(format!("To {n} · {HOP} gp"), &format!("row{j}")));
                    }
                }
                if k == 0 {
                    asks.push(("Home to the North · 40 gp".into(), format!("longship:{id}")));
                }
            }
            Who::Envoy(t, side) => {
                let town = name(t);
                if side == LOTUS {
                    if fresh {
                        lines.push(format!("\"Rice, lamp oil, and a sympathetic ear. In that order; we are practical people. The Empress keeps an eye on {town} just now. It is a kind eye.\""));
                    }
                    if self.thrones.task == Some(Task::Rice(t)) {
                        let have = self.pl.count(item_idx("bread"));
                        asks.push(ask(
                            format!("Here is the bread ({have} of {LOAVES})"),
                            "bread",
                        ));
                    }
                } else {
                    let n = self.freeing(t);
                    if fresh {
                        lines.push(format!("\"Good day. Number? ... No number. Well, there is time. {} is in very good hands. It is in both of them.\"", cap(&town)));
                    }
                    asks.push(ask(format!("I will pay what {town} owes · {n} gp"), "free"));
                }
                asks.push(ask("How goes the war?".into(), "war"));
                let l = ["Why does she do what she does?", "What is he about?"];
                asks.push(ask(l[side as usize - 1].into(), "why"));
            }
        }
        Some((lines, asks))
    }
    /// What it costs to buy a town back from the Emperor.
    fn freeing(&self, t: usize) -> i64 {
        let e = &self.sim.economy;
        let par = (e.towns[t].gold / e.wealth(t)).abs() as f64;
        ((par * 0.02 / 50.0).round() as i64 * 50).clamp(200, 1200)
    }

    fn say_back(&mut self, id: u32, s: String) {
        self.thrones.say = Some((id, s));
        self.touch_ui();
    }
    pub(crate) fn throne_cmd(&mut self, what: &str, id: u32) {
        let Some(i) = self.find(id) else { return };
        let cmd = format!("throne:{what}:{id}");
        let Some(who) = self.throne_who(i) else {
            return;
        };
        let may = self
            .throne_talk(i)
            .is_some_and(|t| t.1.iter().any(|a| a.1 == cmd));
        if !may || self.pl.ghost || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 6.0 {
            return;
        }
        let day = Sim::day(self.time);
        let p = &self.sim.powers;
        let list = |who: u8| {
            let v: Vec<String> = (0..TOWNS)
                .filter(|&t| there(t) && p.sway[t] == who)
                .map(name)
                .collect();
            match v.split_last() {
                None => "nowhere".to_string(),
                Some((l, [])) => l.clone(),
                Some((l, r)) => format!("{} and {l}", r.join(", ")),
            }
        };
        let s: String = match (what, who) {
            ("war", Who::Sujavani) => format!("\"There are lamps lit in {}. He has his desks in {}. And {}. I do not count it in towns, though; that is how he does it.\"", list(LOTUS), list(COUNTED), p.war_word()),
            ("war", Who::Vanth) => format!("\"{}: those are in order. {}: those are, for the moment, being given presents. {}. I am in no hurry. Interest never sleeps, and so I can.\"", cap(&list(COUNTED)), cap(&list(LOTUS)), cap(p.war_word())),
            ("war", Who::Fathom) => format!("\"Side? My dear, I am on the outside. He sends me letters with seals on, she sends me ships with holes ready measured. We are {} just now, and there are {} in the Locker, eating.\"", p.sea_word(), p.held),
            ("war", _) => format!("\"They say that {}. Her lamps are in {}; his desks are in {}.\"", p.war_word(), list(LOTUS), list(COUNTED)),
            ("foe", Who::Sujavani) => "\"He was a clerk in my grandfather's house. A good one. One night he added up everything that everybody owed to everybody, all over the world, and saw that it did not come to nothing, as it should. It came to him. He has never been unkind to anybody. He simply cannot see what is not on the page.\"".into(),
            ("foe", Who::Vanth) => "\"Because it does not add up. Hast thou never lain awake? Somewhere there is a sheep that nobody has written down. When it is all entered, all of it, every sheep, then there will be quiet. The Empress gives things AWAY. I do ask thee: under what heading?\"".into(),
            ("foe", Who::Fathom) => "\"My mother was a tax inspector. It is the same work, but one is home less.\"".into(),
            // (why they do as they do: `powers.rs`)
            ("why", Who::Sujavani) => format!("\"{}\"", [
                "I sent rice. I always send rice. One is asked for wisdom, and it turns out that they had not had breakfast.",
                "The ships are out. I stand on the quay till I cannot see them, and then somewhat longer.",
                "I paid what a town owed him. He sent a receipt. He has beautiful handwriting, thou knowest.",
                "We had a feast of lamps, where nothing was the matter. One should not only come when the roof is off.",
                "I sent soldiers. I do not want to be told that I had to.",
                "I had a parcel made up. It is not payment. He would call it payment.",
                "I wrote to him, about stopping for a while. It took nine drafts. The first eight were true.",
                "I slept. Eleven hours. They had to hold up the ambassadors.",
            ][p.last[0]]),
            ("why", Who::Vanth) => format!("\"{}\"", [
                "I bought what a town owed. It had been lying about in eleven different drawers. Now it is in one. Is that not better?",
                "I gave some sailors a letter. What they do with it is not in the letter.",
                "I bought bread. A great deal of it. I do not care for bread.",
                "I? I have told nobody anything. I asked a question, in a tavern, and somebody else answered it.",
                "I have asked my towns for a little more. They were surprised. It was on page nine.",
                "There is a paper out, with thy name on it. Do not take it to heart; it is only how one closes an account.",
                "I have written to her about a truce. I meant every word; there were very few.",
                "Nothing. Thou hast no idea how much it earns.",
            ][p.last[1]]),
            ("why", Who::Envoy(_, side)) => {
                let s = &p.why[side as usize - 1];
                if s.is_empty() {
                    "\"I am only told where to stand.\"".into()
                } else {
                    format!("\"{s}\"")
                }
            }
            ("home", _) => "\"We did talk about it. Then Ubaldo's wife had the twins, and the beans came up. This IS the somewhere else that we were going to. It only took us a while to notice.\"".into(),
            ("paid", _) => format!("\"Good as gold, till day {}. I have told the boys. I have even drawn them a picture of thy ship.\"", p.paid - day),
            ("pay", _) => {
                if self.pl.gold < PASS {
                    self.msg("Thou canst not afford that.", C_WARN);
                    return;
                }
                self.pl.gold -= PASS;
                self.sfx_me(sfx::S_COIN);
                self.sim.powers.paid = day + PASS_DAYS;
                self.sim.powers.sea = (self.sim.powers.sea + 2.0).min(100.0);
                format!("\"A pleasure. For {PASS_DAYS} days thy ships are invisible. If anybody robs thee, write to me, and I shall be very cross with them.\"")
            }
            ("ransom", _) => {
                let n = self.sim.powers.held.min(5);
                let cost = n as i64 * HEAD;
                if self.pl.gold < cost {
                    self.msg("Thou canst not afford that.", C_WARN);
                    return;
                }
                self.pl.gold -= cost;
                self.sfx_me(sfx::S_COIN);
                self.freed(n, false);
                "\"Bless thee, they eat like horses. I shall have them put ashore by evening, with a biscuit each. Nobody ever says THANK YOU to a pirate.\"".into()
            }
            ("serve", Who::Sujavani) => self.new_task(LOTUS),
            ("serve", Who::Vanth) => self.new_task(COUNTED),
            ("what", _) => self.task_told().unwrap_or_default(),
            ("bread", Who::Envoy(..)) => {
                let k = item_idx("bread");
                if self.pl.count(k) < LOAVES {
                    "\"It is a start. But I have promised it to more than that, and they have seen me count it.\"".into()
                } else {
                    self.pl.take(k, LOAVES);
                    if let Some(Task::Rice(t)) = self.thrones.task.clone() {
                        self.sim.economy.towns[t].store[GRAIN] += 8.0;
                    }
                    self.task_done();
                    "\"That is bread. That is an excellent, ordinary amount of bread. Go and stand over there for a moment, where they can see thee. Thou needst not say anything.\"".into()
                }
            }
            ("free", Who::Envoy(t, _)) => {
                let n = self.freeing(t);
                if self.pl.gold < n {
                    self.msg("Thou canst not afford that.", C_WARN);
                    return;
                }
                self.pl.gold -= n;
                self.sfx_me(sfx::S_COIN);
                self.sim.powers.sway[t] = NOBODY;
                self.sim.powers.stand = (self.sim.powers.stand + 14.0).min(100.0);
                self.sim.powers.war = (self.sim.powers.war + 6.0).min(100.0);
                self.pl.fame = (self.pl.fame + 150).min(15000);
                self.pl.karma = (self.pl.karma + 120).min(15000);
                self.sfx_me(sfx::S_GAIN);
                self.news(format!("Thou hast paid what {} owed. The tallyman has folded up his desk, and counted the legs of it, and gone.", name(t)), C_GOOD);
                self.win = Win::None;
                self.touch_ui();
                return;
            }
            (row, Who::Boatman(k)) => {
                let j: usize = row.trim_start_matches("row").parse().unwrap_or(9);
                self.row_to(k, j);
                return;
            }
            _ => return,
        };
        self.say_back(id, s);
    }

    fn row_to(&mut self, k: usize, j: usize) {
        let Some(&(x, y)) = w::DOCKS.get(j).filter(|_| j != k) else {
            return;
        };
        if self.pl.gold < HOP {
            self.msg("Thou hast not so much gold.", C_WARN);
            return;
        }
        if self.foes_near() {
            self.msg("Not with foes at thy heels.", C_WARN);
            return;
        }
        self.pl.gold -= HOP;
        self.sfx_me(sfx::S_SPLASH);
        self.win = Win::None;
        self.dev_tp(x, y - 1);
        self.time += DAY / 24.0;
        self.msg(
            [
                "He rows round the back way, so as not to be shot at from the front. Port Sorrow: rum, tar, and somebody singing the wrong words.",
                "The water goes from grey to green, and there is a smell of flowers a mile out. The Lotus Isle.",
                "The gulls stop, all at once. A grey quay; and somebody on it, writing down that thou hast come. Reckoning.",
                "Beans, on poles, right down to the tide. Halcyon.",
                "He will not come nearer than the shallows. \"I have a face that they remember,\" he says. The Locker.",
                "A long beach, and the ribs of ships along it like a fence. He crosses himself; twice, in two religions. The Drowned Men.",
            ][j],
            C_LORE,
        );
        self.touch_ui();
    }

    // ------------------------------------------------------------- errands

    fn new_task(&mut self, side: u8) -> String {
        let e = &self.sim.economy;
        // (towns that one can come to without a ship of one's own: any)
        let free = |t: &usize| there(*t) && region_of(*t) == 1;
        let mut near: Vec<usize> = (0..TOWNS).filter(free).collect();
        let k = self.rng.range(0, 99) as usize;
        let task = if side == LOTUS {
            match (k % 3, self.sim.powers.held > 0) {
                (0, true) => Task::Free,
                (1, _) => Task::Hunt(HUNT),
                _ => {
                    near.sort_by(|&a, &b| {
                        let q = |t: usize| {
                            e.towns[t].people
                                - e.towns[t].short[GRAIN]
                                - (self.sim.powers.sway[t] == COUNTED) as i32 as f32
                        };
                        q(a).total_cmp(&q(b))
                    });
                    Task::Rice(near[k % 2])
                }
            }
        } else {
            near.retain(|&t| self.sim.powers.sway[t] != COUNTED);
            match (k % 2, near.len()) {
                (0, 1..) => Task::Writ(near[k / 2 % near.len()]),
                _ => {
                    let all: Vec<usize> = (0..TOWNS).filter(free).collect();
                    let a = k % all.len();
                    Task::Audit(
                        all[a],
                        Some(all[(a + 1 + k / 7 % (all.len() - 1)) % all.len()]),
                    )
                }
            }
        };
        if let Task::Rice(t) = task {
            // (she sends ahead, and somebody will be there to take it)
            self.sim.powers.sway[t] = LOTUS;
        }
        self.thrones.task = Some(task);
        self.task_told().unwrap_or_default()
    }
    /// What was asked for, as it would be said again.
    pub fn task_told(&self) -> Option<String> {
        Some(match self.thrones.task.as_ref()? {
            Task::Rice(t) => format!("\"They are short of bread in {}. Take them {LOAVES} loaves; any baker's will do. My envoy will be in the square, under the white flag. It is a small thing. I have never found a large one that worked.\"", name(*t)),
            Task::Hunt(n) => format!("\"There is a beach south of Port Sorrow where the worst of them sleep, and rocks to the north-west. {n} fewer would let a good many ships by. I do not ask it lightly; and I notice that I ask it.\""),
            Task::Free => format!("\"There are {} people in the Locker, between Halcyon and the sunrise. Drive off those who sit by the cage, and open it. Their mothers write to me. I have run out of ways to say soon.\"", self.sim.powers.held),
            Task::Writ(t) => format!("\"A paper, to be nailed up in {}. It says that I have bought what they owe. Read it aloud, if they ask thee to; slowly; it is quite a good paper.\"", name(*t)),
            Task::Audit(a, Some(b)) => format!("\"Two sums that I do not like the look of: {} and {}. Go and stand in the square of each, and count. Thou wilt know what. Everybody always does.\"", name(*a), name(*b)),
            Task::Audit(a, None) => format!("\"One of them is in order. There is still {}.\"", name(*a)),
        })
    }
    /// In a line, for the Chronicle.
    pub fn task_line(&self) -> Option<String> {
        Some(match self.thrones.task.as_ref()? {
            Task::Rice(t) => format!(
                "For the Empress: {LOAVES} loaves to her envoy in {}",
                name(*t)
            ),
            Task::Hunt(n) => format!("For the Empress: {n} pirates fewer, in the Sundered Sea"),
            Task::Free => "For the Empress: open the Locker".into(),
            Task::Writ(t) => format!("For the Emperor: his paper to the square of {}", name(*t)),
            Task::Audit(a, Some(b)) => {
                format!("For the Emperor: count {} and {}", name(*a), name(*b))
            }
            Task::Audit(a, None) => format!("For the Emperor: count {}", name(*a)),
        })
    }
    fn task_done(&mut self) {
        let Some(t) = self.thrones.task.take() else {
            return;
        };
        let lotus = t.of() == LOTUS;
        let k = !lotus as usize;
        self.thrones.deeds[k] += 1;
        let n = self.thrones.deeds[k];
        let gold = if lotus { 140 } else { 260 } + 20 * n.min(8) as i64;
        self.pl.gold += gold;
        let p = &mut self.sim.powers;
        let way = if lotus { 1.0 } else { -1.0 };
        p.stand = (p.stand + 11.0 * way).clamp(-100.0, 100.0);
        p.war = (p.war + 6.0 * way).clamp(-100.0, 100.0);
        self.pl.karma = (self.pl.karma + if lotus { 90 } else { -70 }).clamp(-15000, 15000);
        self.pl.fame = (self.pl.fame + 60).min(15000);
        self.sfx_me(sfx::S_GAIN);
        self.msg(
            &if lotus {
                format!("A white bird comes down with a purse tied to it, and a flower: {gold} gold, from the Empress.")
            } else {
                format!("A clerk is standing behind you. He gives you {gold} gold, and asks you to sign for it. He has the pen ready.")
            },
            C_GOLD,
        );
        if n == 3 {
            self.msg(
                if lotus {
                    "They have begun to call you, on the Lotus Isle, the one who comes. There is a cushion with your name on it."
                } else {
                    "You have been given a page of your own in the Emperor's book. It is an honour. You catch yourself counting the stairs."
                },
                C_GOOD,
            );
        }
        self.hud_ver += 1;
        self.touch_ui();
    }
    /// One of the pirates is down (`game.rs`).
    pub(super) fn corsair_slain(&mut self) {
        self.sim.powers.sea = (self.sim.powers.sea - 1.2).max(0.0);
        if let Some(Task::Hunt(n)) = &mut self.thrones.task {
            *n -= 1;
            let left = *n;
            if left == 0 {
                self.task_done();
            } else {
                self.msg(&format!("({left} more, for the Empress)"), C_SYS);
            }
        }
    }
    /// So many of those in the Locker are let go: home, to where they came
    /// from.
    fn freed(&mut self, n: u32, all: bool) {
        let p = &mut self.sim.powers;
        let n = if all { p.held } else { n.min(p.held) };
        if n == 0 {
            return;
        }
        p.held -= n;
        for t in crate::powers::PORTS {
            let w = &mut self.sim.economy.towns[t];
            w.people = (w.people + 0.006 * n as f32).min(1.0);
        }
        self.sim.powers.stand = (self.sim.powers.stand + 0.6 * n as f32).min(100.0);
        self.pl.karma = (self.pl.karma + 8 * n as i32).min(15000);
        self.pl.fame = (self.pl.fame + 5 * n as i32).min(15000);
        self.news(
            format!("{n} people have gone home from the Locker."),
            C_GOOD,
        );
    }

    // --------------------------------------------------------------- the quay

    /// What lies on it: an item, how many, and what one costs.
    pub fn quay_wares(&self) -> Vec<(usize, u32, i64)> {
        vans::BULK
            .iter()
            .filter_map(|id| {
                let ix = item_idx(id);
                let (g, size) = good_of(&ITEMS[ix])?;
                let n = (self.sim.powers.hold[g] / size) as u32;
                let one = ((ITEMS[ix].price as f32 * CHEAP).ceil() as i64).max(1);
                (n > 0).then_some((ix, n.min(60), one))
            })
            .collect()
    }
    pub(crate) fn quay_cmd(&mut self, what: &str, a: &str, n: i64) {
        self.touch_ui();
        if what == "open" {
            self.win = Win::Quay(a.parse().unwrap_or(0));
            return;
        }
        let Win::Quay(id) = self.win else { return };
        let near = self.find(id).is_some_and(|i| {
            self.throne_who(i) == Some(Who::Fence)
                && self.ents[i].dist(self.ents[0].x, self.ents[0].y) < 6.0
        });
        let ware = self.quay_wares().into_iter().find(|v| ITEMS[v.0].id == a);
        let (true, "buy", Some((ix, have, one))) = (near, what, ware) else {
            return;
        };
        let n = (n.clamp(1, 60) as u32).min(have);
        let cost = one * n as i64;
        if self.pl.gold < cost {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= cost;
        let (g, size) = good_of(&ITEMS[ix]).unwrap();
        self.sim.powers.hold[g] = (self.sim.powers.hold[g] - size * n as f32).max(0.0);
        // (what one buys of them, they go out for again)
        self.sim.powers.sea = (self.sim.powers.sea + 0.004 * cost as f32).min(100.0);
        self.pl.karma = (self.pl.karma - 3).max(-15000);
        self.pl.add(Item::new(ix, n));
        self.sfx_me(sfx::S_COIN);
        let what = Item::new(ix, n).label();
        self.msg(
            &format!("You buy {what} for {cost} gold. There is somebody's name on the crate."),
            C_GOLD,
        );
    }

    // ------------------------------------------------------------ every frame

    pub(super) fn thrones_tick(&mut self, dt: f32) {
        self.thrones.look_t -= dt;
        if self.thrones.look_t > 0.0 {
            return;
        }
        self.thrones.look_t = 0.6;
        let (x, y) = self.ents[0].tile();
        let at = self.map.trade_town(x, y);
        self.envoy_look(at);
        if self.pl.ghost {
            return;
        }
        // an errand that is done by being somewhere
        if let Some(t) = at {
            let (mx, my) = self.map.city_mid(t);
            if (x - mx).abs().max((y - my).abs()) < 11 {
                match self.thrones.task.clone() {
                    Some(Task::Writ(w)) if w == t => {
                        self.sim.powers.sway[t] = COUNTED;
                        self.msg(&format!("You nail up the paper in {}. Somebody reads it aloud. Nobody says anything; a door shuts.", name(t)), C_LORE);
                        self.task_done();
                    }
                    Some(Task::Audit(a, b)) if a == t || b == Some(t) => {
                        self.msg("You stand in the square and count: doors, dogs, people who look away. You write it down.", C_LORE);
                        match (a == t, b) {
                            (true, Some(b)) => self.thrones.task = Some(Task::Audit(b, None)),
                            (false, _) => self.thrones.task = Some(Task::Audit(a, None)),
                            (true, None) => self.task_done(),
                        }
                    }
                    _ => {}
                }
            }
        }
        // the Locker: when nobody is left by it
        let c = w::CAGE_POST;
        if self.sim.powers.held > 0
            && self.map.in_isles(x, y)
            && self.ents[0].dist(c.0 as f32, c.1 as f32) < 2.6
        {
            let kept = self.ents.iter().any(|e| {
                !e.dead
                    && matches!(e.k, EK::Mon(m) if MONS[m].id.starts_with("corsair"))
                    && e.dist(c.0 as f32, c.1 as f32) < 9.0
            });
            if !kept {
                self.sfx_me(sfx::S_CREAK);
                self.msg("The lock is a good one. The hinges are not. They come out blinking, one after another, and each of them shakes your hand; somebody has been teaching them to do it.", C_LORE);
                self.freed(0, true);
                self.sim.powers.sea = (self.sim.powers.sea - 6.0).max(0.0);
                if self.thrones.task == Some(Task::Free) {
                    self.task_done();
                }
            }
        }
    }
    /// Somebody in the square of a town that is one of theirs.
    fn envoy_look(&mut self, at: Option<usize>) {
        let want = at.filter(|&t| {
            let (mx, my) = self.map.city_mid(t);
            self.sim.powers.sway[t] != NOBODY && self.ents[0].dist(mx as f32, my as f32) < NEAR
        });
        let same = self.thrones.envoy == want
            && self.thrones.ents.iter().all(|&id| self.alive(id).is_some())
            && (want.is_some() || self.thrones.ents.is_empty());
        if same {
            return;
        }
        let ids = std::mem::take(&mut self.thrones.ents);
        self.despawn(&ids);
        self.thrones.envoy = None;
        let Some(t) = want else { return };
        let (mx, my) = self.map.city_mid(t);
        let spot = (2..14i32)
            .flat_map(|r| (-r..=r).flat_map(move |a| [(a, r), (r, a), (a, -r), (-r, a)]))
            .map(|(a, b)| (mx + a, my + b))
            .find(|&(x, y)| {
                (-1..=1).all(|a| {
                    let (x, y) = (x + a, y);
                    self.map.passable(x, y)
                        && self.map.obj(x, y) == crate::world::O_NONE
                        && self.map.building_at(x, y).is_none()
                        && self.map.tile(x, y) != crate::world::T_WATER
                        && !self.occupied(x, y, usize::MAX)
                })
            });
        let Some((x, y)) = spot else { return };
        self.thrones.envoy = Some(t);
        let lotus = self.sim.powers.sway[t] == LOTUS;
        let who: [&str; 3] = if lotus {
            [
                "Meenakshi, of the Lotus",
                "a white flag",
                "Brother Anand, with a ladle",
            ]
        } else {
            ["the tallyman", "a grey flag", "a counted man"]
        };
        for (k, (dx, nm)) in [(0, who[0]), (-1, who[1]), (1, who[2])]
            .into_iter()
            .enumerate()
        {
            let id = self.nid();
            let mut e = Ent::new(id, EK::Npc(V_FOLK), nm.into(), x + dx, y, 60);
            e.look = [4, 0, 7][k] + lotus as u32 * 8;
            e.dir8 = 3;
            e.anim.vdir = 3;
            self.ents.push(e);
            self.thrones.ents.push(id);
        }
    }
    /// How the people of a town that is somebody's talk of it.
    pub(super) fn sworn_chatter(&self, x: i32, y: i32) -> Option<&'static [&'static str]> {
        let t = self.map.trade_town(x, y)?;
        match self.sim.powers.sway[t] {
            LOTUS => Some(&[
                "There was rice this morning, and nobody asked me who I was.",
                "They have hung a lamp at the crossroads. One stands about under it, for no reason.",
                "I have a cousin who has seen the Empress. He says that she asked after his knee.",
                "She sent a man who knows about dykes. He knows a GREAT deal about dykes.",
            ]),
            COUNTED => Some(&[
                "I am four thousand one hundred and sixteen. How dost thou do?",
                "It is all quite legal. That is what I keep saying to the children.",
                "He asked me how many eggs. I said six. He LOOKED at me. There were seven.",
                "They have written down the cat.",
                "One mustn't grumble. There is a form for it.",
            ]),
            _ => None,
        }
    }

    // --------------------------------------------------------------- kept

    pub fn thrones_line(&self) -> String {
        let t = match &self.thrones.task {
            None => "-".to_string(),
            Some(Task::Rice(t)) => format!("r{}", economy::kept_as(*t)),
            Some(Task::Hunt(n)) => format!("h{n}"),
            Some(Task::Free) => "f".into(),
            Some(Task::Writ(t)) => format!("w{}", economy::kept_as(*t)),
            Some(Task::Audit(a, b)) => format!(
                "a{}{}",
                economy::kept_as(*a),
                b.map_or(String::new(), |b| format!("+{}", economy::kept_as(b)))
            ),
        };
        format!("{t} {} {}", self.thrones.deeds[0], self.thrones.deeds[1])
    }
    pub fn thrones_from(s: &str) -> Thrones {
        let v: Vec<&str> = s.split(' ').collect();
        let n = |k: usize| v.get(k).and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
        let town = |s: &str| s.parse().ok().map(economy::kept_town).filter(|&t| there(t));
        let t = v.first().copied().unwrap_or("-");
        let (k, rest) = t.split_at(t.len().min(1));
        let task = match k {
            "r" => town(rest).map(Task::Rice),
            "h" => rest
                .parse()
                .ok()
                .filter(|n| (1..=HUNT).contains(n))
                .map(Task::Hunt),
            "f" => Some(Task::Free),
            "w" => town(rest).map(Task::Writ),
            "a" => match rest.split_once('+') {
                Some((a, b)) => town(a).map(|a| Task::Audit(a, town(b))),
                None => town(rest).map(|a| Task::Audit(a, None)),
            },
            _ => None,
        };
        Thrones {
            task,
            deeds: [n(1), n(2)],
            ..Default::default()
        }
    }
    /// `powers`, and what may be done with them from the console.
    pub(super) fn powers_console(&mut self, a: &[&str]) -> String {
        let n = |k: usize| a.get(k).and_then(|x| x.parse::<f32>().ok());
        let p = &mut self.sim.powers;
        match (a.first().copied(), n(1)) {
            (Some("sea"), Some(v)) => p.sea = v.clamp(0.0, 100.0),
            (Some("war"), Some(v)) => p.war = v.clamp(-100.0, 100.0),
            (Some("held"), Some(v)) => p.held = v.clamp(0.0, 40.0) as u32,
            (Some("raid"), _) => {
                let t = a.get(1).and_then(|s| town_named(s)).unwrap_or(economy::KANAK);
                return p.raid(t, &mut self.sim.economy).unwrap_or("! there is trouble there already".into());
            }
            (Some(w @ ("lotus" | "counted" | "nobody")), _) => {
                let Some(t) = a.get(1).and_then(|s| town_named(s)) else {
                    return "! which town? (powers lotus kanakpur)".into();
                };
                p.sway[t] = ["nobody", "lotus", "counted"].iter().position(|x| *x == w).unwrap() as u8;
            }
            (Some("run"), d) => {
                self.time += DAY * d.unwrap_or(1.0).clamp(1.0, 60.0);
                return "so many days on".into();
            }
            (None, _) => {}
            _ => return "! powers [sea N|war N|held N|raid TOWN|lotus TOWN|counted TOWN|nobody TOWN|run DAYS]".into(),
        }
        let p = &self.sim.powers;
        let list = |who: u8| {
            (0..TOWNS)
                .filter(|&t| there(t) && p.sway[t] == who)
                .map(name)
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "the war: {:.0} (-100 the Emperor, 100 the Empress): {}\nthe Empress: {}\nthe Emperor: {}\npirates: {:.0}, {} · {} in the Locker\nthou: {:.0}\nnext {}",
            p.war,
            p.war_word(),
            list(LOTUS),
            list(COUNTED),
            p.sea,
            p.sea_word(),
            p.held,
            p.stand,
            p.foresee(&self.sim.economy)
        )
    }
}

/// A town by the beginning of its name.
fn town_named(q: &str) -> Option<usize> {
    let q = q.to_lowercase();
    (0..TOWNS).filter(|&t| there(t)).find(|&t| {
        (economy::TOWN_NAMES.get(t)).is_some_and(|n| n.to_lowercase().starts_with(&q))
            || name(t)
                .trim_start_matches("the ")
                .to_lowercase()
                .starts_with(&q)
    })
}
impl Task {
    pub fn of(&self) -> u8 {
        match self {
            Task::Rice(_) | Task::Hunt(_) | Task::Free => LOTUS,
            _ => COUNTED,
        }
    }
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    (c.next()).map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{KANAK, TOWN, VILLAGE};

    fn at(g: &mut Game, home: (i32, i32)) -> u32 {
        g.dev_tp(home.0, home.1 + 1);
        g.update(1.0 / 30.0);
        g.ents
            .iter()
            .find(|e| e.home == home && matches!(e.k, EK::Npc(_)))
            .expect("somebody there")
            .id
    }
    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Envoy", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.pl.gold = 5000;
        g.time = DAY * 3.1;
        g.update(1.0 / 30.0);
        g
    }

    #[test]
    fn everybody_of_the_sundered_sea_has_something_to_say() {
        let mut g = game();
        for (home, who) in [
            (w::EMPRESS_POST, Who::Sujavani),
            (w::VANTH_POST, Who::Vanth),
            (w::FATHOM_POST, Who::Fathom),
            (w::FENCE_POST, Who::Fence),
            (w::ELDER_POST, Who::Elder),
        ] {
            let id = at(&mut g, home);
            let i = g.find(id).unwrap();
            assert_eq!(g.throne_who(i), Some(who));
            let (lines, asks) = g.throne_talk(i).unwrap();
            assert!(!lines.is_empty() && !asks.is_empty(), "{who:?}");
            if let Some(p) = g.throne_plate(who) {
                assert!(crate::bake::plates::known(&p), "{p}");
            }
            for (_, c) in asks.iter().filter(|a| {
                a.1.contains(":war:") || a.1.contains(":foe:") || a.1.contains(":home:")
            }) {
                g.ui_cmd(c);
                assert_ne!(g.throne_talk(g.find(id).unwrap()).unwrap().0, lines, "{c}");
            }
        }
        // from quay to quay, and home
        for k in 0..6 {
            let home = w::DOCKS[k];
            let id = at(&mut g, home);
            g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
            let j = (k + 1) % 6;
            g.ui_cmd(&format!("throne:row{j}:{id}"));
            let d = w::DOCKS[j];
            assert!(g.ents[0].dist(d.0 as f32, d.1 as f32) < 6.0, "{k} to {j}");
        }
    }

    #[test]
    fn an_errand_for_the_empress_and_one_for_him() {
        let mut g = game();
        let id = at(&mut g, w::EMPRESS_POST);
        g.ui_cmd(&format!("throne:serve:{id}"));
        assert_eq!(g.thrones.task.as_ref().unwrap().of(), LOTUS);
        g.thrones.task = Some(Task::Rice(VILLAGE));
        g.sim.powers.sway[VILLAGE] = LOTUS;
        let mut h = Game::new(1997);
        h.load(&g.save());
        assert_eq!(h.thrones.task, g.thrones.task);
        let (x, y) = g.map.city_mid(VILLAGE);
        g.dev_tp(x, y);
        for _ in 0..40 {
            g.update(1.0 / 30.0);
        }
        let id = g.thrones.ents[0];
        assert!(g.throne_prop(g.thrones.ents[1]).is_some());
        g.pl.add(Item::new(item_idx("bread"), LOAVES));
        let (x, y) = g.ents[g.find(id).unwrap()].tile();
        g.dev_tp(x, y + 1);
        let gold = g.pl.gold;
        g.ui_cmd(&format!("throne:bread:{id}"));
        assert!(g.thrones.task.is_none() && g.thrones.deeds == [1, 0] && g.pl.gold > gold);
        assert!(g.sim.powers.stand > 0.0);
        // his: a paper, and then the town is bought back
        g.thrones.task = Some(Task::Writ(TOWN));
        g.sim.powers.sway[TOWN] = NOBODY;
        let (x, y) = g.map.city_mid(TOWN);
        g.dev_tp(x, y);
        for _ in 0..60 {
            g.update(1.0 / 30.0);
        }
        assert_eq!(
            (g.sim.powers.sway[TOWN], g.thrones.deeds),
            (COUNTED, [1, 1])
        );
        let id = g.thrones.ents[0];
        let (x, y) = g.ents[g.find(id).unwrap()].tile();
        g.dev_tp(x, y + 1);
        assert!(g.sworn_chatter(x, y).is_some());
        g.ui_cmd(&format!("throne:free:{id}"));
        assert_eq!(g.sim.powers.sway[TOWN], NOBODY);
        for _ in 0..40 {
            g.update(1.0 / 30.0);
        }
        assert!(g.thrones.ents.is_empty(), "he has gone");
    }

    #[test]
    fn the_locker_is_opened_and_the_quay_sells_what_was_somebodys() {
        let mut g = game();
        g.sim.powers.held = 12;
        g.thrones.task = Some(Task::Free);
        let c = w::CAGE_POST;
        g.dev_tp(c.0, c.1 + 1);
        for _ in 0..30 {
            g.update(1.0 / 30.0);
        }
        assert_eq!(g.sim.powers.held, 12, "not while they sit there");
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        for s in &mut g.spawners {
            s.t = 999.0;
        }
        for _ in 0..40 {
            g.update(1.0 / 30.0);
        }
        assert_eq!((g.sim.powers.held, g.thrones.deeds[0]), (0, 1));
        // the quay
        g.sim.powers.raid(KANAK, &mut g.sim.economy);
        let id = at(&mut g, w::FENCE_POST);
        g.ui_cmd(&format!("quay:open:{id}"));
        let v = g.quay_wares();
        assert!(!v.is_empty());
        let (ix, n, one) = v[0];
        assert!(one < ITEMS[ix].price as i64);
        let gold = g.pl.gold;
        let had = g.pl.count(ix);
        g.ui_cmd(&format!("quay:buy:{}:3", ITEMS[ix].id));
        let m = 3.min(n);
        assert_eq!(
            (g.pl.count(ix) - had, gold - g.pl.gold),
            (m, one * m as i64)
        );
        // and the Captain keeps her word
        let id = at(&mut g, w::FATHOM_POST);
        g.sim.powers.sea = 90.0;
        assert!(g.sim.powers.risk(Sim::day(g.time)) > 0.3);
        g.ui_cmd(&format!("throne:pay:{id}"));
        assert_eq!(g.sim.powers.risk(Sim::day(g.time)), 0.0);
        g.corsair_slain();
        assert!(g.sim.powers.sea < 92.0);
    }
}
