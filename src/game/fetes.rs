//! The year's celebrations, and the calendar they stand in.
//!
//! Each is kept in one town for some days of the year, at its own hours: paper
//! lanterns and a dragon in Chang'an, the Carnival of Velaquara, a maypole in
//! spring, a fire at midsummer, the harvest home, and midwinter round a tree;
//! and the Night of Lamps (`feast.rs`) with every full moon. They go by the
//! game's own calendar, and by that of the player's world too, for a year of
//! the game is long: who plays in December finds the tree up.
//!
//! One is set out while the player is near, on the nearest open ground to the
//! middle of its town (`green_of`), and taken in again after; nothing of it is saved
//! but what the player was given. Drawn in `render/fetes.rs`.
use super::*;
use crate::bake::{P_FEAST, P_FETE};
use crate::sim::Sim;
use crate::world::hash;
use std::cell::Cell;
use std::f32::consts::TAU;

pub struct Fete {
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub place: &'static str,
    /// where in the town to begin to look for room
    town: (i32, i32),
    /// the month, and from which day of it to which; none: the full moon
    days: Option<(i32, i32, i32)>,
    hours: (f32, f32),
    text: &'static str,
}
impl Fete {
    /// The middle of its town, or near it.
    pub fn town(&self) -> (i32, i32) {
        self.town
    }
}
pub const LANTERNS: usize = 1;
pub const CARNIVAL: usize = 2;
pub const MAYPOLE: usize = 3;
pub const MIDSUMMER: usize = 4;
pub const HARVEST: usize = 5;
pub const MIDWINTER: usize = 6;
const TOWN: (i32, i32) = (80, 86);
pub const FETES: [Fete; 7] = [
    Fete {
        key: "lamps",
        name: "The Night of Lamps",
        icon: "\u{1fa94}",
        place: "Kanakpur",
        town: feast::STEPS,
        days: None,
        hours: (0.535, 0.93),
        text: "When the moon is full all Kanakpur goes down to the river. Lamps are set upon the water for whoever is far away, or gone; the dancers of the temple and of the Hall of Mirrors dance on the steps together; and rockets go up from a raft.",
    },
    Fete {
        key: "lanterns",
        name: "The Lantern Festival",
        icon: "\u{1f3ee}",
        place: "Chang'an",
        town: (96, 1005),
        days: Some((1, 13, 17)),
        hours: (0.5, 0.93),
        text: "The new year's first full moon, by the old reckoning. A dragon with nine men in it goes round and round until it has caught its tail; lanterns are let go into the sky with a wish on them; and nobody may go home who has not guessed a riddle.",
    },
    Fete {
        key: "carnival",
        name: "Carnival",
        icon: "\u{1f3ad}",
        place: "Velaquara",
        town: (120, 790),
        days: Some((2, 10, 16)),
        hours: (0.2, 0.93),
        text: "Seven days in which nobody in Velaquara is who they are. There are masks to be had, and the plumes of the Scarlet Parrot dance out of doors; and after dark there are rockets over the canals.",
    },
    Fete {
        key: "maypole",
        name: "The Maypole",
        icon: "\u{1f338}",
        place: "the Town",
        town: TOWN,
        days: Some((5, 1, 4)),
        hours: (0.0, 0.52),
        text: "They bring in the may before it is light, and dance the ribbons on to the pole; and then, because somebody always goes the wrong way, they dance them off again.",
    },
    Fete {
        key: "midsummer",
        name: "Midsummer Fire",
        icon: "\u{1f525}",
        place: "Maidenburg",
        town: (214, 122),
        days: Some((6, 20, 24)),
        hours: (0.48, 0.95),
        text: "On the shortest nights Maidenburg burns what it is done with. The bold leap over the fire, for a year's luck; and the wise throw a wreath on it, and whatever they were sorry for goes up with the smoke.",
    },
    Fete {
        key: "harvest",
        name: "Harvest Home",
        icon: "\u{1f33e}",
        place: "the Town",
        town: TOWN,
        days: Some((9, 20, 26)),
        hours: (0.08, 0.72),
        text: "The last sheaf is dressed as a woman and set at the head of the table, and everybody who had a hand in it eats until dark. So does everybody who had not.",
    },
    Fete {
        key: "midwinter",
        name: "Midwinter",
        icon: "\u{1f384}",
        place: "the Town",
        town: TOWN,
        days: Some((12, 20, 31)),
        hours: (0.0, 0.95),
        text: "In the darkest week of the year a fir is brought down from the hills and hung with candles, and they sing to it until the days turn round. There is a gift under it for whoever comes. It is considered very rude to ask who from.",
    },
];

thread_local! {
    /// the month and the day where the player sits; 0 until the page has said
    static TODAY: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
}
pub fn hand_today(month: i32, day: i32) {
    TODAY.with(|t| t.set((month, day)));
}

/// One that is going on.
pub struct Fair {
    pub k: usize,
    /// the middle of it
    pub at: (i32, i32),
    /// who is in it, and the picture of what is no person; the first is whoever
    /// can be spoken to
    pub cast: Vec<(u32, Option<usize>)>,
    posts: Vec<Post>,
    beat: u32,
    next: f32,
    riddle: Option<usize>,
    guessed: bool,
}
impl Fair {
    /// Which of the dancers' sheets is wanted, if any (`bake/revue.rs`).
    pub fn dances(&self) -> Option<usize> {
        (self.k == CARNIVAL).then_some(0)
    }
    /// Those who go round in the ring.
    pub fn ring(&self) -> impl Iterator<Item = u32> + '_ {
        let round = |p: &Post| matches!(p, Post::Ring(..));
        (self.cast.iter().zip(&self.posts)).filter_map(move |(c, p)| round(p).then_some(c.0))
    }
}
/// Where somebody is: so far from the middle, and which way they look; or in a
/// ring, so far round it, so far out and so fast.
#[derive(Clone, Copy)]
enum Post {
    At(f32, f32, f32),
    Ring(f32, f32, f32),
}
use Post::{At, Ring};

