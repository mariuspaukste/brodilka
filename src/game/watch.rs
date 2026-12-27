//! The night watch: the other side of `thieves.rs`.
//!
//! Any guard in a town takes one on, and so does Captain Ashlar at Duskhold;
//! only not one who is of the thieves' trade. From then on, of a night, there
//! is a round to walk: five watch-lamps about the town, that have gone out,
//! to be lit one after another. The next is a gold dot on the radar. On the
//! way there is what there is by night: a door left open, somebody who cannot
//! find his house, and, oftener than not, a thief. Then the pay, by how
//! prompt one was and what one saw to.
//!
//! After three rounds one is given a whistle, which stops a thief in his
//! tracks for a moment; and the pay goes up with the rounds. How many they
//! are is saved, and whom one has caught; the round under way is not.
use super::*;
use crate::sim::Sim;

pub const POSTS: usize = 5;
/// how long a prompt round takes, in seconds
const PROMPT: f32 = 200.0;
/// from so many rounds on one has a whistle
pub const WHISTLE: u32 = 3;
const C_WATCH: u32 = 0xffe0a0ff;
const LOST: &str = "somebody who cannot find his house";

#[derive(Clone, Debug)]
pub struct Round {
    pub posts: Vec<(i32, i32)>,
    pub lit: usize,
    t: f32,
    /// what has been seen to on the way, in gold
    extra: i64,
    /// a door left open: the step before it
    pub ajar: Option<(i32, i32)>,
    /// one to be sent home: who, and once told, the door he makes for
    lost: Option<(u32, Option<(i32, i32)>)>,
    thief: bool,
}

#[derive(Default)]
pub struct Watch {
    pub joined: bool,
    pub rounds: u32,
    pub caught: u32,
    pub last: i64,
    pub round: Option<Round>,
    whistled: u32,
}

impl Game {
    /// One who has lost his way, and is nobody's townsman to put to bed.
    pub fn is_lost_soul(&self, id: u32) -> bool {
        (self.watch.round.as_ref())
            .and_then(|r| r.lost)
            .is_some_and(|l| l.0 == id)
    }
    /// Where the gold dots are on the radar: what is to be come to just now.
    pub fn night_marks(&self) -> Vec<(i32, i32)> {
        let mut v = vec![];
        if let Some(r) = &self.watch.round {
            v.extend(r.posts.get(r.lit));
            v.extend(r.ajar);
        }
        if let Some(j) = &self.thieves.job {
            v.push(j.door);
        }
        if let Some(i) = self.thieves.nobody.and_then(|id| self.find(id)) {
            v.push(self.ents[i].tile());
        }
        v
    }
    fn gives_rounds(&self, i: usize) -> bool {
        let e = &self.ents[i];
        matches!(e.k, EK::Npc(V_GUARD)) && self.info(i).is_none_or(|f| f.name.is_empty())
            || e.name.starts_with("Captain Ashlar")
    }

    /// What there is to say to a guard about it.
    pub fn watch_asks(&self, i: usize) -> Vec<(String, String)> {
        let id = self.ents[i].id;
        let ask = |l: &str, c: &str| (l.to_string(), format!("watch:{c}:{id}"));
        if self.is_lost_soul(id) {
            return vec![ask("That is thy house, over there", "home")];
        }
        if !self.gives_rounds(i) || self.pl.ghost {
            return vec![];
        }
        let w = &self.watch;
        if !w.joined {
            return vec![ask("I would walk with the night watch", "join")];
        }
        let mut v = vec![];
        if w.round.is_none() && w.last != Sim::day(self.time) {
            v.push(ask("What is my round tonight?", "round"));
        }
        v.push(ask("I am done with the watch", "quit"));
        v
    }

