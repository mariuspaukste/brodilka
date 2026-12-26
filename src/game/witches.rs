//! The witches of the woods (`world/witches.rs` says where, `bake/witch.rs`
//! draws their things).
//!
//! Six of them, deep in the woods of the North. Three keep a **cottage**.
//! Three live in a **hut on hen's legs**, that struts about its clearing: tap
//! it at peace and it turns, kneels, and opens its door, and she comes out to
//! see who it is. Walk away, and she goes in again and it gets up. Strike it
//! and it kicks, like a cock; it lets the matter drop when one runs.
//!
//! A witch sells herbs and potions, and buys gems. Besides:
//!
//! - **she reads the bones**, once a day, for nothing: when the moon will
//!   next be red, which town is in trouble, where another of them lives;
//! - **she fills a bottle out of the pot**, for two herbs and a little gold.
//!   It is one thing or another. Sometimes it is a hen;
//! - **she takes a curse off** for half of what a healer asks, but keeps what
//!   was in it: the blade is plain steel after;
//! - and one may be **rude** to her. It is not advised. A hen cannot fight,
//!   or cast, or be understood; it wears off in half a minute.
//!
//! By night, now and then, one of them crosses the sky over the woods.
use super::*;
use crate::economy::KINDS;
use crate::sim::Sim;

pub const HUT: &str = "henhut";
pub const FLYER: &str = "broomwitch";
/// how near one must be for her to stay out, and how long a hut takes to kneel
const STAY: f32 = 7.0;
const KNEEL: f32 = 1.4;
/// how far a hut follows a fight
const FORGIVE: f32 = 11.0;
/// how long one is a hen
pub const HEN: f32 = 30.0;
/// what the pot costs besides two herbs
const POT: i64 = 12;
const HERBS: [&str; 8] = ["ns", "mr", "gi", "ga", "bm", "sa", "ss", "bp"];
const C_WITCH: u32 = 0xc8a0e8ff;

/// Who they are, and what is on their minds, in the order of `Map::haunts`
/// (every other one is in a hut).
const WHO: [(&str, [&str; 4]); 6] = [
    (
        "Baba Kostra",
        [
            "It does not lay every day. When it does, one moves everything to one side of the kitchen.",
            "I wanted a cottage by a pond. One takes what follows one home.",
            "Thou hast manners. I had a pot ready for if thou hadst not.",
            "It is afraid of foxes. LOOK at the size of it. It is afraid of foxes.",
        ],
    ),
    (
        "Mother Sedge",
        [
            "Wipe thy feet. No: on the grass, dearie. I have only just got the floor to lie down.",
            "Nobody comes to a witch until it is too late. Then they ask for something quick.",
            "The skulls were here when I came. I have grown fond of the left one.",
            "They say in the village that I turned the miller into a toad. I did not. He was like that.",
        ],
    ),
    (
        "Baba Volosha",
        [
            "We were over by the river last week. It saw a cockerel. I would rather not speak of it.",
            "Hold on to the table when it scratches. And never, never throw it corn.",
            "One sleeps very well, once one is used to falling out of bed.",
            "It knows the way everywhere. It will not ASK, but it knows.",
        ],
    ),
    (
        "Granny Hemlow",
        [
            "It is parsley. Everybody always thinks that it is not parsley. That one is not parsley.",
            "The frog is only resting. We have an understanding.",
            "I can cure warts, melancholy, and husbands. The second takes longest.",
            "The cat says that thou mayst sit down. He does not say it to everyone.",
        ],
    ),
    (
        "Baba Zimka",
        [
            "Thirty years I have told it: left foot first. Thirty years of soup on the ceiling.",
            "A knight came once to slay us. It sat on him. It meant no harm; it was a cold night.",
            "It has a cold. Thou hast not heard a house sneeze? Stay a little.",
            "They built me a road to the door. By the Tuesday it was a road to nothing.",
        ],
    ),
    (
        "Old Marrable",
        [
            "I see thy whole life in the bottom of this cup. Also a tea leaf. That is the big thing, there.",
            "Do not eat the house. It is wattle. I do not know who started that.",
            "The one with the hut thinks herself better than the rest of us. She is only higher up.",
            "I had a prentice. She went to be a dentist. There is no telling them.",
        ],
    ),
];

