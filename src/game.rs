//! Core simulation: entities, player, skills, combat, magic, gathering, AI.
use crate::data::*;
use crate::render::Canvas;
use crate::rng::Rng;
use crate::world::*;
use std::collections::VecDeque;

pub mod alchemy;
pub mod blast;
pub mod blaze;
pub mod bloodmoon;
pub mod boat;
pub mod books;
pub mod bounty;
pub mod bowcraft;
pub mod camping;
pub mod cargo;
pub mod carpentry;
pub mod carriage;
pub mod carry;
pub mod climb;
pub mod console;
pub mod critters;
pub mod crow;
pub mod curse;
pub mod deep;
pub mod dice;
pub mod dolgrim;
pub mod douse;
pub mod elephant;
pub mod elftrade;
pub mod graves;
mod growth;
pub mod hiding;
pub mod hill;
pub mod house;
pub mod karma;
pub mod lamp;
pub mod leap;
pub mod library;
pub mod lines;
pub mod lives;
pub mod locks;
pub mod magic;
pub mod mahout;
pub mod market;
pub mod minstrel;
pub mod music;
pub mod nemesis;
pub mod night;
pub mod panda;
pub mod peddler;
mod petitions;
pub mod pets;
pub mod poison;
pub mod purse;
pub mod quake;
pub mod quests;
pub mod rebuild;
pub mod rot;
pub mod rounds;
pub mod runes;
pub mod safari;
pub mod scene;
pub mod scribe;
pub mod script;
pub mod serpents;
pub mod sfx;
pub mod tailoring;
pub mod teller;
pub mod thieves;
pub mod thrones;
pub mod tracking;
pub mod treasure;
pub mod treefolk;
pub mod twister;
pub mod under;

/// how far a bow carries, in tiles
pub const BOW_REACH: f32 = 8.0;
pub mod cities;
pub mod decked;
pub mod feast;
pub mod ferry;
pub mod doings;
pub mod fates;
pub mod fetes;
pub mod fury;
pub mod halls;
pub mod hearts;
pub mod mammoth;
pub mod moss;
pub mod mystery;
pub mod pit;
pub mod race;
pub mod revel;
pub mod rival;
pub mod saltgrave;
pub mod shadow;
pub mod shows;
pub mod shrine;
pub mod sky;
pub mod speak;
pub mod storeys;
pub mod storm;
pub mod streets;
pub mod studio;
pub mod travel;
pub mod troubles;
pub mod vampire;
pub mod vans;
pub mod void;
pub mod wars;
pub mod watch;
pub mod witches;
pub mod worm;

pub const C_SYS: u32 = 0xe8e0c8ff;
pub const C_GAIN: u32 = 0x8fd8ffff;
pub const C_WARN: u32 = 0xff7a66ff;
pub const C_GOOD: u32 = 0x9cf09cff;
pub const C_GOLD: u32 = 0xffd35aff;
pub const C_SPELL: u32 = 0xa9c8ffff;
/// news of the wider world, from the simulation
pub const C_LORE: u32 = 0xe0b878ff;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: usize,
    pub qty: u32,
    pub blessed: bool,
    pub exc: bool,
    /// a magic weapon's or armour's virtue, 1 to 5 (0 none; `game/magic.rs`)
    pub magic: u8,
    /// a curse on it: 0 none, hidden till worn, or known (`game/curse.rs`)
    pub cursed: u8,
}
impl Item {
    pub fn new(id: usize, qty: u32) -> Item {
        Item {
            id,
            qty,
            blessed: false,
            exc: false,
            magic: 0,
            cursed: 0,
        }
    }
    pub fn def(&self) -> &'static ItemDef {
        &ITEMS[self.id]
    }
    pub fn label(&self) -> String {
        let d = self.def();
        let mut s = String::new();
        if self.cursed == curse::CURSE_KNOWN {
            s.push_str("cursed ");
        }
        if self.exc {
            s.push_str("exceptional ");
        }
        s.push_str(d.name);
        if let Some(v) = magic::virtue(self) {
            s = format!("{s} of {v}");
        }
        if self.qty > 1 {
            s = format!("{} {}", self.qty, plural(&s));
        }
        s
    }
    pub fn ar(&self) -> i32 {
        let a = self.def().ar;
        let a = if self.exc { a * 6 / 5 } else { a };
        if a > 0 {
            a + magic::magic_ar(self.magic)
        } else {
            a
        }
    }
    pub fn sell_price(&self) -> i32 {
        let p = self.def().price / 2;
        let p = if self.exc { p * 3 / 2 } else { p };
        (p + p * 3 * self.magic as i32 / 4 + 40 * self.magic as i32).max(1)
    }
}
pub fn plural(s: &str) -> String {
    if let Some(d) = ITEMS.iter().find(|d| d.name == s && !d.plural.is_empty()) {
        return d.plural.to_string();
    }
    if s.ends_with("silk")
        || s.ends_with("ash")
        || s.ends_with("moss")
        || s.ends_with("garlic")
        || s.ends_with("ginseng")
        || s.ends_with("fish")
        || s.ends_with("nightshade")
    {
        s.to_string()
    } else if s.ends_with('y') && !s.ends_with("ey") {
        format!("{}ies", &s[..s.len() - 1])
    } else if s.ends_with("sh") || s.ends_with('s') {
        format!("{s}es")
    } else {
        format!("{s}s")
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EK {
    Player,
    Npc(usize),
    Mon(usize),
}

/// How a figure is drawn: facing as shown and the animation timers. The
/// simulation sets these; apart from facing, it seldom reads them back.
/// Seconds from the start of a swing to the blade landing: the strike of
/// the baked attack (`bake.rs`, `Anim::Attack`) comes about half way through
/// its third of a second.
pub const IMPACT: f32 = 0.17;

/// A blow on its way: who swung it, at whom, and what it will do when it
/// lands (`None`: a miss).
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub t: f32,
    pub from: u32,
    pub to: u32,
    pub dmg: Option<i32>,
    /// a critical: it lands the harder, and is felt
    pub crit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anim {
    /// -1 or 1: which way the figure faces on screen
    pub face: f32,
    /// facing away from the viewer
    pub back: bool,
    /// facing as drawn: turns one step at a time towards `Ent::dir8`
    pub vdir: u8,
    pub turn_t: f32,
    /// walk cycle phase
    pub walk: f32,
    /// attack swing animation timer (1 -> 0)
    pub atk: f32,
    /// kick animation timer (1 -> 0)
    pub kick: f32,
    /// flinch after a hit (1 -> 0)
    pub hurt: f32,
    /// weapon-drawing animation timer (1 -> 0)
    pub ready: f32,
    /// drawn height above level 0, following the ground (in levels)
    pub vz: f32,
    /// a flying bird's height above the ground, 0..1 of `critters::FLIGHT`
    pub air: f32,
}

impl Default for Anim {
    fn default() -> Anim {
        Anim {
            face: 1.0,
            back: false,
            vdir: 3,
            turn_t: 0.0,
            walk: 0.0,
            atk: 0.0,
            kick: 0.0,
            hurt: 0.0,
            ready: 0.0,
            vz: 0.0,
            air: 0.0,
        }
    }
}

/// How far the player may stand from someone and still be talking with them.
pub const TALK_REACH: f32 = 6.0;
/// How far from the player Velaquara's people and beasts go about their
/// business (tiles, chebyshev): the city is too full for all of it to move
/// at once on a phone, and nobody sees past this.
pub const VELA_AWAKE: i32 = 34;
/// about as far as is seen on a phone
const IN_VIEW: f32 = 18.0;
/// beyond so many tiles from the player nobody is seen, on any screen; and
/// the seconds between two turns of those who are there
const FAR: i32 = 30;
const FAR_BEAT: f32 = 0.1;
/// the tiles a creature or a townsman looks at for a way before giving up: a
/// place that cannot be got to used to have half the land searched
const FOLK_MOST: u32 = 8_000;

/// A line written as one quotation, without its marks, to be spoken aloud
/// (overhead speech carries no quotation marks).
pub fn unquote(s: &str) -> &str {
    match s.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        Some(inner) if !inner.contains('"') => inner,
        _ => s,
    }
}

/// An overhead line of speech.
#[derive(Clone, Debug, PartialEq)]
pub struct Speech {
    pub text: String,
    /// seconds left on screen
    pub t: f32,
    pub col: u32,
}

impl Default for Speech {
    fn default() -> Speech {
        Speech {
            text: String::new(),
            t: 0.0,
            col: 0xffffffff,
        }
    }
}

/// Fighting state: who it is after and its attack and ability timers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Combat {
    /// entity id being fought, 0 for none
    pub target: u32,
    /// seconds until the next swing
    pub swing: f32,
    /// has been attacked, so fights back
    pub provoked: bool,
    pub cast_t: f32,
    pub breath_t: f32,
    /// poison carried: its level (0 none), seconds left, seconds to the
    /// next bite (`game/poison.rs`)
    pub poison: u8,
    pub poison_t: f32,
    pub poison_bite: f32,
}

impl Default for Combat {
    fn default() -> Combat {
        Combat {
            target: 0,
            swing: 1.0,
            provoked: false,
            cast_t: 3.0,
            breath_t: 6.0,
            poison: 0,
            poison_t: 0.0,
            poison_bite: 0.0,
        }
    }
}

/// What only a horse has.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Horse {
    /// in whose keeping: 0 wild, 1 the player's own, 2 the stablemaster's
    pub tame: u8,
    /// an index into HORSE_COATS
    pub coat: u8,
}

/// Index of the living entity with this id, by binary search. `ents` stays
/// sorted by id: ids are handed out in increasing order (`Game::nid`), new
/// entities are pushed at the end, and removals keep the order.
pub fn find_ent(ents: &[Ent], id: u32) -> Option<usize> {
    debug_assert!(
        ents.windows(2).all(|w| w[0].id < w[1].id),
        "ents out of id order"
    );
    if id == 0 {
        return None;
    }
    let i = ents.binary_search_by_key(&id, |e| e.id).ok()?;
    (!ents[i].dead).then_some(i)
}

pub struct Ent {
    pub id: u32,
    pub k: EK,
    pub name: String,
    /// a robe and hair of these colours, whatever their trade wears (`Info`)
    pub dress: [u32; 2],
    /// a townsman with this creature's figure
    pub guise: Option<usize>,
    /// how tall a townsman is, in hundredths; 0 for as they come
    pub size: u8,
    pub x: f32,
    pub y: f32,
    pub path: Vec<(i32, i32)>,
    /// 8-way facing in tile space, index into DIRS (3 = towards the viewer)
    pub dir8: u8,
    pub running: bool,
    pub hp: i32,
    pub mhp: i32,
    pub mana: i32,
    pub mmana: i32,
    pub regen_t: f32,
    pub dead: bool,
    /// knocked down: time left lying / getting up, and the total
    pub down_t: f32,
    pub down_total: f32,
    pub home: (i32, i32),
    pub spawner: i32,
    pub ai_t: f32,
    /// seed for a person's clothes and features
    pub look: u32,
    pub combat: Combat,
    pub anim: Anim,
    pub say: Speech,
    /// set for horses only
    pub horse: Option<Horse>,
    /// the journey (raid or caravan) it travels with, or 0; see `travel.rs`
    pub march: u32,
    /// how far along its road it has come (a route index)
    pub wp: usize,
    /// the storey it stands on: 0 is the ground, 1 the floor above, …
    pub fl: u8,
    /// a beast of the streets: whom it is after or tagging along with (0 none),
    /// and for how much longer
    pub chase: u32,
    pub busy_t: f32,
    /// what a monkey has snatched from the player and is off to eat
    pub stolen: Option<Item>,
    /// a tile a beast is making for: a panda's next stand of bamboo
    pub goal: Option<(i32, i32)>,
    /// seconds a monster talked down leaves the player be (below 0: so
    /// enraged it will hear no more talk); see `game/dice.rs`
    pub calm_t: f32,
    /// seconds till a monster looks about for the player again
    pub notice_t: f32,
    /// the player's beast: following, or bidden to stay (`game/pets.rs`)
    pub pet: u8,
    /// how well a pet holds to its master, 0-100: fed it rises, unfed it
    /// falls, and at nothing the beast goes back to the wild
    pub loyal: f32,
    /// seconds spent waiting for someone in the way
    pub wait_t: f32,
    /// time owed to one far off, who is not seen to every frame
    pub owed: f32,
    /// and how much of it they had this frame
    pub turn: f32,
}

/// The nearest whole number: `round`, which is a call to a library (asked for
/// where everyone stands, thousands of times a frame, it was a quarter of the
/// game's work).
#[inline]
fn near_i(v: f32) -> i32 {
    let v = v + 0.5;
    let i = v as i32;
    i - (i as f32 > v) as i32
}

