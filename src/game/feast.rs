//! The Night of Lamps. On the night of the full moon (unless it rises red)
//! all Kanakpur goes down to the river: little lamps in leaves drift out upon
//! it by the score, the steps are hung with marigolds, the dancers of the
//! temple and of the Hall of Mirrors dance on them together, all nine, and
//! rockets go up from a raft. A lamp-seller has a lamp for the player to set
//! afloat too: for somebody far away, for luck, or for one who is gone.
//!
//! The lamps and the rockets follow from the clock alone (`lamps_afloat`,
//! `shells`), so nothing of them is kept, and they cost nothing when nobody is
//! by. Drawn in `render/feast.rs`; `festival` in the console brings it on.
use super::*;
use crate::bake::P_FEAST;
use crate::sim::Sim;
use crate::world::hash;

/// the middle of the dancing, and where the console sets one down
pub const STEPS: (i32, i32) = (134, 299);
pub const SEAT: (i32, i32) = (134, 298);
/// where the raft lies
pub const RAFT: (f32, f32) = (141.0, 305.0);
/// how far from the steps any of it is seen
const NEAR: f32 = 46.0;
/// from when to when
const HOURS: (f32, f32) = (0.535, 0.93);
/// a rocket so often; so long going up, and so long falling
pub const EVERY: f32 = 0.95;
pub const RISE: f32 = 1.15;
pub const FALL: f32 = 2.5;
/// they come in bouts: so many seconds of every so many
const BOUT: (f32, f32) = (22.0, 34.0);
/// seconds that a lamp is on the river
const AFLOAT: f32 = 95.0;
const LAMP: i64 = 2;

type Place = (f32, f32, f32);
/// the crowd's places in the cast, and the drummer's
pub(super) const CROWD: (usize, usize, usize) = (13, 22, 9);
/// Who is there: name, kind, picture, and where they stand.
pub(super) fn cast() -> Vec<(&'static str, usize, Option<usize>, Place)> {
    let mut v = vec![];
    let girls = [
        "Kalyani",
        "Meenakshi",
        "Tara",
        "Chandni",
        "Roshni",
        "Bijli",
        "Megha",
        "Saloni",
        "Varsha",
    ];
    for (j, name) in girls.into_iter().enumerate() {
        let at = (126.6 + j as f32 * 1.75, 299.0, 1.0);
        v.push((name, V_FOLK, Some(4 << 8 | 128 + j), at));
    }
    v.push((
        "Raghunath, on the long drum",
        V_FOLK,
        None,
        (124.4, 298.6, 1.0),
    ));
    v.push(("Vasanta, who sings", V_MINSTREL, None, (142.6, 298.6, 1.0)));
    v.push((
        "Ghulam, on the two drums",
        V_FOLK,
        None,
        (123.2, 299.2, 1.0),
    ));
    v.push(("Lachhmi the lamp-seller", V_FOLK, None, (131.0, 297.8, 1.0)));
    for (x, y) in [
        (118.0, 299.0),
        (119.4, 298.0),
        (121.0, 299.6),
        (144.0, 299.4),
        (145.4, 298.4),
        (147.4, 299.0),
        (130.0, 298.0),
        (137.6, 297.0),
        (140.6, 297.2),
    ] {
        v.push(("a townsman with a lamp", V_FOLK, None, (x, y, 1.0)));
    }
    let prop = |k: usize| Some(5 << 8 | P_FEAST + k - 256);
    v.push(("the fireworks", V_FOLK, prop(2), (RAFT.0, RAFT.1, 1.0)));
    for x in [132.6f32, 135.8, 139.0, 142.2, 145.4, 148.6] {
        v.push(("a garland", V_FOLK, prop(3), (x, 297.6, 1.0)));
    }
    v
}

/// A shell in the sky: where it is let off (tiles), how far aside and how high
/// it breaks (pixels), what kind it is and in which colours, and how long since
/// it left the raft.
#[derive(Clone, Copy, Debug)]
pub struct Shell {
    pub n: i32,
    pub aside: f32,
    pub up: f32,
    pub kind: u8,
    pub hue: usize,
    pub t: f32,
}

impl Game {
    /// Is it the day of it?
    fn feast_day(&self) -> bool {
        let day = Sim::day(self.time);
        (self.dev.feast || day.rem_euclid(sky::MOON_DAYS) == sky::MOON_DAYS / 2)
            && !self.blood_moon_day()
    }
    pub fn feast_now(&self) -> bool {
        (HOURS.0..HOURS.1).contains(&self.hour()) && self.feast_day()
    }
    /// It is today, and the player in that part of the world.
    pub(super) fn feast_near(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        self.feast_day() && self.map.realm(x, y) == R_TROPICS
    }
    /// It is going on, and there is something of it to be seen from here.
    pub fn at_feast(&self) -> bool {
        self.ents[0].dist(STEPS.0 as f32, STEPS.1 as f32) < NEAR
            && self.feast_now()
            && self.feast_near()
    }