type Who = (&'static str, usize, Option<usize>, Post);
fn cast(k: usize, snow: bool) -> Vec<Who> {
    let thing = |n: usize| Some(5 << 8 | (P_FETE + n - 256));
    let garland = Some(5 << 8 | (P_FEAST + 3 - 256));
    let mut v: Vec<Who> = vec![];
    let ring = |v: &mut Vec<Who>, names: &[&'static str], r: f32, w: f32| {
        for (j, name) in names.iter().enumerate() {
            v.push((
                name,
                V_FOLK,
                None,
                Ring(j as f32 / names.len() as f32 * TAU, r, w),
            ));
        }
    };
    let crowd = |v: &mut Vec<Who>, name: &'static str, at: &[(f32, f32)]| {
        for &(x, y) in at {
            v.push((
                name,
                V_FOLK,
                None,
                At(x, y, if y > 0.0 { -1.0 } else { 1.0 }),
            ));
        }
    };
    match k {
        LANTERNS => {
            v.push(("Bao the lantern-seller", V_FOLK, None, At(3.6, 2.6, 1.0)));
            v.push(("Lin, on the great drum", V_FOLK, None, At(-3.8, 0.4, 1.0)));
            v.push(("Old Fu, on the pipa", V_MINSTREL, None, At(-3.8, 1.8, 1.0)));
            v.push(("the dragon", V_FOLK, thing(12), Ring(0.0, 2.7, 0.55)));
            for j in 1..9 {
                v.push((
                    "the dragon",
                    V_FOLK,
                    thing(13),
                    Ring(j as f32 * -0.34, 2.7, 0.55),
                ));
            }
            for x in [-3.0f32, 0.0, 3.0] {
                v.push(("a rack of lanterns", V_FOLK, thing(11), At(x, -3.8, 1.0)));
            }
            crowd(
                &mut v,
                "a townsman",
                &[
                    (-1.6, -3.4),
                    (1.6, -3.4),
                    (4.0, -1.0),
                    (0.4, 4.0),
                    (-2.4, 3.8),
                ],
            );
        }
        CARNIVAL => {
            v.push(("Signora Colomba", V_FOLK, None, At(3.4, 1.4, 1.0)));
            v.push(("Zeca the drummer", V_FOLK, None, At(-3.0, -0.6, 1.0)));
            v.push((
                "Old Nonato, on the lute",
                V_MINSTREL,
                None,
                At(-3.4, 0.8, 1.0),
            ));
            for (j, name) in ["Rosalva", "Iracema", "Celeste"].into_iter().enumerate() {
                v.push((
                    name,
                    V_FOLK,
                    Some(4 << 8 | j),
                    At(j as f32 * 2.0 - 2.0, -1.4, 1.0),
                ));
            }
            for (x, y) in [(-3.6f32, -3.0f32), (3.6, -3.0), (3.8, 3.2)] {
                v.push(("a pole of masks", V_FOLK, thing(14), At(x, y, 1.0)));
            }
            for x in [-2.6f32, 0.0, 2.6] {
                v.push(("a garland", V_FOLK, garland, At(x, -2.6, 1.0)));
            }
            crowd(
                &mut v,
                "somebody in a mask",
                &[
                    (-2.4, 2.4),
                    (-0.8, 3.2),
                    (0.8, 2.6),
                    (2.0, 3.6),
                    (-3.8, 3.4),
                    (0.0, -3.6),
                ],
            );
        }
        MAYPOLE => {
            v.push(("Ellyn, the May Queen", V_FOLK, None, At(3.4, 2.4, 1.0)));
            v.push(("Tam the fiddler", V_MINSTREL, None, At(-3.6, -1.4, 1.0)));
            v.push(("Wat, on the tabor", V_FOLK, None, At(-3.8, 0.0, 1.0)));
            v.push(("the maypole", V_FOLK, thing(0), At(0.0, 0.0, 1.0)));
            ring(
                &mut v,
                &[
                    "Joan", "Hob", "Alys", "Perkin", "Maud", "Dickon", "Cicely", "Wilkin",
                ],
                2.7,
                0.62,
            );
            for (x, y) in [(-3.6f32, -3.6f32), (3.7, -3.4), (3.9, 3.4), (-3.4, 3.6)] {
                v.push(("a basket of may", V_FOLK, thing(16), At(x, y, 1.0)));
            }
            crowd(
                &mut v,
                "a neighbour",
                &[
                    (-3.9, 2.2),
                    (0.2, 4.1),
                    (1.8, 4.0),
                    (3.9, -1.4),
                    (0.6, -4.0),
                ],
            );
        }
        MIDSUMMER => {
            v.push(("Mother Ilse", V_FOLK, None, At(3.3, 2.2, 1.0)));
            v.push(("Veit the piper", V_MINSTREL, None, At(-3.4, 0.6, 1.0)));
            v.push(("Kunz, on the drum", V_FOLK, None, At(-3.4, 1.8, 1.0)));
            v.push(("the midsummer fire", V_FOLK, thing(1), At(0.0, 0.0, 1.0)));
            ring(
                &mut v,
                &[
                    "Greta", "Hans", "Lisbeth", "Jost", "Katrin", "Ulrich", "Anna",
                ],
                2.4,
                0.4,
            );
            crowd(
                &mut v,
                "a townswoman",
                &[(-2.0, -3.3), (0.6, -3.4), (3.3, -1.6), (1.0, 3.4)],
            );
        }
        HARVEST => {
            v.push(("Goodwife Marrow", V_FOLK, None, At(3.2, 2.6, 1.0)));
            v.push(("Tam the fiddler", V_MINSTREL, None, At(-3.7, -2.2, 1.0)));
            v.push(("Wat, on the tabor", V_FOLK, None, At(-3.7, -0.9, 1.0)));
            v.push(("the last sheaf", V_FOLK, thing(5), At(0.0, -1.5, 1.0)));
            ring(
                &mut v,
                &["Joan", "Hob", "Alys", "Perkin", "Maud", "Dickon"],
                1.9,
                0.55,
            );
            for x in [-2.0f32, -1.0, 0.0, 1.0] {
                v.push(("the long table", V_FOLK, thing(6), At(x, 2.8, 1.0)));
            }
            for (x, y) in [(3.6f32, -3.0f32), (-3.7, 3.4), (3.9, 0.6)] {
                v.push(("pumpkins", V_FOLK, thing(7), At(x, y, 1.0)));
            }
            crowd(
                &mut v,
                "a reaper",
                &[(-2.0, 3.9), (-0.6, 3.9), (0.8, 3.9), (-3.2, 2.0)],
            );
        }
        _ => {
            v.push(("Grandfather Hollin", V_FOLK, None, At(3.0, 2.2, 1.0)));
            v.push(("Tam the fiddler", V_MINSTREL, None, At(-3.6, -0.4, 1.0)));
            v.push(("Wat, on the tabor", V_FOLK, None, At(-3.7, 0.8, 1.0)));
            v.push(("the midwinter tree", V_FOLK, thing(8), At(0.0, 0.0, 1.0)));
            ring(
                &mut v,
                &["Joan", "Hob", "Alys", "Perkin", "Maud", "Dickon"],
                2.2,
                0.32,
            );
            for j in 0..5 {
                v.push((
                    "a singer",
                    V_FOLK,
                    None,
                    At(j as f32 * 0.9 - 1.8, 3.7, -1.0),
                ));
            }
            v.push(("gifts", V_FOLK, thing(10), At(3.8, 3.2, 1.0)));
            for (x, y) in [(-2.6f32, -3.0f32), (0.0, -3.2), (2.4, -3.0)] {
                v.push(("a garland", V_FOLK, garland, At(x, y, 1.0)));
            }
            for (x, y) in [(-3.7f32, -3.4f32), (3.6, -3.2), (-3.8, 3.0)] {
                let what = if snow {
                    ("a snowman", 9)
                } else {
                    ("gifts", 10)
                };
                v.push((what.0, V_FOLK, thing(what.1), At(x, y, 1.0)));
            }
            crowd(
                &mut v,
                "a neighbour",
                &[(-1.4, -3.7), (0.4, -3.9), (3.9, -0.8)],
            );
        }
    }
    v
}
/// What is sung or called, and what is said by those who look on.
fn words(k: usize) -> [&'static [&'static str]; 2] {
    match k {
        LANTERNS => [
            &[
                "Round again! It has nearly got it!",
                "The moon has a rabbit in it. Tonight he has company.",
                "Up, up, little fire: thou art lighter than what I wrote on thee.",
            ],
            &[
                "I am the ninth man. I have never seen the head.",
                "What gets bigger the more is taken from it? Do not tell me.",
                "Mine came down on the schoolmaster.",
                "He wished for a son. She wished for some peace.",
            ],
        ],
        CARNIVAL => [
            &[
                "Seven nights, and then ashes; so louder!",
                "Who art thou? No! Do not say!",
            ],
            &[
                "I have been dancing with my own wife. She does not know.",
                "Is that the Doge? It is either the Doge or the baker.",
                "There is confetti in the soup.",
                "I shall be sorry on Wednesday.",
            ],
        ],
        MAYPOLE => [
            &[
                "In and out, and over, and UNDER, Hob!",
                "Winter's away, and the green come in!",
            ],
            &[
                "He goes the wrong way every year. We put him in on purpose.",
                "They were up at four. One can see it.",
                "That is my old ribbon, the blue.",
                "It is unlucky to untangle it before noon.",
            ],
        ],
        MIDSUMMER => [
            &[
                "Burn, old year's chair; burn, old year's care!",
                "The night is so short that it is hardly worth lying down.",
            ],
            &[
                "That was a perfectly good chair.",
                "Jost leapt it last year. He has eyebrows again now.",
                "One throws it in, and one does not look round.",
                "My grandmother leapt it at seventy. Over the ashes; but still.",
            ],
        ],
        HARVEST => [
            &[
                "All is safely gathered in; now who will gather Perkin?",
                "Here's to the sheaf that was last to stand!",
            ],
            &[
                "Pass the bread. No: the OTHER bread.",
                "She is better dressed than I am.",
                "I grew that pumpkin. I should like that to be known.",
                "There is a second table. There is always a second table.",
            ],
        ],
        _ => [
            &[
                "The holly bears a berry; the candle bears a flame...",
                "Dark is the year, and small the light; come in, come in, out of the night!",
                "The days will turn; they always have; sing, and they turn the faster.",
            ],
            &[
                "Somebody has to stand by with a bucket. Tonight it is I.",
                "I know what mine is. I made it, and gave it to her to give me.",
                "They say it is the shortest day. It has not FELT short.",
                "Do not eat the ones on the tree. They are from my mother's time.",
            ],
        ],
    }
}
/// Riddles, their answers, and which of them is right.
const RIDDLES: [(&str, [&str; 3], usize); 5] = [
    ("\"What grows the more is taken away from it?\"", ["A debt", "A hole", "A river"], 1),
    ("\"A thousand soldiers came down from the sky; they stood all night in the field, and at sunrise there was not one.\"", ["Dew", "Stars", "Locusts"], 0),
    ("\"When I am young I am tall; when I am old I am short; and I weep all the time that I live.\"", ["A bamboo", "A widow", "A candle"], 2),
    ("\"It goes round the whole house, and makes no footmark; it looks in at every window.\"", ["The cat", "The sun", "A thief"], 1),
    ("\"Thou hast it; and everybody uses it more than thou dost.\"", ["Thy name", "Thy gate", "Thy money"], 0),
];
const GIFTS: [(&str, u32, &str); 6] = [
    (
        "gingerbread",
        3,
        "Three gingerbread men, in a cloth. One of them has a very worried face.",
    ),
    (
        "healpotion",
        2,
        "Two red bottles, and a scrap of paper: \"For when it is not a feast-day.\"",
    ),
    (
        "rosetea",
        2,
        "Two cups' worth of rose tea. It has come a long way to be here.",
    ),
    (
        "silk",
        1,
        "A bolt of silk, much too good for thee; which is how one can tell that it is a gift.",
    ),
    (
        "mooncake",
        2,
        "Two mooncakes, from Chang'an. Somebody has thought about this.",
    ),
    (
        "bandage",
        12,
        "Bandages. Knitted, by the look of them. It is the thought.",
    ),
];

