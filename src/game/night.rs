//! The night, and where to spend it.
//!
//! The night passes on its own, but slowly: from the deep of the night till
//! first light the hours crawl (`NIGHT_SLOW`), so that a night lived through
//! awake is long, and full of what comes in the dark. Sleep and it is gone:
//! the sleeper wakes at first light. So a traveller watches the sky, makes
//! for an inn by dusk and pays for a room; or is caught out on the road, and
//! chooses between pressing on through the long dark, keeping a fire till
//! morning, and lying down beside it and risking what comes to it.
//!
//! - An inn (an innkeeper, or any barkeep: the pubs let rooms above) sells a
//!   room for the night: safe, and the player wakes whole.
//! - The player's own house is a bed for nothing.
//! - Sleeping rough wants a campfire burning beside the player, out of the
//!   towns, and somewhere not too cold: never in the North's winter, nor up
//!   among the mountains. It is free, but the dark may come to the fire
//!   before morning; and it mends less.
//!
//! Awake out of doors at night, off guarded ground, the player is set upon
//! now and then: a wolf pack, brigands on the road, the dead walking, bats,
//! a stumble in the dark, a cutpurse, the cold, a will-o'-the-wisp. A
//! lantern, a fire, the road or the wild, hiding and the cold each change
//! what is likely.
use super::*;
use crate::sim::DAY;

/// The deep of the night (a fraction of the day): from here till first
/// light the hours crawl.
pub const HOLD: f32 = 0.75;
/// The hour one wakes at: first light.
pub const WAKE: f32 = 0.97;
/// From this hour the inns let their rooms, and one may lie down.
pub const EVENING: f32 = 0.5;
/// The dusk warning, as the light goes.
const DUSK: f32 = 0.55;
/// How many times slower the clock turns by day (first light till
/// evening) than the calendar's `DAY` would have it: the day is long, the
/// evening and the night as they were.
pub const DAY_SLOW: f32 = 3.0;
/// How many times slower the clock turns in the deep of the night (from
/// `HOLD` till first light) for one awake: some five minutes of dark.
pub const NIGHT_SLOW: f32 = 3.0;
/// A room at an inn, in gold.
pub const ROOM: i64 = 20;
/// Seconds asleep (the screen dark) before the morning, or the waking.
pub const SLEEP_T: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bed {
    Inn,
    House,
    Rough,
}

#[derive(Clone, Copy, Debug)]
pub struct Sleep {
    pub bed: Bed,
    pub t: f32,
}

/// What may come in the dark.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Peril {
    Pack,
    Brigands,
    Dead,
    Bats,
    Stumble,
    Cutpurse,
    Cold,
    Wisp,
    /// a vampire steps out of the dark, near Castle Morvaine (`vampire.rs`)
    Vampire,
    Nothing,
}

impl Game {
    /// The hour of the day, 0..1.
    pub fn hour(&self) -> f32 {
        (self.time / DAY).fract()
    }

    /// The deep of the night: from `HOLD` till first light.
    pub fn deep_night(&self) -> bool {
        let h = self.hour();
        (HOLD..WAKE).contains(&h)
    }

    /// How fast the day's clock turns now: slower by day (`DAY_SLOW`), as it
    /// is by the calendar through the evening, and slower again in the deep
    /// of the night (`NIGHT_SLOW`).
    pub fn day_pace(&self) -> f32 {
        if self.deep_night() {
            1.0 / NIGHT_SLOW
        } else if self.evening() {
            1.0
        } else {
            1.0 / DAY_SLOW
        }
    }

    /// From dusk until first light.
    pub fn evening(&self) -> bool {
        let h = self.hour();
        h >= EVENING && h < WAKE
    }

    /// After the day's time has moved on from `before`: warn of the dusk and
    /// the dark, and greet the dawn of a night lived through awake.
    pub(super) fn night_signs(&mut self, before: f32) {
        let start = (before / DAY).floor() * DAY;
        let dusk = start + DUSK * DAY;
        let noon = start + 0.25 * DAY;
        if before < noon && self.time >= noon && self.feast_near() {
            self.msg(
                "The moon will be full tonight. They are carrying lamps down to the river at Kanakpur.",
                C_GOLD,
            );
        }
        let hold = start + HOLD * DAY;
        let dawn = start + WAKE * DAY;
        if before < dusk && self.time >= dusk && self.time < hold {
            if self.blood_moon_day() {
                self.blood_dusk();
            } else if self.feast_near() {
                self.msg(
                    "The first lamps are being lit upon the steps of Kanakpur.",
                    C_GOLD,
                );
            } else {
                self.msg(
                    "The light is going. Find an inn before dark: the night is no time to be abroad.",
                    C_WARN,
                );
            }
        }
        if before < hold && self.time >= hold {
            self.msg(
                "Night has fallen. The hours will crawl till first light: sleep them away at an inn, or by a fire if thou darest.",
                C_LORE,
            );
        }
        if before < dawn && self.time >= dawn && self.sleep.is_none() {
            self.msg(
                "The sky pales in the east. Thou hast lived through the night.",
                C_GOOD,
            );
        }
    }

