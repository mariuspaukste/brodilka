//! Fire that spreads: a house set alight burns room by room, through its
//! floors and furniture, until its roof falls in and only a blackened shell
//! stands; it spreads to the houses beside it, jumps a street on the wind,
//! runs through dry brush and hedges and takes the trees.
//!
//! Each tile that can burn has fuel by what is on it: a house's floor, more
//! where its furniture stands, stalls and carts, fences, crates and barrels,
//! the woodpile, trees and bushes, crops, a little grass (stone halls burn
//! only what is in them). A tile set alight grows hot over a few seconds,
//! burns down its fuel, and lights its neighbours as it burns, the more
//! readily the hotter it is: within a house from room to room, through a
//! party wall to the house next door, and on the wind with a flying ember
//! across a lane. Rain beats down what burns in the open. What has burnt is
//! charred and stays so: furniture is ash, trees are black, a house more
//! than half burnt loses its roof and upper storeys. Whoever stands in the
//! fire is burnt; townsfolk run from it crying out.
//!
//! Fire is set by a blast (`blast.rs`), by a fireball or a flame strike, by
//! lightning, or by hand with a torch (use it, and tap what to set alight).
//! Setting a house afire that is not your own is a black deed. Nothing of
//! the fire is saved: the town is rebuilt by the time you are back.
use super::*;

/// One tile burning.
#[derive(Clone, Copy, Debug)]
pub struct Burn {
    pub x: i32,
    pub y: i32,
    /// how fierce, 0..1: grows as it takes
    pub heat: f32,
    /// seconds of burning left in it, at full heat
    pub fuel: f32,
    /// set by the player
    pub by_player: bool,
}

/// The tool target that sets fire to what is tapped (`Pl::tool_target`).
pub const IGNITE: usize = usize::MAX - 8;
/// how often the fire tries to spread, in seconds
const SPREAD_T: f32 = 0.5;
/// the most tiles that can burn at once
const MAX_BURN: usize = 700;
/// seconds a tile takes to come to full heat
const TAKE: f32 = 8.0;

/// The fires of the world.
#[derive(Default)]
pub struct Blaze {
    pub burning: Vec<Burn>,
    /// how charred each tile is (0 untouched), made on the first fire
    pub char: Vec<u8>,
    /// the buildings burnt out: roof fallen in (indices into `Map::buildings`)
    pub gutted: Vec<bool>,
    spread_t: f32,
    hurt_t: f32,
    /// townsfolk fighting the fire (`douse.rs`): id, seconds till their
    /// next bucket
    pub brigade: Vec<(u32, f32)>,
    pub brigade_t: f32,
    cry_t: f32,
    seed: u32,
}

