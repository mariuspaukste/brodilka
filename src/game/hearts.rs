//! What the townsfolk make of the player, and what they do about it.
//!
//! **Regard.** Everyone remembers. Slay a monster before their eyes and they
//! think better of one; insult them with a price, or a witch with a word about
//! her house, and they think worse. It fades by a point in two days, and is
//! kept in the save. Who is fond of one asks a little less in the shop; who is
//! not asks more, and who cannot bear the sight of one will not trade at all,
//! till their pardon is asked.
//!
//! **What they do** is one of a few moves, in one of three cases:
//!
//! - *danger*, when a monster comes near them: run, help (they throw stones),
//!   shout for others to help, or stand and stare;
//! - *haggle*, once a day, when one asks for a better price: they come down a
//!   good deal, or a little, or not at all, or take it ill;
//! - *meet*, once a day, when one they have a strong feeling about comes by:
//!   greet, give something, turn their back, tell the others, or let it go.
//!
//! Which it is is drawn by lot. How likely each is comes from what they are
//! and how they feel (`own`), or from the decision server where there is one
//! (`server/`; see `economy/council.rs`). The server is asked ahead, about
//! whoever is near, so that nobody stands waiting for an answer when the
//! wolves come; and where it has not answered the dice are thrown on `own`.
use super::*;
use crate::sim::Sim;
use std::collections::BTreeMap;

pub const DANGER: usize = 0;
pub const HAGGLE: usize = 1;
pub const MEET: usize = 2;
pub const CASES: [&str; 3] = ["danger", "haggle", "meet"];
/// The moves of each case, as the server knows them (`server/src/index.js`).
const MOVES: [&[&str]; 3] = [
    &["flee", "help", "shout", "watch"],
    &["yield", "little", "firm", "offended"],
    &["greet", "gift", "snub", "tell", "forgive"],
];
const MOST: usize = 5;
type Odds = [f32; MOST];

/// regard, from hatred to love
const FULL: i32 = 100;
/// from here they show it
const SHOWN: i32 = 20;
/// and below this they will not trade
const SPURNS: i32 = -50;
/// seconds between two questions to the server, and how many people in each
const ASK_EVERY: f32 = 150.0;
const ASK_MOST: usize = 5;
/// how near a monster frightens, and how far they throw
const NEAR: f32 = 6.0;
/// how long the guards take, where the player can see it
const GUARDS_IN: f32 = 2.5;
const DRINK: i64 = 5;
const PARDON: i64 = 15;
/// how many people are remembered
const KEPT: usize = 240;

const C_FOND: u32 = 0xd8f0c0ff;
const C_COLD: u32 = 0xe8b8a0ff;

/// What one of them has made of the player.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Heart {
    regard: i32,
    /// the day it last changed
    day: i64,
    /// what the haggling came to, in the hundred, and the day of it
    deal: i32,
    deal_day: i64,
    met_day: i64,
    drink_day: i64,
}

/// Someone in the midst of a fright.
struct Act {
    id: u32,
    foe: u32,
    on: usize,
    /// seconds left of it, and till the next stone or shout
    t: f32,
    next: f32,
    begun: bool,
}

#[derive(Default)]
pub struct Hearts {
    of: BTreeMap<String, Heart>,
    /// the server's word, by person and case: for that day
    advice: std::collections::HashMap<(u32, usize), (i64, Odds)>,
    acts: Vec<Act>,
    /// who has lately been through one, and until when
    calm: Vec<(u32, f32)>,
    /// monsters on guarded ground, and when the guards are upon them
    guards: Vec<(u32, f32)>,
    look_t: f32,
    asked: f32,
    /// how many lots were drawn on the server's word, and on their own
    pub drawn: (u32, u32),
}

/// How brave the trade makes one.
fn courage(v: usize) -> f32 {
    match v {
        V_GUARD => 8.0,
        V_SMITH | V_THANE | V_RAO => 3.0,
        V_ELF | V_STABLE | V_MAHOUT | V_POWDER | V_BARKEEP => 1.6,
        V_FOLK | V_VILLAGER | V_DRUNKMONK => 0.8,
        V_ODDFOLK | V_CASTELLAN | V_WITCH => 0.1,
        _ => 0.4,
    }
}

impl Game {
    pub(super) fn heart_key(&self, i: usize) -> String {
        let e = &self.ents[i];
        let name: String = e.name.chars().filter(|c| !"=;|,@".contains(*c)).collect();
        // (a witch's hut does not stay where it was)
        if e.k == EK::Npc(V_WITCH) {
            return name;
        }
        format!("{name}@{}.{}", e.home.0, e.home.1)
    }
    fn heart(&self, i: usize) -> Heart {
        (self.hearts.of.get(&self.heart_key(i)).copied()).unwrap_or_default()
    }
    fn heart_mut(&mut self, i: usize) -> &mut Heart {
        let key = self.heart_key(i);
        let of = &mut self.hearts.of;
        if of.len() >= KEPT && !of.contains_key(&key) {
            // (whoever felt least about it forgets)
            let least = of.iter().min_by_key(|h| (h.1.regard.abs(), h.1.day));
            if let Some(k) = least.map(|h| h.0.clone()) {
                of.remove(&k);
            }
        }
        of.entry(key).or_default()
    }
    /// What the one at `i` thinks of the player today, -100 to 100.
    pub fn regard(&self, i: usize) -> i32 {
        let h = self.heart(i);
        let faded = ((Sim::day(self.time) - h.day).max(0) / 2).min(FULL as i64) as i32;
        h.regard.signum() * (h.regard.abs() - faded).max(0)
    }
    pub(super) fn regard_by(&mut self, i: usize, by: i32) {
        let now = (self.regard(i) + by).clamp(-FULL, FULL);
        let day = Sim::day(self.time);
        let id = self.ents[i].id;
        let h = self.heart_mut(i);
        (h.regard, h.day) = (now, day);
        // (what was foretold of them was of another mood)
        if by.abs() >= 15 {
            self.hearts.advice.retain(|k, _| k.0 != id);
        }
    }