/// The hut that kneels to the player, she who came out of it, and the night's
/// flight. (Not saved: in the morning it is all as it was.)
#[derive(Default, Debug)]
pub struct Coven {
    pub hut: u32,
    /// 0 standing, 1 down
    pub kneel: f32,
    pub out: u32,
    pub hen: f32,
    /// the huts that a quest has bidden sit, or rise: how far down each is,
    /// and whether it is to be
    pub(super) seats: Vec<(u32, f32, bool)>,
    fly_t: f32,
    pub flyer: u32,
    dir: (f32, f32),
    /// the day the bones were last read, and the pot last asked
    read: Option<i64>,
}

pub fn names_a_hut(i: &Ent) -> bool {
    match i.k {
        EK::Mon(m) => MONS[m].id == HUT,
        // (one that is somebody in a quest)
        _ => i.guise.is_some_and(|m| MONS[m].id == HUT),
    }
}

impl Game {
    pub fn is_hut(&self, i: usize) -> bool {
        self.ents[i].guise.is_none() && names_a_hut(&self.ents[i])
    }
    /// How far down a hut is: 0 on its feet, 1 on the ground.
    pub fn hut_down(&self, id: u32) -> f32 {
        if id != 0 && id == self.coven.hut {
            return self.coven.kneel;
        }
        (self.coven.seats.iter())
            .find(|s| s.0 == id)
            .map_or(0.0, |s| s.1)
    }
    /// A quest has it sit, or get up. (How it was to begin with is not seen
    /// to come about.)
    pub(super) fn hut_seat(&mut self, id: u32, down: bool) {
        match self.coven.seats.iter_mut().find(|s| s.0 == id) {
            Some(s) => s.2 = down,
            None => (self.coven.seats).push((id, down as i32 as f32, down)),
        }
    }
    /// A quest makes the player a hen for as long as it likes, or no longer.
    pub(super) fn hen_for(&mut self, yes: bool) {
        if yes {
            self.to_hen();
            self.coven.hen = 900.0;
        } else if self.is_hen() {
            self.unhen();
        }
    }
    /// Has the player been turned into a hen?
    pub fn is_hen(&self) -> bool {
        self.coven.hen > 0.0
    }

    /// Put the witches in their places. (By a chance of their own, so that
    /// the rest of the world comes out as it did before them.)
    pub(super) fn raise_witches(&mut self) {
        let was = self.rng.clone();
        for (k, h) in self.map.haunts.clone().into_iter().enumerate() {
            if h.hut {
                self.spawners.push(Spawner {
                    mon: mon_idx(HUT),
                    site: crate::sim::site_of(HUT),
                    x: h.x,
                    y: h.y,
                    r: 3,
                    max: 1,
                    t: 0.0,
                    den: false,
                });
                self.spawn(self.spawners.len() - 1);
            } else {
                self.witch_new(k, h.at);
            }
            // and what else lives there
            for (id, n) in [("cat", 1), ("hen", if h.hut { 0 } else { 3 })] {
                for j in 0..n {
                    let (x, y) = (h.x - 2 + j * 2, h.y + 1);
                    let Some((x, y)) = self.map.nearest_open(x, y, 2) else {
                        continue;
                    };
                    let mi = mon_idx(id);
                    let nid = self.nid();
                    let d = &MONS[mi];
                    let mut e = Ent::new(nid, EK::Mon(mi), d.name.to_string(), x, y, d.hp);
                    e.home = (x, y);
                    // (a black one)
                    e.look = if id == "cat" { 2 } else { self.rng.next_u32() };
                    self.ents.push(e);
                }
            }
        }
        self.rng = was;
        self.coven.fly_t = 20.0;
    }