impl Ent {
    pub fn new(id: u32, k: EK, name: String, x: i32, y: i32, hp: i32) -> Ent {
        Ent {
            id,
            k,
            name,
            dress: [0; 2],
            guise: None,
            size: 0,
            x: x as f32,
            y: y as f32,
            path: vec![],
            dir8: 3,
            running: false,
            hp,
            mhp: hp,
            mana: 0,
            mmana: 0,
            regen_t: 0.0,
            dead: false,
            down_t: 0.0,
            down_total: 1.0,
            home: (x, y),
            spawner: -1,
            ai_t: 0.0,
            look: 0,
            combat: Combat::default(),
            anim: Anim::default(),
            say: Speech::default(),
            horse: None,
            march: 0,
            wp: 0,
            fl: 0,
            chase: 0,
            busy_t: 0.0,
            stolen: None,
            goal: None,
            calm_t: 0.0,
            pet: 0,
            loyal: 0.0,
            notice_t: 0.0,
            wait_t: 0.0,
            owed: 0.0,
            turn: 0.0,
        }
    }
    /// 0 wild (or not a horse), 1 the player's own, 2 the stablemaster's
    pub fn tame(&self) -> u8 {
        self.horse.map_or(0, |h| h.tame)
    }
    pub fn coat(&self) -> u8 {
        self.horse.map_or(0, |h| h.coat)
    }
    pub fn tile(&self) -> (i32, i32) {
        (near_i(self.x), near_i(self.y))
    }
    pub fn dist(&self, x: f32, y: f32) -> f32 {
        ((self.x - x).powi(2) + (self.y - y).powi(2)).sqrt()
    }
    pub fn talk(&mut self, s: &str, col: u32) {
        let s = crate::pack::t(s);
        self.say = Speech {
            text: s.clone(),
            t: 3.0 + s.len() as f32 * 0.04,
            col,
        };
    }
    pub fn mon(&self) -> Option<&'static MonDef> {
        match self.k {
            EK::Mon(m) => Some(&MONS[m]),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    None,
    Gather {
        skill: usize,
        x: i32,
        y: i32,
        t: f32,
    },
    Bandage {
        t: f32,
    },
    /// speaking softly to a wild beast (`game/pets.rs`)
    Tame {
        id: u32,
        t: f32,
    },
    /// playing an instrument (`game/music.rs`)
    Play {
        t: f32,
    },
    /// working at a chest's lock (`game/locks.rs`)
    Pick {
        id: u32,
        t: f32,
    },
    Cast {
        sp: usize,
        tgt: u32,
        t: f32,
    },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pending {
    None,
    Talk(u32),
    Loot(u32),
    Gather(usize, i32, i32),
    Station(u8, i32, i32),
    Ankh(i32, i32),
    Mount(u32),
    /// row to the shore and step off there (`game/boat.rs`)
    Land(i32, i32),
    /// light a powder keg's fuse (`game/blast.rs`)
    Light(u32),
    /// put a torch to a tile (`game/blaze.rs`)
    Ignite(i32, i32),
    /// lift a loose thing (`game/carry.rs`)
    Lift(u32),
    /// climb aboard a steam carriage (`game/carriage.rs`)
    Board(u32),
    /// fill the bucket at water, and throw it on a fire (`game/douse.rs`)
    Fill(i32, i32),
    Douse(i32, i32),
    /// something a quest waits to be touched (`game/script.rs`)
    Use(i32, i32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Win {
    None,
    Paperdoll,
    Pack,
    Skills,
    Spells,
    Journal,
    /// the list of quests, and one of them (`game/ledger.rs`)
    Quests,
    Quest(u16),
    Help,
    Map,
    /// the date, the powers beyond the map, its hostile places and the news
    Chronicle,
    /// the towns and who rules them, and one of them (`game/cities.rs`)
    Cities,
    City(usize),
    /// before its council, and what one asks of it (`game/speak.rs`)
    Speak(usize, Option<usize>),
    /// what one knows of where a fever came from (`game/mystery.rs`)
    Case,
    Vendor(u32, bool),
    /// the player's caravan, loaded before this provisioner (`game/vans.rs`)
    Van(u32),
    /// ...and the player's mammoth (`game/mammoth.rs`)
    Back(u32),
    /// what lies on the quay at Port Sorrow (`game/thrones.rs`)
    Quay(u32),
    /// at Ivo's table, before the race (`game/race.rs`)
    Race(u32),
    Bank,
    Loot(u32),
    Craft,
    /// the mortar's recipes (`game/alchemy.rs`)
    Alchemy,
    /// the fletcher's kit (`game/bowcraft.rs`)
    Fletch,
    Tailor,
    Scribe,
    Joinery,
    /// Little Agnes rung by the water of this town: where to (`game/hill.rs`)
    Bell(usize),
    Track,
    Res,
    /// an ankh shrine, for the living (`shrine.rs`)
    Shrine,
    Ctx(u32),
    /// at a pub's Lines table: the host shows the game itself
    Lines,
    /// before the easel in the Library of Velaquara: the host shows its
    /// pictures (web/library)
    Library,
    /// a library's books on Ardun, and one of them open (`game/books.rs`)
    Shelf(&'static str),
    /// one of the paintings in the Scarlet Parrot, seen from close to
    Painting(usize),
    /// the calendar, so many months on; and a page of it (`fetes.rs`)
    Calendar(i32),
    Fete(usize),
    Book(&'static str, usize, usize),
}

pub struct Corpse {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub name: String,
    pub items: Vec<Item>,
    pub gold: i64,
    pub t: f32,
    pub player: bool,
    pub size: f32,
    pub color: u32,
    /// baked figure to show lying dead, with its facing and age
    pub look: Option<crate::bake::Look>,
    pub dir8: u8,
    pub age: f32,
}

pub struct Fx {
    pub kind: u8,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub tgt: u32,
    pub t: f32,
    pub dur: f32,
    pub dmg: i32,
    pub by_player: bool,
}

pub struct Float {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: u32,
    pub t: f32,
}

pub struct Decal {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub t: f32,
    pub color: u32,
}

pub struct Spawner {
    pub mon: usize,
    /// the place it belongs to in the world simulation (`sim::SITE_IDS`)
    pub site: usize,
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub max: usize,
    pub t: f32,
    /// a den set down in the build studio: it keeps to no rule of the wild's
    pub den: bool,
}

/// The player's own horse, whether ridden or standing in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Steed {
    pub name: String,
    pub coat: u8,
    /// a war elephant from the mahout, not a horse (`game/mahout.rs`)
    pub elephant: bool,
    /// ...and of those, a mammoth of the Bonemarch (`game/mammoth.rs`)
    pub mammoth: bool,
}

pub struct Pl {
    pub name: String,
    pub female: bool,
    pub hair: u32,
    pub str_: i32,
    pub dex: i32,
    pub int_: i32,
    pub skills: [i32; N_SKILLS],
    pub gold: i64,
    pub bank_gold: i64,
    /// the player's own caravans (`game/vans.rs`)
    pub vans: Vec<vans::Van>,
    /// what the elves have had of the player (`game/elftrade.rs`)
    pub elves: elftrade::Elves,
    pub pack: Vec<Item>,
    pub bank: Vec<Item>,
    pub weapon: Option<Item>,
    pub shield: Option<Item>,
    pub armor: Option<Item>,
    pub spells: u32,
    pub karma: i32,
    pub fame: i32,
    pub kills: i32,
    /// the best score the player has made at Lines in a pub (`game/lines.rs`)
    pub lines_best: i64,
    /// the books of Ardun read through, a bit each (`game/books.rs`)
    pub read: u32,
    /// show the dice in the journal (`game/dice.rs`)
    pub dice_log: bool,
    /// seconds till the player may try to talk a monster down again
    pub parley_t: f32,
    /// seconds till the drinkers pay for another tune (`game/music.rs`)
    pub tips_t: f32,
    pub war: bool,
    pub ghost: bool,
    pub chase: bool,
    pub action: Action,
    pub pending: Pending,
    pub targeting: i32,
    /// a tool in hand waiting for its target, as in Ultima: the skill it
    /// works (Lumberjacking, Mining, Fishing)
    pub tool_target: Option<usize>,
    pub last_spell: i32,
    pub hp_t: f32,
    /// the Grave Rot: 0 healthy, up to 3 deep (`rot.rs`); and its bite timer
    pub rot: f32,
    pub rot_t: f32,
    /// the day a shrine blessed them, and the day and count of their
    /// atonements (`shrine.rs`)
    pub blessed_day: Option<i64>,
    /// seconds till the Vampire's Kiss turns them (0: none), and turned
    /// (`vampire.rs`)
    pub kiss: f32,
    /// which celebration last had something for them, and on which day
    pub fairing: Option<(usize, i64)>,
    /// the last Night of Lamps they set one on the river (`feast.rs`)
    pub lamp_day: Option<i64>,
    /// gold given to the dancers, house by house (`shows/patron.rs`)
    pub tips: [u32; shows::HOUSES],
    pub vampire: bool,
    /// the night they scattered grave dust on themselves (`peddler.rs`)
    pub dust_day: Option<i64>,
    pub atoned: (i64, u8),
    pub mana_t: f32,
    pub med_t: f32,
    pub potion_cd: f32,
    pub cap_warned: bool,
    /// a climb under way: from, to, and whether it goes up
    pub climb: Option<((i32, i32), (i32, i32), bool)>,
    /// time before telling a rider again that they cannot climb
    pub climb_told: f32,
    pub repath_t: f32,
    pub still_t: f32,
    pub blocking: bool,
    pub kick_cd: f32,
    /// seconds before the player can leap again (`leap.rs`)
    pub jump_cd: f32,
    /// what the player carries over their head (`carry.rs`): a body's id
    pub carry: Option<u32>,
    /// the bucket is full of water (`douse.rs`)
    pub bucket_full: bool,
    pub horse: Option<Steed>,
    /// in the saddle: the horse is part of the player until they get down
    pub riding: bool,
    /// seconds of oil left in the lantern (`game/lamp.rs`)
    pub lamp_fuel: f32,
    /// the lantern shuttered by hand
    pub lamp_off: bool,
    /// the player has been told tonight that there is no light to be had
    pub lamp_told: bool,
    /// the lantern filled with starlight in Asterhal: it needs no oil
    pub starlamp: bool,
    /// the player's house: its corner (`game/house.rs`)
    pub house: Option<(i32, i32)>,
    /// seconds of a nightsight potion left (`game/alchemy.rs`)
    pub nightsight: f32,
    /// alchemy: the mixtures found out, one to a bit; what is in the mortar, and
    /// whether one is trying things; seconds left of what one has drunk; and the
    /// alchemists' cards one has seen to (`game/alchemy.rs`)
    pub recipes: u32,
    pub mortar: Vec<&'static str>,
    pub mixing: bool,
    pub tonics: [f32; alchemy::TONICS],
    pub carded: Vec<(usize, i64)>,
    /// the place marked on the player's recall rune (`game/runes.rs`)
    pub rune: Option<(i32, i32)>,
    /// afloat in the boat (`game/boat.rs`)
    pub sailing: bool,
    /// driving this steam carriage (`game/carriage.rs`); not saved
    pub driving: Option<u32>,
    /// the player's own steam carriage, out in Velaquara or at the works
    pub carriage: Option<carriage::Owned>,
    /// strikes left of the poison on the player's blade (`game/poison.rs`)
    pub venom: u8,
    /// seconds till the open sea may next send up a serpent (`game/serpents.rs`)
    pub serpent_t: f32,
    /// furniture set down in the player's house: (x, y, object) (`game/carpentry.rs`)
    pub furniture: Vec<(i32, i32, u8)>,
    /// the rest of the way, held while knocked down or blocking
    pub held: Vec<(i32, i32)>,
    /// seconds before the player can be knocked down again
    pub steady_t: f32,
    /// seconds the player has waited for a creature in their way
    pub wait_t: f32,
    /// the player's pace this moment, gathering toward the pace they mean to
    /// go at and falling away from it smoothly (`player_tick`)
    pub gait: f32,
    /// hidden from sight (`game/hiding.rs`)
    pub hidden: bool,
    /// the creatures the player last read on the ground (`game/tracking.rs`)
    pub tracked: Vec<u32>,
    /// campfires the player has lit: (x, y, seconds left) (`game/camping.rs`)
    pub fires: Vec<(i32, i32, f32)>,
    /// the pet being bandaged, if the bandage is for a pet
    pub bandage_pet: Option<u32>,
}

impl Pl {
    pub fn new() -> Pl {
        Pl {
            name: String::new(),
            female: false,
            hair: HAIR[0],
            str_: 30,
            dex: 25,
            int_: 25,
            skills: [0; N_SKILLS],
            gold: 0,
            bank_gold: 0,
            vans: vec![],
            elves: Default::default(),
            pack: vec![],
            bank: vec![],
            weapon: None,
            shield: None,
            armor: None,
            spells: 0,
            karma: 0,
            fame: 0,
            kills: 0,
            lines_best: 0,
            read: 0,
            dice_log: true,
            parley_t: 0.0,
            tips_t: 0.0,
            war: false,
            ghost: false,
            chase: false,
            action: Action::None,
            pending: Pending::None,
            targeting: -1,
            tool_target: None,
            last_spell: -1,
            hp_t: 0.0,
            rot: 0.0,
            rot_t: 0.0,
            blessed_day: None,
            kiss: 0.0,
            fairing: None,
            lamp_day: None,
            tips: [0; shows::HOUSES],
            vampire: false,
            dust_day: None,
            atoned: (i64::MIN, 0),
            mana_t: 0.0,
            med_t: 0.0,
            potion_cd: 0.0,
            cap_warned: false,
            climb: None,
            climb_told: 0.0,
            repath_t: 0.0,
            still_t: 0.0,
            blocking: false,
            kick_cd: 0.0,
            jump_cd: 0.0,
            carry: None,
            bucket_full: false,
            horse: None,
            riding: false,
            lamp_fuel: 0.0,
            lamp_off: false,
            lamp_told: false,
            starlamp: false,
            house: None,
            nightsight: 0.0,
            recipes: 0,
            mortar: vec![],
            mixing: false,
            tonics: [0.0; alchemy::TONICS],
            carded: vec![],
            rune: None,
            sailing: false,
            driving: None,
            carriage: None,
            venom: 0,
            serpent_t: 30.0,
            furniture: vec![],
            held: vec![],
            steady_t: 0.0,
            wait_t: 0.0,
            gait: 0.0,
            hidden: false,
            tracked: vec![],
            fires: vec![],
            bandage_pet: None,
        }
    }
    pub fn sk(&self, s: usize) -> f32 {
        self.skills[s] as f32 / 10.0
    }
    pub fn total_skill(&self) -> i32 {
        self.skills.iter().sum()
    }
    pub fn mhp(&self) -> i32 {
        30 + self.str_
    }
    pub fn mmana(&self) -> i32 {
        self.int_.max(1)
    }
    pub fn count(&self, id: usize) -> u32 {
        self.pack.iter().filter(|i| i.id == id).map(|i| i.qty).sum()
    }
    pub fn take(&mut self, id: usize, mut n: u32) -> bool {
        if self.count(id) < n {
            return false;
        }
        let mut k = 0;
        while n > 0 && k < self.pack.len() {
            if self.pack[k].id == id {
                let t = self.pack[k].qty.min(n);
                self.pack[k].qty -= t;
                n -= t;
                if self.pack[k].qty == 0 {
                    self.pack.remove(k);
                    continue;
                }
            }
            k += 1;
        }
        true
    }
    pub fn add(&mut self, it: Item) {
        if it.def().stack {
            if let Some(e) = self
                .pack
                .iter_mut()
                .find(|e| e.id == it.id && e.blessed == it.blessed)
            {
                e.qty += it.qty;
                return;
            }
            self.pack.push(it);
        } else {
            for _ in 0..it.qty.max(1) {
                self.pack.push(Item {
                    qty: 1,
                    ..it.clone()
                });
            }
        }
    }
    pub fn weapon_def(&self) -> &'static ItemDef {
        match &self.weapon {
            Some(w) => w.def(),
            None => &ITEMS[0],
        }
    }
    pub fn has_tool(&self, skill: usize) -> bool {
        let s = skill as i32;
        self.weapon
            .as_ref()
            .map(|w| w.def().tool == s)
            .unwrap_or(false)
            || self.pack.iter().any(|i| i.def().tool == s)
    }
    pub fn has_book(&self) -> bool {
        let b = item_idx("spellbook");
        self.pack.iter().any(|i| i.id == b)
    }
    pub fn ar(&self) -> i32 {
        self.armor.as_ref().map(|a| a.ar()).unwrap_or(0)
            + self.shield.as_ref().map(|a| a.ar()).unwrap_or(0)
            + if self.tonic(alchemy::STONE) { 12 } else { 0 }
    }
    pub fn title(&self) -> String {
        let mut best = 0;
        for s in 0..N_SKILLS {
            if self.skills[s] > self.skills[best] {
                best = s;
            }
        }
        let rank = skill_rank(self.skills[best]);
        let karma = karma::karma_word(self.karma);
        let lord = if self.fame >= 10000 {
            if self.female {
                "Lady "
            } else {
                "Lord "
            }
        } else {
            ""
        };
        let mut t = String::new();
        if !karma.is_empty() || !lord.is_empty() {
            t = format!("The {}{}", karma, lord);
        }
        t.push_str(&self.name);
        if !rank.is_empty() {
            t.push_str(&format!(", {} {}", rank, SKILL_TITLE[best]));
        }
        t
    }
    pub fn stat_mut(&mut self, s: usize) -> &mut i32 {
        match s {
            0 => &mut self.str_,
            1 => &mut self.dex,
            _ => &mut self.int_,
        }
    }
}

/// How far above the feet the camera centres on the player, in pixels at
/// zoom 1: about the middle of a standing figure.
const CAM_BODY: f32 = 16.0;

pub struct Game {
    pub rng: Rng,
    pub map: Map,
    pub ents: Vec<Ent>,
    pub pl: Pl,
    pub corpses: Vec<Corpse>,
    pub fx: Vec<Fx>,
    pub floats: Vec<Float>,
    pub decals: Vec<Decal>,
    pub spawners: Vec<Spawner>,
    /// the tales of Hollowmere, Gloamhold and the hill forts (`game/quests.rs`)
    pub quests: quests::Quests,
    /// the evenings of the pubs' minstrels (`game/minstrel.rs`)
    pub minstrels: Vec<minstrel::Minstrel>,
    /// locked chests: (chest id, the lock in tenths of skill)
    pub locks: Vec<(u32, i32)>,
    /// weather held fixed (for looking at the art), or None
    pub force_weather: Option<sky::Weather>,
    /// the developer's console's switches (`game/console.rs`): not saved
    pub dev: console::Dev,
    /// the day the Undercroft's strongboxes were last filled (not saved)
    pub restock_day: i64,
    /// sheep shorn of late: (id, seconds till the fleece is back)
    pub shorn: Vec<(u32, f32)>,
    /// the living world: calendar, powers and places (see `sim.rs`)
    pub sim: crate::sim::Sim,
    /// raids and caravans on the roads
    pub travels: Vec<travel::Travel>,
    /// the caravans and boats of China, and the ways they go (`game/cargo.rs`)
    pub convoys: Vec<cargo::Convoy>,
    /// rebels on the roads, relief officers in the towns (`game/troubles.rs`)
    pub posts: Vec<troubles::Post>,
    /// the last day whose news was cried in the street (`game/cities.rs`)
    pub cried: i64,
    /// what the council and a fever have put in the street (`game/halls.rs`)
    pub halls: halls::Halls,
    /// the soldiers one is to meet on the road (`game/wars.rs`)
    pub field: wars::Field,
    /// what is to be seen of a rich or a poor town (`game/purse.rs`)
    pub street: purse::Street,
    /// what goes on in the streets of Rome, the tropics and the desert
    pub shows: Vec<shows::Show>,
    /// what the town has put on for one (`decked.rs`)
    pub decked: Option<decked::Decked>,
    /// the celebration that is going on near by, if any (`fetes.rs`)
    pub fair: Option<fetes::Fair>,
    /// the one that the player has been told of; and their lanterns in the sky
    pub fair_told: Option<usize>,
    pub wishes: Vec<(f32, f32, f32)>,
    /// the lamps the player has set on the river: where, when, which
    pub lamps: Vec<(f32, f32, f32, usize)>,
    pub goods_roads: std::collections::HashMap<(usize, usize), std::rc::Rc<Vec<(i32, i32)>>>,
    /// the mood of drowned Saltgrave toward the player
    pub salt: saltgrave::Salt,
    /// the witches: whose hut kneels, who is out, who is a hen
    /// (`game/witches.rs`)
    pub coven: witches::Coven,
    /// what the townsfolk make of the player (`game/hearts.rs`)
    pub hearts: hearts::Hearts,
    /// what goes on in the streets (`game/streets.rs`)
    pub streets: streets::Streets,
    /// who of the townsfolk is in bed (`game/rounds.rs`)
    pub rounds: rounds::Rounds,
    /// thieves in the night, and how far the player is in that trade
    pub thieves: thieves::Thieves,
    /// the night watch, and the round under way
    pub watch: watch::Watch,
    /// the Bowl at Zhurr, and the stone at Hargath
    pub pit: pit::Pit,
    pub fury: fury::Fury,
    /// the clan's calf, and his mother (`game/mammoth.rs`)
    pub mam: mammoth::Mam,
    /// the race from Hargath to Zhurr (`game/race.rs`)
    pub race: race::Race,
    /// the clan's feast for whoever won it (`game/revel.rs`)
    pub revel: revel::Revel,
    /// the two thrones, and what one does for them (`game/thrones.rs`)
    pub thrones: thrones::Thrones,
    /// what is settled once a day, and what the player's own tale has in it
    /// (`game/fates.rs`, `game/teller.rs`)
    pub fates: fates::Fates,
    pub teller: teller::Teller,
    /// the one who goes the same roads (`game/rival.rs`)
    pub rival: Option<rival::Rival>,
    pub beside: rival::Beside,
    /// what the townsfolk are to one another (`game/lives.rs`)
    pub lives: lives::Lives,
    /// what some of them are doing in the street (`game/doings.rs`)
    pub doings: doings::Doings,
    /// the player looks on, from the air (`game/crow.rs`)
    pub crow: Option<crow::Crow>,
    /// she who is only passing through (`game/moss.rs`)
    pub moss: moss::Moss,
    /// the orcs' war-band on its round of Dolgrim (`game/dolgrim.rs`)
    pub patrol: dolgrim::Patrol,
    /// seconds until the Shadow is worked out again
    pub shadow_t: f32,
    /// how dark the view is about the player, 0..1, eased
    pub gloom_view: f32,
    /// the player stands in deep Shadow
    pub in_shadow: bool,
    /// an eclipse (a quest's doing): how much of the sun is gone, 0..1, and
    /// how long it has yet to run
    pub eclipse: (f32, f32),
    /// the orcs of Vathmor let the player by (a quest's doing)
    pub truce: bool,
    /// tenths of the land under the Shadow, as last told (-1: not yet)
    pub shadow_band: i32,
    /// bumped when the minimap changes, so the host redraws the radar
    pub mini_ver: u32,
    /// how thick the canopy is over the player, 0..1, eased
    pub forest_view: f32,
    /// the fires drawn this frame that smoke: (screen x, y of the flame,
    /// size, kind), gathered while drawing and smoked over the top
    /// the outlines on screen of the roofs drawn this frame: a lamp or a
    /// fire on the ground below lights none of them (`render/light.rs`)
    pub roof_shade: std::cell::RefCell<Vec<Vec<(f32, f32)>>>,
    /// the carriages' headlamp beams drawn this frame: each a fan of nested
    /// bands on the screen (outline, how much of the dark it thins) and its
    /// colour (`render/carriage.rs`, `night_layer`)
    pub beams: std::cell::RefCell<Vec<(Vec<(Vec<(f32, f32)>, f32)>, u32)>>,
    /// shafts of light in the dark air this frame (the lighthouse's turning
    /// beams): outline, colour, strength; added over the night
    pub rays: std::cell::RefCell<Vec<(Vec<(f32, f32)>, u32, f32)>>,
    /// lamps standing at the water's edge this frame, their light broken in
    /// the water: screen x, y where it meets the water, how far down it
    /// reaches, colour, strength
    pub glints: std::cell::RefCell<Vec<(f32, f32, f32, u32, f32)>>,
    pub smoke: std::cell::RefCell<Vec<(f32, f32, f32, u8)>>,
    /// the isle of the Void the player was last told they came to
    pub isle_seen: Option<usize>,
    /// already told that the moongate they stand in is shut
    pub gate_seen: bool,
    /// the weather last told in the journal (`sky::Weather` as u8)
    pub weather_seen: u8,
    pub journal: VecDeque<(u32, String, u32)>,
    pub jid: u32,
    pub time: f32,
    /// seconds until the next peril of the night, out of doors
    pub night_t: f32,
    /// the creatures the night has sent, to go back into it at dawn
    pub night_folk: Vec<u32>,
    /// the creature that slew the player and was named for it (`nemesis.rs`)
    pub nemesis: Option<nemesis::Nemesis>,
    /// the last creature to strike the player, and when (by `clock`)
    pub last_foe: (u32, f32),
    /// blows swung but not yet landed: a blow lands when the blade does,
    /// part way through the swing, not as it starts (see `IMPACT`)
    pub blows: Vec<Blow>,
    /// seconds of hit-stop left: the world all but stands still a moment on
    /// a heavy blow (a critical, a knock-down, a kill), so it is felt
    pub hitstop: f32,
    /// the screen's shake after a heavy blow on the player (1 -> 0)
    pub shake: f32,
    /// seconds till a worn curse drinks again (`curse.rs`)
    pub curse_t: f32,
    /// graves broken open lately: x, y and the day (`graves.rs`)
    pub robbed: Vec<(i32, i32, i64)>,
    /// the last night the bone-peddler was looked for (`peddler.rs`)
    pub peddler_night: i64,
    /// the last day the Dread were looked for by bounty hunters (`karma.rs`)
    pub hunters_day: i64,
    /// seconds till the sun next burns vampires; the Count slain for good
    /// (`vampire.rs`)
    pub sun_t: f32,
    pub count_slain: bool,
    /// the vampires were last seen awake (for the dusk's warning)
    pub vamps_awake: bool,
    /// asleep: where, and how long (`game/night.rs`)
    pub sleep: Option<night::Sleep>,
    /// the dark of sleep lifting from the screen on waking, 1..0
    pub wake_shade: f32,
    pub clock: f32,
    pub created: bool,
    pub win: Win,
    pub hud_ver: u32,
    /// sounds heard this frame, for the host to play (`game/sfx.rs`)
    pub sfx: Vec<(u8, f32, f32)>,
    /// the walk's phase at the last footfall (`game/sfx.rs`)
    pub step_ph: f32,
    pub ui_ver: u32,
    pub w: f32,
    pub h: f32,
    pub zoom: f32,
    pub camx: f32,
    pub camy: f32,
    pub next_id: u32,
    pub ptr_down: bool,
    pub ptr_t: f32,
    pub ptr_x0: f32,
    pub ptr_y0: f32,
    pub ptr_x: f32,
    pub ptr_y: f32,
    pub steering: bool,
    pub keys: u8,
    pub cmds: Canvas,
    pub mini: Vec<u8>,
    /// the realm the minimap shows (`world/realms.rs`)
    pub mini_realm: u8,
    pub dest: Option<(i32, i32)>,
    pub seed: u32,
    pub tab: u8,
    pub zoom_mul: f32,
    /// CSS pixels per art pixel (the host renders at low resolution)
    pub pix: f32,
    pub sprites: crate::render::SpriteCache,
    /// pre-rendered ground, in chunks the host keeps as canvases
    pub ground: crate::render::GroundCache,
    /// kegs, bottles and rubble flying about, and the blasts that throw
    /// them (`game/blast.rs`)
    pub blast: blast::Blast,
    /// the steam carriages (`game/carriage.rs`)
    pub garage: carriage::Garage,
    /// everyone leaping or thrown through the air (`game/leap.rs`)
    pub flights: Vec<leap::Flight>,
    /// what is burning, and what has burnt (`game/blaze.rs`)
    pub blaze: blaze::Blaze,
    /// lightning and hail (`game/storm.rs`)
    pub storm: storm::Storms,
    /// tornadoes (`game/twister.rs`)
    pub twisters: twister::Twisters,
    /// earthquakes (`game/quake.rs`)
    pub quakes: quake::Quakes,
    /// the worms of the Burning Sea, and the spice (`game/worm.rs`)
    pub worms: worm::Worms,
    /// the island that gets up and walks (`game/hill.rs`)
    pub hill: hill::Hill,
    /// the beasts of Nyanza (`game/safari.rs`)
    pub safari: safari::Safari,
    /// what has been wrecked, to be mended (`game/rebuild.rs`)
    pub scars: rebuild::Scars,
    /// the houses founded towns have built (`game/growth.rs`)
    pub growth: growth::Growth,
    /// the build studio, and the plan it has made (`game/studio.rs`)
    pub studio: studio::Studio,
    /// the quests made in it (`game/script.rs`)
    pub tales: script::Tales,
    /// a scene of theirs that is on, and how dark it has made the screen
    /// (`game/scene.rs`)
    pub scene: Option<scene::Scene>,
    pub scene_shade: f32,
}

const PLAYER_SPEED: f32 = 3.6;
/// how much faster the player runs than walks
const RUN_SPEED: f32 = 1.5;
/// seconds for the player's pace to gather (setting off, walk into run) and
/// to fall away (run into walk, onto a slope): a step taken, not a jolt
const GAIT_UP: f32 = 0.32;
const GAIT_DOWN: f32 = 0.2;
/// the pace a step sets off at, against the full pace
const GAIT_START: f32 = 0.4;
/// over how much of the last tile of a walk the player slows to a halt, and
/// the pace they are down to at the end
const EASE_OUT: f32 = 0.9;
const EASE_MIN: f32 = 0.4;
/// Everyone's pace: every speed (the player's, riding, folk, beasts and
/// monsters) is scaled by this, and the walk cycle with it, so feet keep to
/// the ground.
pub const PACE: f32 = 0.7;
/// how much faster a mounted player walks and gallops than they walk and run
const RIDE_SPEED: f32 = 1.5;
/// how fast a climb goes, against walking
const CLIMB_SPEED: f32 = 0.3;

impl Game {
    /// A name for someone of trade `v` who lives at (x, y), in the way of
    /// the land there.
    pub(crate) fn name_folk(&mut self, v: usize, x: i32, y: i32) -> String {
        let vd = &VENDORS[v];
        if let Some(k) = self.map.ferry.iter().position(|&f| f == (x, y)) {
            return ferry::MASTERS[k].to_string();
        }
        if v == V_STALL {
            // named for what their stall sells
            let k = self.map.stall_kind(x + 1, y).unwrap_or(0);
            // (in the souq, with the names of the desert)
            let names = if self.map.in_shabwa(x, y) {
                desert_folk(V_FOLK).0
            } else if self.map.roman(x, y) {
                roman_folk(V_FOLK).0
            } else if self.map.in_raj(x, y) {
                south_folk(V_FOLK).0
            } else {
                vd.names
            };
            format!(
                "{} {}",
                self.rng.pick(names),
                crate::pack::t(STALL_TITLES[k])
            )
        } else if self.map.in_hold(x, y) && !dwarf_folk(v).0.is_empty() {
            // the dwarves of the hold
            let (names, title, _) = dwarf_folk(v);
            let n = self.rng.pick(names);
            if title.is_empty() {
                n.to_string()
            } else {
                format!("{n} {}", crate::pack::t(title))
            }
        } else if self.map.in_shabwa(x, y) && !desert_folk(v).0.is_empty() {
            // the people of the desert's stone city
            let (names, title, _) = desert_folk(v);
            let n = self.rng.pick(names);
            if title.is_empty() {
                n.to_string()
            } else {
                format!("{n} {}", crate::pack::t(title))
            }
        } else if self.map.in_astra(x, y) && !star_folk(v).0.is_empty() {
            // the star-folk of Asterhal
            let (names, title, _) = star_folk(v);
            let n = self.rng.pick(names);
            if title.is_empty() {
                n.to_string()
            } else {
                format!("{n} {}", crate::pack::t(title))
            }
        } else if let Some((names, title, _)) = empire_folk(&self.map, v, x, y) {
            // the empires' people: Romans, and the people of China
            let n = self.rng.pick(names);
            if title.is_empty() {
                n.to_string()
            } else {
                format!("{n} {}", crate::pack::t(title))
            }
        } else if self.map.in_raj(x, y) && !south_folk(v).0.is_empty() {
            // the southern cities' own people
            let (names, title, _) = south_folk(v);
            let n = self.rng.pick(names);
            if title.is_empty() {
                n.to_string()
            } else {
                format!("{n} {}", crate::pack::t(title))
            }
        } else if vd.title.is_empty() {
            self.rng.pick(vd.names).to_string()
        } else {
            format!("{} {}", self.rng.pick(vd.names), vd.title)
        }
    }

    pub fn new(seed: u32) -> Game {
        let map = generate(seed);
        let mut g = Game {
            rng: Rng::new(seed as u64 * 7919 + 1),
            ents: vec![],
            pl: Pl::new(),
            corpses: vec![],
            fx: vec![],
            floats: vec![],
            decals: vec![],
            spawners: vec![],
            quests: quests::Quests::default(),
            minstrels: vec![],
            locks: vec![],
            force_weather: None,
            dev: console::Dev::default(),
            restock_day: i64::MIN,
            shorn: vec![],
            sim: {
                let mut sim = crate::sim::Sim::new(crate::pack::get());
                // (no two worlds have the same troubles)
                sim.economy.seed = seed;
                sim
            },
            travels: vec![],
            convoys: vec![],
            posts: vec![],
            cried: i64::MIN,
            halls: Default::default(),
            field: Default::default(),
            street: Default::default(),
            shows: vec![],
            decked: None,
            fair: None,
            fair_told: None,
            wishes: vec![],
            lamps: vec![],
            goods_roads: Default::default(),
            salt: saltgrave::Salt::default(),
            coven: witches::Coven::default(),
            hearts: hearts::Hearts::default(),
            streets: streets::Streets::default(),
            rounds: Default::default(),
            thieves: Default::default(),
            watch: Default::default(),
            pit: Default::default(),
            fury: Default::default(),
            mam: Default::default(),
            race: Default::default(),
            revel: Default::default(),
            thrones: Default::default(),
            fates: Default::default(),
            teller: Default::default(),
            rival: None,
            beside: Default::default(),
            lives: Default::default(),
            doings: Default::default(),
            crow: None,
            moss: Default::default(),
            patrol: dolgrim::Patrol::default(),
            shadow_t: 0.0,
            gloom_view: 0.0,
            in_shadow: false,
            truce: false,
            eclipse: (0.0, 0.0),
            shadow_band: -1,
            mini_ver: 0,
            forest_view: 0.0,
            smoke: Default::default(),
            roof_shade: Default::default(),
            beams: Default::default(),
            rays: Default::default(),
            glints: Default::default(),
            isle_seen: None,
            gate_seen: false,
            weather_seen: u8::MAX,
            journal: VecDeque::new(),
            jid: 0,
            time: 60.0,
            night_t: 20.0,
            night_folk: vec![],
            nemesis: None,
            last_foe: (0, -99.0),
            blows: vec![],
            hitstop: 0.0,
            shake: 0.0,
            curse_t: 25.0,
            robbed: vec![],
            peddler_night: i64::MIN,
            hunters_day: i64::MIN,
            sun_t: 4.0,
            count_slain: false,
            vamps_awake: false,
            sleep: None,
            wake_shade: 0.0,
            clock: 0.0,
            created: false,
            win: Win::None,
            hud_ver: 1,
            sfx: vec![],
            step_ph: 0.0,
            ui_ver: 1,
            w: 800.0,
            h: 600.0,
            zoom: 1.0,
            camx: 0.0,
            camy: 0.0,
            next_id: 1,
            ptr_down: false,
            ptr_t: 0.0,
            ptr_x0: 0.0,
            ptr_y0: 0.0,
            ptr_x: 0.0,
            ptr_y: 0.0,
            steering: false,
            keys: 0,
            cmds: Canvas::default(),
            mini: vec![0; N * 4],
            mini_realm: 0,
            dest: None,
            seed,
            tab: 0,
            zoom_mul: 1.0,
            pix: 1.0,
            sprites: Default::default(),
            ground: Default::default(),
            blast: Default::default(),
            garage: Default::default(),
            flights: vec![],
            blaze: Default::default(),
            storm: Default::default(),
            twisters: Default::default(),
            quakes: Default::default(),
            worms: Default::default(),
            hill: Default::default(),
            safari: Default::default(),
            scars: Default::default(),
            growth: Default::default(),
            studio: Default::default(),
            tales: Default::default(),
            scene: None,
            scene_shade: 0.0,
            map,
        };
        let (sx, sy) = g.map.start;
        let id = g.nid();
        g.ents
            .push(Ent::new(id, EK::Player, "Stranger".into(), sx, sy, 50));
        let npcs: Vec<(usize, i32, i32, u8)> = g
            .map
            .npcs
            .iter()
            .map(|&(v, x, y)| (v, x, y, 0))
            .chain(g.map.guests.iter().copied())
            .collect();
        for (v, x, y, fl) in npcs {
            let id = g.nid();
            let nm = g.name_folk(v, x, y);
            // a post set down on a lamp, a barrel or a mushroom: the nearest
            // open ground instead, so no one stands inside a lamp post
            let (x, y) = if fl == 0 && !g.map.passable(x, y) {
                g.map.nearest_open(x, y, 3).unwrap_or((x, y))
            } else {
                (x, y)
            };
            let mut e = Ent::new(id, EK::Npc(v), nm, x, y, 500);
            e.look = g.rng.next_u32();
            e.ai_t = g.rng.f() * 5.0;
            e.fl = fl;
            g.ents.push(e);
        }
        g.fill_under_chests();
        let sp = g.map.spawns.clone();
        for (m, x, y, r, max) in sp {
            g.spawners.push(Spawner {
                mon: mon_idx(m),
                site: crate::sim::site_of(m),
                x,
                y,
                r,
                max,
                t: 0.0,
                den: false,
            });
        }
        for si in 0..g.spawners.len() {
            // Shabwa's beasts are drawn from a chance of their own, so the
            // rest of the world comes out as it did before they came
            let (sx, sy) = (g.spawners[si].x, g.spawners[si].y);
            let saved = g.map.in_shabwa(sx, sy).then(|| g.rng.clone());
            for _ in 0..g.spawn_cap(si) {
                g.spawn(si);
            }
            if let Some(r) = saved {
                g.rng = r;
            }
        }
        g.raise_pilkhana();
        g.settle_herd();
        let paddock = g.map.paddock.clone();
        for (k, (x, y)) in paddock.into_iter().enumerate() {
            let i = g.spawn_horse(x, y, "the stablemaster's horse", (k % 5) as u8);
            if let Some(h) = &mut g.ents[i].horse {
                h.tame = 2;
            }
            g.ents[i].dir8 = (k as u8 * 3) % 8;
            g.ents[i].anim.vdir = g.ents[i].dir8;
        }
        g.raise_witches();
        g.lay_plans();
        g.build_minimap();
        g.tell_apart();
        g.snap_camera();
        g
    }
    /// Where two in a town go by one name, their neighbours have found another
    /// for the second.
    fn tell_apart(&mut self) {
        const BY: [&str; 7] = ["Young", "Long", "Little", "Red", "Deaf", "Poor", "Other"];
        let mut had: std::collections::HashMap<(usize, String), usize> = Default::default();
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let Some(t) = self.map.trade_town(e.home.0, e.home.1) else {
                continue;
            };
            if !matches!(e.k, EK::Npc(V_FOLK | V_VILLAGER | V_ELF)) {
                continue;
            }
            let n = had.entry((t, e.name.clone())).or_default();
            *n += 1;
            if (2..=BY.len() + 1).contains(n) {
                let old = ["Old ", "Widow ", "Brother ", "Sister "]
                    .iter()
                    .any(|b| e.name.starts_with(b));
                let by = if old && *n == 2 { "Other" } else { BY[*n - 2] };
                self.ents[i].name = format!("{by} {}", e.name);
            }
        }
    }

    /// Where the camera looks to have the player in the middle of the
    /// screen: their body, not their feet, and as high as they stand (on a
    /// terrace, upstairs).
    pub fn cam_target(&self) -> (f32, f32) {
        if let Some(at) = self.scene_cam() {
            return at;
        }
        let p = &self.ents[0];
        // (what the crow sees is told at the foot of the screen: `crow.rs`)
        let low = if self.crow.is_some() {
            0.1 * self.h / self.zoom
        } else {
            0.0
        };
        let up = p.anim.vz * crate::render::LH + CAM_BODY - low;
        ((p.x - p.y) * 32.0, (p.x + p.y) * 16.0 - up)
    }

    /// Is the player on the move or in a fight (the host draws more frames
    /// a second then, and fewer at rest)?
    pub fn lively(&self) -> bool {
        let p = &self.ents[0];
        !p.path.is_empty()
            || self.in_scene()
            || self.crow_wing().is_some()
            || self.steering
            || self.ptr_down
            || self.keys != 0
            || p.anim.atk > 0.0
            || p.anim.hurt > 0.0
            || !self.blows.is_empty()
            // (what flies about out of sight, a guard's bolt across the town,
            // is no reason to hurry)
            || self.fx.iter().any(|f| {
                p.dist(f.x0, f.y0) < IN_VIEW || p.dist(f.x1, f.y1) < IN_VIEW
            })
            || self.shake > 0.0
            || self.hitstop > 0.0
            || (self.pl.war && p.combat.target != 0)
            || self.pl.sailing
            || self.pl.climb.is_some()
    }

    /// Put the camera on the player at once (after a jump in position).
    pub fn snap_camera(&mut self) {
        let (tx, ty) = self.ents[0].tile();
        let ground = self.map.surface(tx, ty) + self.ents[0].fl as f32 * crate::render::STOREY;
        self.ents[0].anim.vz = ground;
        (self.camx, self.camy) = self.cam_target();
    }

    pub fn nid(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    /// The minimap: the realm the player is in, and nothing of the others.
    pub fn build_minimap(&mut self) {
        self.mini_realm = self.view_realm();
        for i in 0..N {
            let c = self.mini_px(i);
            self.mini[i * 4..i * 4 + 4].copy_from_slice(&c);
        }
    }

    /// A tile's colour on the minimap: clear where it is not in the realm
    /// shown, or falls away into the Void.
    pub fn mini_px(&self, i: usize) -> [u8; 4] {
        let (x, y) = (i as i32 % W, i as i32 / W);
        if self.map.realm(x, y) != self.mini_realm || self.map.t[i] == T_VOID {
            [0, 0, 0, 0]
        } else if self.map.in_norse(x, y) && self.map.t[i] == T_GRASS {
            // snow, the higher the whiter, and the pines dark on it
            match self.map.o[i] {
                O_TREE => [70, 98, 92, 255],
                _ => {
                    let k = 178 + 18 * self.map.level(x, y).min(3) as u8;
                    [k, k + 8, k + 20, 255]
                }
            }
        } else if self.map.in_nyanza(x, y) && self.map.t[i] == T_GRASS {
            // the jungle's green, and the grass, which is not
            match (self.map.nyanza_jungle(x, y), self.map.o[i]) {
                (true, O_TREE) => [34, 74, 38, 255],
                (true, _) => [52, 98, 48, 255],
                (_, O_TREE) => [98, 104, 48, 255],
                _ => [158, 138, 72, 255],
            }
        } else if self.map.in_isles(x, y) && matches!(self.map.t[i], T_GRASS | T_DIRT) {
            // hers is green, his is grey, and the rest is anybody's
            match (self.map.isle_part(x, y), self.map.o[i]) {
                (2, _) => [118, 118, 122, 255],
                (1, O_TREE) => [52, 118, 72, 255],
                (1, _) => [112, 168, 96, 255],
                (_, O_TREE) => [58, 96, 52, 255],
                _ => [132, 146, 84, 255],
            }
        } else if self.map.in_march(x, y) && matches!(self.map.t[i], T_GRASS | T_DIRT) {
            // grey hills, a red steppe, a black marsh
            match (self.map.march_part(x, y), self.map.o[i], self.map.t[i]) {
                (_, _, T_DIRT) => [148, 84, 58, 255],
                (0, O_TREE, _) => [54, 74, 58, 255],
                (0, ..) => {
                    let k = 14 * self.map.level(x, y).min(4) as u8;
                    [98 + k, 108 + k, 92 + k, 255]
                }
                (1, ..) => [166, 134, 78, 255],
                (_, O_TREE, _) => [40, 48, 38, 255],
                _ => [62, 72, 50, 255],
            }
        } else {
            mini_color(&self.map, i)
        }
    }

    pub fn msg(&mut self, s: &str, col: u32) {
        self.jid += 1;
        self.journal.push_back((self.jid, s.to_string(), col));
        while self.journal.len() > 100 {
            self.journal.pop_front();
        }
        self.hud_ver += 1;
    }
    pub fn touch_ui(&mut self) {
        self.ui_ver += 1;
        self.hud_ver += 1;
    }
    /// Index of the living entity with this id.
    pub fn find(&self, id: u32) -> Option<usize> {
        find_ent(&self.ents, id)
    }
    pub fn p(&self) -> &Ent {
        &self.ents[0]
    }
    pub fn pm(&mut self) -> &mut Ent {
        &mut self.ents[0]
    }

    /// How many a spawner keeps: the wild's follow the strength of their
    /// site in the world simulation, the beasts of the streets don't.
    fn spawn_cap(&self, si: usize) -> usize {
        let s = &self.spawners[si];
        if s.den {
            return s.max;
        }
        if MONS[s.mon].domestic {
            s.max
        } else if of_the_void(MONS[s.mon].id)
            || gentle_wild(MONS[s.mon].id)
            // (the Bane is always in its Pit)
            || MONS[s.mon].id == "deepbane"
        {
            s.max
        } else if of_the_deep(MONS[s.mon].id) {
            // drowned Saltgrave teems while R'lyeh stands
            if self.sim.awake > 0.0 {
                s.max * 2
            } else {
                s.max
            }
        } else {
            self.sim.cap(s.site, s.max)
        }
    }

    fn spawn(&mut self, si: usize) {
        let s = &self.spawners[si];
        let (mi, sx, sy, r, den) = (s.mon, s.x, s.y, s.r, s.den);
        // (a den's own go about it, wherever it has been put)
        let way = Walker {
            fl: 0,
            sail: MONS[mi].swims,
            ..PERSON
        };
        let tame = MONS[mi].domestic;
        for _ in 0..30 {
            let x = sx + self.rng.range(-r, r);
            let y = sy + self.rng.range(-r, r);
            // (a farm's beasts are penned in, out of the wild's reach)
            if den {
                if !self.map.passable_as(x, y, way) {
                    continue;
                }
            } else if way.sail {
                // (what lives in the water is set down in it)
                if self.map.tile(x, y) != T_WATER || !self.map.passable_as(x, y, way) {
                    continue;
                }
            } else if !self.map.passable(x, y) || (!tame && !self.map.reach[idx(x, y)]) {
                continue;
            }
            // the wild keeps off guarded ground and the farms; the street
            // and farm beasts live there, out of doors
            if den {
            } else if tame != self.map.homely(x, y) || (tame && !self.map.outdoors(x, y)) {
                continue;
            }
            // drowned Saltgrave's streets are its folk's: the jungle's
            // beasts come no nearer than its edge
            if !den && !of_the_deep(MONS[mi].id) && self.in_salt(x, y) {
                continue;
            }
            if self.created && !self.studio.on && self.ents[0].dist(x as f32, y as f32) < 9.0 {
                continue;
            }
            let d = &MONS[mi];
            let id = self.nid();
            let mut e = Ent::new(id, EK::Mon(mi), d.name.to_string(), x, y, d.hp);
            e.home = (sx, sy);
            e.spawner = si as i32;
            e.ai_t = self.rng.f() * 3.0;
            if tame || d.id == "saltfolk" {
                // which coat it wears
                e.look = self.rng.next_u32();
            }
            // the pale, black-faced coats are langurs (`render::street_look`)
            if d.id == "monkey" && e.look % 4 >= 2 {
                e.name = "a langur".to_string();
            }
            // each walking tree has its own name, and its own shape
            if d.id == treefolk::TREE {
                e.look = self.rng.next_u32();
                e.name = treefolk::tree_name(e.look).to_string();
            }
            if d.id == "saltfolk" {
                e.name = self
                    .rng
                    .pick(&[
                        "a fisherman of Saltgrave",
                        "a net-mender",
                        "a hunched fisherman",
                        "an old woman of Saltgrave",
                        "a pale youth",
                        "a fishwife",
                    ])
                    .to_string();
            }
            if d.caster.len() > 0 {
                e.mana = 200;
                e.mmana = 200;
            }
            // a herd has its bull and its calf (`game/elephant.rs`): the
            // bull the stronger, the calf the weaker
            if d.id == "elephant" {
                let kind = self.next_of_herd(si);
                e.look = (self.rng.next_u32() & !3) | kind;
                e.name = elephant::name_of(kind).to_string();
                let hp = match kind {
                    elephant::BULL => d.hp * 5 / 4,
                    elephant::CALF => d.hp * 2 / 5,
                    _ => d.hp,
                };
                e.hp = hp;
                e.mhp = hp;
            }
            if d.id == "horse" {
                e.horse = Some(Horse {
                    tame: 0,
                    coat: 3 + self.rng.range(0, 1) as u8,
                });
            }
            self.ents.push(e);
            return;
        }
    }

    // ------------------------------------------------------------ character
    pub fn create(
        &mut self,
        name: &str,
        female: bool,
        hair: usize,
        tmpl: &str,
        custom: [usize; 3],
    ) {
        let mut pl = Pl::new();
        pl.name = if name.trim().is_empty() {
            "Stranger".to_string()
        } else {
            name.trim().chars().take(16).collect()
        };
        pl.female = female;
        pl.hair = HAIR[hair % HAIR.len()];
        pl.gold = 100;
        let mut items: Vec<(&str, u32)> = vec![];
        if let Some(t) = TEMPLATES.iter().find(|t| t.id == tmpl) {
            for &(s, v) in t.skills.iter() {
                pl.skills[s] = v;
            }
            pl.str_ = t.stats.0;
            pl.dex = t.stats.1;
            pl.int_ = t.stats.2;
            items.extend_from_slice(t.items);
            pl.spells = t.spells;
            // (they learn it at home)
            self.fury = fury::Fury {
                known: tmpl == "barbarian",
                lifted: -1,
                ..Default::default()
            };
        } else {
            let vals = [500, 300, 200];
            for (k, &s) in custom.iter().enumerate() {
                if s < N_SKILLS && pl.skills[s] == 0 {
                    pl.skills[s] = vals[k];
                }
            }
            pl.str_ = 30;
            pl.dex = 25;
            pl.int_ = 25;
            items.push(("dagger", 1));
            items.push(("bandage", 10));
            if pl.skills[MAGERY] > 0 {
                items.extend_from_slice(&[
                    ("spellbook", 1),
                    ("sa", 20),
                    ("ga", 10),
                    ("gi", 10),
                    ("ss", 10),
                    ("bp", 5),
                ]);
                pl.spells = 0b11;
                pl.int_ += 10;
                pl.str_ -= 10;
            }
            if pl.skills[MINING] > 0 {
                items.push(("pickaxe", 1));
            }
            if pl.skills[SMITHING] > 0 {
                items.extend_from_slice(&[("smithhammer", 1), ("ingot", 10)]);
            }
            if pl.skills[LUMBER] > 0 {
                items.push(("hatchet", 1));
            }
            if pl.skills[FISHING] > 0 {
                items.push(("fishingpole", 1));
            }
            if pl.skills[MACE] > 0 {
                items.push(("mace", 1));
            }
            if pl.skills[PARRY] > 0 {
                items.push(("buckler", 1));
            }
            // the tools of the newer crafts
            for (s, kit) in [
                (ARCHERY, &[("bow", 1), ("arrow", 60)][..]),
                (ALCHEMY, &[("mortar", 1), ("ga", 6), ("gi", 6)][..]),
                (BOWCRAFT, &[("fletchkit", 1), ("hatchet", 1)][..]),
                (LOCKPICK, &[("lockpick", 10)][..]),
                (TAILORING, &[("scissors", 1), ("sewingkit", 1)][..]),
                (POISONING, &[("poisonpotion", 2)][..]),
                (MUSIC, &[("lute", 1)][..]),
                (INSCRIBE, &[("scribepen", 1), ("blankscroll", 10)][..]),
                (CARPENTRY, &[("saw", 1), ("hatchet", 1)][..]),
            ] {
                if pl.skills[s] > 0 {
                    items.extend_from_slice(kit);
                }
            }
            items.push(("leather", 1));
        }
        // a lantern and oil for the nights
        items.extend_from_slice(&[("lantern", 1), ("oil", 2)]);
        pl.lamp_fuel = lamp::FLASK;
        for (id, q) in items {
            let mut it = Item::new(item_idx(id), q);
            it.blessed = true;
            pl.add(it);
        }
        self.pl = pl;
        self.quests = quests::Quests::default();
        self.tale_load(&[]);
        self.ents.retain(|e| e.tame() != 1);
        self.mam = Default::default();
        self.race = Default::default();
        self.revel = Default::default();
        self.thrones = Default::default();
        self.moss = Default::default();
        self.settle_herd();
        // auto-equip best starting gear
        let mut k = 0;
        while k < self.pl.pack.len() {
            let d = self.pl.pack[k].def();
            let slot_free = match d.k {
                K::Weapon => {
                    self.pl.weapon.is_none() && (d.tool < 0 || !self.pack_has_plain_weapon())
                }
                K::Armor => self.pl.armor.is_none(),
                K::Shield => self.pl.shield.is_none(),
                _ => false,
            };
            if slot_free {
                self.equip(k);
                continue;
            }
            k += 1;
        }
        let mhp = self.pl.mhp();
        let mm = self.pl.mmana();
        let (sx, sy) = self.map.start;
        let nm = self.pl.name.clone();
        let p = self.pm();
        p.name = nm;
        p.mhp = mhp;
        p.hp = mhp;
        p.mmana = mm;
        p.mana = mm;
        p.x = sx as f32;
        p.y = sy as f32;
        p.path.clear();
        self.created = true;
        self.win = Win::None;
        self.msg("Welcome to the realm, traveller.", C_GOLD);
        self.msg(
            "Tap the ground to walk, hold to steer. Go to war, then tap creatures to attack.",
            C_SYS,
        );
        self.msg("Skills improve as thou usest them.", C_SYS);
        self.touch_ui();
    }
    fn pack_has_plain_weapon(&self) -> bool {
        self.pl
            .pack
            .iter()
            .any(|i| i.def().k == K::Weapon && i.def().tool < 0)
    }

    pub fn sync_stats(&mut self) {
        let mhp = self.pl.mhp();
        let mm = self.pl.mmana();
        let p = &mut self.ents[0];
        p.mhp = mhp;
        p.mmana = mm;
        p.hp = p.hp.min(mhp);
        p.mana = p.mana.min(mm);
        self.hud_ver += 1;
    }

    // ------------------------------------------------------------ skills
    /// Try to raise a skill. `ok` false means the task was trivial.
    pub fn gain(&mut self, s: usize, ok: bool) {
        if !ok || self.pl.skills[s] >= 1000 {
            return;
        }
        let v = self.pl.skills[s] as f32 / 1000.0;
        let chance = 0.45 * (1.0 - v) + 0.04;
        if !self.rng.chance(chance) {
            return;
        }
        if self.pl.total_skill() >= SKILL_CAP {
            if !self.pl.cap_warned {
                self.pl.cap_warned = true;
                self.msg("Thou hast reached the total skill cap of 700.", C_WARN);
            }
            return;
        }
        self.pl.skills[s] += 1;
        self.sfx_me(sfx::S_GAIN);
        let val = self.pl.skills[s];
        self.msg(
            &format!(
                "Your skill in {} has increased by 0.1. It is now {}.{}.",
                SKILL_NAME[s],
                val / 10,
                val % 10
            ),
            C_GAIN,
        );
        let st = SKILL_STAT[s];
        let total = self.pl.str_ + self.pl.dex + self.pl.int_;
        if self.rng.chance(0.22) && total < STAT_CAP && *self.pl.stat_mut(st) < 100 {
            *self.pl.stat_mut(st) += 1;
            self.msg(
                &format!("Your {} has increased by 1.", STAT_NAME[st]),
                C_GAIN,
            );
            self.sync_stats();
        }
        if self.win == Win::Skills || self.win == Win::Paperdoll {
            self.ui_ver += 1;
        }
    }

    // ------------------------------------------------------------ equipment
    pub fn equip(&mut self, k: usize) {
        if k >= self.pl.pack.len() {
            return;
        }
        // a curse on what is worn holds its place (`curse.rs`)
        let d = self.pl.pack[k].def();
        let two_held = self
            .pl
            .weapon
            .as_ref()
            .map(|w| w.def().two)
            .unwrap_or(false);
        let (slot, slots): (&str, &[&str]) = match d.k {
            K::Weapon if d.two => ("weapon", &["weapon", "shield"]),
            K::Weapon => ("weapon", &["weapon"]),
            K::Shield if two_held => ("shield", &["shield", "weapon"]),
            K::Shield => ("shield", &["shield"]),
            K::Armor => ("armor", &["armor"]),
            _ => ("", &[]),
        };
        if self.curse_holds(slots) {
            return;
        }
        let it = self.pl.pack.remove(k);
        match it.def().k {
            K::Weapon => {
                if it.def().two {
                    if let Some(s) = self.pl.shield.take() {
                        self.pl.pack.push(s);
                    }
                }
                if let Some(w) = self.pl.weapon.replace(it) {
                    self.pl.pack.push(w);
                }
            }
            K::Shield => {
                if self
                    .pl
                    .weapon
                    .as_ref()
                    .map(|w| w.def().two)
                    .unwrap_or(false)
                {
                    let w = self.pl.weapon.take().unwrap();
                    self.pl.pack.push(w);
                }
                if let Some(s) = self.pl.shield.replace(it) {
                    self.pl.pack.push(s);
                }
            }
            K::Armor => {
                if let Some(a) = self.pl.armor.replace(it) {
                    self.pl.pack.push(a);
                }
            }
            _ => self.pl.pack.insert(k, it),
        }
        if !slot.is_empty() {
            self.curse_wakes(slot);
        }
        self.touch_ui();
    }
    pub fn unequip(&mut self, slot: &str) {
        let held = match slot {
            "weapon" | "shield" => slot,
            _ => "armor",
        };
        if self.curse_holds(&[held]) {
            return;
        }
        let it = match slot {
            "weapon" => self.pl.weapon.take(),
            "shield" => self.pl.shield.take(),
            _ => self.pl.armor.take(),
        };
        if let Some(i) = it {
            self.pl.pack.push(i);
        }
        self.touch_ui();
    }

    // ------------------------------------------------------------ update
    pub fn update(&mut self, dt: f32) {
        // a hit-stop: the world turns at a tenth of its pace for a moment
        let dt = if self.hitstop > 0.0 {
            self.hitstop -= dt;
            dt * 0.1
        } else {
            dt
        };
        self.shake = (self.shake - dt * 4.0).max(0.0);
        self.clock += dt;
        if !self.created {
            return;
        }
        // in the build studio the world stands still
        if self.studio.on {
            self.studio_tick(dt);
            return;
        }
        // (the console's timescale runs the clock and the world's slow
        // turning faster; the creatures about keep their own pace)
        let wdt = dt * self.dev.timescale * self.crow_pace();
        // (while the crow flies the body is left alone, and leaves alone)
        let body = self.crow.is_none();
        let before = self.time;
        // by day the hour itself turns slower, so the day is long; raids,
        // caravans and the like keep their pace (`night.rs`)
        self.time += wdt * self.day_pace();
        self.night_signs(before);
        self.map.tick(dt);
        self.world_tick(wdt);
        // (these go by the clock on the wall, not by the hour)
        self.feast_sky(dt);
        self.fair_tick(dt);
        self.sleep_tick(dt);
        if self.sleep.is_none()
            && !self.in_scene()
            && body
            && self.flights.iter().all(|f| f.id != self.ents[0].id)
        {
            self.player_input(dt);
        }
        if body {
            self.night_tick(dt);
            self.nemesis_tick(dt);
            self.curse_tick(dt);
            self.rot_tick(dt);
            self.peddler_tick();
            self.coven_tick(dt);
        }
        self.hearts_tick(dt);
        self.streets_tick(dt);
        self.doings_tick(dt);
        self.rounds_tick();
        self.thieves_tick(dt);
        if body {
            self.watch_tick(dt);
            self.pit_tick(dt);
            self.fury_tick(dt);
            self.mammoth_tick(dt);
            self.race_tick(dt);
        }
        self.revel_tick(dt);
        self.thrones_tick(dt);
        if body {
            self.moss_tick(dt);
            self.hunters_tick();
            self.vampire_tick(dt);
            self.sail_bounds();
            self.player_tick(dt);
            self.carriage_tick(dt);
            self.step_tick();
            self.quest_tick(dt);
            self.tales_tick(dt);
        }
        self.crow_tick(dt);
        let n = self.ents.len();
        // only the realm the player is in lives: the others, beyond the
        // moongates, wait as they were until the player comes through
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        // and in Velaquara, so full of people, only the streets about the
        // player: the rest wait where they stand until the player comes
        let reach = if here == R_VELA { VELA_AWAKE } else { i32::MAX };
        self.ents[0].turn = dt;
        // those out of sight, with no quarrel, have their time in tenths of
        // a second, by turns: nobody sees them, and they are most of the
        // world's folk
        let beat = |t: f32, id: u32| (t / FAR_BEAT + id as f32 * 0.618).floor();
        let (now, was) = (self.clock % 1000.0, self.clock % 1000.0 - dt);
        for i in 1..n {
            self.ents[i].turn = 0.0;
            if self.ents[i].dead {
                continue;
            }
            let (ex, ey) = self.ents[i].tile();
            if self.map.realm(ex, ey) != here {
                continue;
            }
            let away = (ex - px).abs().max((ey - py).abs());
            if away > reach && self.ents[i].combat.target == 0 {
                continue;
            }
            let e = &mut self.ents[i];
            e.owed += dt;
            if away > FAR
                && e.combat.target == 0
                && e.pet == 0
                && e.down_t <= 0.0
                && beat(now, e.id % 64) == beat(was, e.id % 64)
            {
                continue;
            }
            let dt = std::mem::take(&mut e.owed);
            e.turn = dt;
            // (a caravan keeps its own places on the road)
            if !self.convoys.is_empty() && self.convoy_of(self.ents[i].id).is_some() {
                continue;
            }
            // (and rebels at their barricade, until it comes to blows)
            if !self.posts.is_empty() && self.post_of(self.ents[i].id).is_some() {
                continue;
            }
            // (those in the race, and those who shout at them)
            if self.race.heat.is_some() && self.race.has(self.ents[i].id) {
                continue;
            }
            // (envoys stand by their flag; and she by her kettle)
            if self.throne_holds(self.ents[i].id) || self.moss.ents.contains(&self.ents[i].id) {
                continue;
            }
            // (beasts that go with the player stay by the body)
            if !body && (self.ents[i].pet > 0 || self.ents[i].tame() != 0) {
                continue;
            }
            // (whoever waits for the player waits: `teller.rs`)
            let waits = self.is_met(self.ents[i].id) || self.beside.ent == Some(self.ents[i].id);
            if waits && self.ents[i].path.is_empty() {
                continue;
            }
            // (nor does the money-changer leave his table)
            if !self.street.ents.is_empty() && self.in_street(self.ents[i].id)
                || !self.halls.ents.is_empty() && self.in_halls(self.ents[i].id)
            {
                continue;
            }
            let show = !self.shows.is_empty() || self.fair.is_some() || self.revel.on();
            if show && self.in_show(self.ents[i].id) {
                continue;
            }
            // (one on a journey may have far to go)
            self.map.pf_most = if self.ents[i].march != 0 {
                PF_MOST
            } else {
                FOLK_MOST
            };
            match self.ents[i].k {
                // (in a scene the wild holds its breath)
                EK::Mon(_) if self.in_scene() => {}
                EK::Mon(m) => {
                    self.mon_tick(i, m, dt);
                    self.hollow_leash(i);
                }
                EK::Npc(v) => self.npc_tick(i, v, dt),
                _ => {}
            }
        }
        self.map.pf_most = PF_MOST;
        self.door_tick(dt);
        self.flight_tick(dt);
        for i in 0..self.ents.len() {
            // (only those who had their turn)
            let dt = self.ents[i].turn;
            if dt <= 0.0 && i < n {
                continue;
            }
            // (one in the air has the height of their arc: `leap.rs`)
            if !self.flights.is_empty() && self.flight(self.ents[i].id).is_some() {
                continue;
            }
            let (tx, ty) = self.ents[i].tile();
            let ground = self.map.surface(tx, ty) + self.ents[i].fl as f32 * crate::render::STOREY;
            let e = &mut self.ents[i];
            // jumps of more than a flight of stairs are made at once
            if (ground - e.anim.vz).abs() > crate::render::STOREY + 0.2 {
                e.anim.vz = ground; // spawned or moved by a jump in position
            }
            e.anim.vz += (ground - e.anim.vz) * (dt * 9.0).min(1.0);
            e.anim.atk = (e.anim.atk - dt * 3.0).max(0.0);
            e.anim.kick = (e.anim.kick - dt * 2.6).max(0.0);
            e.down_t = (e.down_t - dt).max(0.0);
            e.anim.ready = (e.anim.ready - dt * 2.5).max(0.0);
            // turn through the in-between directions, as Pagan's figures do
            e.anim.turn_t += dt;
            if e.anim.vdir != e.dir8 && e.anim.turn_t > 0.045 {
                e.anim.turn_t = 0.0;
                let diff = (e.dir8 as i32 - e.anim.vdir as i32).rem_euclid(8);
                e.anim.vdir =
                    ((e.anim.vdir as i32 + if diff <= 4 { 1 } else { -1 }).rem_euclid(8)) as u8;
            }
            e.anim.hurt = (e.anim.hurt - dt * 3.0).max(0.0);
            if e.say.t > 0.0 {
                e.say.t -= dt;
            }
        }
        self.fx_tick(dt);
        self.twister_tick(dt);
        self.quake_tick(dt);
        self.worm_tick(dt);
        self.hill_tick(dt);
        self.tomb_tick();
        self.carry_tick();
        self.blast_tick(dt);
        self.blaze_tick(dt);
        self.storm_tick(dt);
        self.rebuild_tick(dt);
        self.growth_tick(dt);
        self.blows_tick(dt);
        for f in self.floats.iter_mut() {
            f.t += dt;
        }
        self.floats.retain(|f| f.t < 1.2);
        for d in self.decals.iter_mut() {
            d.t += dt;
        }
        self.decals.retain(|d| d.t < 90.0);
        let before = self.corpses.len();
        for c in self.corpses.iter_mut() {
            c.t -= dt;
            c.age += dt;
            if !c.player && c.items.is_empty() && c.gold == 0 && c.t > 8.0 {
                c.t = 8.0;
            }
        }
        self.corpses.retain(|c| c.t > 0.0);
        if before != self.corpses.len() {
            let corpses = &self.corpses;
            self.locks.retain(|l| corpses.iter().any(|c| c.id == l.0));
            if let Win::Loot(id) = self.win {
                if !self.corpses.iter().any(|c| c.id == id) {
                    self.win = Win::None;
                    self.touch_ui();
                }
            }
        }
        // a conversation ends when the player walks out of earshot (or the
        // one spoken to is gone), so its replies are never pressed in vain
        if let Win::Ctx(id) = self.win {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            let near = self
                .find(id)
                .is_some_and(|i| self.ents[i].dist(px, py) < TALK_REACH);
            if !near {
                self.win = Win::None;
                self.touch_ui();
            }
        }
        self.ents.retain(|e| !e.dead || e.k == EK::Player);
        for si in 0..self.spawners.len() {
            self.spawners[si].t -= dt;
            if self.spawners[si].t <= 0.0 {
                let site = self.spawners[si].site;
                self.spawners[si].t = if self.spawners[si].den {
                    60.0 + self.rng.f() * 60.0
                } else {
                    (25.0 + self.rng.f() * 20.0) * self.sim.pace(site)
                };
                // a felled walking tree is long in being replaced
                if matches!(
                    MONS[self.spawners[si].mon].id,
                    treefolk::TREE | witches::HUT
                ) {
                    self.spawners[si].t *= 12.0;
                }
                let alive = self.ents.iter().filter(|e| e.spawner == si as i32).count();
                if alive < self.spawn_cap(si) {
                    self.spawn(si);
                }
            }
        }
        // the camera keeps the player in the middle, as in Ultima: on them
        // exactly while they walk (a camera trailing behind a walker leaves
        // them shivering against the pixels of the ground), easing over only
        // a longer way (a ledge climbed, a step through a door)
        let (tx, ty) = self.cam_target();
        let (ex, ey) = (tx - self.camx, ty - self.camy);
        if self.in_scene() {
            self.scene_cam_go(dt);
        } else if self.crow.is_some() {
            self.crow_cam_go(dt);
        } else if ex.abs().max(ey.abs()) < 48.0 {
            self.camx = tx;
            self.camy = ty;
        } else {
            let k = (dt * 12.0).min(1.0);
            self.camx += ex * k;
            self.camy += ey * k;
        }
    }

    /// Move entity `i` along its path for `dt` seconds. Reaching a tile with
    /// time to spare, it goes on to the next in the same frame, so a walk
    /// keeps an even pace through the tiles rather than catching at each.
    fn move_ent(&mut self, i: usize, speed: f32, dt: f32) -> bool {
        let mut left = dt;
        let mut moved = false;
        for _ in 0..3 {
            match self.move_seg(i, speed, left) {
                None => break,
                Some(rest) => {
                    moved = true;
                    if rest <= 1e-5 || self.ents[i].path.is_empty() {
                        break;
                    }
                    left = rest;
                }
            }
        }
        moved
    }

    /// One stretch of `move_ent`: None if it could not move; else the time
    /// left over on reaching the next tile (0 short of it).
    fn move_seg(&mut self, i: usize, speed: f32, dt: f32) -> Option<f32> {
        if i == 0 {
            self.cut_corners();
        }
        // a horse's stride covers more ground than a man's
        let stride = if self.is_tusker(i) || (i == 0 && self.pl.riding && self.on_elephant()) {
            // an elephant's stride is long, and slow
            0.55
        } else if self.is_horse(i) || (i == 0 && self.pl.riding) {
            0.42
        } else {
            1.0
        };
        let Some(&(tx, ty)) = self.ents[i].path.first() else {
            return None;
        };
        // the player does not walk into a creature: chasing, they have come
        // to it and strike from beside it; going somewhere, they wait for it
        // to move (the beasts of the streets give way, so they don't count)
        if i == 0 && !self.pl.ghost && self.ents[0].tile() != (tx, ty) {
            let at = (self.ents[0].x - self.ents[0].x.round()).abs() < 0.02
                && (self.ents[0].y - self.ents[0].y.round()).abs() < 0.02;
            let fl = self.ents[0].fl;
            let blocked = at
                && self.ents.iter().skip(1).any(|e| {
                    !e.dead
                        && e.fl == fl
                        && e.tile() == (tx, ty)
                        && matches!(e.k, EK::Mon(m) if !MONS[m].domestic && !MONS[m].flies)
                        && e.pet == 0
                        && e.tame() == 0
                });
            if blocked && self.pl.chase {
                self.ents[0].path.clear();
                return None;
            }
            // going somewhere: wait a moment, then go round it; hemmed in
            // with no way round, shove past after a couple of seconds
            if blocked && self.pl.wait_t < 2.0 {
                let before = self.pl.wait_t;
                self.pl.wait_t += dt;
                if before < 0.5 && self.pl.wait_t >= 0.5 {
                    self.go_round(tx, ty);
                }
                return None;
            }
            if !blocked {
                self.pl.wait_t = 0.0;
            }
        }
        // townsfolk keep out of one another's way: they go round someone
        // standing still, wait for someone walking (the elder of two making
        // for one tile goes first), stop short of a place already taken, and
        // push past after a moment so no one stands for good in a doorway
        if i != 0 && matches!(self.ents[i].k, EK::Npc(_)) && self.ents[i].tile() != (tx, ty) {
            let (me, fl) = (self.ents[i].id, self.ents[i].fl);
            let blocker = self.ents.iter().find(|e| {
                e.id != me
                    && !e.dead
                    && e.fl == fl
                    && matches!(e.k, EK::Npc(_))
                    && (e.tile() == (tx, ty)
                        || (e.path.first() == Some(&(tx, ty))
                            && (e.id < me
                                || (e.x - e.x.round()).abs() > 0.02
                                || (e.y - e.y.round()).abs() > 0.02)))
            });
            match blocker.map(|e| e.path.is_empty()) {
                None => self.ents[i].wait_t = 0.0,
                Some(_) if self.ents[i].path.len() == 1 => {
                    self.ents[i].path.clear();
                    self.ents[i].wait_t = 0.0;
                    return None;
                }
                Some(still) if self.ents[i].wait_t < 1.5 => {
                    if still && self.ents[i].wait_t == 0.0 {
                        let goal = *self.ents[i].path.last().unwrap_or(&(tx, ty));
                        if let Some(way) = self.plan_around(i, goal, 0) {
                            if way.first() != Some(&(tx, ty)) {
                                self.ents[i].path = way;
                            }
                        }
                    }
                    self.ents[i].wait_t += dt;
                    return None;
                }
                Some(_) => {}
            }
        }
        // townsfolk go round the player, not through them
        if i != 0
            && matches!(self.ents[i].k, EK::Npc(_))
            && !self.pl.ghost
            && self.ents[i].fl == self.ents[0].fl
            && self.ents[i].tile() != (tx, ty)
            && (self.ents[0].tile() == (tx, ty) || self.ents[0].path.first() == Some(&(tx, ty)))
        {
            self.ents[i].path.clear();
            return None;
        }
        // nor does a creature: a path planned a moment ago may now run into
        // the player, a townsperson or another beast; it stops and thinks again
        if i != 0
            && matches!(self.ents[i].k, EK::Mon(_))
            && self.ents[i].tame() == 0
            && self.ents[i].tile() != (tx, ty)
            && self.occupied_now(tx, ty, i)
        {
            self.ents[i].path.clear();
            return None;
        }
        // a shut door: people open it, beasts are stopped by it
        if self.ents[i].fl == 0 && self.map.door_shut(tx, ty) && self.ents[i].tile() != (tx, ty) {
            if self.walker(i).doors {
                self.map.open_door(tx, ty);
                self.sfx(sfx::S_DOOR, tx as f32, ty as f32);
            } else {
                self.ents[i].path.clear();
                return None;
            }
        }
        // pushing through the trees of a wood, into them or out of them
        // (a bird on the wing flies over)
        let wood = self.ents[i].fl == 0 && self.ents[i].anim.air <= 0.0 && {
            let (cx, cy) = self.ents[i].tile();
            self.map.in_wood(tx, ty) || self.map.in_wood(cx, cy)
        };
        let e = &mut self.ents[i];
        let dx = tx as f32 - e.x;
        let dy = ty as f32 - e.y;
        let d = (dx * dx + dy * dy).sqrt();
        let speed = speed
            * PACE
            * if wood { crate::world::WOOD_PACE } else { 1.0 }
            * if i == 0 { self.dev.speed } else { 1.0 }
            * if i == 0 && self.pl.tonic(alchemy::SWIFT) {
                1.12
            } else {
                1.0
            };
        let step = speed * dt;
        let sdx = dx - dy;
        if sdx.abs() > 0.01 {
            e.anim.face = sdx.signum();
        }
        let sdy = dx + dy;
        if sdy.abs() > 0.01 {
            e.anim.back = sdy < 0.0;
        }
        if d > 0.01 {
            e.dir8 = dir8_of(dx, dy);
        }
        // the legs swing at the rate the ground goes by, so a foot set down
        // stays planted through the step rather than skating
        e.anim.walk += dt * speed * 3.4 * stride;
        if d <= step {
            e.x = tx as f32;
            e.y = ty as f32;
            e.path.remove(0);
            let rest = if speed > 0.0 { (step - d) / speed } else { 0.0 };
            self.on_arrive(i, tx, ty);
            if i == 0 {
                self.hidden_step();
            }
            Some(rest)
        } else {
            e.x += dx / d * step;
            e.y += dy / d * step;
            Some(0.0)
        }
    }

    /// The player's way across open ground goes straight, not tile by tile:
    /// a path on the grid zigzags (a diagonal step, a straight one, a
    /// diagonal) whenever the goal is not along one of the eight ways, and
    /// the figure wobbles across the screen as it follows. While the next
    /// few tiles are plain level ground with nothing in between, it heads
    /// for the furthest of them directly. Never past stairs, a door, a
    /// ramp or a change of level, nor while hidden (each tile is a chance
    /// to be seen).
    fn cut_corners(&mut self) {
        let p = &self.ents[0];
        // (steering lays the way a tile ahead at a time: nothing to cut)
        if p.fl != 0
            || p.path.len() < 2
            || self.pl.hidden
            || self.pl.climb.is_some()
            || self.steering
            || self.keys != 0
        {
            return;
        }
        let (px, py) = (p.x, p.y);
        let (sx, sy) = p.tile();
        let lv = self.map.level(sx, sy);
        // where others stand close by (not to be walked through)
        let taken: Vec<(i32, i32)> = self
            .ents
            .iter()
            .skip(1)
            .filter(|e| {
                !e.dead
                    && e.fl == 0
                    && (e.x - px).abs().max((e.y - py).abs()) < 7.0
                    && !matches!(e.k, EK::Mon(m) if MONS[m].domestic || MONS[m].flies)
            })
            .flat_map(|e| [e.tile(), e.path.first().copied().unwrap_or(e.tile())])
            .collect();
        let plain = |g: &Game, x: i32, y: i32| {
            inb(x, y)
                && g.map.passable(x, y)
                && g.map.level(x, y) == lv
                && !g.map.ramp[idx(x, y)]
                && !matches!(g.map.obj(x, y), O_DOOR | O_STAIRS)
                && !taken.contains(&(x, y))
        };
        // the straight line from here to (bx, by), with a little width: on
        // plain ground all along, and through no wall (a house's thin walls
        // stand between two tiles, both of them plain)
        let clear = |g: &Game, bx: i32, by: i32| {
            let (dx, dy) = (bx as f32 - px, by as f32 - py);
            let len = (dx * dx + dy * dy).sqrt();
            if len < 0.01 {
                return true;
            }
            let (nx, ny) = (-dy / len * 0.3, dx / len * 0.3);
            let n = (len / 0.2).ceil() as i32;
            [(0.0, 0.0), (nx, ny), (-nx, -ny)].iter().all(|&(ox, oy)| {
                let mut prev = (sx, sy);
                (0..=n).all(|k| {
                    let t = k as f32 / n as f32;
                    let x = (px + dx * t + ox).round() as i32;
                    let y = (py + dy * t + oy).round() as i32;
                    if !plain(g, x, y) {
                        return false;
                    }
                    let (ex, ey) = (x - prev.0, y - prev.1);
                    if (ex, ey) != (0, 0)
                        && (ex.abs() > 1
                            || ey.abs() > 1
                            || !g.map.edges_clear(prev.0, prev.1, ex, ey, 0))
                    {
                        return false;
                    }
                    prev = (x, y);
                    true
                })
            })
        };
        // how many of the next tiles may be passed by
        let path = &self.ents[0].path;
        let mut skip = 0;
        for k in 1..path.len().min(5) {
            let (ax, ay) = path[k - 1];
            let (bx, by) = path[k];
            if !plain(self, ax, ay) || !plain(self, bx, by) || !clear(self, bx, by) {
                break;
            }
            skip = k;
        }
        if skip > 0 {
            self.ents[0].path.drain(..skip);
        }
    }

    /// A creature stands on (bx, by), the next tile of the player's way:
    /// step aside onto a clear neighbouring tile and find the way on from
    /// there.
    fn go_round(&mut self, bx: i32, by: i32) {
        let Some(&goal) = self.ents[0].path.last() else {
            return;
        };
        let _ = (bx, by);
        if let Some(way) = self.plan_around(0, goal, 0) {
            self.ents[0].path = way;
        }
    }

    /// A way for entity `i` to `goal` (within `range`) that keeps off the
    /// tiles where others stand close by: creatures, townsfolk, the player.
    pub(crate) fn plan_around(
        &mut self,
        i: usize,
        goal: (i32, i32),
        range: i32,
    ) -> Option<Vec<(i32, i32)>> {
        let (x, y) = self.ents[i].tile();
        let w = self.walker(i);
        let fl = self.ents[i].fl;
        let me = self.ents[i].id;
        let near: Vec<(i32, i32)> = self
            .ents
            .iter()
            .filter(|e| {
                e.id != me
                    && !e.dead
                    && e.fl == fl
                    && !matches!(e.k, EK::Mon(m) if MONS[m].domestic || MONS[m].flies)
                    && !(e.k == EK::Player && self.pl.ghost)
                    && (e.x - x as f32).abs().max((e.y - y as f32).abs()) < 8.0
            })
            .map(|e| e.tile())
            .filter(|&t| (t.0 - goal.0).abs().max((t.1 - goal.1).abs()) > range)
            .collect();
        self.map.avoid = near;
        let way = self.map.find_path_as(x, y, goal.0, goal.1, range, w);
        self.map.avoid.clear();
        way
    }

    /// convert a screen-space direction into a tile step
    pub fn screen_dir_to_tile(sx: f32, sy: f32) -> (i32, i32) {
        // inverse iso: tile dx = sx/64 + sy/32 ; dy = sy/32 - sx/64
        let tx = sx / 64.0 + sy / 32.0;
        let ty = sy / 32.0 - sx / 64.0;
        let ang = ty.atan2(tx);
        let oct = ((ang / (std::f32::consts::PI / 4.0)).round() as i32).rem_euclid(8);
        [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ][oct as usize]
    }

    fn player_input(&mut self, dt: f32) {
        // held pointer becomes steering after a moment
        if self.ptr_down {
            self.ptr_t += dt;
            let moved =
                ((self.ptr_x - self.ptr_x0).powi(2) + (self.ptr_y - self.ptr_y0).powi(2)).sqrt();
            if !self.steering
                && (self.ptr_t > 0.28 || moved > 24.0)
                && self.pl.targeting < 0
                && self.pl.tool_target.is_none()
            {
                self.steering = true;
            }
        }
        // at the controls of a carriage: the same pointer and keys steer it
        // (`carriage.rs`)
        if self.pl.driving.is_some() {
            let (px, py) = self.scr_h(self.ents[0].x, self.ents[0].y, self.ents[0].anim.vz);
            let (dx, dy) = (self.ptr_x - px, self.ptr_y - (py - 20.0 * self.zoom));
            if self.steering && dx * dx + dy * dy > 200.0 {
                // the phone's way: drag where to go
                self.drive_input(Some((dx, dy)), (dx * dx + dy * dy).sqrt());
            } else if self.keys != 0 {
                // the keys' way: Up steam, Down brake and back, Left and
                // Right the wheel, as from the driver's seat
                let k = self.keys;
                let gas = (k & 1 != 0) as i32 as f32 - (k & 4 != 0) as i32 as f32;
                let turn = (k & 2 != 0) as i32 as f32 - (k & 8 != 0) as i32 as f32;
                self.drive_keys(gas, turn);
            } else {
                self.drive_input(None, 0.0);
            }
            return;
        }
        if self.ents[0].down_t > 0.0 || self.pl.blocking {
            return;
        }
        let mut dir: Option<(f32, f32)> = None;
        if self.steering {
            let (px, py) = self.scr_h(self.ents[0].x, self.ents[0].y, self.ents[0].anim.vz);
            let (dx, dy) = (self.ptr_x - px, self.ptr_y - (py - 20.0 * self.zoom));
            if dx * dx + dy * dy > 200.0 {
                dir = Some((dx, dy));
            }
        } else if self.keys != 0 {
            let k = self.keys;
            let mut sx = 0.0;
            let mut sy = 0.0;
            if k & 1 != 0 {
                sy -= 1.0;
            }
            if k & 2 != 0 {
                sx += 1.0;
            }
            if k & 4 != 0 {
                sy += 1.0;
            }
            if k & 8 != 0 {
                sx -= 1.0;
            }
            if sx != 0.0 || sy != 0.0 {
                dir = Some((sx * 2.0, sy));
            }
        }
        if let Some((sx, sy)) = dir {
            self.cancel_activity();
            // (a climb is one step, finished before the next is laid)
            if self.ents[0].path.len() <= 1 && self.pl.climb.is_none() {
                let (dx, dy) = Self::screen_dir_to_tile(sx, sy);
                let (tx, ty) = if let Some(&p) = self.ents[0].path.first() {
                    p
                } else {
                    self.ents[0].tile()
                };
                let cands = [(dx, dy), rot(dx, dy, 1), rot(dx, dy, -1)];
                let w = self.walker(0);
                let mut stepped = false;
                for (cx, cy) in cands {
                    if self.map.can_step_as(tx, ty, cx, cy, w)
                        && !self.map.is_climb(tx, ty, tx + cx, ty + cy)
                    {
                        let p = self.pm();
                        if p.path.len() <= 1 {
                            p.path.push((tx + cx, ty + cy));
                        }
                        stepped = true;
                        break;
                    }
                }
                // nothing to walk onto that way: a ledge or the rock of a
                // range, to climb, straight at it and from a standstill
                if !stepped && self.ents[0].path.is_empty() && self.pl.climb.is_none() {
                    self.try_climb(dx, dy);
                }
            }
        }
    }

    pub fn cancel_activity(&mut self) {
        if matches!(self.pl.action, Action::Gather { .. }) {
            self.pl.action = Action::None;
            self.hud_ver += 1;
        }
        self.pl.pending = Pending::None;
        self.pl.chase = false;
        self.pl.held.clear();
        self.dest = None;
    }

    fn player_tick(&mut self, dt: f32) {
        self.pl.kick_cd = (self.pl.kick_cd - dt).max(0.0);
        self.pl.jump_cd = (self.pl.jump_cd - dt).max(0.0);
        self.pl.climb_told = (self.pl.climb_told - dt).max(0.0);
        self.pl.parley_t = (self.pl.parley_t - dt).max(0.0);
        self.pl.tips_t = (self.pl.tips_t - dt).max(0.0);
        self.pl.steady_t = (self.pl.steady_t - dt).max(0.0);
        if self.pl.ghost {
            self.pl.hidden = false;
        }
        if self.ents[0].down_t > 0.0 || self.pl.blocking {
            // finish the step in progress, then stand still: the rest of
            // the way is held, and taken up again on getting back up
            let p = &mut self.ents[0].path;
            if p.len() > 1 {
                self.pl.held = p.split_off(1);
            }
        } else if !self.pl.held.is_empty() {
            if self.pl.chase || self.ents[0].combat.target != 0 {
                self.pl.held.clear();
            } else if self.ents[0].path.is_empty() {
                self.ents[0].path = std::mem::take(&mut self.pl.held);
            }
            // (else the step in progress is still being finished)
        }
        // run when heading somewhere far, or steering with the pointer far away
        let far_steer = self.steering && {
            let (px, py) = self.scr_h(self.ents[0].x, self.ents[0].y, self.ents[0].anim.vz);
            ((self.ptr_x - px).powi(2) + (self.ptr_y - py).powi(2)).sqrt() > 140.0
        };
        // (by the way left to go, not the tiles: a way cut straight across
        // open ground has fewer of them)
        let far_goal = self.ents[0]
            .path
            .last()
            .is_some_and(|&(gx, gy)| self.ents[0].dist(gx as f32, gy as f32) > 5.0);
        let run = !self.pl.ghost
            && !self.pl.blocking
            && self.pl.climb.is_none()
            && (far_steer || far_goal);
        self.ents[0].running = run;
        let ride = if self.pl.riding && self.on_mammoth() {
            mammoth::RIDE * self.race_pace()
        } else if self.pl.riding && self.on_elephant() {
            mahout::ELEPHANT_RIDE
        } else if self.pl.riding {
            RIDE_SPEED
        } else if self.pl.climb.is_some() {
            // a slow scramble, hand over hand
            CLIMB_SPEED
        } else {
            1.0
        };
        // the pace gathers and falls away rather than jumping: setting off,
        // breaking into a run, slowing back to a walk
        let want = ride * PLAYER_SPEED * if run { RUN_SPEED } else { 1.0 };
        if self.ents[0].path.is_empty() {
            // (a moment's pause between two steps of steering keeps the pace)
            if self.pl.still_t > 0.15 {
                self.pl.gait = 0.0;
            }
        } else {
            let g = self.pl.gait.max(want * GAIT_START);
            let tau = if want > g { GAIT_UP } else { GAIT_DOWN };
            self.pl.gait = g + (want - g) * (1.0 - (-dt / tau).exp());
        }
        // and coming to the end of a walk, the player slows into the last
        // step rather than stopping dead (not while steering or on the keys,
        // where the way is laid a tile ahead at a time)
        let ease = if self.steering || self.keys != 0 || self.pl.climb.is_some() {
            1.0
        } else {
            let p = &self.ents[0];
            let (mut ax, mut ay, mut left) = (p.x, p.y, 0.0f32);
            for &(x, y) in p.path.iter().take(3) {
                let (bx, by) = (x as f32, y as f32);
                left += ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
                (ax, ay) = (bx, by);
            }
            if p.path.len() > 3 {
                1.0
            } else {
                (EASE_MIN + (1.0 - EASE_MIN) * left / EASE_OUT).clamp(EASE_MIN, 1.0)
            }
        };
        let moving = self.move_ent(0, self.pl.gait * ease, dt);
        if moving {
            self.pl.still_t = 0.0;
        } else {
            self.pl.still_t += dt;
        }
        if self.ents[0].path.is_empty() {
            self.dest = None;
        }
        // a climb is over once its one step is: on the tile it made for, or
        // with the way to it given up; the rest of the way is walked
        if let Some((_, to, _)) = self.pl.climb {
            if self.ents[0].path.first() != Some(&to) {
                // (given up short of it, it is simply over)
                self.end_climb();
            }
        }
        let ghost = self.pl.ghost;
        // regeneration
        if !ghost {
            // the deep Shadow wearies: wounds and mana come back slowly
            let weary = if self.in_shadow { 0.6 } else { 1.0 };
            // a shrine's blessing closes wounds twice as fast
            let blessed = if self.blessed() { 2.0 } else { 1.0 };
            // and within the walls of a town one mends in peace
            let peace = !self.pl.war && {
                let (x, y) = self.ents[0].tile();
                self.map.homely(x, y)
            };
            let peace = if peace { 3.0 } else { 1.0 };
            self.pl.hp_t += dt * weary * blessed * peace;
            if self.pl.hp_t > 5.0 {
                self.pl.hp_t = 0.0;
                // (the Grave Rot keeps wounds open: `rot.rs`)
                let rot = self.pl.rot > 0.0;
                let p = self.pm();
                if p.hp < p.mhp && !rot {
                    p.hp += 1;
                }
                self.hud_ver += 1;
            }
            let med = self.pl.sk(MEDITATION);
            let still = self.pl.still_t > 1.0 && !self.pl.war;
            let rate = (3.2 - med / 40.0) / if still { 2.0 } else { 1.0 };
            self.pl.mana_t += dt * weary;
            if self.pl.mana_t > rate {
                self.pl.mana_t = 0.0;
                let p = self.pm();
                if p.mana < p.mmana {
                    p.mana += 1;
                    self.hud_ver += 1;
                }
            }
            if still && self.ents[0].mana < self.ents[0].mmana {
                self.pl.med_t += dt;
                if self.pl.med_t > 4.0 {
                    self.pl.med_t = 0.0;
                    self.gain(MEDITATION, true);
                }
            }
        }
        self.pl.potion_cd = (self.pl.potion_cd - dt).max(0.0);
        self.pl.nightsight = (self.pl.nightsight - dt).max(0.0);
        self.tonics_tick(dt);
        self.lamp_tick(dt);
        self.fleece_tick(dt);
        self.poison_tick(dt);
        self.serpent_tick(dt);
        self.fire_tick(dt);
        self.restock_tick();

        // arrival at pending interaction
        if self.ents[0].path.is_empty() && self.pl.pending != Pending::None {
            let pend = self.pl.pending;
            self.pl.pending = Pending::None;
            self.arrive(pend);
        }

        // actions
        match self.pl.action {
            Action::Gather { skill, x, y, t } => {
                // the axe and the pick go on striking, about twice a second
                if skill != FISHING && (t / 0.6).ceil() != ((t - dt) / 0.6).ceil() && t > dt {
                    self.sfx(Self::gather_sound(skill), x as f32, y as f32);
                }
                let t = t - dt;
                if t <= 0.0 {
                    self.pl.action = Action::None;
                    self.do_gather(skill, x, y);
                } else {
                    self.pl.action = Action::Gather { skill, x, y, t };
                }
            }
            Action::Tame { id, t } => self.tame_tick(id, t, dt),
            Action::Pick { id, t } => self.pick_tick(id, t, dt),
            Action::Play { t } => self.play_tick(t, dt),
            Action::Bandage { t } => {
                let t = t - dt;
                if t <= 0.0 {
                    self.pl.action = Action::None;
                    self.finish_bandage();
                } else {
                    self.pl.action = Action::Bandage { t };
                }
            }
            Action::Cast { sp, tgt, t } => {
                let t = t - dt;
                if t <= 0.0 {
                    self.pl.action = Action::None;
                    self.finish_cast(sp, tgt);
                } else {
                    self.pl.action = Action::Cast { sp, tgt, t };
                }
            }
            Action::None => {}
        }

        // melee
        let p = &mut self.ents[0];
        p.combat.swing = (p.combat.swing - dt).max(0.0);
        if ghost || !self.pl.war {
            return;
        }
        let tid = self.ents[0].combat.target;
        let Some(ti) = self.find(tid) else {
            if tid != 0 {
                self.ents[0].combat.target = 0;
                self.hud_ver += 1;
            }
            return;
        };
        let (tx, ty) = (self.ents[ti].x, self.ents[ti].y);
        let d = self.ents[0].dist(tx, ty);
        if d > 22.0 {
            self.ents[0].combat.target = 0;
            self.hud_ver += 1;
            return;
        }
        // a giant in the sea is struck from the shore; a bow reaches far
        let giant = matches!(self.ents[ti].k, EK::Mon(m) if MONS[m].id == "cthulhu");
        let reach = if self.pl.weapon_def().skill == ARCHERY {
            BOW_REACH
        } else if giant {
            deep::REACH
        } else {
            1.5
        };
        if d <= reach {
            let sdx = (tx - ty) - (self.ents[0].x - self.ents[0].y);
            if sdx.abs() > 0.05 {
                self.ents[0].anim.face = sdx.signum();
            }
            let sdy = (tx + ty) - (self.ents[0].x + self.ents[0].y);
            if sdy.abs() > 0.05 {
                self.ents[0].anim.back = sdy < 0.0;
            }
            let (ddx, ddy) = (tx - self.ents[0].x, ty - self.ents[0].y);
            self.ents[0].dir8 = dir8_of(ddx, ddy);
            if self.ents[0].combat.swing <= 0.0
                && !matches!(self.pl.action, Action::Cast { .. })
                && !self.pl.blocking
                && self.ents[0].down_t <= 0.0
            {
                self.player_swing(ti);
            }
        } else if self.pl.chase && !self.pl.blocking && self.ents[0].down_t <= 0.0 {
            self.pl.repath_t -= dt;
            if self.pl.repath_t <= 0.0 || self.ents[0].path.is_empty() {
                self.pl.repath_t = 0.4;
                let (sx, sy) = self.ents[0]
                    .path
                    .first()
                    .copied()
                    .unwrap_or(self.ents[0].tile());
                let (mut gx, mut gy) = (tx.round() as i32, ty.round() as i32);
                if giant {
                    if let Some(s) = self.shore_by(gx, gy) {
                        (gx, gy) = s;
                    }
                }
                let w = self.walker(0);
                if let Some(mut path) = self.map.find_path_as(sx, sy, gx, gy, 1, w) {
                    if let Some(&f) = self.ents[0].path.first() {
                        path.insert(0, f);
                    }
                    self.ents[0].path = path;
                } else {
                    self.pl.chase = false;
                    self.ents[0].combat.target = 0;
                    self.msg("Thou canst not reach that.", C_WARN);
                }
            }
        }
    }

    fn player_swing(&mut self, ti: usize) {
        if self.hen_cannot() {
            return;
        }
        let wd = self.pl.weapon_def();
        let wskill = wd.skill;
        let bow = wskill == ARCHERY;
        if bow {
            if !self.pl.take(item_idx("arrow"), 1) {
                self.msg(
                    "Thou hast no arrows. A smith or a provisioner sells them.",
                    C_WARN,
                );
                self.ents[0].combat.swing = 1.5;
                self.ents[0].combat.target = 0;
                self.touch_ui();
                return;
            }
            self.sfx_me(sfx::S_BOW);
        }
        let mut delay = wd.speed * 140.0 / (self.pl.dex as f32 + 100.0);
        // (`fury.rs`)
        if self.furious() {
            delay /= 1.5;
        }
        if self.pl.tonic(alchemy::SWIFT) {
            delay /= 1.3;
        }
        self.ents[0].combat.swing = delay;
        self.ents[0].anim.atk = 1.0;
        if !bow {
            self.sfx_me(sfx::S_SWING);
        }
        let mon = self.ents[ti].mon().unwrap_or(&MONS[0]);
        let atk = self.pl.sk(wskill);
        let def = mon.skill as f32;
        self.gain(wskill, atk < def + 40.0);
        self.ents[ti].combat.provoked = true;
        if self.ents[ti].combat.target == 0 {
            self.ents[ti].combat.target = self.ents[0].id;
        }
        // the d20 against its Armour Class (`game/dice.rs`)
        let roll = self.player_attack_roll(ti, wskill);
        if !roll.success() {
            if bow {
                let (x, y) = (self.ents[ti].x, self.ents[ti].y);
                self.float(x, y, "miss", 0xc0c0c0ff);
                self.loose(ti, 0);
            } else {
                // (the miss is seen when the blade goes by)
                let (from, to) = (self.ents[0].id, self.ents[ti].id);
                self.blows.push(Blow {
                    t: IMPACT,
                    from,
                    to,
                    dmg: None,
                    crit: false,
                });
            }
            return;
        }
        let mon = self.ents[ti].mon().unwrap_or(&MONS[0]);
        self.gain(TACTICS, true);
        let w = self.pl.weapon.as_ref();
        let exc = w.map(|w| w.exc).unwrap_or(false);
        let mut dmg = self.rng.range(wd.dmg.0, wd.dmg.1) as f32;
        // a critical rolls the damage dice twice
        if roll.crit() {
            dmg += self.rng.range(wd.dmg.0, wd.dmg.1) as f32;
        }
        // a magic weapon's virtue in every blow (`game/magic.rs`)
        dmg += magic::magic_dmg(self.pl.weapon.as_ref().map_or(0, |w| w.magic)) as f32;
        dmg *= 0.5 + self.pl.sk(TACTICS) / 100.0;
        dmg *= 1.0 + self.pl.str_ as f32 / 200.0;
        if self.pl.tonic(alchemy::STRONG) {
            dmg *= 1.25;
        }
        if exc {
            dmg *= 1.2;
        }
        if self.furious() && !bow {
            dmg *= 1.35;
        }
        dmg *= 100.0 / (100.0 + mon.ar as f32 * 1.5);
        let dmg = dmg.round().max(1.0) as i32;
        if bow {
            self.loose(ti, dmg);
        } else {
            // it lands when the blade does
            let (from, to) = (self.ents[0].id, self.ents[ti].id);
            self.blows.push(Blow {
                t: IMPACT,
                from,
                to,
                dmg: Some(dmg),
                crit: roll.crit(),
            });
        }
    }

    /// Each frame: the blows whose blades have come down land (on whoever
    /// is still there to take them, and within reach of the swing).
    fn blows_tick(&mut self, dt: f32) {
        if self.blows.is_empty() {
            return;
        }
        for b in self.blows.iter_mut() {
            b.t -= dt;
        }
        let due: Vec<Blow> = self.blows.iter().copied().filter(|b| b.t <= 0.0).collect();
        self.blows.retain(|b| b.t > 0.0);
        for b in due {
            let (Some(fi), Some(ti)) = (self.find(b.from), self.find(b.to)) else {
                continue;
            };
            if self.ents[fi].dead || self.ents[ti].dead || self.ents[fi].down_t > 0.0 {
                continue;
            }
            // stepped out of reach while the blade came down: a miss
            let reach = if fi == 0 { 2.2 } else { 2.0 };
            let (tx, ty) = (self.ents[ti].x, self.ents[ti].y);
            let away = self.ents[fi].dist(tx, ty) > reach && !self.giant_reach(fi, ti);
            let dmg = if away { None } else { b.dmg };
            if fi == 0 {
                match dmg {
                    Some(dmg) => {
                        if b.crit {
                            // a critical is felt, and seen
                            self.hitstop = self.hitstop.max(0.06);
                            let (x, y) = (self.ents[ti].x, self.ents[ti].y);
                            self.float(x, y - 0.4, "critical!", 0xff9030ff);
                        }
                        self.damage(ti, dmg, true);
                        // a vampire drinks of its own blows (`vampire.rs`)
                        self.vampire_feeds(dmg);
                        self.blade_strike(ti);
                    }
                    None => self.float(tx, ty, "miss", 0xc0c0c0ff),
                }
            } else if ti == 0 {
                if b.crit && dmg.is_some() {
                    self.hitstop = self.hitstop.max(0.05);
                }
                self.mon_blow_lands(fi, dmg);
            }
        }
    }

    /// Reach for a blow between these two that is not the usual arm's
    /// length (the giant in the sea, struck from the shore).
    fn giant_reach(&self, a: usize, b: usize) -> bool {
        [a, b]
            .iter()
            .any(|&i| matches!(self.ents[i].k, EK::Mon(m) if MONS[m].id == "cthulhu"))
    }

    /// An arrow from the player's bow at `ti`, striking for `dmg` when it
    /// gets there (a miss flies by for none).
    fn loose(&mut self, ti: usize, dmg: i32) {
        let (x0, y0) = (self.ents[0].x, self.ents[0].y);
        let (x1, y1) = (self.ents[ti].x, self.ents[ti].y);
        let d = self.ents[0].dist(x1, y1);
        let tgt = self.ents[ti].id;
        self.fx.push(Fx {
            kind: FX_SHAFT,
            x0,
            y0,
            x1,
            y1,
            tgt,
            t: 0.0,
            dur: 0.08 + d * 0.035,
            dmg,
            by_player: true,
        });
    }

    /// blood spray and a splat on the ground
    pub fn bleed(&mut self, i: usize, dmg: i32) {
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        let col = blood_color(&self.ents[i]);
        let dir = self.ents[i].anim.face;
        self.fx.push(Fx {
            kind: FX_BLOOD,
            x0: x,
            y0: y,
            x1: x + dir * 0.6,
            y1: y - dir * 0.6,
            tgt: col,
            t: 0.0,
            dur: 0.55,
            dmg: 0,
            by_player: false,
        });
        let r = (0.08 + dmg as f32 * 0.012).min(0.3);
        let (ox, oy) = (self.rng.f() - 0.5, self.rng.f() - 0.5);
        self.decals.push(Decal {
            x: x + ox * 0.7,
            y: y + oy * 0.7,
            r,
            t: 0.0,
            color: col,
        });
        if self.decals.len() > 160 {
            self.decals.remove(0);
        }
        self.ents[i].anim.hurt = 1.0;
    }

    fn knockable(&self, i: usize) -> bool {
        !matches!(
            self.ents[i].mon().map(|m| m.id),
            Some("dragon")
                | Some("seamwyrm")
                | Some("seaserpent")
                | Some("slime")
                | Some("mongbat")
                | Some("spider")
                | Some("cthulhu")
        )
    }

    /// Fall over, lie a moment, get back up (Pagan's fallBackwards + standUp).
    pub fn knock_down(&mut self, i: usize, t: f32) {
        if self.is_child(self.ents[i].id) {
            return;
        }
        let e = &mut self.ents[i];
        e.down_t = t;
        e.down_total = t;
        // the player's way is held, to go on with once they are up; on a
        // way cut straight across open ground the next point may be tiles
        // off, so they finish only the step they are in, onto the tile
        // under them, rather than sliding on there while down
        let far = e
            .path
            .first()
            .is_some_and(|&(x, y)| e.dist(x as f32, y as f32) > 1.0);
        if i == 0 && far {
            let here = e.tile();
            self.pl.held = std::mem::replace(&mut e.path, vec![here]);
        } else if i == 0 && e.path.len() > 1 {
            self.pl.held = e.path.split_off(1);
        }
        let e = &mut self.ents[i];
        e.path.truncate(1);
        e.anim.atk = 0.0;
        e.anim.kick = 0.0;
        if i == 0 {
            self.pl.action = Action::None;
            self.pl.blocking = false;
            self.touch_ui();
        }
    }

    pub fn set_block(&mut self, on: bool) {
        if self.pl.ghost || self.ents[0].down_t > 0.0 {
            self.pl.blocking = false;
            return;
        }
        if on {
            self.enter_war();
        }
        if on {
            if let Action::Gather { .. } = self.pl.action {
                self.pl.action = Action::None;
            }
        }
        self.pl.blocking = on;
        self.hud_ver += 1;
    }

    /// Pagan's kick: short range, staggers and pushes the foe back, may floor it.
    pub fn kick(&mut self) {
        // at the controls of a carriage, the whistle (`carriage.rs`)
        if self.pl.driving.is_some() {
            self.toot();
            return;
        }
        if self.pl.ghost || self.ents[0].down_t > 0.0 || self.pl.blocking {
            return;
        }
        if self.pl.kick_cd > 0.0 {
            return;
        }
        if self.pl.riding && self.on_mammoth() {
            self.stamp();
            return;
        }
        if self.pl.riding {
            self.msg("Thou canst not kick from the saddle.", C_SYS);
            self.pl.kick_cd = 1.0;
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        // the current target, else the nearest hostile in reach
        let mut ti = self
            .find(self.ents[0].combat.target)
            .filter(|&i| self.ents[i].dist(px, py) <= 1.6);
        if ti.is_none() {
            ti = (1..self.ents.len())
                .filter(|&i| {
                    !self.ents[i].dead
                        && matches!(self.ents[i].k, EK::Mon(_))
                        && self.ents[i].tame() == 0
                        && self.ents[i].pet == 0
                        && self.ents[i].dist(px, py) <= 1.6
                })
                .min_by(|&a, &b| {
                    self.ents[a]
                        .dist(px, py)
                        .partial_cmp(&self.ents[b].dist(px, py))
                        .unwrap()
                });
        }
        self.pl.kick_cd = 1.4;
        self.sfx_me(sfx::S_KICK);
        self.ents[0].anim.kick = 1.0;
        self.ents[0].combat.swing = self.ents[0].combat.swing.max(0.5);
        let Some(ti) = ti else {
            // a keg or a bottle before them is booted away (`blast.rs`)
            if !self.kick_body() {
                self.msg("Thou kickest at the air.", C_SYS);
            }
            return;
        };
        self.enter_war();
        self.ents[0].combat.target = self.ents[ti].id;
        let (tx, ty) = (self.ents[ti].x, self.ents[ti].y);
        self.ents[0].dir8 = dir8_of(tx - px, ty - py);
        let mon = self.ents[ti].mon().unwrap_or(&MONS[0]);
        let atk = self.pl.sk(WRESTLING);
        self.gain(WRESTLING, atk < mon.skill as f32 + 40.0);
        let roll = self.player_attack_roll(ti, WRESTLING);
        if !roll.success() {
            self.float(tx, ty, "miss", 0xc0c0c0ff);
            return;
        }
        let mut dmg = self.rng.range(2, 6) + self.pl.str_ / 15;
        if roll.crit() {
            dmg += self.rng.range(2, 6);
        }
        // shove one tile away if there is room
        let (mx, my) = self.ents[ti].tile();
        let (dx, dy) = (
            (tx - px).round().clamp(-1.0, 1.0) as i32,
            (ty - py).round().clamp(-1.0, 1.0) as i32,
        );
        if (dx != 0 || dy != 0)
            && self.map.can_step(mx, my, dx, dy)
            && !self.occupied(mx + dx, my + dy, ti)
        {
            let e = &mut self.ents[ti];
            e.path.clear();
            e.path.push((mx + dx, my + dy));
        }
        self.ents[ti].combat.swing += 1.2;
        let floored = self.knockable(ti) && self.rng.chance(0.3);
        self.damage(ti, dmg, true);
        if floored && !self.ents[ti].dead && self.ents[ti].down_t <= 0.0 {
            self.knock_down(ti, 1.5);
            let nm = self.ents[ti].name.clone();
            self.msg(&format!("Thy kick sends {} sprawling!", nm), C_GOOD);
        }
    }

    pub fn float(&mut self, x: f32, y: f32, s: &str, col: u32) {
        self.floats.push(Float {
            x,
            y,
            text: s.to_string(),
            color: col,
            t: 0.0,
        });
    }

    /// Damage any entity by index.
    pub fn damage(&mut self, i: usize, dmg: i32, by_player: bool) {
        if self.ents[i].dead || self.ents[i].tame() != 0 || (i == 0 && self.in_scene()) {
            return;
        }
        // (nothing in the realm harms a child: `streets.rs`)
        if self.is_child(self.ents[i].id) {
            return;
        }
        if i == 0 {
            self.damage_player(dmg);
            return;
        }
        // (nor is one struck who lies in the sand of the Bowl: `pit.rs`)
        if self.pit_down(i) {
            return;
        }
        let dmg = self.nemesis_hide(i, dmg);
        let dmg = self.duel_spares(i, dmg);
        // a sleeping vampire, struck, wakes (`vampire.rs`)
        if by_player {
            self.vampire_wakes(i);
        }
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        self.float(x, y, &dmg.to_string(), 0xffe060ff);
        self.bleed(i, dmg);
        if dmg > 0 {
            self.sfx(sfx::S_HIT, x, y);
        }
        let pid = self.ents[0].id;
        let e = &mut self.ents[i];
        e.hp -= dmg;
        e.anim.hurt = 1.0;
        if by_player {
            e.combat.provoked = true;
            if e.combat.target == 0 {
                e.combat.target = pid;
            }
        }
        if self.ents[i].hp <= 0 {
            // a killing blow is felt
            if by_player {
                self.hitstop = self.hitstop.max(0.08);
            }
            if self.pit_yields(i) {
                return;
            }
            self.kill_mon(i, by_player);
        } else if by_player
            && self.ents[i].down_t <= 0.0
            && dmg * 10 >= self.ents[i].mhp * 3
            && self.knockable(i)
            && self.rng.chance(0.4)
        {
            self.knock_down(i, 1.5);
            self.hitstop = self.hitstop.max(0.07);
            let nm = self.ents[i].name.clone();
            self.msg(&format!("{} is knocked down!", cap(&nm)), C_GOOD);
        }
        self.hud_ver += 1;
    }

    fn damage_player(&mut self, mut dmg: i32) {
        if self.pl.ghost || self.dev.god || self.crow.is_some() {
            return;
        }
        self.startle();
        self.reveal("The blow drives you out of hiding!");
        if self.pl.shield.is_some() {
            let parry = self.pl.sk(PARRY);
            self.gain(PARRY, true);
            if self.rng.chance(parry / 100.0 * 0.35) {
                self.msg("You block the attack.", C_SYS);
                self.sfx_me(sfx::S_CLANG);
                dmg /= 3;
            }
        }
        let ar = self.pl.ar() as f32;
        dmg = (dmg as f32 * 100.0 / (100.0 + ar * 1.5))
            .round()
            .max(if dmg > 0 { 1.0 } else { 0.0 }) as i32;
        if self.furious() {
            dmg += dmg / 4;
        }
        dmg = self.duel_spares_me(dmg);
        // being hit interrupts bandaging sometimes, and spells always
        if let Action::Cast { .. } = self.pl.action {
            if self.rng.chance(0.5) {
                self.pl.action = Action::None;
                self.msg(
                    "Your concentration is disturbed, thus ruining thy spell.",
                    C_WARN,
                );
            }
        }
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        self.float(x, y, &dmg.to_string(), 0xff5040ff);
        if dmg > 0 {
            self.bleed(0, dmg);
            self.sfx_me(sfx::S_HURT);
        }
        // a heavy blow shakes the screen (an eighth of their health or more)
        if dmg * 8 >= self.ents[0].mhp {
            self.shake = 1.0;
        }
        let p = self.pm();
        p.hp -= dmg;
        p.anim.hurt = 1.0;
        self.hud_ver += 1;
        if self.ents[0].hp <= 0 {
            self.kill_player();
        } else if !self.pl.blocking
            && self.ents[0].down_t <= 0.0
            && self.pl.steady_t <= 0.0
            && dmg * 100
                >= self.ents[0].mhp
                    * if self.pl.riding && self.on_elephant() {
                        44
                    } else {
                        22
                    }
            && self.rng.chance(0.5)
        {
            // a few seconds on their feet before they can be thrown again,
            // so a great beast cannot keep them down for good
            self.pl.steady_t = 1.9 + 4.0;
            if self.pl.riding {
                self.dismount();
                self.msg("Thou art thrown from the saddle!", C_WARN);
            } else {
                self.msg("You are knocked off your feet!", C_WARN);
            }
            self.knock_down(0, 1.9);
        }
    }

    fn kill_mon(&mut self, i: usize, by_player: bool) {
        let mi = match self.ents[i].k {
            EK::Mon(m) => m,
            _ => return,
        };
        if self.ents[i].pet > 0 {
            self.pet_died(i);
            return;
        }
        self.sfx_at(sfx::S_DIE, i);
        let d = &MONS[mi];
        self.ents[i].dead = true;
        // the townsfolk saw it (`hearts.rs`)
        if by_player && !d.passive && !d.domestic {
            let (x, y) = (self.ents[i].x, self.ents[i].y);
            self.folk_saw(x, y);
        }
        // the beasts of the streets and the things of the deep and of the
        // Void belong to no site of the wild
        // (nor do those that walk in the tales, `game/quests.rs`)
        let tale = self.ents[i].spawner <= quests::HOLLOW_DEAD;
        if !d.domestic && !of_the_deep(d.id) && !of_the_void(d.id) && !gentle_wild(d.id) && !tale {
            for n in self.sim.slain(d.id, d.fame, self.time) {
                self.msg(&n, C_LORE);
            }
        }
        if by_player && d.id.starts_with("corsair") {
            self.corsair_slain();
        }
        if by_player && self.ents[i].march != 0 {
            self.raider_slain(self.ents[i].march);
        }
        let (x, y) = self.ents[i].tile();
        let mut items = vec![];
        let mut gold = if d.gold.1 > 0 {
            self.rng.range(d.gold.0, d.gold.1) as i64
        } else {
            0
        };
        if d.regs {
            for _ in 0..self.rng.range(1, 3) {
                let r = *self.rng.pick(&REAGENTS);
                let q = self.rng.range(2, 5) as u32;
                items.push(Item::new(item_idx(r), q));
            }
        }
        for &dr in d.drops.iter() {
            if !self.rng.chance(0.4) {
                continue;
            }
            let id = match dr {
                "gems" => self.rng.pick(&GEMS).to_string(),
                "scroll" => format!("scroll_{}", self.rng.pick(&SPELLS).id),
                o => o.to_string(),
            };
            let q = if ITEMS[item_idx(&id)].stack {
                self.rng.range(1, 3) as u32
            } else {
                1
            };
            items.push(Item::new(item_idx(&id), q));
        }
        if d.id == "rabbit" && self.rng.chance(0.5) {
            items.push(Item::new(item_idx("fish"), 1)); // "meat" placeholder: edible
        }
        // a thief's corpse still clutches what it took
        if let Some(it) = self.ents[i].stolen.take() {
            items.push(it);
        }
        if let Some(mut it) = self.magic_drop(d.fame) {
            // the arms of the dead are the likelier cursed
            if Self::of_the_dead(mi) {
                self.maybe_curse(&mut it, true);
            }
            items.push(it);
        }
        // the red moon's spoils, for what the player brings down under it
        if by_player && !d.domestic && self.blood_moon() {
            self.blood_spoils(&mut gold, &mut items);
        }
        if self.ents[i].spawner == nemesis::NEMESIS {
            items.extend(self.nemesis_slain(by_player, &mut gold));
        }
        if self.ents[i].spawner == vampire::COUNT {
            self.count_slain_now(by_player);
        }
        items.extend(self.quest_slain(i));
        self.tale_slain(i, by_player);
        items.extend(self.elephant_spoils(i));
        items.extend(self.camel_spoils(i, by_player));
        if self.ents[i].spawner > quests::HOLLOW_DEAD {
            items.extend(self.treasure_drop(mi));
        }
        let bc = blood_color(&self.ents[i]);
        let look = self.look_for(i);
        let dir8 = self.ents[i].dir8;
        self.decals.push(Decal {
            x: x as f32,
            y: y as f32,
            r: 0.35 + d.size * 0.25,
            t: -1.5,
            color: bc,
        });
        let cid = self.nid();
        self.corpses.push(Corpse {
            id: cid,
            x,
            y,
            name: if self.ents[i].name == "a wagon" {
                cargo::WRECK.into()
            } else {
                format!("a corpse of {}", d.name)
            },
            items,
            gold,
            t: 240.0,
            player: false,
            size: d.size,
            color: d.color,
            look,
            dir8,
            age: 0.0,
        });
        if by_player {
            self.pl.kills += 1;
            self.bounty_kill(mi);
            if d.fame > 0 {
                let g = (d.fame as f32 * (1.0 - self.pl.fame as f32 / 15000.0)).max(1.0) as i32;
                self.pl.fame = (self.pl.fame + g).min(15000);
                self.msg("You have gained some fame.", C_GOOD);
            }
            if d.karma < 0 {
                let g = (-d.karma as f32 * (1.0 - self.pl.karma.max(0) as f32 / 15000.0)).max(1.0)
                    as i32;
                self.pl.karma = (self.pl.karma + g).min(15000);
                self.msg("You have gained some karma.", C_GOOD);
            }
            if d.karma > 0 && self.pl.karma > -15000 {
                self.pl.karma = (self.pl.karma - d.karma).max(-15000);
                self.msg("You have lost some karma.", C_WARN);
            }
        }
        if self.ents[0].combat.target == self.ents[i].id {
            self.ents[0].combat.target = 0;
        }
        if d.id == "cthulhu" {
            self.cthulhu_slain(by_player);
        }
        self.hud_ver += 1;
    }

    fn kill_player(&mut self) {
        // the console's god mode: whatever brought them down (a fall, the
        // poison), they stand again whole
        if self.dev.god {
            let p = &mut self.ents[0];
            p.hp = p.mhp;
            p.combat.poison = 0;
            self.hud_ver += 1;
            return;
        }
        // nobody is killed in the Bowl (`pit.rs`)
        if self.dragged_out() {
            return;
        }
        self.sfx_me(sfx::S_DEATH);
        // the rider falls; the horse stays where they died
        if self.pl.riding {
            self.dismount();
        }
        // drowned at sea: the body washes up on the nearest shore, and the
        // ghost stands over it there (the boat lies with the body)
        let mut boat = false;
        if self.pl.sailing {
            let (x, y) = self.ents[0].tile();
            if let Some((sx, sy)) = self.map.nearest_open(x, y, 60) {
                self.pl.sailing = false;
                boat = true;
                let p = &mut self.ents[0];
                p.x = sx as f32;
                p.y = sy as f32;
                p.path.clear();
                self.msg("Thy body washes up on the shore.", C_WARN);
            }
        }
        let look = self.look_for(0);
        let dir8 = self.ents[0].dir8;
        let (x, y) = self.ents[0].tile();
        let mut items = vec![];
        if boat {
            items.push(Item::new(item_idx("boat"), 1));
        }
        let mut keep = vec![];
        for it in self.pl.pack.drain(..) {
            if it.blessed {
                keep.push(it);
            } else {
                items.push(it);
            }
        }
        self.pl.pack = keep;
        for slot in [&mut self.pl.weapon, &mut self.pl.shield, &mut self.pl.armor] {
            if let Some(it) = slot {
                if !it.blessed {
                    items.push(slot.take().unwrap());
                }
            }
        }
        // what slew them may take half of it, and remember them
        let gold = self.nemesis_on_death(self.pl.gold);
        self.pl.gold = 0;
        let cid = self.nid();
        let name = format!("the corpse of {}", self.pl.name);
        self.corpses.push(Corpse {
            id: cid,
            x,
            y,
            name,
            items,
            gold,
            t: 3600.0,
            player: true,
            size: 1.0,
            color: 0xc8a080ff,
            look,
            dir8,
            age: 0.0,
        });
        self.pl.ghost = true;
        self.pl.war = false;
        self.pl.action = Action::None;
        self.pl.targeting = -1;
        let p = self.pm();
        p.hp = 0;
        p.mana = 0;
        p.combat.target = 0;
        for e in self.ents.iter_mut() {
            e.combat.target = 0;
        }
        self.msg("You have died.", C_WARN);
        self.msg(
            "Seek a healer in town or an ankh shrine to be resurrected.",
            C_SYS,
        );
        self.win = Win::None;
        self.touch_ui();
    }

    /// What a healer asks for closing the player's wounds: nothing of the
    /// poor.
    pub fn tend_price(&self) -> i64 {
        let ask = ((self.ents[0].mhp - self.ents[0].hp) as i64 / 3).max(1);
        if self.pl.gold < 50 {
            0
        } else {
            ask
        }
    }
    pub(crate) fn tend(&mut self) {
        let price = self.tend_price();
        if self.pl.ghost || self.ents[0].hp >= self.ents[0].mhp || self.pl.rot > 0.0 {
            return;
        }
        self.pl.gold -= price;
        self.ents[0].hp = self.ents[0].mhp;
        let clean = item_idx("bandage");
        if price == 0 && self.pl.count(clean) == 0 {
            self.pl.add(Item::new(clean, 6));
            self.msg(
                "\"There. And take these: thou hast nothing, and the road is long.\" (6 bandages)",
                C_GOOD,
            );
        } else {
            self.msg("The healer washes thy wounds and closes them.", C_GOOD);
        }
        self.sfx_me(sfx::S_COIN);
        self.hud_ver += 1;
        self.touch_ui();
    }

    pub fn resurrect(&mut self) {
        if !self.pl.ghost {
            return;
        }
        self.pl.ghost = false;
        let mhp = self.pl.mhp();
        let p = self.pm();
        p.hp = (mhp / 3).max(10);
        let (x, y) = (p.x, p.y);
        self.fx.push(Fx {
            kind: FX_RES,
            x0: x,
            y0: y,
            x1: x,
            y1: y,
            tgt: 0,
            t: 0.0,
            dur: 1.2,
            dmg: 0,
            by_player: true,
        });
        self.msg(
            "You have been resurrected. Return to thy corpse to recover thy belongings.",
            C_GOOD,
        );
        self.win = Win::None;
        self.touch_ui();
    }

    // ------------------------------------------------------------ NPCs
    /// The world beyond the player: advance the simulation, greet each dawn
    /// and post its news to the journal.
    fn world_tick(&mut self, dt: f32) {
        for n in self.sim.tick(dt, self.time) {
            self.msg(&n, C_LORE);
        }
        // (the talk of the markets is heard where they are)
        let told = std::mem::take(&mut self.sim.market);
        for n in cities::worth_telling(
            told,
            self.map
                .trade_region(self.ents[0].tile().0, self.ents[0].tile().1),
        ) {
            let (x, y) = self.ents[0].tile();
            if self.map.trade_region(x, y) == Some(n.0) {
                self.msg(&n.1, C_LORE);
            }
        }
        self.cities_tick();
        self.fates_tick(dt);
        self.travel_tick(dt);
        self.cargo_tick(dt);
        self.vans_tick();
        self.troubles_tick();
        self.purse_tick(dt);
        self.halls_tick(dt);
        self.wars_tick(dt);
        self.shows_tick(dt);
        self.deep_tick(dt);
        self.dolgrim_tick(dt);
        self.salt_tick(dt);
        self.shadow_tick(dt);
        self.sky_tick(dt);
        self.eclipse_tick(dt);
        self.void_tick();
        let day = crate::sim::Sim::day(self.time);
        if day > self.sim.day_seen {
            self.sim.day_seen = day;
            let d = self.sim.date_str(day);
            self.msg(&format!("Dawn of the {d}."), C_LORE);
        }
    }

    fn npc_tick(&mut self, i: usize, v: usize, dt: f32) {
        if self.tales.away.contains(&self.ents[i].id) {
            return;
        }
        // (thieves, and the watch after one, are moved by `thieves.rs`)
        let id = self.ents[i].id;
        if self.is_thief(id) || self.on_the_hue(id) || self.is_lost_soul(id) {
            return;
        }
        if self.sleeper_tick(i, dt) {
            return;
        }
        // (whoever runs, runs)
        let pace = if self.ents[i].running { 3.7 } else { 2.0 };
        self.move_ent(i, pace, dt);
        if self.occupied_in_street(self.ents[i].id) || self.weds(self.ents[i].id) {
            return;
        }
        // Gloamhold's folk stop and turn to watch whoever comes near, all
        // of them at once
        if matches!(v, V_ODDFOLK | V_CASTELLAN) && self.ents[i].fl == self.ents[0].fl {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            let (ex, ey) = (self.ents[i].x, self.ents[i].y);
            if (px - ex).hypot(py - ey) < 9.0 && !self.pl.ghost {
                self.ents[i].path.truncate(1);
                if self.ents[i].path.is_empty() {
                    self.ents[i].dir8 = dir8_of(px - ex, py - ey);
                }
            }
        }
        if self.ents[i].march != 0 {
            self.ents[i].ai_t -= dt;
            if self.march_step(i) {
                return;
            }
        }
        // the minstrel keeps to the hearth, and plays and gives verses
        if v == V_MINSTREL {
            self.minstrel_tick(i, dt);
            return;
        }
        let e = &mut self.ents[i];
        e.ai_t -= dt;
        if e.ai_t > 0.0 {
            return;
        }
        e.ai_t = 3.0 + self.rng.f() * 6.0;
        let pd = self.ents[0].dist(self.ents[i].x, self.ents[i].y);
        // (the monks who have been at the wine will not stop talking)
        let chatty = match v {
            V_DRUNKMONK => 0.65,
            // (a full inn has enough to say as it is)
            _ if self.off_street(self.ents[i].id) => 0.07,
            // (nobody is there to be spoken to: `crow.rs`)
            _ if self.crow.is_some() => 0.08,
            _ => 0.3,
        };
        // one still speaking, or in talk with the player, is not cut off by
        // their own idle chatter
        let id = self.ents[i].id;
        if self.frightened(id) {
            return;
        }
        let busy = self.ents[i].say.t > 0.0 || self.win == Win::Ctx(id);
        // (nor do two others who are talking have to shout)
        if pd < 6.0 && !busy && !self.hush() && self.rng.chance(chatty) {
            // the gossips pass on what has happened lately in the wider world
            let day = crate::sim::Sim::day(self.time);
            let pick = self.rng.next_u32();
            let home = self.ents[i].home;
            let far = self.map.realm(home.0, home.1) >= crate::world::R_NORSE;
            let rumour = match v {
                // the day before a red moon, everyone has heard
                _ if self.blood_moon_day() && !self.evening() && self.rng.chance(0.35) => {
                    Some(crate::pack::t(self.rng.pick(&bloodmoon::BLOOD_SAYS)).to_string())
                }
                // the vampire's castle, while its master lives
                // (they have other things to talk of, over the sea and the sand)
                _ if !self.count_slain && !far && self.rng.chance(0.08) => {
                    Some(crate::pack::t(self.rng.pick(&vampire::VAMP_SAYS)).to_string())
                }
                // the player's bane is talked of everywhere
                _ if self.nemesis.is_some() && self.rng.chance(0.15) => {
                    let at = self.ents[i].tile();
                    self.nemesis_rumour(at)
                }
                V_GUARD | V_FOLK | V_BARKEEP | V_LORD | V_RAJA | V_THANE | V_RAO
                    if !far && self.rng.chance(0.4) =>
                {
                    self.sim.rumour(day, pick).map(|s| s.to_string())
                }
                _ => None,
            };
            let (hx, hy) = self.ents[i].home;
            let south = south_folk(v).2;
            let dwarf = dwarf_folk(v).2;
            let desert = desert_folk(v).2;
            let own = self.info(i).map_or(vec![], |f| f.says.clone());
            let line = rumour.filter(|_| own.is_empty()).unwrap_or_else(|| {
                if !own.is_empty() {
                    return unquote(self.rng.pick(&own)).to_string();
                }
                if self.sim.awake > 0.0 && self.map.in_raj(hx, hy) && self.rng.chance(0.6) {
                    crate::pack::t(self.rng.pick(&deep::CRIES))
                } else if self.map.in_hold(hx, hy) && !dwarf.is_empty() {
                    crate::pack::t(self.rng.pick(dwarf))
                } else if self.map.in_shabwa(hx, hy) && !desert.is_empty() {
                    crate::pack::t(self.rng.pick(desert))
                } else if self.map.in_astra(hx, hy) && !star_folk(v).2.is_empty() {
                    crate::pack::t(self.rng.pick(star_folk(v).2))
                } else if let Some((_, _, says)) = empire_folk(&self.map, v, hx, hy) {
                    crate::pack::t(self.rng.pick(says))
                } else if self.map.in_raj(hx, hy) && !south.is_empty() {
                    crate::pack::t(self.rng.pick(south))
                } else {
                    self.rng.pick(VENDORS[v].chatter).to_string()
                }
            });
            self.ents[i].talk(&line, 0xffffffff);
        }
        // someone with a day of their own is where they are to be by now
        let post = self.post(i);
        if post.is_some_and(|at| self.to_post(i, at)) {
            return;
        }
        // (to the inn, to bed, and back: `game/rounds.rs`)
        if post.is_none() && self.round_turn(i, pd) {
            return;
        }
        let (hx, hy) = post.unwrap_or(self.ents[i].home);
        if post.is_none() && v == V_STALL {
            self.keeper_tick(i, pd);
            return;
        }
        if post.is_none() && v == V_FOLK && self.map.in_market(hx, hy) && self.market_open() {
            self.shopper_tick(i, pd);
            return;
        }
        // (a house that has sat down has sat down)
        if self.hut_down(id) > 0.0 {
            return;
        }
        // wander a little around home (Velaquara's folk stroll further)
        let vela = self.map.realm(hx, hy) == R_VELA;
        let r = match v {
            _ if post.is_some() => 1,
            V_GUARD => 4,
            // (Shabwa's folk go about the whole quarter: to the wells, the
            // souq, a neighbour's door)
            V_FOLK
                if vela
                    || self.map.in_shabwa(hx, hy)
                    || self.map.in_raj(hx, hy)
                    || self.map.in_empire_town(hx, hy) =>
            {
                10
            }
            V_FOLK | V_VILLAGER | V_ELF => 6,
            // the monks pace the cloister; the drunk ones lurch about it
            V_MONK => 3,
            V_DRUNKMONK => 4,
            V_LORD | V_RAJA | V_THANE | V_CASTELLAN | V_RAO => 0,
            _ => 1,
        };
        let (tx, ty) = (hx + self.rng.range(-r, r), hy + self.rng.range(-r, r));
        // (nobody strolls into the Powder Yard or onto the Proving Ground
        // who has no business there)
        if self.map.in_yard(tx, ty) && !self.map.in_yard(hx, hy) {
            return;
        }
        if self.map.in_course(tx, ty) && !self.map.in_course(hx, hy) {
            return;
        }
        let (sx, sy) = self.ents[i].tile();
        let w = self.walker(i);
        if self.map.passable_as(tx, ty, w) && self.ents[i].path.is_empty() {
            if let Some(p) = self.map.find_path_as(sx, sy, tx, ty, 0, w) {
                if p.len() < if vela { 16 } else { 8 } {
                    self.ents[i].path = p;
                }
            }
        }
    }

    // ------------------------------------------------------------ monsters
    fn occupied(&self, x: i32, y: i32, me: usize) -> bool {
        let fl = self.ents.get(me).map(|e| e.fl).unwrap_or(0);
        // the beasts of the streets give way to everyone else
        let tame = |e: &Ent| matches!(e.k, EK::Mon(m) if MONS[m].domestic);
        let small = self.ents.get(me).is_some_and(tame);
        // a creature never steps onto the player or a townsperson: it
        // stands beside them (to fight, or to go round)
        let mon = self.ents.get(me).is_some_and(|e| matches!(e.k, EK::Mon(_)));
        let ghost = self.pl.ghost || self.crow.is_some();
        self.ents.iter().enumerate().any(|(j, e)| {
            j != me
                && !e.dead
                && e.fl == fl
                && match e.k {
                    EK::Mon(_) => {
                        (small || !tame(e))
                            && (e.tile() == (x, y) || e.path.first() == Some(&(x, y)))
                    }
                    EK::Player => {
                        mon && !ghost && (e.tile() == (x, y) || e.path.first() == Some(&(x, y)))
                    }
                    EK::Npc(_) => mon && e.tile() == (x, y),
                }
        })
    }
    /// Someone else stands on (x, y), for a creature about to step onto it
    /// (unlike `occupied`, the steps others are about to take don't count).
    fn occupied_now(&self, x: i32, y: i32, me: usize) -> bool {
        let fl = self.ents[me].fl;
        let tame = |e: &Ent| matches!(e.k, EK::Mon(m) if MONS[m].domestic);
        let small = tame(&self.ents[me]);
        let ghost = self.pl.ghost || self.crow.is_some();
        self.ents.iter().enumerate().any(|(j, e)| {
            j != me
                && !e.dead
                && e.fl == fl
                && match e.k {
                    EK::Mon(_) => e.tile() == (x, y) && (small || !tame(e)),
                    // the player, and the tile they are stepping into
                    EK::Player => !ghost && (e.tile() == (x, y) || e.path.first() == Some(&(x, y))),
                    EK::Npc(_) => e.tile() == (x, y),
                }
        })
    }

    fn greedy_step(&self, i: usize, gx: f32, gy: f32, away: bool) -> Option<(i32, i32)> {
        let (x, y) = self.ents[i].tile();
        let cur = ((x as f32 - gx).powi(2) + (y as f32 - gy).powi(2)).sqrt();
        let mut best: Option<((i32, i32), f32)> = None;
        let w = self.walker(i);
        for &(dx, dy) in DIRS.iter() {
            if !self.map.can_step_as(x, y, dx, dy, w) || self.occupied(x + dx, y + dy, i) {
                continue;
            }
            let (nx, ny) = (x + dx, y + dy);
            let d = ((nx as f32 - gx).powi(2) + (ny as f32 - gy).powi(2)).sqrt();
            let score = if away { -d } else { d };
            if best.map(|b| score < b.1).unwrap_or(true) {
                best = Some(((nx, ny), score));
            }
        }
        match best {
            Some((p, s)) if (away && -s > cur) || (!away && s < cur) => Some(p),
            _ => None,
        }
    }

    fn mon_tick(&mut self, i: usize, mi: usize, dt: f32) {
        if self.ents[i].tame() != 0 {
            self.horse_tick(i, dt);
            return;
        }
        if self.ents[i].pet > 0 {
            self.pet_tick(i, mi, dt);
            return;
        }
        let d = &MONS[mi];
        if d.domestic {
            self.critter_tick(i, mi, dt);
            return;
        }
        if self.shies(i, d.id, d.mv, dt) {
            return;
        }
        // the walking trees keep their own counsel (`game/treefolk.rs`)
        if d.id == treefolk::TREE {
            self.tree_tick(i, mi, dt);
            return;
        }
        // a hut goes its own way, and she who flies over is flown
        // (`game/witches.rs`)
        if d.id == witches::HUT {
            self.hut_tick(i, mi, dt);
            return;
        }
        if d.id == witches::FLYER {
            return;
        }
        if d.id == "cthulhu" {
            self.cthulhu_tick(i, mi, dt);
            return;
        }
        if crate::bake::wilds::row_of(d.id).is_some() {
            let pd = self.ents[i].dist(self.ents[0].x, self.ents[0].y);
            if self.ents[i].down_t <= 0.0 && self.safari_tick(i, mi, pd, dt) {
                return;
            }
        }
        if saltgrave::salt_folk(d.id) && self.salt_folk_tick(i, mi, dt) {
            return;
        }
        self.move_ent(i, d.mv, dt);
        {
            let e = &mut self.ents[i];
            e.combat.swing = (e.combat.swing - dt).max(0.0);
            e.combat.cast_t -= dt;
            e.combat.breath_t -= dt;
            e.ai_t -= dt;
            // the creatures of the dark mend in the deep Shadow
            let (tx, ty) = e.tile();
            let dark = !d.passive && inb(tx, ty) && self.map.gloom[idx(tx, ty)] >= shadow::DEEP;
            let regen = d.regen + dark as i32;
            if regen > 0 {
                e.regen_t += dt;
                if e.regen_t > 2.0 {
                    e.regen_t = 0.0;
                    e.hp = (e.hp + regen).min(e.mhp);
                }
            }
        }
        if self.ents[i].down_t > 0.0 {
            self.ents[i].path.truncate(1);
            return;
        }
        // guards protect the town, the city and the ground around road posts
        let (mx, my) = self.ents[i].tile();
        // (but what a quest has set down there is the player's to deal with)
        let told = self.ents[i].spawner == script::QUEST_FOE;
        // (nor are they there in the wink of an eye, when anyone is looking)
        if self.map.guarded(mx, my) && !d.passive && !told && self.guards_come(i) {
            self.guard_strike(i);
            return;
        }
        // set upon by a pet, it fights the pet
        if self.mon_fights_pet(i, mi) {
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pd = self.ents[i].dist(px, py);
        let ghost = self.pl.ghost;
        let (hx, hy) = self.ents[i].home;
        let home_d = self.ents[i].dist(hx as f32, hy as f32);
        let pid = self.ents[0].id;

        if d.id == "panda" {
            self.panda_tick(i, pd, dt);
            return;
        }
        if d.id == "elephant" {
            self.elephant_tick(i, mi, pd, dt);
            return;
        }
        if d.passive {
            self.ents[i].running = self.ents[i].combat.provoked;
            if self.ents[i].combat.provoked && pd < 10.0 && !ghost {
                if self.ents[i].path.is_empty() {
                    if let Some(s) = self.greedy_step(i, px, py, true) {
                        self.ents[i].path.push(s);
                    }
                }
                return;
            }
            self.ents[i].combat.provoked = false;
            self.wander(i);
            return;
        }

        // talked down: it leaves the player be a while, unless struck
        {
            let e = &mut self.ents[i];
            if e.calm_t > 0.0 {
                e.calm_t = (e.calm_t - dt).max(0.0);
                if e.combat.provoked {
                    e.calm_t = 0.0;
                } else if e.combat.target == pid {
                    e.combat.target = 0;
                }
            } else if e.calm_t < 0.0 {
                e.calm_t = (e.calm_t + dt).min(0.0);
            }
            e.notice_t -= dt;
        }
        // acquire / drop target: at peace, the player may go unseen (a
        // Perception roll against their Stealth, `game/dice.rs`)
        // (nor by those who have been told to let them pass)
        let truce =
            self.truce && !told && self.ents[i].march == 0 && crate::sim::site_of(d.id) == 1;
        if !ghost
            && !truce
            && self.ents[i].combat.target == 0
            && self.ents[i].calm_t <= 0.0
            && pd < 7.0
            && (told || !self.map.guarded(px.round() as i32, py.round() as i32))
            && self.notices(i, pd)
        {
            self.ents[i].combat.target = pid;
            if let Some(v) = sfx::voice_of(MONS[mi].id) {
                self.sfx_at(v, i);
            }
        }
        if self.ents[i].combat.target != 0 && (ghost || home_d > 22.0 || pd > 16.0) {
            self.ents[i].combat.target = 0;
            self.ents[i].combat.provoked = false;
        }
        if self.ents[i].combat.target != pid {
            if self.ents[i].march != 0 && self.march_step(i) {
                return;
            }
            if home_d > 12.0 && self.ents[i].path.is_empty() {
                if let Some(s) = self.greedy_step(i, hx as f32, hy as f32, false) {
                    self.ents[i].path.push(s);
                }
                let e = &mut self.ents[i];
                e.hp = (e.hp + 1).min(e.mhp);
            } else {
                self.wander(i);
            }
            return;
        }
        self.face_player(i);
        // dragon breath
        if d.breath && pd < 6.0 && self.ents[i].combat.breath_t <= 0.0 {
            self.ents[i].combat.breath_t = 9.0 + self.rng.f() * 5.0;
            let roar = if d.id == "deepbane" {
                "*a whip of flame cracks*"
            } else {
                "*breathes fire*"
            };
            self.ents[i].talk(roar, 0xff9040ff);
            let (x0, y0) = (self.ents[i].x, self.ents[i].y);
            let dmg = self.rng.range(20, 34);
            self.fx.push(Fx {
                kind: FX_BREATH,
                x0,
                y0,
                x1: px,
                y1: py,
                tgt: pid,
                t: 0.0,
                dur: 0.7,
                dmg,
                by_player: false,
            });
            return;
        }
        // spellcasting
        if !d.caster.is_empty() && pd < 10.0 && pd > 1.2 && self.ents[i].combat.cast_t <= 0.0 {
            self.ents[i].combat.cast_t = 3.5 + self.rng.f() * 3.0;
            let sp = *self.rng.pick(d.caster);
            let s = &SPELLS[sp];
            self.ents[i].talk(s.words, C_SPELL);
            let dmg = (self.rng.range(s.amt.0, s.amt.1) as f32
                * (0.7 + d.magery as f32 / 1000.0 * 0.5)) as i32;
            self.spell_fx(s.fx, i, 0, dmg, false);
            return;
        }
        // an archer stands off and shoots
        if d.archer && pd > 1.5 && pd <= BOW_REACH - 1.0 && !ghost {
            self.ents[i].path.truncate(1);
            if self.ents[i].combat.swing <= 0.0 {
                self.ents[i].combat.swing = d.speed;
                self.ents[i].anim.atk = 1.0;
                self.sfx_at(sfx::S_BOW, i);
                let roll = self.mon_attack_roll(i);
                let dmg = if roll.success() {
                    let mut dmg = self.rng.range(d.dmg.0, d.dmg.1);
                    if roll.crit() {
                        dmg += self.rng.range(d.dmg.0, d.dmg.1);
                    }
                    dmg
                } else {
                    0
                };
                let (x0, y0) = (self.ents[i].x, self.ents[i].y);
                self.fx.push(Fx {
                    kind: FX_SHAFT,
                    x0,
                    y0,
                    x1: px,
                    y1: py,
                    tgt: pid,
                    t: 0.0,
                    dur: 0.08 + pd * 0.035,
                    dmg,
                    by_player: false,
                });
                if dmg == 0 {
                    self.float(px, py, "miss", 0xc0c0c0ff);
                }
            }
            return;
        }
        self.close_in_and_strike(i, mi, pd);
    }

    /// A creature turns to face the player.
    pub(super) fn face_player(&mut self, i: usize) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let sdx = (px - py) - (self.ents[i].x - self.ents[i].y);
        if sdx.abs() > 0.05 {
            self.ents[i].anim.face = sdx.signum();
        }
        let sdy = (px + py) - (self.ents[i].x + self.ents[i].y);
        if sdy.abs() > 0.05 {
            self.ents[i].anim.back = sdy < 0.0;
        }
        let (ddx, ddy) = (px - self.ents[i].x, py - self.ents[i].y);
        if ddx.abs() + ddy.abs() > 0.05 {
            self.ents[i].dir8 = dir8_of(ddx, ddy);
        }
    }

    /// A creature set on the player (`pd` tiles off) comes at them, and
    /// strikes once beside them.
    pub(super) fn close_in_and_strike(&mut self, i: usize, mi: usize, pd: f32) {
        let d = &MONS[mi];
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pid = self.ents[0].id;
        if pd > 1.5 {
            if self.ents[i].path.is_empty() {
                if let Some(s) = self.greedy_step(i, px, py, false) {
                    self.ents[i].path.push(s);
                } else if self.ents[i].ai_t <= 0.0 {
                    // try a proper path around obstacles
                    self.ents[i].ai_t = 1.0;
                    // (by its own way of going: a serpent by water; and
                    // round whoever stands between)
                    if let Some(mut p) =
                        self.plan_around(i, (px.round() as i32, py.round() as i32), 1)
                    {
                        p.truncate(4);
                        self.ents[i].path = p;
                    }
                }
            }
        } else if self.ents[i].combat.swing <= 0.0 {
            self.ents[i].combat.swing = d.speed;
            self.ents[i].anim.atk = 1.0;
            self.sfx_at(sfx::S_SWING, i);
            let def = self.pl.sk(self.pl.weapon_def().skill);
            let wsk = self.pl.weapon_def().skill;
            self.gain(wsk, def < d.skill as f32 + 30.0);
            // the d20 against the player's Armour Class (`game/dice.rs`);
            // the blow lands when the blade does
            let roll = self.mon_attack_roll(i);
            let dmg = roll.success().then(|| {
                let mut dmg = self.rng.range(d.dmg.0, d.dmg.1);
                if roll.crit() {
                    dmg += self.rng.range(d.dmg.0, d.dmg.1);
                }
                dmg
            });
            let from = self.ents[i].id;
            self.blows.push(Blow {
                t: IMPACT,
                from,
                to: pid,
                dmg,
                crit: roll.crit(),
            });
        }
    }

    /// A creature's blow comes down on the player: blocked or not, it lands
    /// (or, `None`, goes by).
    fn mon_blow_lands(&mut self, i: usize, dmg: Option<i32>) {
        let Some(mut dmg) = dmg else {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            self.float(px, py, "miss", 0xc0c0c0ff);
            return;
        };
        let zombie = matches!(self.ents[i].k, EK::Mon(m) if MONS[m].id == "zombie");
        if self.pl.blocking && self.ents[0].down_t <= 0.0 {
            let parry = self.pl.sk(PARRY);
            let shield = if self.pl.shield.is_some() { 0.15 } else { 0.0 };
            self.gain(PARRY, true);
            if self.rng.chance(0.5 + parry / 250.0 + shield) {
                dmg /= 5;
                self.msg("You block the blow.", C_SYS);
                self.sfx_me(sfx::S_CLANG);
                let (x, y) = (self.ents[0].x, self.ents[0].y);
                self.fx.push(Fx {
                    kind: FX_SPARK,
                    x0: x,
                    y0: y,
                    x1: x,
                    y1: y,
                    tgt: 0,
                    t: 0.0,
                    dur: 0.35,
                    dmg: 0,
                    by_player: false,
                });
            }
        }
        // (the player's bane hits the harder for each time it has
        // killed them; and whoever strikes last is remembered)
        let dmg = self.nemesis_dmg(i, dmg);
        self.last_foe = (self.ents[i].id, self.clock);
        self.damage(0, dmg, false);
        self.nemesis_struck(i, dmg);
        self.vampire_struck(i, dmg);
        // a zombie's blow may leave the Grave Rot (`rot.rs`)
        if dmg > 0 && zombie {
            self.catch_rot(0.12);
        }
        if dmg > 0 {
            self.venom_bite(i);
        }
    }

    fn wander(&mut self, i: usize) {
        if self.ents[i].ai_t > 0.0 || !self.ents[i].path.is_empty() {
            return;
        }
        self.ents[i].ai_t = 1.5 + self.rng.f() * 4.0;
        let (hx, hy) = self.ents[i].home;
        let r = if let EK::Mon(m) = self.ents[i].k {
            self.spawners
                .get(self.ents[i].spawner as usize)
                .map(|s| s.r)
                .unwrap_or(5)
                .max(2)
                + if MONS[m].id == "dragon" { 0 } else { 2 }
        } else {
            3
        };
        let (x, y) = self.ents[i].tile();
        let (dx, dy) = *self.rng.pick(&DIRS);
        let (nx, ny) = (x + dx, y + dy);
        let swims = matches!(self.ents[i].k, EK::Mon(m) if MONS[m].swims);
        let step = if swims {
            self.map.can_step_as(x, y, dx, dy, self.walker(i))
        } else {
            self.map.can_step(x, y, dx, dy)
        };
        if (nx - hx).abs() <= r
            && (ny - hy).abs() <= r
            && step
            && (!self.map.guarded(nx, ny) || self.ents[i].spawner == script::QUEST_FOE)
            && !self.occupied(nx, ny, i)
        {
            self.ents[i].path.push((nx, ny));
        }
    }

    fn guard_strike(&mut self, i: usize) {
        let (mx, my) = (self.ents[i].x, self.ents[i].y);
        self.sfx(sfx::S_ZAP, mx, my);
        // the nearest guard answers, so the town's guards stay in the town
        if let Some(gi) = self
            .ents
            .iter()
            .enumerate()
            .filter(|(_, e)| e.k == EK::Npc(V_GUARD) && !e.dead)
            .min_by(|(_, a), (_, b)| a.dist(mx, my).total_cmp(&b.dist(mx, my)))
            .map(|(gi, _)| gi)
        {
            // beside the creature, on open ground (never in a wall, the
            // water or the rock); failing that, where the creature stood
            let (tx, ty) = (mx.round() as i32, my.round() as i32);
            let fl = self.ents[i].fl;
            let at = [
                (1, 0),
                (0, 1),
                (-1, 0),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1),
            ]
            .into_iter()
            .map(|(dx, dy)| (tx + dx, ty + dy))
            .find(|&(x, y)| {
                inb(x, y)
                    && self.map.passable_as(
                        x,
                        y,
                        Walker {
                            fl,
                            doors: false,
                            stairs: false,
                            climb: false,
                            sail: false,
                        },
                    )
                    && (fl > 0 || self.map.height_ok(tx, ty, x, y))
            })
            .unwrap_or((tx, ty));
            let g = &mut self.ents[gi];
            g.x = at.0 as f32;
            g.y = at.1 as f32;
            g.fl = fl;
            g.path.clear();
            g.anim.atk = 1.0;
            g.anim.face = -1.0;
            g.talk("Halt, foul creature!", 0xffffffff);
        }
        self.fx.push(Fx {
            kind: FX_LIGHTNING,
            x0: mx,
            y0: my,
            x1: mx,
            y1: my,
            tgt: 0,
            t: 0.0,
            dur: 0.4,
            dmg: 0,
            by_player: false,
        });
        let hp = self.ents[i].hp;
        self.damage(i, hp + 1, false);
        if self.ents[i].dead {
            if let Some(c) = self.corpses.last_mut() {
                c.items.clear();
                c.gold = 0;
            }
        }
    }

    // ------------------------------------------------------------ effects
    pub fn spell_fx(&mut self, kind: u8, from: usize, to: usize, dmg: i32, by_player: bool) {
        let (x0, y0) = (self.ents[from].x, self.ents[from].y);
        let (x1, y1) = (self.ents[to].x, self.ents[to].y);
        let tgt = self.ents[to].id;
        let dist = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        let dur = match kind {
            FX_ARROW | FX_FIREBALL | FX_EBOLT => 0.12 + dist * 0.05,
            FX_STONE => 0.25 + dist * 0.07,
            FX_LIGHTNING => 0.35,
            FX_EXPLOSION => 0.6,
            FX_FLAMESTRIKE => 0.7,
            FX_HARM => 0.4,
            FX_PETALS => 5.0,
            _ => 0.5,
        };
        self.fx.push(Fx {
            kind,
            x0,
            y0,
            x1,
            y1,
            tgt,
            t: 0.0,
            dur,
            dmg,
            by_player,
        });
    }

    fn fx_tick(&mut self, dt: f32) {
        let mut hits: Vec<(u32, i32, bool, u8)> = vec![];
        for f in self.fx.iter_mut() {
            let before = f.t;
            f.t += dt;
            // projectiles follow their target
            let hit_at = match f.kind {
                FX_ARROW | FX_SHAFT | FX_STONE | FX_FIREBALL | FX_EBOLT | FX_BREATH => f.dur,
                FX_EXPLOSION => f.dur * 0.3,
                _ => f.dur * 0.2,
            };
            if before < hit_at && f.t >= hit_at && f.dmg > 0 {
                hits.push((f.tgt, f.dmg, f.by_player, f.kind));
            }
        }
        for f in self.fx.iter_mut() {
            if let Some(i) = find_ent(&self.ents, f.tgt) {
                f.x1 = self.ents[i].x;
                f.y1 = self.ents[i].y;
            }
        }
        self.fx.retain(|f| f.t < f.dur);
        for (tgt, dmg, byp, kind) in hits {
            // an arrow at a loose thing (`carry.rs`)
            if tgt & carry::BODY_TGT != 0 {
                self.arrow_hits_body(tgt & !carry::BODY_TGT);
                continue;
            }
            // fire sets alight what is about its mark (`blaze.rs`)
            if matches!(kind, FX_FIREBALL | FX_FLAMESTRIKE | FX_BREATH) {
                if let Some(i) = self.find(tgt) {
                    let (x, y) = (self.ents[i].x, self.ents[i].y);
                    let r = if kind == FX_BREATH { 1.6 } else { 0.9 };
                    self.fire_about(x, y, r, 0.6, byp);
                }
            }
            // the Explosion throws about what lies near its mark
            if kind == FX_EXPLOSION {
                if let Some(i) = self.find(tgt) {
                    let (x, y) = (self.ents[i].x, self.ents[i].y);
                    self.spell_blast(x, y, byp);
                }
            }
            if let Some(i) = self.find(tgt) {
                if i == 0 && self.pl.ghost {
                    continue;
                }
                if kind == FX_BREATH && i == 0 {
                    self.msg("You are engulfed in dragon fire!", C_WARN);
                }
                // a saving throw against a spell or a dragon's fire
                let dmg = if matches!(
                    kind,
                    FX_FIREBALL
                        | FX_EBOLT
                        | FX_LIGHTNING
                        | FX_EXPLOSION
                        | FX_FLAMESTRIKE
                        | FX_HARM
                        | FX_BREATH
                ) && self.ents[i].tame() == 0
                {
                    self.saving_throw(i, dmg, kind, byp)
                } else {
                    dmg
                };
                self.damage(i, dmg, byp);
            }
        }
    }

    // ------------------------------------------------------------ magic
    pub fn begin_cast(&mut self, sp: usize) {
        if self.pl.ghost {
            self.msg("Thou art a ghost and cannot cast spells.", C_WARN);
            return;
        }
        if self.hen_cannot() {
            return;
        }
        if !self.pl.has_book() {
            self.msg("Thou hast no spellbook.", C_WARN);
            return;
        }
        if self.pl.spells & (1 << sp) == 0 {
            self.msg("Thou dost not know that spell.", C_WARN);
            return;
        }
        if matches!(self.pl.action, Action::Cast { .. }) {
            self.msg("Thou art already casting a spell.", C_WARN);
            return;
        }
        let s = &SPELLS[sp];
        if self.ents[0].mana < CIRCLE_MANA[s.circle] {
            self.msg("Insufficient mana for this spell.", C_WARN);
            return;
        }
        for r in s.regs {
            if self.pl.count(item_idx(r)) == 0 {
                self.msg("More reagents are needed for this spell.", C_WARN);
                return;
            }
        }
        self.pl.last_spell = sp as i32;
        self.win = Win::None;
        if s.hostile {
            // auto-target current opponent if valid, else ask for a target
            let t = self.ents[0].combat.target;
            if let Some(ti) = self.find(t) {
                if self.ents[ti].dist(self.ents[0].x, self.ents[0].y) <= s.range {
                    self.start_cast(sp, t);
                    self.touch_ui();
                    return;
                }
            }
            self.pl.targeting = sp as i32;
            self.msg("Select a target.", C_SYS);
        } else {
            let id = self.ents[0].id;
            self.start_cast(sp, id);
        }
        self.touch_ui();
    }

    pub fn start_cast(&mut self, sp: usize, tgt: u32) {
        self.reveal("You come out of hiding to cast.");
        let s = &SPELLS[sp];
        self.pl.targeting = -1;
        self.pl.action = Action::Cast {
            sp,
            tgt,
            t: 0.4 + s.circle as f32 * 0.25,
        };
        self.ents[0].talk(s.words, C_SPELL);
        self.ents[0].anim.atk = 0.6;
        if s.hostile && tgt != 0 {
            self.ents[0].combat.target = tgt;
        }
        self.hud_ver += 1;
    }

    fn finish_cast(&mut self, sp: usize, tgt: u32) {
        let s = &SPELLS[sp];
        let Some(ti) = self.find(tgt) else {
            self.msg("The target is gone.", C_WARN);
            return;
        };
        if self.ents[ti].dist(self.ents[0].x, self.ents[0].y) > s.range + 1.0 {
            self.msg("That is too far away.", C_WARN);
            return;
        }
        let mana = CIRCLE_MANA[s.circle];
        if self.ents[0].mana < mana {
            self.msg("Insufficient mana for this spell.", C_WARN);
            return;
        }
        for r in s.regs {
            if !self.pl.take(item_idx(r), 1) {
                self.msg("More reagents are needed for this spell.", C_WARN);
                return;
            }
        }
        self.sfx_me(if s.name.contains("Heal") || s.name.contains("Cure") {
            sfx::S_HEAL
        } else {
            sfx::S_SPELL
        });
        let min = CIRCLE_MIN[s.circle];
        let mag = self.pl.skills[MAGERY];
        let chance = ((mag - min + 200) as f32 / 400.0).clamp(0.0, 1.0);
        self.gain(MAGERY, mag < min + 450);
        if !self.rng.chance(chance) {
            self.pm().mana -= mana / 2;
            let (x, y) = (self.ents[0].x, self.ents[0].y);
            self.fx.push(Fx {
                kind: FX_FIZZLE,
                x0: x,
                y0: y,
                x1: x,
                y1: y,
                tgt: 0,
                t: 0.0,
                dur: 0.6,
                dmg: 0,
                by_player: true,
            });
            self.msg("The spell fizzles.", C_WARN);
            self.hud_ver += 1;
            return;
        }
        self.pm().mana -= mana;
        if self.travel_spell(sp) {
            self.hud_ver += 1;
            return;
        }
        let scale = 0.7 + self.pl.sk(MAGERY) / 100.0 * 0.6;
        let amt = (self.rng.range(s.amt.0, s.amt.1) as f32 * scale).round() as i32;
        if s.hostile {
            if ti == 0 {
                self.msg("Thou canst not target thyself with that.", C_WARN);
                return;
            }
            if let EK::Npc(_) = self.ents[ti].k {
                self.msg("Thou canst not harm the townsfolk.", C_WARN);
                return;
            }
            self.enter_war();
            self.spell_fx(s.fx, 0, ti, amt, true);
        } else if s.id == "cure" {
            self.cure_spell(ti);
        } else {
            let e = &mut self.ents[ti];
            let healed = amt.min(e.mhp - e.hp);
            e.hp += healed;
            let (x, y) = (e.x, e.y);
            self.fx.push(Fx {
                kind: FX_HEAL,
                x0: x,
                y0: y,
                x1: x,
                y1: y,
                tgt: 0,
                t: 0.0,
                dur: 0.8,
                dmg: 0,
                by_player: true,
            });
            self.float(x, y, &format!("+{}", healed), 0x70ff90ff);
        }
        self.hud_ver += 1;
    }

    // ------------------------------------------------------------ healing
    pub fn bandage(&mut self) {
        if self.pl.ghost {
            return;
        }
        if matches!(self.pl.action, Action::Bandage { .. }) {
            self.msg("Thou art already applying a bandage.", C_WARN);
            return;
        }
        // unhurt, the bandage goes to a hurt pet beside the player
        self.pl.bandage_pet = None;
        if self.ents[0].hp >= self.ents[0].mhp {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            let pet = self
                .ents
                .iter()
                .find(|e| !e.dead && e.pet != 0 && e.hp < e.mhp && e.dist(px, py) <= 2.5)
                .map(|e| e.id);
            match pet {
                Some(id) => self.pl.bandage_pet = Some(id),
                None => {
                    self.msg("Thou art not hurt.", C_SYS);
                    return;
                }
            }
        }
        if !self.pl.take(item_idx("bandage"), 1) {
            self.msg("Thou hast no bandages.", C_WARN);
            return;
        }
        let t = (4.5 - self.pl.dex as f32 / 40.0).max(2.0);
        self.pl.action = Action::Bandage { t };
        self.msg("You begin applying the bandages.", C_SYS);
        self.touch_ui();
    }
    fn finish_bandage(&mut self) {
        let s = self.pl.sk(HEALING);
        self.gain(HEALING, true);
        if !self.rng.chance(0.55 + s / 220.0) {
            self.msg("Your fingers slip!", C_WARN);
            return;
        }
        let amt = self
            .rng
            .range((s / 5.0 + 3.0) as i32, (s / 2.5 + 6.0) as i32);
        // a pet bound up, if it is still beside the player
        if let Some(id) = self.pl.bandage_pet.take() {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            if let Some(i) = self
                .find(id)
                .filter(|&i| !self.ents[i].dead && self.ents[i].dist(px, py) <= 3.0)
            {
                let e = &mut self.ents[i];
                let healed = amt.min(e.mhp - e.hp);
                e.hp += healed;
                let (x, y, nm) = (e.x, e.y, e.name.clone());
                self.float(x, y, &format!("+{}", healed), 0x70ff90ff);
                self.msg(&format!("You bind {nm}'s wounds."), C_GOOD);
            } else {
                self.msg("The beast has wandered off.", C_WARN);
            }
            return;
        }
        let p = self.pm();
        let healed = amt.min(p.mhp - p.hp);
        p.hp += healed;
        let (x, y) = (p.x, p.y);
        self.float(x, y, &format!("+{}", healed), 0x70ff90ff);
        self.msg("You finish applying the bandages.", C_GOOD);
        self.hud_ver += 1;
    }
    /// A forge, a campfire or a hearth within reach.
    pub fn near_fire(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        (y - 2..=y + 2).any(|yy| {
            (x - 2..=x + 2).any(|xx| {
                matches!(
                    self.map.obj(xx, yy),
                    O_FORGE | O_FIRE | O_HEARTH | O_FIREPLACE | O_STOVE
                )
            })
        })
    }

    /// Cook a raw fish over the fire: Cooking decides whether it comes off
    /// done or burnt.
    fn cook_fish(&mut self) {
        let raw = item_idx("fish");
        if !self.pl.take(raw, 1) {
            return;
        }
        let sk = self.pl.sk(COOKING);
        let chance = (0.5 + sk / 200.0).min(0.98);
        self.gain(COOKING, true);
        // the sizzle
        self.sfx_me(sfx::S_HISS);
        if self.rng.chance(chance) {
            self.pl.add(Item::new(item_idx("cookedfish"), 1));
            self.msg("You cook the fish over the fire.", C_GOOD);
        } else {
            self.msg("You burn the fish to a cinder.", C_WARN);
        }
        self.touch_ui();
    }

    pub fn drink_potion(&mut self) {
        if self.pl.ghost {
            return;
        }
        if self.pl.potion_cd > 0.0 {
            self.msg("Thou must wait before drinking another potion.", C_WARN);
            return;
        }
        if !self.pl.take(item_idx("healpotion"), 1) {
            self.msg("Thou hast no heal potions.", C_WARN);
            return;
        }
        self.pl.potion_cd = 8.0;
        self.sfx_me(sfx::S_GULP);
        let amt = self.rng.range(18, 30);
        let p = self.pm();
        let healed = amt.min(p.mhp - p.hp);
        p.hp += healed;
        let (x, y) = (p.x, p.y);
        self.float(x, y, &format!("+{}", healed), 0x70ff90ff);
        self.touch_ui();
    }

    /// What one of trade `v` has to say, whose post is at (hx, hy): what is
    /// said in that land, or failing that what all of that trade say.
    pub fn chatter_of(&self, v: usize, hx: i32, hy: i32) -> &'static [&'static str] {
        // (half the time, whose town it is: `powers.rs`)
        if v == V_FOLK && (self.clock as usize / 4 + hx as usize) % 2 == 0 {
            if let Some(says) = self.sworn_chatter(hx, hy) {
                return says;
            }
        }
        if self.map.in_astra(hx, hy) && !star_folk(v).2.is_empty() {
            return star_folk(v).2;
        }
        empire_folk(&self.map, v, hx, hy)
            .map(|f| f.2)
            .filter(|says| !says.is_empty())
            .unwrap_or(VENDORS[v].chatter)
    }
    // ------------------------------------------------------------ interaction
    pub fn arrive(&mut self, pend: Pending) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        match pend {
            Pending::Talk(id) => {
                if let Some(i) = self.find(id) {
                    if self.ents[i].dist(px, py) <= 3.0 {
                        self.reveal("You step out of hiding to speak.");
                        // they speak their line aloud, over their head, as in Pagan
                        let woken = self.wake(i);
                        if let EK::Npc(v) = self.ents[i].k {
                            let (hx, hy) = self.ents[i].home;
                            let ch = self.chatter_of(v, hx, hy);
                            // a teller with a tale under way speaks of it
                            // (where to go, how many yet), not of the weather:
                            // the window's own words are not shown to the living
                            let (tale, _) = self.quest_talk(i, v);
                            let mut own = self.info(i).map_or(vec![], |f| f.says.clone());
                            if let Some((lines, _)) = (self.dance_talk(id))
                                .or_else(|| self.lamp_talk(id))
                                .or_else(|| self.fair_talk(id))
                                .or_else(|| self.witch_talk(id))
                            {
                                own = lines;
                            } else if let Some(l) = self.child_says(id) {
                                own = vec![l.to_string()];
                            } else if let Some(l) = self.thief_says(id) {
                                own = vec![l];
                            } else if let Some(l) = self.lost_says(id) {
                                own = vec![l];
                            } else if let Some((lines, _)) = self.cargo_talk(id) {
                                let all: Vec<&str> = lines.iter().map(|l| unquote(l)).collect();
                                own = vec![all.join(" ")];
                            } else if own.is_empty() && self.clock as i64 / 4 % 2 == 0 {
                                // (every other time, what troubles the town)
                                let (x, y) = self.ents[i].home;
                                if let Some(t) = self.map.trade_town(x, y) {
                                    let e = &self.sim.economy;
                                    own = e.troubles.iter().filter_map(|x| x.said_in(t)).collect();
                                    own.extend(e.purse_talk(t).map(String::from));
                                    // (and what their council is about: `economy/council.rs`)
                                    own.extend(e.council_said(t).map(String::from));
                                    own.extend(e.polity_said(t));
                                }
                            }
                            if self.at_large(i) {
                                own.extend(self.life_says(i).into_iter().flat_map(|s| [s.clone(), s]));
                            }
                            if let Some(l) = woken {
                                self.ents[i].talk(l, 0xf0ead8ff);
                            } else if self.throne_who(i).is_some() || self.moss.ents.contains(&id) {
                                // (what they say is in the window, under their picture)
                            } else if self.reciting(id) {
                                // a verse is not broken off to say good day
                            } else if !self.pl.ghost && !tale.is_empty() {
                                let line = tale.join(" ");
                                self.ents[i].talk(unquote(&line), 0xf0ead8ff);
                            } else if let Some(line) = self.heart_says(i).filter(|_| !self.pl.ghost)
                            {
                                // (what they think of one comes first)
                                self.ents[i].talk(line, 0xf0ead8ff);
                            } else if !self.pl.ghost && !own.is_empty() {
                                let line = &own[(self.clock as usize / 4) % own.len()];
                                self.ents[i].talk(unquote(line), 0xf0ead8ff);
                            } else if !self.pl.ghost && !ch.is_empty() {
                                let line = ch[(self.clock as usize / 4) % ch.len()];
                                self.ents[i].talk(line, 0xf0ead8ff);
                            }
                        }
                        self.win = Win::Ctx(id);
                        self.tale_greet(i);
                        self.touch_ui();
                    }
                }
            }
            Pending::Loot(id) => {
                if let Some(c) = self.corpses.iter().find(|c| c.id == id) {
                    if ((c.x as f32 - px).abs()).max((c.y as f32 - py).abs()) <= 1.6 {
                        if self.locked(id).is_some() {
                            self.start_pick(id);
                        } else {
                            self.win = Win::Loot(id);
                            self.touch_ui();
                        }
                    }
                }
            }
            Pending::Gather(s, x, y) => self.start_gather(s, x, y),
            Pending::Use(x, y) => self.quest_use(x, y),
            Pending::Station(o, _, _) => {
                if o == O_GAMEBOARD {
                    self.sit_to_lines();
                } else if o == O_EASEL {
                    self.open_library();
                } else if o == O_SHELF {
                    self.open_shelf();
                } else if o == O_HATCH {
                    self.open_hatch();
                } else if o == O_DEEPDOOR {
                    self.take_deep_door();
                } else if o == O_CHEST {
                    self.open_strongbox();
                } else if o == O_RUIN {
                    self.smash_idol();
                } else if o == O_ANVIL {
                    self.win = Win::Craft;
                } else {
                    self.smelt();
                }
                self.touch_ui();
            }
            Pending::Mount(id) => {
                if let Some(i) = self.find(id) {
                    self.mount(i);
                }
            }
            Pending::Land(x, y) => self.land(x, y),
            Pending::Light(id) => self.light_keg(id),
            Pending::Ignite(x, y) => self.set_alight(x, y),
            Pending::Lift(id) => self.lift(id),
            Pending::Board(id) => self.board(id),
            Pending::Fill(x, y) => self.fill_bucket(x, y),
            Pending::Douse(x, y) => self.throw_water(x, y),
            Pending::Ankh(_, _) => {
                if self.pl.ghost {
                    self.win = Win::Res;
                    self.touch_ui();
                } else {
                    self.win = Win::Shrine;
                    self.touch_ui();
                }
            }
            Pending::None => {}
        }
    }

    pub fn walk_to(&mut self, x: i32, y: i32, range: i32) -> bool {
        let (sx, sy) = self.ents[0]
            .path
            .first()
            .copied()
            .unwrap_or(self.ents[0].tile());
        let w = self.walker(0);
        if let Some(mut path) = self.map.find_path_as(sx, sy, x, y, range, w) {
            if let Some(&f) = self.ents[0].path.first() {
                path.insert(0, f);
            }
            self.dest = path.last().copied();
            self.ents[0].path = path;
            // a new way, not the one held from before a fall
            self.pl.held.clear();
            true
        } else {
            false
        }
    }

    /// A tool taken up: its target cursor, as in Ultima.
    pub fn aim_tool(&mut self, skill: usize) {
        if self.pl.ghost {
            return;
        }
        self.pl.targeting = -1;
        self.pl.tool_target = Some(skill);
        self.msg(
            match skill {
                LUMBER => "Which tree wilt thou chop?",
                MINING => "Where wilt thou dig?",
                _ => "Where wilt thou fish?",
            },
            C_SYS,
        );
        self.hud_ver += 1;
    }

    /// The tool's target tapped at (tx, ty): the tree, rock or water there
    /// (or just behind it, for tall things), walked to and worked.
    pub fn tool_on(&mut self, skill: usize, tx: i32, ty: i32) {
        self.hud_ver += 1;
        if self.pl.ghost {
            return;
        }
        let fits = |g: &Game, x: i32, y: i32| match skill {
            LUMBER => g.map.obj(x, y) == O_TREE,
            MINING => g.map.tile(x, y) == T_MOUNT || g.map.obj(x, y) == O_VEIN,
            _ => g.map.tile(x, y) == T_WATER,
        };
        let probe = [(tx, ty), (tx + 1, ty + 1), (tx + 1, ty), (tx, ty + 1)];
        let Some(&(x, y)) = probe.iter().find(|&&(x, y)| fits(self, x, y)) else {
            self.msg(
                match skill {
                    LUMBER => "That is not a tree.",
                    MINING => "There is no rock there to mine.",
                    _ => "That is not water.",
                },
                C_WARN,
            );
            return;
        };
        self.cancel_activity();
        let (px, py) = self.ents[0].tile();
        let reach = if skill == FISHING { 4 } else { 1 };
        if (px - x).abs().max((py - y).abs()) <= reach && self.ents[0].path.is_empty() {
            self.start_gather(skill, x, y);
        } else if self.walk_to(x, y, if skill == FISHING { 3 } else { 1 }) {
            self.pl.pending = Pending::Gather(skill, x, y);
        }
    }

    pub fn start_gather(&mut self, skill: usize, x: i32, y: i32) {
        if self.pl.ghost {
            return;
        }
        if !self.pl.has_tool(skill) {
            let tool = match skill {
                MINING => "a pickaxe",
                LUMBER => "a hatchet",
                _ => "a fishing pole",
            };
            self.msg(&format!("Thou needest {} for that.", tool), C_WARN);
            return;
        }
        let i = idx(x, y);
        if skill != FISHING && self.map.res[i] == 0 {
            let s = if skill == MINING {
                "There is no metal here to mine."
            } else {
                "There's not enough wood here to harvest."
            };
            self.msg(s, C_WARN);
            return;
        }
        let t = if skill == FISHING { 3.0 } else { 1.8 };
        self.pl.action = Action::Gather { skill, x, y, t };
        self.sfx(Self::gather_sound(skill), x as f32, y as f32);
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let sdx = (x - y) as f32 - (px - py);
        if sdx.abs() > 0.05 {
            self.ents[0].anim.face = sdx.signum();
        }
        self.ents[0].dir8 = dir8_of(x as f32 - px, y as f32 - py);
        self.ents[0].anim.atk = 1.0;
        self.hud_ver += 1;
    }

    fn gather_sound(skill: usize) -> u8 {
        match skill {
            LUMBER => sfx::S_CHOP,
            MINING => sfx::S_MINE,
            _ => sfx::S_SPLASH,
        }
    }

    fn do_gather(&mut self, skill: usize, x: i32, y: i32) {
        // the deep veins have their own metals (`game/dolgrim.rs`)
        if skill == MINING && self.mine_vein(x, y) {
            return;
        }
        let s = self.pl.sk(skill);
        let chance = ((s + 35.0) / 100.0).clamp(0.15, 0.98);
        self.gain(skill, true);
        let i = idx(x, y);
        let ok = self.rng.chance(chance);
        match skill {
            MINING => {
                if ok {
                    let n = self.rng.range(1, 2) as u32;
                    self.pl.add(Item::new(item_idx("ore"), n));
                    self.map.res[i] = self.map.res[i].saturating_sub(n as u8);
                    self.msg(
                        &format!(
                            "You dig some iron ore and put it in your backpack. ({})",
                            self.pl.count(item_idx("ore"))
                        ),
                        C_SYS,
                    );
                    if s >= 50.0 && self.rng.chance(0.02) {
                        let g = *self.rng.pick(&GEMS);
                        self.pl.add(Item::new(item_idx(g), 1));
                        self.msg(&format!("You found a {}!", ITEMS[item_idx(g)].name), C_GOLD);
                    }
                } else {
                    self.msg(
                        "You loosen some rocks but fail to find any usable ore.",
                        C_SYS,
                    );
                }
            }
            LUMBER => {
                if ok {
                    let n = self.rng.range(1, 3) as u32;
                    self.pl.add(Item::new(item_idx("logs"), n));
                    self.map.res[i] = self.map.res[i].saturating_sub(n as u8);
                    self.msg(
                        &format!(
                            "You put some logs into your backpack. ({})",
                            self.pl.count(item_idx("logs"))
                        ),
                        C_SYS,
                    );
                } else {
                    self.msg(
                        "You hack at the tree for a while, but fail to produce any usable wood.",
                        C_SYS,
                    );
                }
            }
            _ => {
                if ok {
                    if s >= 40.0 && self.rng.chance(0.015) {
                        let g = *self.rng.pick(&GEMS);
                        self.pl.add(Item::new(item_idx(g), 1));
                        self.msg(
                            &format!("You fish up a shimmering {}!", ITEMS[item_idx(g)].name),
                            C_GOLD,
                        );
                    } else if s >= 50.0 && self.rng.chance(0.012 + (s - 50.0) / 4000.0) {
                        // a stoppered bottle, and a map rolled up inside it
                        // (`game/treasure.rs`)
                        self.pl.add(Item::new(item_idx("tmap"), 1));
                        self.msg(
                            "You fish up a stoppered bottle. Inside, rolled tight, is a tattered map!",
                            C_GOLD,
                        );
                    } else if self.rng.chance(0.02) {
                        self.msg("You fish up an old boot. You throw it back.", C_SYS);
                    } else {
                        self.pl.add(Item::new(item_idx("fish"), 1));
                        self.msg("You pull out a nice fish!", C_SYS);
                    }
                } else {
                    self.msg("You fish a while, but fail to catch anything.", C_SYS);
                }
            }
        }
        if skill != FISHING && self.map.res[i] == 0 {
            self.map.regrow.push((i, 300.0));
            let s = if skill == MINING {
                "There is no metal here to mine."
            } else {
                "There's not enough wood here to harvest."
            };
            self.msg(s, C_SYS);
        } else {
            // keep working automatically
            self.start_gather(skill, x, y);
        }
        if self.win == Win::Pack {
            self.ui_ver += 1;
        }
    }

    pub fn near_obj(&self, o: u8, r: i32) -> bool {
        let (x, y) = self.ents[0].tile();
        for yy in y - r..=y + r {
            for xx in x - r..=x + r {
                if self.map.obj(xx, yy) == o {
                    return true;
                }
            }
        }
        false
    }

    pub fn smelt(&mut self) {
        if !self.near_obj(O_FORGE, 2) {
            self.msg("Thou must be near a forge to smelt ore.", C_WARN);
            return;
        }
        let deep = self.smelt_deep_ores();
        for line in &deep {
            self.msg(&format!("You smelt {line}."), C_SYS);
        }
        let ore = self.pl.count(item_idx("ore"));
        if ore == 0 {
            if deep.is_empty() {
                self.msg("Thou hast no ore to smelt.", C_WARN);
            }
            self.touch_ui();
            return;
        }
        self.pl.take(item_idx("ore"), ore);
        let mut ingots = 0;
        for k in 0..ore {
            let s = self.pl.sk(MINING);
            if self.rng.chance(((s + 50.0) / 100.0).min(1.0)) {
                ingots += 1;
            }
            if k < 6 {
                self.gain(MINING, true);
            }
        }
        if ingots > 0 {
            self.pl.add(Item::new(item_idx("ingot"), ingots));
        }
        self.msg(
            &format!("You smelt {} ore into {} iron ingots.", ore, ingots),
            C_SYS,
        );
        self.touch_ui();
    }

    pub fn craft(&mut self, id: &str) {
        let Some(&(_, ing, min)) = RECIPES.iter().find(|r| r.0 == id) else {
            return;
        };
        if !self.near_obj(O_ANVIL, 2) {
            self.msg("Thou must be near an anvil to do that.", C_WARN);
            return;
        }
        if !self.pl.has_tool(SMITHING) {
            self.msg("Thou needest a smith's hammer.", C_WARN);
            return;
        }
        let metal = recipe_metal(id);
        let ingot = item_idx(metal);
        if self.pl.count(ingot) < ing {
            self.msg(
                &format!("Thou dost not have enough {}s.", ITEMS[ingot].name),
                C_WARN,
            );
            return;
        }
        let sk = self.pl.skills[SMITHING];
        let chance = ((sk - min + 250) as f32 / 500.0).clamp(0.0, 1.0);
        self.gain(SMITHING, sk < min + 500);
        if !self.rng.chance(chance) {
            self.pl.take(ingot, ing / 2);
            self.msg(
                "You failed to create the item, and some of your materials are lost.",
                C_WARN,
            );
            self.touch_ui();
            return;
        }
        self.pl.take(ingot, ing);
        let exc = self
            .rng
            .chance(((sk - min - 300) as f32 / 1000.0).clamp(0.0, 0.4));
        let mut it = Item::new(item_idx(id), 1);
        it.exc = exc;
        let label = it.label();
        self.pl.add(it);
        if exc {
            self.msg(
                &format!(
                    "You create an exceptional quality {}.",
                    ITEMS[item_idx(id)].name
                ),
                C_GOLD,
            );
        } else {
            self.msg(
                &format!(
                    "You create the item and put it in your backpack: {}.",
                    label
                ),
                C_SYS,
            );
        }
        self.touch_ui();
    }

    pub fn use_item(&mut self, k: usize) {
        if k >= self.pl.pack.len() {
            return;
        }
        let d = self.pl.pack[k].def();
        if d.id == "lantern" {
            self.toggle_lamp();
            return;
        }
        if d.id == "torch" {
            self.use_torch();
            return;
        }
        if d.id == "bucket" {
            self.use_bucket();
            return;
        }
        // a hatchet or a fishing pole: a target cursor, as in Ultima (the
        // pickaxe too, below, once it is not for digging up a map's chest
        // or a grave)
        if d.tool == LUMBER as i32 || d.tool == FISHING as i32 {
            // (a hatchet is taken in hand first)
            if d.k == K::Weapon {
                self.equip(k);
            }
            self.aim_tool(d.tool as usize);
            return;
        }
        if d.id == "tmap" {
            self.read_map();
            return;
        }
        if d.id == "herbs" {
            self.sort_herbs();
            return;
        }
        if d.id == "deed" {
            self.use_deed();
            return;
        }
        if d.id == "mortar" {
            self.win = Win::Alchemy;
            self.touch_ui();
            return;
        }
        if d.id == "boat" {
            self.launch_boat();
            return;
        }
        if d.id == "lute" || d.id == "drum" {
            self.start_play(d.id);
            return;
        }
        if d.id == "littlebell" {
            self.ring_little();
            return;
        }
        if d.id == "scissors" {
            self.shear();
            return;
        }
        if d.id == "logs" {
            self.kindle();
            return;
        }
        if d.id == "saw" {
            self.win = Win::Joinery;
            self.touch_ui();
            return;
        }
        if d.id.starts_with("f_") {
            let id = d.id;
            self.set_down(id);
            return;
        }
        if d.id == "scribepen" {
            self.win = Win::Scribe;
            self.touch_ui();
            return;
        }
        if d.id == "sewingkit" {
            self.win = Win::Tailor;
            self.touch_ui();
            return;
        }
        if d.id == "fletchkit" {
            self.win = Win::Fletch;
            self.touch_ui();
            return;
        }
        // a pickaxe used on the spot a map shows digs there
        if d.id == "pickaxe" && self.at_treasure() {
            self.dig_treasure();
            return;
        }
        // and beside a grave, breaks it open (`graves.rs`)
        if d.id == "pickaxe" && self.grave_near().is_some() {
            self.rob_grave();
            return;
        }
        if d.tool == MINING as i32 {
            self.aim_tool(MINING);
            return;
        }
        match d.k {
            K::Weapon | K::Armor | K::Shield => self.equip(k),
            K::Book => {
                self.win = Win::Spells;
                self.touch_ui();
            }
            K::Scroll => {
                if !self.pl.has_book() {
                    self.msg("Thou needest a spellbook to inscribe this scroll.", C_WARN);
                    return;
                }
                let sp = d.spell as usize;
                if self.pl.spells & (1 << sp) != 0 {
                    self.msg("That spell is already in thy spellbook.", C_WARN);
                    return;
                }
                self.pl.take(self.pl.pack[k].id, 1);
                self.pl.spells |= 1 << sp;
                self.msg(
                    &format!("{} has been added to thy spellbook.", SPELLS[sp].name),
                    C_GOOD,
                );
                self.touch_ui();
            }
            K::Consumable => match d.id {
                "bandage" => self.bandage(),
                "healpotion" => self.drink_potion(),
                "manapotion" => self.drink_mana(),
                "nightsight" => self.drink_nightsight(),
                "greaterheal" => self.drink_greater(),
                "unseen" => self.drink_unseen(),
                "foresight" => self.drink_foresight(),
                id @ ("strength" | "swiftness" | "stoneskin" | "silvertongue") => {
                    self.drink_tonic(id)
                }
                "emberspice" => self.taste_spice(),
                "curepotion" => self.drink_cure(),
                "gravedust" => self.use_grave_dust(),
                "banelure" => self.burn_lure(),
                "poisonpotion" => self.coat_blade(),
                "explopotion" => self.use_flask(),
                "powderkeg" => self.set_down_keg(),
                "oil" => self.pour_oil(),
                // by a fire, raw fish is cooked; away from one, eaten raw
                "fish" if self.near_fire() => self.cook_fish(),
                "fish" => {
                    let id = self.pl.pack[k].id;
                    self.pl.take(id, 1);
                    let p = self.pm();
                    p.hp = (p.hp + 3).min(p.mhp);
                    self.msg("You eat the fish. Not bad, if a little raw.", C_SYS);
                    self.touch_ui();
                }
                "cookedfish" => {
                    let id = self.pl.pack[k].id;
                    self.pl.take(id, 1);
                    let heal = 10 + self.pl.skills[COOKING] / 100;
                    let p = self.pm();
                    let healed = heal.min(p.mhp - p.hp);
                    p.hp += healed;
                    let (x, y) = (p.x, p.y);
                    if healed > 0 {
                        self.float(x, y, &format!("+{healed}"), 0x70ff90ff);
                    }
                    self.msg("You eat the fish, hot and crisp-skinned.", C_SYS);
                    self.touch_ui();
                }
                "ale" | "bread" | "wine" | "waybread" | "moonpetal" | "rosetea" | "coconut"
                | "tea" | "mooncake" | "gingerbread" => {
                    let id = self.pl.pack[k].id;
                    self.pl.take(id, 1);
                    let (hp, line) = match d.id {
                        "ale" => (2, "You drain the tankard. The world seems a little warmer."),
                        // Greyveil's red (`world/monastery.rs`)
                        "wine" => (
                            4,
                            *self.rng.pick(&[
                                "You drink the Greyveil red. It tastes of the mountain, and of something under the mountain.",
                                "The wine is dark and warm. For a moment you hear a bell, very far off.",
                                "You drink. The shadows lean a little closer, as if to listen.",
                                "A fine red. You feel you have forgotten something, and do not mind.",
                            ]),
                        ),
                        "waybread" => (25, "You unfold the leaf and eat. One bite would do; you have two. The road seems shorter."),
                        "tea" => (6, "You shave a little from the brick into hot water. The day comes into focus."),
                        "gingerbread" => (14, "You begin with the feet, so that he cannot run. Ginger, honey, and a little pepper."),
                        "mooncake" => (18, "Lotus paste, and the yolk of an egg in the middle of it like a moon. You will not need supper."),
                        "coconut" => (15, "Cold and sweet, though it has lain in the sun all day. How do they do it?"),
                        "moonpetal" => (0, "The petal melts on your tongue like snow, and something behind your eyes grows clear."),
                        "rosetea" => (12, "Hot, sweet, and a little like smoke. Whatever ailed you thinks better of it."),
                        _ => (6, "You eat the bread. Dense, dark and filling."),
                    };
                    let (petal, tea) = (d.id == "moonpetal", d.id == "rosetea");
                    if d.id == "tea" {
                        self.ents[0].mana = (self.ents[0].mana + 12).min(self.ents[0].mmana);
                    }
                    let p = self.pm();
                    p.hp = (p.hp + hp).min(p.mhp);
                    // the Moonwell's flower clears the head, the desert's the blood
                    if petal {
                        p.mana = (p.mana + 25).min(p.mmana);
                    }
                    if tea {
                        p.combat.poison = 0;
                    }
                    self.msg(line, C_SYS);
                    self.touch_ui();
                }
                _ => {}
            },
            K::Tool => {
                let s = match d.tool as usize {
                    FISHING => "Where wilt thou fish?",
                    SMITHING => "Tap an anvil to craft, or a forge to smelt ore.",
                    _ => "Tap something to use this on.",
                };
                self.msg(s, C_SYS);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ screen helpers
    pub fn to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        let ix = (x - y) * 32.0;
        let iy = (x + y) * 16.0;
        (
            (ix - self.camx) * self.zoom + self.w / 2.0,
            (iy - self.camy) * self.zoom + self.h / 2.0,
        )
    }
    /// screen position of a point standing `h` levels above level 0
    pub fn scr_h(&self, x: f32, y: f32, h: f32) -> (f32, f32) {
        let (a, b) = self.to_screen(x, y);
        (a, b - h * crate::render::LH * self.zoom)
    }
    /// the ground point under a screen position, allowing for raised ground
    pub fn to_world_ground(&self, sx: f32, sy: f32) -> (f32, f32) {
        // (the peaks of the ranges stand a dozen levels up)
        for h in (0..=14).rev() {
            let (wx, wy) = self.to_world(sx, sy + h as f32 * crate::render::LH * self.zoom);
            let (tx, ty) = (wx.round() as i32, wy.round() as i32);
            if (self.map.surface(tx, ty) - h as f32).abs() < 0.6 {
                return (wx, wy);
            }
        }
        self.to_world(sx, sy)
    }
    pub fn to_world(&self, sx: f32, sy: f32) -> (f32, f32) {
        let ix = (sx - self.w / 2.0) / self.zoom + self.camx;
        let iy = (sy - self.h / 2.0) / self.zoom + self.camy;
        ((ix / 32.0 + iy / 16.0) / 2.0, (iy / 16.0 - ix / 32.0) / 2.0)
    }

    /// handle a tap at screen coords
    // ------------------------------------------------------------ horses
    pub fn is_horse(&self, i: usize) -> bool {
        self.is_horse_ent(&self.ents[i])
    }
    pub fn is_horse_ent(&self, e: &Ent) -> bool {
        matches!(e.k, EK::Mon(m) if MONS[m].id == "horse")
    }
    #[cfg(test)]
    pub fn damage_player_for_test(&mut self, dmg: i32) {
        // armour and parrying aside, deal exactly this much
        self.pl.armor = None;
        self.pl.shield = None;
        self.damage_player(dmg);
    }
    /// the player's horse while it stands in the world (not while ridden)
    pub fn my_horse(&self) -> Option<usize> {
        self.ents.iter().position(|e| e.tame() == 1 && !e.dead)
    }
    /// Put a horse in the world; returns its index.
    pub fn spawn_horse(&mut self, x: i32, y: i32, name: &str, coat: u8) -> usize {
        let id = self.nid();
        let mi = mon_idx("horse");
        let mut e = Ent::new(id, EK::Mon(mi), name.to_string(), x, y, MONS[mi].hp);
        e.horse = Some(Horse { tame: 1, coat });
        e.ai_t = self.rng.f() * 2.0;
        self.ents.push(e);
        self.ents.len() - 1
    }
    /// a free tile next to (x, y) for a horse to stand on, or (x, y) itself
    fn beside(&self, x: i32, y: i32) -> (i32, i32) {
        for &(dx, dy) in DIRS.iter() {
            if self.map.can_step(x, y, dx, dy) && !self.occupied(x + dx, y + dy, usize::MAX) {
                return (x + dx, y + dy);
            }
        }
        (x, y)
    }
    /// The stablemaster leads out a newly bought horse.
    pub fn lead_out_horse(&mut self, coat: u8) {
        let name =
            HORSE_NAMES[self.rng.range(0, HORSE_NAMES.len() as i32 - 1) as usize].to_string();
        self.pl.horse = Some(Steed {
            name: name.clone(),
            coat,
            elephant: false,
            mammoth: false,
        });
        self.pl.riding = false;
        let (px, py) = self.ents[0].tile();
        let (x, y) = self.beside(px, py);
        self.spawn_horse(x, y, &name, coat);
        self.msg(
            &format!("The stablemaster leads out {name}. Tap thy horse to mount; tap thyself to get down."),
            C_GOOD,
        );
    }
    /// Walk up to the player's horse (at `i`) and get on it.
    fn approach_horse(&mut self, i: usize) {
        if self.pl.sailing {
            self.msg("Land first.", C_SYS);
            return;
        }
        if self.pl.ghost {
            let w = self.steed_word();
            self.msg(&format!("Thy {w} shies from thy spirit."), C_WARN);
            return;
        }
        let id = self.ents[i].id;
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) <= 1.8 {
            self.ents[0].path.truncate(1);
            self.pl.pending = Pending::Mount(id);
            return;
        }
        let (x, y) = self.ents[i].tile();
        if self.walk_to(x, y, 1) {
            self.pl.pending = Pending::Mount(id);
        } else {
            let w = self.steed_word();
            self.msg(&format!("Thou canst not reach thy {w}."), C_WARN);
        }
    }
    /// Get on the player's horse at `i`: it leaves the world and carries them.
    pub fn mount(&mut self, i: usize) {
        if self.ents[i].tame() != 1 || self.pl.riding {
            return;
        }
        if self.pl.ghost {
            let w = self.steed_word();
            self.msg(&format!("Thy {w} shies from thy spirit."), C_WARN);
            return;
        }
        if self.ents[0].down_t > 0.0 {
            return;
        }
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 1.8 {
            let w = self.steed_word();
            self.msg(&format!("Thy {w} is too far away."), C_WARN);
            return;
        }
        let h = self.ents.remove(i);
        let p = &mut self.ents[0];
        // swing up into the saddle where the horse stands, facing its way
        if p.path.is_empty() {
            p.x = h.x.round();
            p.y = h.y.round();
        }
        p.dir8 = h.dir8;
        p.anim.vdir = h.dir8;
        self.pl.riding = true;
        self.pl.blocking = false;
        if self.on_elephant() {
            self.msg(&format!("You climb up onto {}'s neck.", h.name), C_SYS);
        } else {
            self.msg(&format!("You mount {}.", h.name), C_SYS);
        }
        self.touch_ui();
    }
    /// Get down: the horse stands where the rider was.
    pub fn dismount(&mut self) {
        if !self.pl.riding {
            return;
        }
        self.pl.riding = false;
        let Some(st) = self.pl.horse.clone() else {
            return;
        };
        let (x, y) = self.ents[0].tile();
        let dir = self.ents[0].dir8;
        let i = self.spawn_steed(x, y, &st);
        self.ents[i].dir8 = dir;
        self.ents[i].anim.vdir = dir;
        self.ents[i].ai_t = 2.0;
        // step off to the side, as a rider does
        let (bx, by) = self.beside(x, y);
        if (bx, by) != (x, y) && self.ents[0].path.is_empty() {
            self.ents[0].path.push((bx, by));
        }
        self.msg(&format!("You climb down from {}.", st.name), C_SYS);
        self.touch_ui();
    }
    /// Mount or dismount (the E key): get down, or go to the horse and get on.
    pub fn ride(&mut self) {
        // a carriage: get down from it, or up into one close by
        if self.pl.driving.is_some() {
            self.alight_car(false);
            return;
        }
        if !self.pl.riding {
            let (px, py) = (self.ents[0].x, self.ents[0].y);
            let near = self
                .garage
                .cars
                .iter()
                .filter(|c| c.lost.is_none())
                .map(|c| (c.id, (c.x - px).hypot(c.y - py)))
                .filter(|&(_, d)| d < 2.6)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((id, _)) = near {
                self.board(id);
                return;
            }
        }
        if self.pl.riding {
            self.dismount();
            return;
        }
        let Some(i) = self.my_horse() else {
            if self.pl.horse.is_some() {
                let w = self.steed_word();
                self.msg(&format!("Thy {w} is nowhere near."), C_WARN);
            } else {
                self.msg(
                    "Thou hast no horse. The stablemaster east of town sells them.",
                    C_SYS,
                );
            }
            return;
        };
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 24.0 {
            let m = if self.on_mammoth() {
                "Thy mammoth is too far away. Ulfa, at Hargath's gate, can fetch her."
            } else if self.on_elephant() {
                "Thy elephant is too far away. The mahout in Suryagarh can fetch it."
            } else {
                "Thy horse is too far away. The stablemaster can fetch it."
            };
            self.msg(m, C_WARN);
            return;
        }
        self.cancel_activity();
        self.approach_horse(i);
    }
    /// The stablemaster's lad brings the player's horse to their side.
    pub fn fetch_horse(&mut self) {
        if self.pl.riding || self.pl.horse.is_none() {
            return;
        }
        let (px, py) = self.ents[0].tile();
        let (x, y) = self.beside(px, py);
        let i = match self.my_horse() {
            Some(i) => i,
            None => {
                let st = self.pl.horse.clone().unwrap();
                self.spawn_steed(x, y, &st)
            }
        };
        let e = &mut self.ents[i];
        e.x = x as f32;
        e.y = y as f32;
        e.path.clear();
        let nm = e.name.clone();
        if self.on_mammoth() {
            self.msg(&format!("{nm} comes when she is called."), C_SYS);
        } else if self.on_elephant() {
            self.msg(&format!("The mahout's boy brings {nm} to thee."), C_SYS);
        } else {
            self.msg(&format!("A stable lad leads {nm} to thee."), C_SYS);
        }
    }
    /// A kept horse: the player's follows them about; the stablemaster's
    /// amble and graze in the paddock. Neither fights nor flees.
    fn horse_tick(&mut self, i: usize, dt: f32) {
        // an elephant ambles, and runs no faster than a man
        let speed = match (self.is_tusker(i), self.ents[i].running) {
            (true, true) => 5.4,
            (true, false) => 2.6,
            (false, true) => 7.8,
            (false, false) => 3.4,
        };
        self.move_ent(i, speed, dt);
        self.ents[i].ai_t -= dt;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pd = self.ents[i].dist(px, py);
        let comes = self.ents[i].tame() == 1 || self.calf_follows(i);
        if comes && pd > 3.0 && pd < 40.0 {
            if self.ents[i].ai_t <= 0.0 || self.ents[i].path.is_empty() {
                self.ents[i].ai_t = 0.6;
                self.ents[i].running = pd > 6.0;
                let (sx, sy) = self.ents[i]
                    .path
                    .first()
                    .copied()
                    .unwrap_or(self.ents[i].tile());
                if let Some(mut p) =
                    self.map
                        .find_path(sx, sy, px.round() as i32, py.round() as i32, 2)
                {
                    if let Some(&f) = self.ents[i].path.first() {
                        p.insert(0, f);
                    }
                    p.truncate(12);
                    self.ents[i].path = p;
                }
            }
            return;
        }
        if self.ents[i].path.is_empty() {
            self.ents[i].running = false;
        }
        if self.ents[i].ai_t > 0.0 || !self.ents[i].path.is_empty() {
            return;
        }
        // stand and graze a while, then shift a step
        self.ents[i].ai_t = 3.0 + self.rng.f() * 6.0;
        if !self.rng.chance(0.45) {
            return;
        }
        let (x, y) = self.ents[i].tile();
        let (dx, dy) = *self.rng.pick(&DIRS);
        let (nx, ny) = (x + dx, y + dy);
        let (hx, hy) = if self.ents[i].tame() >= 2 {
            self.ents[i].home
        } else {
            (px.round() as i32, py.round() as i32)
        };
        if (nx - hx).abs() <= 2
            && (ny - hy).abs() <= 2
            && self.map.can_step(x, y, dx, dy)
            && !self.occupied(nx, ny, i)
            && (nx, ny) != self.ents[0].tile()
        {
            self.ents[i].path.push((nx, ny));
        }
    }

    pub fn tap(&mut self, sx: f32, sy: f32) {
        if !self.created {
            return;
        }
        // at the controls of a carriage: drive there, or get down
        // (`carriage.rs`)
        if self.pl.driving.is_some() {
            self.tap_driving(sx, sy);
            return;
        }
        // entity hit test
        let mut best: Option<(usize, f32)> = None;
        for (i, e) in self.ents.iter().enumerate() {
            if e.dead || !self.ent_visible(e) {
                continue;
            }
            let size = self.ent_size(e);
            let (ex, ey) = self.scr_h(e.x, e.y, e.anim.vz);
            let cy = ey - 16.0 * size * self.zoom;
            let rw = (16.0 * size + 8.0) * self.zoom;
            let rh = (19.0 * size + 8.0) * self.zoom;
            let (dx, dy) = ((sx - ex).abs(), (sy - cy).abs());
            if dx < rw && dy < rh {
                // (one's own feet give way to others; so does a hut that has
                // knelt, to her who came out of it: `witches.rs`)
                let yields = match i {
                    0 => 0.6,
                    _ if e.id == self.coven.hut => 1.2,
                    _ => 0.0,
                };
                let d = dx / rw + dy / rh + yields;
                if best.map(|b| d < b.1).unwrap_or(true) {
                    best = Some((i, d));
                }
            }
        }
        // spell targeting
        if self.pl.targeting >= 0 {
            let sp = self.pl.targeting as usize;
            if let Some((i, _)) = best {
                let id = self.ents[i].id;
                if SPELLS[sp].hostile && i == 0 {
                    self.msg("Thou canst not target thyself with that.", C_WARN);
                    return;
                }
                if SPELLS[sp].hostile && (self.ents[i].tame() != 0 || self.ents[i].pet > 0) {
                    self.msg("Thou wouldst not harm a horse in a man's keeping.", C_WARN);
                    return;
                }
                self.start_cast(sp, id);
            } else {
                self.msg("Target cancelled.", C_SYS);
                self.pl.targeting = -1;
            }
            self.touch_ui();
            return;
        }
        // what is carried, thrown at whoever or wherever was tapped
        if self.pl.tool_target == Some(carry::HURL) && self.pl.carry.is_some() {
            self.pl.tool_target = None;
            let (wx, wy) = match best {
                Some((i, _)) if i != 0 => (self.ents[i].x, self.ents[i].y),
                _ => self.tap_tile(sx, sy),
            };
            self.hurl_at(wx, wy);
            return;
        }
        // the lit flask, thrown at whoever or wherever was tapped
        if self.pl.tool_target == Some(blast::THROW) {
            self.pl.tool_target = None;
            let (wx, wy) = match best {
                Some((i, _)) if i != 0 => (self.ents[i].x, self.ents[i].y),
                _ => self.tap_tile(sx, sy),
            };
            self.throw_at(wx, wy);
            self.touch_ui();
            return;
        }
        // a painting on the wall of the room: looked at from here (past the
        // shoulder of whoever stands before it)
        if !self.pl.war && best.is_none_or(|(i, d)| i == 0 || d > 0.75) {
            if let Some(k) = self.painting_at(sx, sy) {
                self.win = Win::Painting(k);
                self.touch_ui();
                return;
            }
        }
        // what a quest waits to be touched: walk up and touch it
        if !self.pl.ghost && best.is_none_or(|(i, _)| i == 0) {
            if let Some((x, y)) = self.quest_use_at(sx, sy) {
                self.cancel_activity();
                let (px, py) = self.ents[0].tile();
                if (px - x).abs().max((py - y).abs()) <= 2 {
                    self.ents[0].path.truncate(1);
                    self.pl.pending = Pending::Use(x, y);
                } else if self.walk_to(x, y, 1) {
                    self.pl.pending = Pending::Use(x, y);
                }
                return;
            }
        }
        // a powder keg: walk up and light it; a lit one, or anything else
        // loose: walk up and lift it (`carry.rs`)
        if best.is_none_or(|(i, _)| i == 0) {
            // a steam carriage: walk up and climb aboard (`carriage.rs`)
            if let Some(k) = self
                .car_at(sx, sy)
                .filter(|_| !self.pl.war || best.is_none())
            {
                self.tap_car(k);
                return;
            }
            if let Some(bi) = self.body_at(sx, sy) {
                if self.blast.bodies[bi].fuse < 0.0 {
                    self.tap_body(bi);
                    return;
                }
            }
            if let Some(bi) = self.liftable_at(sx, sy) {
                // at war with a bow, a shot at it; else lift it
                if self.bow_drawn() {
                    self.shoot_body(bi);
                } else {
                    self.tap_lift(bi);
                }
                return;
            }
        }
        if let Some((i, _)) = best {
            let id = self.ents[i].id;
            match self.ents[i].k {
                // as in Ultima Online, a rider who taps themself gets down
                EK::Player if self.pl.riding => self.dismount(),
                EK::Player => {
                    self.win = Win::Paperdoll;
                    self.touch_ui();
                }
                EK::Mon(_) if self.ents[i].tame() == 1 => {
                    self.cancel_activity();
                    self.approach_horse(i);
                }
                EK::Mon(_) if self.ents[i].tame() == mammoth::CALF => {
                    self.ents[i].talk("*toots*", 0xe8d0a8ff);
                    self.sfx_at(sfx::S_TRUMPET, i);
                }
                EK::Mon(m) if self.ents[i].tame() == 2 && MONS[m].id == "mammoth" => {
                    self.msg("She is the clan's. Ask Ulfa Long-Rope, by the yard.", C_SYS);
                }
                EK::Mon(_) if self.ents[i].tame() == 2 && self.is_tusker(i) => {
                    self.msg(
                        "That elephant is the Raja's. The mahout sells another.",
                        C_SYS,
                    );
                }
                EK::Mon(_) if self.ents[i].tame() == 2 => {
                    self.msg("That horse belongs to the stablemaster.", C_SYS);
                }
                // the player's own beast, or (at peace) a wild one that
                // might be tamed: walk up and see it (`game/pets.rs`)
                EK::Mon(_)
                    if self.ents[i].pet > 0
                        || (!self.pl.war
                            && !self.pl.ghost
                            && self.tameable(i).is_some()
                            && self.ents[i].combat.target != self.ents[0].id) =>
                {
                    self.cancel_activity();
                    let (x, y) = self.ents[i].tile();
                    if self.ents[i].dist(self.ents[0].x, self.ents[0].y) <= 3.0 {
                        self.ents[0].path.truncate(1);
                        self.pl.pending = Pending::Talk(id);
                    } else if self.walk_to(x, y, 2) {
                        self.pl.pending = Pending::Talk(id);
                    }
                    let nm = self.ents[i].name.clone();
                    self.ents[i].talk(&nm, 0xd8d0c0ff);
                }
                EK::Npc(v) => {
                    self.cancel_activity();
                    self.hail_convoy(id);
                    let whom = self.street_voice(self.post_voice(id));
                    let (x, y) = self.ents[i].tile();
                    if self.ents[i].dist(self.ents[0].x, self.ents[0].y) <= 3.0 {
                        self.ents[0].path.truncate(1);
                        self.pl.pending = Pending::Talk(whom);
                    } else if self.walk_to(x, y, 2) {
                        self.pl.pending = Pending::Talk(whom);
                    }
                    if matches!(
                        v,
                        V_GUARD | V_LORD | V_THANE | V_OLDMAGE | V_ODDFOLK | V_CASTELLAN | V_RAO
                    ) {
                        let (hx, hy) = self.ents[i].home;
                        let own = dwarf_folk(v).2;
                        let line = if self.map.in_hold(hx, hy) && !own.is_empty() {
                            *self.rng.pick(own)
                        } else if v == V_ODDFOLK && self.quests.cellar == 1 {
                            *self.rng.pick(&[
                                "You opened it.",
                                "Why did you open it?",
                                "It was sleeping. It was sleeping so nicely.",
                                "We don't go down there. We never go down there.",
                                "Close it. Close it close it close it.",
                            ])
                        } else {
                            *self.rng.pick(self.chatter_of(v, hx, hy))
                        };
                        self.ents[i].talk(line, 0xffffffff);
                    }
                }
                // a walking tree, at peace, talks (`game/treefolk.rs`)
                EK::Mon(m) if MONS[m].id == treefolk::TREE && !self.pl.war && !self.pl.ghost => {
                    self.tree_hail(i);
                }
                // and a hut on hen's legs turns round, if one knows how to ask
                EK::Mon(m) if MONS[m].id == witches::HUT && !self.pl.war && !self.pl.ghost => {
                    self.hut_hail(i);
                }
                // Saltgrave's folk only mutter and turn away, until it turns
                EK::Mon(m)
                    if saltgrave::salt_folk(MONS[m].id)
                        && self.salt.turned <= 0.0
                        && !self.pl.war =>
                {
                    self.salt_snub(i);
                }
                // at peace a tap only names it, as a single click does in
                // Ultima Online: to fight, go to war first
                EK::Mon(m) if !self.pl.war => {
                    let nm = self.ents[i].name.clone();
                    self.ents[i].talk(&nm, 0xd8d0c0ff);
                    // and how a fight with it would go, by the player's reckoning
                    if !self.pl.ghost && self.ents[i].pet == 0 && self.ents[i].tame() == 0 {
                        let w = self.threat_word(i);
                        if w != "harmless" {
                            self.msg(&format!("{}: {w}.", cap(&nm)), C_SYS);
                        }
                    }
                    let d = &MONS[m];
                    let hunting = self.ents[i].combat.target == self.ents[0].id;
                    if !self.pl.ghost && hunting {
                        // after you: try to talk it down (`game/dice.rs`)
                        self.parley(i);
                    } else if !self.pl.ghost && !d.passive && !d.domestic {
                        self.msg("Thou art at peace. Go to war to attack.", C_SYS);
                    }
                }
                EK::Mon(_) => {
                    if self.pl.ghost {
                        self.msg("Thou art dead and cannot fight.", C_WARN);
                        return;
                    }
                    self.cancel_activity();
                    self.enter_war();
                    self.ents[0].combat.target = id;
                    self.pl.chase = true;
                    self.pl.repath_t = 0.0;
                    let nm = self.ents[i].name.clone();
                    self.ents[i].talk(&nm, 0xff8080ff);
                    self.touch_ui();
                }
            }
            return;
        }
        let (wx, wy) = self.tap_tile(sx, sy);
        let (tx, ty) = (wx.round() as i32, wy.round() as i32);
        // a tool waiting for its target
        if let Some(sk) = self.pl.tool_target.take() {
            if sk == blaze::IGNITE {
                self.torch_at(tx, ty);
                self.touch_ui();
                return;
            }
            if sk == douse::DOUSE {
                self.bucket_at(tx, ty);
                self.touch_ui();
                return;
            }
            self.tool_on(sk, tx, ty);
            self.touch_ui();
            return;
        }
        // afloat, a tap on the land is a landing
        if self.tap_while_sailing(tx, ty) {
            return;
        }
        // a door within reach opens or shuts
        if self.tap_door(tx, ty) {
            return;
        }
        // corpses
        if let Some(c) = self
            .corpses
            .iter()
            .find(|c| (c.x as f32 - wx).abs() < 0.8 && (c.y as f32 - wy).abs() < 0.8)
        {
            let id = c.id;
            let (cx, cy) = (c.x, c.y);
            self.cancel_activity();
            if self.walk_to(cx, cy, 1) {
                self.pl.pending = Pending::Loot(id);
            }
            return;
        }
        // tall things: check the tapped tile and the tile "behind" it for trees and mountains
        let mut probe = vec![(tx, ty)];
        probe.extend_from_slice(&[(tx + 1, ty + 1), (tx + 1, ty), (tx, ty + 1)]);
        for (x, y) in probe {
            let o = self.map.obj(x, y);
            // (trees and rock are worked with the tool's target cursor:
            // `aim_tool`; a tap on them only walks there)
            // (a strongbox only in the player's own house)
            let own_box =
                o == O_CHEST && self.pl.house.is_some_and(|h| self.map.in_house(h, tx, ty));
            // (the Sleeper's idol only when sent to break it)
            let idol =
                o == O_RUIN && self.map.style[idx(x, y)] == RUIN_IDOL && self.quests.idol == 1;
            // (a library's shelves, for what stands on them)
            let books = o == O_SHELF && self.library_at(x, y).is_some();
            if matches!(
                o,
                O_ANVIL | O_FORGE | O_ANKH | O_GAMEBOARD | O_EASEL | O_HATCH | O_DEEPDOOR
            ) || own_box
                || idol
                || books
            {
                self.cancel_activity();
                let pend = if o == O_ANKH {
                    Pending::Ankh(x, y)
                } else {
                    Pending::Station(o, x, y)
                };
                let (px, py) = self.ents[0].tile();
                if (px - x).abs().max((py - y).abs()) <= 2 {
                    self.ents[0].path.truncate(1);
                    self.pl.pending = pend;
                } else if self.walk_to(x, y, 1) {
                    self.pl.pending = pend;
                }
                return;
            }
        }
        if self.map.tile(tx, ty) == T_WATER {
            // (fishing is the pole's target cursor: a tap on the water only
            // walks to its edge)
            self.cancel_activity();
            self.walk_to(tx, ty, 1);
            return;
        }
        self.cancel_activity();
        if !self.walk_to(tx, ty, 0) {
            self.walk_to(tx, ty, 1);
        }
    }

    /// Go into combat stance, drawing the weapon (Pagan's readyWeapon).
    pub fn enter_war(&mut self) {
        self.reveal("You come out of hiding, ready to fight.");
        if !self.pl.war {
            self.pl.war = true;
            self.ents[0].anim.ready = 1.0;
            self.touch_ui();
        }
    }

    pub fn toggle_war(&mut self) {
        if self.pl.ghost {
            return;
        }
        if !self.pl.war {
            self.enter_war();
            return;
        }
        self.pl.war = false;
        if !self.pl.war {
            self.ents[0].combat.target = 0;
            self.pl.chase = false;
        }
        self.touch_ui();
    }
}

/// 8-way direction index (into DIRS) for a tile-space delta
pub fn dir8_of(dx: f32, dy: f32) -> u8 {
    let oct = ((dy.atan2(dx) / (std::f32::consts::PI / 4.0)).round() as i32).rem_euclid(8);
    ((oct + 2) % 8) as u8
}

pub(crate) fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn blood_color(e: &Ent) -> u32 {
    match e.mon().map(|m| m.id) {
        Some("slime") => 0x4a8a2aff,
        Some("spider") => 0x5a7a2aff,
        Some("skeleton") | Some("lich") | Some("draugr") => 0x9a9480ff,
        Some("zombie") => 0x3a3a1aff,
        // sap
        Some("walkingtree") => 0x7a5a1aff,
        Some("claysoldier") => 0x9c5630ff,
        Some("stonewight") | Some("bonehound") => 0x9a9480ff,
        _ => 0x6a0a08ff,
    }
}

fn rot(dx: i32, dy: i32, r: i32) -> (i32, i32) {
    let k = DIRS.iter().position(|&d| d == (dx, dy)).unwrap_or(0) as i32;
    DIRS[((k + r).rem_euclid(8)) as usize]
}

/// The people of the empires, for a post at (x, y): Romans in the Roman
/// Empire, the Chinese in China; None elsewhere, or for a trade they have
/// none of.
#[allow(clippy::type_complexity)]
pub fn empire_folk(
    m: &crate::world::Map,
    v: usize,
    x: i32,
    y: i32,
) -> Option<(
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
)> {
    let f = match m.realm(x, y) {
        R_ROME => roman_folk(v),
        R_CHINA => chinese_folk(v),
        R_VELA => vela_folk(v),
        R_NORSE => norse_folk(v),
        R_ERG => erg_folk(v, m.erg_place(x, y)),
        R_NYANZA => nyanza_folk(v),
        R_MARCH => march_folk(v, (x, y)),
        R_ISLES => isle_folk(v, (x, y)),
        _ => return None,
    };
    (!f.0.is_empty()).then_some(f)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tapped somewhere inside a house from just outside its back wall, the
    /// player goes round by the door: the way is never cut through a wall.
    #[test]
    fn a_way_cut_straight_never_goes_through_a_wall() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let mut tried = 0;
        let houses: Vec<(i32, i32, i32, i32)> = g
            .map
            .buildings
            .iter()
            .filter(|b| b.thin() && b.part_of.is_none() && b.w >= 5 && b.h >= 5)
            .map(|b| (b.x, b.y, b.w, b.h))
            .collect();
        for (bx, by, bw, bh) in houses {
            // outside the back (north) wall, and a tile well inside
            let (ox, oy) = (bx + bw / 2, by - 1);
            let (ix, iy) = (bx + bw / 2, by + bh / 2);
            if !g.map.passable(ox, oy)
                || !g.map.passable(ix, iy)
                || g.map.level(ox, oy) != g.map.level(ix, iy)
                || g.map.edges_clear(ox, oy, 0, 1, 0)
            {
                continue;
            }
            g.ents[0].x = ox as f32;
            g.ents[0].y = oy as f32;
            g.ents[0].path.clear();
            g.ents[0].fl = 0;
            g.snap_camera();
            if !g.walk_to(ix, iy, 0) {
                continue;
            }
            tried += 1;
            let mut at = (ox, oy);
            for _ in 0..900 {
                g.update(1.0 / 30.0);
                let now = g.ents[0].tile();
                if now != at {
                    let (dx, dy) = (now.0 - at.0, now.1 - at.1);
                    assert!(
                        dx.abs() <= 1 && dy.abs() <= 1 && g.map.edges_clear(at.0, at.1, dx, dy, 0),
                        "walked through a wall from {at:?} to {now:?} (house at {bx},{by})"
                    );
                    at = now;
                }
                if g.ents[0].path.is_empty() {
                    break;
                }
            }
            if tried >= 6 {
                break;
            }
        }
        assert!(tried > 0, "no house to walk round");
    }

    #[test]
    fn world_generates_and_town_reachable() {
        let mut g = Game::new(12345);
        let (sx, sy) = g.map.start;
        assert!(g.map.passable(sx, sy));
        // every place one can stand at (the names of rivers and ranges are
        // only labels)
        for &(n, x, y) in g.map.pois.clone().iter() {
            if n.contains("river") || n.contains("range") {
                continue;
            }
            // from the town, or from the gate into its realm (or for
            // Asterhal, its own gate)
            let (sx, sy) = if g.map.in_astra(x, y) {
                *g.map
                    .gates
                    .iter()
                    .find(|&&(gx, gy)| g.map.in_astra(gx, gy))
                    .unwrap()
            } else if g.map.in_under(x, y) {
                let (hx, hy) = g.map.under_hatch;
                (hx + 1, hy)
            } else if g.map.in_deep(x, y) {
                let (_, (hx, hy)) = g.map.deep_door;
                (hx + 1, hy + 1)
            } else if g.map.in_tomb(x, y) {
                g.map.tomb_door.1
            } else if g.map.in_isles(x, y) && y < 1850 {
                // (the Teeth: with a boat of one's own, and nobody advises it)
                continue;
            } else if g.map.in_isles(x, y) {
                // (a boatman rows one there)
                let far = |d: &&(i32, i32)| (d.0 - x).pow(2) + (d.1 - y).pow(2);
                *crate::world::isles::DOCKS.iter().min_by_key(far).unwrap()
            } else {
                g.map.way_in(g.map.realm(x, y))
            };
            let p = g.map.find_path_as(sx, sy, x, y, 4, PERSON);
            assert!(p.is_some(), "poi at {x},{y} unreachable");
        }
        // every ankh on the land (the Void's is reached by its gate)
        for &(x, y) in g.map.ankhs.clone().iter() {
            if g.map.in_void(x, y) {
                continue;
            }
            let (sx, sy) = g.map.way_in(g.map.realm(x, y));
            assert!(g.map.find_path_as(sx, sy, x, y, 1, PERSON).is_some());
        }
        assert!(g.ents.len() > 30);
    }

    #[test]
    fn town_has_pub_and_library() {
        for seed in [1u32, 1997, 12345] {
            let mut g = Game::new(seed);
            let (sx, sy) = g.map.start;
            for v in [V_BARKEEP, V_LIBRARIAN] {
                let b = g.map.buildings.iter().find(|b| b.vendor == v);
                let (bx, by) = b.map(|b| (b.x, b.y)).expect("building missing");
                assert!(g.map.in_town(bx, by) && g.map.in_town(bx + 7, by + 5));
                // its keeper stands inside and can be walked to from the start
                let e = g
                    .ents
                    .iter()
                    .find(|e| e.k == EK::Npc(v))
                    .expect("keeper missing");
                let (nx, ny) = e.tile();
                assert!(nx > bx && nx < bx + 7 && ny > by && ny < by + 5);
                assert!(
                    g.map.find_path_as(sx, sy, nx, ny, 1, PERSON).is_some(),
                    "seed {seed}: keeper {v} unreachable"
                );
            }
            // the pub keeps shelves of ale and bread, and they can be eaten and drunk
            g.create("Drinker", false, 0, "warrior", [0, 0, 0]);
            g.ents[0].hp = 5;
            for id in ["ale", "bread", "waybread"] {
                g.pl.add(Item::new(item_idx(id), 1));
                let k = g.pl.pack.iter().position(|i| i.def().id == id).unwrap();
                g.use_item(k);
                assert!(!g.pl.pack.iter().any(|i| i.def().id == id));
            }
            assert_eq!(g.ents[0].hp, 38);
        }
    }

    #[test]
    fn castle_city_is_walled_and_reachable() {
        for seed in [1u32, 1997, 12345] {
            let mut g = Game::new(seed);
            let (sx, sy) = g.map.start;
            let (x0, y0, x1, y1) = g.map.city;
            // the lord stands by the throne in the keep, and can be walked to
            let k = g
                .map
                .buildings
                .iter()
                .find(|b| b.vendor == V_LORD)
                .expect("keep");
            assert_eq!((k.w, k.h), (12, 8));
            let e = g
                .ents
                .iter()
                .find(|e| e.k == EK::Npc(V_LORD))
                .expect("lord");
            let (lx, ly) = e.tile();
            assert_eq!(g.map.obj(lx, ly - 1), O_THRONE);
            assert!(
                g.map.find_path_as(sx, sy, lx, ly, 1, PERSON).is_some(),
                "seed {seed}: lord unreachable"
            );
            // every shop in the city can be reached too
            let shops: Vec<(i32, i32)> = g
                .map
                .buildings
                .iter()
                .filter(|b| b.x > x0 && b.x < x1 && b.y > y0 && b.y < y1)
                .map(|b| (b.x + 3, b.y + 2))
                .collect();
            // six houses and the keep, and three rooms built onto houses
            assert_eq!(shops.len(), 10);
            for (x, y) in shops {
                assert!(g.map.find_path_as(sx, sy, x, y, 1, PERSON).is_some());
            }
            // the city wall is unbroken but for its three gates
            let gaps = (x0..x1)
                .map(|x| (x, y1 - 1))
                .chain((y0..y1).flat_map(|y| [(x0, y), (x1 - 1, y)]))
                .filter(|&(x, y)| g.map.obj(x, y) != O_WALL)
                .count();
            assert_eq!(gaps, 9);
            assert!(g.map.in_town((x0 + x1) / 2, y0 + 25));
            // a monster that strays into the city is struck by a city guard,
            // not one fetched from the town
            let (mx, my) = (x0 + 20, y0 + 26);
            let id = g.nid();
            let mi = mon_idx("rat");
            g.ents
                .push(Ent::new(id, EK::Mon(mi), "rat".into(), mx, my, MONS[mi].hp));
            g.guard_strike(g.ents.len() - 1);
            let gd = g
                .ents
                .iter()
                .find(|e| e.k == EK::Npc(V_GUARD) && e.anim.atk > 0.0)
                .expect("no guard answered");
            assert!(gd.dist(mx as f32, my as f32) < 2.0);
            let home = gd.home;
            assert!(home.0 >= x0 && home.0 < x1 && home.1 >= y0 && home.1 < y1);
        }
    }

    #[test]
    fn the_woods_are_walked_through_at_half_pace() {
        let mut g = Game::new(7);
        g.create("Walker", false, 0, "warrior", [0, 0, 0]);
        // a tree beside two tiles of open, level ground
        let m = &g.map;
        let open = |x: i32, y: i32| m.passable(x, y) && !m.in_wood(x, y) && m.reach[idx(x, y)];
        let (x, y) = (2..H - 2)
            .flat_map(|y| (2..W - 3).map(move |x| (x, y)))
            .find(|&(x, y)| {
                open(x - 1, y)
                    && open(x, y)
                    && m.in_wood(x + 1, y)
                    && m.height_ok(x - 1, y, x, y)
                    && m.height_ok(x, y, x + 1, y)
                    && !m.guarded(x, y)
            })
            .expect("no tree to walk into");
        assert!(m.passable(x + 1, y), "a tree no longer bars the way");
        assert!(m.can_step(x, y, 1, 0));
        // time one step over open ground, then one into the tree
        let step = |g: &mut Game, from: (i32, i32), to: (i32, i32)| {
            g.ents[0].x = from.0 as f32;
            g.ents[0].y = from.1 as f32;
            g.ents[0].path = vec![to];
            // (at the walk's full pace, not setting off from standing)
            g.pl.gait = PLAYER_SPEED;
            let mut t = 0.0;
            while !g.ents[0].path.is_empty() && t < 10.0 {
                g.update(1.0 / 60.0);
                t += 1.0 / 60.0;
            }
            t
        };
        let fast = step(&mut g, (x - 1, y), (x, y));
        let slow = step(&mut g, (x, y), (x + 1, y));
        assert!(
            slow > fast * 1.7 && slow < fast * 2.4,
            "into the wood {slow}s, over open ground {fast}s"
        );
    }

    #[test]
    fn a_walk_sets_off_and_comes_to_a_halt_gently() {
        let mut g = Game::new(1997);
        g.create("Stroller", false, 0, "warrior", [0, 0, 0]);
        // (with nobody to walk round)
        g.ents.truncate(1);
        let (sx, sy) = g.ents[0].tile();
        // (straight on: round a corner the crow's way is shorter than the foot's)
        assert!([(0, 1), (0, -1), (1, 0), (-1, 0)]
            .into_iter()
            .any(|(dx, dy)| {
                g.walk_to(sx + dx * 4, sy + dy * 4, 0)
                    && (g.ents[0].path.iter().enumerate())
                        .all(|(k, p)| *p == (sx + dx * (k as i32 + 1), sy + dy * (k as i32 + 1)))
            }));
        let mut speeds = vec![];
        let mut t = 0.0;
        while !g.ents[0].path.is_empty() && t < 10.0 {
            let (x0, y0) = (g.ents[0].x, g.ents[0].y);
            g.update(1.0 / 60.0);
            t += 1.0 / 60.0;
            let d = ((g.ents[0].x - x0).powi(2) + (g.ents[0].y - y0).powi(2)).sqrt();
            speeds.push(d * 60.0);
        }
        assert!(speeds.len() > 20, "walked in {} frames", speeds.len());
        let top = speeds.iter().cloned().fold(0.0f32, f32::max);
        let (first, end) = (speeds[0], speeds[speeds.len() - 2]);
        assert!(first < top * 0.6, "set off at {first}, top {top}");
        assert!(end < top * 0.75, "came in at {end}, top {top}");
        // and no lurch: the pace never jumps by much from one frame to the next
        for w in speeds.windows(2).take(speeds.len() - 2) {
            assert!(
                (w[1] - w[0]).abs() < top * 0.15,
                "a lurch: {w:?} (top {top})"
            );
        }
    }

    #[test]
    fn roads_to_the_city_are_guarded() {
        for seed in [1u32, 1997, 12345] {
            let mut g = Game::new(seed);
            let (sx, sy) = g.map.start;
            let (x0, y0, x1, _) = g.map.city;
            // one post on each road out of the city, two guards on each
            assert!(g.map.posts.len() >= 3);
            let posts = g.map.posts.clone();
            for &(px, py) in &posts {
                let guards = g
                    .ents
                    .iter()
                    .filter(|e| e.k == EK::Npc(V_GUARD))
                    .filter(|e| (e.home.0 - px).abs() <= 3 && (e.home.1 - py).abs() <= 3)
                    .count();
                assert_eq!(guards, 2, "seed {seed}: post at ({px},{py})");
                let (sx, sy) = g.map.way_in(g.map.realm(px, py));
                assert!(g.map.find_path_as(sx, sy, px, py, 1, PERSON).is_some());
            }
            // the graveyard and hill roads' posts stand out on open road
            assert!(posts.iter().filter(|&&(x, y)| !g.map.in_town(x, y)).count() >= 2);
            // no monster spawns or wanders onto a post's ground, and one that
            // is there is struck by the post's own guards
            let (px, py) = *posts.iter().find(|&&(x, y)| !g.map.in_town(x, y)).unwrap();
            assert!(g.map.guarded(px + POST_R, py) && g.map.guarded(px, py - POST_R));
            let id = g.nid();
            let mi = mon_idx("wolf");
            g.ents.push(Ent::new(
                id,
                EK::Mon(mi),
                "wolf".into(),
                px + 2,
                py,
                MONS[mi].hp,
            ));
            g.guard_strike(g.ents.len() - 1);
            let gd = g
                .ents
                .iter()
                .find(|e| e.k == EK::Npc(V_GUARD) && e.anim.atk > 0.0)
                .expect("no guard answered");
            assert!((gd.home.0 - px).abs() <= 3 && (gd.home.1 - py).abs() <= 3);
            // the city's pub faces the castle, beside the main street
            let pubs: Vec<(i32, i32)> = g
                .map
                .buildings
                .iter()
                .filter(|b| b.vendor == V_BARKEEP && b.x >= x0 && b.x < x1 && b.y < g.map.city.3)
                .map(|b| (b.x, b.y))
                .collect();
            assert_eq!(pubs.len(), 1);
            let (bx, by) = pubs[0];
            assert_eq!(by, y0 + 21);
            assert_eq!(bx + 8, (x0 + x1) / 2 - 1);
            assert!(g
                .map
                .find_path_as(sx, sy, bx + 3, by + 2, 1, PERSON)
                .is_some());
        }
    }

    #[test]
    fn create_and_fight() {
        for seed in [1u32, 7, 99, 2024] {
            let mut g = Game::new(seed);
            g.create("Tester", false, 0, "warrior", [0, 0, 0]);
            assert!(g.pl.weapon.is_some());
            assert!(g.pl.armor.is_some());
            // simulate some minutes of play: attack nearest monster repeatedly
            for step in 0..20000 {
                if step % 50 == 0 && g.ents[0].combat.target == 0 && !g.pl.ghost {
                    let p = (g.ents[0].x, g.ents[0].y);
                    if let Some(m) = g
                        .ents
                        .iter()
                        .filter(|e| matches!(e.k, EK::Mon(_)) && !e.dead && e.tame() == 0)
                        .min_by(|a, b| a.dist(p.0, p.1).partial_cmp(&b.dist(p.0, p.1)).unwrap())
                    {
                        // too far to give chase from here: walk towards it first
                        let (id, d, mt) = (m.id, m.dist(p.0, p.1), m.tile());
                        if d > 18.0 {
                            if g.ents[0].path.is_empty() {
                                g.walk_to(mt.0, mt.1, 6);
                            }
                        } else {
                            g.pl.war = true;
                            g.ents[0].combat.target = id;
                            g.pl.chase = true;
                        }
                    }
                }
                if g.pl.ghost {
                    g.resurrect();
                }
                g.update(1.0 / 30.0);
            }
            assert!(g.pl.kills > 0, "seed {seed}: no kills");
            assert!(
                g.pl.skills[SWORDS] > 500,
                "seed {seed}: swords {} kills {}",
                g.pl.skills[SWORDS],
                g.pl.kills
            );
        }
    }

    #[test]
    fn mage_casts() {
        let mut g = Game::new(5);
        g.create("Merlin", true, 2, "mage", [0, 0, 0]);
        let id = g
            .ents
            .iter()
            .find(|e| matches!(e.k, EK::Mon(_)))
            .unwrap()
            .id;
        g.pm().hp = 10;
        g.begin_cast(1);
        for _ in 0..60 {
            g.update(1.0 / 30.0);
        }
        assert!(g.ents[0].hp > 10 || g.journal.iter().any(|j| j.1.contains("fizzles")));
        let _ = id;
    }

    /// at peace a tap on a creature only names it; at war it attacks
    #[test]
    fn a_journey_goes_on_after_a_knockdown() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let (sx, sy) = g.ents[0].tile();
        let to = (sx, sy + 12);
        assert!(g.walk_to(to.0, to.1, 0));
        for _ in 0..5 {
            g.update(0.05);
        }
        g.knock_down(0, 1.0);
        for _ in 0..400 {
            g.update(0.05);
        }
        let (x, y) = g.ents[0].tile();
        assert!(
            (x - to.0).abs() <= 1 && (y - to.1).abs() <= 1,
            "arrived at {x},{y}"
        );
        // and no path runs over a moongate
        let (gx, gy) = g.map.gates[0];
        let p = g
            .map
            .find_path(gx - 3, gy, gx + 3, gy, 0)
            .unwrap_or_default();
        assert!(!p.contains(&(gx, gy)));
    }

    #[test]
    fn tapping_a_creature_attacks_only_at_war() {
        let mut g = Game::new(11);
        g.create("Tapper", false, 0, "warrior", [0, 0, 0]);
        g.win = Win::None;
        let (sx, sy) = g.map.start;
        let oi = mon_idx("orc");
        let id = g.nid();
        let mut e = Ent::new(id, EK::Mon(oi), "an orc".into(), sx + 2, sy, 500);
        e.home = (sx + 2, sy);
        g.ents.push(e);
        let tap = |g: &mut Game| {
            let i = g.find(id).unwrap();
            let (x, y) = g.scr_h(g.ents[i].x, g.ents[i].y, g.ents[i].anim.vz);
            g.tap(x, y - 16.0 * g.zoom);
        };
        assert!(!g.pl.war);
        tap(&mut g);
        assert!(!g.pl.war, "a tap at peace went to war");
        assert_ne!(g.ents[0].combat.target, id);
        assert!(!g.pl.chase);
        assert!(g.journal.iter().any(|j| j.1.contains("Go to war")));
        g.toggle_war();
        tap(&mut g);
        assert!(g.pl.war);
        assert_eq!(g.ents[0].combat.target, id);
        assert!(g.pl.chase);
    }

    #[test]
    fn block_kick_knockdown() {
        let mut g = Game::new(11);
        g.create("Kicker", false, 0, "warrior", [0, 0, 0]);
        let (sx, sy) = g.map.start;
        // an orc right next to us, outside any spawner
        let oi = mon_idx("orc");
        let id = g.nid();
        let mut e = Ent::new(id, EK::Mon(oi), "an orc".into(), sx + 1, sy, 500);
        e.home = (sx + 1, sy);
        g.ents.push(e);
        let i = g.ents.len() - 1;
        g.pl.war = true;
        g.kick();
        assert!(g.ents[0].anim.kick > 0.0);
        assert!(g.pl.kick_cd > 0.0);
        // knock-down puts the target on the ground and stops it acting
        g.knock_down(i, 1.5);
        assert!(g.ents[i].down_t > 0.0);
        // blocking stops the player walking
        g.set_block(true);
        g.ents[0].path = vec![(sx, sy + 1), (sx, sy + 2)];
        g.update(0.05);
        assert!(g.ents[0].path.len() <= 1);
        g.set_block(false);
        // a huge blow while not blocking may floor the player
        let mut floored = false;
        for _ in 0..20 {
            g.ents[0].hp = g.ents[0].mhp;
            g.ents[0].down_t = 0.0;
            g.damage(0, g.ents[0].mhp / 2, false);
            if g.ents[0].down_t > 0.0 {
                floored = true;
                break;
            }
        }
        assert!(floored);
    }

    #[test]
    fn ledges_block_and_slopes_climb() {
        let m = crate::world::generate(1997);
        let (mut ledge, mut slope) = (0, 0);
        for y in 1..crate::world::H - 1 {
            for x in 1..crate::world::W - 1 {
                if !m.passable(x, y) || !m.passable(x + 1, y) {
                    continue;
                }
                let d = m.level(x + 1, y) as i32 - m.level(x, y) as i32;
                if d.abs() >= 2 {
                    assert!(!m.can_step(x, y, 1, 0), "cliff climbed at {x},{y}");
                }
                if d.abs() == 1 {
                    if m.is_ramp(x, y) || m.is_ramp(x + 1, y) {
                        assert!(m.can_step(x, y, 1, 0));
                        slope += 1;
                    } else {
                        assert!(!m.can_step(x, y, 1, 0), "ledge climbed at {x},{y}");
                        ledge += 1;
                    }
                }
            }
        }
        assert!(ledge > 100 && slope > 50, "ledges {ledge} slopes {slope}");
        // entities stand on the ground they occupy
        let mut g = Game::new(1997);
        g.create("Tester", false, 0, "warrior", [0, 0, 0]);
        for _ in 0..30 {
            g.update(0.05);
        }
        let (tx, ty) = g.ents[0].tile();
        assert!((g.ents[0].anim.vz - g.map.surface(tx, ty)).abs() < 0.05);
    }

    #[test]
    fn stables_sell_horses_that_can_be_ridden() {
        for seed in [1u32, 7, 1997] {
            let mut g = Game::new(seed);
            g.create("Rider", false, 0, "warrior", [0, 0, 0]);
            // the stables: a stablemaster reachable from the start, horses in the paddock
            let sm = g
                .ents
                .iter()
                .position(|e| e.k == EK::Npc(V_STABLE))
                .expect("a stablemaster");
            let (sx, sy) = g.map.start;
            let (tx, ty) = g.ents[sm].tile();
            assert!(
                g.map.find_path_as(sx, sy, tx, ty, 1, PERSON).is_some(),
                "seed {seed}: stables unreachable"
            );
            assert!(g.map.guarded(tx, ty));
            // (the Raja's tuskers are kept too, in Suryagarh: `game/mahout.rs`)
            let paddock = |e: &&Ent| e.tame() == 2 && g.is_horse_ent(e);
            assert_eq!(g.ents.iter().filter(paddock).count(), 3);
            for e in g.ents.iter().filter(paddock) {
                let (x, y) = e.tile();
                assert!(
                    g.map.passable(x, y) && g.map.guarded(x, y),
                    "seed {seed}: paddock horse at {x},{y}"
                );
            }
            assert!(
                g.ents.iter().any(|e| g.is_horse_ent(e) && e.tame() == 0),
                "seed {seed}: no wild horses"
            );
            // buy one
            g.ents[0].x = tx as f32;
            g.ents[0].y = ty as f32 + 1.0;
            let sid = g.ents[sm].id;
            g.pl.gold = 2000;
            g.ui_cmd(&format!("vendor:{sid}:buy"));
            g.ui_cmd("buy:horse_grey:1");
            assert_eq!(g.pl.gold, 2000 - 620);
            assert!(g.pl.horse.is_some());
            let hi = g.my_horse().expect("horse led out");
            assert_eq!(g.ents[hi].coat(), 1);
            g.ui_cmd("buy:horse_bay:1");
            assert_eq!(g.pl.gold, 2000 - 620, "only one horse");
            // tap it: walk over and mount
            let (hx, hy) = (g.ents[hi].x, g.ents[hi].y);
            let vz = g.ents[hi].anim.vz;
            let (px, py) = g.scr_h(hx, hy, vz);
            g.win = Win::None;
            g.tap(px, py - 21.0 * g.zoom);
            for _ in 0..120 {
                g.update(1.0 / 30.0);
            }
            assert!(
                g.pl.riding,
                "seed {seed}: did not mount: {:?} win {:?} pend {:?}",
                g.journal.iter().map(|j| j.1.clone()).collect::<Vec<_>>(),
                g.win,
                g.pl.pending
            );
            assert!(g.my_horse().is_none());
            let look = g.look_for(0).unwrap();
            assert!(look.mount != 0);
            // riding is faster than running (measured across the town square)
            let speed = |g: &mut Game| {
                let (sx, sy) = g.map.start;
                g.ents[0].x = sx as f32;
                g.ents[0].y = sy as f32;
                g.ents[0].path.clear();
                let (x0, y0) = (g.ents[0].x, g.ents[0].y);
                assert!(g.walk_to(sx + 8, sy, 0));
                let mut t = 0.0;
                while !g.ents[0].path.is_empty() && t < 20.0 {
                    g.update(1.0 / 30.0);
                    t += 1.0 / 30.0;
                }
                g.ents[0].dist(x0, y0) / t
            };
            let fast = speed(&mut g);
            g.ui_cmd("ride");
            assert!(!g.pl.riding);
            assert!(g.my_horse().is_some());
            for _ in 0..30 {
                g.update(1.0 / 30.0);
            }
            let slow = speed(&mut g);
            assert!(
                fast > slow * 1.3,
                "seed {seed}: riding {fast} vs on foot {slow}"
            );
            // the horse follows its owner
            for _ in 0..200 {
                g.update(1.0 / 30.0);
            }
            let hi = g.my_horse().unwrap();
            assert!(
                g.ents[hi].dist(g.ents[0].x, g.ents[0].y) < 4.5,
                "seed {seed}: horse left behind"
            );
            // and it saves, ridden or not
            let s = g.save();
            let mut h = Game::new(seed);
            assert!(h.load(&s));
            assert_eq!(h.pl.horse, g.pl.horse);
            assert!(!h.pl.riding && h.my_horse().is_some());
            // (it may step aside just as one gets there: once more, then)
            for _ in 0..4 {
                if !g.pl.riding {
                    g.ui_cmd("ride");
                }
                for _ in 0..90 {
                    g.update(1.0 / 30.0);
                }
            }
            assert!(g.pl.riding);
            let mut h = Game::new(seed);
            assert!(h.load(&g.save()));
            assert!(h.pl.riding && h.my_horse().is_none());
            // no kicking from the saddle; a heavy blow throws the rider
            g.kick();
            assert_eq!(g.ents[0].anim.kick, 0.0);
            g.ents[0].hp = 1000;
            g.ents[0].mhp = 1000;
            while g.pl.riding {
                g.ents[0].hp = 1000;
                g.damage_player_for_test(400);
            }
            assert!(g.ents[0].down_t > 0.0 && g.my_horse().is_some());
            // death on horseback leaves the horse standing
            g.ui_cmd("ride");
            for _ in 0..120 {
                g.update(1.0 / 30.0);
            }
            if g.pl.riding {
                g.ents[0].hp = 1;
                g.damage_player_for_test(50);
                assert!(g.pl.ghost && !g.pl.riding && g.my_horse().is_some());
            }
        }
    }

    #[test]
    fn save_roundtrip() {
        let mut g = Game::new(3);
        g.create("Saver", false, 1, "blacksmith", [0, 0, 0]);
        g.pl.gold = 1234;
        g.pl.skills[MINING] = 777;
        let s = g.save();
        let mut h = Game::new(3);
        assert!(h.load(&s));
        assert_eq!(h.pl.gold, 1234);
        assert_eq!(h.pl.skills[MINING], 777);
        assert_eq!(h.pl.name, "Saver");
        assert_eq!(h.pl.pack.len(), g.pl.pack.len());
        assert!(h.pl.weapon.is_some());
    }

    #[test]
    fn clearing_a_camp_empties_it_until_it_grows_back() {
        let mut g = Game::new(7);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let orcs: Vec<usize> = (0..g.spawners.len())
            .filter(|&s| g.spawners[s].site == 1)
            .collect();
        assert!(!orcs.is_empty());
        let alive = |g: &Game| {
            g.ents
                .iter()
                .filter(|e| !e.dead && orcs.contains(&(e.spawner as usize)) && e.spawner >= 0)
                .count()
        };
        assert!(alive(&g) > 0);
        // slay every orc, again and again, until the camp is spent
        for _ in 0..30 {
            let ids: Vec<usize> = (0..g.ents.len())
                .filter(|&i| !g.ents[i].dead && orcs.contains(&(g.ents[i].spawner as usize)))
                .collect();
            for i in ids {
                if g.ents[i].spawner >= 0 {
                    g.kill_mon(i, true);
                }
            }
            g.ents.retain(|e| !e.dead || e.k == EK::Player);
            if g.sim.sites[1].strength <= 0.0 {
                break;
            }
            for k in &orcs {
                g.spawn(*k);
            }
        }
        assert_eq!(g.sim.sites[1].strength, 0.0);
        assert!(g.journal.iter().any(|(_, t, _)| t.contains("lies empty")));
        // a minute later nothing has come back
        for _ in 0..(60 * 30) {
            g.update(1.0 / 30.0);
        }
        assert_eq!(alive(&g), 0, "an emptied camp stays empty for a while");
        // the camp is kept in the save
        let s = g.save();
        let mut h = Game::new(7);
        assert!(h.load(&s));
        assert!((h.sim.sites[1].strength - g.sim.sites[1].strength).abs() < 0.01);
        // days pass: it regrows, and orcs return
        g.time += crate::sim::DAY * 6.0;
        g.world_tick(crate::sim::DAY * 6.0);
        for _ in 0..(120 * 30) {
            g.update(1.0 / 30.0);
        }
        assert!(
            g.sim.sites[1].strength > 20.0,
            "{}",
            g.sim.sites[1].strength
        );
        assert!(alive(&g) > 0);
        assert!(g
            .journal
            .iter()
            .any(|(_, t, _)| t.starts_with("Dawn of the")));
        g.ui_cmd("open:chronicle");
        let u = g.ui_json();
        assert!(u.contains("Chronicle") && u.contains("orc camp"), "{u}");
    }

    fn run(g: &mut Game, secs: f32, until: impl Fn(&Game) -> bool) -> bool {
        for _ in 0..(secs * 30.0) as i32 {
            g.update(1.0 / 30.0);
            if until(g) {
                return true;
            }
        }
        false
    }
    fn journal_has(g: &Game, s: &str) -> bool {
        g.journal.iter().any(|(_, t, _)| t.contains(s))
    }

    #[test]
    fn a_raid_marches_burns_the_farms_and_goes_home() {
        let mut g = Game::new(7);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.sim.sites[1].strength = 85.0;
        g.sim.sites[1].raid_cool = 1e9; // only the raid we launch
        assert!(g.launch_raid(1));
        let t = &g.travels[0];
        assert!(t.members.len() >= 4, "orcs and a captain");
        let goal = t.route[t.goal];
        assert!(!g.map.guarded(goal.0, goal.1));
        assert!(journal_has(&g, "warband sets out"));
        // it reaches the farms outside the town
        assert!(run(&mut g, 120.0, |g| matches!(
            g.travels.first().map(|t| t.stage),
            Some(travel::Stage::Hold(_))
        )));
        let trade = g.sim.trade;
        assert!(run(&mut g, 100.0, |g| matches!(
            g.travels.first().map(|t| t.stage),
            Some(travel::Stage::Return)
        )));
        assert!(journal_has(&g, "burned the farms"));
        assert!(g.sim.trade < trade - 10.0);
        // and goes home, where it is gone from the road
        assert!(run(&mut g, 250.0, |g| g.travels.is_empty()));
        g.ui_cmd("open:chronicle");
        assert!(g.ui_json().contains("burned the farms"));
    }

    #[test]
    fn a_raid_slain_on_the_road_is_broken() {
        let mut g = Game::new(7);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.sim.sites[0].strength = 70.0;
        g.sim.sites[0].raid_cool = 1e9;
        let region_before = g.sim.sites[0].strength;
        assert!(g.launch_raid(0));
        let fame = g.pl.fame;
        let ids = g.travels[0].members.clone();
        for id in ids {
            let i = g.ents.iter().position(|e| e.id == id).unwrap();
            g.kill_mon(i, true);
        }
        g.update(1.0 / 30.0);
        assert!(g.travels.is_empty());
        assert!(journal_has(&g, "was broken"));
        assert!(journal_has(&g, "will speak of thy deeds"));
        assert!(g.pl.fame > fame);
        assert!(g.sim.sites[0].strength < region_before);
    }

    #[test]
    fn prices_of_what_the_towns_do_not_make_follow_the_roads() {
        let mut g = Game::new(7);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let tome = &ITEMS[item_idx("spellbook")];
        g.sim.trade = 50.0;
        assert_eq!(g.buy_price(tome), tome.price);
        g.sim.trade = 90.0;
        assert!(g.buy_price(tome) < tome.price);
        g.sim.caravan_lost();
        assert_eq!(g.sim.trade, 80.0);
        g.sim.trade = 0.0;
        assert!(g.buy_price(tome) > tome.price);
        // and what they do, the town's own store
        let sword = &ITEMS[item_idx("katana")];
        let was = g.buy_price(sword);
        let (t, good, _) = g.market_of(sword).expect("a market");
        g.sim.economy.trade(t, good, -20.0);
        assert!(g.buy_price(sword) > was);
    }

    #[test]
    fn the_shadow_creeps_from_dark_places_and_draws_back() {
        let pack = crate::pack::Pack::parse(
            r##"[pack]
id = "t"
[region.dark]
strength = 90
shadow = true
[site.graveyard]
region = "dark"
[site.orcs]
region = "dark"
[site.hills]
region = "dark"
"##,
        )
        .unwrap();
        let mut g = Game::new(7);
        g.sim = crate::sim::Sim::new(&pack);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.update(1.0 / 30.0);
        let orcs = g.map.pois.iter().find(|p| p.0 == "Orc Camp").unwrap();
        let (ox, oy) = (orcs.1, orcs.2);
        assert_eq!(g.gloom_at(ox, oy), GLOOM_MAX, "deepest at the camp");
        // the town and the city are kept clear
        let (x0, y0, x1, y1) = g.map.town;
        assert_eq!(g.gloom_at((x0 + x1) / 2, (y0 + y1) / 2), 0);
        let (cx0, cy0, cx1, cy1) = g.map.city;
        assert_eq!(g.gloom_at((cx0 + cx1) / 2, (cy0 + cy1) / 2), 0);
        // waystones thin it
        let &(ax, ay) = g
            .map
            .ankhs
            .iter()
            .min_by_key(|&&(x, y)| (x - ox).pow(2) + (y - oy).pow(2))
            .unwrap();
        assert!(g.gloom_at(ax, ay) < GLOOM_MAX);
        let wide = g.shadow_share();
        assert!(wide * N as f32 > 5000.0, "{wide}");
        let withered = g.map.withered.iter().filter(|&&w| w).count();
        assert!(withered > 20, "{withered}");
        assert!(g.mini_ver > 0);
        // break the dark power: the Shadow draws back and the woods green
        g.sim.regions[0].strength = 25.0;
        for s in g.sim.sites.iter_mut() {
            s.strength = 0.0;
        }
        g.shadow_t = 0.0;
        g.update(1.0 / 30.0);
        assert!(g.shadow_share() < 0.01, "{}", g.shadow_share());
        assert_eq!(g.map.withered.iter().filter(|&&w| w).count(), 0);
        assert!(g.journal.iter().any(|(_, t, _)| t.contains("draws back")));
        // and the trees are as they were
        let mut h = Game::new(7);
        h.update(0.0);
        assert_eq!(g.map.style, h.map.style);
        g.ui_cmd("open:chronicle");
        assert!(g.ui_json().contains("The Shadow"));
    }

    #[test]
    fn walking_into_deep_shadow_wearies_the_player() {
        let pack = crate::pack::Pack::parse(
            "[pack]\nid = \"t\"\n[region.dark]\nstrength = 90\nshadow = true\n[site.orcs]\nregion = \"dark\"\n",
        )
        .unwrap();
        let mut g = Game::new(7);
        g.sim = crate::sim::Sim::new(&pack);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.update(1.0 / 30.0);
        assert!(!g.in_shadow);
        let orcs = g.map.pois.iter().find(|p| p.0 == "Orc Camp").unwrap();
        let (ox, oy) = (orcs.1 + 12, orcs.2);
        g.ents[0].x = ox as f32;
        g.ents[0].y = oy as f32;
        for _ in 0..90 {
            g.update(1.0 / 30.0);
        }
        assert!(g.in_shadow, "gloom {}", g.gloom_at(ox, oy));
        assert!(g.gloom_view > 0.3);
        assert!(g
            .journal
            .iter()
            .any(|(_, t, _)| t.contains("Shadow lies heavy")));
        assert!(g.hud_json().contains("in the Shadow"));
        let _ = g.render();
    }

    fn steps(g: &mut Game, secs: f32, until: impl Fn(&Game) -> bool) -> bool {
        for _ in 0..(secs * 30.0) as i32 {
            g.update(1.0 / 30.0);
            if until(g) {
                return true;
            }
        }
        false
    }

    #[test]
    fn doors_keep_beasts_out_and_open_for_people() {
        let mut g = Game::new(7);
        g.create("Door", false, 0, "warrior", [0, 0, 0]);
        let b = g
            .map
            .buildings
            .iter()
            .find(|b| b.vendor == V_SMITH)
            .unwrap();
        let (dx, dy) = (b.x + 3, b.y + b.h - 1);
        let inside = (b.x + 3, b.y + 2);
        assert!(g.map.door_shut(dx, dy), "doors start shut");
        assert!(!g.map.passable(dx, dy), "a shut door stops a beast");
        assert!(g.map.passable_as(dx, dy, PERSON));
        let (sx, sy) = (dx, dy + 3);
        assert!(g.map.find_path(sx, sy, inside.0, inside.1, 0).is_none());
        // the player walks in: the door opens on the way, both leaves
        g.ents[0].x = sx as f32;
        g.ents[0].y = sy as f32;
        assert!(g.walk_to(inside.0, inside.1, 0));
        assert!(steps(&mut g, 10.0, |g| g.ents[0].tile() == inside));
        // and it swings shut behind them once the doorway is clear
        assert!(steps(&mut g, 8.0, |g| g.map.door_shut(dx, dy)
            && g.map.door_shut(dx + 1, dy)));
        // tapping it from just inside opens it again
        g.ents[0].y = (dy - 1) as f32;
        assert!(g.tap_door(dx, dy));
        assert!(!g.map.door_shut(dx, dy) && !g.map.door_shut(dx + 1, dy));
        assert!(g.tap_door(dx, dy));
        assert!(g.map.door_shut(dx, dy));
        // too far away, a tap does nothing to it
        g.ents[0].x = (dx + 8) as f32;
        assert!(!g.tap_door(dx, dy));
    }

    #[test]
    fn the_camera_keeps_the_player_in_the_middle_on_high_ground() {
        let mut g = Game::new(7);
        g.create("Cam", false, 0, "warrior", [0, 0, 0]);
        g.w = 400.0;
        g.h = 600.0;
        // somewhere on the highest terrace the town can reach
        let (x, y) = (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                g.map.passable(x, y) && g.map.reach[idx(x, y)] && !g.map.is_ramp(x, y)
            })
            .max_by_key(|&(x, y)| g.map.level(x, y))
            .unwrap();
        assert!(g.map.level(x, y) >= 2);
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        g.ents[0].path.clear();
        for _ in 0..90 {
            g.update(1.0 / 30.0);
        }
        let (sx, sy) = g.scr_h(g.ents[0].x, g.ents[0].y, g.ents[0].anim.vz);
        let mid = sy - CAM_BODY * g.zoom;
        assert!((sx - g.w / 2.0).abs() < 2.0, "{sx}");
        assert!((mid - g.h / 2.0).abs() < 2.0, "{mid} vs {}", g.h / 2.0);
    }

