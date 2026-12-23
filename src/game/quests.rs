//! Three tales for the new places.
//!
//! - **The Unquiet of Hollowmere.** By night the dead of Hollowmere rise
//!   from their graves and walk among the stones; the old loremaster in the
//!   chapel holds them within the railings, and at dawn they sink back. One
//!   of them, a knight buried in haste, walks every night. Asked, the mage
//!   sends the player to bring back the knight's signet, and once it is laid
//!   on the altar he sings him down; after that the dead rise fewer.
//! - **The cellar at Gloamhold.** There is no cellar, say the castlefolk.
//!   There is a hatch in the keep's floor. Opened, something comes up; slain,
//!   the castellan pays well for it never to be spoken of.
//! - **Shrouds for the starwright.** In Asterhal the starwright asks for
//!   five shrouds of the voidwraiths that haunt the isles (they leave them
//!   only while the tale is under way); for them she fills the player's
//!   lantern with starlight that never runs dry.
//! - **The dacoits of the ghats.** The Rao of a hill fort asks for a sword
//!   against a band of dacoits camped on the hills below; scatter them, chief
//!   and all, and come back for the reward.
//!
//! - **The Bellringer of the Sunken Ward.** In Velaquara the priestess of
//!   the Tide Temple hears a bell toll under the water every night: the
//!   bell of the sea-chapel that went down with the Ward, rung still by the
//!   priest who drowned ringing it. By night he walks the chapel's ruin with
//!   the drowned about him; bring back the bell's clapper and the Ward is
//!   silent.
//!
//! Each tale's stage is saved; what walks in it is put back as needed.
use super::*;
use crate::world::{GLOAM, HATCH, HOLLOW};

/// who walks in a tale, by `Ent::spawner`
pub const HOLLOW_DEAD: i32 = -11;
pub const HOLLOW_KNIGHT: i32 = -12;
pub const CELLAR_THING: i32 = -13;
pub const DACOIT: i32 = -14;
pub const QUEEN: i32 = -15;
pub const WYRM: i32 = -16;
pub const BELLRINGER: i32 = -17;
pub const DROWNED: i32 = -18;

/// what the risen of Hollowmere are kept to, before and after the knight is
/// laid to rest
const RISEN: usize = 3;
const RISEN_AFTER: usize = 1;
/// how dark it must be before the dead rise, and how near the player must be
const RISE_DARK: f32 = 0.3;
const RISE_NEAR: f32 = 34.0;

const KNIGHT: &str = "Sir Aldric the Unquiet";
/// shrouds the starwright wants
const SHROUDS: u32 = 5;

/// Where each tale stands: 0 untold, 1 under way, 2 done but not told, 3 over.
#[derive(Clone, Default, Debug)]
pub struct Quests {
    pub hollow: u8,
    pub cellar: u8,
    pub dacoits: u8,
    pub star: u8,
    /// the Queen of the Dunes: stage, and where she nests
    pub queen: u8,
    pub nest: (i32, i32),
    /// Grimscale, the wyrm in the range: stage, and its lair
    pub wyrm: u8,
    pub lair: (i32, i32),
    /// the Sleeper's idol in Saltgrave: asked to break it, broken, done
    pub idol: u8,
    /// the Bellringer of the Sunken Ward
    pub bell: u8,
    /// a treasure map being followed: where, and its level (`game/treasure.rs`)
    pub tmap: Option<(i32, i32, u8)>,
    /// a guards' bounty: on what, how many, how many slain, for what gold
    /// (`game/bounty.rs`)
    pub bounty: Option<bounty::Bounty>,
    /// where the dacoits camp
    pub camp: (i32, i32),
    /// seconds till another of the dead rises
    rise_t: f32,
    /// the dead have risen tonight (the player has been told)
    risen: bool,
    /// the band has been put on the hills this session
    band_up: bool,
}

impl Quests {
    pub fn save_line(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.hollow,
            self.cellar,
            self.dacoits,
            self.camp.0,
            self.camp.1,
            self.star,
            self.tmap.map_or(0, |t| t.0),
            self.tmap.map_or(0, |t| t.1),
            self.tmap.map_or(0, |t| t.2),
            self.bounty.as_ref().map_or(String::new(), |b| format!(
                "{}:{}:{}:{}",
                b.0, b.1, b.2, b.3
            )),
            self.queen,
            self.nest.0,
            self.nest.1,
            self.wyrm,
            self.lair.0,
            self.lair.1,
            self.idol,
            self.bell,
        )
    }
    pub fn load_line(v: &str) -> Quests {
        let parts: Vec<&str> = v.split(',').collect();
        let n: Vec<i32> = parts
            .iter()
            .map(|x| x.trim().parse().unwrap_or(0))
            .collect();
        let bounty = parts.get(9).and_then(|b| {
            let f: Vec<&str> = b.split(':').collect();
            (f.len() == 4 && MONS.iter().any(|m| m.id == f[0])).then(|| {
                (
                    f[0].to_string(),
                    f[1].parse().unwrap_or(1),
                    f[2].parse().unwrap_or(0),
                    f[3].parse().unwrap_or(100),
                )
            })
        });
        let g = |k: usize| n.get(k).copied().unwrap_or(0);
        Quests {
            hollow: g(0).clamp(0, 3) as u8,
            cellar: g(1).clamp(0, 3) as u8,
            dacoits: g(2).clamp(0, 3) as u8,
            camp: (g(3), g(4)),
            star: g(5).clamp(0, 3) as u8,
            tmap: (g(8) > 0).then(|| (g(6), g(7), g(8).clamp(1, 3) as u8)),
            bounty,
            queen: g(10).clamp(0, 3) as u8,
            nest: (g(11), g(12)),
            wyrm: g(13).clamp(0, 3) as u8,
            lair: (g(14), g(15)),
            idol: g(16).clamp(0, 3) as u8,
            bell: g(17).clamp(0, 3) as u8,
            ..Quests::default()
        }
    }
}

fn hollow_mid() -> (f32, f32) {
    let (x0, y0, w, h) = HOLLOW;
    ((x0 + w / 2) as f32, (y0 + h / 2) as f32)
}
fn hatch_at() -> (i32, i32) {
    (GLOAM.0 + HATCH.0, GLOAM.1 + HATCH.1)
}

impl Game {
    fn tale_count(&self, who: i32) -> usize {
        self.ents
            .iter()
            .filter(|e| !e.dead && e.spawner == who)
            .count()
    }

    fn tale_mon(&mut self, mon: &str, at: (i32, i32), who: i32, name: &str, hp: i32) -> usize {
        let mi = mon_idx(mon);
        let d = &MONS[mi];
        let id = self.nid();
        let hp = if hp > 0 { hp } else { d.hp };
        let mut e = Ent::new(id, EK::Mon(mi), name.to_string(), at.0, at.1, hp);
        e.home = at;
        e.spawner = who;
        e.ai_t = self.rng.f() * 2.0;
        if !d.caster.is_empty() {
            e.mana = 200;
            e.mmana = 200;
        }
        self.ents.push(e);
        self.ents.len() - 1
    }

    /// Each frame: the dead of Hollowmere, the thing in the cellar, the band
    /// on the hills.
    pub(crate) fn quest_tick(&mut self, dt: f32) {
        self.hollow_tick(dt);
        self.cellar_tick();
        self.dacoit_tick();
        self.queen_tick();
        self.wyrm_tick();
        self.bell_tick();
    }

    // ------------------------------------------------------------ the bell
    /// The priestess of Velaquara's Tide Temple.
    fn tide_priest(&self, i: usize) -> bool {
        let (hx, hy) = self.ents[i].home;
        self.ents[i].k == EK::Npc(V_HEALER) && self.map.in_tide_temple(hx, hy)
    }