    // ------------------------------------------------------ what they do

    fn case_moves(&self, i: usize, case: usize) -> Vec<usize> {
        let r = self.regard(i);
        match case {
            MEET if r >= 40 => vec![0, 1],
            MEET if r >= SHOWN => vec![0],
            MEET if r <= -SHOWN => vec![2, 3, 4],
            MEET => vec![],
            _ => (0..MOVES[case].len()).collect(),
        }
    }
    /// How likely each move is by what they are and how they feel.
    fn own(&self, i: usize, case: usize) -> Odds {
        let EK::Npc(v) = self.ents[i].k else {
            return [0.0; MOST];
        };
        let r = self.regard(i) as f32 / FULL as f32;
        let (fond, cold) = (r.max(0.0), (-r).max(0.0));
        match case {
            DANGER => {
                // (it is easier when somebody has begun)
                let called = (self.hearts.acts.iter()).any(|a| a.on == 1 || a.on == 2);
                let b = courage(v) * (1.0 + 2.0 * fond) * if called { 2.0 } else { 1.0 };
                [2.6, b, 0.8, 0.5, 0.0]
            }
            HAGGLE => [
                0.5 + 2.0 * fond,
                1.5 + fond,
                1.6 + cold,
                0.35 + 3.0 * cold,
                0.0,
            ],
            _ => [2.0, 0.4 + fond, 1.5, 0.3 + cold, 0.9 - 0.6 * cold],
        }
    }
    /// One of the moves, by lot.
    fn move_of(&mut self, i: usize, case: usize) -> Option<usize> {
        let may = self.case_moves(i, case);
        let day = Sim::day(self.time);
        let id = self.ents[i].id;
        let told = (self.hearts.advice.get(&(id, case)))
            .filter(|a| a.0 == day && may.iter().any(|&m| a.1[m] > 0.0))
            .map(|a| a.1);
        match told {
            Some(_) => self.hearts.drawn.0 += 1,
            None => self.hearts.drawn.1 += 1,
        }
        let odds = told.unwrap_or_else(|| self.own(i, case));
        let all: f32 = may.iter().map(|&m| odds[m]).sum();
        let mut lot = self.rng.f() * all;
        for &m in &may {
            lot -= odds[m];
            if lot < 0.0 {
                return Some(m);
            }
        }
        may.last().copied()
    }

    /// Someone with a will of their own: not one of a scene, a show or a
    /// caravan, whose steps are set for them.
    pub(super) fn at_large(&self, i: usize) -> bool {
        let e = &self.ents[i];
        matches!(e.k, EK::Npc(_))
            && !e.dead
            // (nor a dog, a horse or a house that a quest has made somebody)
            && e.guise.is_none()
            && e.march == 0
            && e.id != self.coven.out
            && !self.tales.away.contains(&e.id)
            && !(self.convoys.iter()).any(|c| c.members.iter().any(|m| m.0 == e.id))
            && !self.in_show(e.id)
            && !self.abed(e.id)
            && !self.is_thief(e.id)
            && !self.is_lost_soul(e.id)
            // (garlands, bales, a barricade and a stall go by the same name)
            && !(self.fair.iter()).any(|f| f.cast.iter().any(|c| c.0 == e.id))
            && !self.street.ents.iter().any(|s| s.0 == e.id)
            && !self.in_halls(e.id)
            && !self.is_met(e.id)
            && !self.is_rival(e.id)
            && !self.posts.iter().any(|p| p.ents.contains(&e.id))
            && self.dance_talk(e.id).is_none()
    }

    /// Have they a monster to think of?
    pub(super) fn frightened(&self, id: u32) -> bool {
        self.hearts.acts.iter().any(|a| a.id == id)
    }