    pub(crate) fn watch_cmd(&mut self, what: &str, id: u32) {
        let Some(i) = self.find(id) else { return };
        let cmd = format!("watch:{what}:{id}");
        if !self.watch_asks(i).iter().any(|a| a.1 == cmd)
            || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0
        {
            return;
        }
        self.win = Win::None;
        self.touch_ui();
        let line = match what {
            "join" if self.thieves.joined => {
                "Thou walkest on the side of thy foot. I know who teaches that. Give it up first."
            }
            "join" => {
                self.watch.joined = true;
                self.watch.last = -1;
                self.msg(
                    "You are of the night watch. After the bell, about eleven, ask any guard for your round.",
                    C_GOOD,
                );
                "Canst thou stay awake? That is most of it. Good. Come to me after the bell."
            }
            "quit" => {
                self.end_round();
                self.watch.joined = false;
                self.msg("You are out of the watch.", C_SYS);
                "Go and sleep, then. Somebody should."
            }
            "home" => {
                let to = self.lost_home(i);
                if let Some(l) = self.watch.round.as_mut().and_then(|r| r.lost.as_mut()) {
                    l.1 = to;
                }
                self.saw_to(12, "He goes home, holding on to the wall.");
                if to.is_none() {
                    self.despawn(&[id]);
                    return;
                }
                "So it IS. They have moved it."
            }
            _ => {
                if self.blood_moon_day() {
                    "Tonight? Look at the MOON. Tonight we are all indoors."
                } else if !self.small_hours() {
                    "It is light yet. Come back after the bell; about eleven."
                } else if self.begin_round() {
                    "Five lamps, and they have all gone out. Light them. And keep thine eyes open."
                } else {
                    "It is quiet here. There is nothing to walk round."
                }
            }
        };
        self.ents[i].talk(line, C_WATCH);
    }
    fn lost_home(&mut self, i: usize) -> Option<(i32, i32)> {
        let (x, y) = self.ents[i].tile();
        let mut near: Vec<(i32, (i32, i32))> = (self.map.doors.iter())
            .map(|&d| ((d % W as usize) as i32, (d / W as usize) as i32))
            .map(|d| ((d.0 - x).abs().max((d.1 - y).abs()), d))
            .filter(|d| d.0 < 16)
            .collect();
        near.sort();
        let id = self.ents[i].id;
        near.into_iter()
            .take(4)
            .map(|d| d.1)
            .find(|&d| self.send_to(id, d, 1))
    }

    /// Five lamps about the town, each to be walked to from the last.
    pub(super) fn begin_round(&mut self) -> bool {
        let start = self.ents[0].tile();
        let mut posts: Vec<(i32, i32)> = vec![];
        let mut from = start;
        for _ in 0..200 {
            if posts.len() == POSTS {
                break;
            }
            let Some(t) = self.street_spot(from, 7, 13) else {
                continue;
            };
            let off = |a: (i32, i32)| (a.0 - t.0).abs().max((a.1 - t.1).abs());
            if off(start) > 26
                || !self.map.guarded(t.0, t.1)
                || posts.iter().any(|&p| off(p) < 6)
                || !DIRS.iter().all(|d| self.map.passable(t.0 + d.0, t.1 + d.1))
                // (nor behind a house, where it would not be seen)
                || [(2, 2), (3, 3), (3, 1), (1, 3)]
                    .iter()
                    .any(|d| self.map.building_at(t.0 + d.0, t.1 + d.1).is_some())
            {
                continue;
            }
            let w = self.walker(0);
            let way = (self.map).find_path_as(from.0, from.1, t.0, t.1, 1, w);
            if way.is_some_and(|w| w.len() < 40) {
                posts.push(t);
                from = t;
            }
        }
        if posts.len() < POSTS {
            return false;
        }
        self.watch.round = Some(Round {
            posts,
            lit: 0,
            t: 0.0,
            extra: 0,
            ajar: None,
            lost: None,
            thief: false,
        });
        self.watch.whistled = 0;
        self.next_post();
        true
    }
    fn next_post(&mut self) {
        let Some(r) = &self.watch.round else { return };
        let Some(&t) = r.posts.get(r.lit) else { return };
        let n = r.posts.len() - r.lit;
        let way = self.compass_to(t);
        self.msg(
            &match n {
                1 => format!("One more lamp, to the {way}."),
                _ => format!(
                    "{n} lamps to light. The next is to the {way}: a gold dot on the radar."
                ),
            },
            C_LORE,
        );
    }
    /// Something is put right, and is worth so much.
    fn saw_to(&mut self, gold: i64, line: &str) {
        if let Some(r) = &mut self.watch.round {
            r.extra += gold;
            self.pl.karma = (self.pl.karma + 10).min(15000);
            self.msg(line, C_GOOD);
        }
    }
    fn end_round(&mut self) {
        if let Some(r) = self.watch.round.take() {
            if let Some((id, _)) = r.lost {
                self.despawn(&[id]);
            }
        }
    }