pub struct Day {
    pub n: i32,
    pub moon: &'static str,
    pub marks: String,
    /// today, a red moon, gone by
    pub flags: u8,
}
pub struct Month {
    pub title: String,
    pub days: Vec<Day>,
}

fn nth(n: i32) -> String {
    let e = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{e}")
}

impl Game {
    // ------------------------------------------------------------ the calendar
    /// Is it kept on this day of the game's own year?
    fn kept_on(&self, k: usize, day: i64) -> bool {
        match FETES[k].days {
            Some((m, a, b)) => {
                let (_, month, d) = self.sim.date(day);
                month == m && (a..=b).contains(&d)
            }
            None => day.rem_euclid(sky::MOON_DAYS) == sky::MOON_DAYS / 2 && !red(day),
        }
    }
    /// By whose reckoning it is kept today: the console's, the game's or that
    /// of the player's own world; 0: not at all.
    fn kept_by(&self, k: usize) -> u8 {
        let day = Sim::day(self.time);
        let (m, d) = TODAY.with(|t| t.get());
        if self.dev.fete == Some(k) || k == 0 && self.dev.feast {
            3
        } else if self.kept_on(k, day) {
            2
        } else {
            FETES[k]
                .days
                .is_some_and(|(n, a, b)| n == m && (a..=b).contains(&d)) as u8
        }
    }
    /// Is it today? (Two that want the same green: the nearer reckoning.)
    pub(super) fn is_day(&self, k: usize) -> bool {
        let by = self.kept_by(k);
        by > 0
            && (1..FETES.len())
                .all(|o| o == k || FETES[o].town != FETES[k].town || self.kept_by(o) < by)
    }
    /// Where it is kept, if it is today.
    pub(super) fn kept_at(&self, k: usize) -> Option<(i32, i32)> {
        self.is_day(k).then(|| self.green_of(k)).flatten()
    }
    fn is_hour(&self, k: usize) -> bool {
        let (a, b) = FETES[k].hours;
        (a..b).contains(&self.hour()) && self.is_day(k)
    }