    fn witch_new(&mut self, k: usize, (x, y): (i32, i32)) -> u32 {
        let id = self.nid();
        let name = format!("{}, a witch", WHO[k % WHO.len()].0);
        let mut e = Ent::new(id, EK::Npc(V_WITCH), name, x, y, 500);
        e.look = 77 + k as u32 * 1013;
        e.ai_t = 2.0;
        self.ents.push(e);
        id
    }

    /// Which of them entity `i` is, or whose hut it is.
    pub fn which_witch(&self, i: usize) -> usize {
        let (x, y) = self.ents[i].home;
        (0..self.map.haunts.len())
            .min_by_key(|&k| {
                let h = &self.map.haunts[k];
                (h.x - x).pow(2) + (h.y - y).pow(2)
            })
            .unwrap_or(0)
    }

    // ------------------------------------------------------- the huts

    /// A hut tapped at peace: it is asked, as is the custom, to turn round.
    pub(super) fn hut_hail(&mut self, i: usize) {
        if self.ents[i].combat.provoked {
            self.ents[i].talk("*it scratches the ground*", C_WITCH);
            return;
        }
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 6.0 {
            self.ents[i].talk("*it cocks its roof at you*", C_WITCH);
            return;
        }
        let id = self.ents[i].id;
        if self.coven.hut == id {
            return;
        }
        self.coven_shut();
        self.coven.hut = id;
        self.coven.kneel = 0.0;
        self.ents[i].path.truncate(1);
        let me = "Little hut, turn thy door to me!";
        self.ents[0].talk(me, 0xffffffff);
        self.sfx_at(sfx::S_CREAK, i);
    }

    /// She goes in, and it gets up.
    fn coven_shut(&mut self) {
        let out = std::mem::take(&mut self.coven.out);
        if out != 0 {
            if self.win == Win::Ctx(out) {
                self.win = Win::None;
                self.touch_ui();
            }
            self.despawn(&[out]);
        }
        self.coven.hut = 0;
    }

    /// A hut's turn: strut, kneel, or kick.
    pub(super) fn hut_tick(&mut self, i: usize, mi: usize, dt: f32) {
        let d = &MONS[mi];
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pd = self.ents[i].dist(px, py);
        let mine = self.coven.hut == self.ents[i].id;
        self.move_ent(i, d.mv, dt);
        let e = &mut self.ents[i];
        e.running = false;
        e.combat.swing = (e.combat.swing - dt).max(0.0);
        e.ai_t -= dt;
        e.busy_t -= dt;
        e.regen_t += dt;
        if e.regen_t > 3.0 {
            e.regen_t = 0.0;
            e.hp = (e.hp + d.regen).min(e.mhp);
        }
        if e.down_t > 0.0 {
            e.path.truncate(1);
            return;
        }
        if e.combat.provoked {
            if mine {
                self.coven_shut();
            }
            if self.pl.ghost || pd > FORGIVE {
                let e = &mut self.ents[i];
                e.combat.provoked = false;
                e.combat.target = 0;
                e.wait_t = 0.0;
                e.talk("*it shakes out its thatch, and sulks*", C_WITCH);
                return;
            }
            // (somebody at the window has an opinion of it)
            if self.ents[i].wait_t >= 0.0 {
                self.ents[i].wait_t = -1.0;
                self.sfx_at(sfx::S_SHRIEK, i);
                let cry = "\"MY HOUSE! At him, my chick! Mind the crockery!\"";
                self.ents[i].talk(cry, C_WITCH);
            }
            self.tree_fight(i, 0);
            return;
        }
        if mine {
            self.ents[i].path.truncate(1);
            if !self.ents[i].path.is_empty() {
                return;
            }
            if pd > STAY || self.pl.ghost {
                self.sfx_at(sfx::S_CREAK, i);
                self.coven_shut();
                return;
            }
            if self.coven.kneel < 1.0 {
                self.face_to(i, px, py);
                self.coven.kneel = (self.coven.kneel + dt / KNEEL).min(1.0);
            } else if self.coven.out == 0 {
                let (hx, hy) = self.ents[i].tile();
                // out of the door, on the player's side of it
                let (dx, dy) = ((px - hx as f32).signum(), (py - hy as f32).signum());
                let spot = [(dx, dy), (dx, 0.0), (0.0, dy), (1.0, 1.0)]
                    .into_iter()
                    .map(|(a, b)| (hx + a as i32, hy + b as i32))
                    .find(|&(x, y)| {
                        (x, y) != (hx, hy)
                            && self.map.passable(x, y)
                            && (x, y) != self.ents[0].tile()
                    })
                    .or_else(|| self.map.nearest_open(hx + 1, hy + 1, 3));
                let Some(at) = spot else { return };
                let k = self.which_witch(i);
                self.sfx_at(sfx::S_DOOR, i);
                let id = self.witch_new(k, at);
                self.coven.out = id;
                let w = self.ents.len() - 1;
                self.face_to(w, px, py);
                let line = *self.rng.pick(&[
                    "Who knows how to ask?",
                    "I smell a traveller.",
                    "Mind the step. It moves.",
                ]);
                self.ents[w].talk(line, C_WITCH);
            }
            return;
        }
        // it stands on one leg and another, and thinks of worms
        if self.ents[i].busy_t <= 0.0 && pd < 8.0 && self.rng.chance(dt * 0.12) {
            self.ents[i].busy_t = 20.0;
            let line = *self
                .rng
                .pick(&["*creak, creak*", "*bok*", "*a pan falls over, inside*"]);
            self.ents[i].talk(line, C_WITCH);
            self.sfx_at(sfx::S_CREAK, i);
        }
        if self.ents[i].ai_t <= 0.0 && self.ents[i].path.is_empty() && self.rng.chance(0.3) {
            self.ents[i].ai_t = 2.0 + self.rng.f() * 3.0;
            return;
        }
        self.wander(i);
    }

