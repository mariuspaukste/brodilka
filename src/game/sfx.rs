//! Sounds. The game only says what was heard and where; the browser host
//! (`web/audio.js`) makes every sound itself with the Web Audio API, from
//! noise and oscillators, so there are no sound files to fetch.
//!
//! Each frame's sounds are queued here with their place relative to the
//! player (for loudness and pan) and drained by the host after the frame;
//! what is too far off to hear is never queued. The ambience (wind, rain,
//! crickets at night, birds in the woods, running water, the Void's hum) is
//! read by the host from `ambience_json` now and then.
use super::*;

pub const S_SWING: u8 = 0;
pub const S_HIT: u8 = 1;
pub const S_CLANG: u8 = 2;
pub const S_DIE: u8 = 3;
pub const S_HURT: u8 = 4;
pub const S_SPELL: u8 = 5;
pub const S_HEAL: u8 = 6;
pub const S_COIN: u8 = 7;
pub const S_DOOR: u8 = 8;
pub const S_CHOP: u8 = 9;
pub const S_MINE: u8 = 10;
pub const S_SPLASH: u8 = 11;
pub const S_GATE: u8 = 12;
pub const S_GAIN: u8 = 13;
pub const S_ZAP: u8 = 14;
pub const S_DEATH: u8 = 15;
pub const S_KICK: u8 = 16;
pub const S_GROAN: u8 = 17;
pub const S_CREAK: u8 = 18;
pub const S_BELL: u8 = 19;
pub const S_CLICK: u8 = 20;
pub const S_GULP: u8 = 21;
/// footsteps, by what is underfoot, and a horse's hooves
pub const S_STEP_GRASS: u8 = 22;
pub const S_STEP_STONE: u8 = 23;
pub const S_STEP_SAND: u8 = 24;
pub const S_STEP_SNOW: u8 = 25;
pub const S_STEP_WOOD: u8 = 26;
pub const S_HOOF: u8 = 27;
/// what a creature gives voice to as it turns on the player
pub const S_GROWL: u8 = 28;
pub const S_RATTLE: u8 = 29;
pub const S_MOAN: u8 = 30;
pub const S_SHOUT: u8 = 31;
pub const S_HISS: u8 = 32;
pub const S_ROAR: u8 = 33;
pub const S_SHRIEK: u8 = 34;
/// a bowstring loosed
pub const S_BOW: u8 = 35;
/// a tune on the lute, a beat on the drum (`game/music.rs`)
pub const S_LUTE: u8 = 36;
pub const S_DRUM: u8 = 37;
/// a steam locomotive's whistle, and the chuffs of it pulling away
pub const S_WHISTLE: u8 = 38;
/// an elephant's trumpet (`game/elephant.rs`)
pub const S_TRUMPET: u8 = 39;
/// an elephant's tread under its rider: a deep, soft thud
pub const S_STOMP: u8 = 40;
/// black powder (`game/blast.rs`): a blast, glass breaking, a keg or a
/// log knocking down, masonry falling, a fuse hissing
pub const S_BOOM: u8 = 41;
pub const S_GLASS: u8 = 42;
pub const S_THUD: u8 = 43;
pub const S_RUBBLE: u8 = 44;
pub const S_FUSE: u8 = 45;
/// hail drumming down (`storm.rs`)
pub const S_HAIL: u8 = 46;
/// a tornado's roar (`twister.rs`)
pub const S_WIND: u8 = 47;
/// the ground rumbling in an earthquake (`quake.rs`)
pub const S_QUAKE: u8 = 48;
/// a steam carriage (`carriage.rs`): one beat of its engine, and its whistle
pub const S_CHUFF: u8 = 49;
pub const S_TOOT: u8 = 50;
/// a rocket going up, breaking, and crackling as it falls (`feast.rs`)
pub const S_ROCKET: u8 = 51;
pub const S_BURST: u8 = 52;
pub const S_CRACKLE: u8 = 53;

/// The cry of a creature by its kind, if it has one.
pub fn voice_of(id: &str) -> Option<u8> {
    Some(match id {
        "wolf" | "jackal" | "dog" => S_GROWL,
        "skeleton" | "bonehound" => S_RATTLE,
        "claysoldier" | "stonewight" => S_THUD,
        "marchbear" | "mireape" => S_ROAR,
        "mammoth" => S_TRUMPET,
        "pitchampion" => S_SHOUT,
        "zombie" | "lich" | "voidwraith" => S_MOAN,
        "orc" | "orclord" | "orcarcher" | "troll" | "ettin" | "dacoit" | "dacoitchief"
        | "barbarian" | "brigand" | "nomad" | "bandit" | "deepone" | "deeppriest" | "saltfolk" => {
            S_SHOUT
        }
        "spider" | "scorpion" | "crab" | "slime" | "stalker" => S_HISS,
        "dunequeen" => S_ROAR,
        "seaserpent" => S_HISS,
        "dragon" | "seamwyrm" | "tiger" | "cthulhu" => S_ROAR,
        "elephant" => S_TRUMPET,
        "mongbat" | "starbat" | "rat" => S_SHRIEK,
        _ => return None,
    })
}