    pub(super) fn watch_tick(&mut self, dt: f32) {
        let Some(mut r) = self.watch.round.take() else {
            return;
        };
        r.t += dt;
        let me = self.ents[0].tile();
        let near = |t: (i32, i32), d: i32| (t.0 - me.0).abs().max((t.1 - me.1).abs()) <= d;
        let far = !near(r.posts[0], 70);
        if !self.small_hours() || far || self.pl.ghost {
            self.watch.round = Some(r);
            self.end_round();
            if !self.pl.ghost {
                self.msg("The round is over, and was not walked to the end. There is no pay for half a night.", C_WARN);
            }
            return;
        }
        // he who was told where he lives
        if let Some((id, Some(to))) = r.lost {
            match self.find(id) {
                Some(i) => {
                    self.move_ent(i, 1.5, dt);
                    let e = &self.ents[i];
                    let there = e.tile();
                    if e.path.is_empty() || (there.0 - to.0).abs().max((there.1 - to.1).abs()) <= 1
                    {
                        self.despawn(&[id]);
                        r.lost = None;
                    }
                }
                None => r.lost = None,
            }
        }
        if self.in_scene() || self.ents[0].fl != 0 {
            self.watch.round = Some(r);
            return;
        }
        if let Some(t) = r.ajar.filter(|&t| near(t, 1)) {
            r.ajar = None;
            self.watch.round = Some(r);
            self.sfx(sfx::S_DOOR, t.0 as f32, t.1 as f32);
            self.saw_to(
                10,
                "You pull the door to, and try the latch. Nobody has woken.",
            );
            return;
        }
        // a lamp
        let Some(&t) = r.posts.get(r.lit).filter(|&&t| near(t, 1)) else {
            self.watch.round = Some(r);
            return;
        };
        r.lit += 1;
        self.sfx(sfx::S_GAIN, t.0 as f32, t.1 as f32);
        if r.lit < r.posts.len() {
            self.watch.round = Some(r);
            self.on_the_way(t);
            self.next_post();
            return;
        }
        // and that is all of them
        self.watch.rounds += 1;
        self.watch.last = Sim::day(self.time);
        let n = self.watch.rounds;
        let prompt = r.t <= PROMPT;
        let wage = 35 + 4 * n.min(15) as i64;
        let pay = if prompt { wage } else { wage * 2 / 3 } + r.extra;
        self.pl.gold += pay;
        self.pl.karma = (self.pl.karma + 40).min(15000);
        self.pl.fame = (self.pl.fame + 10).min(15000);
        self.watch.round = Some(r);
        self.end_round();
        self.ents[0].talk("All's WELL!", C_WATCH);
        self.sfx_me(sfx::S_COIN);
        let how = if prompt {
            "Five lamps lit, and in good time"
        } else {
            "Five lamps lit, though they were a long while about it"
        };
        self.msg(&format!("{how}. The watch pays {pay} gold."), C_GOLD);
        if n == WHISTLE {
            self.msg("After three rounds you are given a whistle. Blow it at a thief who runs, and he will stop to look round.", C_GOOD);
        }
        self.hud_ver += 1;
        self.touch_ui();
    }

