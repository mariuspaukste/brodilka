//! **The mammoth race**: once a day, by daylight, from Hargath's gate past the
//! Jaw and under the Ribs to the gate of Zhurr (`world/march.rs`).
//!
//! Ivo Half-Price has the string at the start, a table, and a slate with the
//! day's odds on it. One may ride in it (on a mammoth: `mammoth.rs`), bet on
//! oneself or on one of the clan's three, or put money down and watch.
//!
//! A mammoth has so much **breath**. "HUP!" takes a quarter of it, for two
//! seconds at a gallop; it comes back slowly; and one who is asked when she
//! has none blows, and walks. A stamp puts the others off their stride, and
//! nobody has ever written down that it may not be done.
//!
//! The clan's three do not find their way: they go along the road by the
//! clock, each in a lane and a manner of their own, whether or not anybody
//! sees them. It costs next to nothing, and a bet is settled all the same.
use super::*;
use crate::economy::{HARG, ZHURR};
use crate::sim::Sim;
use crate::world::march::{RACE_FROM, RACE_POST, RACE_TO};

/// what it costs to ride, and what the first gets (by races won so far)
pub const ENTRY: i64 = 25;
pub const PURSES: [i64; 4] = [150, 220, 300, 400];
pub const STAKES: [i64; 2] = [50, 200];
/// one "HUP!": what it takes, how long it lasts, what it adds
const HUP: f32 = 25.0;
const HUP_T: f32 = 2.2;
const HUP_UP: f32 = 0.4;
/// breath to the second, and how long she blows, and how slowly
const BREATH: f32 = 5.0;
const BLOWN: f32 = 3.5;
const BLOWN_AT: f32 = 0.7;
/// how far from the road is out of the race
const OFF: f32 = 13.0;
const C_IVO: u32 = 0xf0d078ff;

pub struct Runner {
    pub name: &'static str,
    pub beast: &'static str,
    pub how: &'static str,
    /// her wool; the rider's coat
    pub wool: u32,
    pub coat: u32,
    lane: f32,
    /// how hard she goes, by how much of the way is behind her
    run: fn(f32) -> f32,
    cry: &'static str,
}
pub const FIELD: [Runner; 3] = [
    Runner {
        name: "Hroc the Younger",
        beast: "Avalanche",
        how: "off like a door in the wind, and sorry later",
        wool: 0xa89c8cff,
        coat: 0x8c2c20ff,
        lane: -1.5,
        run: |p| match p {
            ..0.4 => 1.2,
            0.4..0.7 => 1.0,
            _ => 0.84,
        },
        cry: "SEE YOU AT THE GATE!",
    },
    Runner {
        name: "Old Sunniva",
        beast: "Grandmother",
        how: "has never hurried, and has never stopped",
        wool: 0x4c382cff,
        coat: 0x34506cff,
        lane: -0.4,
        run: |_| 1.0,
        cry: "In thine own time, dear.",
    },
    Runner {
        name: "Dagr Two-Braids",
        beast: "Mischief",
        how: "sits behind the others until the Ribs; then does not",
        wool: 0x9c5428ff,
        coat: 0x4c6c34ff,
        lane: 0.8,
        run: |p| if p < 0.62 { 0.92 } else { 1.22 },
        cry: "NOW, my beauty!",
    },
];
/// what a stake comes back as, for the first, second and third in favour
pub const ODDS: [f32; 3] = [1.6, 3.0, 6.0];
/// how many seconds each of those is the faster or the slower
const FORM: [f32; 3] = [-0.36, 0.0, 0.36];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// at the string: so long yet
    Line(f32),
    Run,
    /// it is decided; they stand about
    Done(f32),
}
pub struct Heat {
    pub phase: Phase,
    way: Vec<(i32, i32)>,
    /// how far along each of its tiles is; and which is at the gate (it goes
    /// on a little, for them to stop in)
    far: Vec<f32>,
    end: usize,
    /// the three: how far, how long one of them needs, put off for
    at: [f32; 3],
    needs: [f32; 3],
    shy: [f32; 3],
    cried: [bool; 3],
    crowd: Vec<u32>,
    /// the player rides, and is at that tile of it
    pub rides: bool,
    me: usize,
    pub breath: f32,
    hup: f32,
    blown: f32,
    barged: bool,
    /// who came in, in order (3 is the player)
    pub home: Vec<usize>,
    noise: f32,
    beat: f32,
}

#[derive(Default)]
pub struct Race {
    pub wins: u32,
    pub runs: u32,
    /// the day of the last
    day: Option<i64>,
    /// money down: on whom (3 is the player), and how much
    pub bet: Option<(usize, i64)>,
    /// paid to ride
    paid: i64,
    pub heat: Option<Heat>,
    /// the clan's three, at the string or on the road (0: they are not)
    field: [u32; 3],
    look_t: f32,
}