    // ------------------------------------------------- each moment of it

    pub(super) fn coven_tick(&mut self, dt: f32) {
        if self.coven.hen > 0.0 {
            self.coven.hen -= dt;
            self.pl.war = false;
            self.ents[0].combat.target = 0;
            if self.coven.hen <= 0.0 || self.pl.ghost {
                self.unhen();
            } else if self.rng.chance(dt * 0.25) {
                let cry = *self.rng.pick(&["Bok?", "Bok bok bok.", "BOK!"]);
                self.ents[0].talk(cry, 0xffffffff);
            }
        }
        for s in &mut self.coven.seats {
            let to = s.2 as i32 as f32;
            s.1 += (to - s.1).clamp(-dt / KNEEL, dt / KNEEL);
        }
        // whoever came out of a hut that is gone goes too
        if self.coven.hut != 0 && self.find(self.coven.hut).is_none_or(|i| self.ents[i].dead) {
            self.coven_shut();
        }
        self.broom_tick(dt);
    }

    /// One of them over the woods by night, from one side to the other.
    fn broom_tick(&mut self, dt: f32) {
        if let Some(i) = self
            .find(self.coven.flyer)
            .filter(|_| self.coven.flyer != 0)
        {
            let (dx, dy) = self.coven.dir;
            let bob = (self.clock * 1.7).sin() * 0.25;
            let e = &mut self.ents[i];
            e.x += dx * 6.5 * dt;
            e.y += dy * 6.5 * dt;
            e.anim.vz = 3.6 + bob;
            let gone = !(1.0..W as f32 - 1.0).contains(&e.x)
                || !(1.0..NORTH_H as f32 - 1.0).contains(&e.y)
                || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 24.0;
            if gone {
                self.despawn(&[self.coven.flyer]);
                self.coven.flyer = 0;
                self.coven.fly_t = 70.0 + self.rng.f() * 90.0;
            }
            return;
        }
        self.coven.flyer = 0;
        let (px, py) = self.ents[0].tile();
        let wild = self.lamps_lit()
            && self.ents[0].fl == 0
            && self.map.realm(px, py) == R_NORTH
            && self.map.building_at(px, py).is_none()
            && !self.map.guarded(px, py);
        if !wild {
            return;
        }
        self.coven.fly_t -= dt;
        if self.coven.fly_t > 0.0 {
            return;
        }
        self.fly_over();
    }
    /// She sets out from one side of the screen, for the other.
    pub(super) fn fly_over(&mut self) {
        let s = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        // (across the screen, which is along x and against y, and a little up
        // or down it)
        let tilt = (self.rng.f() - 0.5) * 0.7;
        let (dx, dy) = (s + tilt, -s + tilt);
        let l = dx.hypot(dy);
        self.coven.dir = (dx / l, dy / l);
        let off = 2.0 + self.rng.f() * 3.0;
        let (x, y) = (px - dx / l * 20.0 - off, py - dy / l * 20.0 - off);
        if x < 1.0 || y < 1.0 || x >= W as f32 - 1.0 || y >= NORTH_H as f32 - 1.0 {
            self.coven.fly_t = 5.0;
            return;
        }
        let mi = mon_idx(FLYER);
        let id = self.nid();
        let d = &MONS[mi];
        let mut e = Ent::new(
            id,
            EK::Mon(mi),
            d.name.to_string(),
            x as i32,
            y as i32,
            d.hp,
        );
        (e.x, e.y) = (x, y);
        e.dir8 = dir8_of(dx, dy);
        e.anim.vdir = e.dir8;
        e.anim.vz = 3.6;
        self.ents.push(e);
        self.coven.flyer = id;
        if self.rng.chance(0.6) {
            let line = *self
                .rng
                .pick(&["*cackles*", "*a long way up, somebody is humming*"]);
            let i = self.ents.len() - 1;
            self.ents[i].talk(line, C_WITCH);
            self.sfx_at(sfx::S_WIND, i);
        }
    }