/// how far off (tiles) a sound can be heard
const HEAR: f32 = 16.0;
/// at most this many sounds wait to be played
const QUEUE: usize = 32;

impl Game {
    /// A sound at (x, y).
    pub fn sfx(&mut self, k: u8, x: f32, y: f32) {
        let Some(p) = self.ents.first() else {
            return;
        };
        let (dx, dy) = (x - p.x, y - p.y);
        // (a blast carries a long way)
        let hear = if matches!(
            k,
            S_BOOM | S_WIND | S_QUAKE | S_ROCKET | S_BURST | S_CRACKLE
        ) {
            HEAR * 2.5
        } else {
            HEAR
        };
        if dx * dx + dy * dy > hear * hear || self.sfx.len() >= QUEUE {
            return;
        }
        // another realm's noise does not carry
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        let (px, py) = p.tile();
        if self.map.realm(tx, ty) != self.map.realm(px, py) {
            return;
        }
        self.sfx.push((k, dx, dy));
    }
    /// A sound at entity `i`.
    pub fn sfx_at(&mut self, k: u8, i: usize) {
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        self.sfx(k, x, y);
    }
    /// A sound of the player's own.
    pub fn sfx_me(&mut self, k: u8) {
        self.sfx_at(k, 0);
    }

    /// The player's footfalls: one each half stride (the walk's phase
    /// passing a multiple of pi), by what is underfoot.
    pub(crate) fn step_tick(&mut self) {
        let w = self.ents[0].anim.walk;
        let was = std::mem::replace(&mut self.step_ph, w);
        let pi = std::f32::consts::PI;
        if (w / pi).floor() == (was / pi).floor() || self.pl.ghost || self.ents[0].anim.air > 0.0 {
            return;
        }
        let (x, y) = self.ents[0].tile();
        // afloat: the oars dip, every other stroke
        if self.pl.sailing {
            if (w / pi).floor() as i64 % 2 == 0 {
                self.sfx_me(S_SPLASH);
            }
            return;
        }
        let k = if self.pl.riding && self.on_elephant() {
            S_STOMP
        } else if self.pl.riding {
            S_HOOF
        } else if self.ents[0].fl > 0 {
            S_STEP_WOOD
        } else {
            match self.map.tile(x, y) {
                T_FLOOR if self.map.building_at(x, y).is_some() => S_STEP_WOOD,
                T_BRIDGE => S_STEP_WOOD,
                T_FLOOR | T_COBBLE | T_CAVE | T_MOUNT | T_ASTRAL => S_STEP_STONE,
                T_SAND => S_STEP_SAND,
                _ if self.weather().0 == sky::Weather::Snow && self.weather().1 > 0.5 => {
                    S_STEP_SNOW
                }
                _ => S_STEP_GRASS,
            }
        };
        self.sfx_me(k);
        self.footfall_puff(x, y);
    }

    /// What a footfall kicks up: dust off dry earth and sand at a run or a
    /// gallop, snow in the snow, mud and spray in the rain.
    fn footfall_puff(&mut self, x: i32, y: i32) {
        let e = &self.ents[0];
        let hard = e.running || self.pl.riding;
        let (ex, ey, ez) = (e.x, e.y, e.anim.vz);
        let (w, k) = self.weather();
        let wet = matches!(w, sky::Weather::Rain | sky::Weather::Storm) && k > 0.5;
        let snow = w == sky::Weather::Snow && k > 0.5;
        let t = self.map.tile(x, y);
        let (kind, col, n, s) = if snow && matches!(t, T_GRASS | T_DIRT | T_SAND) {
            (blast::BIT_DUST, 0xe8eef4ffu32, 3, 0.18)
        } else if wet && matches!(t, T_DIRT | T_GRASS | T_SAND | T_COBBLE) {
            (
                blast::BIT_DROP,
                if t == T_COBBLE {
                    0x8aa0b8c0
                } else {
                    0x4a3a28e0
                },
                4,
                0.04,
            )
        } else if hard && matches!(t, T_DIRT | T_SAND) {
            (
                blast::BIT_DUST,
                if t == T_SAND { 0xc8a878ff } else { 0x8a7458ff },
                3,
                0.22,
            )
        } else {
            return;
        };
        if self.map.building_at(x, y).is_some() {
            return;
        }
        let (dx, dy) = DIRS[self.ents[0].dir8 as usize % 8];
        for k in 0..n {
            let j = (k as f32 * 2.1 + ex * 3.0).sin();
            self.blast.bits.push(blast::Bit {
                p: [ex - dx as f32 * 0.2, ey - dy as f32 * 0.2, ez + 0.05],
                v: [
                    -dx as f32 * 0.6 + j * 0.5,
                    -dy as f32 * 0.6 - j * 0.5,
                    if kind == blast::BIT_DROP { 1.4 } else { 0.25 },
                ],
                t: 0.0,
                life: if kind == blast::BIT_DROP { 0.5 } else { 0.9 },
                k: kind,
                col,
                s,
            });
        }
    }