    pub(super) fn hearts_tick(&mut self, dt: f32) {
        self.acts_tick(dt);
        self.hearts.look_t -= dt;
        if self.hearts.look_t > 0.0
            || self.in_scene()
            || self.sleep.is_some()
            || self.crow.is_some()
        {
            return;
        }
        self.hearts.look_t = 0.5;
        let now = self.clock;
        self.hearts.calm.retain(|c| c.1 > now);
        let (px, py, fl) = (self.ents[0].x, self.ents[0].y, self.ents[0].fl);
        // the foes about: mostly there are none, and that is all there is to do
        let foes: Vec<(u32, f32, f32)> = (self.ents.iter().skip(1))
            .filter(|e| !e.dead && e.fl == fl && e.pet == 0 && e.dist(px, py) < 16.0)
            .filter(|e| matches!(e.k, EK::Mon(m) if !MONS[m].passive && !MONS[m].domestic))
            .filter(|e| e.calm_t <= 0.0)
            // (what is in the ring at Zhurr is there to be looked at)
            .filter(|e| !self.in_bout(e.id))
            .map(|e| (e.id, e.x, e.y))
            .collect();
        let near: Vec<usize> = (1..self.ents.len())
            .filter(|&i| {
                let e = &self.ents[i];
                matches!(e.k, EK::Npc(_)) && e.fl == fl && e.dist(px, py) < 13.0
            })
            .collect();
        for i in near {
            let (x, y) = (self.ents[i].x, self.ents[i].y);
            let id = self.ents[i].id;
            let foe = (foes.iter())
                .map(|f| (f.0, (f.1 - x).hypot(f.2 - y)))
                .filter(|f| f.1 < NEAR)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((foe, _)) = foe {
                let busy = self.hearts.acts.iter().any(|a| a.id == id)
                    || self.hearts.calm.iter().any(|c| c.0 == id);
                if !busy && self.at_large(i) {
                    self.take_fright(i, foe);
                }
            } else if foes.is_empty() && !self.pl.ghost && self.ents[i].dist(px, py) < 3.6 {
                self.meet(i);
            }
        }
    }

    // ----------------------------------------------------------- danger

    /// Are the guards upon the monster at `i`, which is on ground they keep?
    /// Out of the player's sight they are there at once; in it they take a
    /// moment, in which the townsfolk run, or pick up stones.
    pub(super) fn guards_come(&mut self, i: usize) -> bool {
        let (px, py, fl) = (self.ents[0].x, self.ents[0].y, self.ents[0].fl);
        let (e, now) = (&self.ents[i], self.clock);
        if e.fl != fl || e.dist(px, py) > 13.0 {
            return true;
        }
        let g = &mut self.hearts.guards;
        match g.iter().find(|g| g.0 == e.id) {
            Some(g) => now >= g.1,
            None => {
                g.retain(|g| g.1 + 5.0 > now);
                g.push((e.id, now + GUARDS_IN));
                false
            }
        }
    }

    fn take_fright(&mut self, i: usize, foe: u32) {
        let Some(mut on) = self.move_of(i, DANGER) else {
            return;
        };
        // (children run)
        if (1..76).contains(&self.ents[i].size) {
            on = 0;
        }
        let id = self.ents[i].id;
        // (whatever they were saying, they are not saying it now)
        self.ents[i].say.t = 0.0;
        self.hearts.acts.push(Act {
            id,
            foe,
            on,
            t: [7.0, 14.0, 9.0, 6.0][on],
            next: 0.1 + self.rng.f() * 0.4,
            begun: false,
        });
        if on != 3 && self.win == Win::Ctx(id) {
            self.win = Win::None;
            self.touch_ui();
        }
    }
    fn acts_tick(&mut self, dt: f32) {
        if self.hearts.acts.is_empty() {
            return;
        }
        let mut acts = std::mem::take(&mut self.hearts.acts);
        acts.retain_mut(|a| {
            a.t -= dt;
            a.next -= dt;
            let Some(i) = self.find(a.id).filter(|&i| !self.ents[i].dead) else {
                return false;
            };
            let foe = self.find(a.foe).filter(|&k| !self.ents[k].dead);
            let over = a.t <= 0.0 || foe.is_none();
            if over {
                self.fright_over(i);
                return false;
            }
            if a.next <= 0.0 {
                a.next = self.fright_turn(i, foe.unwrap(), a.on, !a.begun);
                a.begun = true;
            }
            true
        });
        // (whoever was frightened in the meantime)
        acts.append(&mut self.hearts.acts);
        self.hearts.acts = acts;
    }
    /// What they do now, and how long till they do more of it.
    fn fright_turn(&mut self, i: usize, foe: usize, on: usize, first: bool) -> f32 {
        let (fx, fy) = (self.ents[foe].x, self.ents[foe].y);
        let quiet = self.ents[i].say.t <= 0.0;
        let face = |g: &mut Game| {
            let e = &mut g.ents[i];
            e.path.truncate(1);
            if e.path.is_empty() {
                e.dir8 = dir8_of(fx - e.x, fy - e.y);
            }
        };
        let (says, col, wait): (&[&str], u32, f32) = match on {
            0 => {
                self.run_from(i, fx, fy);
                (
                    &[
                        "Run!",
                        "Mercy! Not me!",
                        "It is going to eat us!",
                        "Every man for himself!",
                    ],
                    0xffe0c0ff,
                    2.2,
                )
            }
            1 => {
                face(self);
                if self.ents[i].dist(fx, fy) < NEAR + 2.0 {
                    let guard = self.ents[i].k == EK::Npc(V_GUARD);
                    let dmg = self.rng.range(2, 5) + if guard { 4 } else { 0 };
                    let kind = if guard { FX_SHAFT } else { FX_STONE };
                    self.spell_fx(kind, i, foe, dmg, false);
                    self.sfx_at(sfx::S_SWING, i);
                }
                (
                    &[
                        "Have at it! Stones, everyone!",
                        "Not in MY street!",
                        "I am with thee, stranger!",
                        "Take that! And that!",
                    ],
                    0xffffffff,
                    1.8 + self.rng.f() * 0.8,
                )
            }
            2 => {
                face(self);
                (
                    &[
                        "To arms! To arms!",
                        "Help! Somebody! It is HERE!",
                        "Wake up! Wake up, all of you!",
                    ],
                    0xffe080ff,
                    3.0,
                )
            }
            _ => {
                face(self);
                (
                    &["...", "Is it real?", "I cannot feel my legs."],
                    0xd8d0c0ff,
                    3.0,
                )
            }
        };
        if quiet && (first || on == 2 || self.rng.chance(0.4)) {
            let line = *self.rng.pick(says);
            self.ents[i].talk(line, col);
        }
        wait
    }
    /// Away from (fx, fy), by the best way there is out of a few.
    fn run_from(&mut self, i: usize, fx: f32, fy: f32) {
        let (x, y) = self.ents[i].tile();
        let w = self.walker(i);
        let mut best: Option<(f32, Vec<(i32, i32)>)> = None;
        for (dx, dy) in DIRS {
            let (tx, ty) = (x + dx * 6, y + dy * 6);
            let far = (tx as f32 - fx).hypot(ty as f32 - fy);
            if best.as_ref().is_some_and(|b| b.0 >= far) || !self.map.passable_as(tx, ty, w) {
                continue;
            }
            if let Some(p) = self.map.find_path_as(x, y, tx, ty, 0, w) {
                if p.len() < 13 {
                    best = Some((far, p));
                }
            }
        }
        if let Some((_, p)) = best {
            self.ents[i].path = p;
            self.ents[i].running = true;
        }
    }
    fn fright_over(&mut self, i: usize) {
        let until = self.clock + 12.0;
        let id = self.ents[i].id;
        self.hearts.calm.push((id, until));
        self.ents[i].running = false;
        // home, if it was far they ran
        let ((x, y), (hx, hy)) = (self.ents[i].tile(), self.ents[i].home);
        let w = self.walker(i);
        if (x - hx).abs().max((y - hy).abs()) > 3 {
            if let Some(p) = self.map.find_path_as(x, y, hx, hy, 0, w) {
                self.ents[i].path = p;
            }
        }
    }
    /// The player has slain a monster at (x, y): whoever saw it thinks the
    /// better of them.
    pub(super) fn folk_saw(&mut self, x: f32, y: f32) {
        let fl = self.ents[0].fl;
        let seen: Vec<usize> = (1..self.ents.len())
            .filter(|&i| {
                let e = &self.ents[i];
                matches!(e.k, EK::Npc(_)) && !e.dead && e.fl == fl && e.dist(x, y) < 13.0
            })
            .collect();
        let mut thanked = false;
        for i in seen {
            // (a great deal the first time, and less and less)
            let r = self.regard(i);
            self.regard_by(i, ((FULL - r) / 6).clamp(1, 20));
            if !thanked && self.at_large(i) {
                thanked = true;
                let line = *self.rng.pick(&[
                    "Thou hast saved us!",
                    "Did you see that? DID you?",
                    "Bless thee, stranger. I'll not forget it.",
                    "Is it dead? Kick it. Is it dead?",
                ]);
                self.ents[i].talk(line, C_FOND);
            }
        }
    }