    /// By night, while the tale is under way, the Bellringer walks the
    /// drowned chapel with the drowned about him; the bell tolls as the
    /// player comes near.
    fn bell_tick(&mut self) {
        if self.quests.bell != 1 || self.pl.count(item_idx("clapper")) > 0 {
            return;
        }
        let (bx, by) = crate::world::vela::BELFRY;
        let near = self.ents[0].dist(bx as f32, by as f32) < 24.0;
        let dark = self.daylight().0 > 0.3;
        if !near || !dark || self.tale_count(BELLRINGER) > 0 {
            return;
        }
        let i = self.tale_mon(
            "deeppriest",
            (bx, by),
            BELLRINGER,
            "the Drowned Bellringer",
            260,
        );
        self.ents[i].home = (bx, by);
        for (dx, dy) in [(-3, 2), (3, 2), (0, 4), (-2, -3)] {
            let at = (bx + dx, by + dy);
            let at = if self.map.passable(at.0, at.1) {
                at
            } else {
                self.map.nearest_open(at.0, at.1, 3).unwrap_or((bx, by))
            };
            self.tale_mon("zombie", at, DROWNED, "a drowned one", 0);
        }
        self.sfx_me(sfx::S_BELL);
        self.msg(
            "Under the black water a bell tolls, and tolls again. Something climbs out of the chapel's ruin, dripping.",
            C_LORE,
        );
    }

    // ------------------------------------------------------------ the idol
    /// Where the Sleeper's idol stands in Saltgrave's square.
    pub fn idol_at(&self) -> (i32, i32) {
        let (x0, y0, _, _) = crate::world::SALT;
        (x0 + 15, y0 + 9)
    }

    /// Kanakpur's temple priest, who asks for the idol broken.
    fn temple_priest(&self, i: usize) -> bool {
        let (x0, y0, w, h) = crate::world::KANAK;
        let (hx, hy) = self.ents[i].home;
        self.ents[i].k == EK::Npc(V_HEALER) && hx >= x0 && hy >= y0 && hx < x0 + w && hy < y0 + h
    }

    /// The idol as it stands on the map: broken once the tale says so.
    pub(crate) fn idol_fallen(&mut self) {
        if self.quests.idol >= 2 {
            let (x, y) = self.idol_at();
            if self.map.obj(x, y) == O_RUIN {
                self.map.style[idx(x, y)] = 2;
            }
        }
    }

    /// The player at the idol, sent to break it.
    pub(crate) fn smash_idol(&mut self) {
        if self.quests.idol != 1 || self.pl.ghost {
            return;
        }
        self.quests.idol = 2;
        self.idol_fallen();
        let (x, y) = self.idol_at();
        self.sfx(sfx::S_CLANG, x as f32, y as f32);
        self.msg(
            "Thou strikest the idol, and strikest again. It cracks, and falls in pieces among the candles. One green eye rolls free.",
            C_LORE,
        );
        self.pl.add(Item::new(item_idx("idoleye"), 1));
        self.salt_turn();
        self.touch_ui();
    }

    pub fn idol_standing(&self) -> bool {
        self.quests.idol < 2
    }

    // ------------------------------------------------------------ the wyrm
    fn wyrm_tick(&mut self) {
        if self.quests.wyrm != 1 || self.tale_count(WYRM) > 0 {
            return;
        }
        let (lx, ly) = self.quests.lair;
        if self.pl.count(item_idx("wyrmscale")) == 0
            && self.ents[0].dist(lx as f32, ly as f32) < 26.0
        {
            let i = self.tale_mon("seamwyrm", (lx, ly), WYRM, "Grimscale", 0);
            self.ents[i].home = (lx, ly);
            self.msg(
                "Stone grinds on stone up the cleft. A smell of smoke and old iron.",
                C_LORE,
            );
        }
    }

    /// A lair for the wyrm: a cleft in the range near Karak Dhum, outside
    /// the guarded hold.
    fn wyrm_lair(&mut self) -> Option<(i32, i32)> {
        let (x0, y0, x1, y1) = self.map.hold;
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        let mut spots = vec![];
        for _ in 0..3000 {
            let x = cx + self.rng.range(-70, 70);
            let y = cy + self.rng.range(-60, 60);
            if !inb(x, y) || self.map.in_hold(x, y) {
                continue;
            }
            let d = (x - cx).abs().max((y - cy).abs());
            let rock = (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
                .filter(|&(a, b)| inb(a, b) && self.map.tile(a, b) == T_MOUNT)
                .count();
            if (16..=70).contains(&d)
                && rock >= 2
                && self.map.realm(x, y) == R_NORTH
                && self.map.passable(x, y)
                && self.map.reach[idx(x, y)]
                && !self.map.guarded(x, y)
            {
                spots.push((x, y));
            }
        }
        (!spots.is_empty()).then(|| *self.rng.pick(&spots))
    }

    // ------------------------------------------------------------ the Queen
    fn queen_tick(&mut self) {
        if self.quests.queen != 1 || self.tale_count(QUEEN) > 0 {
            return;
        }
        let (nx, ny) = self.quests.nest;
        if self.pl.count(item_idx("sting")) == 0 && self.ents[0].dist(nx as f32, ny as f32) < 30.0 {
            let i = self.tale_mon("dunequeen", (nx, ny), QUEEN, "the Queen of the Dunes", 0);
            self.ents[i].home = (nx, ny);
            self.msg(
                "The sand heaves. Something enormous is digging up out of the dune.",
                C_LORE,
            );
        }
    }

    /// A nest for the Queen: open sand far out from Shabwa.
    fn queen_nest(&mut self, from: (i32, i32)) -> Option<(i32, i32)> {
        let mut spots = vec![];
        for _ in 0..600 {
            let x = from.0 + self.rng.range(-60, 60);
            let y = from.1 + self.rng.range(-50, 50);
            let d = (x - from.0).abs().max((y - from.1).abs());
            if d >= 28
                && inb(x, y)
                && self.map.realm(x, y) == R_DESERT
                && self.map.tile(x, y) == T_SAND
                && self.map.passable(x, y)
                && self.map.reach[idx(x, y)]
                && !self.map.guarded(x, y)
            {
                spots.push((x, y));
            }
        }
        (!spots.is_empty()).then(|| *self.rng.pick(&spots))
    }

    // ------------------------------------------------------------ Hollowmere
    fn hollow_tick(&mut self, dt: f32) {
        let dark = self.daylight().0;
        let (hx, hy) = hollow_mid();
        let near = self.ents[0].dist(hx, hy) < RISE_NEAR;
        // dawn: they sink back into their graves
        if dark < 0.15 {
            let any = self
                .ents
                .iter()
                .any(|e| !e.dead && matches!(e.spawner, HOLLOW_DEAD | HOLLOW_KNIGHT));
            if any {
                self.ents
                    .retain(|e| !matches!(e.spawner, HOLLOW_DEAD | HOLLOW_KNIGHT));
                if near {
                    self.msg(
                        "Dawn greys the sky, and the dead of Hollowmere sink back into their graves.",
                        C_LORE,
                    );
                }
            }
            self.quests.risen = false;
            return;
        }
        if dark < RISE_DARK || !near || self.pl.ghost {
            return;
        }
        self.quests.rise_t -= dt;
        if self.quests.rise_t > 0.0 {
            return;
        }
        self.quests.rise_t = 12.0 + self.rng.f() * 10.0;
        let cap = if self.quests.hollow == 3 {
            RISEN_AFTER
        } else {
            RISEN
        };
        let knight = self.quests.hollow == 1
            && self.tale_count(HOLLOW_KNIGHT) == 0
            && self.pl.count(item_idx("signet")) == 0;
        if self.tale_count(HOLLOW_DEAD) >= cap && !knight {
            return;
        }
        let Some(at) = self.grave_side() else {
            return;
        };
        if knight {
            let i = self.tale_mon("skeleton", at, HOLLOW_KNIGHT, KNIGHT, 160);
            self.ents[i].look = 1;
            self.msg(
                "A grave by the chapel heaves open. An armoured dead man climbs out of it.",
                C_LORE,
            );
        } else {
            let mon = if self.rng.chance(0.55) {
                "skeleton"
            } else {
                "zombie"
            };
            let name = MONS[mon_idx(mon)].name.to_string();
            self.tale_mon(mon, at, HOLLOW_DEAD, &name, 0);
        }
        self.sfx(sfx::S_GROAN, at.0 as f32, at.1 as f32);
        if !self.quests.risen {
            self.quests.risen = true;
            self.msg(
                "The earth of Hollowmere stirs. The dead are rising.",
                C_LORE,
            );
        }
    }

    /// A free tile by a grave in Hollowmere, out of the player's reach.
    fn grave_side(&mut self) -> Option<(i32, i32)> {
        let (x0, y0, w, h) = HOLLOW;
        let mut spots = vec![];
        for y in y0 + 1..y0 + h - 1 {
            for x in x0 + 1..x0 + w - 1 {
                if self.map.obj(x, y) != O_GRAVE {
                    continue;
                }
                for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if self.map.in_hollow(nx, ny)
                        && self.map.passable(nx, ny)
                        && self.ents[0].dist(nx as f32, ny as f32) > 4.0
                        && !self.ents.iter().any(|e| !e.dead && e.tile() == (nx, ny))
                    {
                        spots.push((nx, ny));
                    }
                }
            }
        }
        (!spots.is_empty()).then(|| *self.rng.pick(&spots))
    }