    /// What there is between one lamp and the next.
    fn on_the_way(&mut self, at: (i32, i32)) {
        let Some(r) = &self.watch.round else { return };
        let (thief, busy) = (r.thief, r.ajar.is_some() || r.lost.is_some());
        if !thief && self.thieves.prowl.is_none() && self.rng.chance(0.4) && self.prowl_begin() {
            if let Some(r) = &mut self.watch.round {
                r.thief = true;
            }
            return;
        }
        if busy {
            return;
        }
        if self.rng.chance(0.5) {
            // a door, and a light falling out of it
            let mut near: Vec<(i32, i32)> = (self.map.doors.iter())
                .map(|&d| ((d % W as usize) as i32, (d / W as usize) as i32))
                .filter(|d| (d.0 - at.0).abs().max((d.1 - at.1).abs()) < 12)
                .map(|d| (d.0, d.1 + 1))
                .filter(|d| self.map.passable(d.0, d.1) && self.map.building_at(d.0, d.1).is_none())
                .collect();
            near.sort();
            if !near.is_empty() {
                let t = *self.rng.pick(&near);
                if let Some(r) = &mut self.watch.round {
                    r.ajar = Some(t);
                }
                let way = self.compass_to(t);
                self.msg(
                    &format!("A door stands open, to the {way}, with a light in it. Pull it to."),
                    C_LORE,
                );
            }
        } else if let Some(t) = self.street_spot(at, 3, 7) {
            let id = self.a_thief(LOST, t);
            if let Some(i) = self.find(id) {
                self.ents[i].talk("This was HERE this morning.", 0xffffffff);
            }
            if let Some(r) = &mut self.watch.round {
                r.lost = Some((id, None));
            }
            let way = self.compass_to(t);
            self.msg(
                &format!("Somebody is arguing with a wall, to the {way}. Tell him where he lives."),
                C_LORE,
            );
        }
    }

    /// What he says when come to, who is lost.
    pub(super) fn lost_says(&self, id: u32) -> Option<String> {
        self.is_lost_soul(id).then(|| {
            [
                "I have been round it twice. There is no door in it at ALL.",
                "Good evening, officer. Art thou a house?",
                "I live at the one with the roof.",
            ][id as usize % 3]
                .to_string()
        })
    }
    /// A thief is handed over by one of the watch: what that is worth more.
    pub(super) fn watch_bounty(&mut self) -> i64 {
        if !self.watch.joined {
            return 0;
        }
        self.watch.caught += 1;
        40 + 5 * self.watch.caught.min(12) as i64
    }
    /// The whistle, at a thief who runs: once for each of them.
    pub(super) fn whistle(&mut self, id: u32) -> bool {
        if !self.watch.joined || self.watch.rounds < WHISTLE || self.watch.whistled == id {
            return false;
        }
        self.watch.whistled = id;
        self.sfx_me(sfx::S_WHISTLE);
        self.ents[0].talk("*blows the whistle*", C_WATCH);
        true
    }