    /// Too cold to sleep in the open: the North in winter, or up among
    /// the mountains.
    pub fn too_cold(&self, x: i32, y: i32) -> bool {
        if self.season_at(x, y) == Some(3) {
            return true;
        }
        (y - 2..=y + 2).any(|yy| (x - 2..=x + 2).any(|xx| self.map.tile(xx, yy) == T_MOUNT))
    }

    /// Out in the dark, where the night's perils can find the player.
    pub fn exposed(&self) -> bool {
        if !self.created || self.pl.ghost || self.pl.sailing || self.sleep.is_some() {
            return false;
        }
        if self.daylight().0 < 0.3 {
            return false;
        }
        let (x, y) = self.ents[0].tile();
        self.ents[0].fl == 0
            && self.map.outdoors(x, y)
            && self.map.building_at(x, y).is_none()
            && !self.map.homely(x, y)
            && !self.in_void()
            && !self.below()
            && !self.map.in_astra(x, y)
    }

    /// Foes about that would not let the player sleep.
    pub(super) fn foes_near(&self) -> bool {
        let pid = self.ents[0].id;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        self.ents.iter().skip(1).any(|e| {
            !e.dead
                && matches!(e.k, EK::Mon(m) if !MONS[m].passive && !MONS[m].domestic)
                && e.pet == 0
                && (e.combat.target == pid || e.dist(px, py) < 6.0)
                && e.dist(px, py) < 14.0
        })
    }

    /// Where the player could lie down now without paying, if anywhere:
    /// for the HUD's Sleep button.
    pub fn bed_here(&self) -> Option<Bed> {
        if !self.created || self.pl.ghost || self.sleep.is_some() || !self.evening() {
            return None;
        }
        if self.in_own_house() {
            return Some(Bed::House);
        }
        let (x, y) = self.ents[0].tile();
        (self.exposed_ground(x, y) && self.near_fire() && !self.too_cold(x, y))
            .then_some(Bed::Rough)
    }

    /// Open ground out of the towns, where one might lie down by a fire.
    fn exposed_ground(&self, x: i32, y: i32) -> bool {
        self.ents[0].fl == 0
            && self.map.outdoors(x, y)
            && self.map.building_at(x, y).is_none()
            && !self.map.homely(x, y)
            && !self.pl.sailing
    }

    /// The Sleep button (Z): in the player's own house, or by a campfire in
    /// the open; or why not.
    pub(crate) fn sleep_cmd(&mut self) {
        if !self.created || self.pl.ghost || self.sleep.is_some() {
            return;
        }
        if !self.evening() {
            self.msg("It is broad day. Thou art not tired yet.", C_WARN);
            return;
        }
        if self.in_own_house() {
            self.lie_down(Bed::House);
            return;
        }
        let (x, y) = self.ents[0].tile();
        if self.map.homely(x, y) {
            self.msg(
                "The watch will not have thee sleeping in the street. Take a room at the inn.",
                C_WARN,
            );
            return;
        }
        if !self.exposed_ground(x, y) {
            self.msg("There is nowhere to lie down here.", C_WARN);
            return;
        }
        if self.too_cold(x, y) {
            self.msg(
                "It is too cold to sleep out here. Thou wouldst not wake again.",
                C_WARN,
            );
            return;
        }
        if !self.near_fire() {
            self.msg(
                "Thou wilt not close thine eyes in the open dark without a fire. Kindle one first.",
                C_WARN,
            );
            return;
        }
        self.lie_down(Bed::Rough);
    }