impl Blaze {
    fn rnd(&mut self) -> f32 {
        let mut x = self.seed.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    /// How charred tile `i` is, 0..1.
    pub fn charred(&self, i: usize) -> f32 {
        self.char.get(i).map_or(0.0, |&c| c as f32 / 255.0)
    }
    pub fn gutted(&self, b: usize) -> bool {
        self.gutted.get(b).copied().unwrap_or(false)
    }
    pub fn at(&self, x: i32, y: i32) -> Option<&Burn> {
        self.burning.iter().find(|b| b.x == x && b.y == y)
    }
}

/// A wall style that burns: timber, plaster, stucco, mud and thatch; not
/// the stone of castles, temples and halls.
fn timber(style: u8) -> bool {
    !matches!(
        style & 0x7f,
        WALL_CASTLE
            | WALL_TOWER
            | WALL_ELVEN
            | WALL_FORT
            | WALL_BASTION
            | WALL_PALACE
            | WALL_TEMPLE
            | WALL_MANDAPA
            | WALL_MOONHALL
            | WALL_DWARF
            | WALL_DROWNED
            | WALL_DROWNED_LOW
            | WALL_GOTHIC
            | WALL_ABBEY
            | WALL_MARBLE
            | WALL_ROMWALL
            | WALL_ROMTOWER
            | WALL_ARENA
            | WALL_AQUEDUCT
            | WALL_GREATWALL
            | WALL_GREATTOWER
            | WALL_TULOU
            | WALL_VPALACE
    )
}

/// What there is to burn on tile (x, y), in seconds at full heat (0: it
/// will not burn).
pub fn fuel(m: &Map, blaze: &Blaze, x: i32, y: i32) -> f32 {
    if !inb(x, y) {
        return 0.0;
    }
    let i = idx(x, y);
    if blaze.charred(i) > 0.5 || m.below(x, y) || m.in_void(x, y) {
        return 0.0;
    }
    let o = m.o[i];
    let stuff = match o {
        O_BED | O_BIGBED | O_WARDROBE | O_SHELF | O_DRESSER | O_CUPBOARD | O_DESK | O_ARMCHAIR => {
            22.0
        }
        O_TABLE | O_LONGTABLE | O_CHAIR | O_STOOL | O_BENCH | O_WORKTABLE | O_SPINWHEEL => 14.0,
        O_CRATE | O_BARREL | O_SACKS | O_CHEST | O_HERBS | O_RACK => 16.0,
        O_CART | O_STALL | O_TENT | O_CAFE | O_KIOSK => 20.0,
        O_WOODPILE => 35.0,
        O_BEARRUG | O_PELT => 8.0,
        O_DOOR => 12.0,
        O_FENCE => 10.0,
        O_SANDBAG => 6.0,
        O_TESTWALL if m.style[i] & 3 == crate::world::yard::MAT_TIMBER => 25.0,
        O_TREE if m.style[i] & 0x7f != 1 && m.res[i] > 0 => 30.0,
        O_BUSH | O_ROSES | O_VINE => 9.0,
        O_CROP | O_BAMBOO | O_FLOWERS => 6.0,
        _ => 0.0,
    };
    if m.bld[i] != 0 {
        let b = &m.buildings[m.bld[i] as usize - 1];
        if b.style == WALL_BURROW {
            return 0.0;
        }
        let floor = if timber(b.style) {
            18.0 + 6.0 * b.storeys() as f32
        } else {
            3.0
        };
        return floor + stuff;
    }
    if stuff > 0.0 {
        return stuff;
    }
    match m.t[i] {
        T_GRASS if o == O_NONE => 2.5,
        T_BRIDGE => 10.0,
        _ => 0.0,
    }
}

impl Game {
    /// Set tile (x, y) alight, if there is anything there to burn. Whether it
    /// took.
    pub fn ignite(&mut self, x: i32, y: i32, by_player: bool) -> bool {
        if self.blaze.at(x, y).is_some() || self.blaze.burning.len() >= MAX_BURN {
            return false;
        }
        let f = fuel(&self.map, &self.blaze, x, y);
        if f <= 0.0 {
            return false;
        }
        if self.blaze.char.is_empty() {
            self.blaze.char = vec![0; N];
            self.blaze.gutted = vec![false; self.map.buildings.len()];
            self.blaze.seed = self.seed ^ 0xf12e;
        }
        self.blaze.burning.push(Burn {
            x,
            y,
            heat: 0.15,
            fuel: f,
            by_player,
        });
        // arson
        if by_player {
            if let Some(b) = self.map.building_at(x, y) {
                let own = self.pl.house.is_some_and(|h| self.map.in_house(h, x, y));
                if !own && !self.arson_told(b) {
                    self.pl.karma -= 40;
                    self.msg(
                        "Thou hast set a house afire! May the people inside forgive thee.",
                        C_WARN,
                    );
                    self.hud_ver += 1;
                }
            }
        }
        true
    }

    /// Whether the player has already been told of firing building `b`'s
    /// house (each house costs karma once).
    fn arson_told(&self, b: usize) -> bool {
        let h = self.map.house_of(b);
        self.blaze
            .burning
            .iter()
            .filter(|f| f.by_player)
            .filter_map(|f| self.map.building_at(f.x, f.y))
            .filter(|&o| self.map.house_of(o) == h)
            .count()
            > 1
    }