impl Race {
    /// One of the three, by its number among the living.
    pub fn runner(&self, id: u32) -> Option<&'static Runner> {
        if self.field[0] == 0 {
            return None;
        }
        (self.field.iter().position(|&i| i == id)).map(|k| &FIELD[k])
    }
    pub(super) fn has(&self, id: u32) -> bool {
        self.runner(id).is_some() || (self.heat.as_ref()).is_some_and(|h| h.crowd.contains(&id))
    }
    pub fn running(&self) -> bool {
        (self.heat.as_ref()).is_some_and(|h| !matches!(h.phase, Phase::Done(_)))
    }
}

/// The three in the day's order of favour, and what each needs for the way
/// were it all a matter of form.
fn favour(day: i64) -> [usize; 3] {
    let mut rng = Rng::new((day as u64 ^ 0x4d41_4d4d).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let mut v = [0, 1, 2];
    for k in (1..3).rev() {
        v.swap(k, rng.range(0, k as i32) as usize);
    }
    v
}
/// The seconds that the clan's need, on the whole: they try harder against
/// one who has won.
fn par(wins: u32) -> f32 {
    24.6 - 0.7 * wins.min(4) as f32
}
fn needs(rng: &mut Rng, day: i64, wins: u32) -> [f32; 3] {
    let mut t = [0.0; 3];
    for (place, &k) in favour(day).iter().enumerate() {
        t[k] = par(wins) + FORM[place] + (rng.f() + rng.f() - 1.0) * 1.5;
    }
    t
}
/// How much of the way one is behind by, when they all go by their manner:
/// the mean of it is one.
fn mean(k: usize) -> f32 {
    // (time is what adds up, so it is the mean of the slowness)
    (0..50)
        .map(|j| 1.0 / (FIELD[k].run)((j as f32 + 0.5) / 50.0))
        .sum::<f32>()
        / 50.0
}
fn nth(n: usize) -> &'static str {
    ["first", "second", "third", "last"][n.min(3)]
}

impl Heat {
    fn long(&self) -> f32 {
        self.far[self.end]
    }
    /// A place on the road, `d` along it and `side` off its middle.
    fn spot(&self, d: f32, side: f32) -> (f32, f32, f32, f32) {
        let d = d.clamp(0.0, self.far[self.far.len() - 1]);
        let j = (self.far.partition_point(|&f| f <= d)).clamp(1, self.way.len() - 1) - 1;
        let f = (d - self.far[j]) / (self.far[j + 1] - self.far[j]);
        // (its direction over a few tiles: a road of tiles has corners)
        let (p, q) = (
            self.way[j.saturating_sub(2)],
            self.way[(j + 3).min(self.way.len() - 1)],
        );
        let (dx, dy) = ((q.0 - p.0) as f32, (q.1 - p.1) as f32);
        let l = dx.hypot(dy).max(0.1);
        let (a, b) = (self.way[j], self.way[j + 1]);
        (
            a.0 as f32 + (b.0 - a.0) as f32 * f - dy / l * side,
            a.1 as f32 + (b.1 - a.1) as f32 * f + dx / l * side,
            dx / l,
            dy / l,
        )
    }
    /// How far each is, the player last.
    fn all(&self) -> [f32; 4] {
        [self.at[0], self.at[1], self.at[2], self.far[self.me]]
    }
    /// The player's place now, from 0.
    pub fn place(&self) -> usize {
        if let Some(n) = self.home.iter().position(|&k| k == 3) {
            return n;
        }
        let v = self.all();
        self.home.len().max(
            (0..3)
                .filter(|&k| self.home.contains(&k) || v[k] > v[3])
                .count(),
        )
    }
}