    /// A room for the night, from the innkeeper or barkeep with this id.
    pub(crate) fn take_room(&mut self, id: u32) {
        let Some(i) = self.find(id) else {
            return;
        };
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > TALK_REACH {
            self.msg("Thou art too far away.", C_WARN);
            return;
        }
        let EK::Npc(v) = self.ents[i].k else {
            return;
        };
        if !self.lets_rooms(i, v) || self.pl.ghost {
            return;
        }
        if !self.evening() {
            self.talk_npc(
                i,
                "The rooms are let from dusk. Come back when the light goes.",
            );
            return;
        }
        if self.pl.gold < self.room_price() {
            self.talk_npc(
                i,
                "No coin, no bed. The stable is free, if thou'lt share it.",
            );
            return;
        }
        if self.foes_near() {
            self.msg("Not with foes at thy heels.", C_WARN);
            return;
        }
        self.pl.gold -= self.room_price();
        let price = self.room_price();
        self.msg(&format!("You pay {price} gold for a room."), C_GOLD);
        self.talk_npc(i, "Up the stair, second door. Mind the step.");
        self.lie_down(Bed::Inn);
    }

    /// Does this keeper let rooms? Every barkeep, and the provisioner of an
    /// inn.
    pub fn lets_rooms(&self, i: usize, v: usize) -> bool {
        if v == V_BARKEEP {
            return true;
        }
        if v != V_PROV {
            return false;
        }
        let (hx, hy) = self.ents[i].home;
        self.map.building_at(hx, hy).is_some_and(|b| {
            self.map.buildings[b].vendor == V_PROV && self.map.buildings[b].style & !FACE_S == 2
        })
    }

    fn talk_npc(&mut self, i: usize, s: &str) {
        self.ents[i].talk(s, C_SYS);
        let name = self.ents[i].name.clone();
        self.msg(&format!("{name}: {s}"), C_SYS);
    }

    fn lie_down(&mut self, bed: Bed) {
        if bed != Bed::Inn && self.foes_near() {
            self.msg("Thou canst not sleep with foes about.", C_WARN);
            return;
        }
        if self.pl.riding {
            self.dismount();
        }
        self.ents[0].path.truncate(1);
        self.pl.held.clear();
        self.pl.action = Action::None;
        self.pl.war = false;
        self.win = Win::None;
        self.sleep = Some(Sleep { bed, t: 0.0 });
        self.msg(
            match bed {
                Bed::Inn => "You climb into a bed that smells of other travellers, and sleep.",
                Bed::House => "You bar thy door and lie down in thine own bed.",
                Bed::Rough => "You wrap thy cloak about thee by the fire, and close thine eyes.",
            },
            C_SYS,
        );
        self.touch_ui();
    }

    /// How dark the screen is with sleep, 0..1: it closes over, and opens
    /// again on waking.
    pub fn sleep_shade(&self) -> f32 {
        match self.sleep {
            Some(s) => (s.t / 0.8).min(1.0),
            None => self.wake_shade.max(self.scene_shade),
        }
    }

    /// Asleep, the night passes; or, out of doors, it may not.
    pub(super) fn sleep_tick(&mut self, dt: f32) {
        self.wake_shade = (self.wake_shade - dt * 0.7).max(0.0);
        let Some(mut s) = self.sleep else {
            return;
        };
        s.t += dt;
        self.sleep = Some(s);
        if s.t < SLEEP_T {
            return;
        }
        self.sleep = None;
        self.wake_shade = 1.0;
        if s.bed == Bed::Rough && self.rng.chance(self.rough_risk()) {
            self.woken();
        } else if s.bed != Bed::Rough && self.revenant_comes() {
            // a grave-robber sleeps nowhere safe (`graves.rs`)
            self.revenant();
        } else {
            self.morning(s.bed);
        }
        self.touch_ui();
    }

    /// Struck while asleep: awake at once.
    pub(super) fn startle(&mut self) {
        if self.sleep.take().is_some() {
            self.wake_shade = 0.6;
            self.msg("You wake with a start!", C_WARN);
        }
    }

    /// The chance the dark comes to a sleeper's fire before morning.
    pub fn rough_risk(&self) -> f32 {
        let (x, y) = self.ents[0].tile();
        let mut r = 0.45 - self.pl.sk(CAMPING) / 100.0 * 0.25;
        if self.map.road[idx(x, y)] {
            r += 0.15;
        }
        if self.pl.hidden {
            r -= 0.1;
        }
        if self.blood_moon() {
            return (r + 0.2).clamp(0.3, 0.8);
        }
        r.clamp(0.1, 0.6)
    }