    /// The wind: where the fire leans and the embers fly, turning with the
    /// day.
    pub fn wind_way(&self) -> (f32, f32) {
        let a = (self.time / 700.0).sin() * 2.4 + (self.time / 2300.0).cos() * 1.7;
        (a.cos(), a.sin())
    }

    /// Rain on the fire: how much it beats down what burns in the open.
    fn wet(&self) -> f32 {
        use sky::Weather::*;
        let (w, k) = self.weather();
        match w {
            Rain => 0.6 * k,
            Storm => 0.8 * k,
            Snow => 0.5 * k,
            _ => 0.0,
        }
    }

    pub(super) fn blaze_tick(&mut self, dt: f32) {
        // (burning debris burns on with no fire about it)
        self.bodies_in_fire(dt);
        if self.blaze.burning.is_empty() {
            return;
        }
        let wet = self.wet();
        let (wx, wy) = self.wind_way();
        // burn down
        let mut out = vec![];
        for (k, b) in self.blaze.burning.iter_mut().enumerate() {
            let roofed = self.map.bld[idx(b.x, b.y)] != 0;
            let rain = if roofed { 0.0 } else { wet };
            b.heat = (b.heat + dt / TAKE * (1.0 - rain * 1.6)).clamp(0.0, 1.0);
            b.fuel -= dt * (0.25 + b.heat);
            if b.fuel <= 0.0 || b.heat <= 0.02 {
                out.push(k);
            }
        }
        for &k in out.iter().rev() {
            let b = self.blaze.burning.swap_remove(k);
            self.burnt_out(b);
        }
        // spread
        self.blaze.spread_t -= dt;
        if self.blaze.spread_t <= 0.0 {
            self.blaze.spread_t = SPREAD_T;
            let list = self.blaze.burning.clone();
            for b in list {
                if b.heat < 0.5 {
                    continue;
                }
                let here = self.map.building_at(b.x, b.y);
                for (dx, dy) in DIRS {
                    let (nx, ny) = (b.x + dx, b.y + dy);
                    if self.blaze.at(nx, ny).is_some() {
                        continue;
                    }
                    let f = fuel(&self.map, &self.blaze, nx, ny);
                    if f <= 0.0 {
                        continue;
                    }
                    let there = self.map.building_at(nx, ny);
                    let mut p = match (here, there) {
                        // through the house
                        (Some(a), Some(c)) if self.map.house_of(a) == self.map.house_of(c) => 0.1,
                        // through a party wall, next door
                        (Some(_), Some(_)) => 0.03,
                        // out of a window or in at one
                        (Some(_), None) | (None, Some(_)) => 0.025,
                        _ => 0.1,
                    };
                    // dry grass catches, but not easily
                    if f < 3.0 {
                        p *= 0.35;
                    }
                    let down =
                        (dx as f32 * wx + dy as f32 * wy) / ((dx * dx + dy * dy) as f32).sqrt();
                    p *= b.heat
                        * (1.0 + 0.8 * down)
                        * (1.0 - wet * if there.is_some() { 0.3 } else { 0.9 });
                    if self.blaze.rnd() < p {
                        self.ignite(nx, ny, b.by_player);
                    }
                }
                // an ember carried on the wind, from a great fire
                if b.heat > 0.8 && here.is_some() && self.blaze.rnd() < 0.015 * (1.0 - wet) {
                    let d = 2.0 + self.blaze.rnd() * 3.0;
                    let (ex, ey) = (
                        (b.x as f32 + wx * d + self.blaze.rnd() - 0.5).round() as i32,
                        (b.y as f32 + wy * d + self.blaze.rnd() - 0.5).round() as i32,
                    );
                    self.ignite(ex, ey, b.by_player);
                }
            }
        }
        self.fire_hurts(dt);
        self.fire_smoke(dt);
        self.brigade_tick(dt);
    }