    /// The lamps upon the river: where, how bright, and which sort.
    pub fn lamps_afloat(&self) -> Vec<(f32, f32, f32, usize)> {
        let h = self.hour();
        // (a few at first, then all of them, and few again)
        let many = ((h - HOURS.0) / 0.05)
            .min((HOURS.1 - h) / 0.04)
            .clamp(0.0, 1.0);
        let n = (62.0 * many) as i32;
        let clock = self.clock;
        let mut v: Vec<(f32, f32, f32, usize)> = (0..n)
            .filter_map(|i| {
                let r = |k: u32| hash(i, 7, k);
                let u = (clock / AFLOAT + r(1)).fract();
                self.lamp_at(119.0 + r(2) * 27.0, 300.8, u, r(3), (r(4) > 0.72) as usize)
            })
            .collect();
        for &(x, y, t0, sort) in &self.lamps {
            let u = (clock - t0) / AFLOAT;
            v.extend(self.lamp_at(x, y, u, 0.5, sort));
        }
        v
    }
    /// The lamps set out along the lowest step.
    pub fn lamps_ashore(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        (0..22)
            .map(|i| (117.6 + i as f32 * 1.45, 299.42f32))
            .filter(|&(x, y)| {
                let (x, y) = (x.round() as i32, y.round() as i32);
                self.map.tile(x, y) != T_WATER && self.map.obj(x, y) == 0
            })
    }
    /// One of them, `u` of its way gone; none where it would be ashore.
    fn lamp_at(
        &self,
        x: f32,
        y: f32,
        u: f32,
        way: f32,
        sort: usize,
    ) -> Option<(f32, f32, f32, usize)> {
        if !(0.0..1.0).contains(&u) {
            return None;
        }
        let sway = (self.clock * 0.5 + way * 40.0).sin() * 0.12;
        let x = x + u * (3.0 + way * 5.0) + sway;
        let y = y + u * (5.0 + way * 8.0);
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        let near = [(0, 0), (1, 0), (-1, 0), (0, 1)];
        if near
            .iter()
            .any(|d| self.map.tile(tx + d.0, ty + d.1) != T_WATER)
        {
            return None;
        }
        let k = (u * 14.0).min((1.0 - u) * 7.0).min(1.0);
        Some((x, y, k, sort))
    }

    /// Where rockets go up from tonight, if anybody here is letting them off.
    pub fn rockets_from(&self) -> Option<(f32, f32)> {
        if self.at_feast() {
            return Some(RAFT);
        }
        self.fair_rockets()
    }
    /// The rockets in the sky at this moment.
    pub fn shells(&self) -> impl Iterator<Item = Shell> {
        let clock = self.clock;
        let now = (clock / EVERY).floor() as i32;
        let back = ((RISE + FALL) / EVERY).ceil() as i32;
        (now - back..=now).filter_map(move |n| {
            let left = n as f32 * EVERY;
            let t = clock - left;
            let r = |k: u32| hash(n, 3, k);
            if left < 0.0 || left % BOUT.1 > BOUT.0 || t >= RISE + FALL {
                return None;
            }
            Some(Shell {
                n,
                aside: (r(1) - 0.5) * 250.0,
                up: 345.0 + r(2) * 125.0,
                kind: (r(3) * 5.0) as u8,
                hue: (r(4) * 6.0) as usize,
                t,
            })
        })
    }

    /// The sound of them, and the lamps that have gone out.
    pub(super) fn feast_sky(&mut self, dt: f32) {
        if !self.lamps.is_empty() {
            let clock = self.clock;
            self.lamps.retain(|l| clock - l.2 < AFLOAT);
        }
        let Some((x, y)) = self.rockets_from() else {
            return;
        };
        let shells: Vec<Shell> = self.shells().collect();
        for s in shells {
            let past = |at: f32| s.t >= at && s.t - dt < at;
            if past(0.0) || s.t < dt {
                self.sfx(sfx::S_ROCKET, x, y);
            } else if past(RISE) {
                self.sfx(sfx::S_BURST, x, y);
                if s.kind >= 3 {
                    self.sfx(sfx::S_CRACKLE, x, y);
                }
                if s.n % 7 == 0 {
                    self.gasp();
                }
            }
        }
    }
    fn gasp(&mut self) {
        let Some(k) = self.shows.iter().position(|s| s.what == shows::What::Feast) else {
            return;
        };
        if self.shows[k].cast.len() < CROWD.1 {
            return;
        }
        let m = self.rng.range(CROWD.0 as i32, CROWD.1 as i32 - 1) as usize;
        let line = *self.rng.pick(&[
            "Ohhh!",
            "Look! LOOK!",
            "That one was for me.",
            "Cover the baby's ears.",
            "Did it come down on the bank's roof? It did.",
            "Wah! Wah!",
            "I have got it in my eye. It was worth it.",
        ]);
        if let Some(i) = self.alive(self.shows[k].cast[m].0) {
            self.ents[i].talk(line, 0xf0ead8ff);
        }
    }