    /// Slept through: first light.
    fn morning(&mut self, bed: Bed) {
        let start = (self.time / DAY).floor() * DAY;
        let wake = start + WAKE * DAY;
        if self.time < wake {
            self.time = wake;
        }
        let p = &mut self.ents[0];
        match bed {
            Bed::Rough => {
                p.hp = p.hp.max(p.mhp * 3 / 4);
                p.mana = p.mana.max(p.mmana * 3 / 4);
            }
            _ => {
                p.hp = p.mhp;
                p.mana = p.mmana;
            }
        }
        // the fires have burned down to embers in the night
        for f in self.pl.fires.iter_mut() {
            f.2 = f.2.min(20.0);
        }
        if bed == Bed::Rough {
            self.gain(CAMPING, true);
        } else {
            self.rest_rot();
        }
        // what came out in the dark goes back into it, unless it is upon
        // the player
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let folk = std::mem::take(&mut self.night_folk);
        for id in folk {
            if let Some(i) = self.find(id) {
                if self.ents[i].dist(px, py) > 10.0 {
                    self.ents[i].dead = true;
                } else {
                    self.night_folk.push(id);
                }
            }
        }
        self.night_t = 20.0;
        self.msg(
            match bed {
                Bed::Inn => "You wake at first light, rested and whole. Somewhere below, bread is baking.",
                Bed::House => "You wake at first light in thine own bed, rested and whole.",
                Bed::Rough => "You wake stiff and cold by the embers, at first light. The night has passed thee by.",
            },
            C_GOOD,
        );
    }

    /// Slept rough, and the dark came to the fire.
    fn woken(&mut self) {
        let p = &mut self.ents[0];
        p.hp = (p.hp + p.mhp / 5).min(p.mhp);
        let (x, y) = self.ents[0].tile();
        let road = self.map.road[idx(x, y)];
        let roll = self.rng.f();
        if roll < 0.15 && self.pl.gold > 10 {
            let lost = (self.pl.gold / 5).clamp(5, 200);
            self.pl.gold -= lost;
            self.msg(
                &format!("You wake in the dark to find thy purse lighter by {lost} gold, and footsteps going away."),
                C_WARN,
            );
            return;
        }
        if roll < 0.3 {
            for f in self.pl.fires.iter_mut() {
                f.2 = f.2.min(0.5);
            }
            let dmg = self.rng.range(4, 9);
            self.msg(
                "Thy fire has died, and the cold has woken thee. It is still night.",
                C_WARN,
            );
            self.hurt_by_night(dmg);
            return;
        }
        self.msg(
            "You wake in the dark. Something is moving beyond the firelight!",
            C_WARN,
        );
        let peril = if road && roll < 0.65 {
            Peril::Brigands
        } else if roll < 0.85 {
            Peril::Pack
        } else {
            Peril::Dead
        };
        self.peril(peril, 3, 6);
    }

    /// The night's perils, awake out of doors.
    pub(super) fn night_tick(&mut self, dt: f32) {
        if !self.exposed() {
            // a moment's grace on coming out into the dark
            self.night_t = self.night_t.max(12.0);
            return;
        }
        self.night_t -= dt;
        if self.night_t > 0.0 {
            return;
        }
        self.night_t = self.rng.range(35, 65) as f32 + if self.near_fire() { 25.0 } else { 0.0 };
        // under the red moon the night comes twice as often
        if self.blood_moon() {
            self.night_t *= 0.5;
        }
        let p = self.pick_peril();
        self.peril(p, 6, 10);
    }