    /// A month of the calendar, `on` from this one.
    pub(crate) fn month(&self, on: i32) -> Month {
        let today = Sim::day(self.time);
        let (_, _, d) = self.sim.date(today);
        let first = today - (d as i64 - 1) + on as i64 * 30;
        let (y, m, _) = self.sim.date(first);
        let days = (0..30)
            .map(|n| {
                let day = first + n;
                let kept = (0..FETES.len()).filter(|&k| self.kept_on(k, day));
                Day {
                    n: n as i32 + 1,
                    moon: [
                        "\u{1f311}",
                        "\u{1f312}",
                        "\u{1f313}",
                        "\u{1f314}",
                        "\u{1f315}",
                        "\u{1f316}",
                        "\u{1f317}",
                        "\u{1f318}",
                    ][day.rem_euclid(sky::MOON_DAYS) as usize],
                    marks: kept.map(|k| FETES[k].icon).collect(),
                    flags: (day == today) as u8
                        | (red(day) as u8) << 1
                        | ((day < today) as u8) << 2,
                }
            })
            .collect();
        let title = format!("{}, Year {y}", self.sim.months[(m - 1) as usize]);
        Month { title, days }
    }
    /// All of them, the next first: how far off, and whether it is today.
    /// Is a feast kept in town `t` today?
    pub(super) fn fete_in(&self, t: usize) -> bool {
        (0..FETES.len()).any(|k| {
            let (x, y) = FETES[k].town();
            self.is_day(k) && self.map.trade_town(x, y) == Some(t)
        })
    }
    pub(crate) fn fetes_ahead(&self) -> Vec<(usize, String, bool)> {
        let today = Sim::day(self.time);
        let mut v: Vec<(i64, usize)> = (0..FETES.len())
            .map(|k| {
                let n = (0..360).find(|n| self.kept_on(k, today + n)).unwrap_or(360);
                (if self.is_day(k) { 0 } else { n.max(1) }, k)
            })
            .collect();
        v.sort();
        (v.into_iter())
            .map(|(n, k)| {
                let f = &FETES[k];
                let when = match n {
                    0 => "Today".to_string(),
                    1 => "Tomorrow".into(),
                    n => format!("In {n} days"),
                };
                (
                    k,
                    format!("{when} \u{b7} {} \u{b7} {}", f.place, self.fete_dates(k)),
                    n == 0,
                )
            })
            .collect()
    }
    fn fete_dates(&self, k: usize) -> String {
        match FETES[k].days {
            Some((m, a, b)) => {
                let month = &self.sim.months[(m - 1) as usize];
                format!("{} to {} of {month}", nth(a), nth(b.min(30)))
            }
            None => "every full moon".into(),
        }
    }
    /// What the page of one says.
    pub(crate) fn fete_page(&self, k: usize) -> Vec<String> {
        let f = &FETES[k];
        let part = |h: f32| match h {
            h if h < 0.15 => "morning",
            h if h < 0.45 => "noon",
            h if h < 0.6 => "dusk",
            h if h < 0.8 => "nightfall",
            _ => "the small hours",
        };
        let mut v = vec![f.text.to_string()];
        v.push(format!(
            "{}, from {} until {}. Kept {}.",
            cap(f.place),
            part(f.hours.0),
            part(f.hours.1),
            match f.days {
                Some(_) => format!("from the {}", self.fete_dates(k)),
                None => self.fete_dates(k),
            }
        ));
        v.push(if self.is_hour(k) {
            "It is going on now.".into()
        } else if self.is_day(k) {
            format!("It is today, from {}.", part(f.hours.0))
        } else if f.days.is_some() {
            "It is kept on those days of thine own year, too.".into()
        } else {
            "But never when the moon rises red.".into()
        });
        v
    }
    /// The way to where it is kept (for the map).
    pub(crate) fn fete_way(&self, k: usize) -> Option<(String, (i32, i32))> {
        let f = FETES.get(k)?;
        let at = self.green_of(k)?;
        self.way(f.name, at)
    }