    /// The sounds queued since last asked: "kind,dx,dy;..."
    pub fn drain_sfx(&mut self) -> String {
        let s = self
            .sfx
            .iter()
            .map(|&(k, x, y)| format!("{k},{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(";");
        self.sfx.clear();
        s
    }

    /// What the air sounds like where the player stands: indoors or out,
    /// how dark, the weather and how strong, the realm, and how much water,
    /// wood and town is about.
    pub fn ambience_json(&self) -> String {
        let (px, py) = self.ents[0].tile();
        use sky::Weather;
        let (mut water, mut wood) = (0, 0);
        for y in py - 6..=py + 6 {
            for x in px - 6..=px + 6 {
                if !inb(x, y) {
                    continue;
                }
                match self.map.tile(x, y) {
                    T_WATER => water += 1,
                    _ if self.map.in_wood(x, y) => wood += 1,
                    _ => {}
                }
            }
        }
        let (w, k) = self.weather();
        let wi = match w {
            Weather::Clear => 0,
            Weather::Rain => 1,
            Weather::Storm => 2,
            Weather::Fog => 3,
            Weather::Snow => 4,
        };
        let indoors = self.map.building_at(px, py).is_some() || self.ents[0].fl > 0;
        // the music's place (`web/audio.js`), and whether something is on
        // the player
        let zone = if self.map.in_deep(px, py) && self.patrol.abroad() {
            "deepwar"
        } else if self.map.in_deep(px, py) {
            "deep"
        } else if self.map.in_under(px, py) {
            "under"
        } else if self.map.in_astra(px, py) {
            "astra"
        } else if self.map.in_hollow(px, py)
            || self.map.in_gloam(px, py)
            || self.map.in_abbey(px, py)
            || self.map.in_tomb(px, py)
        {
            "eerie"
        } else if self.map.in_hold(px, py) {
            "hold"
        } else {
            match self.map.realm(px, py) {
                R_VOID => "void",
                R_DESERT => "desert",
                R_ERG if self.map.guarded(px, py) => "desert",
                R_ERG => "erg",
                R_NYANZA if self.map.guarded(px, py) => "nyanza",
                R_NYANZA => "nyanzawild",
                R_MARCH if self.map.guarded(px, py) => "march",
                R_MARCH => "marchwild",
                R_ISLES => match (self.map.isle_part(px, py), self.map.guarded(px, py)) {
                    (1, _) => "lotus",
                    (2, _) => "counted",
                    (_, true) => "sorrow",
                    _ => "sundered",
                },
                R_TROPICS if self.map.guarded(px, py) || self.map.in_raj(px, py) => "raj",
                R_TROPICS => "tropics",
                R_ROME if self.map.guarded(px, py) => "rome",
                R_ROME => "romewild",
                R_CHINA if self.map.guarded(px, py) => "china",
                R_CHINA => "chinawild",
                R_VELA if self.map.in_sunken(px, py) => "sunken",
                R_VELA => "vela",
                R_NORSE if self.map.guarded(px, py) => "norse",
                R_NORSE => "norsewild",
                _ if self.map.guarded(px, py) || self.map.in_farm(px, py) => "town",
                _ => "wild",
            }
        };
        let me = self.ents[0].id;
        let fight = !self.pl.ghost
            && self.ents.iter().any(|e| {
                !e.dead
                    && e.combat.target == me
                    && matches!(e.k, EK::Mon(m) if !MONS[m].passive)
                    && e.dist(self.ents[0].x, self.ents[0].y) < 12.0
            });
        format!(
            "{{\"in\":{},\"dark\":{:.2},\"w\":{},\"wk\":{:.2},\"realm\":{},\"water\":{:.2},\"wood\":{:.2},\"town\":{},\"ghost\":{},\"zone\":\"{}\",\"fight\":{}}}",
            indoors,
            self.daylight().0,
            wi,
            k,
            self.map.realm(px, py),
            (water as f32 / 40.0).min(1.0),
            (wood as f32 / 80.0).min(1.0),
            self.map.guarded(px, py),
            self.pl.ghost,
            zone,
            fight,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ranger_shoots_from_afar_and_spends_arrows() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "ranger", [0, 0, 0]);
        assert_eq!(
            g.pl.weapon_def().id,
            "bow",
            "the ranger sets out with a bow drawn"
        );
        let arrows = g.pl.count(item_idx("arrow"));
        // a wolf six tiles off, out on the open ground
        let mi = mon_idx("wolf");
        let (x, y) = g.ents[0].tile();
        let nid = g.nid();
        let mut e = Ent::new(nid, EK::Mon(mi), "a wolf".into(), x + 6, y, 400);
        e.calm_t = -1.0; // standing its ground, so the test is the bow's
        g.ents.push(e);
        let w = g.ents.len() - 1;
        g.pl.war = true;
        g.ents[0].combat.target = nid;
        let hp = g.ents[w].hp;
        for _ in 0..900 {
            g.player_tick(1.0 / 30.0);
            g.fx_tick(1.0 / 30.0);
        }
        assert!(g.pl.count(item_idx("arrow")) < arrows, "arrows were loosed");
        let w = g.find(nid).unwrap();
        assert!(
            (g.ents[0].dist(g.ents[w].x, g.ents[w].y) - 6.0).abs() < 0.5,
            "from where it stood"
        );
        assert!(g.ents[w].hp < hp, "and some struck home");
    }

    #[test]
    fn orc_archers_shoot_from_afar() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        // out of town, so no guard steps in
        let (x, y) = g.map.way_in(crate::world::R_DESERT);
        g.ents[0].x = (x + 3) as f32;
        g.ents[0].y = (y + 3) as f32;
        let (px, py) = g.ents[0].tile();
        let mi = mon_idx("orcarcher");
        let nid = g.nid();
        let at = (px + 5, py);
        let mut e = Ent::new(nid, EK::Mon(mi), "an orc archer".into(), at.0, at.1, 45);
        e.combat.target = g.ents[0].id;
        g.ents.push(e);
        let a = g.ents.len() - 1;
        let mut shots = 0;
        for _ in 0..120 {
            let before = g.fx.iter().filter(|f| f.kind == FX_SHAFT).count();
            g.mon_tick(a, mi, 1.0 / 30.0);
            shots +=
                g.fx.iter()
                    .filter(|f| f.kind == FX_SHAFT)
                    .count()
                    .saturating_sub(before);
        }
        assert!(shots >= 1, "it shot");
        let (ax, ay) = (g.ents[a].x, g.ents[a].y);
        assert!(g.ents[0].dist(ax, ay) > 3.0, "and kept its distance");
    }

    #[test]
    fn sounds_near_are_queued_and_far_ones_are_not() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.sfx.clear();
        let (x, y) = (g.ents[0].x, g.ents[0].y);
        g.sfx(S_HIT, x + 3.0, y);
        g.sfx(S_HIT, x + 60.0, y);
        let s = g.drain_sfx();
        assert_eq!(s, "1,3.0,0.0");
        assert!(g.drain_sfx().is_empty());
        for _ in 0..100 {
            g.sfx(S_COIN, x, y);
        }
        assert_eq!(g.sfx.len(), QUEUE);
        // walking: footfalls, about two a stride
        g.sfx.clear();
        let (tx, ty) = g.ents[0].tile();
        g.ents[0].path = (1..=6)
            .map(|k| (tx + k, ty))
            .filter(|&(x, y)| g.map.passable(x, y))
            .collect();
        for _ in 0..60 {
            g.update(1.0 / 30.0);
        }
        let steps = g
            .sfx
            .iter()
            .filter(|s| (S_STEP_GRASS..=S_HOOF).contains(&s.0))
            .count();
        assert!(steps >= 2, "{steps} footfalls");
        assert_eq!(voice_of("wolf"), Some(S_GROWL));
        assert_eq!(voice_of("cow"), None);
        let a = g.ambience_json();
        assert!(
            a.starts_with("{\"in\":") && a.contains("\"zone\":\"town\""),
            "{a}"
        );
    }
}