    /// Which peril comes, by where the player is and how they go.
    pub fn pick_peril(&mut self) -> Peril {
        let (x, y) = self.ents[0].tile();
        let road = self.map.road[idx(x, y)];
        let fire = self.near_fire();
        let lit = self.lamp_lit();
        let cold = self.too_cold(x, y);
        let hid = self.pl.hidden;
        let mut w: Vec<(Peril, f32)> = vec![
            (
                Peril::Pack,
                if road { 1.0 } else { 3.0 } * if fire { 0.5 } else { 1.0 },
            ),
            (
                Peril::Brigands,
                if road { 3.0 } else { 1.0 } * if lit { 1.5 } else { 1.0 },
            ),
            (Peril::Dead, 1.5),
            (Peril::Bats, 1.0),
            (
                Peril::Stumble,
                if lit || fire {
                    0.0
                } else if road {
                    1.0
                } else {
                    2.5
                },
            ),
            (Peril::Cutpurse, if self.pl.gold > 20 { 1.5 } else { 0.0 }),
            (
                Peril::Cold,
                if fire {
                    0.0
                } else if cold {
                    3.0
                } else {
                    0.5
                },
            ),
            (Peril::Wisp, if road { 0.5 } else { 1.0 }),
            (
                Peril::Vampire,
                if self.pl.vampire || self.count_slain && !self.map.near_morv(x, y, 15) {
                    0.0
                } else if self.map.near_morv(x, y, 25) {
                    2.0
                } else if self.map.near_morv(x, y, 60) {
                    0.8
                } else {
                    0.0
                },
            ),
            (Peril::Nothing, 1.0),
        ];
        // the fallen are half kin to the dead (`karma.rs`), and the wisps
        // let the virtuous be
        for (p, f) in w.iter_mut() {
            match p {
                Peril::Dead => {
                    *f *= self.dead_kinship() * if self.blessed() { 0.5 } else { 1.0 };
                    // under grave dust they don't know you from their own
                    if self.dusted() {
                        *f = 0.0;
                    }
                }
                Peril::Wisp if self.pl.karma >= karma::VIRTUOUS => *f = 0.0,
                _ => {}
            }
        }
        if self.curse_draws_dead() {
            // a worn curse calls to the dead
            for (p, f) in w.iter_mut() {
                if *p == Peril::Dead {
                    *f *= 2.5;
                }
            }
        }
        if self.blood_moon() {
            // the red moon seldom passes anyone by, and the dead walk
            for (p, f) in w.iter_mut() {
                match p {
                    Peril::Nothing => *f *= 0.05,
                    Peril::Vampire => *f *= 2.0,
                    Peril::Dead => *f *= 3.0,
                    Peril::Pack | Peril::Wisp => *f *= 1.5,
                    _ => {}
                }
            }
        }
        if hid {
            // the hidden are passed by more often than found
            for (p, f) in w.iter_mut() {
                if matches!(p, Peril::Pack | Peril::Brigands | Peril::Cutpurse) {
                    *f *= 0.4;
                }
            }
        }
        let total: f32 = w.iter().map(|e| e.1).sum();
        let mut r = self.rng.f() * total;
        for (p, f) in w {
            if r < f {
                return p;
            }
            r -= f;
        }
        Peril::Nothing
    }