    /// The nearest open ground to the middle of the town that has room for it.
    fn green_of(&self, k: usize) -> Option<(i32, i32)> {
        let (x, y) = FETES[k].town;
        if k == 0 {
            return Some((x, y));
        }
        let free = |x: i32, y: i32, l: i32| {
            inb(x, y)
                && self.map.level(x, y) as i32 == l
                && self.map.passable(x, y)
                && self.map.obj(x, y) == 0
                && self.map.building_at(x, y).is_none()
        };
        let room = |x: i32, y: i32, r: i32| {
            inb(x, y) && {
                let l = self.map.level(x, y) as i32;
                (-r..=r).all(|v| (-r..=r).all(|u| free(x + u, y + v, l)))
            }
        };
        (2..=4).rev().find_map(|r| {
            (0i32..26).find_map(|q| {
                (-q..=q)
                    .flat_map(|v| (-q..=q).map(move |u| (u, v)))
                    .filter(|(u, v)| u.abs().max(v.abs()) == q)
                    .map(|(u, v)| (x + u, y + v))
                    .find(|&(x, y)| room(x, y, r))
            })
        })
    }

    // ------------------------------------------------------------ the thing itself
    /// Bring one on, and go to it (the console).
    pub(super) fn fete_begin(&mut self, what: &str) -> String {
        let Some(k) = FETES.iter().position(|f| f.key == what) else {
            let keys: Vec<&str> = FETES.iter().map(|f| f.key).collect();
            return format!("! {}, or off", keys.join(", "));
        };
        (self.dev.feast, self.dev.fete) = (false, Some(k));
        let f = &FETES[k];
        // (an hour at which there is most to be seen)
        let h = [0.6, 0.6, 0.62, 0.15, 0.6, 0.3, 0.6][k];
        self.time = (Sim::day(self.time) as f32 + h) * crate::sim::DAY;
        self.force_weather = Some(sky::Weather::Clear);
        let Some((x, y)) = self.green_of(k) else {
            return format!("! there is no room for it in {}", f.place);
        };
        self.clear_fair();
        let went = self.dev_tp(x + 1, y + 2);
        if went.starts_with('!') {
            return went;
        }
        format!(
            "{}, in {} (festival off: leave them to their own days)",
            f.name, f.place
        )
    }

    fn clear_fair(&mut self) {
        if let Some(f) = self.fair.take() {
            let ids: Vec<u32> = f.cast.iter().map(|c| c.0).collect();
            self.despawn(&ids);
        }
    }

    pub(super) fn fair_tick(&mut self, dt: f32) {
        // (once in a while is enough to look about)
        let look = (self.clock / 0.7).floor() != ((self.clock - dt) / 0.7).floor() && self.created;
        if look {
            self.decked_look();
        }
        if let Some((k, at)) = self.fair.as_ref().map(|f| (f.k, f.at)) {
            let here = self.map.realm(self.ents[0].tile().0, self.ents[0].tile().1);
            let far = self.ents[0].dist(at.0 as f32, at.1 as f32) > 46.0;
            if far || self.map.realm(at.0, at.1) != here || !self.is_hour(k) {
                self.clear_fair();
            } else {
                self.fair_goes(dt);
            }
            return;
        }
        if !look {
            return;
        }
        let clock = self.clock;
        self.wishes.retain(|w| clock - w.2 < RISING);
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        for k in 1..FETES.len() {
            let (x, y) = FETES[k].town;
            if self.map.realm(x, y) != here || !self.is_day(k) {
                continue;
            }
            let Some(at) = self.green_of(k) else {
                continue;
            };
            if self.fair_told != Some(k) {
                self.fair_told = Some(k);
                let f = &FETES[k];
                let to = self.compass_to(at);
                self.msg(
                    &format!(
                        "{} {} is kept in {} today, {to} of here. (Journal: Calendar)",
                        f.icon, f.name, f.place
                    ),
                    C_GOLD,
                );
            }
            if self.is_hour(k) && self.ents[0].dist(at.0 as f32, at.1 as f32) < 36.0 {
                self.fair_set(k, at);
                return;
            }
        }
    }
    fn fair_set(&mut self, k: usize, at: (i32, i32)) {
        let snow = self.sim.season_ix(Sim::day(self.time)) == 3;
        let (mut cast_, mut posts) = (vec![], vec![]);
        for (n, (name, v, prop, post)) in cast(k, snow).into_iter().enumerate() {
            let id = self.nid();
            let mut e = Ent::new(id, EK::Npc(v), name.into(), at.0, at.1, 400);
            e.look = (hash(n as i32, k as i32, 77) * 4096.0) as u32;
            if let At(x, y, dy) = post {
                (e.x, e.y) = (at.0 as f32 + x, at.1 as f32 + y);
                e.home = e.tile();
                e.dir8 = dir8_of(0.0, dy);
                e.anim.vdir = e.dir8;
                // (a thing is drawn as it was made)
                e.anim.face = if prop.is_some_and(|p| p >> 8 == 5) {
                    1.0
                } else {
                    -dy
                };
                e.anim.back = dy < 0.0;
            }
            self.ents.push(e);
            cast_.push((id, prop));
            posts.push(post);
        }
        self.fair = Some(Fair {
            k,
            at,
            cast: cast_,
            posts,
            beat: 0,
            next: 0.5,
            riddle: None,
            guessed: false,
        });
        self.fair_goes(0.0);
    }