    /// The loremaster's wards hold the risen within the railings: they will
    /// not step out, nor follow anyone who leaves.
    pub(crate) fn hollow_leash(&mut self, i: usize) {
        if !matches!(self.ents[i].spawner, HOLLOW_DEAD | HOLLOW_KNIGHT) {
            return;
        }
        let out = |g: &Game, (x, y): (i32, i32)| !g.map.in_hollow(x, y);
        if self.ents[i].path.iter().any(|&p| out(self, p)) {
            self.ents[i].path.clear();
        }
        let (px, py) = self.ents[0].tile();
        if out(self, (px, py)) && self.ents[i].combat.target == self.ents[0].id {
            self.ents[i].combat.target = 0;
            self.ents[i].combat.provoked = false;
        }
    }

    // ------------------------------------------------------------ the cellar
    fn cellar_tick(&mut self) {
        // opened but not yet slain, and not here after a load: it waits by
        // the hatch for whoever comes back
        if self.quests.cellar == 1 && self.tale_count(CELLAR_THING) == 0 {
            let (hx, hy) = hatch_at();
            if self.ents[0].dist(hx as f32, hy as f32) < 16.0 {
                self.cellar_rises();
            }
        }
    }

    fn cellar_rises(&mut self) {
        let (hx, hy) = hatch_at();
        let at = [(0, -1), (1, 0), (-1, 0), (1, -1), (0, 0)]
            .iter()
            .map(|&(dx, dy)| (hx + dx, hy + dy))
            .find(|&(x, y)| self.map.passable(x, y))
            .unwrap_or((hx, hy));
        let i = self.tale_mon("lich", at, CELLAR_THING, "the thing from the cellar", 170);
        self.ents[i].combat.target = self.ents[0].id;
    }

    /// The hatch in Gloamhold's keep, tapped (or the Undercroft's, below).
    pub(crate) fn open_hatch(&mut self) {
        // the old graveyard's crypt stair goes both ways at once
        if self.take_crypt() {
            return;
        }
        if self.in_under() {
            self.take_hatch(false);
            return;
        }
        match self.quests.cellar {
            0 => {
                self.quests.cellar = 1;
                let (hx, hy) = hatch_at();
                self.sfx(sfx::S_CREAK, hx as f32, hy as f32);
                self.msg(
                    "You haul up the hatch. Stone steps go down into a dark that breathes. Something below has heard you.",
                    C_LORE,
                );
                self.cellar_rises();
            }
            1 => self.msg(
                "The hatch stands open. Nothing more comes up. Yet. Whatever came up, thou wilt want it dead before going down.",
                C_SYS,
            ),
            // its thing slain, the steps lead down (`game/under.rs`)
            _ => self.take_hatch(true),
        }
    }

    // ------------------------------------------------------------ the dacoits
    fn dacoit_tick(&mut self) {
        if self.quests.dacoits != 1 {
            return;
        }
        if !self.quests.band_up {
            let (cx, cy) = self.quests.camp;
            if self.ents[0].dist(cx as f32, cy as f32) < 40.0 {
                self.band_up();
            }
            return;
        }
        if self.tale_count(DACOIT) == 0 {
            self.quests.dacoits = 2;
            self.msg(
                "The last of the dacoits is down. The hills are quiet: go back to the fort for thy reward.",
                C_GOOD,
            );
        }
    }

    fn band_up(&mut self) {
        let camp = self.quests.camp;
        self.quests.band_up = true;
        let mut free = vec![];
        for y in camp.1 - 3..=camp.1 + 3 {
            for x in camp.0 - 3..=camp.0 + 3 {
                if self.map.passable(x, y) && self.map.reach[idx(x, y)] {
                    free.push((x, y));
                }
            }
        }
        if free.is_empty() {
            free.push(camp);
        }
        for k in 0..5 {
            let at = free[(k * 7 + 3) % free.len()];
            if k == 0 {
                self.tale_mon("dacoitchief", at, DACOIT, "Jaggu the dacoit chief", 0);
            } else {
                self.tale_mon("dacoit", at, DACOIT, "a dacoit", 0);
            }
        }
    }

    /// A camp for the band on the hills below the fort at `home`: open
    /// ground some way off, outside any fort and off guarded ground.
    fn dacoit_camp(&mut self, home: (i32, i32)) -> Option<(i32, i32)> {
        let mut spots = vec![];
        for y in home.1 - 26..=home.1 + 26 {
            for x in home.0 - 26..=home.0 + 26 {
                let d = (x - home.0).abs().max((y - home.1).abs());
                if (16..=26).contains(&d)
                    && inb(x, y)
                    && self.map.realm(x, y) == self.map.realm(home.0, home.1)
                    && self.map.passable(x, y)
                    && self.map.reach[idx(x, y)]
                    && !self.map.guarded(x, y)
                    && !self.map.in_fort(x, y)
                    && self.map.outdoors(x, y)
                {
                    spots.push((x, y));
                }
            }
        }
        (!spots.is_empty()).then(|| *self.rng.pick(&spots))
    }

    // ------------------------------------------------------------ the tellers
    /// The portrait shown beside a teller's replies (`bake/faces.rs`): only
    /// those who set the player tales, and the players of the pubs, have one.
    pub(crate) fn teller_face(&self, i: usize, v: usize) -> Option<usize> {
        let (hx, hy) = self.ents[i].home;
        let m = &self.map;
        let name = match v {
            V_MAGE if m.in_astra(hx, hy) => "starwright",
            V_HEALER if self.temple_priest(i) || self.tide_priest(i) => "priestess",
            V_THANE => "thane",
            V_PROV if m.in_shabwa(hx, hy) => "outfitter",
            // the city's guards, who keep the bounties (not the hold's,
            // the south's or the desert's, who look otherwise)
            V_GUARD
                if !m.in_hold(hx, hy)
                    && !m.in_raj(hx, hy)
                    && !m.in_shabwa(hx, hy)
                    && !m.in_astra(hx, hy) =>
            {
                "guard"
            }
            V_OLDMAGE => "loremaster",
            V_CASTELLAN => "castellan",
            V_RAO => "rao",
            V_MINSTREL => "minstrel",
            _ => return None,
        };
        crate::bake::faces::face_index(name)
    }