impl Game {
    fn ivo(&self) -> Option<usize> {
        (self.ents.iter()).position(|e| matches!(e.k, EK::Npc(V_RAJA)) && e.home == RACE_POST)
    }
    fn ivo_says(&mut self, s: &str) {
        if let Some(i) = self.ivo() {
            self.ents[i].talk(s, C_IVO);
        }
    }
    pub fn race_asks(&self, i: usize) -> Vec<(String, String)> {
        let e = &self.ents[i];
        if !matches!(e.k, EK::Npc(V_RAJA)) || e.home != RACE_POST || self.pl.ghost {
            return vec![];
        }
        vec![("The race".into(), format!("race:open:{}", e.id))]
    }
    /// Why there is none now, if there is none.
    pub fn no_race(&self) -> Option<&'static str> {
        if self.race.heat.is_some() {
            Some("They are out on the road. Go and shout.")
        } else if self.race.day == Some(Sim::day(self.time)) {
            Some("They have run today, and they are eating. One does not get between them and it. Tomorrow.")
        } else if self.is_night() {
            Some("In the dark? We did that once. We found the last of them in the spring. Come by day.")
        } else {
            None
        }
    }
    pub fn self_odds(&self) -> f32 {
        match self.race.wins {
            0 => 3.0,
            1..=2 => 2.0,
            _ => 1.5,
        }
    }
    /// The day's odds on one of them (3: the player).
    pub fn race_odds(&self, k: usize) -> f32 {
        if k == 3 {
            return self.self_odds();
        }
        let v = favour(Sim::day(self.time));
        ODDS[v.iter().position(|&f| f == k).unwrap_or(0)]
    }
    pub fn race_purse(&self) -> i64 {
        PURSES[(self.race.wins as usize).min(PURSES.len() - 1)]
    }
    /// Is the player up on a mammoth?
    pub fn race_ready(&self) -> bool {
        self.pl.riding && self.on_mammoth()
    }

    /// From the window at Ivo's table.
    pub(crate) fn race_cmd(&mut self, what: &str, a: i64, b: i64) {
        self.touch_ui();
        if what == "open" {
            self.win = Win::Race(a as u32);
            return;
        }
        let near =
            (self.ivo()).is_some_and(|i| self.ents[i].dist(self.ents[0].x, self.ents[0].y) < 6.0);
        if !near || self.pl.ghost {
            self.win = Win::None;
            return;
        }
        if let Some(no) = self.no_race() {
            self.ivo_says(no);
            self.win = Win::None;
            return;
        }
        match what {
            "bet" => {
                let (k, n) = (a.clamp(0, 3) as usize, b);
                if !STAKES.contains(&n) {
                    return;
                }
                let had = self.race.bet.take().map_or(0, |b| b.1);
                self.pl.gold += had;
                if self.pl.gold < n {
                    self.msg("Thou canst not afford that.", C_WARN);
                    return;
                }
                self.pl.gold -= n;
                self.race.bet = Some((k, n));
                self.sfx_me(sfx::S_COIN);
            }
            "back" => {
                self.pl.gold += self.race.bet.take().map_or(0, |b| b.1);
            }
            "watch" => {
                if self.race.bet.is_some_and(|b| b.0 == 3) {
                    self.msg("Thou hast money on thyself. Ride, or take it back.", C_WARN);
                    return;
                }
                self.race_begins(false);
            }
            "ride" => {
                if !self.race_ready() {
                    self.ivo_says("On what? Get up on a mammoth first. Ulfa has them, over there. She does not lend.");
                    self.win = Win::None;
                    return;
                }
                if self.pl.gold < ENTRY {
                    self.msg("Thou canst not afford that.", C_WARN);
                    return;
                }
                self.pl.gold -= ENTRY;
                self.race.paid = ENTRY;
                self.race_begins(true);
            }
            _ => {}
        }
    }

    /// The road, from the string to the gate and a little way in; how far
    /// along each tile of it is; and the tile at the gate.
    fn course(&mut self) -> (Vec<(i32, i32)>, Vec<f32>, usize) {
        let road = self.goods_road((HARG, ZHURR, 0));
        let way: Vec<(i32, i32)> = (road.iter().copied())
            .skip_while(|p| p.0 < RACE_FROM)
            .take_while(|p| p.0 <= RACE_TO + 9)
            .collect();
        let mut far = vec![0.0f32];
        for w in way.windows(2) {
            let d = ((w[1].0 - w[0].0) as f32).hypot((w[1].1 - w[0].1) as f32);
            far.push(far[far.len() - 1] + d);
        }
        let end = way.iter().position(|p| p.0 >= RACE_TO).unwrap_or(0);
        (way, far, end)
    }
    fn heat(&mut self) -> Option<Heat> {
        let (way, far, end) = self.course();
        (end > 20).then(|| Heat {
            phase: Phase::Line(6.0),
            way,
            far,
            end,
            at: [0.0; 3],
            needs: [30.0; 3],
            shy: [0.0; 3],
            cried: [false; 3],
            crowd: vec![],
            rides: false,
            me: 0,
            breath: 100.0,
            hup: 0.0,
            blown: 0.0,
            barged: false,
            home: vec![],
            noise: 1.0,
            beat: 0.0,
        })
    }
    /// The three, up and at the string: they are there all day until they
    /// have run, whoever comes by.
    fn field_out(&mut self, h: &Heat) {
        if self.race.field.iter().all(|&id| self.alive(id).is_some()) {
            return;
        }
        self.field_in();
        for (k, r) in FIELD.iter().enumerate() {
            let (x, y, dx, dy) = h.spot(0.0, r.lane);
            let id = self.nid();
            let mut e = Ent::new(id, EK::Npc(V_FOLK), r.name.into(), 60, 1718, 60);
            (e.x, e.y) = (x, y);
            // (a man's look, or a woman's: `own_look`)
            e.look = if k == 1 { 40 } else { 41 + 2 * k as u32 };
            e.dir8 = dir8_of(dx, dy);
            e.anim.vdir = e.dir8;
            self.ents.push(e);
            self.race.field[k] = id;
        }
    }
    fn field_in(&mut self) {
        let ids = std::mem::take(&mut self.race.field);
        self.despawn(&ids);
    }

    fn race_begins(&mut self, rides: bool) {
        let Some(mut h) = self.heat() else { return };
        let day = Sim::day(self.time);
        h.needs = needs(&mut self.rng, day, if rides { self.race.wins } else { 0 });
        h.rides = rides;
        self.field_out(&h);
        self.gather(&mut h);
        if rides {
            let (x, y, dx, dy) = h.spot(0.0, 2.0);
            let (x, y) = (self.map)
                .nearest_open(x.round() as i32, y.round() as i32, 3)
                .unwrap_or((x as i32, y as i32));
            self.cancel_activity();
            let p = &mut self.ents[0];
            (p.x, p.y) = (x as f32, y as f32);
            p.path.clear();
            p.dir8 = dir8_of(dx, dy);
            p.anim.vdir = p.dir8;
            self.snap_camera();
        }
        self.race.day = Some(day);
        self.race.runs += rides as u32;
        self.race.heat = Some(h);
        self.win = Win::None;
        self.touch_ui();
        self.hud_ver += 1;
        self.ivo_says(
            "Behind the string! BEHIND it! That is a string, Avalanche, it is not for eating!",
        );
        self.msg(
            if rides {
                "Four mammoths at a string. The road goes past the Jaw and under the Ribs, to the gate of Zhurr. HUP! makes her run; do not ask it of her when she has no breath."
            } else {
                "Three mammoths at a string. They go past the Jaw and under the Ribs, to the gate of Zhurr."
            },
            C_LORE,
        );
    }
    /// Those who have come to see: at the string, under the Ribs, and at the
    /// gate. (They look like some who live there: a new face must be drawn.)
    fn gather(&mut self, h: &mut Heat) {
        let faces = |west: bool| -> Vec<(u32, String, (i32, i32))> {
            (self.ents.iter())
                .filter(|e| {
                    e.k == EK::Npc(V_FOLK)
                        && self.map.in_march(e.home.0, e.home.1)
                        && (e.home.0 < 80) == west
                        && !self.race.has(e.id)
                })
                .take(4)
                .map(|e| (e.look, e.name.clone(), e.home))
                .collect()
        };
        let (hills, city) = (faces(true), faces(false));
        let n = h.long();
        let mut stand = vec![];
        for j in 0..6 {
            let side = if j % 2 == 0 { -3.4 } else { 3.6 };
            stand.push((2.0 + j as f32 * 1.1, side, &hills));
            stand.push((n - 6.0 + j as f32 * 0.9, side, &city));
            if j < 4 {
                stand.push((n * 0.77 + j as f32 * 1.6, side, &hills));
            }
        }
        for (j, (d, side, of)) in stand.into_iter().enumerate() {
            let Some((look, name, home)) = of.get(j % of.len().max(1)).cloned() else {
                continue;
            };
            let (x, y, ..) = h.spot(d, side);
            let (tx, ty) = (x.round() as i32, y.round() as i32);
            if !self.map.passable(tx, ty) || self.occupied(tx, ty, usize::MAX) {
                continue;
            }
            let id = self.nid();
            let mut e = Ent::new(id, EK::Npc(V_FOLK), name, home.0, home.1, 40);
            (e.x, e.y, e.look) = (x, y, look);
            self.ents.push(e);
            h.crowd.push(id);
        }
    }

    /// How the player goes, against an ordinary trot.
    pub(super) fn race_pace(&self) -> f32 {
        match &self.race.heat {
            Some(h) if h.rides => match h.phase {
                Phase::Line(_) => 0.001,
                Phase::Run if h.blown > 0.0 => BLOWN_AT,
                Phase::Run if h.hup > 0.0 => 1.0 + HUP_UP,
                _ => 1.0,
            },
            _ => 1.0,
        }
    }
    /// The button.
    pub(crate) fn hup(&mut self) {
        let Some(h) = self.race.heat.as_mut().filter(|h| h.rides) else {
            return;
        };
        if h.phase != Phase::Run || h.hup > 0.3 || h.blown > 0.0 {
            return;
        }
        if h.breath < HUP {
            h.blown = BLOWN;
            h.breath = 0.0;
            self.ents[0].talk("*blows*", 0xd8d0c0ff);
            self.msg(
                "She has no breath left. She walks, and thinks about it.",
                C_WARN,
            );
        } else {
            h.breath -= HUP;
            h.hup = HUP_T;
            self.ents[0].talk("HUP!", 0xffe0a0ff);
            self.sfx_me(sfx::S_STOMP);
        }
        self.hud_ver += 1;
    }
    /// She has stamped: those beside her lose their stride.
    pub(super) fn race_shaken(&mut self) {
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        let Some(h) = self.race.heat.as_mut().filter(|h| h.phase == Phase::Run) else {
            return;
        };
        for k in 0..3 {
            let near =
                (self.ents.iter()).position(|e| e.id == self.race.field[k] && e.dist(x, y) < 4.2);
            if let Some(i) = near {
                h.shy[k] = 1.7;
                self.ents[i].talk(["HEY!", "Manners!", "Oh, very GOOD!"][k], 0xffffffff);
            }
        }
    }

    pub(super) fn race_tick(&mut self, dt: f32) {
        let Some(mut h) = self.race.heat.take() else {
            self.at_the_string(dt);
            return;
        };
        if self.race_goes(&mut h, dt) {
            self.race.heat = Some(h);
        } else {
            self.despawn(&h.crowd);
            self.field_in();
            self.hud_ver += 1;
        }
    }
    /// No race on: are the three to be seen waiting for one?
    fn at_the_string(&mut self, dt: f32) {
        self.race.look_t -= dt;
        if self.race.look_t > 0.0 {
            return;
        }
        self.race.look_t = 1.0;
        let d = self.ents[0].dist(RACE_POST.0 as f32, RACE_POST.1 as f32);
        let out = self.race.field[0] != 0;
        if d < 30.0 && self.no_race().is_none() {
            if !out {
                if let Some(h) = self.heat() {
                    self.field_out(&h);
                }
            }
        } else if out && d > 18.0 {
            self.field_in();
        }
    }
    fn race_goes(&mut self, h: &mut Heat, dt: f32) -> bool {
        h.beat -= dt;
        if h.beat <= 0.0 && h.rides {
            h.beat = 0.2;
            self.hud_ver += 1;
        }
        self.race_noise(h, dt);
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        match h.phase {
            Phase::Line(t) => {
                let left = t - dt;
                h.phase = Phase::Line(left);
                if h.rides {
                    self.ents[0].path.clear();
                    self.pl.held.clear();
                    if !self.race_ready() {
                        self.falls_out(h, "Thou hast got down. They will go without thee.");
                    }
                }
                if t.ceil() != left.ceil() && left <= 3.0 {
                    let s = ["GO!", "One!", "Two!", "Three!"][left.ceil().max(0.0) as usize % 4];
                    self.ivo_says(s);
                    if h.rides {
                        self.float(px, py, s, 0xffe080ff);
                    }
                    self.sfx_me(if left <= 0.0 {
                        sfx::S_TRUMPET
                    } else {
                        sfx::S_DRUM
                    });
                }
                if left <= 0.0 {
                    h.phase = Phase::Run;
                }
            }
            Phase::Run => {
                self.they_run(h, dt);
                if h.rides {
                    self.player_runs(h, dt);
                }
                let mine = !h.rides || h.home.contains(&3);
                if mine && h.home.iter().filter(|&&k| k < 3).count() == 3 {
                    h.phase = Phase::Done(16.0);
                    self.hud_ver += 1;
                }
            }
            Phase::Done(t) => {
                h.phase = Phase::Done(t - dt);
                // (not while they are being looked at)
                let seen = (self.race.field.iter().chain(&h.crowd))
                    .any(|&id| (self.alive(id)).is_some_and(|i| self.ents[i].dist(px, py) < 15.0));
                return t > 0.0 || (seen && t > -40.0);
            }
        }
        true
    }

    fn they_run(&mut self, h: &mut Heat, dt: f32) {
        let long = h.long();
        for k in 0..3 {
            h.shy[k] = (h.shy[k] - dt).max(0.0);
            let done = h.at[k] / long;
            let mut v = long / h.needs[k] * mean(k) * (FIELD[k].run)(done);
            if h.shy[k] > 0.0 {
                v *= 0.45;
            }
            // (off from a stand, as anybody is)
            v *= (0.35 + h.at[k] * 0.25).min(1.0);
            let was = h.at[k];
            // (through the gate, and on until there is room)
            let stop = long + 7.0 - 1.6 * (h.home.iter().position(|&n| n == k)).unwrap_or(0) as f32;
            let past = was >= stop;
            if !past {
                h.at[k] += v * dt * if was > long { 0.6 } else { 1.0 };
                if was < long && h.at[k] >= long {
                    h.home.push(k);
                    self.race_won_by(h, k);
                }
            }
            let (x, y, dx, dy) = h.spot(h.at[k], FIELD[k].lane);
            let Some(i) = self.alive(self.race.field[k]) else {
                continue;
            };
            let e = &mut self.ents[i];
            (e.x, e.y) = (
                e.x + (x - e.x) * (dt * 6.0).min(1.0),
                e.y + (y - e.y) * (dt * 6.0).min(1.0),
            );
            e.path.clear();
            e.running = !past;
            if !past {
                e.dir8 = dir8_of(dx, dy);
                e.path.push((x.round() as i32, y.round() as i32));
                e.anim.walk += dt * v * 0.62;
                e.anim.back = dx + dy < 0.0;
            }
            let cue = [0.03, 0.4, 0.63][k];
            if !h.cried[k] && done > cue {
                h.cried[k] = true;
                e.talk(FIELD[k].cry, 0xffffffff);
            }
        }
    }

    fn player_runs(&mut self, h: &mut Heat, dt: f32) {
        if h.home.contains(&3) {
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        h.hup = (h.hup - dt).max(0.0);
        if h.blown > 0.0 {
            h.blown = (h.blown - dt).max(0.0);
            if h.blown <= 0.0 {
                // (she has got some of it back, standing about)
                h.breath = h.breath.max(HUP + 8.0);
            }
        }
        h.breath = (h.breath + BREATH * dt).min(100.0);
        // (how far: never by a leap)
        let d = |j: usize| (h.way[j].0 as f32 - px).hypot(h.way[j].1 as f32 - py);
        let to = (h.me + 7).min(h.way.len() - 1);
        let best = (h.me.saturating_sub(4)..=to)
            .min_by(|&a, &b| d(a).total_cmp(&d(b)))
            .unwrap_or(h.me);
        let off = d(best);
        h.me = best;
        if self.pl.ghost || !self.race_ready() {
            self.falls_out(h, "That is thee out of the race.");
            return;
        }
        if off > OFF {
            self.falls_out(h, "Thou hast left the road, and the race with it.");
            return;
        }
        // Mischief, if one is beside her
        if !h.barged && h.at[2] > 12.0 {
            let near =
                (self.alive(self.race.field[2])).filter(|&i| self.ents[i].dist(px, py) < 2.4);
            if let Some(i) = near {
                h.barged = true;
                h.hup = 0.0;
                self.ents[i].talk("Pardon us!", 0xffffffff);
                self.shake = 0.6;
                self.sfx_me(sfx::S_THUD);
                self.msg(
                    "Mischief leans on you, in passing. It is like being leaned on by a shed.",
                    C_WARN,
                );
            }
        }
        // she knows the road: left to herself, she keeps to it
        let own = self.keys == 0 && !self.steering && self.pl.held.is_empty();
        if own && self.ents[0].path.len() < 7 {
            let on = self.ents[0]
                .path
                .last()
                .copied()
                .unwrap_or(self.ents[0].tile());
            let next = (h.me..h.way.len().min(h.me + 14)).rfind(|&j| h.way[j] == on);
            if let Some(j) = next {
                let to = (j + 9).min(h.way.len());
                self.ents[0].path.extend_from_slice(&h.way[j + 1..to]);
            } else if self.ents[0].path.is_empty() {
                let (x, y) = h.way[(h.me + 6).min(h.way.len() - 1)];
                self.walk_to(x, y, 0);
            }
        }
        if h.me >= h.end || (h.me + 3 >= h.end && px >= RACE_TO as f32 - 0.5) {
            h.home.push(3);
            let place = h.home.len() - 1;
            self.player_is_in(h, place);
        }
    }
    fn falls_out(&mut self, h: &mut Heat, why: &str) {
        h.rides = false;
        self.race.paid = 0;
        self.msg(why, C_WARN);
        if self.race.bet.is_some_and(|b| b.0 == 3) {
            self.race.bet = None;
        }
        self.hud_ver += 1;
    }
    /// Somebody is at the gate; if the first, the bets are settled.
    fn race_won_by(&mut self, h: &Heat, k: usize) {
        if h.home.len() != 1 {
            return;
        }
        let r = (k < 3).then(|| &FIELD[k]);
        if let Some(r) = r {
            self.msg(
                &format!(
                    "{} is first through the gate of Zhurr, on {}!",
                    r.name, r.beast
                ),
                C_LORE,
            );
        }
        let Some((on, n)) = self.race.bet.take() else {
            return;
        };
        if on == k {
            let back = (n as f32 * self.race_odds(k)) as i64;
            self.pl.gold += back;
            self.sfx_me(sfx::S_COIN);
            self.msg(&format!("Thy bet comes home: {back} gold."), C_GOLD);
        } else {
            self.msg(&format!("There go thy {n} gold."), C_WARN);
        }
        self.hud_ver += 1;
        self.touch_ui();
    }
    fn player_is_in(&mut self, h: &Heat, place: usize) {
        self.race_won_by(h, 3);
        self.race.paid = 0;
        self.shake = 0.5;
        if place == 0 {
            let purse = self.race_purse() + ENTRY;
            self.pl.gold += purse;
            self.race.wins += 1;
            self.pl.fame = (self.pl.fame + 80).min(15000);
            self.sfx_me(sfx::S_GAIN);
            self.ents[0].talk("*trumpets, for quite some time*", C_IVO);
            self.msg(
                &format!(
                    "FIRST! The gate, and the noise, and somebody puts {purse} gold in your hands."
                ),
                C_GOLD,
            );
            self.msg(
                if self.race.wins == 1 {
                    "They hang flowers on her. She eats some. The rest she keeps on."
                } else {
                    "The clan's three will try harder next time. So will the purse."
                },
                C_GOOD,
            );
            self.revel_owed();
        } else {
            if place == 1 {
                self.pl.gold += ENTRY;
            }
            self.msg(
                &format!(
                    "You are {} through the gate.{}",
                    nth(place),
                    if place == 1 {
                        " That is thine entry back."
                    } else {
                        ""
                    }
                ),
                C_LORE,
            );
        }
        self.hud_ver += 1;
        self.touch_ui();
    }

    /// The crowd turns its heads, and is not quiet.
    fn race_noise(&mut self, h: &mut Heat, dt: f32) {
        h.noise -= dt;
        if h.noise > 0.0 {
            return;
        }
        h.noise = 0.5 + self.rng.f() * 0.6;
        let near = |g: &Game, i: usize| {
            let v = g.race.field.iter().filter_map(|&id| g.alive(id));
            let v = v.chain(h.rides.then_some(0));
            v.map(|j| (g.ents[i].dist(g.ents[j].x, g.ents[j].y), j))
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let mut loud = vec![];
        for &id in &h.crowd {
            let Some(i) = self.alive(id).filter(|&i| self.ents[i].dist(px, py) < 16.0) else {
                continue;
            };
            if let Some((d, j)) = near(self, i) {
                let (x, y) = (self.ents[j].x, self.ents[j].y);
                let e = &mut self.ents[i];
                e.dir8 = dir8_of(x - e.x, y - e.y);
                if d < 11.0 {
                    loud.push(i);
                }
            }
        }
        if let Some(&i) = (!loud.is_empty()).then(|| self.rng.pick(&loud)) {
            let s = match h.phase {
                Phase::Line(_) => *self.rng.pick(&[
                    "Avalanche! AVALANCHE!",
                    "Two on Grandmother!",
                    "Mind the string!",
                ]),
                Phase::Run => *self.rng.pick(&[
                    "HUP! HUP! HUP!",
                    "GO ON!",
                    "Hai! HAI!",
                    "Mind my HAT!",
                    "RUN, you great rug!",
                ]),
                Phase::Done(_) => *self.rng.pick(&[
                    "Did you SEE that?",
                    "I had money on that one.",
                    "Again! Tomorrow!",
                ]),
            };
            self.ents[i].talk(s, 0xffffffff);
        }
    }

    /// For the HUD: place, how much of the way, breath, and whether she can
    /// be asked.
    pub fn race_json(&self) -> String {
        match self.race.heat.as_ref().filter(|h| h.rides) {
            Some(h) if !matches!(h.phase, Phase::Done(_)) && !h.home.contains(&3) => {
                let far = (100.0 * h.far[h.me] / h.long()) as i32;
                let how = match h.phase {
                    Phase::Line(_) => 0,
                    _ if h.blown > 0.0 => 3,
                    _ if h.hup > 0.0 => 2,
                    _ => 1,
                };
                format!("[{},{far},{},{how}]", h.place() + 1, h.breath as i32)
            }
            _ => "null".into(),
        }
    }

    pub fn race_line(&self) -> String {
        // (a race is not saved: what was paid for it is given back)
        let owed = self.race.bet.map_or(0, |b| b.1) + self.race.paid;
        let day = self.race.day.filter(|_| !self.race.running());
        format!(
            "{} {} {} {owed}",
            self.race.wins,
            self.race.runs,
            day.unwrap_or(-1)
        )
    }
    /// ...and what the player is owed.
    pub fn race_from(s: &str) -> (Race, i64) {
        let mut n = s.split(' ').map(|v| v.parse::<i64>().unwrap_or(0));
        let mut n = || n.next().unwrap_or(0);
        let r = Race {
            wins: n().clamp(0, 9999) as u32,
            runs: n().clamp(0, 99999) as u32,
            day: Some(n()).filter(|&d| d >= 0),
            ..Default::default()
        };
        (r, n().clamp(0, STAKES[1] + ENTRY))
    }

    /// `race`: up on a mammoth, and to the string; `race watch`: to Ivo.
    pub(super) fn race_console(&mut self, a: &str) -> String {
        if self.race.heat.is_some() {
            return "! there is one on".into();
        }
        self.dev_tp(RACE_POST.0, RACE_POST.1 + 1);
        if a != "watch" {
            if !self.race_ready() {
                self.mammoth_console("");
                if let Some(i) = self.my_horse() {
                    let (x, y) = (self.ents[0].x, self.ents[0].y);
                    (self.ents[i].x, self.ents[i].y) = (x, y);
                    self.mount(i);
                }
            }
            if !self.race_ready() {
                return "! get up on thy mammoth first".into();
            }
        }
        self.race_begins(a != "watch");
        match a {
            "watch" => "they are off in a moment; ride along, if thou canst".into(),
            _ => "HUP! is the button, or the space bar".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rider", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.pl.gold = 1000;
        g.time = crate::sim::DAY * 3.2;
        g.dev_tp(RACE_POST.0, RACE_POST.1 + 1);
        g.update(1.0 / 30.0);
        g
    }
    fn id(g: &Game) -> u32 {
        g.ents[g.ivo().expect("no Ivo")].id
    }
    /// Rides it, asking for a run whenever `ask` says; the place, from 0,
    /// and the seconds.
    fn ride(g: &mut Game, ask: impl Fn(&Heat) -> bool) -> (usize, f32) {
        assert!(g.race.heat.is_some());
        let mut t = 0.0;
        let mut place = 9;
        for _ in 0..30 * 90 {
            let Some(h) = &g.race.heat else { break };
            if let Some(n) = h.home.iter().position(|&k| k == 3) {
                place = n;
                break;
            }
            assert!(h.rides, "out of it at {:?}", g.ents[0].tile());
            if h.phase == Phase::Run {
                t += 1.0 / 30.0;
                if ask(h) {
                    g.hup();
                }
            }
            g.update(1.0 / 30.0);
        }
        (place, t)
    }

    #[test]
    fn it_is_lost_by_a_trot_and_won_by_one_who_minds_her_breath() {
        let (mut lazy, mut keen, mut wild) = (vec![], vec![], vec![]);
        for n in 0..3 {
            for (v, how) in [(&mut lazy, 0), (&mut keen, 1), (&mut wild, 2)] {
                let mut g = game();
                g.rng = Rng::new(n * 7 + 1);
                g.race_console("");
                v.push(ride(&mut g, |h| match how {
                    0 => false,
                    1 => h.breath >= HUP + 1.0 && h.hup <= 0.0,
                    _ => true,
                }));
                if v.last().unwrap().0 == 0 {
                    assert_eq!(g.race.wins, 1);
                    assert!(g.look_for(0).unwrap().tack == 3, "flowers");
                }
            }
        }
        let sum = |v: &[(usize, f32)]| v.iter().map(|x| x.1).sum::<f32>() / v.len() as f32;
        println!("lazy {lazy:?} keen {keen:?} wild {wild:?}");
        assert!(keen.iter().all(|p| p.0 == 0), "{keen:?}");
        assert!(lazy.iter().filter(|p| p.0 == 0).count() <= 1, "{lazy:?}");
        assert!(sum(&keen) + 1.0 < sum(&wild) && sum(&keen) + 3.0 < sum(&lazy));
        // one who has won four times has to work for the fifth, and can
        assert!(par(4) > sum(&keen) + 0.3, "{} {}", par(4), sum(&keen));
    }

    #[test]
    fn a_bet_is_settled_and_the_house_does_not_starve() {
        // (many days of it, without the road)
        let mut rng = Rng::new(5);
        let mut won = [0; 3];
        let n = 6000;
        for day in 0..n {
            let t = needs(&mut rng, day, 0);
            let first = (0..3).min_by(|&a, &b| t[a].total_cmp(&t[b])).unwrap();
            won[favour(day).iter().position(|&k| k == first).unwrap()] += 1;
        }
        for k in 0..3 {
            let back = won[k] as f32 / n as f32 * ODDS[k];
            assert!((0.72..1.0).contains(&back), "{k}: {back} {won:?}");
        }
        let mut g = game();
        let ivo = id(&g);
        g.ui_cmd(&format!("race:open:{ivo}"));
        g.ui_cmd("race:bet:0:50");
        g.ui_cmd("race:bet:1:200");
        assert_eq!((g.pl.gold, g.race.bet), (800, Some((1, 200))));
        g.ui_cmd("race:ride");
        assert!(g.race.heat.is_none(), "on foot");
        g.ui_cmd(&format!("race:open:{ivo}"));
        g.ui_cmd("race:watch");
        assert!(g.race.running());
        // a save in the middle of it gives the money back
        let mut h = Game::new(1997);
        h.load(&g.save());
        assert!(h.pl.gold == 1000 && h.race.heat.is_none() && h.no_race().is_none());
        let people = g.ents.len();
        for _ in 0..30 * 45 {
            g.update(1.0 / 30.0);
        }
        assert!(g.race.bet.is_none());
        let odds = g.race_odds(1);
        assert!([800, 800 + (200.0 * odds) as i64].contains(&g.pl.gold));
        for _ in 0..30 * 60 {
            g.update(1.0 / 30.0);
        }
        assert!(g.race.heat.is_none() && g.ents.len() + 3 <= people);
        assert!(g.no_race().is_some(), "one a day");
    }

    #[test]
    fn a_stamp_puts_them_off_and_getting_down_is_out() {
        let mut g = game();
        g.race_console("");
        while g.race.heat.as_ref().unwrap().phase != Phase::Run {
            g.update(1.0 / 30.0);
        }
        g.kick();
        assert!(g.race.heat.as_ref().unwrap().shy.iter().any(|&s| s > 0.0));
        g.dismount();
        g.update(1.0 / 30.0);
        assert!(!g.race.heat.as_ref().unwrap().rides);
    }
}