    #[test]
    fn house_walls_are_thin_and_still_hold() {
        let g = Game::new(7);
        let b = g
            .map
            .buildings
            .iter()
            .find(|b| b.vendor == V_SMITH)
            .unwrap();
        assert!(b.thin());
        let (x0, y0, x1, y1) = (b.x, b.y, b.x + b.w - 1, b.y + b.h - 1);
        // the outer ring of the house is floor to walk on (where its
        // furniture leaves it free)
        // (the left wall's, or else the right's)
        let side = |xs: i32, xi: i32| {
            (y0 + 1..y1)
                .find(|&y| g.map.passable_as(xs, y, PERSON) && g.map.passable_as(xi, y, PERSON))
        };
        let (xl, dl, yl) = match side(x0, x0 + 1) {
            Some(y) => (x0, -1, y),
            None => (
                x1,
                1,
                side(x1, x1 - 1).expect("a free place along a side wall"),
            ),
        };
        assert!((x0 + 1..x1).any(|x| g.map.passable_as(x, y0, PERSON)));
        assert!(g.map.can_step_as(xl - dl, yl, dl, 0, PERSON));
        // but no one walks through the walls round it, straight or slantwise
        for (x, y, dx, dy) in [
            (xl, yl, dl, 0),
            (x0 + 3, y0, 0, -1),
            (x1, y0 + 2, 1, 0),
            (x0 + 1, y1, 0, 1),
            (x0, y0, -1, -1),
            (xl, yl, dl, 1),
            (x1, y1, 1, 1),
        ] {
            assert!(
                !g.map.can_step_as(x, y, dx, dy, PERSON),
                "{x},{y} by {dx},{dy}"
            );
            assert!(!g.map.can_step_as(x + dx, y + dy, -dx, -dy, PERSON));
        }
        // in only by the door
        let d = (x0 + 1..x1).find(|&x| g.map.obj(x, y1) == O_DOOR).unwrap();
        assert!(g.map.can_step_as(d, y1 + 1, 0, -1, PERSON));
        assert!(
            !g.map.can_step_as(d, y1 + 1, 0, -1, BEAST),
            "a shut door holds"
        );
        // what stood a step in from the back wall now stands against it
        assert!((x0 + 1..x1).any(|x| blocks(g.map.obj(x, y0))));
        // the castle's keep keeps its thick walls
        let keep = g.map.buildings.iter().find(|b| b.vendor == V_LORD).unwrap();
        assert!(!keep.thin());
        assert_eq!(g.map.obj(keep.x, keep.y + 2), O_WALL);
    }