    // ------------------------------------------------------------ meeting

    fn meet(&mut self, i: usize) {
        let (r, day) = (self.regard(i), Sim::day(self.time) + 1);
        if r.abs() < SHOWN || self.heart(i).met_day == day || self.win != Win::None {
            return;
        }
        // (a witch lets nothing go by herself: one begs her pardon)
        if self.ents[i].k == EK::Npc(V_WITCH) {
            return;
        }
        if self.ents[i].say.t > 0.0 || !self.at_large(i) {
            return;
        }
        let Some(on) = self.move_of(i, MEET) else {
            return;
        };
        self.heart_mut(i).met_day = day;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        self.face_to(i, px, py);
        let (says, col): (&[&str], u32) = match on {
            0 => (
                &[
                    "There thou art! Good day to thee!",
                    "Look who it is! Well met!",
                    "I was telling them of thee only this morning.",
                ],
                C_FOND,
            ),
            1 => {
                let what = if self.rng.chance(0.5) {
                    "bread"
                } else {
                    "bandage"
                };
                let n = if what == "bread" { 1 } else { 3 };
                self.pl.add(Item::new(item_idx(what), n));
                let nm = cap(&self.ents[i].name);
                let label = Item::new(item_idx(what), n).label();
                self.msg(&format!("{nm} presses {label} into thy hand."), C_GOOD);
                (
                    &[
                        "Here. No, no: take it. Thou art too thin.",
                        "For the road. After what thou didst for us!",
                    ],
                    C_FOND,
                )
            }
            2 => {
                let e = &mut self.ents[i];
                e.path.truncate(1);
                e.dir8 = dir8_of(e.x - px, e.y - py);
                (
                    &[
                        "Hmph.",
                        "I do not see anybody there.",
                        "The air is bad here all of a sudden.",
                    ],
                    C_COLD,
                )
            }
            3 => {
                // the word goes round
                let (x, y) = (self.ents[i].x, self.ents[i].y);
                let about: Vec<usize> = (1..self.ents.len())
                    .filter(|&k| k != i && matches!(self.ents[k].k, EK::Npc(_)))
                    .filter(|&k| !self.ents[k].dead && self.ents[k].dist(x, y) < 8.0)
                    .take(4)
                    .collect();
                for k in about {
                    self.regard_by(k, -6);
                }
                (
                    &[
                        "That is the one! The one I told you of!",
                        "Count your spoons, everyone. Look who is here.",
                    ],
                    C_COLD,
                )
            }
            _ => {
                self.regard_by(i, -r);
                (
                    &[
                        "Oh, let it be. I was in a temper too, that day.",
                        "Life is short. Good day to thee, then.",
                    ],
                    C_FOND,
                )
            }
        };
        let line = *self.rng.pick(says);
        self.ents[i].talk(line, col);
    }