    pub fn watch_line(&self) -> String {
        let w = &self.watch;
        format!("{} {} {} {}", w.joined as u8, w.rounds, w.caught, w.last)
    }
    pub fn watch_from(s: &str) -> Watch {
        let mut n = s.split(' ').map(|v| v.parse::<i64>().unwrap_or(0));
        let mut n = || n.next().unwrap_or(0);
        Watch {
            joined: n() == 1,
            rounds: n().max(0) as u32,
            caught: n().max(0) as u32,
            last: n(),
            ..Default::default()
        }
    }
    /// `watch`: join it, and begin a round.
    pub(super) fn watch_console(&mut self) -> String {
        if !self.small_hours() {
            return "! they walk when the town sleeps, and not under a red moon (time 0.8)".into();
        }
        self.end_round();
        self.thieves.joined = false;
        self.watch.joined = true;
        if !self.begin_round() {
            return "! there is no town here to walk round".into();
        }
        let r = self.watch.round.as_ref().unwrap();
        let at: Vec<String> = r.posts.iter().map(|p| format!("{} {}", p.0, p.1)).collect();
        format!("the lamps are at {}", at.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rowan", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        (g.ents[0].x, g.ents[0].y) = (88.0, 78.0);
        g.time = DAY * 2.8;
        run(&mut g, 0.1);
        g
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs / 0.05) as usize {
            g.ents[0].hp = g.ents[0].mhp;
            g.time = DAY * 2.8;
            g.update(0.05);
        }
    }
    fn go(g: &mut Game, t: (i32, i32)) {
        (g.ents[0].x, g.ents[0].y) = (t.0 as f32, t.1 as f32);
        g.ents[0].path.clear();
        run(g, 0.1);
    }

    #[test]
    fn a_guard_takes_one_on_and_a_thief_not() {
        let mut g = game();
        let i = (1..g.ents.len())
            .filter(|&i| g.gives_rounds(i))
            .min_by(|&a, &b| {
                let d = |i: usize| g.ents[i].dist(88.0, 78.0);
                d(a).total_cmp(&d(b))
            })
            .unwrap();
        let (id, t) = (g.ents[i].id, g.ents[i].tile());
        go(&mut g, t);
        g.thieves.joined = true;
        g.watch_cmd("join", id);
        assert!(!g.watch.joined);
        g.thieves.joined = false;
        g.watch_cmd("join", id);
        assert!(g.watch.joined);
        g.watch_cmd("round", id);
        assert!(g.watch.round.is_some());
        assert_eq!(g.night_marks().len(), 1);
        // and nobody of the watch is taken along by thieves
        g.watch_cmd("quit", id);
        assert!(g.watch.round.is_none() && !g.watch.joined);
    }

    #[test]
    fn a_round_is_walked_and_paid() {
        let (mut doors, mut lost, mut thieves) = (0, 0, 0);
        for n in 0..12 {
            let mut g = game();
            for _ in 0..n * 7 {
                g.rng.next_u32();
            }
            g.watch.joined = true;
            assert!(g.begin_round());
            let gold = g.pl.gold;
            // (one may come by the next on the way to a door)
            while let Some(r) = g.watch.round.clone() {
                go(&mut g, r.posts[r.lit]);
                let Some(r) = g.watch.round.clone() else {
                    break;
                };
                if let Some(t) = r.ajar {
                    go(&mut g, t);
                    assert!(g.watch.round.as_ref().is_none_or(|n| n.extra > r.extra));
                    doors += 1;
                }
                if let Some((id, None)) = r.lost {
                    let i = g.find(id).unwrap();
                    let t = g.ents[i].tile();
                    go(&mut g, (t.0 + 1, t.1));
                    g.arrive(Pending::Talk(id));
                    g.watch_cmd("home", id);
                    assert!(g.watch.round.as_ref().is_none_or(|n| n.extra > r.extra));
                    lost += 1;
                }
                thieves += g.thieves.prowl.is_some() as i32;
                if let Some(p) = g.thieves.prowl.take() {
                    g.despawn(&[p.id]);
                }
            }
            assert!(g.watch.round.is_none() && g.watch.rounds == 1);
            assert!(g.pl.gold >= gold + 39);
            assert!(!g.ents.iter().any(|e| e.name == LOST));
            let w = Game::watch_from(&g.watch_line());
            assert!(w.joined && w.rounds == 1 && w.last == g.watch.last);
        }
        assert!(
            doors > 0 && lost > 0 && thieves > 0,
            "{doors} {lost} {thieves}"
        );
    }
}