    // ------------------------------------------------- what she does

    /// What a witch says, and what one may ask of her.
    pub fn witch_talk(&self, id: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let i = self.find(id)?;
        if self.ents[i].k != EK::Npc(V_WITCH) {
            return None;
        }
        // (she does not forget a word about her house: `hearts.rs`)
        let sore = self.heart_asks(i);
        if sore.iter().any(|a| a.1.ends_with(":pardon")) {
            let says = "\"I remember thee. Cluck, cluck.\"".to_string();
            let mut asks = self.tale_topics(i);
            asks.extend(sore.into_iter().take(1));
            return Some((vec![says], asks));
        }
        // (one whom a quest has brought has things of her own to say)
        let says: Vec<String> = match self.info(i) {
            Some(f) if !f.says.is_empty() => f.says.clone(),
            _ => (WHO[self.which_witch(i) % WHO.len()].1.iter())
                .map(|s| s.to_string())
                .collect(),
        };
        let n = (self.clock as usize / 6) % says.len();
        let mut asks = vec![];
        let mut ask = |l: String, w: &str| asks.push((l, format!("witch:{id}:{w}")));
        if self.coven.read != Some(Sim::day(self.time)) {
            ask("Read the bones for me".into(), "bones");
        }
        ask(
            format!("What is in the pot? \u{b7} 2 herbs, {POT} gp"),
            "pot",
        );
        if let Some(p) = self.lift_price() {
            ask(
                format!("Take this curse off me \u{b7} {} gp", p / 2),
                "curse",
            );
        }
        ask("What an ugly house!".into(), "rude");
        asks.insert(0, ("Buy".into(), format!("vendor:{id}:buy")));
        asks.insert(1, ("Sell".into(), format!("vendor:{id}:sell")));
        asks.splice(0..0, self.tale_topics(i));
        Some((vec![format!("\"{}\"", says[n])], asks))
    }