    /// Round go those who go round; and the drum, the fiddle and the talk.
    fn fair_goes(&mut self, dt: f32) {
        let clock = self.clock;
        let Some(mut f) = self.fair.take() else {
            return;
        };
        for (n, post) in f.posts.iter().enumerate() {
            let Ring(from, r, w) = *post else {
                continue;
            };
            let Some(i) = self.alive(f.cast[n].0) else {
                continue;
            };
            // (the harvesters go round the sheaf, which stands back)
            let back = if f.k == HARVEST { -1.5 } else { 0.0 };
            let a = from + clock * w;
            let (s, c) = a.sin_cos();
            let d = (-s, c);
            let e = &mut self.ents[i];
            (e.x, e.y) = (f.at.0 as f32 + c * r, f.at.1 as f32 + back + s * r);
            e.home = e.tile();
            e.path.clear();
            e.path.push((e.x.round() as i32, e.y.round() as i32));
            e.dir8 = dir8_of(d.0, d.1);
            e.anim.vdir = e.dir8;
            e.anim.walk += dt * r * w * 4.2;
            if f.cast[n].1.is_some() {
                // (the dragon's head is seen from before or from behind, and
                // either way about)
                e.anim.face = if d.0.abs() > d.1.abs() { 1.0 } else { -1.0 };
                if n == 3 {
                    let away = if d.0.abs() > d.1.abs() { d.0 } else { d.1 } < 0.0;
                    let k = P_FETE + if away { 17 } else { 12 } - 256;
                    f.cast[n].1 = Some(5 << 8 | k);
                }
            } else {
                e.anim.face = if d.0 - d.1 >= 0.0 { 1.0 } else { -1.0 };
                e.anim.back = d.0 + d.1 < 0.0;
            }
        }
        f.next -= dt;
        if f.next <= 0.0 {
            f.next = 0.55;
            let beat = f.beat;
            f.beat = beat.wrapping_add(1);
            let near = |g: &Game, m: usize| {
                (g.alive(f.cast[m].0)).filter(|&i| g.ents[0].dist(g.ents[i].x, g.ents[i].y) < 13.0)
            };
            let drum = if matches!(f.k, LANTERNS | CARNIVAL) {
                1
            } else {
                2
            };
            if beat % 4 != 3 {
                if let Some(i) = near(self, drum) {
                    self.sfx_at(sfx::S_DRUM, i);
                    self.ents[i].anim.ready = 1.0;
                }
            }
            if beat % 8 == 0 {
                if let Some(i) = near(self, 3 - drum) {
                    self.sfx_at(sfx::S_LUTE, i);
                }
            }
            let [sung, said] = words(f.k);
            if beat % 28 == 6 {
                let line = sung[(beat / 28) as usize % sung.len()];
                if let Some(i) = near(self, 3 - drum) {
                    self.ents[i].talk(line, 0xffd870ff);
                }
            }
            if beat % 28 == 20 {
                let folk: Vec<usize> = (3..f.cast.len())
                    .filter(|&m| f.cast[m].1.is_none())
                    .collect();
                let (m, line) = (*self.rng.pick(&folk), *self.rng.pick(said));
                if let Some(i) = near(self, m) {
                    self.ents[i].talk(line, 0xf0ead8ff);
                }
            }
        }
        self.fair = Some(f);
    }
    /// Rockets, at Carnival and at midwinter, when it is dark enough.
    pub(super) fn fair_rockets(&self) -> Option<(f32, f32)> {
        let f = self.fair.as_ref()?;
        let dark = (0.57..0.9).contains(&self.hour());
        (dark && matches!(f.k, CARNIVAL | MIDWINTER))
            .then_some((f.at.0 as f32 + 5.0, f.at.1 as f32 + 5.0))
    }
    /// The lanterns in the sky over Chang'an: where they were let go, how far
    /// up they are (0 to 1), and which.
    pub fn lanterns_up(&self) -> Vec<(f32, f32, f32, i32)> {
        let Some(f) = self.fair.as_ref().filter(|f| f.k == LANTERNS) else {
            return vec![];
        };
        let clock = self.clock;
        let mut v: Vec<(f32, f32, f32, i32)> = (0..26)
            .map(|i| {
                let r = |k: u32| hash(i, 11, k);
                let u = (clock / RISING + r(1)).fract();
                (
                    f.at.0 as f32 + r(2) * 18.0 - 9.0,
                    f.at.1 as f32 + r(3) * 18.0 - 7.0,
                    u,
                    i,
                )
            })
            .collect();
        v.extend(
            self.wishes
                .iter()
                .map(|w| (w.0, w.1, ((clock - w.2) / RISING).min(1.0), 99)),
        );
        v
    }