    /// What a quest-giver adds to their window: lines, and buttons as
    /// (label, command).
    pub(crate) fn quest_talk(&self, i: usize, v: usize) -> (Vec<String>, Vec<(String, String)>) {
        let mut head = vec![];
        let mut foot = vec![];
        let mut btn = |l: &str, c: &str| foot.push((l.to_string(), c.to_string()));
        let (hx, hy) = self.ents[i].home;
        if v == V_MAGE && self.map.in_astra(hx, hy) {
            let have = self.pl.count(item_idx("shroud"));
            match self.quests.star {
                0 => btn("Ask of the wraiths", "quest:star"),
                1 if have >= SHROUDS => btn("Give the shrouds", "quest:star"),
                1 => head.push(format!(
                    "\"Shrouds of the voidwraiths: {have} of {SHROUDS}. They haunt the far isles.\""
                )),
                _ => head.push("\"Does it burn bright for thee, landwalker?\"".into()),
            }
            return (head, foot);
        }
        if self.temple_priest(i) {
            match self.quests.idol {
                0 => btn("Ask of the drowned town", "quest:idol"),
                1 => head.push(format!(
                    "\"The idol stands in the square of Saltgrave, to the {}. Break it.\"",
                    self.compass_to(self.idol_at())
                )),
                2 if self.pl.count(item_idx("idoleye")) > 0 => {
                    btn("Give her the idol's eye", "quest:idol")
                }
                2 => {
                    head.push("\"It is broken? Then the sea is a little quieter tonight.\"".into())
                }
                _ => head.push(
                    "\"The fishermen of the bay sleep better. Go with the gods' blessing.\"".into(),
                ),
            }
            return (head, foot);
        }
        if self.tide_priest(i) {
            match self.quests.bell {
                0 => btn("Ask of the drowned bell", "quest:bell"),
                1 if self.pl.count(item_idx("clapper")) > 0 => {
                    btn("Give her the clapper", "quest:bell")
                }
                1 => head.push(format!(
                    "\"The chapel lies drowned in the Sunken Ward, to the {}. He rings only after dark.\"",
                    self.compass_to(crate::world::vela::BELFRY)
                )),
                _ => head.push(
                    "\"The Ward is silent at night now. Only the sea speaks there.\"".into(),
                ),
            }
            return (head, foot);
        }
        if v == V_THANE {
            match self.quests.wyrm {
                0 => btn("Ask what troubles the hold", "quest:wyrm"),
                1 if self.pl.count(item_idx("wyrmscale")) > 0 => {
                    btn("Lay down the black scale", "quest:wyrm")
                }
                1 => head.push(format!(
                    "\"Grimscale lairs in a cleft to the {}. Bring me a scale off its hide.\"",
                    self.compass_to(self.quests.lair)
                )),
                _ => head.push(
                    "\"The deep seams ring with picks again. Karak Dhum remembers its friends.\""
                        .into(),
                ),
            }
            return (head, foot);
        }
        if v == V_PROV && self.map.in_shabwa(hx, hy) {
            match self.quests.queen {
                0 => btn("Ask of the caravans", "quest:queen"),
                1 if self.pl.count(item_idx("sting")) > 0 => {
                    btn("Lay down her sting", "quest:queen")
                }
                1 => head.push(format!(
                    "\"The Queen nests out in the dunes to the {}. Bring me her sting.\"",
                    self.compass_to(self.quests.nest)
                )),
                _ => head.push(
                    "\"The caravans come in whole again. Water and dates are thine, always.\""
                        .into(),
                ),
            }
            return (head, foot);
        }
        match v {
            V_GUARD => {
                let (line, (l, c)) = self.bounty_talk();
                head.extend(line);
                btn(&l, &c);
            }
            V_OLDMAGE => match self.quests.hollow {
                0 => btn("Ask of the dead", "quest:hollow"),
                1 if self.pl.count(item_idx("signet")) > 0 => {
                    btn("Give him the signet", "quest:hollow")
                }
                1 => head.push(format!(
                    "\"Bring me the signet of {KNIGHT}. He rises by the chapel, after dark.\""
                )),
                _ => head.push("\"They sleep sounder now. Most of them.\"".into()),
            },
            V_CASTELLAN => match self.quests.cellar {
                2 => btn("Speak of the cellar", "quest:cellar"),
                3 => head.push("\"Thou hast always been welcome here. Always.\"".into()),
                _ => {}
            },
            V_MINSTREL => btn("Ask for a verse", "quest:verse"),
            V_RAO => match self.quests.dacoits {
                0 => btn("Offer thy sword", "quest:dacoits"),
                1 => head.push(format!(
                    "\"The dacoits camp on the hills to the {}. Scatter them.\"",
                    self.compass_to(self.quests.camp)
                )),
                2 => btn("Tell of the dacoits", "quest:dacoits"),
                _ => head.push(
                    "\"The ghats are safe for the carts again. Thou art remembered here.\"".into(),
                ),
            },
            _ => {}
        }
        (head, foot)
    }