    /// The nine of them together, to two drums and a singer: the dance
    /// changes with every verse.
    pub(super) fn feast_tick(&mut self, k: usize, dt: f32) {
        self.shows[k].next -= dt;
        if self.shows[k].next > 0.0 {
            return;
        }
        self.shows[k].next = 0.625;
        let beat = self.shows[k].blows;
        self.shows[k].blows = beat.wrapping_add(1);
        if beat % 32 == 0 {
            let tale = (beat / 32 % 4) as usize;
            for j in 0..9 {
                self.shows[k].cast[j].3 = Some(4 << 8 | 128 + tale * 16 + j);
            }
        }
        let near = |g: &Game, m: usize| {
            (g.alive(g.shows[k].cast[m].0))
                .filter(|&i| g.ents[0].dist(g.ents[i].x, g.ents[i].y) < 14.0)
        };
        if beat % 8 != 7 {
            if let Some(i) = near(self, 9 + (beat % 2) as usize * 2) {
                self.sfx_at(sfx::S_DRUM, i);
                self.ents[i].anim.ready = 1.0;
            }
        }
        if beat % 8 == 0 {
            if let Some(i) = near(self, 10) {
                self.sfx_at(sfx::S_LUTE, i);
            }
        }
        if beat % 32 == 8 {
            const VERSES: [&str; 5] = [
                "Who has let the stars down into the water?",
                "Little boat, thou hast only one passenger: do not let her go out.",
                "Mine went past thine, love, at the second bend.",
                "The moon has come to look, and has brought nobody with her.",
                "Go slowly, go slowly; there is all the sea to be lit.",
            ];
            if let Some(i) = near(self, 10) {
                self.ents[i].talk(VERSES[(beat / 32) as usize % VERSES.len()], 0xffd870ff);
            }
        }
        if beat % 32 == 24 {
            let m = self.rng.range(CROWD.0 as i32, CROWD.1 as i32 - 1) as usize;
            let line = *self.rng.pick(&[
                "I put mine in at the top step. It is luckier.",
                "All nine of them! One never sees all nine.",
                "That is my grandmother's, there. She was never in a hurry either.",
                "Nandu has been told to keep his boat OUT of it.",
                "The elephant ate somebody's garland.",
            ]);
            if let Some(i) = near(self, m) {
                self.ents[i].talk(line, 0xf0ead8ff);
            }
        }
    }