    #[test]
    fn stairs_take_the_player_up_the_mages_tower_and_down() {
        let mut g = Game::new(7);
        g.create("Up", false, 0, "warrior", [0, 0, 0]);
        let (bi, b) = g
            .map
            .buildings
            .iter()
            .enumerate()
            .find(|(_, b)| b.vendor == V_MAGE && b.floors.len() == 2)
            .unwrap();
        let (bx, by, w, bh) = (b.x, b.y, b.w, b.h);
        assert_eq!(b.storeys(), 3);
        let flights = g.map.flights(bi);
        let (up1, up2) = (flights[0].1.foot, flights[1].1.foot);
        assert_ne!(up1, up2, "each flight lands clear of the next");
        // in at the door, up the first flight
        g.ents[0].x = (bx + 3) as f32;
        g.ents[0].y = (by + 4) as f32;
        g.ents[0].path.clear();
        assert!(g.walk_to(up1.0, up1.1, 0), "stairs reachable");
        assert!(steps(&mut g, 10.0, |g| g.ents[0].fl == 1));
        assert_eq!(g.floor_view(), Some((bi, 1)));
        assert!(journal_has(&g, "climbest"));
        // up the second
        assert!(g.walk_to(up2.0, up2.1, 0), "second flight reachable");
        assert!(steps(&mut g, 10.0, |g| g.ents[0].fl == 2));
        // the shopkeeper below is out of sight; walls hold on the top floor
        let keeper = g.ents.iter().find(|e| {
            e.k == EK::Npc(V_MAGE) && g.map.buildings[bi].contains(e.tile().0, e.tile().1)
        });
        if let Some(k) = keeper {
            assert!(!g.ent_visible(k));
        }
        assert!(
            !g.map.can_step_as(bx, by + 2, -1, 0, g.walker(0)),
            "no walking through the wall"
        );
        assert!(
            !g.map.passable_as(bx - 1, by + 2, g.walker(0)),
            "nor off the floor"
        );
        // the floor is kept in the save
        let save = g.save();
        let mut h = Game::new(7);
        assert!(h.load(&save));
        assert_eq!(h.ents[0].fl, 2);
        // step off the stairs and back on: down a flight
        let (px, py) = g.ents[0].tile();
        let off = [(1, 0), (0, 1), (-1, 0), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| (px + dx, py + dy))
            .find(|&(x, y)| {
                g.map.passable_as(x, y, g.walker(0)) && g.map.obj_on(x, y, 2).0 != O_STAIRS
            })
            .expect("somewhere to step off the stairs");
        assert!(g.walk_to(off.0, off.1, 0));
        assert!(steps(&mut g, 4.0, |g| g.ents[0].path.is_empty()));
        assert!(g.walk_to(up2.0, up2.1, 0));
        assert!(steps(&mut g, 6.0, |g| g.ents[0].fl == 1));
        // walking past stairs never takes them: paths go round
        let free: Vec<(i32, i32)> = (by..by + bh)
            .flat_map(|y| (bx..bx + w).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                g.map.passable_as(x, y, g.walker(0)) && g.map.obj_on(x, y, 1).0 != O_STAIRS
            })
            .collect();
        let (a, z) = (free[0], free[free.len() - 1]);
        let p = g
            .map
            .find_path_as(a.0, a.1, z.0, z.1, 0, g.walker(0))
            .unwrap();
        assert!(p.iter().all(|&(x, y)| g.map.obj_on(x, y, 1).0 != O_STAIRS));
        let _ = g.render();
    }

    #[test]
    fn a_guest_lives_upstairs_at_the_pub() {
        let g = Game::new(7);
        let guest = g.ents.iter().find(|e| e.fl == 1).expect("a guest upstairs");
        let (x, y) = guest.tile();
        let b = g.map.building_at(x, y).expect("in a building");
        assert_eq!(g.map.buildings[b].vendor, V_BARKEEP);
        assert!(!g.ent_visible(guest), "not seen from the street");
        assert!(g.map.passable_as(
            x,
            y,
            Walker {
                fl: 1,
                doors: true,
                stairs: false,
                climb: false,
                sail: false,
            }
        ));
    }

    #[test]
    fn velaquara_lives_about_the_player_and_rests_beyond() {
        let mut g = Game::new(1997);
        g.create("Wanderer", false, 0, "warrior", [0, 0, 0]);
        let n = g.map.gates.len() - 8;
        let sq = g.map.gates[n - 3];
        assert_eq!(g.map.realm(sq.0, sq.1), R_VELA);
        g.ents[0].x = sq.0 as f32;
        g.ents[0].y = (sq.1 + 2) as f32;
        g.snap_camera();
        let folk: Vec<(usize, (f32, f32))> = (1..g.ents.len())
            .filter(|&i| {
                let e = &g.ents[i];
                e.k == EK::Npc(V_FOLK) && g.map.realm(e.x as i32, e.y as i32) == R_VELA
            })
            .map(|i| (i, (g.ents[i].x, g.ents[i].y)))
            .collect();
        assert!(folk.len() >= 150, "{} folk", folk.len());
        for _ in 0..30 * 40 {
            g.ents[0].hp = g.ents[0].mhp;
            g.update(1.0 / 30.0);
        }
        let (px, py) = g.ents[0].tile();
        let moved =
            |i: usize, p: (f32, f32)| (g.ents[i].x - p.0).abs() + (g.ents[i].y - p.1).abs() > 0.5;
        let away = |p: (f32, f32)| (p.0 as i32 - px).abs().max((p.1 as i32 - py).abs());
        // about the player, the townsfolk stroll
        let near: Vec<_> = folk.iter().filter(|f| away(f.1) < 16).collect();
        assert!(near.len() >= 8, "{} near", near.len());
        let strolled = near.iter().filter(|f| moved(f.0, f.1)).count();
        assert!(
            strolled * 3 >= near.len(),
            "{strolled} of {} strolled",
            near.len()
        );
        // far off, they wait where they stood
        let far: Vec<_> = folk
            .iter()
            .filter(|f| away(f.1) > VELA_AWAKE + 12)
            .collect();
        assert!(!far.is_empty());
        assert!(far.iter().all(|f| !moved(f.0, f.1)));
    }

    #[test]
    fn the_market_is_busy_with_shoppers_by_day() {
        let mut g = Game::new(1997);
        g.create("Marius", false, 0, "warrior", [0, 0, 0]);
        let day = crate::sim::DAY;
        g.time = day * 3.1;
        assert!(g.market_open());
        let m = &g.map;
        let (x0, y0, x1, y1) = m.market;
        // (Duskhold's: Shabwa's souq is a market too, beyond a moongate)
        let dusk = move |x: i32, y: i32| x >= x0 - 1 && y >= y0 - 1 && x <= x1 && y <= y1;
        let tiles = (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|&(x, y)| m.obj(x, y) == O_STALL)
            .count();
        assert_eq!(tiles, 12, "six stalls of two tiles");
        assert_eq!(m.stalls.iter().filter(|s| dusk(s.0, s.1)).count(), 12);
        assert!(m.pois.iter().any(|p| p.0 == "Market"));
        // a keeper beside every stall, selling its own wares under its own title
        // (Duskhold's: Velaquara's Saltmarket keeps its own)
        let keepers: Vec<usize> = (0..g.ents.len())
            .filter(|&i| {
                let (hx, hy) = g.ents[i].home;
                g.ents[i].k == EK::Npc(V_STALL) && g.map.in_market(hx + 1, hy) && dusk(hx, hy)
            })
            .collect();
        assert_eq!(keepers.len(), 6);
        let mut kinds = std::collections::HashSet::new();
        for &i in &keepers {
            let (hx, hy) = g.ents[i].home;
            let k = g
                .map
                .stall_kind(hx + 1, hy)
                .expect("a stall beside its keeper");
            kinds.insert(k);
            assert_eq!(g.wares(i), STALL_WARES[k]);
            assert!(
                g.ents[i].name.ends_with(STALL_TITLES[k]),
                "{}",
                g.ents[i].name
            );
        }
        assert_eq!(kinds.len(), 6, "six different stalls");
        let fish = *keepers
            .iter()
            .find(|&&i| g.ents[i].name.ends_with("the fishmonger"))
            .unwrap();
        assert!(g.wares(fish).contains(&"fish") && !g.wares(fish).contains(&"bread"));
        // every stall can be reached from the town by people
        let (sx, sy) = g.map.start;
        for &(tx, ty) in g.map.stalls.clone().iter().filter(|s| dusk(s.0, s.1)) {
            assert!(
                g.map.find_path_as(sx, sy, tx, ty, 0, PERSON).is_some(),
                "{tx},{ty}"
            );
        }
        // and a crowd goes from stall to stall
        let shoppers: Vec<usize> = (0..g.ents.len())
            .filter(|&i| {
                let e = &g.ents[i];
                e.k == EK::Npc(V_FOLK)
                    && g.map.in_market(e.home.0, e.home.1)
                    && dusk(e.home.0, e.home.1)
            })
            .collect();
        assert!(shoppers.len() >= 14, "{} shoppers", shoppers.len());
        let mut visits = std::collections::HashSet::new();
        for k in 0..30 * 90 {
            g.update(1.0 / 30.0);
            if k % 30 == 0 {
                for &i in &shoppers {
                    let t = g.ents[i].tile();
                    if g.map.stalls.contains(&t) {
                        visits.insert((i, t));
                    }
                }
            }
        }
        let at = shoppers
            .iter()
            .filter(|&&i| g.map.stalls.contains(&g.ents[i].tile()))
            .count();
        assert!(at >= 4, "{at} shoppers at the stalls");
        let movers = visits
            .iter()
            .map(|v| v.0)
            .collect::<std::collections::HashSet<_>>();
        assert!(
            movers.len() >= 10,
            "{} shoppers went shopping",
            movers.len()
        );
        assert!(
            visits.len() > movers.len(),
            "shoppers move on to other stalls"
        );
        // after dark the stalls close
        g.time = day * 3.7;
        assert!(!g.market_open());
    }

    #[test]
    fn the_village_is_built_whole_and_kept_in_peace() {
        for seed in [1997u32, 640, 7, 3] {
            let mut g = Game::new(seed);
            let m = &g.map;
            let (x0, y0, x1, y1) = m.village;
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
            let burrows: Vec<&Building> = m
                .buildings
                .iter()
                .filter(|b| b.style == WALL_BURROW)
                .collect();
            assert!(burrows.len() >= 4, "seed {seed}: {} burrows", burrows.len());
            assert!(
                burrows.iter().any(|b| b.vendor == V_BARKEEP),
                "seed {seed}: an inn"
            );
            for n in ["Mill", "Party tree", "Village", "West river"] {
                assert!(m.pois.iter().any(|p| p.0 == n), "seed {seed}: {n}");
            }
            let all = |o: u8| {
                (y0..y1)
                    .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                    .filter(move |&(x, y)| m.obj(x, y) == o)
                    .count()
            };
            assert_eq!(all(O_WHEEL), 1, "seed {seed}: one water wheel");
            assert_eq!(all(O_BIGTREE), 1, "seed {seed}: one great tree");
            // every door in the village reached from the town by people...
            let (sx, sy) = m.start;
            let doors: Vec<(i32, i32)> = burrows.iter().map(|b| (b.x + b.w / 2, b.y + 2)).collect();
            for (dx, dy) in doors {
                assert!(
                    g.map.find_path_as(sx, sy, dx, dy, 1, PERSON).is_some(),
                    "seed {seed}: house at {dx},{dy}"
                );
            }
            // ...but by no beast: the hedge and its shut gates keep them out
            let outside = (x1 + 4, cy);
            assert!(
                g.map
                    .find_path(outside.0, outside.1, cx + 6, cy, 1)
                    .is_none(),
                "seed {seed}: a beast got in"
            );
            assert!(g.map.guarded(cx, cy));
            // two rivers, bridged where the lanes cross them
            // (the North's: the empires have theirs too)
            let north = g.map.rivers.iter().filter(|r| r[0].1 < 200).count();
            assert_eq!(north, 2);
            assert!(
                (y0..y1).any(|y| (x0..x1).any(|x| g.map.tile(x, y) == T_BRIDGE)),
                "seed {seed}: a bridge in the village"
            );
            assert!(g
                .map
                .rivers
                .iter()
                .flatten()
                .all(|&(x, y)| !g.map.in_town(x, y)));
        }
        // a dark power at full strength still casts no Shadow on the village,
        // and no monster comes in however long one waits
        let pack = crate::pack::Pack::parse(
            "[pack]\nid = \"t\"\n[region.dark]\nstrength = 100\nshadow = true\n[site.orcs]\nregion = \"dark\"\nstrength = 100\n[site.hills]\nregion = \"dark\"\nstrength = 100\n",
        )
        .unwrap();
        let mut g = Game::new(1997);
        g.sim = crate::sim::Sim::new(&pack);
        g.create("Calm", false, 0, "warrior", [0, 0, 0]);
        for _ in 0..(30 * 240) {
            g.update(1.0 / 30.0);
        }
        let (x0, y0, x1, y1) = g.map.village;
        assert!((y0..y1).all(|y| (x0..x1).all(|x| g.gloom_at(x, y) == 0)));
        let hostile = g.ents.iter().filter(|e| {
            !e.dead
                && matches!(e.k, EK::Mon(m) if !MONS[m].passive)
                && g.map.in_village(e.tile().0, e.tile().1)
        });
        assert_eq!(hostile.count(), 0);
        assert!(g.ents.iter().filter(|e| e.k == EK::Npc(V_VILLAGER)).count() >= 4);
    }

    #[test]
    fn travel_from_the_map_reaches_far_places() {
        let mut g = Game::new(1997);
        g.create("Far", false, 0, "warrior", [0, 0, 0]);
        let places: Vec<(i32, i32)> = ["Village", "Orc Camp", "Graveyard", "Dragon Lair"]
            .iter()
            .map(|n| {
                let p = g.map.pois.iter().find(|p| p.0 == *n).unwrap();
                (p.1, p.2)
            })
            .collect();
        for (x, y) in places {
            let (sx, sy) = g.map.start;
            g.ents[0].x = sx as f32;
            g.ents[0].y = sy as f32;
            g.ents[0].path.clear();
            g.ui_cmd(&format!("goto:{x}:{y}"));
            assert!(!g.ents[0].path.is_empty(), "no way to {x},{y}");
            let end = *g.ents[0].path.last().unwrap();
            assert!((end.0 - x).abs().max((end.1 - y).abs()) <= 1);
        }
        // nowhere to go in the sea
        g.ui_cmd("goto:0:0");
        assert!(g.journal.iter().any(|(_, t, _)| t.contains("no way there")));
    }

    #[test]
    fn night_falls_weather_turns_and_woods_are_dim() {
        use crate::game::sky::Weather;
        use crate::sim::DAY;
        let mut g = Game::new(1997);
        g.create("Sky", false, 0, "warrior", [0, 0, 0]);
        // day, dusk, night, dawn
        let at = |g: &mut Game, f: f32| {
            g.time = DAY * (10.0 + f);
            g.daylight().0
        };
        assert_eq!(at(&mut g, 0.25), 0.0);
        let night = at(&mut g, 0.75);
        assert!(night > 0.4, "{night}");
        let dusk = at(&mut g, 0.58);
        assert!(dusk > 0.05 && dusk < night);
        let dawn = at(&mut g, 0.92);
        assert!(dawn > 0.05 && dawn < night);
        // over a season every kind of its weather comes, and it fades in
        let mut seen = std::collections::HashSet::new();
        for k in 0..400 {
            g.time = k as f32 * DAY / 2.0 + DAY * 0.25;
            let (w, f) = g.weather();
            if w != Weather::Clear {
                assert!(f > 0.0 && f <= 1.0);
            }
            seen.insert(w);
        }
        assert!(seen.contains(&Weather::Rain) && seen.contains(&Weather::Snow));
        // the HUD and journal hear of it
        let rainy = (0..400)
            .map(|k| k as f32 * DAY / 2.0 + DAY * 0.25)
            .find(|&t| {
                g.time = t;
                g.weather() == (Weather::Rain, 1.0)
            })
            .unwrap();
        g.time = rainy;
        g.update(1.0 / 30.0);
        assert!(g.hud_json().contains("rain"));
        // deep in the elven wood's forest ring, the light is dim
        let (wx, wy) = WOOD_C;
        let thick = g.canopy(wx, wy - 26);
        assert!(thick > 0.3, "{thick}");
        assert_eq!(g.canopy(g.map.start.0, g.map.start.1), 0.0);
        g.ents[0].x = wx as f32;
        g.ents[0].y = (wy - 26) as f32;
        g.ents[0].path.clear();
        for _ in 0..90 {
            g.update(1.0 / 30.0);
        }
        assert!(g.forest_view > 0.25);
        let _ = g.render();
    }

    #[test]
    fn the_elves_live_in_three_peaceful_places_beyond_the_mountains() {
        let mut g = Game::new(640);
        assert_eq!(g.map.elves.len(), 3);
        assert!(
            g.map.t.iter().filter(|&&t| t == T_MOUNT).count() > 3000,
            "real ranges"
        );
        let (sx, sy) = g.map.start;
        for n in ["Elf valley", "Elf wood", "Elf haven"] {
            let &(_, x, y) = g.map.pois.iter().find(|p| p.0 == n).unwrap();
            assert!(g.map.guarded(x, y), "{n} is guarded");
            assert!(
                g.map.find_path_as(sx, sy, x, y, 2, PERSON).is_some(),
                "{n} reachable"
            );
        }
        let elves = g.ents.iter().filter(|e| e.k == EK::Npc(V_ELF)).count();
        assert!(elves >= 12);
        assert!(
            g.map
                .buildings
                .iter()
                .filter(|b| b.style == WALL_ELVEN)
                .count()
                >= 9
        );
        assert!(g.map.o.iter().any(|&o| o == O_SHIP));
        let golden = (0..N)
            .filter(|&i| g.map.o[i] == O_BIGTREE && g.map.style[i] == GOLDEN)
            .count();
        assert!(golden >= 4, "{golden}");
    }

    #[test]
    fn render_and_ui_do_not_panic() {
        let mut g = Game::new(42);
        g.w = 390.0;
        g.h = 800.0;
        g.render();
        let _ = g.ui_json();
        g.create("R", false, 0, "custom", [MAGERY, MINING, FISHING]);
        for w in [
            Win::Paperdoll,
            Win::Pack,
            Win::Skills,
            Win::Spells,
            Win::Journal,
            Win::Quests,
            Win::Calendar(0),
            Win::Fete(1),
            Win::Help,
            Win::Bank,
            Win::Craft,
            Win::Alchemy,
            Win::Fletch,
            Win::Tailor,
            Win::Scribe,
            Win::Joinery,
            Win::Bell(7),
            Win::Track,
            Win::Res,
            Win::Map,
            Win::Chronicle,
            Win::Cities,
            Win::City(5),
            Win::Speak(5, None),
            Win::Speak(5, Some(0)),
            Win::Case,
        ] {
            g.win = w;
            let j = g.ui_json();
            assert!(j.starts_with('{'));
        }
        for _ in 0..100 {
            g.update(0.05);
            g.render();
        }
        let _ = g.hud_json();
        g.tap(200.0, 300.0);
        g.ui_cmd("open:pack");
        g.ui_cmd("buy:dagger:1");
    }

    #[test]
    fn tools_take_a_target_cursor_as_in_ultima() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("hatchet"), 1));
        let k = g.pl.pack.len() - 1;
        g.use_item(k);
        assert_eq!(g.pl.tool_target, Some(LUMBER));
        assert_eq!(
            g.pl.weapon.as_ref().unwrap().def().tool,
            LUMBER as i32,
            "in hand"
        );
        // a tree near the start
        let (px, py) = g.ents[0].tile();
        let tree = (py - 30..py + 30)
            .flat_map(|y| (px - 30..px + 30).map(move |x| (x, y)))
            .find(|&(x, y)| g.map.obj(x, y) == O_TREE && g.map.res[idx(x, y)] > 0)
            .expect("a tree");
        // not a tree: nothing
        g.tool_on(LUMBER, px, py);
        assert!(!matches!(g.pl.action, Action::Gather { .. }));
        assert!(matches!(g.pl.pending, Pending::None));
        // the tree: walked to, to chop
        g.tool_on(LUMBER, tree.0, tree.1);
        assert!(
            matches!(g.pl.pending, Pending::Gather(LUMBER, ..))
                || matches!(g.pl.action, Action::Gather { skill: LUMBER, .. })
        );
    }

    #[test]
    fn what_goes_on_out_of_sight_does_not_hurry_the_screen() {
        let mut g = Game::new(640);
        g.create("L", false, 0, "warrior", [0, 0, 0]);
        g.fx.clear();
        assert!(!g.lively());
        let (x, y) = (g.ents[0].x, g.ents[0].y);
        for (far, lively) in [(40.0, false), (5.0, true)] {
            g.fx.clear();
            g.fx.push(Fx {
                kind: 0,
                x0: x + far,
                y0: y,
                x1: x + far + 1.0,
                y1: y,
                tgt: 0,
                t: 0.0,
                dur: 1.0,
                dmg: 0,
                by_player: false,
            });
            assert_eq!(g.lively(), lively, "{far}");
        }
    }

    #[test]
    fn a_blow_lands_when_the_blade_does() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let (x, y) = g.ents[0].tile();
        let id = g.nid();
        let mi = mon_idx("wolf");
        g.ents.push(Ent::new(
            id,
            EK::Mon(mi),
            "a grey wolf".into(),
            x + 1,
            y,
            500,
        ));
        let wi = g.ents.len() - 1;
        g.ents[wi].mhp = 500;
        // swing until a blow is on its way that will land
        let mut landed = false;
        for _ in 0..60 {
            g.blows.clear();
            g.player_swing(wi);
            if let Some(b) = g.blows.first().copied() {
                if b.dmg.is_some() {
                    let hp = g.ents[wi].hp;
                    g.blows_tick(IMPACT * 0.5);
                    assert_eq!(g.ents[wi].hp, hp, "not before the blade comes down");
                    g.blows_tick(IMPACT);
                    assert!(g.ents[wi].hp < hp, "and then it lands");
                    landed = true;
                    break;
                }
            }
        }
        assert!(landed);
        // a target that has stepped out of reach is missed
        g.blows.clear();
        g.blows.push(Blow {
            t: IMPACT,
            from: g.ents[0].id,
            to: id,
            dmg: Some(30),
            crit: false,
        });
        g.ents[wi].x += 4.0;
        let hp = g.ents[wi].hp;
        g.blows_tick(1.0);
        assert_eq!(g.ents[wi].hp, hp);
    }
}