    pub(crate) fn compass_to(&self, (x, y): (i32, i32)) -> &'static str {
        let (px, py) = self.ents[0].tile();
        // north on the map is up-left on the screen: the world's own axes
        let (dx, dy) = ((x - px) as f32, (y - py) as f32);
        let a = dy.atan2(dx).to_degrees();
        match a {
            a if (-22.5..22.5).contains(&a) => "east",
            a if (22.5..67.5).contains(&a) => "south-east",
            a if (67.5..112.5).contains(&a) => "south",
            a if (112.5..157.5).contains(&a) => "south-west",
            a if (-67.5..-22.5).contains(&a) => "north-east",
            a if (-112.5..-67.5).contains(&a) => "north",
            a if (-157.5..-112.5).contains(&a) => "north-west",
            _ => "west",
        }
    }

    fn reward(&mut self, gold: i64, fame: i32, karma: i32) {
        self.sfx_me(sfx::S_BELL);
        self.pl.gold += gold;
        self.pl.fame = (self.pl.fame + fame).min(15000);
        self.pl.karma = (self.pl.karma + karma).min(15000);
        self.msg(&format!("You receive {gold} gold."), C_GOOD);
        self.msg("You have gained some fame and karma.", C_GOOD);
        self.touch_ui();
    }

    /// The near teller of `v`, to speak a line over their head.
    pub(super) fn teller(&self, v: usize) -> Option<usize> {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        self.ents
            .iter()
            .position(|e| e.k == EK::Npc(v) && !e.dead && e.dist(px, py) < TALK_REACH)
    }
    fn say(&mut self, v: usize, line: &str) {
        if let Some(i) = self.teller(v) {
            self.ents[i].talk(line, 0xf0ead8ff);
        }
        self.msg(line, C_LORE);
    }

    /// A quest button pressed in a teller's window.
    pub(crate) fn quest_cmd(&mut self, which: &str) {
        match which {
            "hollow" if self.teller(V_OLDMAGE).is_some() => match self.quests.hollow {
                0 => {
                    self.quests.hollow = 1;
                    self.say(
                        V_OLDMAGE,
                        &format!("\"Each night they rise, and each night I hold them in. One will not lie still: {KNIGHT}, buried in haste and unshriven. Bring me his signet and I shall sing him down.\""),
                    );
                }
                1 if self.pl.take(item_idx("signet"), 1) => {
                    self.quests.hollow = 3;
                    self.say(
                        V_OLDMAGE,
                        "\"His ring... Rest now, Aldric.\" The old man sings, low and long, and the graves are still.",
                    );
                    self.reward(300, 250, 300);
                }
                _ => {}
            },
            "bounty" if self.teller(V_GUARD).is_some() => self.ask_bounty(),
            "nobounty" if self.teller(V_GUARD).is_some() => self.leave_bounty(),
            "verse" => self.ask_verse(),
            "idol" => {
                let Some(i) = self.teller(V_HEALER) else {
                    return;
                };
                if !self.temple_priest(i) {
                    return;
                }
                match self.quests.idol {
                    0 => {
                        self.quests.idol = 1;
                        let dir = self.compass_to(self.idol_at());
                        self.say(
                            V_HEALER,
                            &format!("\"Up the coast to the {dir} lies Saltgrave, where the fisherfolk pray to a thing in the sea. Our boats that go near do not come home. In their square stands an idol of the Sleeper; while it stands, their god hears them. Break it, child. But do not let them see thee coming.\""),
                        );
                    }
                    2 if self.pl.take(item_idx("idoleye"), 1) => {
                        self.quests.idol = 3;
                        self.say(
                            V_HEALER,
                            "\"Give it here: it shall go into the temple fire.\" Savitri blesses thee, and the temple gives of its stores.",
                        );
                        self.pl.add(Item::new(item_idx("curepotion"), 5));
                        self.pl.add(Item::new(item_idx("healpotion"), 5));
                        self.reward(800, 500, 600);
                    }
                    _ => {}
                }
            }
            "wyrm" => {
                if self.teller(V_THANE).is_none() {
                    return;
                }
                match self.quests.wyrm {
                    0 => {
                        let Some(lair) = self.wyrm_lair() else {
                            return;
                        };
                        self.quests.wyrm = 1;
                        self.quests.lair = lair;
                        let dir = self.compass_to(lair);
                        self.say(
                            V_THANE,
                            &format!("\"We dug too deep. Below the old seam we broke into a hollow, hot as a forge, and something in it woke. Grimscale, our grandfathers called it, and sang it to sleep in the songs. Now it lairs in a cleft to the {dir}, and my miners dare not go out. Slay it, and bring me a scale off its hide.\""),
                        );
                    }
                    1 if self.pl.take(item_idx("wyrmscale"), 1) => {
                        self.quests.wyrm = 3;
                        self.say(
                            V_THANE,
                            "\"Black as the deep seam, and harder than our steel. It is done, then.\" The thane gives thee a hammer from the hold's own forge, and gold from its vault.",
                        );
                        let mut it = Item::new(item_idx("warhammer"), 1);
                        it.exc = true;
                        self.pl.add(it);
                        self.reward(1500, 800, 400);
                    }
                    _ => {}
                }
            }
            "bell" => {
                let Some(i) = self.teller(V_HEALER) else {
                    return;
                };
                if !self.tide_priest(i) {
                    return;
                }
                match self.quests.bell {
                    0 => {
                        self.quests.bell = 1;
                        let dir = self.compass_to(crate::world::vela::BELFRY);
                        self.say(
                            V_HEALER,
                            &format!("\"Thou hearest it too, at night? A bell, under the water. The night the sea took the Ward, Father Anselmo rang the sea-chapel's bell for help, and rang until the water closed over him. He rings it still, and the drowned climb out to answer. The chapel lies to the {dir}. Go after dark, and bring me the bell's clapper, so it can ring no more.\""),
                        );
                    }
                    1 if self.pl.take(item_idx("clapper"), 1) => {
                        self.quests.bell = 3;
                        self.say(
                            V_HEALER,
                            "\"Cold as the deep... It shall be sunk in the temple's well, under salt.\" The priestess blesses thee, and the temple gives of its stores.",
                        );
                        self.pl.add(Item::new(item_idx("healpotion"), 4));
                        self.pl.add(Item::new(item_idx("sapphire"), 2));
                        self.reward(500, 300, 400);
                    }
                    _ => {}
                }
            }
            "queen" => {
                let Some(i) = self.teller(V_PROV) else {
                    return;
                };
                let home = self.ents[i].home;
                if !self.map.in_shabwa(home.0, home.1) {
                    return;
                }
                match self.quests.queen {
                    0 => {
                        let Some(nest) = self.queen_nest(home) else {
                            return;
                        };
                        self.quests.queen = 1;
                        self.quests.nest = nest;
                        let dir = self.compass_to(nest);
                        self.say(
                            V_PROV,
                            &format!("\"Three caravans gone in a month, and only the camels' bells found. It is the Queen of the Dunes: a scorpion big as a house, nesting out to the {dir}. Bring me her sting.\""),
                        );
                    }
                    1 if self.pl.take(item_idx("sting"), 1) => {
                        self.quests.queen = 3;
                        self.say(
                            V_PROV,
                            "\"Her sting! Then the road is open again.\" The outfitter pays from the caravan masters' purse, and fills thy water skins besides.",
                        );
                        self.pl.add(Item::new(item_idx("sapphire"), 2));
                        self.reward(600, 300, 200);
                    }
                    _ => {}
                }
            }
            "star" => {
                let Some(i) = self.teller(V_MAGE) else {
                    return;
                };
                let (hx, hy) = self.ents[i].home;
                if !self.map.in_astra(hx, hy) {
                    return;
                }
                let shroud = item_idx("shroud");
                match self.quests.star {
                    0 => {
                        self.quests.star = 1;
                        self.say(
                            V_MAGE,
                            &format!("\"The voidwraiths wear shrouds woven of the dark between stars. Bring me {SHROUDS}, and I will fill thy lantern with a light that never gutters.\""),
                        );
                    }
                    1 if self.pl.count(shroud) >= SHROUDS => {
                        self.pl.take(shroud, SHROUDS);
                        self.quests.star = 3;
                        if !self.has_lantern() {
                            let mut it = Item::new(item_idx("lantern"), 1);
                            it.blessed = true;
                            self.pl.add(it);
                        }
                        self.pl.starlamp = true;
                        self.pl.lamp_off = false;
                        self.say(
                            V_MAGE,
                            "She unpicks the shrouds into the dark of thy lantern, and speaks a name. Cold white light wells up behind the glass: starlight, which wants no oil.",
                        );
                        self.reward(150, 200, 150);
                    }
                    _ => {}
                }
            }
            "cellar" if self.teller(V_CASTELLAN).is_some() && self.quests.cellar == 2 => {
                self.quests.cellar = 3;
                self.say(
                    V_CASTELLAN,
                    "\"Cellar? Gloamhold has no cellar.\" A heavy purse is pressed into thy hand. \"It never had.\"",
                );
                self.reward(500, 200, 100);
            }
            "dacoits" => {
                let Some(i) = self.teller(V_RAO) else {
                    return;
                };
                match self.quests.dacoits {
                    0 => {
                        let home = self.ents[i].home;
                        let Some(camp) = self.dacoit_camp(home) else {
                            return;
                        };
                        self.quests.dacoits = 1;
                        self.quests.camp = camp;
                        self.quests.band_up = false;
                        let dir = self.compass_to(camp);
                        self.say(
                            V_RAO,
                            &format!("\"Dacoits camp on the hills to the {dir}, and rob the carts on the ghat road. Their chief is Jaggu. Scatter them, and thou shalt not find me ungrateful.\""),
                        );
                    }
                    2 => {
                        self.quests.dacoits = 3;
                        self.say(
                            V_RAO,
                            "\"So Jaggu is dead. Take this, and a seat at my table whenever thou passest.\"",
                        );
                        self.pl.add(Item::new(item_idx("ruby"), 1));
                        self.reward(400, 250, 250);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        self.touch_ui();
    }

    /// The tales for the journal: (title, where it stands, done), those
    /// under way first.
    pub fn tale_rows(&self) -> Vec<(String, String, bool)> {
        let q = &self.quests;
        let mut on = vec![];
        let mut done = vec![];
        let mut put = |stage: u8, title: &str, now: String, end: &str| match stage {
            0 => {}
            3 => done.push((title.to_string(), end.to_string(), true)),
            _ => on.push((title.to_string(), now, false)),
        };
        put(
            q.hollow,
            "The Unquiet of Hollowmere",
            if self.pl.count(item_idx("signet")) > 0 {
                "Take Sir Aldric's signet to the old mage in the chapel.".into()
            } else {
                "Bring the old mage Sir Aldric's signet. He rises by the chapel after dark.".into()
            },
            "Sir Aldric sleeps, and fewer of the dead rise.",
        );
        put(
            q.cellar,
            "The cellar at Gloamhold",
            if q.cellar == 2 {
                "It is dead. Tell the castellan.".into()
            } else {
                "Something came up through the hatch in the keep. Slay it.".into()
            },
            "There never was a cellar.",
        );
        put(
            q.dacoits,
            "The dacoits of the ghats",
            if q.dacoits == 2 {
                "The band is scattered. Return to the Rao.".into()
            } else {
                format!(
                    "Scatter Jaggu's band, camped to the {} of here.",
                    self.compass_to(q.camp)
                )
            },
            "The ghat road is safe for the carts again.",
        );
        put(
            q.idol,
            "The Sleeper's idol",
            if q.idol == 1 {
                format!(
                    "Break the idol in Saltgrave's square, to the {}.",
                    self.compass_to(self.idol_at())
                )
            } else {
                "Take the idol's eye to the temple priest in Kanakpur.".into()
            },
            "The idol of Saltgrave lies broken.",
        );
        put(
            q.wyrm,
            "Grimscale",
            if self.pl.count(item_idx("wyrmscale")) > 0 {
                "Take the black scale to the thane of Karak Dhum.".into()
            } else {
                format!(
                    "Slay the wyrm in its cleft, to the {}.",
                    self.compass_to(q.lair)
                )
            },
            "The deep seams ring with picks again.",
        );
        put(
            q.queen,
            "The Queen of the Dunes",
            if self.pl.count(item_idx("sting")) > 0 {
                "Take her sting to the outfitter in Shabwa.".into()
            } else {
                format!(
                    "Slay the Queen of the Dunes, out to the {}.",
                    self.compass_to(q.nest)
                )
            },
            "The caravans come in whole again.",
        );
        put(
            q.bell,
            "The Bellringer of the Sunken Ward",
            if self.pl.count(item_idx("clapper")) > 0 {
                "Take the clapper to the priestess of the Tide Temple.".into()
            } else {
                format!(
                    "After dark, find the Drowned Bellringer at the sunken chapel, to the {}.",
                    self.compass_to(crate::world::vela::BELFRY)
                )
            },
            "The bell under the Sunken Ward is silent.",
        );
        put(
            q.star,
            "Shrouds for the starwright",
            format!(
                "Bring the starwright in Asterhal {SHROUDS} wraith's shrouds: {} so far.",
                self.pl.count(item_idx("shroud")).min(SHROUDS)
            ),
            "Thy lantern burns with starlight.",
        );
        if let Some((id, want, got, gold)) = &q.bounty {
            let n = MONS[mon_idx(id)].name;
            on.push((
                format!("Bounty: {n}"),
                if got >= want {
                    format!("Done: go back to a guard for {gold} gold.")
                } else {
                    format!("Slay {want} for the guards: {got} so far. {gold} gold.")
                },
                false,
            ));
        }
        if let Some((x, y, lv)) = q.tmap {
            on.push((
                format!("Buried treasure (a level {lv} map)"),
                if self.at_treasure() {
                    "Thou standest on the spot. Dig!".to_string()
                } else {
                    format!(
                        "The cross lies to the {}. Take a pickaxe.",
                        self.compass_to((x, y))
                    )
                },
                false,
            ));
        }
        for (title, now, over) in self.tale_book() {
            if over { &mut done } else { &mut on }.push((title, now, over));
        }
        on.extend(done);
        on
    }

    /// Where the tales under way lead, for the big map: (what, x, y).
    pub fn tale_marks(&self) -> Vec<(String, i32, i32)> {
        let q = &self.quests;
        let npc = |v: usize, astra: bool| {
            self.ents
                .iter()
                .find(|e| e.k == EK::Npc(v) && self.map.in_astra(e.home.0, e.home.1) == astra)
                .map(|e| e.home)
        };
        let mut m = vec![];
        let mut put = |what: &str, at: Option<(i32, i32)>| {
            if let Some((x, y)) = at {
                m.push((what.to_string(), x, y));
            }
        };
        match q.hollow {
            1 if self.pl.count(item_idx("signet")) > 0 => {
                put("the old mage", npc(V_OLDMAGE, false))
            }
            1 => put(
                KNIGHT,
                Some(hollow_mid()).map(|(x, y)| (x as i32, y as i32)),
            ),
            _ => {}
        }
        match q.cellar {
            1 => put("the hatch", Some(hatch_at())),
            2 => put("the castellan", npc(V_CASTELLAN, false)),
            _ => {}
        }
        match q.dacoits {
            1 => put("the dacoits' camp", Some(q.camp)),
            2 => {
                // the Rao nearest the camp
                let rao = self
                    .ents
                    .iter()
                    .filter(|e| e.k == EK::Npc(V_RAO))
                    .min_by_key(|e| (e.home.0 - q.camp.0).abs() + (e.home.1 - q.camp.1).abs())
                    .map(|e| e.home);
                put("the Rao", rao)
            }
            _ => {}
        }
        if let Some((x, y, _)) = q.tmap {
            put("buried treasure", Some((x, y)));
        }
        if q.idol == 1 {
            put("the idol", Some(self.idol_at()));
        } else if q.idol == 2 {
            let p = (0..self.ents.len())
                .find(|&i| self.temple_priest(i))
                .map(|i| self.ents[i].home);
            put("the temple priest", p);
        }
        if q.wyrm == 1 {
            if self.pl.count(item_idx("wyrmscale")) > 0 {
                let t = self
                    .ents
                    .iter()
                    .find(|e| e.k == EK::Npc(V_THANE))
                    .map(|e| e.home);
                put("the thane", t);
            } else {
                put("Grimscale's lair", Some(q.lair));
            }
        }
        if q.queen == 1 {
            if self.pl.count(item_idx("sting")) > 0 {
                let out = self
                    .ents
                    .iter()
                    .find(|e| e.k == EK::Npc(V_PROV) && self.map.in_shabwa(e.home.0, e.home.1))
                    .map(|e| e.home);
                put("the outfitter", out);
            } else {
                put("the Queen's nest", Some(q.nest));
            }
        }
        if q.bell == 1 {
            if self.pl.count(item_idx("clapper")) > 0 {
                let p = (0..self.ents.len())
                    .find(|&i| self.tide_priest(i))
                    .map(|i| self.ents[i].home);
                put("the priestess", p);
            } else {
                put("the drowned chapel", Some(crate::world::vela::BELFRY));
            }
        }
        if q.star == 1 && self.pl.count(item_idx("shroud")) >= SHROUDS {
            put("the starwright", npc(V_MAGE, true));
        }
        m.extend(self.tale_places());
        m
    }

    /// What a slain creature of a tale leaves, and what it changes.
    pub(crate) fn quest_slain(&mut self, i: usize) -> Vec<Item> {
        match self.ents[i].spawner {
            HOLLOW_KNIGHT => {
                self.msg(
                    "The Unquiet knight falls apart. A tarnished signet ring lies among his bones.",
                    C_LORE,
                );
                vec![Item::new(item_idx("signet"), 1)]
            }
            _ if self.quests.star == 1
                && matches!(self.ents[i].k, EK::Mon(m) if MONS[m].id == "voidwraith")
                && self.rng.chance(0.6) =>
            {
                vec![Item::new(item_idx("shroud"), 1)]
            }
            WYRM => {
                self.msg(
                    "Grimscale crashes down and the cleft shakes. Thou prisest a black scale off its hide.",
                    C_LORE,
                );
                vec![Item::new(item_idx("wyrmscale"), 1)]
            }
            BELLRINGER => {
                // the drowned go back into the water with him
                for j in 0..self.ents.len() {
                    if self.ents[j].spawner == DROWNED && !self.ents[j].dead {
                        self.ents[j].dead = true;
                    }
                }
                self.msg(
                    "The Bellringer sinks to his knees and comes apart like wet paper. The drowned slide back into the water. In his fist: the clapper of a bell, green with the sea.",
                    C_LORE,
                );
                vec![Item::new(item_idx("clapper"), 1)]
            }
            QUEEN => {
                self.msg(
                    "The Queen of the Dunes thrashes and is still. Thou cuttest off her great sting.",
                    C_LORE,
                );
                vec![Item::new(item_idx("sting"), 1)]
            }
            CELLAR_THING => {
                self.quests.cellar = 2;
                self.msg(
                    "It is dead, whatever it was. In the castle, the smiling has stopped.",
                    C_LORE,
                );
                vec![]
            }
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g
    }
    fn put(g: &mut Game, (x, y): (i32, i32)) {
        let p = &mut g.ents[0];
        p.x = x as f32;
        p.y = y as f32;
        p.path.clear();
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 10.0) as i32 {
            g.update(0.1);
        }
    }

    #[test]
    fn the_dead_of_hollowmere_rise_by_night_and_stay_in() {
        let mut g = game();
        let (x0, y0, w, h) = HOLLOW;
        assert!(
            !g.map.guarded(x0 + w / 2, y0 + h / 2),
            "no guards to cut them down"
        );
        // stand by the gate, outside the railings
        put(&mut g, (x0 + w / 2, y0 + h + 2));
        g.time = crate::sim::DAY * 0.7;
        run(&mut g, 45.0);
        let risen: Vec<(i32, i32)> = g
            .ents
            .iter()
            .filter(|e| !e.dead && e.spawner == HOLLOW_DEAD)
            .map(|e| e.tile())
            .collect();
        assert!(!risen.is_empty(), "the dead rise by night");
        assert!(risen.len() <= RISEN);
        for p in risen {
            assert!(g.map.in_hollow(p.0, p.1), "the risen keep within the rails");
        }
        // at dawn they go back down
        g.time = crate::sim::DAY * 1.1;
        run(&mut g, 1.0);
        assert_eq!(g.tale_count(HOLLOW_DEAD), 0);
    }

    #[test]
    fn the_knight_is_laid_to_rest() {
        let mut g = game();
        let m = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_OLDMAGE))
            .expect("the old mage");
        let at = g.ents[m].tile();
        put(&mut g, (at.0, at.1 + 1));
        g.quest_cmd("hollow");
        assert_eq!(g.quests.hollow, 1);
        g.time = crate::sim::DAY * 0.72;
        let (x0, y0, w, h) = HOLLOW;
        put(&mut g, (x0 + w / 2, y0 + h + 2));
        run(&mut g, 60.0);
        let k = g
            .ents
            .iter()
            .position(|e| e.spawner == HOLLOW_KNIGHT)
            .expect("the knight rises");
        let loot = g.quest_slain(k);
        assert_eq!(loot.len(), 1);
        g.pl.add(loot[0].clone());
        let gold = g.pl.gold;
        let m = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_OLDMAGE))
            .unwrap();
        let at = g.ents[m].tile();
        put(&mut g, (at.0, at.1 + 1));
        g.quest_cmd("hollow");
        assert_eq!(g.quests.hollow, 3);
        assert!(g.pl.gold > gold);
        assert_eq!(g.pl.count(item_idx("signet")), 0);
    }

    /// Walk up to the old mage and speak with him.
    fn talk_to_oldmage(g: &mut Game) -> usize {
        let m = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_OLDMAGE))
            .expect("the old mage");
        let at = g.ents[m].tile();
        put(g, (at.0, at.1 + 1));
        let id = g.ents[m].id;
        g.arrive(Pending::Talk(id));
        assert_eq!(g.win, Win::Ctx(id));
        m
    }

    #[test]
    fn a_teller_speaks_aloud_of_the_tale_under_way() {
        let mut g = game();
        let m = talk_to_oldmage(&mut g);
        g.quest_cmd("hollow");
        assert_eq!(g.quests.hollow, 1);
        // spoken to again, he says where the knight is, not the weather
        g.win = Win::None;
        g.ents[m].say.t = 0.0;
        let m = talk_to_oldmage(&mut g);
        let said = &g.ents[m].say.text;
        assert!(said.contains("signet"), "said: {said}");
        assert!(
            !said.starts_with('"'),
            "spoken aloud without quotation marks"
        );
    }

    #[test]
    fn a_line_being_spoken_is_not_cut_off_by_chatter() {
        let mut g = game();
        let m = talk_to_oldmage(&mut g);
        g.quest_cmd("hollow");
        let told = g.ents[m].say.text.clone();
        assert!(told.contains("unshriven"));
        // the long telling stays up while it is read, chatter or no
        run(&mut g, 8.0);
        let m = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_OLDMAGE))
            .unwrap();
        assert_eq!(g.ents[m].say.text, told);
        assert!(g.ents[m].say.t > 0.0);
    }

    #[test]
    fn walking_away_ends_the_conversation() {
        let mut g = game();
        let m = talk_to_oldmage(&mut g);
        run(&mut g, 0.5);
        assert!(matches!(g.win, Win::Ctx(_)), "close by, the talk goes on");
        let at = g.ents[m].tile();
        put(&mut g, (at.0, at.1 + 9));
        run(&mut g, 0.2);
        assert_eq!(g.win, Win::None);
    }

    #[test]
    fn something_comes_up_from_the_cellar() {
        let mut g = game();
        let (hx, hy) = hatch_at();
        assert_eq!(g.map.obj(hx, hy), O_HATCH, "a hatch in the keep's floor");
        assert!(g.map.in_gloam(hx, hy));
        put(&mut g, (hx, hy + 1));
        g.open_hatch();
        assert_eq!(g.tale_count(CELLAR_THING), 1);
        let i = g
            .ents
            .iter()
            .position(|e| e.spawner == CELLAR_THING)
            .unwrap();
        g.quest_slain(i);
        g.ents[i].dead = true;
        assert_eq!(g.quests.cellar, 2);
        let c = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_CASTELLAN))
            .unwrap();
        let at = g.ents[c].tile();
        put(&mut g, (at.0, at.1 + 1));
        g.quest_cmd("cellar");
        assert_eq!(g.quests.cellar, 3);
        // and a save keeps it so
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.quests.cellar, 3);
    }

    #[test]
    fn the_starwright_fills_the_lantern_with_starlight() {
        let mut g = game();
        let s = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_MAGE) && g.map.in_astra(e.home.0, e.home.1))
            .expect("Asterhal's starwright");
        let at = g.ents[s].tile();
        put(&mut g, (at.0, at.1 + 1));
        assert_eq!(g.quest_talk(s, V_MAGE).1[0].1, "quest:star");
        g.quest_cmd("star");
        assert_eq!(g.quests.star, 1);
        assert!(!g.tale_rows()[0].2);
        // wraiths leave their shrouds now
        let w = g
            .ents
            .iter()
            .position(|e| matches!(e.k, EK::Mon(m) if MONS[m].id == "voidwraith"))
            .expect("a wraith");
        let mut got = 0;
        for _ in 0..40 {
            got += g.quest_slain(w).len();
        }
        assert!(got > 10);
        g.pl.add(Item::new(item_idx("shroud"), 5));
        // the lantern has no oil, and still it will burn
        let oil = item_idx("oil");
        let n = g.pl.count(oil);
        g.pl.take(oil, n);
        g.pl.lamp_fuel = 0.0;
        g.quest_cmd("star");
        assert_eq!(g.quests.star, 3);
        assert!(g.pl.starlamp);
        g.time = crate::sim::DAY * 0.75;
        for _ in 0..600 {
            g.lamp_tick(1.0);
        }
        assert!(g.lamp_lit(), "starlight wants no oil");
        assert_eq!(g.lamp_hours(), None);
        let s2 = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s2));
        assert!(h.pl.starlamp && h.quests.star == 3);
        assert!(h.tale_rows().iter().all(|t| t.2));
    }

    #[test]
    fn the_sleepers_idol() {
        let mut g = game();
        let p = (0..g.ents.len())
            .find(|&i| g.temple_priest(i))
            .expect("Kanakpur's priest");
        let at = g.ents[p].tile();
        put(&mut g, (at.0, at.1 + 1));
        assert_eq!(g.quest_talk(p, V_HEALER).1[0].1, "quest:idol");
        g.quest_cmd("idol");
        assert_eq!(g.quests.idol, 1);
        // to the idol, and break it: the town turns
        let (ix, iy) = g.idol_at();
        assert_eq!(g.map.obj(ix, iy), O_RUIN);
        put(&mut g, (ix, iy + 1));
        g.arrive(Pending::Station(O_RUIN, ix, iy));
        assert_eq!(g.quests.idol, 2);
        assert_ne!(g.map.style[idx(ix, iy)], RUIN_IDOL);
        assert!(g.salt.turned > 0.0, "Saltgrave turns");
        assert_eq!(g.pl.count(item_idx("idoleye")), 1);
        // it stays broken through a save
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_ne!(h.map.style[idx(ix, iy)], RUIN_IDOL);
        // the eye to the priest
        put(&mut g, (at.0, at.1 + 1));
        let gold = g.pl.gold;
        g.quest_cmd("idol");
        assert_eq!(g.quests.idol, 3);
        assert!(g.pl.gold > gold);
    }

    #[test]
    fn the_bellringer_of_the_sunken_ward() {
        use crate::world::vela::BELFRY;
        let mut g = game();
        let p = (0..g.ents.len())
            .find(|&i| g.tide_priest(i))
            .expect("the Tide Temple's priestess");
        let at = g.ents[p].tile();
        put(&mut g, (at.0, at.1 + 1));
        assert_eq!(g.quest_talk(p, V_HEALER).1[0].1, "quest:bell");
        assert!(g.teller_face(p, V_HEALER).is_some());
        g.quest_cmd("bell");
        assert_eq!(g.quests.bell, 1);
        assert!(g.tale_marks().iter().any(|m| m.0 == "the drowned chapel"));
        // the chapel stands in the Ward, off the watch's streets
        let (bx, by) = BELFRY;
        assert!(g.map.in_sunken(bx, by) && !g.map.guarded(bx, by));
        // by day the chapel is empty
        put(&mut g, (bx, by + 4));
        g.time = crate::sim::DAY * 3.2;
        assert!(g.daylight().0 <= 0.3);
        run(&mut g, 1.0);
        assert_eq!(g.tale_count(BELLRINGER), 0);
        // after dark he rises with the drowned about him
        g.time = crate::sim::DAY * 3.7;
        assert!(g.daylight().0 > 0.3);
        g.quest_tick(0.1);
        assert_eq!(g.tale_count(BELLRINGER), 1);
        assert!(g.tale_count(DROWNED) >= 3);
        // slain, he leaves the clapper, and the drowned go back to the water
        let b = (0..g.ents.len())
            .find(|&i| g.ents[i].spawner == BELLRINGER && !g.ents[i].dead)
            .unwrap();
        let loot = g.quest_slain(b);
        assert_eq!(loot.len(), 1);
        assert_eq!(g.tale_count(DROWNED), 0);
        g.ents[b].dead = true;
        for it in loot {
            g.pl.add(it);
        }
        // and it keeps through a save
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.quests.bell, 1);
        // the clapper to the priestess
        put(&mut g, (at.0, at.1 + 1));
        let gold = g.pl.gold;
        g.quest_cmd("bell");
        assert_eq!(g.quests.bell, 3);
        assert!(g.pl.gold > gold);
        assert_eq!(g.pl.count(item_idx("clapper")), 0);
    }

    #[test]
    fn grimscale_the_wyrm() {
        let mut g = game();
        let t = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_THANE))
            .expect("the thane");
        let at = g.ents[t].tile();
        put(&mut g, (at.0, at.1 + 1));
        assert_eq!(g.quest_talk(t, V_THANE).1[0].1, "quest:wyrm");
        g.quest_cmd("wyrm");
        assert_eq!(g.quests.wyrm, 1);
        let lair = g.quests.lair;
        assert!(!g.map.in_hold(lair.0, lair.1) && !g.map.guarded(lair.0, lair.1));
        put(&mut g, (lair.0, lair.1));
        g.quest_tick(0.1);
        let w = g
            .ents
            .iter()
            .position(|e| e.spawner == WYRM)
            .expect("Grimscale");
        let loot = g.quest_slain(w);
        g.ents[w].dead = true;
        g.pl.add(loot[0].clone());
        put(&mut g, (at.0, at.1 + 1));
        let gold = g.pl.gold;
        g.quest_cmd("wyrm");
        assert_eq!(g.quests.wyrm, 3);
        assert!(g.pl.gold > gold);
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.quests.wyrm, 3);
    }

    #[test]
    fn the_queen_of_the_dunes() {
        let mut g = game();
        let p = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_PROV) && g.map.in_shabwa(e.home.0, e.home.1))
            .expect("Shabwa's outfitter");
        let at = g.ents[p].tile();
        put(&mut g, (at.0, at.1 + 1));
        assert_eq!(g.quest_talk(p, V_PROV).1[0].1, "quest:queen");
        g.quest_cmd("queen");
        assert_eq!(g.quests.queen, 1);
        let nest = g.quests.nest;
        assert_eq!(g.map.realm(nest.0, nest.1), R_DESERT);
        // she rises as the player comes near
        put(&mut g, (nest.0, nest.1 + 8));
        g.quest_tick(0.1);
        let q = g
            .ents
            .iter()
            .position(|e| e.spawner == QUEEN)
            .expect("the Queen");
        let loot = g.quest_slain(q);
        g.ents[q].dead = true;
        g.pl.add(loot[0].clone());
        // her sting, back to the outfitter
        put(&mut g, (at.0, at.1 + 1));
        let gold = g.pl.gold;
        g.quest_cmd("queen");
        assert_eq!(g.quests.queen, 3);
        assert!(g.pl.gold > gold);
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.quests.queen, 3);
    }

    #[test]
    fn the_rao_sends_the_player_after_dacoits() {
        let mut g = game();
        let r = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_RAO))
            .expect("a Rao");
        let at = g.ents[r].tile();
        put(&mut g, (at.0, at.1 + 1));
        g.quest_cmd("dacoits");
        assert_eq!(g.quests.dacoits, 1);
        let camp = g.quests.camp;
        assert!(!g.map.in_fort(camp.0, camp.1));
        assert!(
            g.tale_marks().iter().any(|m| (m.1, m.2) == camp),
            "the camp is on the map"
        );
        // the band is on the hills when the player comes near
        put(&mut g, (camp.0, camp.1 + 6));
        g.quest_tick(0.1);
        assert_eq!(g.tale_count(DACOIT), 5);
        for e in g.ents.iter_mut().filter(|e| e.spawner == DACOIT) {
            e.dead = true;
        }
        g.quest_tick(0.1);
        assert_eq!(g.quests.dacoits, 2);
        put(&mut g, (at.0, at.1 + 1));
        let gold = g.pl.gold;
        g.quest_cmd("dacoits");
        assert_eq!(g.quests.dacoits, 3);
        assert!(g.pl.gold > gold);
    }
}