    /// The lamp-seller's words, and what may be answered.
    pub fn lamp_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let s = self.shows.iter().find(|s| s.what == shows::What::Feast)?;
        if s.cast.get(12)?.0 != id {
            return None;
        }
        let lines = vec![
            "\"Lamps! A lamp for the river. Say who it is for; not out loud, if thou hadst rather not.\""
                .to_string(),
        ];
        let ask = |l: &str, w: &str| (format!("{l} \u{b7} {LAMP} gp"), format!("feast:{id}:{w}"));
        Some((
            lines,
            vec![
                ask("A lamp for somebody far away", "far"),
                ask("A lamp for luck", "luck"),
                ask("A lamp for one who is gone", "gone"),
            ],
        ))
    }
    pub(crate) fn lamp_cmd(&mut self, id: u32, what: &str) {
        let line = match what {
            "far" => "It goes out past the boats, and turns once, as though to see who sent it. A long way off, somebody looks up.",
            "luck" => "It wobbles; it goes round twice; it very nearly does not. And then it is away. An old man on the steps nods: that was a good one.",
            "gone" => "Thou sayest the name. It does not take long. The lamp goes out to where the others are; and in a while thou canst not tell which of them it was.",
            _ => return,
        };
        if self.lamp_talk(id).is_none() || self.pl.ghost {
            self.win = Win::None;
            return;
        }
        if self.pl.gold < LAMP {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= LAMP;
        self.sfx_me(sfx::S_COIN);
        let x = self.ents[0].x.clamp(123.0, 144.0);
        let sort = if what == "gone" { 0 } else { 1 };
        self.lamps.push((x, 300.8, self.clock, sort));
        if self.lamps.len() > 12 {
            self.lamps.remove(0);
        }
        self.sfx(sfx::S_SPLASH, x, 301.0);
        self.msg(line, C_GOLD);
        // (the first one of the night does the heart good)
        let day = Sim::day(self.time);
        if self.pl.lamp_day != Some(day) {
            self.pl.lamp_day = Some(day);
            self.pl.karma += 40;
            let p = self.pm();
            (p.hp, p.mana) = (p.mhp, p.mmana);
            p.combat.poison = 0;
        }
        self.win = Win::None;
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    fn run(g: &mut Game, s: f32) {
        for _ in 0..(s * 30.0) as usize {
            g.update(1.0 / 30.0);
        }
    }

    #[test]
    fn the_night_of_lamps_is_kept_at_the_full_moon() {
        for seed in [640, 1997] {
            let plan = include_str!("../../web/studio/plan.txt");
            assert_eq!(studio::hand_plan(plan, false), "");
            let mut g = Game::new(seed);
            studio::hand_plan("", false);
            g.create("Wren", false, 0, "warrior", [0, 0, 0]);
            g.dev.god = true;
            let mut kept = vec![];
            for d in 0..56 {
                g.time = (d as f32 + 0.6) * DAY;
                if g.feast_now() {
                    assert!(g.moon_phase() > 0.99 && !g.blood_moon_day());
                    kept.push(d);
                }
            }
            assert_eq!(kept, [4, 12, 28, 36, 44, 52]);
            g.time = 4.3 * DAY;
            assert!(!g.feast_now());
            // the console brings it on, wherever one is
            assert!(!g.console("festival").starts_with('!'));
            g.time = Sim::day(g.time) as f32 * DAY + 0.61 * DAY;
            run(&mut g, 1.0);
            assert!(g.at_feast());
            let s = g
                .shows
                .iter()
                .find(|s| s.what == shows::What::Feast)
                .unwrap();
            assert_eq!(s.cast.len(), cast().len());
            assert_eq!(s.dances(), Some(1));
            let ids: Vec<u32> = s.cast.iter().map(|c| c.0).collect();
            // (nobody left to dance to an empty hall)
            let hall = g.shows.iter().find(|s| s.what == shows::What::Mirrors);
            assert!(hall.is_some_and(|s| s.cast.is_empty()));
            // nobody but the raft is in the river
            for (n, who) in cast().iter().enumerate() {
                let (x, y) = (who.3 .0.round() as i32, who.3 .1.round() as i32);
                let wet = g.map.tile(x, y) == T_WATER;
                assert_eq!(wet, n == CROWD.1, "{seed}: {} at {x}, {y}", who.0);
            }
            let afloat = g.lamps_afloat();
            assert!(afloat.len() > 30, "{seed}: {}", afloat.len());
            // rockets, in bouts, never many at once
            let (mut most, mut none) = (0, 0);
            for _ in 0..400 {
                run(&mut g, 0.1);
                let n = g.shells().count();
                most = most.max(n);
                none += (n == 0) as i32;
            }
            assert!((3..=5).contains(&most) && none > 10, "{most} {none}");
            // a lamp of one's own
            g.pl.gold = 10;
            let id = ids[12];
            assert_eq!(g.lamp_talk(id).unwrap().1.len(), 3);
            let karma = g.pl.karma;
            for what in ["gone", "luck"] {
                g.ui_cmd(&format!("feast:{id}:{what}"));
            }
            assert_eq!((g.pl.gold, g.lamps.len(), g.pl.karma), (6, 2, karma + 40));
            assert!(g.save().contains("lampday="));
            run(&mut g, 2.0);
            assert_eq!(
                g.lamps_afloat().iter().filter(|l| l.2 > 0.0).count() > 30,
                true
            );
            // something for a dancer; but tonight they dance what they dance
            g.pl.gold = 30;
            assert_eq!(g.dance_talk(ids[4]).unwrap().1.len(), 2);
            g.ui_cmd(&format!("dance:{}:tip:25", ids[4]));
            assert_eq!((g.pl.gold, g.pl.tips[3]), (5, 25));
            // and by morning it is over
            g.console("festival off");
            g.time = (Sim::day(g.time) as f32 + 0.95) * DAY;
            run(&mut g, 0.5);
            assert!(!g.at_feast());
        }
    }
}