    /// A tile has burnt out: what stood there is charred, and a house more
    /// than half burnt falls in.
    fn burnt_out(&mut self, b: Burn) {
        let i = idx(b.x, b.y);
        self.scar(i);
        let left = b.fuel.max(0.0);
        self.blaze.char[i] = if left > 1.0 { 150 } else { 255 };
        let o = self.map.o[i];
        match o {
            O_TREE => {
                // a black snag
                self.map.style[i] = (self.map.style[i] & 0x80) | 1;
            }
            O_DOOR | O_NONE | O_TESTWALL | O_SANDBAG => {
                if o == O_TESTWALL {
                    self.map.o[i] = O_RUBBLE;
                    self.map.style[i] = ASH;
                }
            }
            _ if fuel_of_stuff(o) => {
                self.map.o[i] = O_RUBBLE;
                self.map.style[i] = ASH;
            }
            _ => {}
        }
        if let Some(bi) = self.map.building_at(b.x, b.y) {
            let h = self.map.house_of(bi);
            if !self.blaze.gutted(h) {
                let (mut all, mut burnt) = (0, 0);
                for (k, o) in self.map.buildings.iter().enumerate() {
                    if self.map.house_of(k) != h {
                        continue;
                    }
                    for y in o.y..o.y + o.h {
                        for x in o.x..o.x + o.w {
                            all += 1;
                            if self.blaze.charred(idx(x, y)) > 0.0 {
                                burnt += 1;
                            }
                        }
                    }
                }
                if burnt * 2 > all {
                    self.gut(h);
                }
            }
        }
    }

    /// House `h` falls in: its roof and upper floors come down in a shower
    /// of sparks.
    fn gut(&mut self, h: usize) {
        let parts: Vec<usize> = (0..self.map.buildings.len())
            .filter(|&k| self.map.house_of(k) == h)
            .collect();
        for &k in &parts {
            if k < self.blaze.gutted.len() {
                self.blaze.gutted[k] = true;
            }
        }
        self.open_house(h);
        let b = &self.map.buildings[h];
        let (bx, by, bw, bh, st) = (b.x, b.y, b.w, b.h, b.storeys());
        let (cx, cy) = (bx as f32 + bw as f32 / 2.0, by as f32 + bh as f32 / 2.0);
        let top = self.map.surface(bx, by) + crate::render::STOREY * st as f32;
        self.sfx(sfx::S_RUBBLE, cx, cy);
        self.sfx(sfx::S_BOOM, cx, cy);
        for k in 0..40 {
            let a = k as f32 * 0.7;
            let v = [a.cos() * 2.0, a.sin() * 2.0, 3.0 + (k % 5) as f32];
            self.blast.bits.push(blast::Bit {
                p: [cx, cy, top],
                v,
                t: 0.0,
                life: 1.5 + (k % 7) as f32 * 0.2,
                k: blast::BIT_EMBER,
                col: 0xff8a30ff,
                s: 0.04,
            });
        }
        // whoever is in it is struck by what falls
        let (bx0, by0, bx1, by1) = (bx, by, bx + bw, by + bh);
        for i in 0..self.ents.len() {
            let (ex, ey) = self.ents[i].tile();
            if ex >= bx0 && ex < bx1 && ey >= by0 && ey < by1 && !self.ents[i].dead {
                if i == 0 {
                    self.msg("The roof falls in on you!", C_WARN);
                }
                if matches!(self.ents[i].k, EK::Player | EK::Mon(_)) {
                    self.damage(i, 12, false);
                }
            }
        }
        // its upper floors are gone: no one is left up there
        for e in self.ents.iter_mut() {
            let (ex, ey) = e.tile();
            if ex >= bx0 && ex < bx1 && ey >= by0 && ey < by1 {
                e.fl = 0;
            }
        }
        if self.ents[0].dist(cx, cy) < 25.0 {
            self.msg("With a roar the roof falls in.", C_LORE);
        }
        self.mini_ver += 1;
    }