    // ------------------------------------------------- trade, and talk

    /// Will they have nothing to do with the player?
    pub fn spurns(&self, i: usize) -> bool {
        self.regard(i) <= SPURNS
    }
    /// How many times the price whoever is being traded with asks. (What the
    /// towns trade in between them is not haggled over.)
    pub fn heart_price(&self, d: &crate::data::ItemDef, p: i64) -> i64 {
        let Win::Vendor(id, false) = self.win else {
            return p;
        };
        let Some(i) = self
            .find(id)
            .filter(|_| !crate::economy::TRADE_WARES.contains(&d.id))
        else {
            return p;
        };
        let h = self.heart(i);
        let mut k = 100;
        if h.deal_day == Sim::day(self.time) + 1 {
            k += h.deal;
        }
        k += match self.regard(i) {
            r if r >= 50 => -5,
            r if r <= -SHOWN => 10,
            _ => 0,
        };
        ((p * k as i64 + 50) / 100).max(1)
    }
    /// What there is to ask of someone, besides their trade.
    pub fn heart_asks(&self, i: usize) -> Vec<(String, String)> {
        let id = self.ents[i].id;
        let (h, r, day) = (self.heart(i), self.regard(i), Sim::day(self.time) + 1);
        let mut out = vec![];
        if self.is_theirs(i) {
            let l = "This is thine, I think".to_string();
            out.push((l, format!("thief:return:{id}")));
        }
        let shop = !self.wares(i).is_empty();
        if r <= -SHOWN {
            let l = format!("I ask thy pardon \u{b7} {PARDON} gp");
            out.push((l, format!("heart:{id}:pardon")));
        }
        if shop && !self.spurns(i) && h.deal_day != day {
            let l = "Canst thou do me a better price?".to_string();
            out.push((l, format!("heart:{id}:haggle")));
        }
        // (nor is a child bought a drink)
        let grown = !(1..76).contains(&self.ents[i].size);
        let plain = grown
            && self.at_large(i)
            && matches!(self.ents[i].k, EK::Npc(V_FOLK | V_VILLAGER | V_GUARD));
        if plain && !shop && h.drink_day != day && !self.spurns(i) {
            let l = format!("Have a drink on me \u{b7} {DRINK} gp");
            out.push((l, format!("heart:{id}:drink")));
        }
        out
    }
    /// What they say first, when they feel strongly about the player.
    pub fn heart_says(&self, i: usize) -> Option<&'static str> {
        let k = (self.clock as usize / 4) % 2;
        Some(match self.regard(i) {
            r if r <= SPURNS => ["I have nothing to say to thee.", "Go away. Go on. Away."][k],
            r if r <= -SHOWN => ["Oh. It is thee.", "What is it THIS time?"][k],
            r if r >= 60 => [
                "My friend! What can I do for thee?",
                "For thee? Anything. Nearly anything.",
            ][k],
            r if r >= SHOWN => ["Ah, good to see thee!", "Thou again! Good."][k],
            _ => return None,
        })
    }
    pub(crate) fn heart_cmd(&mut self, id: u32, what: &str) {
        let Some(i) = self.find(id).filter(|_| !self.pl.ghost) else {
            return;
        };
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0 {
            return;
        }
        let cmd = format!("heart:{id}:{what}");
        if !self.heart_asks(i).iter().any(|a| a.1 == cmd) {
            return;
        }
        let day = Sim::day(self.time) + 1;
        let price = match what {
            "drink" => DRINK,
            "pardon" => PARDON,
            _ => 0,
        };
        if self.pl.gold < price {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= price;
        match what {
            "drink" => {
                self.heart_mut(i).drink_day = day;
                self.regard_by(i, 12);
                self.sfx_at(sfx::S_GULP, i);
                self.ents[i].talk("Thy health! And thy mother's!", C_FOND);
            }
            "pardon" => {
                let r = self.regard(i);
                self.regard_by(i, if r < -60 { 35 } else { -r });
                let line = if r < -60 {
                    "It is a beginning."
                } else {
                    "Well. We'll say no more about it."
                };
                self.ents[i].talk(line, C_FOND);
            }
            _ => {
                let Some(on) = self.move_of(i, HAGGLE) else {
                    return;
                };
                let h = self.heart_mut(i);
                h.deal_day = day;
                h.deal = [-15, -7, 0, 10][on];
                let (line, col) = [
                    (
                        "Thou wouldst take the bread from my children! Very well. Fifteen in the hundred off, for today.",
                        C_FOND,
                    ),
                    ("A little, then. Seven in the hundred. Tell nobody.", C_FOND),
                    ("The price is the price.", 0xf0ead8ff),
                    (
                        "A better PRICE? For THEE it has just gone up!",
                        C_COLD,
                    ),
                ][on];
                if on == 3 {
                    self.regard_by(i, -8);
                }
                self.ents[i].talk(line, col);
                self.msg(&format!("\"{line}\""), C_LORE);
            }
        }
        self.touch_ui();
    }

    // ------------------------------------------------------ the server

    /// What the decision server is to be asked: of whoever is near and has
    /// not been asked about today, as JSON. (Not often.)
    pub fn hearts_ask(&mut self) -> Option<String> {
        if self.clock < self.hearts.asked
            || self.sleep.is_some()
            || self.in_scene()
            || self.crow.is_some()
        {
            return None;
        }
        let day = Sim::day(self.time);
        self.hearts.advice.retain(|_, a| a.0 == day);
        let (px, py, fl) = (self.ents[0].x, self.ents[0].y, self.ents[0].fl);
        let mut near: Vec<(f32, usize)> = (1..self.ents.len())
            .filter(|&i| {
                let e = &self.ents[i];
                matches!(e.k, EK::Npc(_)) && e.fl == fl && e.dist(px, py) < 10.0
            })
            .filter(|&i| !self.hearts.advice.contains_key(&(self.ents[i].id, DANGER)))
            .map(|i| (self.ents[i].dist(px, py), i))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let near: Vec<usize> = (near.into_iter().map(|n| n.1))
            .filter(|&i| self.at_large(i))
            .take(ASK_MOST)
            .collect();
        if near.is_empty() {
            return None;
        }
        self.hearts.asked = self.clock + ASK_EVERY;
        let hour = if self.lamps_lit() { "night" } else { "day" };
        let q = crate::ui::esc;
        let folk: Vec<String> = near
            .into_iter()
            .map(|i| {
                let e = &self.ents[i];
                let EK::Npc(v) = e.k else { unreachable!() };
                let trade = match VENDORS[v].title {
                    "" => "one of the townsfolk",
                    t => t,
                };
                let mut s = format!(
                    "{{\"id\":{},\"name\":{},\"trade\":{},\"regard\":{}",
                    e.id,
                    q(&e.name),
                    q(trade),
                    self.regard(i)
                );
                for (case, name) in CASES.iter().enumerate() {
                    let may = self.case_moves(i, case);
                    if may.len() < 2 || (case == HAGGLE && self.wares(i).is_empty()) {
                        continue;
                    }
                    let may: Vec<String> =
                        (may.iter().map(|&m| format!("\"{}\"", MOVES[case][m]))).collect();
                    s += &format!(",\"{name}\":[{}]", may.join(","));
                }
                s + "}"
            })
            .collect();
        Some(format!(
            "{{\"day\":{day},\"hour\":\"{hour}\",\"folk\":[{}]}}",
            folk.join(",")
        ))
    }
    /// What it answered: `day;id:case:move=0.4,move=0.2;…`. How many people
    /// it was about. (What makes no sense is let be.)
    pub fn hearts_hear(&mut self, s: &str) -> usize {
        let mut p = s.trim().split(';');
        let today = Sim::day(self.time);
        if p.next().and_then(|d| d.parse::<i64>().ok()) != Some(today) {
            return 0;
        }
        let mut of = std::collections::BTreeSet::new();
        for one in p {
            let v: Vec<&str> = one.splitn(3, ':').collect();
            let [id, case, odds] = v[..] else { continue };
            let case = CASES.iter().position(|c| *c == case);
            let id = (id.parse::<u32>().ok()).filter(|&id| self.find(id).is_some());
            let (Some(id), Some(case)) = (id, case) else {
                continue;
            };
            let mut o: Odds = [0.0; MOST];
            for (m, v) in odds.split(',').filter_map(|x| x.split_once('=')) {
                let m = MOVES[case].iter().position(|x| *x == m);
                let v = v.parse::<f32>().ok().filter(|v| v.is_finite());
                if let (Some(m), Some(v)) = (m, v) {
                    o[m] = v.clamp(0.0, 1.0);
                }
            }
            if o.iter().sum::<f32>() > 0.01 {
                self.hearts.advice.insert((id, case), (today, o));
                of.insert(id);
            }
        }
        of.len()
    }

    // -------------------------------------------------- kept, and shown

    /// Who thinks best of the player, if anybody thinks well of them.
    pub(super) fn best_friend(&self) -> Option<String> {
        (self.hearts.of.iter())
            // (things have no friends, whatever has been said before them)
            .filter(|(k, h)| h.regard >= SHOWN && k.starts_with(char::is_uppercase))
            .max_by_key(|(_, h)| h.regard)
            .and_then(|(k, _)| k.split('@').next().map(String::from))
    }

    pub fn hearts_line(&self) -> String {
        let one = |(k, h): (&String, &Heart)| {
            format!(
                "{k},{},{},{},{},{},{}",
                h.regard, h.day, h.deal, h.deal_day, h.met_day, h.drink_day
            )
        };
        self.hearts.of.iter().map(one).collect::<Vec<_>>().join(";")
    }
    pub fn hearts_from(s: &str) -> Hearts {
        let mut out = Hearts::default();
        for one in s.split(';').take(KEPT) {
            let v: Vec<&str> = one.split(',').collect();
            let [k, rest @ ..] = &v[..] else { continue };
            let n: Vec<i64> = rest.iter().filter_map(|x| x.parse().ok()).collect();
            if let [regard, day, deal, deal_day, met_day, drink_day] = n[..] {
                let h = Heart {
                    regard: regard.clamp(-FULL as i64, FULL as i64) as i32,
                    day,
                    deal: deal.clamp(-15, 10) as i32,
                    deal_day,
                    met_day,
                    drink_day,
                };
                out.of.insert(k.to_string(), h);
            }
        }
        out
    }
    /// For the console: who is near, and what they think; or set it.
    pub(super) fn folk_console(&mut self, a: &[&str]) -> String {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let mut near: Vec<usize> = (1..self.ents.len())
            .filter(|&i| self.at_large(i) && self.ents[i].dist(px, py) < 10.0)
            .collect();
        near.sort_by(|&a, &b| {
            let d = |i: usize| self.ents[i].dist(px, py);
            d(a).total_cmp(&d(b))
        });
        if near.is_empty() {
            return "! there is nobody near by".into();
        }
        if let Some(n) = a.first() {
            let Ok(n) = n.parse::<i32>() else {
                return "! folk [regard, -100 to 100]".into();
            };
            for &i in &near {
                let by = n.clamp(-FULL, FULL) - self.regard(i);
                self.regard_by(i, by);
                self.heart_mut(i).met_day = 0;
            }
        }
        let day = Sim::day(self.time);
        let row = |&i: &usize| {
            let e = &self.ents[i];
            let told = (self.hearts.advice.get(&(e.id, DANGER))).filter(|x| x.0 == day);
            let by = match told {
                Some(x) => {
                    let m = (0..4).max_by(|&a, &b| x.1[a].total_cmp(&x.1[b]));
                    let m = MOVES[DANGER][m.unwrap_or(0)];
                    format!("the server: in danger most likely to {m}")
                }
                None => "the dice".into(),
            };
            format!("{} · regard {} · {by}", cap(&e.name), self.regard(i))
        };
        let (s, d) = self.hearts.drawn;
        let rows: Vec<String> = near.iter().take(10).map(row).collect();
        format!(
            "{}\n{s} moves by the server's word so far, {d} by the dice",
            rows.join("\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rowan", false, 0, "warrior", [0, 0, 0]);
        g.time = 0.3 * crate::sim::DAY;
        g
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs / 0.05) as usize {
            g.update(0.05);
        }
    }
    /// The player by someone of that trade.
    fn by(g: &mut Game, f: impl Fn(&Game, usize) -> bool) -> usize {
        let i = (1..g.ents.len())
            .find(|&i| g.at_large(i) && g.ents[i].fl == 0 && f(g, i))
            .unwrap();
        let (x, y) = g.ents[i].tile();
        g.console(&format!("tp {x} {y}"));
        i
    }
    fn shop(g: &Game, i: usize) -> bool {
        g.ents[i].k == EK::Npc(V_SMITH) && !g.wares(i).is_empty()
    }
    fn advise(g: &mut Game, i: usize, case: &str, mv: &str) {
        let (d, id) = (Sim::day(g.time), g.ents[i].id);
        assert_eq!(g.hearts_hear(&format!("{d};{id}:{case}:{mv}=1")), 1);
    }

    #[test]
    fn haggling_changes_the_price_for_that_day() {
        for (mv, pct) in [
            ("yield", 85),
            ("little", 93),
            ("firm", 100),
            ("offended", 110),
        ] {
            let mut g = game();
            let i = by(&mut g, shop);
            let id = g.ents[i].id;
            let d = &ITEMS[item_idx("healpotion")];
            g.win = Win::Vendor(id, false);
            let was = g.heart_price(d, 1000);
            assert_eq!(was, 1000);
            advise(&mut g, i, "haggle", mv);
            g.heart_cmd(id, "haggle");
            assert_eq!(g.heart_price(d, 1000), pct * 10, "{mv}");
            // once a day
            assert!(!g.heart_asks(i).iter().any(|a| a.1.ends_with("haggle")));
            assert_eq!(g.regard(i) < 0, mv == "offended");
            // never on what the towns trade in, and gone by tomorrow
            let ware = &ITEMS[item_idx(crate::economy::TRADE_WARES[0])];
            assert_eq!(g.heart_price(ware, 1000), 1000);
            g.time += crate::sim::DAY;
            assert_eq!(g.heart_price(d, 1000), 1000);
        }
    }

    #[test]
    fn whoever_cannot_bear_one_will_not_trade_till_pardon_is_asked() {
        let mut g = game();
        let i = by(&mut g, shop);
        let id = g.ents[i].id;
        g.regard_by(i, -70);
        g.win = Win::Ctx(id);
        let s = g.ui_json();
        assert!(!s.contains(":buy") && s.contains("pardon"), "{s}");
        g.ui_cmd(&format!("vendor:{id}:buy"));
        assert_eq!(g.win, Win::Ctx(id));
        g.pl.gold = 100;
        g.heart_cmd(id, "pardon");
        assert_eq!((g.pl.gold, g.regard(i)), (100 - PARDON, -35));
        g.win = Win::Ctx(id);
        assert!(g.ui_json().contains(":buy"));
        // it is kept, and it fades
        let h = Game::hearts_from(&g.hearts_line());
        assert_eq!(h.of, g.hearts.of);
        g.time += 20.0 * crate::sim::DAY;
        assert_eq!(g.regard(i), -25);
    }

    #[test]
    fn a_monster_near_and_they_do_as_they_are_minded() {
        for mv in MOVES[DANGER] {
            let mut g = game();
            // (away from the guards, who would make an end of it)
            let i = by(&mut g, |g, i| {
                let (x, y) = g.ents[i].tile();
                matches!(g.ents[i].k, EK::Npc(V_FOLK | V_VILLAGER))
                    && !g.map.guarded(x, y)
                    && g.map.building_at(x, y).is_none()
                    && g.map.realm(x, y) == crate::world::R_NORTH
            });
            g.console("god");
            advise(&mut g, i, "danger", mv);
            let (x, y) = g.ents[i].tile();
            let (x, y) = g.map.nearest_open(x + 3, y + 1, 3).unwrap();
            let id = g.nid();
            let mi = mon_idx("troll");
            let mut m = Ent::new(id, EK::Mon(mi), "a troll".into(), x, y, 900);
            m.home = (x, y);
            g.ents.push(m);
            let far = g.ents[i].dist(x as f32, y as f32);
            let me = g.ents[i].id;
            run(&mut g, 1.0);
            let on = g.hearts.acts.iter().find(|a| a.id == me).map(|a| a.on);
            assert_eq!(on, MOVES[DANGER].iter().position(|m| m == mv), "{mv}");
            run(&mut g, 4.0);
            let i = g.find(me).unwrap();
            let foe = g.find(id).unwrap();
            match *mv {
                "flee" => {
                    assert!(g.ents[i].dist(x as f32, y as f32) > far, "{mv}");
                }
                "help" => assert!(g.ents[foe].hp < 900, "nothing was thrown"),
                _ => {}
            }
            // it is slain, where they can see it (some run a long way): they
            // think the better of one, and go home
            (g.ents[foe].x, g.ents[foe].y) = (g.ents[i].x + 1.5, g.ents[i].y);
            g.damage(foe, 5000, true);
            assert!(g.regard(i) >= 15, "{mv}: {}", g.regard(i));
            run(&mut g, 25.0);
            assert!(!g.hearts.acts.iter().any(|a| a.id == me));
        }
    }

    #[test]
    fn in_town_the_guards_take_a_moment_and_no_more() {
        let mut g = game();
        by(&mut g, shop);
        g.console("spawn troll 1");
        let id = g.ents.last().unwrap().id;
        run(&mut g, 1.5);
        assert!(g.find(id).is_some_and(|i| !g.ents[i].dead));
        assert!(!g.hearts.acts.is_empty(), "nobody minded");
        run(&mut g, 2.0);
        assert!(g.find(id).is_none_or(|i| g.ents[i].dead));
        run(&mut g, 1.0);
        assert!(g.hearts.acts.is_empty());
    }

    #[test]
    fn they_greet_a_friend_and_turn_from_an_enemy_once_a_day() {
        for (r, mv) in [
            (70, "greet"),
            (70, "gift"),
            (-40, "snub"),
            (-40, "tell"),
            (-40, "forgive"),
        ] {
            let mut g = game();
            let i = by(&mut g, shop);
            g.regard_by(i, r);
            advise(&mut g, i, "meet", mv);
            let had: u32 = g.pl.pack.iter().map(|x| x.qty).sum();
            let id = g.ents[i].id;
            // (they may have been in the middle of a word with somebody)
            for _ in 0..6 {
                let i = g.find(id).unwrap();
                if g.heart(i).met_day > 0 {
                    break;
                }
                g.ents[i].say.t = 0.0;
                // (nor do they wait about, in the morning; and nobody says
                // good day with a wolf looking on)
                g.ents[1..]
                    .iter_mut()
                    .filter(|e| matches!(e.k, EK::Mon(_)))
                    .for_each(|e| e.dead = true);
                (g.ents[0].x, g.ents[0].y) = (g.ents[i].x, g.ents[i].y);
                run(&mut g, 1.0);
            }
            let i = g.find(id).unwrap();
            assert!(g.heart(i).met_day > 0, "{mv}");
            let has: u32 = g.pl.pack.iter().map(|x| x.qty).sum();
            assert_eq!(has > had, mv == "gift");
            assert_eq!(g.regard(i) == 0, mv == "forgive");
        }
    }

    #[test]
    fn a_garland_has_no_heart() {
        let mut g = game();
        g.console("festival midwinter");
        run(&mut g, 1.0);
        let f = g.fair.as_ref().expect("a fair");
        let i = g
            .find(f.cast.iter().find(|c| c.1.is_some()).unwrap().0)
            .unwrap();
        assert!(!g.at_large(i) && g.heart_asks(i).is_empty());
    }

    #[test]
    fn the_server_is_asked_about_who_is_near_and_not_often() {
        let mut g = game();
        by(&mut g, shop);
        let q = g.hearts_ask().unwrap();
        assert!(
            q.contains("\"folk\":[{\"id\":") && q.contains("\"haggle\":[\"yield\""),
            "{q}"
        );
        assert!(q.contains("\"danger\":[\"flee\",\"help\",\"shout\",\"watch\"]"));
        // (nothing of who the player is)
        assert!(!q.contains("Rowan"));
        assert!(g.hearts_ask().is_none(), "asked twice");
        let d = Sim::day(g.time);
        for bad in [
            "",
            "what?",
            &format!("{d};1:2"),
            &format!("{d};99999:danger:flee=1"),
        ] {
            assert_eq!(g.hearts_hear(bad), 0, "{bad}");
        }
        assert_eq!(g.hearts_hear(&format!("{};2:danger:flee=1", d + 1)), 0);
    }

    /// The server speaks of the same moves.
    #[test]
    fn the_server_knows_every_move() {
        let s = include_str!("../../server/src/index.js");
        for m in MOVES.iter().flat_map(|m| m.iter()) {
            assert!(s.contains(&format!("\n    {m}: '")), "{m}");
        }
    }
}