    pub(crate) fn witch_cmd(&mut self, id: u32, what: &str) {
        let Some((_, asks)) = self.witch_talk(id).filter(|_| !self.pl.ghost) else {
            self.win = Win::None;
            return;
        };
        // (only what was offered)
        if !asks.iter().any(|a| a.1 == format!("witch:{id}:{what}")) {
            return;
        }
        let i = self.find(id).unwrap();
        match what {
            "bones" => {
                self.coven.read = Some(Sim::day(self.time));
                self.sfx_at(sfx::S_RATTLE, i);
                let s = self.bones(i);
                self.msg(
                    "She shakes a cupful of small bones, and throws them down between you.",
                    C_SYS,
                );
                self.msg(&format!("\"{s}\""), C_LORE);
                self.ents[i].talk(&s, C_WITCH);
                self.win = Win::None;
            }
            "pot" => self.from_the_pot(i),
            "curse" => {
                let Some(price) = self.lift_price().map(|p| p / 2) else {
                    return;
                };
                if self.pl.gold < price {
                    self.msg("Thou canst not afford that.", C_WARN);
                    return;
                }
                self.pl.gold -= price;
                for slot in [&mut self.pl.weapon, &mut self.pl.shield, &mut self.pl.armor] {
                    if let Some(it) = slot.as_mut().filter(|it| it.cursed != 0) {
                        (it.cursed, it.magic) = (0, 0);
                    }
                }
                self.sfx_at(sfx::S_SPELL, i);
                self.msg("She takes hold of something that thou canst not see, pulls it out of the steel like a splinter, and puts it in a jar. It goes on moving. What is left is a plain honest thing.", C_GOOD);
            }
            "rude" => {
                self.win = Win::None;
                if self.pl.riding || self.pl.driving.is_some() {
                    self.ents[i].talk("Get down off that, and say it again.", C_WITCH);
                } else {
                    self.ents[i].talk("Is it? IS it?", C_WITCH);
                    self.regard_by(i, -40);
                    self.to_hen();
                }
            }
            _ => {}
        }
        self.touch_ui();
    }

    /// What is so, and what one would like to know.
    fn bones(&mut self, i: usize) -> String {
        let day = Sim::day(self.time);
        let every = bloodmoon::BLOOD_EVERY;
        let red = (every - 1 - day.rem_euclid(every)).rem_euclid(every);
        let moon = match red {
            0 => "The moon will come up red TONIGHT. Be under a roof.".to_string(),
            1 => "The moon will be red tomorrow night.".to_string(),
            n => format!("It is {n} nights until the red moon."),
        };
        let me = self.which_witch(i);
        let mut more = vec![];
        let north = |t: usize| crate::economy::region_of(t) == 1;
        for x in self.sim.economy.troubles.iter().filter(|x| north(x.key.1)) {
            let what = x.told(KINDS[x.key.0].name);
            more.push(format!("And I see trouble: {}.", what.to_lowercase()));
        }
        let others: Vec<usize> = (0..self.map.haunts.len()).filter(|&k| k != me).collect();
        for k in others {
            let h = self.map.haunts[k];
            let way = self.compass_to((h.x, h.y));
            let who = WHO[k % WHO.len()].0;
            more.push(if h.hut {
                format!("And {who} is {way} of here, in the woods; she and that hut of hers. Tell her that I want my ladle back.")
            } else {
                format!("And {who} is at home, {way} of here, in the woods. She is always at home.")
            });
        }
        if more.is_empty() {
            return moon;
        }
        format!("{moon} {}", self.rng.pick(&more))
    }