    /// The fire burns whoever stands in it; townsfolk flee it and cry out.
    fn fire_hurts(&mut self, dt: f32) {
        self.blaze.hurt_t -= dt;
        if self.blaze.hurt_t > 0.0 {
            return;
        }
        self.blaze.hurt_t = 0.6;
        let mut hurt = vec![];
        for (i, e) in self.ents.iter().enumerate() {
            if e.dead || (i == 0 && self.pl.ghost) {
                continue;
            }
            let (x, y) = e.tile();
            if let Some(b) = self.blaze.at(x, y) {
                if b.heat > 0.3 && self.flight(e.id).is_none() {
                    hurt.push((i, b.heat, b.by_player));
                }
            }
        }
        for (i, heat, byp) in hurt {
            match self.ents[i].k {
                EK::Player => {
                    let dmg = (2.0 + heat * 4.0) as i32;
                    self.msg("You are burning!", C_WARN);
                    self.damage(i, dmg, false);
                }
                EK::Mon(m) if !MONS[m].id.contains("fire") => {
                    let dmg = (2.0 + heat * 4.0) as i32;
                    self.damage(i, dmg, byp);
                    self.flee_fire(i);
                }
                EK::Npc(_) => self.flee_fire(i),
                _ => {}
            }
        }
        // townsfolk near a great fire cry out now and then
        self.blaze.cry_t -= 0.6;
        if self.blaze.cry_t <= 0.0 && self.blaze.burning.len() > 4 {
            self.blaze.cry_t = 3.0;
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            let f = self.blaze.burning[0];
            if (f.x as f32 - px).abs() < 20.0 && (f.y as f32 - py).abs() < 20.0 {
                if let Some(i) = (1..self.ents.len()).find(|&i| {
                    matches!(self.ents[i].k, EK::Npc(_))
                        && !self.ents[i].dead
                        && self.ents[i].dist(f.x as f32, f.y as f32) < 10.0
                        && self.ents[i].say.t <= 0.0
                }) {
                    let line = *self.rng.pick(&[
                        "Fire! Fire!",
                        "Water! Bring water!",
                        "It's spreading!",
                        "My house! Gods, my house!",
                        "Run! Get out!",
                    ]);
                    self.ents[i].talk(line, 0xffe0c0ff);
                }
            }
        }
    }