    /// The peril befalls the player; creatures come from `near`..`far` tiles off.
    pub fn peril(&mut self, p: Peril, near: i32, far: i32) {
        let (x, y) = self.ents[0].tile();
        let wild = if self.map.in_sunken(x, y) {
            // in Velaquara's drowned quarter, rats out of the water
            "rat"
        } else if self.map.tropic(x, y) {
            "tiger"
        } else if self.map.in_desert(x, y) {
            "jackal"
        } else {
            "wolf"
        };
        match p {
            Peril::Pack => {
                let n = if wild == "tiger" {
                    1
                } else if wild == "rat" {
                    self.rng.range(4, 6)
                } else {
                    self.rng.range(2, 3)
                };
                if self.night_spawn(wild, n, near, far) > 0 {
                    self.msg(
                        match wild {
                            "tiger" => "A low cough in the dark, and the smell of a great cat.",
                            "jackal" => "Yipping in the dunes, coming closer. Jackals!",
                            "rat" => "Splashing in the black water, and squealing. A swarm of rats comes out of the drowned houses!",
                            _ => "A howl, close by, and another answering. Eyes in the dark!",
                        },
                        C_WARN,
                    );
                }
            }
            Peril::Brigands => {
                let n = self.rng.range(2, 3);
                if self.night_spawn("brigand", n, near, far) > 0 {
                    self.msg(
                        "Shapes step out of the dark: \"Thy purse, traveller, or thy throat!\"",
                        C_WARN,
                    );
                }
            }
            Peril::Dead => {
                let who = if self.rng.chance(0.5) {
                    "skeleton"
                } else {
                    "zombie"
                };
                let n = self.rng.range(2, 3);
                if self.night_spawn(who, n, near.min(4), far.min(7)) > 0 {
                    self.msg("The ground heaves. The dead are walking tonight!", C_WARN);
                }
            }
            Peril::Bats => {
                if self.night_spawn("mongbat", 3, near, far) > 0 {
                    self.msg("Leathery wings whirr over thy head!", C_WARN);
                }
            }
            Peril::Stumble => {
                let dmg = self.rng.range(3, 8);
                if self.pl.riding && self.on_elephant() {
                    // an elephant feels its way with its trunk, and does not fall
                    let w = self.steed_word();
                    self.msg(
                        &format!("Thy {w} stops dead in the dark, and feels the ground ahead with its trunk."),
                        C_SYS,
                    );
                } else if self.pl.riding {
                    self.msg(
                        "Thy horse puts a foot in a hole in the dark, and throws thee!",
                        C_WARN,
                    );
                    self.dismount();
                } else {
                    self.msg("You stumble in the dark and fall hard. A lantern would have shown the way.", C_WARN);
                }
                if !(self.pl.riding && self.on_elephant()) {
                    self.hurt_by_night(dmg);
                    if !self.pl.ghost {
                        self.knock_down(0, 1.6);
                    }
                }
            }
            Peril::Cutpurse => {
                let catch = (self.pl.dex as f32 / 100.0 * 0.6).clamp(0.1, 0.6);
                if self.rng.chance(catch) {
                    self.msg("A hand at thy belt in the dark! You seize it, and the thief twists free and runs.", C_SYS);
                } else {
                    let lost = (self.pl.gold / 10).clamp(5, 150).min(self.pl.gold);
                    self.pl.gold -= lost;
                    self.msg(
                        &format!("Someone brushes past thee in the dark. Thy purse is {lost} gold lighter."),
                        C_WARN,
                    );
                    self.touch_ui();
                }
            }
            Peril::Cold => {
                let dmg = self.rng.range(2, 6);
                self.msg(
                    "The cold gets into thy bones. A fire would keep it off.",
                    C_WARN,
                );
                self.hurt_by_night(dmg);
            }
            Peril::Wisp => {
                self.msg("A pale light bobs ahead. You follow it a while, before you come to thyself, lost.", C_LORE);
                let p = &mut self.ents[0];
                p.mana -= p.mana / 2;
                self.astray(6);
            }
            Peril::Vampire => {
                if self.night_spawn("vampire", 1, near.min(5), far.min(8)) > 0 {
                    self.msg(
                        "A tall figure in black steps out of the dark, smiling with too many teeth.",
                        C_WARN,
                    );
                }
            }
            Peril::Nothing => {
                let s = *self.rng.pick(&[
                    "Something walks beside thee, just out of sight. Then it is gone.",
                    "Far off, someone is screaming. Then they stop.",
                    "An owl. Only an owl.",
                    "You could swear the trees have moved closer.",
                ]);
                self.msg(s, C_LORE);
            }
        }
        self.touch_ui();
    }

    /// Hurt by the night itself: armour does not help against the cold or
    /// a fall.
    fn hurt_by_night(&mut self, dmg: i32) {
        if self.pl.ghost || self.dev.god {
            return;
        }
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        self.float(x, y, &dmg.to_string(), 0xff5040ff);
        self.sfx_me(sfx::S_HURT);
        let p = self.pm();
        p.hp -= dmg;
        p.anim.hurt = 1.0;
        self.hud_ver += 1;
        if self.ents[0].hp <= 0 {
            self.kill_player();
        }
    }

    /// Led astray: set down somewhere within `r` tiles.
    fn astray(&mut self, r: i32) {
        let (x, y) = self.ents[0].tile();
        for _ in 0..40 {
            let nx = x + self.rng.range(-r, r);
            let ny = y + self.rng.range(-r, r);
            if (nx, ny) != (x, y)
                && self.map.passable(nx, ny)
                && self.map.reach[idx(nx, ny)]
                && self.exposed_ground(nx, ny)
                && !self.ents.iter().any(|e| !e.dead && e.tile() == (nx, ny))
            {
                let p = &mut self.ents[0];
                p.x = nx as f32;
                p.y = ny as f32;
                p.path.clear();
                self.pl.held.clear();
                return;
            }
        }
    }