    // ------------------------------------------------------------ to be spoken to
    /// What whoever keeps it says, and what may be answered.
    pub fn fair_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let f = self.fair.as_ref()?;
        if f.cast.first()?.0 != id {
            return None;
        }
        let had = self.pl.fairing == Some((f.k, Sim::day(self.time)));
        let ask = |l: &str, w: &str| (l.to_string(), format!("fair:{id}:{w}"));
        if let Some(r) = f.riddle {
            let (q, answers, _) = RIDDLES[r];
            let v = answers.iter().enumerate();
            return Some((
                vec![q.into()],
                v.map(|(n, a)| ask(a, &format!("r{n}"))).collect(),
            ));
        }
        let (says, mut asks) = match f.k {
            LANTERNS => (
                "\"A lantern for a wish! Write it small; it has to be carried.\"",
                vec![ask("A lantern, and a wish \u{b7} 2 gp", "wish")],
            ),
            CARNIVAL => (
                "\"Thou art going about in thine own FACE? In this week? Come here.\"",
                vec![ask("A mask \u{b7} 15 gp", "mask")],
            ),
            MAYPOLE => (
                "\"Good morrow, and a green one! Take hands, or get out of the way of them.\"",
                vec![ask("A flower for thy hair \u{b7} 3 gp", "flower")],
            ),
            MIDSUMMER => (
                "\"Over it, or into it, my dear? Not thyself. A wreath.\"",
                vec![
                    ask("Throw a wreath on, for an old sorrow \u{b7} 2 gp", "wreath"),
                    ask("Leap over the fire", "leap"),
                ],
            ),
            HARVEST => (
                "\"Sit, sit! There is room. There is always room. Perkin, shift.\"",
                vec![],
            ),
            _ => (
                "\"Come in to the light. Thou hast snow on thee, or else it is flour.\"",
                vec![
                    ask("Gingerbread \u{b7} 6 gp", "ginger"),
                    ask("Something for those who have nothing \u{b7} 10 gp", "give"),
                ],
            ),
        };
        if !had {
            match f.k {
                LANTERNS => asks.push(ask("Ask me a riddle", "riddle")),
                CARNIVAL => asks.push(ask("Dance", "join")),
                MAYPOLE => asks.push(ask("Take a ribbon", "join")),
                HARVEST => asks.push(ask("Sit down and eat", "join")),
                MIDWINTER => asks.insert(0, ask("Is there a gift for me?", "gift")),
                _ => {}
            }
        }
        if f.k == HARVEST && !f.guessed {
            for (n, w) in ["thirty", "forty", "fifty"].into_iter().enumerate() {
                asks.push(ask(
                    &format!("The great pumpkin weighs {w} pounds \u{b7} 2 gp"),
                    &format!("g{n}"),
                ));
            }
        }
        Some((vec![says.into()], asks))
    }

    pub(crate) fn fair_cmd(&mut self, id: u32, what: &str) {
        let day = Sim::day(self.time);
        let Some((_, asks)) = self.fair_talk(id).filter(|_| !self.pl.ghost) else {
            self.win = Win::None;
            return;
        };
        // (only what was offered)
        let cmd = format!("fair:{id}:{what}");
        if !asks.iter().any(|a| a.1 == cmd) {
            return;
        }
        let k = self.fair.as_ref().unwrap().k;
        let cost = match what {
            "wish" | "wreath" | "g0" | "g1" | "g2" => 2,
            "mask" => 15,
            "flower" => 3,
            "ginger" => 6,
            "give" => 10,
            _ => 0,
        };
        if self.pl.gold < cost {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= cost;
        if cost > 0 {
            self.sfx_me(sfx::S_COIN);
        }
        let item = |g: &mut Game, id: &str, n: u32| g.pl.add(Item::new(item_idx(id), n));
        let mut open = false;
        let line: String = match what {
            "wish" => {
                let (x, y) = (self.ents[0].x, self.ents[0].y);
                self.wishes.push((x, y, self.clock));
                if self.wishes.len() > 9 {
                    self.wishes.remove(0);
                }
                self.pl.karma += 5;
                "It does not want to go; and then it does. It goes up past the eaves, and past the drum tower, until it is one of the others.".into()
            }
            "riddle" => {
                let f = self.fair.as_mut().unwrap();
                f.riddle = Some(day.rem_euclid(RIDDLES.len() as i64) as usize);
                open = true;
                String::new()
            }
            "r0" | "r1" | "r2" => {
                let r = self.fair.as_mut().unwrap().riddle.take().unwrap();
                self.pl.fairing = Some((k, day));
                if what[1..].parse() == Ok(RIDDLES[r].2) {
                    item(self, "mooncake", 2);
                    self.pl.fame += 5;
                    "\"HA!\" says Bao. \"There is one every year.\" And he gives thee two mooncakes, as one pays a debt.".into()
                } else {
                    "Bao is so pleased that he has to hold on to the rack. \"No,\" he says. \"No. Oh, dear. Come back tomorrow; I have worse ones.\"".into()
                }
            }
            "mask" => {
                item(self, "mask", 1);
                "She holds up one, and another, and looks at thee through each of them. \"That one,\" says Signora Colomba. \"Now nobody knows thee; so behave as if they did not.\"".into()
            }
            "flower" => {
                item(self, "hairflower", 1);
                "She puts it in for thee, and stands back; and moves it a very little to the left."
                    .into()
            }
            "ginger" => {
                item(self, "gingerbread", 1);
                "It is still warm. He is smiling. He does not know.".into()
            }
            "give" => {
                self.pl.karma += 40;
                "He puts it in the other box, that has no ribbon on it. \"That is the one that matters,\" says Grandfather Hollin. \"We go round with it when it is dark, so as not to be thanked.\"".into()
            }
            "wreath" => {
                self.pl.karma += 10;
                "It catches at the edge, and goes round, like a thing that has been read. Thou dost not say what it was. Nobody asks; they have each of them got one.".into()
            }
            "leap" => {
                if self.rng.chance(0.7) {
                    if self.pl.fairing != Some((k, day)) {
                        self.pl.fame += 10;
                    }
                    self.pl.fairing = Some((k, day));
                    "Thou runnest, and it is all gold, and then it is behind thee. They are cheering. One of thy boots is smoking a little. A year's luck!".into()
                } else {
                    let p = self.pm();
                    p.hp = (p.hp - 4).max(1);
                    self.sfx_me(sfx::S_HURT);
                    "Over! Or very nearly. \"Sit in the horse-trough, dear,\" says Mother Ilse. \"They all do.\"".into()
                }
            }
            "join" => {
                self.pl.fairing = Some((k, day));
                let p = self.pm();
                (p.hp, p.mana) = (p.mhp, p.mmana);
                match k {
                    CARNIVAL => {
                        self.pl.fame += 5;
                        "Somebody has thee by one hand, and somebody by the other. By the time that thou art put down again it is a good deal later, and thou hast a feather in thy mouth.".into()
                    }
                    MAYPOLE => {
                        "In, and out, and over, and under Hob. Thine is the green one. When it is done there is a plait all down the pole; with one mistake in it, and everybody is looking at Hob.".into()
                    }
                    _ => {
                        item(self, "bread", 2);
                        "There is a pie; and there is a thing that turns out to be another pie. When thou canst not any more, somebody fills thy pockets.".to_string()
                    }
                }
            }
            "gift" => {
                self.pl.fairing = Some((k, day));
                let n = (hash(day as i32, self.seed as i32, 24) * GIFTS.len() as f32) as usize;
                let (id, n, line) = GIFTS[n.min(GIFTS.len() - 1)];
                item(self, id, n);
                format!("\"There is one with thy name on it,\" says Grandfather Hollin. \"There generally is.\" {line}")
            }
            _ => {
                self.fair.as_mut().unwrap().guessed = true;
                let right = (hash(day as i32, 5, 9) * 3.0) as usize;
                let weighs = [31, 42, 49][right.min(2)];
                if what[1..].parse() == Ok(right) {
                    self.pl.gold += 10;
                    format!("It takes two of them to get it on to the scale. \"{weighs}!\" says Goodwife Marrow; and she counts ten gold into thy hand. \"He has been telling it that it was more.\"")
                } else {
                    format!("It takes two of them to get it on to the scale. \"{weighs},\" says Goodwife Marrow, kindly. \"It is all in the walls.\"")
                }
            }
        };
        if open {
            self.win = Win::Ctx(id);
            if let Some(i) = self.alive(id) {
                let q = self.fair_talk(id).map_or(String::new(), |t| t.0[0].clone());
                self.ents[i].talk(q.trim_matches('"'), 0xffd870ff);
            }
        } else {
            self.msg(&line, C_GOLD);
            self.win = Win::None;
        }
        self.touch_ui();
    }
}
/// seconds that a lantern is in the sky
const RISING: f32 = 44.0;
/// Does the moon rise red that day?
fn red(day: i64) -> bool {
    day.rem_euclid(bloodmoon::BLOOD_EVERY) == bloodmoon::BLOOD_EVERY - 1
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    fn game(seed: u32) -> Game {
        let plan = include_str!("../../web/studio/plan.txt");
        assert_eq!(studio::hand_plan(plan, false), "");
        let mut g = Game::new(seed);
        studio::hand_plan("", false);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g
    }
    fn run(g: &mut Game, s: f32) {
        for _ in 0..(s * 30.0) as usize {
            g.update(1.0 / 30.0);
        }
    }

    #[test]
    fn every_celebration_is_kept_in_its_town() {
        for seed in [640, 1997] {
            let mut g = game(seed);
            for k in 1..FETES.len() {
                let r = g.console(&format!("festival {}", FETES[k].key));
                assert!(!r.starts_with('!'), "{seed}: {r}");
                run(&mut g, 2.0);
                let f = g
                    .fair
                    .as_ref()
                    .unwrap_or_else(|| panic!("{seed}: {}", FETES[k].name));
                assert_eq!(f.k, k);
                let (at, ids) = (f.at, f.cast.iter().map(|c| c.0).collect::<Vec<_>>());
                assert!(ids.iter().all(|&i| g.in_show(i) && g.alive(i).is_some()));
                // all of them on ground that one can stand on
                for &id in &ids {
                    let e = &g.ents[g.alive(id).unwrap()];
                    assert!(
                        e.dist(at.0 as f32, at.1 as f32) < 6.5,
                        "{}: {}",
                        FETES[k].key,
                        e.name
                    );
                }
                // whoever is spoken to has something to give or to sell, and
                // it is had once in a day
                let own = ["riddle", "join", "gift"];
                g.pl.gold = 100;
                let before = g.pl.pack.iter().map(|i| i.qty).sum::<u32>() as i64 * 100
                    + g.pl.karma as i64
                    + g.pl.fame as i64;
                for _ in 0..12 {
                    let (says, asks) = g.fair_talk(ids[0]).unwrap();
                    assert!(!says[0].is_empty());
                    // (what is had once in a day, before what can be bought)
                    let once = asks.iter().find(|a| own.iter().any(|o| a.1.ends_with(o)));
                    let Some(a) = once.or(asks.last()) else {
                        break;
                    };
                    g.ui_cmd(&a.1.clone());
                    assert!(g.pl.gold >= 0);
                }
                let after = g.pl.pack.iter().map(|i| i.qty).sum::<u32>() as i64 * 100
                    + g.pl.karma as i64
                    + g.pl.fame as i64;
                assert!(after > before, "{}", FETES[k].key);
                let left = g.fair_talk(ids[0]).unwrap().1;
                assert!(
                    k == MIDSUMMER || !left.iter().any(|a| own.iter().any(|o| a.1.ends_with(o)))
                );
                run(&mut g, 1.0);
                // and it is gone with its hour
                g.console("festival off");
                run(&mut g, 1.0);
                assert!(
                    g.fair.is_none() && ids.iter().all(|&i| g.alive(i).is_none()),
                    "{}",
                    FETES[k].key
                );
            }
        }
    }

    #[test]
    fn the_calendar_says_when() {
        let mut g = game(640);
        g.time = 0.3 * DAY;
        // the first of January: the lanterns in twelve days, and so on round
        let v = g.fetes_ahead();
        assert_eq!(
            v.iter().map(|f| f.0).collect::<Vec<_>>(),
            [0, 1, 2, 3, 4, 5, 6]
        );
        assert!(v[1].1.starts_with("In 12 days"), "{}", v[1].1);
        assert!(v[1].1.contains("13th to 17th of January") && v.iter().all(|f| !f.2));
        let m = g.month(0);
        assert_eq!((m.title.as_str(), m.days.len()), ("January, Year 1", 30));
        assert_eq!((m.days[0].flags, m.days[6].flags), (1, 2));
        assert!(
            m.days[14].marks.contains(FETES[1].icon) && m.days[4].marks.contains(FETES[0].icon)
        );
        assert!(g.month(11).days[24].marks.contains(FETES[MIDWINTER].icon));
        // by the world's own year
        g.time = 22.3 * DAY;
        assert!(!g.is_day(MIDWINTER));
        hand_today(12, 24);
        assert!(g.is_day(MIDWINTER) && g.fetes_ahead().iter().any(|f| f.0 == MIDWINTER && f.2));
        // (but the game's own comes first, where both want the green)
        g.time = (30.0 * 4.0 + 1.3) * DAY;
        assert!(g.is_day(MAYPOLE) && !g.is_day(MIDWINTER));
        hand_today(0, 0);
        for on in [0, 3, 11] {
            g.win = Win::Calendar(on);
            let j = g.ui_json();
            assert!(j.contains("\"grid\":{") && j.contains("Harvest Home"));
        }
        for k in 0..FETES.len() {
            g.ui_cmd(&format!("fete:{k}"));
            assert_eq!(g.win, Win::Fete(k));
            assert!(g.ui_json().contains(&format!("fete:{k}")));
            assert!(crate::bake::plates::plate(&format!("fete:{k}")).is_some());
            // and the way there can be put on the map
            g.ui_cmd(&format!("seek:{}", 60000 + k));
            assert!(g.sought().is_some(), "{k}");
            g.ui_cmd(&format!("seek:{}", 60000 + k));
            assert!(g.sought().is_none());
        }
        assert!(g.console("calendar").lines().count() == 7);
    }
}