    /// Someone in the fire runs out of it, the nearest way.
    fn flee_fire(&mut self, i: usize) {
        let (x, y) = self.ents[i].tile();
        let w = self.walker(i);
        for r in 1..6 {
            for (dx, dy) in DIRS {
                let (tx, ty) = (x + dx * r, y + dy * r);
                if self.blaze.at(tx, ty).is_none() && self.map.passable_as(tx, ty, w) {
                    if let Some(p) = self.map.find_path_as(x, y, tx, ty, 0, w) {
                        if p.len() < 12 {
                            self.ents[i].path = p;
                            self.ents[i].running = true;
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Smoke off the fires near the player, and embers.
    fn fire_smoke(&mut self, dt: f32) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let near: Vec<Burn> = self
            .blaze
            .burning
            .iter()
            .filter(|b| (b.x as f32 - px).abs() < 22.0 && (b.y as f32 - py).abs() < 22.0)
            .copied()
            .collect();
        if near.is_empty() {
            return;
        }
        let (wx, wy) = self.wind_way();
        // about forty puffs a second however many burn
        let p = (40.0 * dt / near.len() as f32).min(1.0);
        for b in near {
            if self.blaze.rnd() > p * b.heat {
                continue;
            }
            let z = self.flame_base(b.x, b.y);
            let (jx, jy) = (self.blaze.rnd() - 0.5, self.blaze.rnd() - 0.5);
            let dark = self.blaze.rnd() < 0.5;
            self.blast.bits.push(blast::Bit {
                p: [b.x as f32 + jx * 0.6, b.y as f32 + jy * 0.6, z + 0.6],
                v: [wx * 0.8, wy * 0.8, 1.2 + b.heat * 1.2],
                t: 0.0,
                life: 4.0 + b.heat * 3.0,
                k: blast::BIT_SMOKE,
                col: if dark { 0x2a2624ff } else { 0x4a4440ff },
                s: 0.35 + b.heat * 0.35,
            });
            if self.blaze.rnd() < 0.3 * b.heat {
                let r = self.blaze.rnd();
                self.blast.bits.push(blast::Bit {
                    p: [b.x as f32 + jx * 0.5, b.y as f32 + jy * 0.5, z + 0.4],
                    v: [wx * 1.5 + jx, wy * 1.5 + jy, 2.0 + r * 2.5],
                    t: 0.0,
                    life: 1.2 + r,
                    k: blast::BIT_EMBER,
                    col: 0xff8a30ff,
                    s: 0.03,
                });
            }
        }
    }

    /// Where the flames on tile (x, y) stand: on the ground, or on the roof
    /// of a house still roofed.
    pub fn flame_base(&self, x: i32, y: i32) -> f32 {
        let g = self.map.surface(x, y);
        match self.map.building_at(x, y) {
            Some(b) if !self.blaze.gutted(b) => {
                g + crate::render::STOREY * self.map.buildings[b].storeys() as f32
            }
            _ => g,
        }
    }

    // ------------------------------------------------------------ the player

    /// Use a torch: the cursor asks what to set alight.
    pub fn use_torch(&mut self) {
        if self.pl.ghost {
            return;
        }
        self.pl.targeting = -1;
        self.pl.tool_target = Some(IGNITE);
        self.msg("What wilt thou set alight?", C_SYS);
        self.hud_ver += 1;
    }

    /// The torch put to tile (x, y): walked to first, if far.
    pub fn torch_at(&mut self, x: i32, y: i32) {
        let probe = [(x, y), (x + 1, y + 1), (x + 1, y), (x, y + 1)];
        let Some(&(tx, ty)) = probe
            .iter()
            .find(|&&(px, py)| fuel(&self.map, &self.blaze, px, py) > 0.0)
        else {
            self.msg("That will not burn.", C_WARN);
            return;
        };
        let (px, py) = self.ents[0].tile();
        if (px - tx).abs().max((py - ty).abs()) <= 1 {
            self.ents[0].path.truncate(1);
            self.set_alight(tx, ty);
        } else if self.walk_to(tx, ty, 1) {
            self.pl.pending = Pending::Ignite(tx, ty);
        }
    }

    /// Put the torch to (x, y), the player beside it.
    pub fn set_alight(&mut self, x: i32, y: i32) {
        let (px, py) = self.ents[0].tile();
        if (px - x).abs().max((py - y).abs()) > 1 || self.pl.ghost {
            return;
        }
        if self.wet() > 0.5 && self.map.building_at(x, y).is_none() {
            self.msg("It is too wet to take.", C_WARN);
            return;
        }
        self.ents[0].dir8 = dir8_of((x - px) as f32, (y - py) as f32);
        self.ents[0].anim.atk = 1.0;
        if self.ignite(x, y, true) {
            self.sfx(sfx::S_FUSE, x as f32, y as f32);
            if self.map.building_at(x, y).is_none() {
                self.msg("It catches.", C_SYS);
            }
        } else {
            self.msg("That will not burn.", C_WARN);
        }
    }

    /// Light the tiles about a blast or a fiery spell at (x, y) within `r`,
    /// each with chance `p`.
    pub fn fire_about(&mut self, x: f32, y: f32, r: f32, p: f32, by_player: bool) {
        let ri = r.ceil() as i32;
        let (cx, cy) = (x.round() as i32, y.round() as i32);
        for ty in cy - ri..=cy + ri {
            for tx in cx - ri..=cx + ri {
                let d = ((tx as f32 - x).powi(2) + (ty as f32 - y).powi(2)).sqrt();
                if d <= r && self.blaze_rnd() < p * (1.0 - d / (r + 0.5)) {
                    self.ignite(tx, ty, by_player);
                }
            }
        }
    }

    pub(super) fn blaze_rnd(&mut self) -> f32 {
        if self.blaze.seed == 0 {
            self.blaze.seed = self.seed ^ 0xf12e;
        }
        self.blaze.rnd()
    }
}

/// What a burnt tile's ash is drawn as (an `O_RUBBLE` style)
pub const ASH: u8 = 3;

/// Furniture and such that burns away to ash.
fn fuel_of_stuff(o: u8) -> bool {
    matches!(
        o,
        O_BED
            | O_BIGBED
            | O_WARDROBE
            | O_SHELF
            | O_DRESSER
            | O_CUPBOARD
            | O_DESK
            | O_ARMCHAIR
            | O_TABLE
            | O_LONGTABLE
            | O_CHAIR
            | O_STOOL
            | O_BENCH
            | O_WORKTABLE
            | O_SPINWHEEL
            | O_CRATE
            | O_BARREL
            | O_SACKS
            | O_CHEST
            | O_HERBS
            | O_RACK
            | O_CART
            | O_STALL
            | O_TENT
            | O_CAFE
            | O_KIOSK
            | O_WOODPILE
            | O_BEARRUG
            | O_PELT
            | O_FENCE
            | O_BUSH
            | O_ROSES
            | O_VINE
            | O_CROP
            | O_BAMBOO
            | O_FLOWERS
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game, the player in Velaquara beside a row of shophouses.
    fn ready() -> Game {
        let mut g = Game::new(1997);
        g.create("Firebrand", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        g.update(1.0 / 60.0);
        g
    }

    /// A timber house of the town, and a floor tile inside it.
    fn a_house(g: &Game) -> (usize, i32, i32) {
        let (tx, ty) = g.map.start;
        g.map
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| timber(b.style) && b.part_of.is_none() && b.w >= 6)
            .min_by_key(|(_, b)| (b.x - tx).abs() + (b.y - ty).abs())
            .map(|(k, b)| (k, b.x + b.w / 2, b.y + b.h / 2))
            .unwrap()
    }

    #[test]
    fn a_house_set_alight_burns_out_and_falls_in() {
        let mut g = ready();
        let (h, x, y) = a_house(&g);
        // (no bucket brigade: see how a house burns left alone)
        g.blaze.brigade_t = f32::MAX;
        assert!(fuel(&g.map, &g.blaze, x, y) > 10.0);
        assert!(g.ignite(x, y, false));
        let mut most = 0;
        for _ in 0..(240 * 30) {
            g.update(1.0 / 30.0);
            most = most.max(g.blaze.burning.len());
            if g.blaze.gutted(h) && g.blaze.burning.is_empty() {
                break;
            }
        }
        assert!(most > 10, "it spread: {most} tiles at once");
        assert!(g.blaze.gutted(h), "the roof fell in");
        assert!(g.blaze.charred(idx(x, y)) > 0.0);
        // the furniture is ash
        let b = &g.map.buildings[h];
        let furniture = (b.y..b.y + b.h)
            .flat_map(|yy| (b.x..b.x + b.w).map(move |xx| (xx, yy)))
            .filter(|&(xx, yy)| fuel_of_stuff(g.map.obj(xx, yy)))
            .count();
        assert!(furniture <= 1, "{furniture} pieces of furniture survived");
    }

    #[test]
    fn rain_beats_down_a_grass_fire() {
        let mut g = ready();
        let (sx, sy) = g.map.start;
        // open grass near the start
        let spot = (0..400)
            .map(|k| (sx - 20 + k % 40, sy - 20 + k / 40))
            .find(|&(x, y)| {
                g.map.tile(x, y) == T_GRASS
                    && g.map.obj(x, y) == O_NONE
                    && g.map.building_at(x, y).is_none()
            })
            .unwrap();
        // (rain, not a storm: a storm's lightning would set fires of its own)
        g.force_weather = Some(sky::Weather::Rain);
        g.ignite(spot.0, spot.1, false);
        for _ in 0..(20 * 30) {
            g.update(1.0 / 30.0);
        }
        assert!(
            g.blaze.burning.len() < 3,
            "{} still burning",
            g.blaze.burning.len()
        );
    }

    #[test]
    fn a_torch_put_to_a_door_sets_the_house_afire_and_costs_karma() {
        let mut g = ready();
        let (_, x, y) = a_house(&g);
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        g.ents[0].path.clear();
        let k = g.pl.karma;
        g.set_alight(x + 1, y);
        assert!(g.blaze.at(x + 1, y).is_some());
        assert!(g.pl.karma < k);
    }
}