    /// Two herbs go in, and something comes out.
    fn from_the_pot(&mut self, i: usize) {
        let mut give = vec![];
        for h in HERBS {
            let id = item_idx(h);
            let have = self.pl.count(id);
            for _ in 0..have.min(2) {
                give.push(id);
            }
        }
        if give.len() < 2 {
            self.ents[i].talk("Two herbs, dearie. Any two. It is not particular.", C_WITCH);
            self.msg(
                "The pot wants two herbs of any kind, and thou hast not got them.",
                C_WARN,
            );
            return;
        }
        if self.pl.gold < POT {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= POT;
        for &id in &give[..2] {
            self.pl.take(id, 1);
        }
        self.sfx_at(sfx::S_GULP, i);
        let n = self.rng.range(0, 9);
        let (what, k) = match n {
            0..=2 => ("healpotion", 2),
            3 | 4 => ("manapotion", 2),
            5 => ("curepotion", 2),
            6 => ("nightsight", 3),
            7 => ("explopotion", 2),
            _ => ("", 0),
        };
        if what.is_empty() {
            self.win = Win::None;
            self.msg("She hands thee a ladleful. It tastes of feathers.", C_WARN);
            self.ents[i].talk("Ah. THAT was Tuesday's.", C_WITCH);
            self.to_hen();
            return;
        }
        let it = item_idx(what);
        self.pl.add(Item::new(it, k));
        self.msg(
            &format!(
                "She fills {k} bottles, sniffs at one, and writes on them: {}.",
                ITEMS[it].name
            ),
            C_GOOD,
        );
    }

    pub(super) fn to_hen(&mut self) {
        self.cancel_activity();
        self.coven.hen = HEN;
        let e = &mut self.ents[0];
        e.guise = Some(mon_idx("hen"));
        e.look = 1;
        self.sfx_me(sfx::S_SPELL);
        self.msg(
            "There is a smell of thunder, and everything gets very tall. Thou art a hen.",
            C_WARN,
        );
        self.touch_ui();
    }
    fn unhen(&mut self) {
        self.coven.hen = 0.0;
        self.ents[0].guise = None;
        self.sfx_me(sfx::S_SPELL);
        self.msg(
            "Thou hast hands again. Thou art still holding a worm.",
            C_SYS,
        );
        self.touch_ui();
    }
    pub(super) fn witch_console(&mut self, a: &[&str]) -> String {
        match a.first() {
            Some(&"fly") => {
                self.coven.fly_t = 0.0;
                self.fly_over();
                "she is on her way".into()
            }
            Some(&"talk") => {
                let (x, y) = (self.ents[0].x, self.ents[0].y);
                let who = (self.ents.iter())
                    .find(|e| !e.dead && e.k == EK::Npc(V_WITCH) && e.dist(x, y) < 9.0);
                match who.map(|e| e.id) {
                    Some(id) => {
                        self.win = Win::Ctx(id);
                        self.touch_ui();
                        "she is listening".into()
                    }
                    None => "! there is no witch near by".into(),
                }
            }
            Some(&"hen") => {
                self.to_hen();
                "bok".into()
            }
            _ => {
                let (x, y) = (self.ents[0].x, self.ents[0].y);
                let near = |&i: &usize| self.is_hut(i) && self.ents[i].dist(x, y) < 6.0;
                match (1..self.ents.len()).find(near) {
                    Some(i) => {
                        self.hut_hail(i);
                        "it has heard".into()
                    }
                    None => "! there is no hut near by (tp witch 1)".into(),
                }
            }
        }
    }
    /// A hen tries it: does it come to nothing?
    pub(super) fn hen_cannot(&mut self) -> bool {
        if self.is_hen() {
            self.ents[0].talk("Bok!", 0xffffffff);
        }
        self.is_hen()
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
    /// The player by the hut of the first of them.
    fn by_hut(g: &mut Game) -> usize {
        let i = (1..g.ents.len()).find(|&i| g.is_hut(i)).unwrap();
        let (x, y) = g.ents[i].tile();
        let (x, y) = g.map.nearest_open(x + 3, y + 2, 3).unwrap();
        g.console(&format!("tp {x} {y}"));
        i
    }

    #[test]
    fn a_hut_asked_nicely_kneels_and_she_comes_out_till_one_goes() {
        let mut g = game();
        assert_eq!((1..g.ents.len()).filter(|&i| g.is_hut(i)).count(), 3);
        let i = by_hut(&mut g);
        let hut = g.ents[i].id;
        g.hut_hail(i);
        run(&mut g, 4.0);
        assert_eq!((g.coven.hut, g.coven.kneel), (hut, 1.0));
        let w = g.find(g.coven.out).expect("nobody came out");
        assert_eq!(g.ents[w].k, EK::Npc(V_WITCH));
        assert!(g.ents[w].name.starts_with("Baba"), "{}", g.ents[w].name);
        let id = g.ents[w].id;
        let (says, asks) = g.witch_talk(id).unwrap();
        assert!(!says.is_empty() && asks.len() >= 5);
        // tapped, though her house stands behind her, it is she who answers
        g.apply_zoom();
        g.snap_camera();
        let (sx, sy) = g.scr_h(g.ents[w].x, g.ents[w].y, g.ents[w].anim.vz);
        g.tap(sx, sy - 24.0 * g.zoom);
        run(&mut g, 3.0);
        assert_eq!(g.win, Win::Ctx(id));
        // the bones, once a day
        g.witch_cmd(id, "bones");
        assert!(!g
            .witch_talk(id)
            .unwrap()
            .1
            .iter()
            .any(|a| a.1.ends_with("bones")));
        // off one goes: in she goes
        let (hx, hy) = g.map.start;
        g.console(&format!("tp {hx} {hy}"));
        run(&mut g, 0.5);
        assert_eq!((g.coven.hut, g.coven.out), (0, 0));
        assert!(g.find(id).is_none_or(|i| g.ents[i].dead));
    }

    #[test]
    fn whoever_is_rude_is_a_hen_for_a_while() {
        let mut g = game();
        let i = by_hut(&mut g);
        g.hut_hail(i);
        run(&mut g, 4.0);
        let id = g.coven.out;
        g.witch_cmd(id, "rude");
        assert!(g.is_hen() && g.ents[0].guise.is_some());
        g.begin_cast(0);
        assert!(!matches!(g.pl.action, Action::Cast { .. }));
        // (a hen can walk home)
        run(&mut g, HEN + 0.5);
        assert!(!g.is_hen() && g.ents[0].guise.is_none());
    }

    #[test]
    fn the_pot_takes_two_herbs_and_gives_something() {
        let mut g = game();
        let w = (1..g.ents.len())
            .find(|&i| g.ents[i].k == EK::Npc(V_WITCH))
            .unwrap();
        let id = g.ents[w].id;
        (g.pl.gold, g.coven.hen) = (1000, 0.0);
        g.pl.pack.clear();
        g.witch_cmd(id, "pot");
        assert_eq!(g.pl.gold, 1000);
        let mut hens = 0;
        for _ in 0..40 {
            g.pl.pack.clear();
            g.pl.add(Item::new(item_idx("ns"), 2));
            let had = g.pl.gold;
            g.witch_cmd(id, "pot");
            assert_eq!((g.pl.gold, g.pl.count(item_idx("ns"))), (had - POT, 0));
            hens += g.is_hen() as i32;
            assert!(g.is_hen() != (g.pl.pack.len() == 1));
            if g.is_hen() {
                g.unhen();
            }
        }
        assert!((1..20).contains(&hens), "{hens}");
    }

    #[test]
    fn struck_it_kicks_and_forgives_whoever_runs() {
        let mut g = game();
        let i = by_hut(&mut g);
        (g.ents[0].hp, g.ents[0].mhp) = (5000, 5000);
        let me = g.ents[0].id;
        g.ents[i].combat.provoked = true;
        g.ents[i].combat.target = me;
        run(&mut g, 14.0);
        assert!(g.ents[0].hp < 5000, "it never kicked");
        let (hx, hy) = g.map.start;
        g.console(&format!("tp {hx} {hy}"));
        run(&mut g, 0.5);
        assert!(!g.ents[i].combat.provoked);
    }

    #[test]
    fn by_night_one_of_them_goes_over_and_is_gone() {
        let mut g = game();
        by_hut(&mut g);
        g.time = (g.time / crate::sim::DAY).floor() * crate::sim::DAY + 0.72 * crate::sim::DAY;
        assert!(g.lamps_lit());
        g.fly_over();
        let id = g.coven.flyer;
        assert!(id != 0);
        let at = |g: &Game| g.find(id).map(|i| (g.ents[i].x, g.ents[i].y));
        let a = at(&g).unwrap();
        run(&mut g, 1.0);
        let b = at(&g).unwrap();
        assert!((a.0 - b.0).hypot(a.1 - b.1) > 4.0);
        run(&mut g, 9.0);
        assert!(g.coven.flyer != id);
    }
}