    /// Creatures of the night come for the player, out of the dark between
    /// `near` and `far` tiles off; how many came.
    pub(super) fn night_spawn(&mut self, id: &str, n: i32, near: i32, far: i32) -> i32 {
        let mi = mon_idx(id);
        // one more of them under the red moon, and all of them blood-mad
        let red = self.blood_moon();
        let n = if red { n + 1 } else { n };
        let (px, py) = self.ents[0].tile();
        let pid = self.ents[0].id;
        let mut made = 0;
        for _ in 0..n * 30 {
            if made >= n {
                break;
            }
            let a = self.rng.f() * std::f32::consts::TAU;
            let d = self.rng.range(near, far) as f32;
            let x = px + (a.cos() * d).round() as i32;
            let y = py + (a.sin() * d).round() as i32;
            if !inb(x, y)
                || !self.map.passable(x, y)
                || !self.map.reach[idx(x, y)]
                || self.map.homely(x, y)
                || !self.map.outdoors(x, y)
                || self.ents.iter().any(|e| !e.dead && e.tile() == (x, y))
            {
                continue;
            }
            let d = &MONS[mi];
            let eid = self.nid();
            let mut e = Ent::new(eid, EK::Mon(mi), d.name.to_string(), x, y, d.hp);
            e.home = (px, py);
            e.spawner = -1;
            e.combat.target = pid;
            e.ai_t = self.rng.f();
            if d.caster.len() > 0 {
                e.mana = 200;
                e.mmana = 200;
            }
            if red {
                Game::blood_mad(&mut e);
            }
            self.ents.push(e);
            self.night_folk.push(eid);
            made += 1;
        }
        made
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// a new game, the player out on open grass in the wild
    fn out_in_the_wild() -> Game {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "woodsman", [0, 0, 0]);
        let (x, y) = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(x, y)| x % 3 == 0 && y % 3 == 0)
            .find(|&(x, y)| {
                (-4..=4).all(|d| {
                    (-4..=4).all(|e| {
                        g.map.passable(x + d, y + e)
                            && g.map.outdoors(x + d, y + e)
                            && !g.map.homely(x + d, y + e)
                            && g.map.tile(x + d, y + e) == T_GRASS
                            && g.map.realm(x + d, y + e) == crate::world::R_NORTH
                            && g.map.reach[idx(x + d, y + e)]
                            && !g.map.road[idx(x + d, y + e)]
                    })
                }) && !(-2..=2).any(|d| (-2..=2).any(|e| g.map.tile(x + d, y + e) == T_MOUNT))
                    && g.map.building_at(x, y).is_none()
            })
            .expect("open grass in the wild");
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        // out of winter
        while g.too_cold(x, y) {
            g.time += DAY;
        }
        g
    }

    fn at_hour(g: &mut Game, h: f32) {
        let day = (g.time / DAY).floor();
        g.time = day * DAY + h * DAY;
    }

    #[test]
    fn the_day_turns_slowly_and_the_evening_as_before() {
        let mut g = Game::new(1997);
        g.create("Lark", false, 0, "warrior", [0, 0, 0]);
        g.time = 0.2 * DAY; // morning
        let t0 = g.time;
        for _ in 0..60 {
            g.update(0.1);
        }
        assert!(
            ((g.time - t0) - 6.0 / DAY_SLOW).abs() < 0.01,
            "by day: {}",
            g.time - t0
        );
        g.time = 0.6 * DAY; // evening
        let t0 = g.time;
        for _ in 0..60 {
            g.update(0.1);
        }
        assert!(
            ((g.time - t0) - 6.0).abs() < 0.01,
            "by evening: {}",
            g.time - t0
        );
    }

    #[test]
    fn the_long_night_passes_even_for_one_awake() {
        let mut g = out_in_the_wild();
        g.dev.god = true;
        // the deep of the night crawls
        at_hour(&mut g, HOLD + 0.01);
        let t0 = g.time;
        for _ in 0..60 {
            g.update(0.1);
        }
        assert!(
            ((g.time - t0) - 6.0 / NIGHT_SLOW).abs() < 0.01,
            "by night: {}",
            g.time - t0
        );
        // but it passes: from the evening, dawn comes without sleep, after
        // some minutes of dark
        at_hour(&mut g, 0.7);
        let day = crate::sim::Sim::day(g.time);
        let mut secs = 0.0;
        while g.hour() < WAKE && crate::sim::Sim::day(g.time) == day && secs < 1000.0 {
            g.update(0.1);
            secs += 0.1;
        }
        assert!(g.hour() >= WAKE, "dawn, at {} after {secs} s", g.hour());
        let deep = (WAKE - HOLD) * DAY * NIGHT_SLOW;
        assert!(
            // (the clock stands a moment at every hard blow)
            secs > deep && secs < deep + 0.05 * DAY + 8.0,
            "{secs} s of night"
        );
        assert!(g
            .journal
            .iter()
            .any(|j| j.1.contains("lived through the night")));
    }

    #[test]
    fn a_room_at_the_inn_brings_the_morning() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "woodsman", [0, 0, 0]);
        let i = (1..g.ents.len())
            .find(|&i| matches!(g.ents[i].k, EK::Npc(v) if g.lets_rooms(i, v)))
            .expect("someone letting rooms");
        g.ents[0].x = g.ents[i].x + 1.0;
        g.ents[0].y = g.ents[i].y;
        // by day they will not let one
        at_hour(&mut g, 0.2);
        g.pl.gold = 100;
        let id = g.ents[i].id;
        g.take_room(id);
        assert!(g.sleep.is_none());
        assert_eq!(g.pl.gold, 100);
        at_hour(&mut g, HOLD);
        g.ents[0].hp = 3;
        g.take_room(id);
        assert!(g.sleep.is_some(), "asleep");
        assert_eq!(g.pl.gold, 100 - ROOM);
        for _ in 0..50 {
            g.update(0.1);
        }
        assert!(g.sleep.is_none(), "awake");
        assert!(g.hour() >= WAKE - 0.01, "first light, {}", g.hour());
        assert_eq!(g.ents[0].hp, g.ents[0].mhp, "whole");
    }

    #[test]
    fn sleeping_rough_wants_a_fire_and_no_frost() {
        let mut g = out_in_the_wild();
        at_hour(&mut g, HOLD);
        g.sleep_cmd();
        assert!(g.sleep.is_none(), "no fire");
        g.pl.skills[CAMPING] = 1000;
        g.pl.add(Item::new(item_idx("logs"), 5));
        for _ in 0..5 {
            if g.pl.fires.is_empty() {
                g.kindle();
            }
        }
        assert!(g.near_fire());
        assert_eq!(g.bed_here(), Some(Bed::Rough));
        // in a northern winter, never
        let mut cold = false;
        for d in 0..400 {
            g.time = (DAY * d as f32).floor() + HOLD * DAY;
            if g.season_at(g.ents[0].tile().0, g.ents[0].tile().1) == Some(3) {
                cold = true;
                break;
            }
        }
        if cold {
            assert_eq!(g.bed_here(), None, "too cold");
            g.sleep_cmd();
            assert!(g.sleep.is_none());
        }
    }

    #[test]
    fn sleeping_rough_ends_in_morning_or_in_a_waking() {
        let mut mornings = 0;
        let mut wakings = 0;
        for seed in 0..12u64 {
            let mut g = out_in_the_wild();
            g.rng = crate::rng::Rng::new(seed + 7);
            g.dev.god = true;
            at_hour(&mut g, HOLD);
            g.sleep = Some(Sleep {
                bed: Bed::Rough,
                t: 0.0,
            });
            g.sleep_tick(SLEEP_T + 0.1);
            assert!(g.sleep.is_none());
            if g.hour() < WAKE - 0.01 {
                // woken in the dark, the night still to get through
                assert!(g.deep_night());
                wakings += 1;
            } else {
                assert!(g.hour() >= WAKE - 0.01);
                mornings += 1;
            }
        }
        assert!(
            mornings > 0 && wakings > 0,
            "{mornings} mornings, {wakings} wakings"
        );
    }

    #[test]
    fn every_peril_of_the_night_can_befall() {
        for p in [
            Peril::Pack,
            Peril::Brigands,
            Peril::Dead,
            Peril::Bats,
            Peril::Stumble,
            Peril::Cutpurse,
            Peril::Cold,
            Peril::Wisp,
            Peril::Nothing,
        ] {
            let mut g = out_in_the_wild();
            at_hour(&mut g, HOLD);
            g.pl.gold = 500;
            let n = g.ents.len();
            let (hp, gold) = (g.ents[0].hp, g.pl.gold);
            g.peril(p, 6, 10);
            match p {
                Peril::Pack | Peril::Brigands | Peril::Dead | Peril::Bats => {
                    assert!(g.ents.len() > n, "{p:?} came");
                    let pid = g.ents[0].id;
                    assert!(g.ents[n..].iter().all(|e| e.combat.target == pid));
                }
                Peril::Stumble | Peril::Cold => assert!(g.ents[0].hp < hp, "{p:?} hurts"),
                Peril::Cutpurse => assert!(g.pl.gold <= gold),
                _ => {}
            }
        }
    }

    #[test]
    fn the_wild_at_night_is_not_quiet_for_long() {
        let mut g = out_in_the_wild();
        g.dev.god = true;
        at_hour(&mut g, HOLD);
        assert!(g.exposed());
        let j0 = g.jid;
        for _ in 0..1000 {
            g.night_tick(0.1);
        }
        assert!(g.jid > j0, "something happened in 100 s of night");
        // by day, nothing
        at_hour(&mut g, 0.2);
        assert!(!g.exposed());
    }
}
