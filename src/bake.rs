//! Sprite baker: builds humanoid figures from 3D shapes on a jointed skeleton,
//! poses them, and renders every animation frame in 8 directions into a sprite
//! atlas — the way Ultima VIII's art was rendered from 3D models.
//!
//! Rendering is "sphere splatting": every limb is a chain of overlapping
//! spheres rasterised with a depth buffer, lit from the upper left, rendered
//! at 2x and reduced, then given a dark silhouette outline.
mod abbey;
pub mod art;
pub mod carriage;
mod deep;
mod dolgrim;
mod elephant;
pub use elephant::{FRECKLE as ELEPHANT_FRECKLE, MUD as ELEPHANT_MUD};
pub mod china;
mod halls;
pub mod hill;
mod cure;
mod decked;
mod empire;
mod erg;
pub mod faces;
mod fetes;
mod furniture;
mod home;
pub mod icons;
mod isles;
mod mandapa;
mod march;
mod monkey;
mod moonhall;
mod night;
mod norse;
mod panda;
pub mod plates;
pub mod portraits;
mod rest;
mod revel;
pub mod revue;
pub mod road;
mod rooms;
mod shore;
mod skar;
pub mod towns;
pub mod treefolk;
mod trees;
mod tropic;
mod vela;
pub mod warm;
pub mod wilds;
mod witch;
mod wonders;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// art pixels per tile unit (a floor tile is 64 px wide)
pub const K: f32 = 45.254_834;
pub const FW: usize = 64;
pub const FH: usize = 72;
pub const AX: f32 = 32.0;
pub const AY: f32 = 64.0;
pub const COLS: usize = 16;
/// directions actually rendered; the other three are mirrored
pub const RDIRS: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anim {
    Idle,
    Look,
    Walk,
    Run,
    Stance,
    Ready,
    Advance,
    Attack,
    Work,
    Cast,
    Hit,
    Block,
    Kick,
    Talk,
    Die,
}
use Anim::*;
/// Pagan-style animation sets: each kind of figure only bakes what it uses.
const PLAYER_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 3),
    (Walk, 12),
    (Run, 8),
    (Stance, 2),
    (Ready, 3),
    (Advance, 4),
    (Attack, 5),
    (Block, 2),
    (Kick, 4),
    (Work, 4),
    (Cast, 4),
    (Hit, 2),
    (Die, 5),
];
const NPC_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 3),
    (Talk, 3),
    (Walk, 12),
    (Stance, 2),
    (Attack, 5),
    (Hit, 2),
    (Die, 5),
];
const MON_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 3),
    (Walk, 12),
    (Run, 8),
    (Stance, 2),
    (Advance, 4),
    (Attack, 5),
    (Cast, 4),
    (Hit, 2),
    (Die, 5),
];
const BEAST_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Walk, 8),
    (Stance, 2),
    (Attack, 5),
    (Cast, 4),
    (Hit, 2),
    (Die, 5),
];

/// the beasts of the streets: `Look` is their loop of grazing, rooting,
/// sniffing the ground or (a cat) sitting, and they run when they flee
const STREET_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 4),
    (Walk, 8),
    (Run, 6),
    (Hit, 2),
    (Die, 5),
];
/// an elephant: `Look` is its meal, the trunk lifting grass to its mouth;
/// `Run` is its charge, `Stance` its warning (`bake/elephant.rs`)
const ELEPHANT_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 4),
    (Walk, 8),
    (Run, 6),
    (Stance, 2),
    (Attack, 5),
    (Hit, 2),
    (Die, 5),
];
/// a pigeon: `Look` is pecking at the ground, `Run` is flying
const BIRD_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 4),
    (Walk, 6),
    (Run, 6),
    (Hit, 2),
    (Die, 4),
];

/// Cthulhu: he wades, strikes, calls on the deep, and sinks when he dies
const CTHULHU_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Walk, 4),
    (Attack, 5),
    (Cast, 4),
    (Hit, 2),
    (Die, 5),
];

/// a walking tree: it never runs, and stands rather than takes a stance
/// a hut on hen's legs: `Look` is its kneeling, from up to down
const HUT_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 5),
    (Walk, 8),
    (Attack, 4),
    (Hit, 1),
    (Die, 4),
];
const BROOM_ANIMS: &[(Anim, usize)] = &[(Idle, 2)];
const TREE_ANIMS: &[(Anim, usize)] = &[(Idle, 2), (Walk, 8), (Attack, 5), (Hit, 2), (Die, 5)];

/// a horse: grazing stands in for looking about, and it gallops
const HORSE_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 3),
    (Walk, 8),
    (Run, 6),
    (Hit, 2),
    (Die, 5),
];
/// a rider: what can be done from the saddle (a thrown rider falls on foot)
const RIDER_ANIMS: &[(Anim, usize)] = &[
    (Idle, 2),
    (Look, 3),
    (Walk, 8),
    (Run, 6),
    (Stance, 2),
    (Attack, 5),
    (Work, 4),
    (Cast, 4),
    (Hit, 2),
];

pub fn anims(look: &Look) -> &'static [(Anim, usize)] {
    match look.body_type {
        Body::Horse => return HORSE_ANIMS,
        Body::Dog
        | Body::Cat
        | Body::Cow
        | Body::Camel
        | Body::Pig
        | Body::Sheep
        | Body::Monkey
        | Body::Panda => return STREET_ANIMS,
        Body::Bird => return BIRD_ANIMS,
        Body::Cthulhu | Body::Serpent => return CTHULHU_ANIMS,
        Body::Tree => return TREE_ANIMS,
        Body::Hut if look.bulk == 1 => return BROOM_ANIMS,
        Body::Hut => return HUT_ANIMS,
        Body::Elephant => return ELEPHANT_ANIMS,
        _ => {}
    }
    if look.body_type != Body::Human {
        return BEAST_ANIMS;
    }
    if look.mount != 0 {
        return RIDER_ANIMS;
    }
    match look.role {
        0 => PLAYER_ANIMS,
        1 => NPC_ANIMS,
        _ => MON_ANIMS,
    }
}
pub fn frames_per_dir(look: &Look) -> usize {
    anims(look).iter().map(|a| a.1).sum()
}
pub fn total_frames(look: &Look) -> usize {
    RDIRS * frames_per_dir(look)
}
fn fallback(a: Anim) -> Anim {
    match a {
        Run | Advance => Walk,
        Look | Talk => Idle,
        Ready | Block | Cast => Stance,
        Kick | Work => Attack,
        _ => Idle,
    }
}
/// (first frame, frame count) of an animation in this look's layout, using
/// the nearest stand-in when the figure has no such animation.
pub fn slot(look: &Look, a: Anim) -> (usize, usize) {
    let mut a = a;
    for _ in 0..3 {
        let mut off = 0;
        for &(b, n) in anims(look).iter() {
            if b == a {
                return (off, n);
            }
            off += n;
        }
        a = fallback(a);
    }
    (0, 1)
}
/// atlas frame for an animation at `phase` (0..1) facing `dir8`
pub fn frame_index(look: &Look, a: Anim, phase: f32, dir8: u8) -> (usize, bool) {
    let (r, flip) = dir_frame(dir8);
    let (off, n) = slot(look, a);
    let f = ((phase.clamp(0.0, 0.999) * n as f32) as usize).min(n - 1);
    (r * frames_per_dir(look) + off + f, flip)
}

/// The tile-space direction table used by the game (N, NE, E, SE, S, SW, W, NW).
/// Rendered directions are SE, E, NE, N, NW; S, SW, W are mirrors of E, NE, N.
pub fn dir_frame(dir8: u8) -> (usize, bool) {
    match dir8 & 7 {
        3 => (0, false),
        2 => (1, false),
        1 => (2, false),
        0 => (3, false),
        7 => (4, false),
        4 => (1, true),
        5 => (2, true),
        _ => (3, true),
    }
}
const RENDER_DIRS: [(f32, f32); RDIRS] = [
    (1.0, 1.0),
    (1.0, 0.0),
    (1.0, -1.0),
    (0.0, -1.0),
    (-1.0, -1.0),
];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Body {
    Human,
    Rabbit,
    Rat,
    Wolf,
    Bat,
    Slime,
    Dragon,
    Horse,
    Spider,
    // the beasts of the streets
    Dog,
    Cat,
    Cow,
    Pig,
    /// a sheep of the farms
    Sheep,
    /// a pigeon
    Bird,
    /// a monkey of the southern cities: a macaque or a langur
    Monkey,
    /// a giant panda of the bamboo groves
    Panda,
    /// Cthulhu, waist-deep in the sea
    Cthulhu,
    /// a great crab of the shore
    Crab,
    /// a sea serpent, coiled in the water (`bake/deep.rs`)
    Serpent,
    /// a tiger of the southern jungles: a great striped cat
    Tiger,
    /// a walking tree of the old woods (`bake/treefolk.rs`)
    Tree,
    /// an elephant of the southern lowlands (`bake/elephant.rs`)
    Elephant,
    /// a witch's hut on hen's legs; `bulk` 1, a witch on her broom
    /// (`bake/witch.rs`)
    Hut,
    /// a camel of the desert: long-legged, one hump, a long neck curving up
    Camel,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Weapon {
    None,
    Sword,
    Axe,
    Mace,
    Staff,
    Halberd,
    Club,
    Pick,
    Pole,
    Bow,
}

/// Everything that decides how a figure looks. Colours are 0xRRGGBBAA, 0 = absent.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Look {
    pub body_type: Body,
    /// 0 player, 1 townsfolk, 2 monster: decides which animations are baked
    pub role: u8,
    pub scale: u16,
    pub skin: u32,
    pub body: u32,
    pub legs: u32,
    pub boots: u32,
    pub metal_body: bool,
    pub robe: bool,
    pub skirt: bool,
    pub hair: u32,
    /// long hair; on a monkey, a langur's long tail
    pub long_hair: bool,
    pub helm: u32,
    pub hat: u32,
    /// a cloth hood over the head and shoulders
    pub hood: u32,
    pub weapon: Weapon,
    pub shield: u32,
    pub heads: u8,
    pub skeleton: bool,
    pub eyes: u32,
    pub bulk: u8,
    pub hunch: u8,
    pub zombie: bool,
    pub female: bool,
    /// riding: the horse's coat (0 = on foot); for a horse, its own coat is `skin`
    pub mount: u32,
    /// a horse's mane and tail
    pub mane: u32,
    /// a horse's tack: 0 none, 1 a halter, 2 saddle and bridle
    pub tack: u8,
    /// tusks jutting from the lower jaw
    pub tusks: bool,
    /// long pointed ears
    pub ears: bool,
    /// shaggy furs over the shoulders (0 = none)
    pub furs: u32,
    /// a market basket on the left arm
    pub basket: bool,
    /// a lit lantern: hung from the left hand, or from the right hip when
    /// a shield is on the left arm (the player's, after dark)
    pub lantern: bool,
    /// ...and filled with starlight in Asterhal: cold white behind the glass
    pub starlamp: bool,
    /// a wrapped turban (0 = none)
    pub turban: u32,
    /// a cloth drape from the left shoulder across to the right hip: a
    /// sari's end, or a shawl (0 = none)
    pub sash: u32,
    /// a four-legged beast's stripes (a tiger's), 0 = none
    pub stripes: u32,
    /// a full beard from the chin down over the chest, with a moustache
    /// (0 = none)
    pub beard: u32,
    /// a beast's markings: a dog's pale chest, muzzle and paws, a pig's
    /// spots (0 = none)
    pub patch: u32,
    /// a cow's horns, bone or painted (0 = bone)
    pub horns: u32,
    /// a sheep shorn of its fleece (`game/tailoring.rs`)
    pub shorn: bool,
    /// a demon's wings, membrane of this colour, with horns (in `horns`) and
    /// a mane of fire: the Bane of Dolgrim (0 = none)
    pub wings: u32,
    /// a crest of horsehair across the helm, a Roman soldier's (0 = none)
    pub crest: u32,
    /// a broad cone of woven straw over the head, China's sun hat (0 = none)
    pub douli: u32,
    /// the hair gathered up in a knot on the crown, a pin through it
    pub topknot: bool,
    /// riding an elephant, not a horse: `mount` is its hide
    /// (`bake/elephant.rs`)
    pub on_elephant: bool,
}

impl Look {
    pub fn human(skin: u32, body: u32, legs: u32) -> Look {
        Look {
            body_type: Body::Human,
            role: 2,
            scale: 100,
            skin,
            body,
            legs,
            boots: 0x3a2a1aff,
            metal_body: false,
            robe: false,
            skirt: false,
            hair: 0,
            long_hair: false,
            helm: 0,
            hat: 0,
            hood: 0,
            weapon: Weapon::None,
            shield: 0,
            heads: 1,
            skeleton: false,
            eyes: 0,
            bulk: 0,
            hunch: 0,
            zombie: false,
            female: false,
            mount: 0,
            mane: 0,
            tack: 0,
            tusks: false,
            ears: false,
            furs: 0,
            basket: false,
            lantern: false,
            starlamp: false,
            turban: 0,
            sash: 0,
            stripes: 0,
            beard: 0,
            patch: 0,
            horns: 0,
            shorn: false,
            wings: 0,
            crest: 0,
            douli: 0,
            topknot: false,
            on_elephant: false,
        }
    }
    pub fn creature(body: Body, color: u32, scale: u16) -> Look {
        let mut l = Look::human(color, color, color);
        l.body_type = body;
        l.scale = scale;
        l
    }
    pub fn key(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.hash(&mut h);
        h.finish()
    }
    pub fn s(&self) -> f32 {
        self.scale as f32 / 100.0
    }
    /// a horse, or someone riding one: long, and reaching out towards the viewer
    pub fn equine(&self) -> bool {
        self.body_type == Body::Horse || self.mount != 0
    }
    /// extra frame room for wide creatures
    fn room(&self) -> (f32, f32) {
        match self.body_type {
            Body::Dragon => (1.8, 1.55),
            Body::Bat => (1.2, 1.0),
            Body::Spider => (1.35, 1.0),
            Body::Cow => (1.5, 1.4),
            Body::Camel => (1.6, 1.75),
            Body::Cthulhu => (1.3, 0.85),
            Body::Serpent => (1.5, 0.9),
            Body::Pig => (1.1, 1.2),
            Body::Sheep => (1.15, 1.25),
            Body::Dog => (1.0, 1.15),
            Body::Tiger => (1.25, 1.05),
            // small beasts drawn large: their frames needn't be
            Body::Bird => (0.6, 0.55),
            Body::Cat => (0.8, 0.7),
            Body::Monkey => (0.95, 0.85),
            Body::Panda => (1.5, 1.45),
            // the Raja's war-cloth hangs out wide as it falls
            // (and a mammoth's wool)
            Body::Elephant if self.tack != 0 || self.mane != 0 => (2.35, 1.75),
            Body::Elephant => (2.15, 1.68),
            // as tall as an oak, its arms and crown reaching wide
            Body::Tree => (1.3, 1.15),
            Body::Hut if self.bulk == 1 => (1.7, 1.1),
            Body::Hut => (1.2, 1.25),
            // a mahout up on an elephant's neck
            _ if self.mount != 0 && self.on_elephant && self.mane != 0 => (2.45, 2.1),
            _ if self.mount != 0 && self.on_elephant => (2.1, 1.88),
            _ if self.equine() => (1.8, 1.4),
            _ if self.wings != 0 => (2.0, 1.2),
            _ => (1.0, 1.0),
        }
    }
    pub fn frame_size(&self) -> (usize, usize) {
        let s = self.s();
        let (mx, my) = self.room();
        (
            (FW as f32 * s * mx).ceil() as usize,
            (FH as f32 * s * my).ceil() as usize,
        )
    }
    pub fn anchor(&self) -> (f32, f32) {
        let (fw, fh) = self.frame_size();
        // a horse facing the viewer reaches below its centre with head and forelegs
        let foot = if self.mount != 0 && self.on_elephant {
            28.0
        } else if self.equine() {
            20.0
        } else if self.body_type == Body::Cow {
            24.0
        } else if self.body_type == Body::Elephant {
            // its trunk and tusks reach out towards the viewer
            28.0
        } else if matches!(
            self.body_type,
            Body::Dog | Body::Pig | Body::Sheep | Body::Panda
        ) {
            16.0
        } else if self.body_type == Body::Monkey {
            // a sitting langur's tail lies out towards the viewer
            18.0
        } else {
            8.0
        };
        (fw as f32 / 2.0, fh as f32 - foot * self.s())
    }
}

pub struct Atlas {
    pub w: usize,
    pub h: usize,
    pub fw: usize,
    pub fh: usize,
    pub rgba: Vec<u8>,
}

// ------------------------------------------------------------------ pose
#[derive(Clone, Copy, Default, Debug)]
struct Pose {
    lean: f32,
    twist: f32,
    fall: f32,
    sink: f32,
    /// 0 = right (weapon) side, 1 = left (shield) side
    sh: [f32; 2],
    roll: [f32; 2],
    el: [f32; 2],
    hip: [f32; 2],
    knee: [f32; 2],
    wrist: f32,
    head_tilt: f32,
    head_yaw: f32,
    /// legs rolled outwards (thigh, shin): astride a horse they part around its barrel
    spread: [f32; 2],
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mixf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn pose_for(a: Anim, f: usize, n: usize, look: &Look) -> Pose {
    let tau = std::f32::consts::TAU;
    let p = if n > 1 {
        f as f32 / (n - 1) as f32
    } else {
        0.0
    };
    let mut q = Pose {
        sh: [0.12, 0.12],
        roll: [0.14, 0.14],
        el: [0.3, 0.3],
        wrist: 1.1,
        spread: [0.03, 0.03],
        ..Default::default()
    };
    let hunch = look.hunch as f32 / 100.0;
    q.lean = hunch;
    match a {
        Anim::Idle => {
            let b = (f as f32 / n as f32 * tau).sin();
            q.sink = 0.012 * b;
            q.sh = [0.1 + 0.03 * b, 0.1 + 0.03 * b];
        }
        Anim::Walk => {
            let ph = f as f32 / n as f32 * tau;
            let (s, c) = (ph.sin(), ph.cos());
            // a long stride, so the foot on the ground keeps pace with the
            // ground going by instead of sliding over it
            q.hip = [0.6 * s, -0.6 * s];
            q.knee = [0.12 + 0.9 * c.max(0.0), 0.12 + 0.9 * (-c).max(0.0)];
            q.sh = [-0.38 * s, 0.38 * s];
            q.el = [0.35 + 0.2 * s.max(0.0), 0.35 + 0.2 * (-s).max(0.0)];
            q.sink = 0.025 * (2.0 * ph).cos().abs();
            q.lean += 0.06;
            q.twist = 0.08 * s;
        }
        Anim::Run => {
            let ph = f as f32 / n as f32 * tau;
            let (s, c) = (ph.sin(), ph.cos());
            q.hip = [0.8 * s, -0.8 * s];
            q.knee = [0.2 + 1.2 * c.max(0.0), 0.2 + 1.2 * (-c).max(0.0)];
            q.sh = [-0.65 * s, 0.65 * s];
            q.el = [1.3, 1.3];
            q.roll = [0.2, 0.2];
            q.sink = 0.05 * (2.0 * ph).cos().abs();
            q.lean += 0.25;
            q.twist = 0.12 * s;
        }
        Anim::Look => {
            q.head_yaw = [0.75, 0.0, -0.75][f.min(2)];
            q.twist = q.head_yaw * 0.15;
        }
        Anim::Talk => {
            let g = [0.0f32, 1.0, 0.5][f.min(2)];
            q.sh = [0.5 + 0.6 * g, 0.15 + 0.3 * (1.0 - g)];
            q.el = [0.9 - 0.3 * g, 0.5];
            q.roll = [0.35, 0.25];
            q.head_tilt = 0.1 * g;
            q.head_yaw = 0.15 * (g - 0.5);
        }
        Anim::Ready => {
            // reach across to the hip, draw, come up to guard
            let (sh, el, roll) = match f {
                0 => (0.35, 1.7, -0.45),
                1 => (1.4, 1.1, 0.0),
                _ => (0.95, 1.05, 0.2),
            };
            q.sh = [sh, 0.6];
            q.el = [el, 0.9];
            q.roll = [roll, 0.2];
            q.wrist = 0.6;
            q.twist = -0.25 * (2 - f.min(2)) as f32;
        }
        Anim::Advance => {
            let ph = f as f32 / n as f32 * tau;
            q.sh = [0.95, 0.75];
            q.el = [1.05, 1.1];
            q.roll = [0.2, 0.25];
            q.wrist = 0.55;
            q.hip = [0.3 + 0.3 * ph.sin(), -0.15 - 0.3 * ph.sin()];
            q.knee = [
                0.4 + 0.3 * ph.cos().max(0.0),
                0.35 + 0.3 * (-ph.cos()).max(0.0),
            ];
            q.lean += 0.12;
            q.twist = -0.2;
        }
        Anim::Stance => {
            let b = (f as f32 / n as f32 * tau).sin();
            q.sh = [0.95, 0.75];
            q.el = [1.05, 1.1];
            q.roll = [0.2, 0.25];
            q.wrist = 0.55;
            q.hip = [0.28, -0.18];
            q.knee = [0.35, 0.3];
            q.lean += 0.1;
            q.twist = -0.2;
            q.sink = 0.01 * b;
        }
        Anim::Attack => {
            // wind-up, strike, recover
            let (sh, el, tw, ln) = if p < 0.35 {
                let t = ease(p / 0.35);
                (
                    mixf(0.95, 2.7, t),
                    mixf(1.05, 1.35, t),
                    mixf(-0.2, -0.55, t),
                    0.05,
                )
            } else if p < 0.7 {
                let t = ease((p - 0.35) / 0.35);
                (
                    mixf(2.7, 0.55, t),
                    mixf(1.35, 0.15, t),
                    mixf(-0.55, 0.45, t),
                    mixf(0.05, 0.3, t),
                )
            } else {
                let t = ease((p - 0.7) / 0.3);
                (
                    mixf(0.55, 0.95, t),
                    mixf(0.15, 1.05, t),
                    mixf(0.45, -0.2, t),
                    mixf(0.3, 0.1, t),
                )
            };
            q.sh = [sh, 0.7];
            q.el = [el, 1.1];
            q.roll = [0.15, 0.3];
            q.twist = tw;
            q.lean += ln;
            q.wrist = 0.35;
            q.hip = [0.4 * ln / 0.3, -0.2];
            q.knee = [0.35, 0.25];
        }
        Anim::Work => {
            // two-handed overhead chop / pick swing
            let up = (p * std::f32::consts::PI).sin();
            let sh = mixf(0.7, 2.9, up);
            q.sh = [sh, sh];
            q.el = [mixf(0.2, 0.9, up), mixf(0.2, 0.9, up)];
            q.roll = [-0.05, -0.05];
            q.lean += mixf(0.45, 0.05, up);
            q.wrist = 0.25;
            q.hip = [0.25, -0.2];
            q.knee = [0.35, 0.3];
        }
        Anim::Cast => {
            let t = ease(p);
            q.sh = [mixf(2.6, 1.55, t), mixf(2.6, 1.55, t)];
            q.el = [mixf(0.5, 0.05, t), mixf(0.5, 0.05, t)];
            q.roll = [0.35, 0.35];
            q.lean += mixf(-0.12, 0.12, t);
            q.head_tilt = mixf(-0.3, 0.1, t);
            q.wrist = 1.3;
        }
        Anim::Hit => {
            let t = if f == 0 { 1.0 } else { 0.55 };
            q.lean += -0.32 * t;
            q.sh = [0.5 * t, 0.6 * t];
            q.roll = [0.7 * t, 0.7 * t];
            q.el = [0.6, 0.6];
            q.hip = [-0.25 * t, 0.15 * t];
            q.knee = [0.3 * t, 0.2];
            q.head_tilt = -0.4 * t;
        }
        Anim::Block => {
            // shield (or forearm) up in front, blade held across as a guard
            let b = f as f32 * 0.04;
            q.sh = [1.25 + b, 1.45 + b];
            q.el = [1.35, 0.8];
            q.roll = [0.05, 0.05];
            q.wrist = 0.15;
            q.twist = 0.15;
            q.lean -= 0.06;
            q.hip = [0.3, -0.2];
            q.knee = [0.45, 0.35];
            q.head_tilt = 0.15;
        }
        Anim::Kick => {
            // chamber, strike, recoil, set down
            let (hip, knee, lean) = match f {
                0 => (0.95, 1.45, 0.0),
                1 => (1.45, 0.08, -0.28),
                2 => (1.05, 0.95, -0.12),
                _ => (0.35, 0.35, 0.0),
            };
            q.hip = [hip, -0.1];
            q.knee = [knee, 0.25];
            q.lean += lean;
            q.sh = [0.5, 0.6];
            q.roll = [0.55, 0.55];
            q.el = [0.6, 0.6];
            q.wrist = 0.8;
        }
        Anim::Die => {
            let t = ease(p);
            let buckle = (t * 2.2).min(1.0);
            q.knee = [
                mixf(0.0, 1.4, buckle) * (1.0 - t * 0.85),
                mixf(0.0, 1.2, buckle) * (1.0 - t * 0.85),
            ];
            q.hip = [
                mixf(0.0, 0.9, buckle) * (1.0 - t * 0.8),
                mixf(0.0, 0.7, buckle) * (1.0 - t * 0.8),
            ];
            q.fall = -1.5 * t;
            q.sh = [mixf(0.2, 2.2, t), mixf(0.2, 2.0, t)];
            q.roll = [mixf(0.2, 0.9, t), mixf(0.2, 1.0, t)];
            q.el = [0.4, 0.5];
            q.head_tilt = -0.3 * t;
        }
    }
    if look.zombie && !matches!(a, Anim::Attack | Anim::Die | Anim::Work) {
        q.sh = [1.4, 1.35];
        q.el = [0.15, 0.2];
        q.roll = [0.05, 0.05];
    }
    q
}

// ------------------------------------------------------------------ geometry
type V3 = [f32; 3];
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn rotz(v: V3, a: f32) -> V3 {
    let (s, c) = a.sin_cos();
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]]
}

#[derive(Clone, Copy)]
enum Mat {
    Matte,
    Metal,
    Glow,
    Bone,
    Hair,
    Membrane,
    /// foliage: lit like cloth, broken up into clumps of light and dark leaves
    Leaf,
    /// a tree's leaves, each lit as part of the clump it belongs to (see
    /// `Prim::vol`): warm and bright where the light falls on the mass, cool
    /// and deep in its shade, with glints and gaps between the leaves
    Foliage,
    /// clothing: deeper shadows than plain matte, with faint fold streaks
    Cloth,
    /// sawn timber: grain running along each board's long side, the seams
    /// between planks on wide faces, and the odd knot
    Wood,
    /// dressed stone: courses of blocks with mortar between, each block its
    /// own shade (flagstones on a top face)
    Stone,
    /// a small detail a pixel artist would always set down, however small it
    /// comes out (the eyes in a face): lit as matte, but wherever it shows at
    /// all it takes the whole pixel instead of being averaged away
    Detail,
}

/// a primitive in local model space (metres): a tapered chain of spheres
struct Prim {
    a: V3,
    b: V3,
    ra: f32,
    rb: f32,
    color: u32,
    mat: Mat,
    /// the mass this shape belongs to (centre, radius): its surface is lit
    /// mostly as that mass's, so a clump of leaves reads as one form
    vol: Option<(V3, f32)>,
}

/// lateral unit vector pointing to the figure's right, after torso twist
fn lat(twist: f32) -> V3 {
    rotz([0.0, 1.0, 0.0], twist)
}
/// limb direction: angle from straight down, swung forward, rolled outwards
fn limb_dir(angle: f32, roll: f32, side: f32, twist: f32) -> V3 {
    rotz(
        [
            angle.sin() * roll.cos(),
            side * roll.sin(),
            -angle.cos() * roll.cos(),
        ],
        twist,
    )
}

fn build(look: &Look, q: &Pose) -> Vec<Prim> {
    let mut v = vec![];
    let bulk = 1.0 + look.bulk as f32 / 100.0;
    let thin = if look.skeleton { 0.55 } else { 1.0 };
    let shoulder_w = if look.female { 0.17 } else { 0.19 } * bulk;
    let pel = [0.0, 0.0, 0.95 - q.sink];
    let sd = [q.lean.sin(), 0.0, q.lean.cos()];
    let chest = add(pel, mul(sd, 0.47));
    let la = lat(q.twist);
    let head_c = add(chest, add(mul(sd, 0.25), [q.head_tilt * 0.06, 0.0, 0.0]));
    let mut p = |a: V3, b: V3, ra: f32, rb: f32, color: u32, mat: Mat| {
        v.push(Prim {
            a,
            b,
            ra,
            rb,
            color,
            mat,
            vol: None,
        })
    };
    let skin_mat = if look.skeleton { Mat::Bone } else { Mat::Matte };
    let body_mat = if look.metal_body {
        Mat::Metal
    } else if look.skeleton {
        Mat::Bone
    } else {
        Mat::Cloth
    };

    // legs
    for (i, side) in [(0usize, 1.0f32), (1, -1.0)] {
        let hip = add(pel, [0.0, side * 0.1 * bulk, -0.06]);
        let d1 = limb_dir(q.hip[i], q.spread[0], side, 0.0);
        let knee = add(hip, mul(d1, 0.44));
        let d2 = limb_dir(q.hip[i] - q.knee[i], q.spread[1], side, 0.0);
        let ankle = add(knee, mul(d2, 0.44));
        let leg_col = if look.robe { look.body } else { look.legs };
        p(
            hip,
            knee,
            0.08 * bulk * thin,
            0.06 * bulk * thin,
            leg_col,
            if look.skeleton { Mat::Bone } else { Mat::Cloth },
        );
        p(
            knee,
            ankle,
            0.058 * bulk * thin,
            0.045 * bulk * thin,
            leg_col,
            if look.skeleton { Mat::Bone } else { Mat::Cloth },
        );
        // and the feet too: big boots plant a figure on the ground
        let toe = add(
            ankle,
            [0.19 * (q.hip[i] - q.knee[i]).cos().max(0.3), 0.0, -0.03],
        );
        p(
            ankle,
            toe,
            0.058 * bulk,
            0.048 * bulk,
            if look.skeleton { look.skin } else { look.boots },
            if look.skeleton { Mat::Bone } else { Mat::Matte },
        );
    }
    // pelvis and torso
    let hipl = add(pel, mul(la, -0.1 * bulk));
    let hipr = add(pel, mul(la, 0.1 * bulk));
    p(
        hipl,
        hipr,
        0.12 * bulk * thin.max(0.8),
        0.12 * bulk * thin.max(0.8),
        if look.robe { look.body } else { look.legs },
        body_mat,
    );
    let belly = add(pel, mul(sd, 0.06));
    if look.skeleton {
        // spine and a rib cage
        p(belly, chest, 0.04, 0.05, look.body, Mat::Bone);
        for k in 0..4 {
            let c = add(pel, mul(sd, 0.22 + k as f32 * 0.08));
            p(
                add(c, mul(la, -0.1)),
                add(c, mul(la, 0.1)),
                0.035,
                0.035,
                look.body,
                Mat::Bone,
            );
        }
    } else {
        p(belly, chest, 0.15 * bulk, 0.17 * bulk, look.body, body_mat);
    }
    let shl = add(chest, mul(la, -shoulder_w));
    let shr = add(chest, mul(la, shoulder_w));
    p(
        shl,
        shr,
        0.08 * bulk * thin.max(0.6),
        0.08 * bulk * thin.max(0.6),
        look.body,
        body_mat,
    );
    if look.robe {
        // in the saddle the skirts fall over the horse's flanks, not to the ground
        let hem_z = if look.mount != 0 { pel[2] - 0.42 } else { 0.06 };
        let hem = [pel[0] - 0.02, pel[1], hem_z];
        p(
            add(pel, [0.0, 0.0, 0.05]),
            hem,
            0.17 * bulk,
            0.3 * bulk,
            look.body,
            Mat::Cloth,
        );
    } else if look.skirt {
        p(
            add(pel, [0.0, 0.0, 0.02]),
            add(pel, [0.0, 0.0, -0.24]),
            0.16 * bulk,
            0.2 * bulk,
            look.body,
            body_mat,
        );
    }
    // belt
    if !look.skeleton && !look.robe {
        p(
            add(pel, mul(la, -0.13 * bulk)),
            add(pel, mul(la, 0.13 * bulk)),
            0.045,
            0.045,
            0x2a1c10ff,
            Mat::Matte,
        );
    }
    // the small things that make a figure read as dressed
    if !look.skeleton {
        let dark_leather = 0x2a1c10ff;
        if !look.robe {
            // boot shafts up the shin
            for (i, side) in [(0usize, 1.0f32), (1, -1.0)] {
                let hip = add(pel, [0.0, side * 0.1 * bulk, -0.06]);
                let d1 = limb_dir(q.hip[i], q.spread[0], side, 0.0);
                let knee = add(hip, mul(d1, 0.44));
                let d2 = limb_dir(q.hip[i] - q.knee[i], q.spread[1], side, 0.0);
                let ankle = add(knee, mul(d2, 0.44));
                let cuff = add(knee, mul(d2, 0.2));
                p(
                    cuff,
                    ankle,
                    0.056 * bulk,
                    0.05 * bulk,
                    look.boots,
                    Mat::Hair,
                );
                p(
                    cuff,
                    cuff,
                    0.062 * bulk,
                    0.062 * bulk,
                    shade_col(look.boots, 0.8),
                    Mat::Hair,
                );
            }
            // a buckle at the front of the belt and a pouch at the hip
            let fwd = rotz([1.0, 0.0, 0.0], q.twist * 0.5);
            let buckle = add(pel, mul(fwd, 0.12 * bulk));
            p(buckle, buckle, 0.028, 0.028, 0xc8a050ff, Mat::Metal);
            let pouch = add(add(pel, mul(la, -0.14 * bulk)), [0.0, 0.0, -0.08]);
            p(
                pouch,
                add(pouch, [0.0, 0.0, -0.06]),
                0.05,
                0.045,
                0x5a3c22ff,
                Mat::Hair,
            );
        }
        if look.furs != 0 {
            // pelts over the shoulders: shaggy, wide, a tail of fur down the back
            for sh in [shl, shr] {
                let c = add(sh, [0.0, 0.0, 0.04]);
                p(c, c, 0.115 * bulk, 0.115 * bulk, look.furs, Mat::Hair);
            }
            let nape = add(chest, add(mul(sd, 0.05), [-0.08, 0.0, 0.0]));
            p(
                add(nape, mul(la, -0.12 * bulk)),
                add(nape, mul(la, 0.12 * bulk)),
                0.09 * bulk,
                0.09 * bulk,
                shade_col(look.furs, 0.85),
                Mat::Hair,
            );
        } else if look.metal_body {
            // shoulder plates
            for sh in [shl, shr] {
                let c = add(sh, [0.0, 0.0, 0.03]);
                p(
                    c,
                    c,
                    0.095 * bulk,
                    0.095 * bulk,
                    shade_col(look.body, 1.1),
                    Mat::Metal,
                );
            }
        } else {
            // a collar where the tunic meets the neck
            let neck = add(chest, mul(sd, 0.07));
            p(
                add(neck, mul(la, -0.07)),
                add(neck, mul(la, 0.07)),
                0.045,
                0.045,
                shade_col(look.body, 0.7),
                Mat::Cloth,
            );
        }
        let _ = dark_leather;
        if look.sash != 0 && !look.metal_body {
            // over the left shoulder, across the chest to the right hip,
            // and down the back from the same shoulder
            let tf = rotz([1.0, 0.0, 0.0], q.twist);
            let top = add(add(shl, mul(tf, 0.02)), [0.0, 0.0, 0.05]);
            let hip = add(add(pel, mul(la, 0.11 * bulk)), mul(tf, 0.12 * bulk));
            let mid = add(
                add(lerp3(top, hip, 0.5), mul(tf, 0.06 * bulk)),
                [0.0, 0.0, 0.0],
            );
            p(top, mid, 0.05, 0.05, look.sash, Mat::Cloth);
            p(mid, hip, 0.05, 0.05, look.sash, Mat::Cloth);
            let back = add(add(pel, mul(la, -0.06 * bulk)), mul(tf, -0.12 * bulk));
            p(
                top,
                back,
                0.045,
                0.045,
                shade_col(look.sash, 0.85),
                Mat::Cloth,
            );
        }
    }
    // arms (0 = right / weapon)
    let mut hands = [[0.0f32; 3]; 2];
    let mut fdir = [[0.0f32; 3]; 2];
    for (i, side) in [(0usize, 1.0f32), (1, -1.0)] {
        let s = if i == 0 { shr } else { shl };
        let d1 = limb_dir(q.sh[i], q.roll[i], side, q.twist);
        let el = add(s, mul(d1, 0.29));
        let d2 = limb_dir(q.sh[i] + q.el[i], q.roll[i], side, q.twist);
        let wr = add(el, mul(d2, 0.27));
        let sleeve = if look.robe || look.metal_body {
            look.body
        } else {
            look.skin
        };
        p(
            s,
            el,
            0.06 * bulk * thin,
            0.05 * bulk * thin,
            sleeve,
            if look.metal_body {
                Mat::Metal
            } else {
                skin_mat
            },
        );
        p(
            el,
            wr,
            0.05 * bulk * thin,
            0.04 * bulk * thin,
            look.skin,
            skin_mat,
        );
        // hands a little large, as a sprite artist draws them, so they read
        p(wr, wr, 0.058 * bulk, 0.058 * bulk, look.skin, skin_mat);
        if !look.skeleton && !look.robe {
            // leather bracer above the wrist
            let b0 = add(el, mul(d2, 0.12));
            let b1 = add(el, mul(d2, 0.23));
            let bc = if look.metal_body {
                0x8a8e96ff
            } else {
                0x4a3220ff
            };
            p(
                b0,
                b1,
                0.052 * bulk * thin,
                0.047 * bulk * thin,
                bc,
                if look.metal_body {
                    Mat::Metal
                } else {
                    Mat::Hair
                },
            );
        }
        hands[i] = wr;
        fdir[i] = d2;
    }
    // a wicker basket hung from the left hand, with the day's shopping in it
    if look.basket && look.shield == 0 {
        let h = hands[1];
        let rim = add(h, [0.0, 0.0, -0.1]);
        let bottom = add(h, [0.0, 0.0, -0.22]);
        p(rim, bottom, 0.1, 0.075, 0x9a7a44ff, Mat::Hair);
        p(h, rim, 0.012, 0.012, 0x6a5030ff, Mat::Hair);
        for (k, col) in [0xb03a2aff, 0x5a8a2aff, 0xd8a050ff].iter().enumerate() {
            let o = add(
                rim,
                [0.03 * (k as f32 - 1.0), 0.02 * (k as f32 - 1.0), 0.02],
            );
            p(o, o, 0.035, 0.035, *col, Mat::Matte);
        }
    }
    // a lantern: from the left hand, or hooked to the belt at the right hip
    // when the left arm bears a shield; an iron frame and cap, glass with
    // the flame glowing in it
    if look.lantern {
        let h = if look.shield == 0 && !look.basket {
            hands[1]
        } else {
            add(add(pel, mul(la, 0.17 * bulk)), [0.0, 0.0, -0.02])
        };
        let iron = 0x3a3430ff;
        let top = add(h, [0.0, 0.0, -0.06]);
        let glass0 = add(h, [0.0, 0.0, -0.1]);
        let glass1 = add(h, [0.0, 0.0, -0.24]);
        let base = add(h, [0.0, 0.0, -0.26]);
        // the bail, the cap
        p(h, top, 0.009, 0.009, iron, Mat::Metal);
        p(top, glass0, 0.03, 0.058, iron, Mat::Metal);
        // the glass and the flame
        let (glass, fire) = if look.starlamp {
            (0xb8d4ffff, 0xffffffff)
        } else {
            (0xffd878ff, 0xfffbe0ff)
        };
        p(glass0, glass1, 0.05, 0.05, glass, Mat::Glow);
        let flame = lerp3(glass0, glass1, 0.5);
        p(flame, flame, 0.03, 0.03, fire, Mat::Glow);
        // the frame's uprights, and the base
        for k in [-1.0f32, 1.0] {
            let o = mul(la, 0.045 * k);
            p(
                add(glass0, o),
                add(glass1, o),
                0.008,
                0.008,
                iron,
                Mat::Metal,
            );
        }
        p(glass1, base, 0.058, 0.055, iron, Mat::Metal);
    }
    // shield on the left forearm
    if look.shield != 0 {
        let c = add(hands[1], mul(fdir[1], -0.1));
        let out = mul(la, -1.0);
        let up = [0.0, 0.0, 1.0];
        let fw = rotz([1.0, 0.0, 0.0], q.twist);
        for k in 0..13 {
            let (du, dv) = if k == 0 {
                (0.0f32, 0.0f32)
            } else {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                (
                    a.cos() * if k % 2 == 0 { 0.13 } else { 0.07 },
                    a.sin() * if k % 2 == 0 { 0.15 } else { 0.08 },
                )
            };
            let pc = add(add(add(c, mul(out, 0.07)), mul(fw, du)), mul(up, dv));
            p(pc, pc, 0.07, 0.07, look.shield, Mat::Metal);
        }
        let boss = add(c, mul(out, 0.12));
        p(boss, boss, 0.035, 0.035, 0xd8c070ff, Mat::Metal);
    }
    // weapon in the right hand
    let aw = q.sh[0] + q.el[0] + q.wrist;
    let wd = limb_dir(aw, q.roll[0] * 0.5, 1.0, q.twist);
    let h = hands[0];
    let grip = add(h, mul(wd, -0.07));
    let steel = 0xc8ccd2ff;
    let wood = 0x5a3c22ff;
    match look.weapon {
        Weapon::None => {}
        Weapon::Sword => {
            let guard = add(h, mul(wd, 0.06));
            p(grip, guard, 0.025, 0.025, 0x3a2a1aff, Mat::Matte);
            let cl = mul(rotz([0.0, 1.0, 0.0], q.twist), 0.07);
            p(
                add(guard, cl),
                add(guard, mul(cl, -1.0)),
                0.022,
                0.022,
                0xb89a50ff,
                Mat::Metal,
            );
            p(
                guard,
                add(guard, mul(wd, 0.72)),
                0.03,
                0.012,
                steel,
                Mat::Metal,
            );
        }
        Weapon::Axe | Weapon::Pick => {
            let top = add(h, mul(wd, 0.55));
            p(grip, top, 0.025, 0.025, wood, Mat::Matte);
            let back = rotz([-1.0, 0.0, 0.0], q.twist);
            let fwd = rotz([1.0, 0.0, 0.0], q.twist);
            let side = if look.weapon == Weapon::Pick {
                [mul(fwd, 0.2), mul(back, 0.2)]
            } else {
                [mul(fwd, 0.13), mul(fwd, 0.0)]
            };
            p(
                add(top, side[0]),
                add(top, side[1]),
                0.05,
                0.03,
                steel,
                Mat::Metal,
            );
        }
        Weapon::Mace => {
            let top = add(h, mul(wd, 0.45));
            p(grip, top, 0.025, 0.025, wood, Mat::Matte);
            p(top, top, 0.08, 0.08, 0x8a8e94ff, Mat::Metal);
        }
        Weapon::Club => {
            p(
                grip,
                add(h, mul(wd, 0.6)),
                0.04,
                0.09,
                0x4a3018ff,
                Mat::Matte,
            );
        }
        Weapon::Bow => {
            // a stave bowed forward from the fist, and its string
            let up = [0.0, 0.0, 1.0];
            let fw = rotz([1.0, 0.0, 0.0], q.twist);
            let pt = |t: f32| add(add(h, mul(up, t * 0.5)), mul(fw, 0.16 * (1.0 - t * t)));
            for k in -4..4 {
                let (a, b) = (k as f32 / 4.0, (k + 1) as f32 / 4.0);
                let r = 0.034 - 0.012 * a.abs().max(b.abs());
                p(pt(a), pt(b), r, r, 0x8a5e34ff, Mat::Matte);
            }
            p(pt(-1.0), pt(1.0), 0.009, 0.009, 0xe8e0c8ff, Mat::Matte);
        }
        Weapon::Staff => {
            let lo = add(h, mul(wd, -0.6));
            let top = add(h, mul(wd, 0.75));
            p(lo, top, 0.025, 0.025, wood, Mat::Matte);
            p(top, top, 0.055, 0.055, 0x80c0ffff, Mat::Glow);
        }
        Weapon::Pole => {
            p(
                add(h, mul(wd, -0.12)),
                add(h, mul(wd, 1.25)),
                0.018,
                0.008,
                wood,
                Mat::Matte,
            );
        }
        Weapon::Halberd => {
            let lo = add(h, mul(wd, -0.7));
            let top = add(h, mul(wd, 0.95));
            p(lo, top, 0.022, 0.022, wood, Mat::Matte);
            let fwd = rotz([1.0, 0.0, 0.0], q.twist);
            p(
                add(top, mul(wd, -0.2)),
                add(add(top, mul(wd, -0.08)), mul(fwd, 0.14)),
                0.06,
                0.03,
                steel,
                Mat::Metal,
            );
            p(
                top,
                add(top, mul(wd, 0.12)),
                0.025,
                0.008,
                steel,
                Mat::Metal,
            );
        }
    }
    // neck and head(s)
    let neck_top = add(chest, mul(sd, 0.12));
    p(
        chest,
        neck_top,
        0.05 * thin.max(0.8),
        0.05 * thin.max(0.8),
        look.skin,
        skin_mat,
    );
    let heads: &[f32] = if look.heads == 2 {
        &[-0.12, 0.12]
    } else {
        &[0.0]
    };
    let fwd = rotz([1.0, 0.0, 0.0], q.twist * 0.5 + q.head_yaw);
    for &hy in heads {
        let hc = add(head_c, mul(la, hy * bulk));
        p(
            add(hc, [0.0, 0.0, -0.015]),
            add(hc, [0.0, 0.0, 0.02]),
            0.1,
            0.1,
            look.skin,
            skin_mat,
        );
        if look.hair != 0 {
            let back = add(hc, add(mul(fwd, -0.03), [0.0, 0.0, 0.035]));
            p(back, back, 0.105, 0.105, look.hair, Mat::Hair);
            if look.long_hair {
                p(
                    add(hc, mul(fwd, -0.05)),
                    add(add(hc, mul(fwd, -0.07)), [0.0, 0.0, -0.22]),
                    0.09,
                    0.07,
                    look.hair,
                    Mat::Hair,
                );
            }
        }
        if look.eyes == 0 && !look.skeleton && look.helm == 0 {
            // a face: shadowed brows and eyes, a nose catching the light
            for es in [-0.038f32, 0.038] {
                let e = add(
                    add(hc, mul(fwd, 0.088)),
                    add(mul(la, es), [0.0, 0.0, 0.012]),
                );
                p(e, e, 0.017, 0.017, shade_col(look.skin, 0.3), Mat::Detail);
                let brow = add(e, add(mul(fwd, 0.004), [0.0, 0.0, 0.022]));
                p(
                    add(brow, mul(la, -0.015)),
                    add(brow, mul(la, 0.015)),
                    0.011,
                    0.011,
                    if look.hair != 0 {
                        shade_col(look.hair, 0.7)
                    } else {
                        shade_col(look.skin, 0.6)
                    },
                    Mat::Matte,
                );
            }
            let nose = add(add(hc, mul(fwd, 0.1)), [0.0, 0.0, -0.012]);
            p(
                nose,
                add(nose, [0.0, 0.0, -0.02]),
                0.014,
                0.016,
                shade_col(look.skin, 1.05),
                Mat::Matte,
            );
            let mouth = add(add(hc, mul(fwd, 0.085)), [0.0, 0.0, -0.05]);
            p(
                add(mouth, mul(la, -0.02)),
                add(mouth, mul(la, 0.02)),
                0.008,
                0.008,
                shade_col(look.skin, 0.5),
                Mat::Matte,
            );
        }
        if look.beard != 0 && !look.skeleton {
            // a long beard: a broad mass under the chin tapering down over
            // the chest, a darker parting, and a moustache over the mouth
            let chin = add(add(hc, mul(fwd, 0.075)), [0.0, 0.0, -0.05]);
            let tip = add(add(hc, mul(fwd, 0.15)), [0.0, 0.0, -0.3]);
            p(chin, tip, 0.1, 0.055, look.beard, Mat::Hair);
            p(
                add(hc, add(mul(fwd, 0.035), [0.0, 0.0, -0.02])),
                chin,
                0.098,
                0.085,
                look.beard,
                Mat::Hair,
            );
            let mid = add(add(hc, mul(fwd, 0.17)), [0.0, 0.0, -0.13]);
            p(
                mid,
                add(tip, mul(fwd, 0.012)),
                0.012,
                0.008,
                shade_col(look.beard, 0.7),
                Mat::Hair,
            );
            let lip = add(add(hc, mul(fwd, 0.105)), [0.0, 0.0, -0.03]);
            p(
                add(lip, mul(la, -0.045)),
                add(lip, mul(la, 0.045)),
                0.017,
                0.017,
                shade_col(look.beard, 1.1),
                Mat::Hair,
            );
        }
        if look.eyes != 0 {
            for es in [-0.04f32, 0.04] {
                let e = add(add(hc, mul(fwd, 0.085)), add(mul(la, es), [0.0, 0.0, 0.01]));
                p(e, e, 0.022, 0.022, look.eyes, Mat::Glow);
            }
        }
        if look.tusks {
            for es in [-0.045f32, 0.045] {
                let r = add(
                    add(hc, mul(fwd, 0.075)),
                    add(mul(la, es), [0.0, 0.0, -0.055]),
                );
                p(
                    r,
                    add(
                        add(r, mul(fwd, 0.035)),
                        add(mul(la, es * 0.3), [0.0, 0.0, 0.06]),
                    ),
                    0.016,
                    0.006,
                    0xe8dcb8ff,
                    Mat::Bone,
                );
            }
        }
        if look.ears {
            for es in [-1.0f32, 1.0] {
                let r = add(hc, add(mul(la, es * 0.09), [0.0, 0.0, 0.01]));
                p(
                    r,
                    add(
                        r,
                        add(add(mul(la, es * 0.06), mul(fwd, -0.05)), [0.0, 0.0, 0.08]),
                    ),
                    0.022,
                    0.004,
                    look.skin,
                    Mat::Matte,
                );
            }
        }
        if look.helm != 0 {
            let c = add(hc, [0.0, 0.0, 0.03]);
            p(c, c, 0.115, 0.115, look.helm, Mat::Metal);
            p(
                add(c, mul(fwd, 0.1)),
                add(add(c, mul(fwd, 0.1)), [0.0, 0.0, -0.08]),
                0.018,
                0.018,
                look.helm,
                Mat::Metal,
            );
        }
        if look.crest != 0 {
            // a ridge of horsehair along the helm, front to back
            for k in 0..5 {
                let s = k as f32 / 4.0 - 0.5;
                let c = add(add(hc, mul(fwd, s * 0.16)), [0.0, 0.0, 0.15 - s * s * 0.1]);
                p(c, c, 0.035, 0.035, look.crest, Mat::Hair);
            }
        }
        if look.topknot && look.hair != 0 {
            // the knot on the crown and the pin through it
            let c = add(hc, add(mul(fwd, -0.02), [0.0, 0.0, 0.125]));
            p(c, c, 0.045, 0.045, look.hair, Mat::Hair);
            p(
                add(c, mul(la, -0.07)),
                add(c, mul(la, 0.07)),
                0.008,
                0.008,
                0xc8a040ff,
                Mat::Metal,
            );
        }
        if look.douli != 0 {
            // the straw cone: wide and shallow, a little peak at the top
            let top = add(hc, [0.0, 0.0, 0.2]);
            for k in 0..10 {
                let a = k as f32 / 10.0 * std::f32::consts::TAU;
                let e = add(hc, [a.cos() * 0.2, a.sin() * 0.2, 0.06]);
                p(top, e, 0.03, 0.02, look.douli, Mat::Matte);
                p(e, e, 0.03, 0.03, shade_col(look.douli, 0.85), Mat::Matte);
            }
            p(
                top,
                top,
                0.035,
                0.035,
                shade_col(look.douli, 1.1),
                Mat::Matte,
            );
        }
        if look.hood != 0 {
            let c = add(hc, add(mul(fwd, -0.035), [0.0, 0.0, 0.02]));
            p(c, c, 0.128, 0.128, look.hood, Mat::Matte);
            p(
                add(hc, add(mul(fwd, -0.05), [0.0, 0.0, -0.04])),
                add(hc, add(mul(fwd, -0.06), [0.0, 0.0, -0.2])),
                0.12,
                0.16,
                look.hood,
                Mat::Matte,
            );
        }
        if look.turban != 0 {
            // the wrapped cloth: a full mass over the crown, a fold rising
            // at the back, a band across the brow and a jewel at the front
            let c = add(hc, add(mul(fwd, -0.01), [0.0, 0.0, 0.055]));
            p(c, c, 0.122, 0.122, look.turban, Mat::Cloth);
            p(
                add(c, [0.0, 0.0, 0.03]),
                add(add(c, mul(fwd, -0.05)), [0.0, 0.0, 0.08]),
                0.1,
                0.07,
                shade_col(look.turban, 1.08),
                Mat::Cloth,
            );
            p(
                add(
                    add(hc, mul(fwd, 0.07)),
                    add(mul(la, -0.07), [0.0, 0.0, 0.05]),
                ),
                add(
                    add(hc, mul(fwd, 0.07)),
                    add(mul(la, 0.07), [0.0, 0.0, 0.07]),
                ),
                0.03,
                0.03,
                shade_col(look.turban, 0.8),
                Mat::Cloth,
            );
            let j = add(add(hc, mul(fwd, 0.115)), [0.0, 0.0, 0.085]);
            p(j, j, 0.02, 0.02, 0xd8a840ff, Mat::Metal);
        }
        if look.hat != 0 {
            let base = add(hc, [0.0, 0.0, 0.07]);
            p(base, base, 0.06, 0.06, look.hat, Mat::Matte);
            p(
                add(base, [0.0, 0.0, 0.02]),
                add(base, [-0.04, 0.0, 0.3]),
                0.12,
                0.01,
                look.hat,
                Mat::Matte,
            );
            p(base, base, 0.0, 0.0, look.hat, Mat::Matte);
            // brim
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                let e = add(base, [a.cos() * 0.13, a.sin() * 0.13, -0.01]);
                p(e, e, 0.045, 0.045, look.hat, Mat::Matte);
            }
        }
    }
    // the head drawn larger than life, as sprite figures are, so the face,
    // the hair and the hat read at a few pixels across: everything made
    // after the neck, grown about the top of the neck
    if let Some(n) = v
        .iter()
        .rposition(|pr| pr.a == chest && pr.b == neck_top && pr.color == look.skin)
    {
        // (and a child's is larger still, for the size of the rest)
        let child = look.role == 1 && look.scale < 70 && look.beard == 0;
        let head = if child { 1.5 } else { 1.24 };
        for pr in &mut v[n + 1..] {
            let grow = |x: V3| add(neck_top, mul(add(x, mul(neck_top, -1.0)), head));
            pr.a = grow(pr.a);
            pr.b = grow(pr.b);
            pr.ra *= head;
            pr.rb *= head;
            if let Some((c, r)) = pr.vol {
                pr.vol = Some((grow(c), r * head));
            }
        }
    }
    if look.wings != 0 {
        demon(&mut v, look, q, chest, head_c, la, bulk);
    }
    v
}

/// The Bane of Dolgrim's horns, wings and burning: horns sweeping out and
/// up from the brow, great membrane wings half spread from the shoulder
/// blades, a mane of flame over the head and shoulders, and the fire
/// showing through cracks in the dark hide of its chest.
fn demon(v: &mut Vec<Prim>, look: &Look, q: &Pose, chest: V3, head: V3, la: V3, bulk: f32) {
    let fwd = rotz([1.0, 0.0, 0.0], q.twist);
    let back = mul(fwd, -1.0);
    for s in [-1.0f32, 1.0] {
        let root = add(head, add(mul(la, s * 0.07), [0.0, 0.0, 0.07]));
        let mid = add(
            root,
            add(mul(la, s * 0.11), add(mul(back, 0.03), [0.0, 0.0, 0.06])),
        );
        let tip = add(
            mid,
            add(mul(la, s * 0.02), add(mul(fwd, 0.07), [0.0, 0.0, 0.13])),
        );
        prim(v, root, mid, 0.032, 0.022, look.horns, Mat::Bone);
        prim(v, mid, tip, 0.022, 0.005, look.horns, Mat::Bone);
    }
    // wings, rising and spread a little more as it breathes
    let flap = 0.85 + 0.08 * q.lean.sin();
    for s in [-1.0f32, 1.0] {
        let root = add(
            add(chest, mul(back, 0.1 * bulk)),
            add(mul(la, s * 0.1 * bulk), [0.0, 0.0, 0.06]),
        );
        // a dragon's wing swept back along its length; a demon's spread
        // out to the sides, so it is turned outward about its root
        let mut w = vec![];
        wing(&mut w, [0.0; 3], s, 1.25, flap, look.wings);
        let turn = q.twist - s * 1.05;
        for mut pr in w {
            pr.a = add(root, rotz(pr.a, turn));
            pr.b = add(root, rotz(pr.b, turn));
            v.push(pr);
        }
    }
    // the mane of fire
    for k in 0..9 {
        let kf = k as f32;
        let a = (kf / 8.0 - 0.5) * 2.6;
        // over the crown and down the back of the neck
        let base = add(
            add(head, mul(back, 0.06 + a.abs() * 0.05)),
            add(mul(la, a.sin() * 0.09), [0.0, 0.0, 0.08 - a.abs() * 0.12]),
        );
        let len = 0.2 + 0.12 * ((kf * 1.7).sin() * 0.5 + 0.5);
        let tip = add(
            base,
            add(
                mul(back, 0.12),
                add(mul(la, a.sin() * 0.05), [0.0, 0.0, len]),
            ),
        );
        prim(v, base, tip, 0.045, 0.004, 0xe8400cff, Mat::Glow);
        prim(
            v,
            base,
            lerp3(base, tip, 0.55),
            0.022,
            0.004,
            0xffc050ff,
            Mat::Glow,
        );
    }
    // fire through the cracks of its hide
    for (a, b) in [
        ([0.0f32, -0.08, 0.1], [0.0, 0.02, -0.08]),
        ([0.0, 0.02, -0.08], [0.0, 0.1, -0.18]),
        ([0.0, 0.06, 0.08], [0.0, 0.12, -0.02]),
    ] {
        let at = |o: V3| {
            add(
                add(chest, mul(fwd, 0.19 * bulk)),
                add(mul(la, o[1]), [0.0, 0.0, o[2]]),
            )
        };
        prim(v, at(a), at(b), 0.014, 0.012, 0xff7a20ff, Mat::Glow);
    }
}

// ------------------------------------------------------------------ creatures
fn figure_for(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    match look.body_type {
        Body::Human if look.mount != 0 && look.on_elephant => elephant::ridden(look, a, f, n),
        Body::Human if look.mount != 0 => rider(look, a, f, n),
        Body::Horse => {
            let h = horse(look.skin, look.mane, look.tack, a, f, n);
            let mut v = h.prims;
            if look.tack == 2 {
                // no rider: the reins are looped over the pommel
                for b in h.bit {
                    let pommel = add(h.seat, [0.17, b[1].signum() * 0.07, 0.0]);
                    prim(&mut v, b, pommel, 0.012, 0.012, LEATHER_DK, Mat::Hair);
                }
            }
            Figure {
                prims: v,
                boxes: vec![],
                pitch: 0.0,
                roll: 0.0,
                lift: 0.0,
            }
        }
        Body::Human => {
            let q = pose_for(a, f, n, look);
            Figure {
                prims: build(look, &q),
                boxes: vec![],
                pitch: q.fall,
                roll: 0.0,
                lift: 0.0,
            }
        }
        _ => {
            let a = match a {
                Anim::Block => Anim::Stance,
                Anim::Kick => Anim::Attack,
                x => x,
            };
            match look.body_type {
                Body::Slime => slime(look, a, f, n),
                Body::Bat => bat(look, a, f, n),
                Body::Spider => spider(look, a, f, n),
                Body::Bird => bird(look, a, f, n),
                Body::Monkey => monkey::monkey(look, a, f, n),
                Body::Panda => panda::panda(look, a, f, n),
                Body::Elephant => elephant::elephant(look, a, f, n),
                Body::Cthulhu => deep::cthulhu(a, f, n),
                Body::Crab => deep::crab(look, a, f, n),
                Body::Serpent => deep::serpent(look, a, f, n),
                Body::Tree => treefolk::walking_tree(look, a, f, n),
                Body::Hut => witch::hut(look, a, f, n),
                _ => quad(look, a, f, n),
            }
        }
    }
}

fn prim(v: &mut Vec<Prim>, a: V3, b: V3, ra: f32, rb: f32, color: u32, mat: Mat) {
    v.push(Prim {
        a,
        b,
        ra,
        rb,
        color,
        mat,
        vol: None,
    });
}
fn shade_col(c: u32, k: f32) -> u32 {
    let ch = |sh: u32| ((((c >> sh) & 255) as f32 * k).clamp(0.0, 255.0) as u32) << sh;
    ch(24) | ch(16) | ch(8) | (c & 255)
}

/// shared timing: (gait phase, lunge 0..1, recoil 0..1, death 0..1, crouch 0..1)
fn creature_phase(a: Anim, f: usize, n: usize) -> (f32, f32, f32, f32, f32) {
    let tau = std::f32::consts::TAU;
    let p = if n > 1 {
        f as f32 / (n - 1) as f32
    } else {
        0.0
    };
    match a {
        Anim::Walk | Anim::Run => (f as f32 / n as f32 * tau, 0.0, 0.0, 0.0, 0.0),
        Anim::Stance => (0.0, 0.0, 0.0, 0.0, 1.0),
        Anim::Attack => (0.0, (p * std::f32::consts::PI).sin(), 0.0, 0.0, 0.6),
        Anim::Cast => (0.0, 0.0, 0.0, 0.0, -ease(p)),
        Anim::Hit => (0.0, 0.0, if f == 0 { 1.0 } else { 0.5 }, 0.0, 0.0),
        Anim::Die => (0.0, 0.0, 0.0, ease(p), 0.0),
        _ => (f as f32 * 0.6, 0.0, 0.0, 0.0, 0.0),
    }
}

/// a membrane wing: a fan of finger bones filled with small spheres
fn wing(v: &mut Vec<Prim>, root: V3, side: f32, span: f32, flap: f32, color: u32) {
    let (fs, fc) = flap.sin_cos();
    let elbow = add(
        root,
        [
            -0.12 * span,
            side * 0.5 * span * fc,
            0.5 * span * fs + 0.08 * span,
        ],
    );
    let tips: Vec<V3> = (0..4)
        .map(|k| {
            let kf = k as f32;
            add(
                elbow,
                [
                    -0.15 * span - 0.28 * span * kf,
                    side * 0.55 * span * fc * (1.0 - kf * 0.12),
                    0.55 * span * fs - 0.12 * span * kf,
                ],
            )
        })
        .collect();
    // the finger bones stand out from the membrane: lighter on the
    // dragon's great wings, darker on a bat's
    let bone = shade_col(color, if span > 1.0 { 1.35 } else { 0.6 });
    let r = 0.02 * span.max(0.4) * if span > 1.0 { 1.9 } else { 1.0 };
    prim(v, root, elbow, r * 1.4, r, bone, Mat::Matte);
    for t in tips.iter() {
        prim(v, elbow, *t, r, r * 0.6, bone, Mat::Matte);
    }
    // membrane between root, elbow and the finger tips
    // `scallop`: the membrane between two finger tips sags in toward the
    // elbow, so the trailing edge runs in arcs from tip to tip
    let mut tri = |a: V3, b: V3, c: V3, scallop: bool| {
        let steps = if span > 1.0 { 18 } else { 9 };
        for i in 0..=steps {
            for j in 0..=(steps - i) {
                let (u, w) = (i as f32 / steps as f32, j as f32 / steps as f32);
                let e = u + w;
                if scallop && e > 0.0 && e > 1.0 - 0.17 * (std::f32::consts::PI * u / e).sin() {
                    continue;
                }
                let pt = add(add(mul(a, 1.0 - u - w), mul(b, u)), mul(c, w));
                // (thinner on the great wings, so the bones stand proud)
                let mr = if span > 1.0 { 0.034 } else { 0.05 } * span;
                prim(v, pt, pt, mr, mr, color, Mat::Membrane);
            }
        }
    };
    for k in 0..3 {
        tri(elbow, tips[k], tips[k + 1], span > 1.0);
    }
    tri(root, elbow, tips[3], false);
}

fn quad(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let tau = std::f32::consts::TAU;
    let mut v = vec![];
    let col = look.skin;
    let dark = shade_col(col, 0.7);
    let (ph, lunge, recoil, die, crouch) = creature_phase(a, f, n);
    let kind = look.body_type;
    let gait = matches!(a, Anim::Walk | Anim::Run);
    let run = a == Anim::Run;
    // the beasts of the streets loop `Look`: a cat sits, the others put their
    // heads down to graze, root or sniff the ground
    let lp = f as f32 / n.max(1) as f32;
    let sit = a == Anim::Look && kind == Body::Cat;
    let graze = a == Anim::Look && matches!(kind, Body::Dog | Body::Cow | Body::Pig | Body::Sheep);
    // (a camel's Look is couching, its head up: see below)
    let hoof = 0x2a2420ff;
    // body length, shoulder height, body radii, leg radius, neck length, head radius
    let (len, hgt, rb, rf, lr, neck, hr) = match kind {
        Body::Rabbit => (0.22, 0.12, 0.1, 0.08, 0.025, 0.06, 0.07),
        Body::Rat => (0.3, 0.1, 0.08, 0.07, 0.022, 0.05, 0.06),
        Body::Dragon => (1.3, 0.75, 0.38, 0.33, 0.09, 0.95, 0.2),
        Body::Dog => (0.44, 0.42, 0.1, 0.11, 0.036, 0.2, 0.09),
        Body::Cat => (0.34, 0.2, 0.075, 0.07, 0.022, 0.07, 0.068),
        // long and low, heavy in the shoulder, on thick legs
        Body::Tiger => (0.8, 0.36, 0.15, 0.175, 0.056, 0.12, 0.125),
        Body::Cow => (0.95, 0.92, 0.26, 0.28, 0.05, 0.36, 0.15),
        // long in the leg, deep in the chest, a long neck and a small head
        Body::Camel => (0.86, 1.1, 0.25, 0.26, 0.046, 0.62, 0.11),
        Body::Pig => (0.7, 0.36, 0.21, 0.19, 0.042, 0.07, 0.13),
        Body::Sheep => (0.58, 0.4, 0.2, 0.19, 0.028, 0.12, 0.08),
        _ => (0.62, 0.42, 0.15, 0.16, 0.045, 0.18, 0.11),
    };
    let crouch_k = 1.0 - 0.12 * crouch.max(0.0);
    let bob = if gait {
        (if run { 0.08 } else { 0.04 }) * hgt * (2.0 * ph).cos()
    } else {
        0.0
    };
    let dx = lunge * 0.3 * len - recoil * 0.15 * len;
    let mut hip = [-len / 2.0 + dx, 0.0, hgt * crouch_k + bob];
    let rear_up = (-crouch).max(0.0);
    let mut sho = [
        len / 2.0 + dx,
        0.0,
        hgt * crouch_k * 1.05 + bob + rear_up * 0.35 * len,
    ];
    if sit {
        // haunches on the ground, forelegs straight, the body raised
        hip = [-len * 0.3, 0.0, rb * 1.05];
        sho = [len * 0.3, 0.0, hgt * 1.25];
    }
    // a camel at rest couches: down on its folded legs, neck up
    let couch = a == Anim::Look && kind == Body::Camel;
    if couch {
        let breathe = 0.01 * (lp * tau).sin();
        hip = [-len * 0.42, 0.0, rb * 0.95 + breathe];
        sho = [len * 0.42, 0.0, rb * 1.05 + breathe];
    }
    if graze && kind == Body::Pig {
        // rooting: the forequarters drop
        sho[2] -= 0.04;
    }
    prim(&mut v, hip, sho, rb, rf, col, Mat::Matte);
    if kind == Body::Tiger {
        tiger_coat(&mut v, look, hip, sho, rb, rf);
    } else if look.stripes != 0 {
        // bands over the back and down both flanks, a pale belly beneath
        let k = rb / 0.15;
        prim(
            &mut v,
            add(hip, [0.05 * k, 0.0, -rb * 0.45]),
            add(sho, [-0.05 * k, 0.0, -rf * 0.45]),
            rb * 0.62,
            rf * 0.6,
            0xe8dcc0ff,
            Mat::Matte,
        );
        for s in 0..7 {
            let t = 0.08 + s as f32 * 0.13;
            let c = lerp3(hip, sho, t);
            let r = rb + (rf - rb) * t;
            let top = add(c, [0.02 * k * (s % 2) as f32, 0.0, r * 0.98]);
            for side in [-1.0f32, 1.0] {
                let low = add(c, [-0.03 * k, side * r * 0.96, -r * 0.2]);
                prim(
                    &mut v,
                    top,
                    low,
                    0.032 * k,
                    0.022 * k,
                    look.stripes,
                    Mat::Matte,
                );
            }
        }
    }
    if kind == Body::Wolf {
        // a pale belly and throat, and a shaggy ruff over the shoulders
        let pale = shade_col(col, 1.35);
        prim(
            &mut v,
            add(hip, [0.04, 0.0, -rb * 0.5]),
            add(sho, [-0.02, 0.0, -rf * 0.5]),
            rb * 0.7,
            rf * 0.75,
            pale,
            Mat::Hair,
        );
        for (dx, dy, dz) in [
            (0.0f32, 0.0f32, 0.55f32),
            (-0.06, 0.6, 0.4),
            (-0.06, -0.6, 0.4),
            (0.05, 0.45, -0.1),
            (0.05, -0.45, -0.1),
            (-0.12, 0.0, 0.6),
        ] {
            let c = add(sho, [dx, dy * rf, dz * rf]);
            prim(&mut v, c, c, rf * 0.78, rf * 0.78, col, Mat::Hair);
        }
        // the dark saddle down the back
        prim(
            &mut v,
            add(hip, [0.02, 0.0, rb * 0.55]),
            add(sho, [-0.06, 0.0, rf * 0.6]),
            rb * 0.55,
            rf * 0.5,
            dark,
            Mat::Hair,
        );
    }
    if kind == Body::Dragon {
        // pale belly
        prim(
            &mut v,
            add(hip, [0.1, 0.0, -0.12]),
            add(sho, [-0.1, 0.0, -0.12]),
            rb * 0.75,
            rf * 0.7,
            0xd89a5aff,
            Mat::Matte,
        );
    }
    match kind {
        // the fleece: a fat round coat of curls over the body
        Body::Sheep if !look.shorn => {
            for (t, side, up) in [
                (0.05, 0.0f32, 0.55),
                (0.3, 0.0, 0.75),
                (0.6, 0.0, 0.75),
                (0.9, 0.0, 0.55),
                (0.2, 1.0, 0.25),
                (0.2, -1.0, 0.25),
                (0.55, 1.0, 0.3),
                (0.55, -1.0, 0.3),
                (0.85, 1.0, 0.2),
                (0.85, -1.0, 0.2),
            ] {
                let c = lerp3(hip, sho, t);
                let r = rb + (rf - rb) * t;
                let p = add(c, [0.0, side * r * 0.62, r * 0.62 * up]);
                prim(&mut v, p, p, r * 0.62, r * 0.62, col, Mat::Hair);
            }
        }
        // spotted cattle of the north
        Body::Cow if look.patch != 0 => {
            for (t, side, up) in [
                (0.2, 1.0f32, 0.3),
                (0.6, -1.0, 0.5),
                (0.75, 1.0, 0.2),
                (0.4, 1.0, 0.8),
            ] {
                let c = lerp3(hip, sho, t);
                let r = rb + (rf - rb) * t;
                let p = add(c, [0.0, side * r * 0.72 * (1.0 - up * 0.5), r * 0.72 * up]);
                prim(&mut v, p, p, r * 0.48, r * 0.48, look.patch, Mat::Matte);
            }
        }
        // the camel's one hump, high in the middle of its back, and the
        // fringe of darker wool on its throat and forearms
        Body::Camel => {
            let h = add(lerp3(hip, sho, 0.5), [0.0, 0.0, rb * 1.0]);
            prim(
                &mut v,
                add(h, [-0.17, 0.0, -0.05]),
                add(h, [0.13, 0.0, -0.03]),
                0.2,
                0.18,
                col,
                Mat::Matte,
            );
            prim(
                &mut v,
                add(h, [-0.04, 0.0, 0.08]),
                add(h, [-0.02, 0.0, 0.16]),
                0.17,
                0.09,
                shade_col(col, 1.05),
                Mat::Matte,
            );
            // the shaggy throat and the hollow before the hump
            prim(
                &mut v,
                add(sho, [0.08, 0.0, -0.02]),
                add(sho, [0.18, 0.0, 0.12]),
                0.12,
                0.08,
                shade_col(col, 0.88),
                Mat::Hair,
            );
            if look.tack != 0 {
                // a saddle-cloth over the hump, striped, with tassels
                let cl = add(h, [-0.02, 0.0, 0.02]);
                prim(
                    &mut v,
                    add(cl, [-0.2, 0.0, 0.0]),
                    add(cl, [0.16, 0.0, 0.0]),
                    0.2,
                    0.18,
                    0x8a1c14ff,
                    Mat::Cloth,
                );
                prim(
                    &mut v,
                    add(cl, [-0.04, 0.0, 0.03]),
                    add(cl, [0.0, 0.0, 0.03]),
                    0.205,
                    0.19,
                    0xd8a838ff,
                    Mat::Cloth,
                );
                for sd in [-1.0f32, 1.0] {
                    let t = add(cl, [0.0, sd * 0.2, -0.22]);
                    prim(
                        &mut v,
                        t,
                        add(t, [0.0, 0.0, -0.06]),
                        0.02,
                        0.012,
                        0x2a3a7aff,
                        Mat::Cloth,
                    );
                }
            }
        }
        // the zebu's hump over the shoulders (the cattle of the north have none)
        Body::Cow if look.hunch == 0 => {
            let h = add(sho, [-0.05, 0.0, rf * 0.95]);
            prim(
                &mut v,
                h,
                add(h, [-0.1, 0.0, -0.05]),
                0.15,
                0.1,
                col,
                Mat::Matte,
            );
        }
        // a pale chest
        Body::Dog if look.patch != 0 => {
            let c = add(sho, [rf * 0.45, 0.0, -rf * 0.3]);
            prim(&mut v, c, c, rf * 0.68, rf * 0.68, look.patch, Mat::Matte);
        }
        // spots over the flanks and rump
        Body::Pig if look.patch != 0 => {
            for (t, side, up) in [
                (0.15, 1.0f32, 0.3),
                (0.55, -1.0, 0.45),
                (0.8, 1.0, 0.1),
                (0.4, 1.0, 0.75),
            ] {
                let c = lerp3(hip, sho, t);
                let r = rb + (rf - rb) * t;
                let p = add(c, [0.0, side * r * 0.72 * (1.0 - up * 0.5), r * 0.72 * up]);
                prim(&mut v, p, p, r * 0.42, r * 0.42, look.patch, Mat::Matte);
            }
        }
        _ => {}
    }
    // legs: diagonal pairs (rabbits hop with both hind legs)
    let width = rb * 0.75;
    let paw = match kind {
        Body::Cow | Body::Pig => hoof,
        Body::Tiger => TIGER_PALE,
        Body::Dog if look.patch != 0 => look.patch,
        _ => dark,
    };
    for (front, side, off) in [
        (true, 1.0f32, 0.0f32),
        (true, -1.0, 1.0),
        (false, 1.0, 1.0),
        (false, -1.0, 0.0),
    ] {
        let base = if front { sho } else { hip };
        if sit && !front {
            // a sitting cat's hind legs folded beside it, feet forward
            let top = add(hip, [0.0, side * width, 0.0]);
            let knee = [hip[0] + 0.07, side * width * 1.15, lr * 1.6];
            let foot = [hip[0] + 0.1, side * width * 0.8, lr * 0.8];
            prim(&mut v, top, knee, lr * 2.4, lr * 1.5, col, Mat::Matte);
            prim(&mut v, knee, foot, lr * 1.1, lr * 0.9, paw, Mat::Matte);
            continue;
        }
        let o = if kind == Body::Rabbit {
            if front {
                0.0
            } else {
                0.5
            }
        } else {
            off
        };
        let phase = ph + o * std::f32::consts::PI;
        let swing = if gait {
            (if run { 0.8 } else { 0.5 }) * phase.sin()
        } else {
            0.0
        };
        let bend = if gait {
            (if run { 0.9 } else { 0.6 }) * phase.cos().max(0.0)
        } else {
            0.25 + 0.4 * crouch.max(0.0)
        };
        let top = add(base, [0.0, side * width, -rb * 0.4]);
        let l1 = (base[2] - rb * 0.4) * 0.55;
        let l2 = (base[2] - rb * 0.4) * 0.52;
        let d1 = [swing.sin(), 0.0, -swing.cos()];
        let knee = add(top, mul(d1, l1));
        let b2 = if front { swing - bend } else { swing + bend };
        let foot = add(knee, mul([b2.sin(), 0.0, -b2.cos()], l2));
        let shin = if kind == Body::Dog && look.patch != 0 {
            col
        } else if kind == Body::Sheep && look.patch != 0 {
            look.patch
        } else if kind == Body::Tiger {
            col
        } else {
            dark
        };
        prim(&mut v, top, knee, lr * 1.3, lr, col, Mat::Matte);
        prim(&mut v, knee, foot, lr, lr * 0.85, shin, Mat::Matte);
        if kind == Body::Tiger {
            // dark bands round the thigh and forearm, and broad pale paws
            for (a0, b0, t, r) in [
                (top, knee, 0.45f32, lr * 1.17),
                (top, knee, 0.8, lr * 1.07),
                (knee, foot, 0.35, lr * 0.98),
            ] {
                let c = lerp3(a0, b0, t);
                let d = add(b0, mul(a0, -1.0));
                prim(
                    &mut v,
                    add(c, mul(d, -0.05)),
                    add(c, mul(d, 0.05)),
                    r,
                    r,
                    look.stripes,
                    Mat::Matte,
                );
            }
            prim(
                &mut v,
                add(foot, [-lr * 0.2, 0.0, 0.0]),
                add(foot, [lr * 1.4, 0.0, -lr * 0.1]),
                lr * 1.1,
                lr * 0.85,
                paw,
                Mat::Matte,
            );
            continue;
        }
        prim(
            &mut v,
            foot,
            add(foot, [lr * 1.6, 0.0, 0.0]),
            lr * 0.9,
            lr * 0.7,
            paw,
            Mat::Matte,
        );
    }
    // neck and head
    let mut np = match a {
        Anim::Stance => 0.15,
        Anim::Attack => 0.5 - 0.6 * lunge,
        Anim::Cast => 0.9,
        Anim::Hit => 0.9,
        Anim::Die => 0.2 - 0.6 * die,
        _ => 0.55 + 0.05 * (ph * 0.5).sin(),
    };
    // the head's pitch: 0 level, negative nose down
    let mut pitch = 0.0f32;
    match kind {
        Body::Cow if a != Anim::Die => np = 0.55 + 0.04 * (ph * 0.5).sin(),
        // the neck carried forward and up, the head held high and level
        Body::Camel if a != Anim::Die => {
            np = 0.72 + 0.05 * (ph * 0.5).sin();
            pitch = -0.6;
        }
        Body::Pig if a != Anim::Die => np = 0.15,
        Body::Dog if matches!(a, Anim::Idle | Anim::Walk) => np = 0.85 + 0.05 * (ph * 0.5).sin(),
        // a cat carries its head low, level with its shoulders, and stalks
        Body::Tiger if matches!(a, Anim::Idle | Anim::Walk | Anim::Look) => {
            np = 0.25 + 0.04 * (ph * 0.5).sin()
        }
        Body::Tiger if a == Anim::Stance => np = 0.0,
        _ => {}
    }
    if run && kind != Body::Dragon {
        // stretched out at a run
        np = 0.3;
    }
    if graze {
        let chew = (lp * tau).sin();
        (np, pitch) = match kind {
            Body::Cow => (-0.95 + 0.05 * chew, -0.95),
            Body::Camel => (-0.55 + 0.05 * chew, -1.0),
            Body::Pig => (-0.6, -0.75 + 0.15 * chew),
            _ => (-0.7 + 0.08 * chew, -0.6),
        };
    }
    let mut neck = neck;
    if sit {
        np = 1.1 + 0.04 * (lp * tau).sin();
        neck *= 1.6;
    }
    let neck_top = add(
        sho,
        [neck * np.cos() + lunge * 0.1 * len, 0.0, neck * np.sin()],
    );
    if kind == Body::Dragon {
        // a long neck arching up from the shoulders and over to the head,
        // a row of spines down its crest
        let ctrl = add(sho, [neck * 0.05, 0.0, neck * 0.95]);
        let at = |t: f32| {
            add(
                mul(sho, (1.0 - t) * (1.0 - t)),
                add(mul(ctrl, 2.0 * t * (1.0 - t)), mul(neck_top, t * t)),
            )
        };
        let segs = 5;
        for k in 0..segs {
            let (t0, t1) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
            let (r0, r1) = (
                rf * 0.62 + (hr * 0.75 - rf * 0.62) * t0,
                rf * 0.62 + (hr * 0.75 - rf * 0.62) * t1,
            );
            prim(&mut v, at(t0), at(t1), r0, r1, col, Mat::Matte);
            let b = at(t0 + 0.5 / segs as f32);
            let r = (r0 + r1) * 0.5;
            prim(
                &mut v,
                add(b, [-r * 0.3, 0.0, r * 0.85]),
                add(b, [-r * 0.9, 0.0, r * 1.7]),
                0.04,
                0.004,
                dark,
                Mat::Matte,
            );
        }
        // and down the back
        for k in 0..6 {
            let t = 0.1 + k as f32 * 0.16;
            let c = lerp3(hip, sho, t);
            let r = rb + (rf - rb) * t;
            prim(
                &mut v,
                add(c, [0.0, 0.0, r * 0.9]),
                add(c, [-0.1, 0.0, r * 0.9 + 0.2]),
                0.05,
                0.005,
                dark,
                Mat::Matte,
            );
        }
    } else {
        prim(&mut v, sho, neck_top, rf * 0.6, hr * 0.8, col, Mat::Matte);
    }
    if kind == Body::Cow {
        // the dewlap hanging from throat to brisket
        prim(
            &mut v,
            add(sho, [rf * 0.5, 0.0, -rf * 0.55]),
            add(neck_top, [0.0, 0.0, -hr * 0.85]),
            0.07,
            0.045,
            col,
            Mat::Matte,
        );
    }
    let (ps, pc) = pitch.sin_cos();
    let head = add(neck_top, [hr * 0.5 * pc, 0.0, hr * 0.5 * ps]);
    // a point on the head: forward, to the side, up, turned with its pitch
    let hoff = |x: f32, y: f32, z: f32| add(head, [x * pc - z * ps, y, x * ps + z * pc]);
    // a sheep's face is bare, dark on some breeds
    let headc = if kind == Body::Sheep && look.patch != 0 {
        look.patch
    } else {
        col
    };
    prim(&mut v, head, head, hr, hr, headc, Mat::Matte);
    let (snout, snr) = match kind {
        Body::Sheep => (0.075, 0.04),
        Body::Rabbit => (0.05, 0.045),
        Body::Rat => (0.09, 0.035),
        Body::Dragon => (0.32, 0.12),
        Body::Dog => (0.1, 0.042),
        Body::Cat => (0.025, 0.03),
        Body::Tiger => (0.05, 0.062),
        Body::Cow => (0.19, 0.085),
        Body::Camel => (0.17, 0.05),
        Body::Pig => (0.08, 0.07),
        _ => (0.14, 0.05),
    };
    let muzzle = match kind {
        Body::Cow => 0x5a5250ff,
        Body::Camel => shade_col(col, 0.85),
        Body::Sheep => headc,
        Body::Dog if look.patch != 0 => look.patch,
        Body::Tiger => TIGER_PALE,
        _ => col,
    };
    let jaw_open = if kind == Body::Dragon && (a == Anim::Attack || a == Anim::Cast) {
        0.35
    } else {
        0.0
    };
    let tip = hoff(hr * 0.6 + snout, 0.0, -0.02);
    prim(
        &mut v,
        hoff(hr * 0.4, 0.0, 0.0),
        tip,
        snr * 1.2,
        snr * 0.8,
        muzzle,
        Mat::Matte,
    );
    match kind {
        Body::Dog => {
            let nose = hoff(hr * 0.6 + snout + 0.01, 0.0, -0.005);
            prim(
                &mut v,
                nose,
                nose,
                snr * 0.5,
                snr * 0.5,
                0x141010ff,
                Mat::Hair,
            );
        }
        Body::Cat => {
            let nose = hoff(hr * 0.6 + snout + 0.012, 0.0, 0.0);
            prim(&mut v, nose, nose, 0.01, 0.01, 0xb87878ff, Mat::Matte);
        }
        Body::Tiger => tiger_face(&mut v, look, a, lunge, hr, snout, snr, &hoff),
        Body::Cow => {
            let nose = hoff(hr * 0.6 + snout + 0.02, 0.0, -0.03);
            prim(
                &mut v,
                nose,
                nose,
                snr * 0.8,
                snr * 0.8,
                0x2e2826ff,
                Mat::Matte,
            );
        }
        Body::Pig => {
            // the flat disc of the snout, and its nostrils
            let disc = hoff(hr * 0.6 + snout + 0.03, 0.0, -0.02);
            prim(
                &mut v,
                tip,
                disc,
                snr,
                snr,
                shade_col(col, 0.85),
                Mat::Matte,
            );
            for es in [-1.0f32, 1.0] {
                let ns = hoff(hr * 0.6 + snout + 0.045, es * snr * 0.4, -0.02);
                prim(
                    &mut v,
                    ns,
                    ns,
                    snr * 0.22,
                    snr * 0.22,
                    0x2a1a18ff,
                    Mat::Hair,
                );
            }
        }
        _ => {}
    }
    if jaw_open > 0.0 {
        prim(
            &mut v,
            add(head, [hr * 0.3, 0.0, -hr * 0.4]),
            add(tip, [-0.05, 0.0, -jaw_open * snout]),
            snr,
            snr * 0.6,
            dark,
            Mat::Matte,
        );
        prim(
            &mut v,
            add(tip, [0.02, 0.0, -0.05]),
            add(tip, [0.02, 0.0, -0.05]),
            snr * 0.7,
            snr * 0.7,
            0xffa030ff,
            Mat::Glow,
        );
    }
    // eyes
    for es in [-1.0f32, 1.0] {
        let wide = if kind == Body::Cow { 0.62 } else { 0.5 };
        let e = hoff(hr * 0.75, es * hr * wide, hr * 0.3);
        let ec = match kind {
            Body::Dragon => 0xffd040ff,
            Body::Cat => 0xa8a030ff,
            Body::Tiger => 0xe0b028ff,
            _ => 0x100808ff,
        };
        prim(
            &mut v,
            e,
            e,
            hr * 0.18,
            hr * 0.18,
            ec,
            if kind == Body::Dragon {
                Mat::Glow
            } else {
                Mat::Hair
            },
        );
    }
    // ears / horns
    for es in [-1.0f32, 1.0] {
        let base = hoff(-hr * 0.2, es * hr * 0.5, hr * 0.6);
        match kind {
            Body::Rabbit => prim(
                &mut v,
                base,
                add(base, [-0.04, es * 0.02, 0.13]),
                0.022,
                0.016,
                col,
                Mat::Matte,
            ),
            Body::Rat => prim(
                &mut v,
                base,
                base,
                0.025,
                0.025,
                shade_col(col, 1.3),
                Mat::Matte,
            ),
            Body::Dragon => prim(
                &mut v,
                base,
                add(base, [-0.25, es * 0.08, 0.18]),
                0.05,
                0.01,
                0xe0d8c0ff,
                Mat::Bone,
            ),
            // a wolf's ears stand pricked and pointed
            Body::Wolf => prim(
                &mut v,
                hoff(-hr * 0.15, es * hr * 0.5, hr * 0.55),
                hoff(-hr * 0.3, es * hr * 0.62, hr * 1.45),
                0.04,
                0.006,
                dark,
                Mat::Matte,
            ),
            // pricked (`ears`) or hanging
            Body::Dog if look.ears => prim(
                &mut v,
                base,
                hoff(-hr * 0.3, es * hr * 0.62, hr * 1.35),
                0.032,
                0.008,
                dark,
                Mat::Matte,
            ),
            Body::Dog => {
                let b = hoff(-hr * 0.1, es * hr * 0.6, hr * 0.5);
                prim(
                    &mut v,
                    b,
                    hoff(hr * 0.0, es * hr * 0.95, -hr * 0.3),
                    0.034,
                    0.026,
                    dark,
                    Mat::Matte,
                );
            }
            // short and round, black-backed
            Body::Tiger => prim(
                &mut v,
                hoff(-hr * 0.15, es * hr * 0.55, hr * 0.7),
                hoff(-hr * 0.22, es * hr * 0.68, hr * 1.08),
                0.042,
                0.03,
                look.stripes,
                Mat::Matte,
            ),
            Body::Cat => prim(
                &mut v,
                hoff(-hr * 0.1, es * hr * 0.5, hr * 0.6),
                hoff(-hr * 0.15, es * hr * 0.62, hr * 1.4),
                0.024,
                0.004,
                col,
                Mat::Matte,
            ),
            Body::Cow => {
                // long ears hanging out sideways, and horns sweeping up
                let b = hoff(-hr * 0.35, es * hr * 0.8, hr * 0.3);
                prim(
                    &mut v,
                    b,
                    add(b, [-0.02, es * 0.13, -0.06]),
                    0.035,
                    0.022,
                    col,
                    Mat::Matte,
                );
                let hc = if look.horns != 0 {
                    look.horns
                } else {
                    0xd8ccb0ff
                };
                let h0 = hoff(-hr * 0.3, es * hr * 0.45, hr * 0.8);
                let h1 = add(h0, [-0.05, es * 0.11, 0.12]);
                let h2 = add(h1, [0.05, es * 0.02, 0.14]);
                prim(&mut v, h0, h1, 0.038, 0.028, hc, Mat::Bone);
                prim(&mut v, h1, h2, 0.028, 0.01, hc, Mat::Bone);
            }
            Body::Pig => {
                // ears flopping forward over the eyes
                let b = hoff(-hr * 0.15, es * hr * 0.55, hr * 0.65);
                prim(
                    &mut v,
                    b,
                    hoff(hr * 0.45, es * hr * 0.8, hr * 0.5),
                    0.05,
                    0.012,
                    col,
                    Mat::Matte,
                );
            }
            _ => prim(
                &mut v,
                base,
                add(base, [-0.01, 0.0, 0.08]),
                0.035,
                0.008,
                dark,
                Mat::Matte,
            ),
        }
    }
    // tail
    let wag = if graze && kind == Body::Dog {
        0.18 * (lp * tau * 2.0).sin()
    } else {
        (ph * 1.3).sin()
            * if gait || a == Anim::Idle || sit {
                0.12
            } else {
                0.0
            }
    };
    match kind {
        Body::Rabbit => {
            let t = add(hip, [-0.07, 0.0, 0.03]);
            prim(&mut v, t, t, 0.04, 0.04, 0xe8e0d0ff, Mat::Matte);
        }
        Body::Rat => {
            let mut p0 = add(hip, [-0.05, 0.0, 0.0]);
            for k in 0..6 {
                let kf = k as f32;
                let p1 = add(
                    p0,
                    [-0.06, wag * (kf * 0.7).sin() * 0.3, -0.012 + 0.004 * kf],
                );
                prim(&mut v, p0, p1, 0.014, 0.01, 0xb08a80ff, Mat::Matte);
                p0 = p1;
            }
        }
        Body::Dragon => {
            let mut p0 = add(hip, [-0.1, 0.0, 0.0]);
            let mut r = rb * 0.8;
            for k in 0..8 {
                let kf = k as f32;
                let p1 = add(
                    p0,
                    [
                        -0.22,
                        (wag + 0.1) * (kf * 0.6).sin() * 0.5,
                        -0.06 + 0.01 * kf,
                    ],
                );
                prim(&mut v, p0, p1, r, r * 0.8, col, Mat::Matte);
                if k < 6 {
                    let m = lerp3(p0, p1, 0.5);
                    prim(
                        &mut v,
                        add(m, [0.0, 0.0, r * 0.8]),
                        add(m, [-0.08, 0.0, r * 0.8 + 0.12 * (1.0 - kf / 7.0)]),
                        0.035,
                        0.004,
                        dark,
                        Mat::Matte,
                    );
                }
                r *= 0.8;
                p0 = p1;
            }
        }
        Body::Dog => {
            // curled up over the back; tucked low when it runs
            let t0 = add(hip, [-0.05, 0.0, rb * 0.45]);
            let (t1, t2) = if run {
                let t1 = add(t0, [-0.1, wag * 0.3, -0.05]);
                (t1, add(t1, [-0.05, wag * 0.5, -0.08]))
            } else {
                let t1 = add(t0, [-0.08, wag * 0.4, 0.15]);
                (t1, add(t1, [0.06, wag * 0.8, 0.08]))
            };
            let tc = if look.patch != 0 { look.patch } else { col };
            prim(&mut v, t0, t1, 0.038, 0.034, col, Mat::Matte);
            prim(&mut v, t1, t2, 0.034, 0.02, tc, Mat::Matte);
        }
        Body::Cat => {
            let mut p0 = add(hip, [-rb * 0.6, 0.0, rb * 0.2]);
            for k in 0..6 {
                let kf = k as f32;
                let p1 = if sit {
                    // round along the ground and forward about the feet
                    let th = std::f32::consts::PI - kf * 0.33 - 0.15 * (lp * tau).sin() * kf / 5.0;
                    [hip[0] + 0.02 + 0.13 * th.cos(), 0.13 * th.sin(), 0.022]
                } else {
                    // carried high, hooked over at the tip; streaming out at a run
                    let ang = if run {
                        0.15 + 0.05 * kf
                    } else {
                        0.55 + kf * 0.3
                    };
                    add(
                        p0,
                        [-0.045 * ang.cos(), wag * 0.25 * kf / 5.0, 0.045 * ang.sin()],
                    )
                };
                let tc = if look.stripes != 0 && k % 2 == 1 {
                    look.stripes
                } else {
                    col
                };
                prim(&mut v, p0, p1, 0.018, 0.016, tc, Mat::Matte);
                p0 = p1;
            }
        }
        Body::Tiger => {
            // long and heavy, ringed black: it hangs from the rump, sweeps
            // low and lifts at the tip; out straight behind at a run
            let mut p0 = add(hip, [-rb * 0.7, 0.0, rb * 0.35]);
            let segs = 10;
            for k in 0..segs {
                let t = k as f32 / (segs - 1) as f32;
                let ang = if run {
                    0.05 - 0.15 * t
                } else {
                    -1.0 + 1.7 * t * t
                };
                let p1 = add(p0, [-0.066 * ang.cos(), wag * 0.4 * t, 0.066 * ang.sin()]);
                let r = 0.034 - 0.012 * t;
                let tc = if k == segs - 1 || k % 2 == 1 {
                    look.stripes
                } else {
                    col
                };
                prim(&mut v, p0, p1, r, r * 0.95, tc, Mat::Matte);
                p0 = p1;
            }
        }
        Body::Cow => {
            // a long thin tail with a dark tuft at the hock
            let t0 = add(hip, [-rb * 0.55, 0.0, rb * 0.7]);
            let t1 = add(t0, [-0.09, wag * 0.3, -0.05]);
            let t2 = add(t1, [-0.02, wag * 0.6, -0.42]);
            prim(&mut v, t0, t1, 0.03, 0.02, col, Mat::Matte);
            prim(&mut v, t1, t2, 0.02, 0.015, col, Mat::Matte);
            prim(
                &mut v,
                t2,
                add(t2, [0.0, 0.0, -0.06]),
                0.04,
                0.03,
                hoof,
                Mat::Hair,
            );
        }
        Body::Pig => {
            // a tight little corkscrew
            let c = add(hip, [-rb * 0.95, 0.0, rb * 0.4]);
            let mut p0 = add(hip, [-rb * 0.8, 0.0, rb * 0.4]);
            for k in 0..6 {
                let th = k as f32 * 1.3 + wag * 3.0;
                let p1 = add(c, [-0.01 * k as f32, 0.028 * th.cos(), 0.028 * th.sin()]);
                prim(&mut v, p0, p1, 0.013, 0.012, col, Mat::Matte);
                p0 = p1;
            }
        }
        Body::Wolf => {
            // a bushy brush, carried low and swinging, its tip dark
            let t0 = add(hip, [-rb * 0.6, 0.0, rb * 0.5]);
            let (t1, t2) = if run {
                (
                    add(t0, [-0.16, wag * 0.4, -0.02]),
                    add(t0, [-0.32, wag, -0.06]),
                )
            } else {
                (
                    add(t0, [-0.12, wag * 0.4, -0.08]),
                    add(t0, [-0.22, wag, -0.3]),
                )
            };
            prim(&mut v, t0, t1, 0.045, 0.07, col, Mat::Hair);
            prim(&mut v, t1, t2, 0.07, 0.045, col, Mat::Hair);
            prim(
                &mut v,
                t2,
                add(t2, [-0.02, wag * 0.2, -0.05]),
                0.045,
                0.02,
                dark,
                Mat::Hair,
            );
        }
        _ => {
            let t0 = add(hip, [-0.05, 0.0, 0.03]);
            prim(
                &mut v,
                t0,
                add(t0, [-0.3, wag, -0.18]),
                0.05,
                0.035,
                dark,
                Mat::Matte,
            );
        }
    }
    if kind == Body::Dragon {
        let flap = match a {
            Anim::Walk => 0.9 + 0.35 * (ph * 2.0).sin(),
            Anim::Cast | Anim::Attack => 1.2,
            Anim::Die => 0.2 - 0.5 * die,
            _ => 1.05 + 0.08 * ph.sin(),
        };
        for side in [-1.0f32, 1.0] {
            let root = add(sho, [-0.25, side * rf * 0.6, rf * 0.6]);
            wing(&mut v, root, side, 1.3, flap, shade_col(col, 0.8));
        }
    }
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 1.45 * die,
        lift: 0.0,
    }
}

/// the cream of a tiger's belly, muzzle, cheeks and paws
const TIGER_PALE: u32 = 0xf0e4c8ff;

/// A tiger's coat over the barrel: a cream belly, a heavy shoulder, and
/// black bands from the spine down each flank, sweeping back as they fall.
fn tiger_coat(v: &mut Vec<Prim>, look: &Look, hip: V3, sho: V3, rb: f32, rf: f32) {
    let col = look.skin;
    prim(
        v,
        add(hip, [0.06, 0.0, -rb * 0.42]),
        add(sho, [-0.04, 0.0, -rf * 0.45]),
        rb * 0.66,
        rf * 0.62,
        TIGER_PALE,
        Mat::Matte,
    );
    // the shoulder blades riding up over the back
    for side in [-1.0f32, 1.0] {
        let c = add(sho, [-rf * 0.15, side * rf * 0.35, rf * 0.35]);
        prim(v, c, c, rf * 0.72, rf * 0.72, col, Mat::Matte);
    }
    let n = 10;
    for s in 0..n {
        let t = 0.04 + s as f32 * (0.9 / (n - 1) as f32);
        let c = lerp3(hip, sho, t);
        let r = rb + (rf - rb) * t;
        // thick over the spine, thinning to points low on the flank;
        // every other one forks short
        let long = s % 2 == 0;
        let top = add(c, [0.0, 0.0, r * 1.02]);
        for side in [-1.0f32, 1.0] {
            let mid = add(c, [-0.035, side * r * 0.8, r * 0.62]);
            let low = add(
                c,
                [
                    -0.06,
                    side * r * 0.98,
                    if long { -r * 0.05 } else { r * 0.25 },
                ],
            );
            prim(v, top, mid, 0.026, 0.021, look.stripes, Mat::Matte);
            prim(v, mid, low, 0.021, 0.008, look.stripes, Mat::Matte);
        }
    }
}

/// A tiger's face: a broad cream muzzle and cheek ruffs, white brows, black
/// marks on the forehead and cheeks, and a snarl of fangs when it strikes.
fn tiger_face(
    v: &mut Vec<Prim>,
    look: &Look,
    a: Anim,
    lunge: f32,
    hr: f32,
    snout: f32,
    snr: f32,
    hoff: &dyn Fn(f32, f32, f32) -> V3,
) {
    let nose = hoff(hr * 0.6 + snout + 0.012, 0.0, 0.0);
    prim(
        v,
        nose,
        nose,
        snr * 0.42,
        snr * 0.38,
        0x6a3428ff,
        Mat::Matte,
    );
    for es in [-1.0f32, 1.0] {
        // the white ruff flaring out below each cheek
        let ruff = hoff(hr * 0.05, es * hr * 0.78, -hr * 0.3);
        prim(
            v,
            ruff,
            hoff(-hr * 0.25, es * hr * 1.0, -hr * 0.45),
            hr * 0.42,
            hr * 0.28,
            TIGER_PALE,
            Mat::Hair,
        );
        // a white spot over each eye
        let b = hoff(hr * 0.62, es * hr * 0.42, hr * 0.58);
        prim(v, b, b, hr * 0.16, hr * 0.16, TIGER_PALE, Mat::Matte);
        // black marks swept back over the cheek
        prim(
            v,
            hoff(hr * 0.35, es * hr * 0.9, hr * 0.05),
            hoff(-hr * 0.35, es * hr * 0.95, -hr * 0.2),
            hr * 0.09,
            hr * 0.04,
            look.stripes,
            Mat::Matte,
        );
        // and over the brow
        prim(
            v,
            hoff(hr * 0.55, es * hr * 0.2, hr * 0.85),
            hoff(-hr * 0.15, es * hr * 0.45, hr * 0.92),
            hr * 0.08,
            hr * 0.04,
            look.stripes,
            Mat::Matte,
        );
    }
    let f = hoff(hr * 0.35, 0.0, hr * 1.0);
    prim(
        v,
        f,
        hoff(-hr * 0.3, 0.0, hr * 1.0),
        hr * 0.07,
        hr * 0.04,
        look.stripes,
        Mat::Matte,
    );
    if a == Anim::Attack && lunge > 0.25 {
        // the jaw drops: a red maw and four fangs
        let gape = lunge.min(1.0);
        let jaw = hoff(hr * 0.55 + snout, 0.0, -hr * (0.35 + 0.45 * gape));
        prim(
            v,
            hoff(hr * 0.2, 0.0, -hr * 0.45),
            jaw,
            snr * 0.95,
            snr * 0.75,
            TIGER_PALE,
            Mat::Matte,
        );
        let maw = hoff(hr * 0.5 + snout, 0.0, -hr * (0.2 + 0.25 * gape));
        prim(v, maw, maw, snr * 0.7, snr * 0.6, 0x5a1010ff, Mat::Matte);
        for es in [-1.0f32, 1.0] {
            let up = hoff(hr * 0.55 + snout, es * snr * 0.5, -hr * 0.12);
            prim(
                v,
                up,
                add(up, [0.0, 0.0, -hr * 0.3]),
                0.012,
                0.003,
                0xf4f0e0ff,
                Mat::Bone,
            );
        }
    }
}

/// A feathered wing: the arm out to the wrist, secondaries trailing behind
/// it and long primaries fanned from the wrist. `flap` raises it (radians
/// above level).
fn feather_wing(v: &mut Vec<Prim>, root: V3, side: f32, span: f32, flap: f32, color: u32) {
    let (fs, fc) = flap.sin_cos();
    let wrist = add(root, [-0.02, side * 0.45 * span * fc, 0.45 * span * fs]);
    prim(v, root, wrist, 0.03, 0.022, color, Mat::Matte);
    for k in 0..5 {
        let t = k as f32 / 4.0;
        let b = lerp3(root, wrist, t);
        let tip = add(
            b,
            [
                -0.3 * span,
                side * 0.05 * span * fc * t,
                0.05 * span * fs * t,
            ],
        );
        prim(v, b, tip, 0.024, 0.012, color, Mat::Matte);
    }
    let pc = shade_col(color, 0.7);
    for k in 0..4 {
        let kf = k as f32;
        let out = (0.5 - 0.07 * kf) * span;
        let tip = add(
            wrist,
            [-0.06 * span - 0.09 * span * kf, side * out * fc, out * fs],
        );
        prim(v, wrist, tip, 0.02, 0.008, pc, Mat::Matte);
    }
}

/// A pigeon: a plump body, a small head on an iridescent neck that bobs as
/// it walks and goes down to the ground as it pecks, folded wings barred
/// with black, a dark-banded tail and red feet. It flies (`Run`) with beating
/// wings and its feet tucked up; it falls on its side when it dies. The
/// look's `skin` is the body, `body` the wings and `legs` the neck.
fn bird(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let tau = std::f32::consts::TAU;
    let mut v = vec![];
    let col = look.skin;
    let wingc = look.body;
    let neckc = look.legs;
    let band = 0x34343cff;
    let (ph, _, recoil, die, _) = creature_phase(a, f, n);
    let lp = f as f32 / n.max(1) as f32;
    let fly = a == Anim::Run;
    let walk = a == Anim::Walk;
    // pecking: the head goes down to the ground and comes up again
    let peck = if a == Anim::Look {
        (lp * tau).sin().max(0.0).powf(0.7)
    } else {
        0.0
    };
    let lean = 0.03 * peck;
    let rear = [-0.07 - 0.02 * recoil, 0.0, 0.135 + lean];
    let breast = [0.04 - 0.02 * recoil, 0.0, 0.13 - lean];
    prim(&mut v, rear, breast, 0.048, 0.06, col, Mat::Matte);
    // a hen (her comb's colour in `horns`): plumper, her tail cocked up
    let hen = look.horns != 0;
    if hen {
        prim(&mut v, rear, breast, 0.068, 0.072, col, Mat::Hair);
        let t0 = add(rear, [-0.02, 0.0, 0.03]);
        prim(
            &mut v,
            t0,
            add(t0, [-0.05, 0.0, 0.08]),
            0.04,
            0.018,
            wingc,
            Mat::Hair,
        );
        prim(
            &mut v,
            t0,
            add(t0, [-0.07, 0.0, 0.05]),
            0.035,
            0.015,
            wingc,
            Mat::Hair,
        );
    }
    // the neck and head: thrust forward and back with each step
    let bobx = if walk { 0.022 * ph.sin() } else { 0.0 };
    let idle_t = if a == Anim::Idle {
        0.006 * (f as f32 * 2.1).sin()
    } else {
        0.0
    };
    let up_head = [0.085 + bobx, 0.0, 0.245 + idle_t];
    let down_head = [0.115, 0.0, 0.03];
    let head = if fly {
        [0.11, 0.0, 0.17]
    } else {
        lerp3(up_head, down_head, peck)
    };
    let neck0 = add(breast, [0.01, 0.0, 0.03]);
    prim(
        &mut v,
        neck0,
        lerp3(neck0, head, 0.6),
        0.05,
        0.044,
        neckc,
        Mat::Matte,
    );
    prim(
        &mut v,
        lerp3(neck0, head, 0.55),
        head,
        0.04,
        0.042,
        col,
        Mat::Matte,
    );
    prim(&mut v, head, head, 0.044, 0.044, col, Mat::Matte);
    if hen {
        // the comb along the crown, the wattle under the beak
        prim(
            &mut v,
            add(head, [-0.015, 0.0, 0.04]),
            add(head, [0.025, 0.0, 0.045]),
            0.018,
            0.014,
            look.horns,
            Mat::Matte,
        );
        prim(
            &mut v,
            add(head, [0.03, 0.0, -0.025]),
            add(head, [0.035, 0.0, -0.045]),
            0.012,
            0.01,
            look.horns,
            Mat::Matte,
        );
    }
    // the beak, with its white cere, points along the line of the neck
    let dir = {
        let d = [head[0] - neck0[0], 0.0, head[2] - neck0[2]];
        let l = (d[0] * d[0] + d[2] * d[2]).sqrt().max(1e-4);
        let k = 1.0 - peck * 0.5;
        // level when the head is up, down along the neck when pecking
        let (bx, bz) = (k + (1.0 - k) * d[0] / l, (1.0 - k) * d[2] / l - 0.15);
        let m = (bx * bx + bz * bz).sqrt();
        [bx / m, 0.0, bz / m]
    };
    let b0 = add(head, mul(dir, 0.036));
    prim(&mut v, b0, b0, 0.009, 0.009, 0xe8e6dcff, Mat::Matte);
    prim(
        &mut v,
        b0,
        add(b0, mul(dir, 0.028)),
        0.008,
        0.003,
        0x3a3634ff,
        Mat::Matte,
    );
    for es in [-1.0f32, 1.0] {
        let e = add(head, [0.016, es * 0.032, 0.01]);
        prim(&mut v, e, e, 0.009, 0.009, 0xc8601cff, Mat::Hair);
    }
    // tail: grey with a black band at the end, fanned in flight
    let t0 = add(rear, [-0.01, 0.0, -0.005]);
    for side in if fly { [-1.0f32, 1.0] } else { [0.0, 0.0] } {
        let t1 = add(t0, [-0.09, side * 0.025, -0.02 + lean]);
        let t2 = add(t1, [-0.03, side * 0.01, -0.005]);
        prim(&mut v, t0, t1, 0.03, 0.036, col, Mat::Matte);
        prim(&mut v, t1, t2, 0.036, 0.036, band, Mat::Matte);
    }
    // wings
    for side in [-1.0f32, 1.0] {
        if fly || a == Anim::Die {
            let flap = if a == Anim::Die {
                0.2 - 0.4 * die
            } else {
                0.15 + 0.85 * (lp * tau).sin()
            };
            feather_wing(
                &mut v,
                add(breast, [-0.01, side * 0.04, 0.035]),
                side,
                0.34,
                flap,
                wingc,
            );
        } else {
            let sh = add(breast, [-0.01, side * 0.045, 0.035 - lean]);
            let tip = add(rear, [-0.07, side * 0.028, 0.0 + lean]);
            prim(&mut v, sh, tip, 0.034, 0.014, wingc, Mat::Matte);
            for t in [0.42, 0.6] {
                let c = add(lerp3(sh, tip, t), [0.0, side * 0.012, 0.0]);
                prim(
                    &mut v,
                    add(c, [0.0, 0.0, 0.016]),
                    add(c, [-0.006, side * 0.006, -0.012]),
                    0.008,
                    0.008,
                    band,
                    Mat::Matte,
                );
            }
        }
    }
    // feet: walking in turn, or tucked up in flight
    for side in [-1.0f32, 1.0] {
        let hipp = add(lerp3(rear, breast, 0.55), [0.0, side * 0.022, -0.05]);
        let foot = if fly {
            add(hipp, [-0.05, 0.0, -0.01])
        } else {
            let s = if walk {
                0.03 * (ph
                    + if side > 0.0 {
                        0.0
                    } else {
                        std::f32::consts::PI
                    })
                .sin()
            } else {
                0.0
            };
            let lift = if walk {
                0.015
                    * (ph
                        + if side > 0.0 {
                            0.0
                        } else {
                            std::f32::consts::PI
                        })
                    .cos()
                    .max(0.0)
            } else {
                0.0
            };
            [hipp[0] + s, hipp[1], lift]
        };
        let feet = 0xb04a44ff;
        prim(&mut v, hipp, foot, 0.009, 0.007, feet, Mat::Matte);
        if !fly {
            prim(
                &mut v,
                foot,
                add(foot, [0.026, 0.0, 0.0]),
                0.007,
                0.005,
                feet,
                Mat::Matte,
            );
        }
    }
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 1.4 * die,
        lift: 0.0,
    }
}

// ------------------------------------------------------------------ horses
const LEATHER_DK: u32 = 0x2e1e12ff;
const SADDLE: u32 = 0x5a3a22ff;

/// A posed horse and the points its rider and reins attach to.
struct HorseParts {
    prims: Vec<Prim>,
    /// where a rider's seat bones rest, on top of the saddle
    seat: V3,
    /// the bit rings either side of the mouth (left, right)
    bit: [V3; 2],
}

fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    add(mul(a, 1.0 - t), mul(b, t))
}

/// One leg's stride at gait phase `q` (0..1): its angle forward of straight
/// down, and how far its joints fold. Planted for the first `duty` of the
/// cycle (the body passes over the hoof, so the leg sweeps back), then lifted
/// and carried forward.
fn hoof_cycle(q: f32, duty: f32, reach: f32, lift: f32) -> (f32, f32) {
    let q = q.rem_euclid(1.0);
    if q < duty {
        (reach * (1.0 - 2.0 * q / duty), 0.0)
    } else {
        let t = (q - duty) / (1.0 - duty);
        (
            reach * (2.0 * ease(t) - 1.0),
            lift * (t * std::f32::consts::PI).sin(),
        )
    }
}

/// a ring of small spheres around the axis `d` at `c` (straps round a head)
fn strap(v: &mut Vec<Prim>, c: V3, d: V3, r: f32, color: u32) {
    let side = [0.0, 1.0, 0.0];
    let up = [-d[2], 0.0, d[0]];
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let pt = add(c, add(mul(side, a.cos() * r), mul(up, a.sin() * r)));
        prim(v, pt, pt, 0.017, 0.017, color, Mat::Hair);
    }
}

/// A horse on its four jointed legs: a deep barrel, an arched neck with a mane,
/// a long head, a flowing tail. Walks in four beats, gallops with the body
/// rocking, grazes (for `Look`), throws its head when hit, and falls on its side.
fn horse(coat: u32, mane: u32, tack: u8, a: Anim, f: usize, n: usize) -> HorseParts {
    let tau = std::f32::consts::TAU;
    let mut v = vec![];
    let p = if n > 1 {
        f as f32 / (n - 1) as f32
    } else {
        0.0
    };
    let cyc = f as f32 / n.max(1) as f32;
    let walk = a == Anim::Walk;
    let gallop = a == Anim::Run;
    let die = if a == Anim::Die { ease(p) } else { 0.0 };
    let recoil = match (a, f) {
        (Anim::Hit, 0) => 1.0,
        (Anim::Hit, _) => 0.5,
        _ => 0.0,
    };
    let graze = if a == Anim::Look {
        [0.7, 1.0, 0.85][f.min(2)]
    } else {
        0.0
    };
    let idle = a == Anim::Idle;
    // dark lower legs and muzzle, as on most coats
    let points = shade_col(coat, 0.55);
    let hoofc = 0x2a2420ff;
    // the back rises and falls with the gait; the gallop rocks it fore and aft
    let bob = if gallop {
        0.05 * (cyc * tau).cos()
    } else if walk {
        0.014 * (2.0 * cyc * tau).cos()
    } else {
        0.0
    };
    let rock = if gallop {
        0.06 * (cyc * tau + 0.6).sin()
    } else {
        0.0
    };
    let bz = 1.1 + bob - 0.25 * die;
    let hip = [-0.46, 0.0, bz - rock * 0.46];
    let sho = [0.42, 0.0, bz + rock * 0.42 + 0.12 * recoil];
    // barrel, belly, croup, chest and withers
    prim(&mut v, hip, sho, 0.27, 0.29, coat, Mat::Matte);
    prim(
        &mut v,
        add(hip, [0.18, 0.0, -0.08]),
        add(sho, [-0.2, 0.0, -0.09]),
        0.26,
        0.26,
        coat,
        Mat::Matte,
    );
    prim(
        &mut v,
        add(hip, [-0.04, 0.0, 0.05]),
        add(hip, [0.06, 0.0, 0.05]),
        0.26,
        0.26,
        coat,
        Mat::Matte,
    );
    prim(
        &mut v,
        add(sho, [0.1, 0.0, -0.05]),
        add(sho, [0.14, 0.0, -0.13]),
        0.24,
        0.2,
        coat,
        Mat::Matte,
    );
    prim(
        &mut v,
        add(sho, [-0.12, 0.0, 0.16]),
        add(sho, [0.04, 0.0, 0.2]),
        0.13,
        0.12,
        coat,
        Mat::Matte,
    );

    // legs: walk is four beats (hind left, fore left, hind right, fore right),
    // the gallop lands the hinds then the fores, with a moment in the air
    let (duty, reach, lift) = if gallop {
        (0.38, 0.55, 1.5)
    } else {
        (0.62, 0.3, 0.95)
    };
    for (front, side) in [(true, -1.0f32), (true, 1.0), (false, -1.0), (false, 1.0)] {
        let left = side < 0.0;
        let off = match (gallop, front, left) {
            (false, false, true) => 0.0,
            (false, true, true) => 0.25,
            (false, false, false) => 0.5,
            (false, true, false) => 0.75,
            (true, false, false) => 0.0,
            (true, false, true) => 0.12,
            (true, true, false) => 0.42,
            (true, true, true) => 0.54,
        };
        let (mut sw, mut flex) = if walk || gallop {
            hoof_cycle(cyc - off, duty, reach, lift)
        } else {
            (0.0, 0.0)
        };
        if (idle || graze > 0.0) && !front && !left {
            // resting a hind hoof on its toe
            sw = 0.06;
            flex = 0.3;
        }
        if recoil > 0.0 && front {
            sw = 0.35 * recoil;
            flex = 0.7 * recoil;
        }
        if die > 0.0 {
            flex = flex.max(1.3 * die);
            sw += if front { 0.25 } else { -0.3 } * die;
        }
        let lat = side * 0.14;
        let (top, knee, a2, r_up) = if front {
            let top = add(sho, [0.06, lat, -0.14]);
            let knee = add(top, mul([sw.sin(), 0.0, -sw.cos()], 0.42));
            // the knee folds the cannon back
            (top, knee, sw - flex, 0.1)
        } else {
            let top = add(hip, [0.02, lat, -0.08]);
            // the gaskin slopes back to the hock; flexing it swings the cannon forward
            let a1 = sw - 0.32;
            let hock = add(top, mul([a1.sin(), 0.0, -a1.cos()], 0.5));
            (top, hock, sw + 0.1 + flex * 0.7, 0.14)
        };
        let fet = add(knee, mul([a2.sin(), 0.0, -a2.cos()], 0.37));
        let a3 = a2 - flex * if front { 0.6 } else { 1.2 } + 0.45;
        let hoof = add(fet, mul([a3.sin(), 0.0, -a3.cos()], 0.12));
        prim(
            &mut v,
            add(top, [0.0, 0.0, 0.12]),
            knee,
            r_up,
            0.055,
            coat,
            Mat::Matte,
        );
        prim(&mut v, knee, fet, 0.046, 0.038, points, Mat::Matte);
        prim(&mut v, fet, hoof, 0.042, 0.046, points, Mat::Matte);
        let hd = [a3.sin() * 0.03 + 0.02, 0.0, -0.02];
        prim(&mut v, hoof, add(hoof, hd), 0.056, 0.062, hoofc, Mat::Matte);
    }

    // neck and head
    let na = if die > 0.0 {
        0.9 - 0.45 * die
    } else if gallop {
        0.62 + 0.08 * (cyc * tau).sin()
    } else if walk {
        0.88 + 0.05 * (2.0 * cyc * tau).sin()
    } else if graze > 0.0 {
        mixf(0.9, -0.9, graze)
    } else {
        0.95 + 0.3 * recoil + if idle && f == 1 { 0.04 } else { 0.0 }
    };
    let nbase = add(sho, [0.12, 0.0, 0.1]);
    let poll = add(nbase, [na.cos() * 0.68, 0.0, na.sin() * 0.68]);
    prim(&mut v, nbase, poll, 0.2, 0.1, coat, Mat::Matte);
    prim(
        &mut v,
        add(nbase, [-0.06, 0.0, 0.08]),
        add(poll, [-0.05, 0.0, 0.03]),
        0.14,
        0.08,
        coat,
        Mat::Matte,
    );
    let ha = if gallop {
        -0.55
    } else {
        -0.85 - 0.55 * graze + 0.35 * recoil
    };
    let hd = [ha.cos(), 0.0, ha.sin()];
    let up = [-hd[2], 0.0, hd[0]];
    let muzzle = add(poll, mul(hd, 0.52));
    let jaw = add(add(poll, mul(hd, 0.14)), mul(up, -0.05));
    prim(&mut v, jaw, jaw, 0.12, 0.12, coat, Mat::Matte);
    prim(
        &mut v,
        add(poll, mul(hd, 0.06)),
        muzzle,
        0.1,
        0.072,
        coat,
        Mat::Matte,
    );
    prim(
        &mut v,
        muzzle,
        add(muzzle, mul(hd, 0.02)),
        0.076,
        0.076,
        shade_col(coat, 0.5),
        Mat::Matte,
    );
    for s in [-1.0f32, 1.0] {
        let e = add(
            add(poll, mul(hd, 0.13)),
            add([0.0, s * 0.09, 0.0], mul(up, 0.04)),
        );
        prim(&mut v, e, e, 0.024, 0.024, 0x100c0aff, Mat::Hair);
        let ear = add(poll, add(mul(up, 0.05), [0.0, s * 0.055, 0.0]));
        let flick = if idle && f == 1 && s > 0.0 {
            -0.06
        } else {
            0.0
        };
        prim(
            &mut v,
            ear,
            add(ear, add(mul(up, 0.12), [-0.03 + flick, s * 0.03, 0.0])),
            0.032,
            0.01,
            coat,
            Mat::Matte,
        );
        let ns = add(muzzle, add(mul(hd, 0.05), [0.0, s * 0.04, 0.0]));
        prim(&mut v, ns, ns, 0.014, 0.014, 0x1a1210ff, Mat::Matte);
    }
    // the mane falls to the right of the crest; it streams back at the gallop
    for k in 0..8 {
        let t = k as f32 / 7.0;
        let r = lerp3(add(nbase, [-0.1, 0.0, 0.17]), add(poll, mul(up, 0.07)), t);
        let fall = if gallop {
            [-0.1, 0.02, -0.03]
        } else {
            [-0.03, 0.06, -0.11]
        };
        prim(&mut v, r, add(r, fall), 0.045, 0.03, mane, Mat::Hair);
    }
    let fl = add(poll, mul(up, 0.05));
    prim(
        &mut v,
        fl,
        add(fl, mul(hd, 0.13)),
        0.04,
        0.02,
        mane,
        Mat::Hair,
    );
    // tail: a dock, then a long fall of hair that swishes, and streams at speed
    let root = add(hip, [-0.27, 0.0, 0.12]);
    let dock = add(root, [-0.1, 0.0, -0.02]);
    prim(&mut v, root, dock, 0.06, 0.06, mane, Mat::Hair);
    let stream = if gallop {
        0.75
    } else if walk {
        0.15
    } else {
        0.05
    } + 0.3 * die;
    let swish = (cyc * tau).sin()
        * if idle {
            0.06
        } else if walk {
            0.04
        } else {
            0.02
        };
    // three locks of hair, so it reads as a fall of hair and not a rope
    for (j, ly) in [-0.035f32, 0.0, 0.035].into_iter().enumerate() {
        let mut p0 = add(dock, [0.0, ly * 0.6, 0.0]);
        let len = [0.11, 0.125, 0.115][j];
        for k in 0..5 {
            let kf = k as f32;
            let p1 = add(
                p0,
                [
                    -0.03 - 0.1 * stream,
                    swish * (kf + 1.0) * 0.5 + ly * 0.15,
                    -len * (1.0 - stream * 0.7),
                ],
            );
            let r = 0.04 - 0.004 * kf;
            prim(&mut v, p0, p1, r, r - 0.004, mane, Mat::Hair);
            p0 = p1;
        }
    }

    // tack
    let back_z = |x: f32| {
        let t = ((x - hip[0]) / (sho[0] - hip[0])).clamp(0.0, 1.0);
        mixf(hip[2], sho[2], t) + 0.27
    };
    let sx = -0.06;
    let seat = [sx, 0.0, back_z(sx) + 0.07];
    let nb = add(poll, mul(hd, 0.36));
    let bit = [
        add(add(poll, mul(hd, 0.44)), [0.0, -0.075, 0.0]),
        add(add(poll, mul(hd, 0.44)), [0.0, 0.075, 0.0]),
    ];
    if tack >= 1 {
        // headstall: noseband, cheek straps and a strap behind the ears
        strap(&mut v, nb, hd, 0.085, LEATHER_DK);
        strap(&mut v, add(poll, mul(hd, -0.02)), hd, 0.1, LEATHER_DK);
        for s in [-1.0f32, 1.0] {
            prim(
                &mut v,
                add(poll, [0.0, s * 0.095, 0.0]),
                add(nb, [0.0, s * 0.085, 0.0]),
                0.016,
                0.016,
                LEATHER_DK,
                Mat::Hair,
            );
        }
    }
    if tack == 2 {
        for b in bit {
            prim(&mut v, b, b, 0.022, 0.022, 0x9a9aa0ff, Mat::Metal);
        }
        // a dark red blanket draped over the back, under the saddle
        let blanket = 0x5a2422ff;
        for k in 0..6 {
            let x = -0.3 + k as f32 * 0.09;
            let z = back_z(x);
            for s in [-1.0f32, 1.0] {
                prim(
                    &mut v,
                    [x, s * 0.12, z - 0.01],
                    [x, s * 0.29, z - 0.24],
                    0.03,
                    0.03,
                    blanket,
                    Mat::Cloth,
                );
            }
            prim(
                &mut v,
                [x, -0.12, z],
                [x, 0.12, z],
                0.03,
                0.03,
                blanket,
                Mat::Cloth,
            );
        }
        // the saddle: a dished seat between a high cantle and the pommel
        for y in [-0.11f32, -0.04, 0.04, 0.11] {
            let dz = 0.03 - y.abs() * 0.25;
            prim(
                &mut v,
                [-0.2, y, back_z(-0.2) + dz],
                [0.13, y, back_z(0.13) + dz],
                0.045,
                0.045,
                SADDLE,
                Mat::Hair,
            );
        }
        let cz = back_z(-0.23) + 0.09;
        prim(
            &mut v,
            [-0.23, -0.09, cz],
            [-0.23, 0.09, cz],
            0.05,
            0.05,
            SADDLE,
            Mat::Hair,
        );
        let pz = back_z(0.16) + 0.08;
        prim(
            &mut v,
            [0.16, 0.0, pz - 0.03],
            [0.17, 0.0, pz],
            0.055,
            0.045,
            SADDLE,
            Mat::Hair,
        );
        // girth round the belly, stirrups hung either side
        for k in 0..9 {
            let a = -0.35 - k as f32 / 8.0 * 2.44;
            let pt = [0.05, a.cos() * 0.33, bz - 0.06 + a.sin() * 0.33];
            prim(&mut v, pt, pt, 0.026, 0.026, LEATHER_DK, Mat::Hair);
        }
        for s in [-1.0f32, 1.0] {
            let top = [0.0, s * 0.25, back_z(0.0) - 0.06];
            let iron = [0.03, s * 0.33, bz - 0.36];
            prim(&mut v, top, iron, 0.014, 0.014, LEATHER_DK, Mat::Hair);
            prim(
                &mut v,
                add(iron, [-0.03, 0.0, -0.02]),
                add(iron, [0.03, 0.0, -0.02]),
                0.022,
                0.022,
                0x8a8a90ff,
                Mat::Metal,
            );
        }
    }
    if die > 0.0 {
        // fall onto the near side, turning about the middle of the body so the
        // carcass lands where the horse stood
        let (rs, rc) = (1.45 * die).sin_cos();
        let pivot = 0.6;
        let rot = |p: V3| {
            let z = p[2] - pivot;
            [p[0], p[1] * rc - z * rs, p[1] * rs + z * rc + pivot]
        };
        for pr in v.iter_mut() {
            pr.a = rot(pr.a);
            pr.b = rot(pr.b);
        }
    }
    HorseParts {
        prims: v,
        seat,
        bit,
    }
}

/// where the hands are for a humanoid pose (right, left), as `build` places them
fn hand_points(look: &Look, q: &Pose) -> [V3; 2] {
    let bulk = 1.0 + look.bulk as f32 / 100.0;
    let shoulder_w = if look.female { 0.17 } else { 0.19 } * bulk;
    let pel = [0.0, 0.0, 0.95 - q.sink];
    let sd = [q.lean.sin(), 0.0, q.lean.cos()];
    let chest = add(pel, mul(sd, 0.47));
    let la = lat(q.twist);
    let mut out = [[0.0f32; 3]; 2];
    for (i, side) in [(0usize, 1.0f32), (1, -1.0)] {
        let s = add(chest, mul(la, side * shoulder_w));
        let d1 = limb_dir(q.sh[i], q.roll[i], side, q.twist);
        let el = add(s, mul(d1, 0.29));
        let d2 = limb_dir(q.sh[i] + q.el[i], q.roll[i], side, q.twist);
        out[i] = add(el, mul(d2, 0.27));
    }
    out
}

/// A rider in the saddle: the horse walks, gallops or flinches beneath them
/// and stands still for the rest; the rider sits astride, holding the reins
/// unless swinging, working or casting from the saddle.
fn rider(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let (ha, hf, hn) = match a {
        Anim::Walk | Anim::Run | Anim::Hit | Anim::Idle => (a, f, n),
        _ => (Anim::Idle, 0, 2),
    };
    let h = horse(look.mount, look.mane, 2, ha, hf, hn);
    let reins = matches!(a, Anim::Idle | Anim::Look | Anim::Walk | Anim::Run);
    let mut q = pose_for(a, f, n, look);
    if reins {
        q.sh = [0.5, 0.5];
        q.el = [0.95, 0.95];
        q.roll = [0.2, 0.2];
        q.wrist = 1.0;
        q.lean = look.hunch as f32 / 100.0
            + match a {
                Anim::Walk => 0.04,
                Anim::Run => 0.3,
                _ => 0.0,
            };
        if a != Anim::Look {
            q.twist = 0.0;
        }
    }
    // astride: thighs forward and parted round the barrel, shins hanging down
    q.hip = [1.25, 1.25];
    q.knee = [1.6, 1.6];
    q.spread = [0.5, 0.0];
    q.sink = 0.0;
    q.fall = 0.0;
    let off = [h.seat[0], 0.0, h.seat[2] + 0.05 - 0.95];
    let mut v = h.prims;
    for mut pr in build(look, &q) {
        pr.a = add(pr.a, off);
        pr.b = add(pr.b, off);
        v.push(pr);
    }
    let pommel = add(h.seat, [0.17, 0.0, 0.0]);
    let hands = hand_points(look, &q);
    for (k, b) in h.bit.into_iter().enumerate() {
        let end = if reins {
            add(hands[1 - k], off)
        } else {
            add(pommel, [0.0, b[1].signum() * 0.07, 0.0])
        };
        prim(&mut v, b, end, 0.012, 0.012, LEATHER_DK, Mat::Hair);
    }
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    }
}

fn bat(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let mut v = vec![];
    let col = look.skin;
    let (ph, lunge, recoil, die, _) = creature_phase(a, f, n);
    let tau = std::f32::consts::TAU;
    let flap = if a == Anim::Die {
        0.2 - 0.9 * die
    } else {
        0.6 * ((f as f32 / n.max(2) as f32) * tau * 2.0).sin() + 0.2 + 0.0 * ph
    };
    let c = [lunge * 0.12 - recoil * 0.06, 0.0, 0.0];
    let body = add(c, [0.0, 0.0, 0.12]);
    prim(
        &mut v,
        body,
        add(body, [0.03, 0.0, 0.09]),
        0.1,
        0.085,
        col,
        Mat::Matte,
    );
    let head = add(body, [0.07, 0.0, 0.17]);
    prim(&mut v, head, head, 0.07, 0.07, col, Mat::Matte);
    for es in [-1.0f32, 1.0] {
        let e = add(head, [0.05, es * 0.03, 0.02]);
        prim(&mut v, e, e, 0.016, 0.016, 0xffd040ff, Mat::Glow);
        let ear = add(head, [-0.01, es * 0.035, 0.05]);
        prim(
            &mut v,
            ear,
            add(ear, [-0.02, es * 0.02, 0.07]),
            0.025,
            0.006,
            col,
            Mat::Matte,
        );
    }
    for side in [-1.0f32, 1.0] {
        wing(
            &mut v,
            add(body, [0.0, side * 0.06, 0.08]),
            side,
            0.55,
            flap,
            shade_col(col, 0.8),
        );
    }
    // dangling feet
    for side in [-1.0f32, 1.0] {
        let hip = add(body, [-0.04, side * 0.04, -0.05]);
        prim(
            &mut v,
            hip,
            add(hip, [-0.02, 0.0, -0.08]),
            0.02,
            0.012,
            shade_col(col, 0.6),
            Mat::Matte,
        );
    }
    let lift = if a == Anim::Die {
        0.75 * (1.0 - die)
    } else {
        0.75 + 0.06 * (f as f32 * 1.7).sin()
    };
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 1.2 * die,
        lift,
    }
}

/// A great spider: a bristling body slung low between eight jointed legs,
/// a cluster of eyes, fangs. The legs walk in two alternating sets of four.
fn spider(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let mut v = vec![];
    let col = look.skin;
    let (ph, lunge, recoil, die, _) = creature_phase(a, f, n);
    let pi = std::f32::consts::PI;
    let bob = if a == Anim::Walk {
        0.015 * (ph * 2.0).sin()
    } else {
        0.0
    };
    let sink = die * 0.14;
    let c = [lunge * 0.14 - recoil * 0.08, 0.0, 0.0];
    // the front body, raised in the attack
    let ceph = add(c, [0.13, 0.0, 0.2 + bob + lunge * 0.06 - sink]);
    let abd = add(c, [-0.17, 0.0, 0.25 + bob - sink]);
    prim(&mut v, ceph, ceph, 0.1, 0.1, col, Mat::Hair);
    prim(
        &mut v,
        add(abd, [0.06, 0.0, -0.02]),
        add(abd, [-0.06, 0.0, 0.01]),
        0.17,
        0.15,
        shade_col(col, 0.9),
        Mat::Hair,
    );
    prim(
        &mut v,
        add(ceph, [-0.08, 0.0, 0.0]),
        add(abd, [0.1, 0.0, -0.02]),
        0.05,
        0.06,
        col,
        Mat::Hair,
    );
    // pale markings down the back of the abdomen
    for k in 0..3 {
        let m = add(abd, [0.06 - k as f32 * 0.07, 0.0, 0.15 - k as f32 * 0.012]);
        prim(
            &mut v,
            add(m, [0.0, -0.04, 0.0]),
            add(m, [0.0, 0.04, 0.0]),
            0.022,
            0.022,
            0xb09060ff,
            Mat::Matte,
        );
    }
    // eyes, two big and four small, and the fangs
    if a != Anim::Die {
        for (dx, dy, dz, r) in [
            (0.085, 0.03, 0.05, 0.02),
            (0.085, -0.03, 0.05, 0.02),
            (0.07, 0.06, 0.07, 0.013),
            (0.07, -0.06, 0.07, 0.013),
            (0.05, 0.035, 0.09, 0.011),
            (0.05, -0.035, 0.09, 0.011),
        ] {
            let e = add(ceph, [dx, dy, dz]);
            prim(&mut v, e, e, r, r, 0xd02818ff, Mat::Glow);
        }
    }
    for side in [-1.0f32, 1.0] {
        let r = add(ceph, [0.09, side * 0.03, -0.04]);
        let open = lunge * 0.04;
        prim(
            &mut v,
            r,
            add(r, [0.04, side * (0.01 + open), -0.09]),
            0.022,
            0.01,
            0x1a1410ff,
            Mat::Metal,
        );
    }
    // the legs: roots along the front body, splayed from forward to back
    let leg_col = shade_col(col, 0.75);
    for side in [-1.0f32, 1.0] {
        for (i, yaw) in [0.95f32, 0.35, -0.25, -0.85].iter().enumerate() {
            let root = add(ceph, [0.04 - i as f32 * 0.045, side * 0.06, -0.01]);
            let set = (i % 2) as f32 + if side > 0.0 { 1.0 } else { 0.0 };
            let q = ph + set * pi;
            let (mut step, mut lift) = match a {
                Anim::Walk => (0.07 * q.sin(), 0.06 * q.cos().max(0.0)),
                Anim::Idle => (0.0, 0.01 * (ph + i as f32).sin().max(0.0)),
                _ => (0.0, 0.0),
            };
            // the front pair rears up to strike
            if i == 0 {
                lift += lunge * 0.25;
                step += lunge * 0.06;
            }
            let out = [yaw.sin() * 0.62, side * yaw.cos(), 0.0];
            let curl = 1.0 - die * 0.75;
            let knee = add(
                root,
                [out[0] * 0.2 * curl, out[1] * 0.2 * curl, 0.17 + die * 0.05],
            );
            let foot = [
                root[0] + out[0] * 0.48 * curl + step,
                root[1] + out[1] * 0.48 * curl,
                (lift + die * 0.15).max(0.0),
            ];
            prim(&mut v, root, knee, 0.026, 0.02, leg_col, Mat::Hair);
            prim(&mut v, knee, foot, 0.02, 0.009, leg_col, Mat::Hair);
            prim(
                &mut v,
                knee,
                knee,
                0.024,
                0.024,
                shade_col(col, 0.6),
                Mat::Hair,
            );
        }
    }
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    }
}

fn slime(look: &Look, a: Anim, f: usize, n: usize) -> Figure {
    let mut v = vec![];
    let col = look.skin;
    let (_, lunge, recoil, die, _) = creature_phase(a, f, n);
    let tau = std::f32::consts::TAU;
    let wob = (f as f32 / n.max(1) as f32 * tau).sin();
    let squash = match a {
        Anim::Walk | Anim::Idle | Anim::Stance => 0.15 * wob,
        Anim::Attack => -0.3 * lunge,
        Anim::Hit => 0.3 * recoil,
        Anim::Die => 0.7 * die,
        _ => 0.0,
    };
    let (hk, wk) = (1.0 - squash, 1.0 + squash * 0.7);
    let fwd = lunge * 0.12;
    prim(
        &mut v,
        [fwd, 0.0, 0.2 * hk],
        [fwd, 0.0, 0.2 * hk],
        0.22 * wk.min(1.4),
        0.22 * wk.min(1.4),
        col,
        Mat::Metal,
    );
    for k in 0..8 {
        let ang = k as f32 / 8.0 * tau;
        let pt = [fwd + ang.cos() * 0.17 * wk, ang.sin() * 0.17 * wk, 0.1 * hk];
        prim(&mut v, pt, pt, 0.13, 0.13, col, Mat::Metal);
    }
    let top = [fwd - 0.02, 0.0, 0.34 * hk];
    prim(
        &mut v,
        top,
        top,
        0.12 * wk.min(1.3),
        0.12,
        shade_col(col, 1.1),
        Mat::Metal,
    );
    if a != Anim::Die {
        for es in [-1.0f32, 1.0] {
            let e = [fwd + 0.2 * wk, es * 0.06, 0.24 * hk];
            prim(&mut v, e, e, 0.03, 0.03, 0x102008ff, Mat::Hair);
        }
    }
    Figure {
        prims: v,
        boxes: vec![],
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    }
}

// ------------------------------------------------------------------ props
pub const P_BED: usize = 0;
pub const P_TABLE: usize = 1;
pub const P_CHAIR: usize = 2;
pub const P_SHELF: usize = 3;
pub const P_HEARTH: usize = 4;
pub const P_CHEST: usize = 5;
pub const P_BARREL: usize = 6;
pub const P_CRATE: usize = 7;
pub const P_OAK: usize = 8; // 3 variants
pub const P_PINE: usize = 11; // 2 variants
pub const P_DEAD: usize = 13; // 2 variants
pub const P_SHROOM: usize = 15; // red, violet
pub const P_STUMP: usize = 17;
pub const P_SACKS: usize = 18;
pub const P_SKULLS: usize = 19;
pub const P_TORCH: usize = 20;
pub const P_BANNER: usize = 21; // red, green
pub const P_STATUE: usize = 23;
pub const P_WELL: usize = 24;
pub const P_CRAG: usize = 25; // 3 low, then 3 tall
pub const P_LONGTABLE: usize = 31;
pub const P_CART: usize = 32;
/// spell effects, baked as frame animations
pub const P_FX_EXPLO: usize = 33; // 8 frames
pub const P_FX_FLAME: usize = 41; // 8 frames
pub const P_FX_HEAL: usize = 49; // 8 frames
pub const P_FX_BALL: usize = 57; // 4 frames
pub const FX_FRAMES: usize = 8;
/// the rest of the world's furniture, once drawn by hand
pub const P_DOOR: usize = 61; // post on the -y side, then on the +y side
pub const P_FENCE: usize = 63;
pub const P_GRAVE: usize = 64; // headstone, cross
pub const P_TENT: usize = 66;
pub const P_FIRE: usize = 67; // 4 frames
pub const P_ANKH: usize = 71;
pub const P_LAMP: usize = 72; // 4 frames
pub const P_BONES: usize = 76;
pub const P_BUSH: usize = 77; // 2
pub const P_BOULDER: usize = 79; // 2
pub const P_FLOWERS: usize = 81; // 2
pub const P_HOARD: usize = 83;
pub const P_SIGN: usize = 84;
pub const P_ANVIL: usize = 85;
pub const P_FORGE: usize = 86; // 4 frames
pub const P_FOUNTAIN: usize = 90;
/// small things lying about on open ground
pub const P_TUFT: usize = 91; // 3
pub const P_FERN: usize = 94;
pub const P_PEBBLES: usize = 95; // 2
pub const P_TWIGS: usize = 97;
pub const P_THRONE: usize = 98;
/// split-rail paddock fence of weathered wood
pub const P_RAIL: usize = 99;
/// silver birches: white bark banded black, small bright leaves
pub const P_BIRCH: usize = 100; // 2
/// oaks in autumn: rust, amber and gold
pub const P_AUTUMN: usize = 102; // 2
                                 // house furniture and decorations (`bake/furniture.rs`)
pub const P_WARDROBE: usize = 104;
pub const P_DRESSER: usize = 105;
pub const P_RACK: usize = 106;
pub const P_ARMOUR: usize = 107;
pub const P_CAULDRON: usize = 108;
pub const P_PLANT: usize = 109; // shrub, flowering herb
pub const P_CANDLES: usize = 111;
pub const P_JARS: usize = 112;
pub const P_SPINWHEEL: usize = 113;
pub const P_DESK: usize = 114;
pub const P_ORRERY: usize = 115;
pub const P_STOOL: usize = 116;
pub const P_HERBS: usize = 117;
// trees of the tropics (`bake/tropic.rs`)
pub const P_PALM: usize = 118; // tall, leaning
pub const P_BANYAN: usize = 120;
pub const P_BAMBOO: usize = 121;
/// the ruins of R'lyeh, risen from the sea (`bake/deep.rs`)
pub const P_RUIN: usize = 122; // monolith, door, jumble, idol, wreck
/// the fire bowl and the wall torch put out by day: cold ash, a charred head
pub const P_LAMP_OUT: usize = 127;
pub const P_TORCH_OUT: usize = 128;
/// a standing stone of a moongate's ring: 3 shapes
pub const P_MENHIR: usize = 129;
// Dolgrim's (`bake/dolgrim.rs`)
pub const P_VEIN: usize = 132; // iron, silver, gold, mythril
pub const P_PILLAR: usize = 136;
pub const P_PILLAR_BROKEN: usize = 137;
pub const P_DIMGATE: usize = 138;
pub const P_STAIR_UP: usize = 139;
pub const P_FISSURE: usize = 140; // 3
pub const P_DWARFKING: usize = 143;
// Greyveil Abbey's (`bake/abbey.rs`)
pub const P_VINE: usize = 144; // in fruit, in leaf, bare
                               // the seasons' trees and bushes (`bake/trees.rs`)
pub const P_SPRING: usize = 147; // 2: oaks in new leaf
pub const P_WINTER: usize = 149; // 2: oaks bare under snow
pub const P_PINE_SNOW: usize = 151; // 2
pub const P_BIRCH_GOLD: usize = 153; // 2
pub const P_BIRCH_BARE: usize = 155; // 2
pub const P_CHERRY: usize = 157; // blossom, blossom, leaf, autumn, bare
pub const P_BUSH_AUTUMN: usize = 162; // 2
pub const P_BUSH_SNOW: usize = 164; // 2
                                    // the empires (`bake/empire.rs`)
pub const P_CYPRESS: usize = 166; // 2
pub const P_OLIVE: usize = 168; // 2
pub const P_STONEPINE: usize = 170;
pub const P_COLUMN: usize = 171;
pub const P_LION: usize = 172;
pub const P_LANTERN: usize = 173;
pub const P_LANTERN_OUT: usize = 174;
// the player's own house (`bake/home.rs`)
pub const P_BEARRUG: usize = 175;
pub const P_PELT: usize = 176;
pub const P_PAINT_SHIP: usize = 177; // ship, mountains, ancestor, still life
pub const P_TIGERHEAD: usize = 181;
pub const P_ANTLERS: usize = 182;
pub const P_FIREPLACE: usize = 183;
pub const P_ARMCHAIR: usize = 184;
pub const P_STOVE: usize = 185;
pub const P_CUPBOARD: usize = 186;
pub const P_WORKTABLE: usize = 187;
pub const P_BIGBED: usize = 188;
pub const P_WASHSTAND: usize = 189;
pub const P_ROSES: usize = 190;
pub const P_CABBAGES: usize = 191;
pub const P_PUMPKINS: usize = 192;
pub const P_BEEHIVE: usize = 193;
pub const P_BENCH: usize = 194;
pub const P_WOODPILE: usize = 195;
// Velaquara's (`bake/vela.rs`)
pub const P_ROYALPALM: usize = 196; // 2
pub const P_FANPALM: usize = 198;
pub const P_FLAMETREE: usize = 199; // in bloom 2, in leaf
pub const P_BOUGAIN: usize = 202; // magenta, coral
pub const P_VLAMP: usize = 204;
pub const P_VLAMP_OUT: usize = 205;
// the rooms' (`bake/rooms.rs`)
pub const P_CRADLE: usize = 206;
pub const P_TUB: usize = 207;
pub const P_LOOM: usize = 208;
pub const P_SCREEN: usize = 209;
pub const P_CLOCK: usize = 210;
pub const P_TAPESTRY: usize = 211;
pub const P_COFFIN: usize = 212; // shut, its lid slid aside
                                 // the Moonwell's and the Glass Oasis's (`bake/wonders.rs`)
pub const P_MOONARCH: usize = 214;
pub const P_MOONFLOWER: usize = 215; // two clumps
pub const P_ELFLAMP: usize = 217;
pub const P_SWANLADY: usize = 218;
pub const P_STARMOSAIC: usize = 219;
pub const P_MOONMOSAIC: usize = 220;
pub const P_SPIRE: usize = 221; // sea-green, rose, amber
pub const P_STARWHEEL: usize = 224; // eight frames of its turning
pub const P_DESERTROSE: usize = 232;
pub const P_WATERLILY: usize = 233;
pub const P_GLASSTREE: usize = 234;
pub const P_MOONWATER: usize = 235; // the moon's face on still water
                                    // the Whale's Shore's (`bake/shore.rs`)
pub const P_WHALERIB: usize = 236; // three pairs
pub const P_WHALESKULL: usize = 239;
pub const P_WHALETAIL: usize = 240;
pub const P_CORAL: usize = 241; // red, violet, orange
pub const P_CLAM: usize = 244; // ajar, open on its pearl
pub const P_CONCH: usize = 246;
pub const P_STARFISH: usize = 247;
pub const P_LIGHTWHALE: usize = 248;
pub const P_REVUE: usize = 249; // four paintings (`bake/revue.rs`)
pub const P_STAGE: usize = 253;
pub const P_CURTAIN: usize = 254;
pub const P_DAIS: usize = 255;
// (past what a tile's one byte can say: `PAGE_TWO`)
pub const P_REVUE2: usize = 256; // three paintings more
/// the Hall of Mirrors': a carved screen, three paintings, cushions
pub const P_JALI: usize = 259;
pub const P_REVUE3: usize = 260;
pub const P_BOLSTER: usize = 263;
/// carved stone (`bake/mandapa.rs`): six bays of a wall, what is over a
/// door, and what stands about
pub const P_CARVED: usize = 264;
pub const P_LINTEL: usize = 270;
pub const P_STONE_ELEPHANT: usize = 271;
pub const P_APSARA: usize = 272; // two
pub const P_TURNED: usize = 274;
/// of the quest at the Hall of Mirrors: a stone with nobody on it, the dancer
/// who looks round, an old lady laughing, a glass, a stone half cut, an aunt
pub const P_EMPTY: usize = 275; // six
/// the Night of Lamps (`game/feast.rs`): a lamp in a leaf, a paper lotus, the
/// raft that the rockets go up from, a garland on two poles
pub const P_FEAST: usize = 281; // four
/// the year's celebrations (`game/fetes.rs`): a maypole, a bonfire (four
/// frames), a corn-maiden, a long table, pumpkins, a fir with candles, a
/// snowman, gifts, a rack of lanterns, a dragon's head and its hoops, a pole
/// of masks, a paper lantern that flies, a basket of flowers, the dragon from
/// behind
pub const P_FETE: usize = 285; // nineteen, the last a lamplighter's cart
/// what the towns put on for them (`game/decked.rs`): three to a
/// celebration, for by a door, on a lamp-post, and along a wall
pub const P_DECK: usize = 304; // twenty-one
/// Hrimland, north of the North (`world/norse.rs`): a longship in lengths
/// (bow, middle, mast, stern), stockfish on a rack, rune stones (two), a
/// carved post, a tile of a longhouse wall (two), a whale's jaws, an iron
/// fire-basket, a sledge of furs, a hull on the stocks, nets, floes (two), a
/// seal upon one, pines in snow (two), a birch, reindeer (two), a walrus,
/// steam over a spring (four frames), a raven banner, a high seat, a long
/// fire (four frames), a drinking-table
pub const P_NORSE: usize = 325; // thirty-two
pub const N_NORSE: usize = 32;
/// the Burning Sea's (`world/erg.rs`): a worm's head (its mouth shut, half
/// open, wide), a ring of its body and of its tail, sand heaved up over it;
/// spice, a little and a great deal, and heaped for sale; a tent of black
/// hair, one of indigo; glass fused by lightning (two); a great drum; salt
/// in blocks, and a pillar of it; the front of a hall cut in the red rock;
/// a carved worm; a worm's tooth set on end; rugs on a line; dyed cloth on
/// poles; jars under an awning; a still for spice; a sphinx, an obelisk, a pair of scales
pub const P_ERG: usize = 357; // thirty-two
pub const N_ERG: usize = 32;
/// the Hall of the Evening Star (`bake/moonhall.rs`): five bays of its wall,
/// what is over a door, the dancing-floor, and with a willow behind it, a
/// white tree with lamps, a dancer in silver, a pool, a harp, the
/// willow where there is no moon; four paintings, and the third put right
pub const P_MOON: usize = 389; // eighteen
pub const P_REVUE4: usize = P_MOON + 13;
/// Skarvik and the Howes (`bake/skar.rs`): a pot for boiling fat, casks,
/// harpoons on a rail; a whale in lengths (tail, middle, head); a small boat,
/// turned over and afloat; the tipping light; birds on a rock and off it; a
/// hoist; a skin in a frame; a red wall, and one with a window; stones of a
/// stone ship (two); a little howe, the door of the great one; a thorn with
/// ravens; a skull on a pole; a light over gold; a bed in a ship, what lies
/// about it; a whale far out, its back and its tail
pub const P_SKAR: usize = 407;
pub const N_SKAR: usize = 26;
/// The witches' (`bake/witch.rs`): a cauldron, a skull on a post, herbs on a
/// rail, toadstools (great, and a ring of little ones), a broom, a mortar, an
/// owl, a shelf of jars, a tree of charms, a nest with an egg in it, a wall of
/// their cottage, and one with a window
pub const P_WITCH: usize = P_SKAR + N_SKAR;
pub const N_WITCH: usize = 15;
/// what belongs to a boat that has not come in (`bake/skar.rs`): a puffin by
/// himself; the boat, with two men and nobody steering; the same with
/// somebody; a jarl's ship
pub const P_LOST: usize = P_WITCH + N_WITCH;
pub const N_LOST: usize = 4;
/// people asleep (`bake/rest.rs`): four in a bed, four on a mat
pub const P_ABED: usize = P_LOST + N_LOST;
pub const N_ABED: usize = 8;
/// a full sack; a dark lantern and a rope with a hook (`bake/night.rs`)
pub const P_NIGHT: usize = P_ABED + N_ABED;
pub const N_NIGHT: usize = 2;
/// the Roll of Duskhold on its lectern; a rack of mended spoons
pub const P_ROLL: usize = P_NIGHT + N_NIGHT;
pub const N_ROLL: usize = 2;
/// a watch-lamp on its post: out, and lit
pub const P_POST: usize = P_ROLL + N_ROLL;
pub const N_POST: usize = 2;
/// the Bonemarch's (`bake/march.rs`; which is which: `world/march.rs`)
pub const P_MARCH: usize = P_POST + N_POST;
pub const N_MARCH: usize = 20;
/// *The One Who Said No*, at the Kiln (`bake/march.rs`): a rack of orders,
/// a thorn with a hole under it, and in flower; and two of clay at leisure
pub const P_CLAYMEN: usize = P_MARCH + N_MARCH;
pub const N_CLAYMEN: usize = 5;
/// the race's (`game/race.rs`): a pole with pennants, a table for bets
pub const P_RACE: usize = P_CLAYMEN + N_CLAYMEN;
pub const N_RACE: usize = 2;
/// the Sundered Sea's (`bake/isles.rs`; which is which: `world/isles.rs`)
pub const P_ISLE: usize = P_RACE + N_RACE;
pub const N_ISLE: usize = 18;
/// the Boar's Table (`bake/revel.rs`): a table, casks, a chair, shields
pub const P_REVEL: usize = P_ISLE + N_ISLE;
pub const N_REVEL: usize = 4;
/// *Good for Everything* (`bake/cure.rs`): the blue cart, and its barrel
pub const P_CURE: usize = P_REVEL + N_REVEL;
pub const N_CURE: usize = 2;
/// what a council does, in the street (`bake/halls.rs`): the banners of the four
/// houses, a shut gate, a fire of herbs, the fever's flag and its cart, medicine, and
/// what a war leaves: stakes, and what people could carry
pub const P_HALLS: usize = P_CURE + N_CURE;
/// (and three places to be looked into: `game/mystery.rs`)
pub const N_HALLS: usize = 14;
pub const N_PROPS: usize = P_HALLS + N_HALLS;
/// One of the props from 256 on, as the picture of somebody who is a thing
/// (`Game::show_prop`).
pub const fn as_pic(k: usize) -> usize {
    if k < 512 {
        5 << 8 | (k - 256)
    } else {
        7 << 8 | (k - 512)
    }
}

/// flames licking up from `base`, varied by animation frame `f`
fn flames(p: &mut Vec<Prim>, base: V3, size: f32, f: usize) {
    for i in 0..7 {
        let a = i as f32 * 2.4 + f as f32 * 1.3;
        let r = size * (0.25 + hsh(i + f * 7, 70) * 0.35);
        let h = size * (0.7 + hsh(i + f * 7, 71) * 0.9);
        let b = [
            base[0] + a.cos() * r * 0.6,
            base[1] + a.sin() * r * 0.6,
            base[2],
        ];
        let tip = [
            b[0] + (hsh(i + f * 7, 72) - 0.5) * size * 0.4,
            b[1],
            b[2] + h,
        ];
        let col = if i < 3 {
            0xffc848ff
        } else if i < 5 {
            0xe86414ff
        } else {
            0xa82a0cff
        };
        prim(p, b, tip, r, 0.01, col, Mat::Glow);
    }
}
pub const PROP_FW: usize = 128;
pub const PROP_FH: usize = 128;
pub const PROP_ANCHOR: (f32, f32) = (64.0, 116.0);

fn bx(v: &mut Vec<BoxP>, c: V3, h: V3, color: u32, mat: Mat) {
    v.push(BoxP {
        c,
        h,
        yaw: 0.0,
        color,
        mat,
    });
}
fn hsh(i: usize, k: usize) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9e37_79b9) ^ (k as u32).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    (h & 0xffff) as f32 / 65536.0
}

/// a prop model in local metres, front facing +x
fn prop(kind: usize) -> Figure {
    let mut p: Vec<Prim> = vec![];
    let mut b: Vec<BoxP> = vec![];
    let wood = 0x6a4628ff;
    let dark = 0x3e2816ff;
    if furniture::build(kind, &mut p, &mut b)
        || home::build(kind, &mut p, &mut b)
        || tropic::build(kind, &mut p, &mut b)
        || trees::build(kind, &mut p, &mut b)
        || deep::build(kind, &mut p, &mut b)
        || dolgrim::build(kind, &mut p, &mut b)
        || abbey::build(kind, &mut p, &mut b)
        || empire::build(kind, &mut p, &mut b)
        || vela::build(kind, &mut p, &mut b)
        || rooms::build(kind, &mut p, &mut b)
        || wonders::build(kind, &mut p, &mut b)
        || shore::build(kind, &mut p)
        || revue::build(kind, &mut p, &mut b)
        || mandapa::build(kind, &mut p, &mut b)
        || moonhall::build(kind, &mut p, &mut b)
        || skar::build(kind, &mut p, &mut b)
        || rest::build(kind, &mut p, &mut b)
        || night::build(kind, &mut p, &mut b)
        || march::build(kind, &mut p, &mut b)
        || revel::build(kind, &mut p, &mut b)
        || cure::build(kind, &mut p, &mut b)
        || halls::build(kind, &mut p, &mut b)
        || isles::build(kind, &mut p, &mut b)
        || witch::build(kind, &mut p, &mut b)
        || fetes::build(kind, &mut p, &mut b)
        || decked::build(kind, &mut p, &mut b)
        || norse::build(kind, &mut p, &mut b)
        || erg::build(kind, &mut p, &mut b)
    {
        return Figure {
            prims: p,
            boxes: b,
            pitch: 0.0,
            roll: 0.0,
            lift: 0.0,
        };
    }
    if (P_MENHIR..P_MENHIR + 3).contains(&kind) {
        // a rough standing stone, taller than a man, leaning a little,
        // its weathered faces spotted with lichen
        let v = kind - P_MENHIR;
        let stone = [0x6e6a62ff, 0x66625cff, 0x74706aff][v];
        let h = [1.35, 1.1, 1.25][v];
        let lean = [0.06, -0.12, 0.1][v];
        // rough-hewn: blocks of the one stone, each a little narrower and
        // turned a little from the one below, so its faces break the light
        let n = 3;
        for k in 0..n {
            let f = k as f32 / n as f32;
            let hz = h / n as f32 * 0.5;
            let wdt = 0.27 - f * 0.08 + hsh(k, 320 + v) * 0.03;
            let dep = 0.17 - f * 0.04;
            b.push(BoxP {
                c: [lean * (f + 0.12), 0.0, hz * (2 * k + 1) as f32],
                h: [dep, wdt, hz * 1.08],
                yaw: 0.35 + (hsh(k, 330 + v) - 0.5) * 0.35 + v as f32 * 0.5,
                color: shade_col(stone, 0.92 + hsh(k, 340 + v) * 0.16),
                mat: Mat::Matte,
            });
        }
        // a weathered, rounded crown
        prim(
            &mut p,
            [lean, 0.0, h * 0.9],
            [lean * 1.05, 0.02, h * 0.97],
            0.13,
            0.09,
            stone,
            Mat::Matte,
        );
        for i in 0..9 {
            let a = hsh(i, 300 + v) * std::f32::consts::TAU;
            let zf = 0.1 + hsh(i, 310 + v) * 0.8;
            let r = 0.2 - zf * 0.06;
            let c = [lean * zf + a.cos() * r * 0.7, a.sin() * r, h * zf];
            let col = if i % 3 == 0 { 0x8a8a4aff } else { 0x5a6a3aff };
            prim(&mut p, c, c, 0.05, 0.05, col, Mat::Leaf);
        }
        return Figure {
            prims: p,
            boxes: b,
            pitch: 0.0,
            roll: 0.0,
            lift: 0.0,
        };
    }
    match kind {
        P_THRONE => {
            // a high-backed oak throne on a stone step, crimson seat, gilt finials
            let gold = 0xd8b050ff;
            let red = 0x7a1a1aff;
            bx(
                &mut b,
                [0.0, 0.0, 0.06],
                [0.38, 0.38, 0.06],
                0x5a5852ff,
                Mat::Stone,
            );
            bx(
                &mut b,
                [0.02, 0.0, 0.3],
                [0.24, 0.26, 0.18],
                wood,
                Mat::Wood,
            );
            bx(
                &mut b,
                [0.04, 0.0, 0.5],
                [0.22, 0.24, 0.03],
                red,
                Mat::Matte,
            );
            // the back
            bx(
                &mut b,
                [-0.2, 0.0, 0.95],
                [0.05, 0.26, 0.5],
                wood,
                Mat::Wood,
            );
            bx(
                &mut b,
                [-0.16, 0.0, 0.95],
                [0.02, 0.18, 0.4],
                red,
                Mat::Matte,
            );
            // arms
            for y in [-0.24f32, 0.24] {
                bx(&mut b, [0.02, y, 0.66], [0.22, 0.04, 0.03], dark, Mat::Wood);
                bx(&mut b, [0.2, y, 0.58], [0.03, 0.035, 0.1], dark, Mat::Wood);
            }
            for y in [-0.22f32, 0.0, 0.22] {
                prim(
                    &mut p,
                    [-0.2, y, 1.45],
                    [-0.2, y, 1.53],
                    0.045,
                    0.02,
                    gold,
                    Mat::Metal,
                );
            }
        }
        P_SHROOM | 16 => {
            let cap = if kind == P_SHROOM {
                0x8a2a20ffu32
            } else {
                0x5a4a8aff
            };
            prim(
                &mut p,
                [0.0, 0.0, 0.0],
                [0.03, 0.0, 0.95],
                0.13,
                0.09,
                0xc8bca0ff,
                Mat::Matte,
            );
            for j in 0..10 {
                let a = j as f32 / 10.0 * std::f32::consts::TAU;
                let c = [a.cos() * 0.38, a.sin() * 0.38, 0.98];
                prim(&mut p, c, c, 0.17, 0.17, cap, Mat::Hair);
            }
            prim(
                &mut p,
                [0.0, 0.0, 1.05],
                [0.0, 0.0, 1.05],
                0.36,
                0.36,
                cap,
                Mat::Hair,
            );
            for j in 0..6 {
                let a = hsh(j, 70) * std::f32::consts::TAU;
                let r = 0.15 + hsh(j, 71) * 0.25;
                let c = [a.cos() * r, a.sin() * r, 1.17 + 0.1 * (0.4 - r)];
                prim(&mut p, c, c, 0.045, 0.045, 0xe8e0c8ff, Mat::Matte);
            }
        }

        P_SACKS => {
            let burlap = [0x8a7450ffu32, 0x7a6644ff, 0x948058ff];
            for (k, &(x, y, lean)) in [
                (-0.12f32, -0.2f32, 0.1f32),
                (0.18, 0.12, -0.12),
                (-0.25, 0.3, 0.05),
            ]
            .iter()
            .enumerate()
            {
                let col = burlap[k];
                let s = if k == 2 { 0.8 } else { 1.0 };
                prim(
                    &mut p,
                    [x, y, 0.2 * s],
                    [x + lean, y, 0.45 * s],
                    0.26 * s,
                    0.2 * s,
                    col,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [x + lean, y, 0.5 * s],
                    [x + lean * 1.3, y, 0.6 * s],
                    0.08 * s,
                    0.06 * s,
                    shade_col(col, 0.8),
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [x + lean * 1.2, y, 0.55 * s],
                    [x + lean * 1.2, y, 0.55 * s],
                    0.075 * s,
                    0.075 * s,
                    0x3a2a18ff,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [x + lean * 1.4, y, 0.63 * s],
                    [x + lean * 1.4, y, 0.63 * s],
                    0.09 * s,
                    0.09 * s,
                    shade_col(col, 0.85),
                    Mat::Matte,
                );
            }
        }
        P_SKULLS => {
            let bone = 0xcfc4a4ff;
            let pile: [(f32, f32, f32); 10] = [
                (0.0, 0.0, 0.1),
                (0.22, 0.05, 0.1),
                (-0.2, 0.12, 0.1),
                (0.05, -0.22, 0.1),
                (-0.15, -0.18, 0.1),
                (0.2, -0.2, 0.09),
                (0.08, 0.0, 0.28),
                (-0.1, -0.05, 0.27),
                (0.0, -0.12, 0.27),
                (0.0, -0.05, 0.44),
            ];
            for (i, &(x, y, zc)) in pile.iter().enumerate() {
                let a = (hsh(i, 90) - 0.5) * 2.4; // mostly glaring at the viewer
                let (dx, dy) = (a.cos(), a.sin());
                prim(&mut p, [x, y, zc], [x, y, zc], 0.1, 0.1, bone, Mat::Bone);
                let j = [x + dx * 0.07, y + dy * 0.07, zc - 0.06];
                prim(&mut p, j, j, 0.06, 0.06, shade_col(bone, 0.9), Mat::Bone);
                for side in [-1.0f32, 1.0] {
                    let e = [
                        x + dx * 0.085 - dy * side * 0.04,
                        y + dy * 0.085 + dx * side * 0.04,
                        zc + 0.0,
                    ];
                    prim(&mut p, e, e, 0.03, 0.03, 0x120c08ff, Mat::Matte);
                }
            }
            // a few long bones
            prim(
                &mut p,
                [-0.35, 0.1, 0.03],
                [0.1, 0.38, 0.03],
                0.03,
                0.03,
                bone,
                Mat::Bone,
            );
            prim(
                &mut p,
                [0.3, -0.35, 0.03],
                [0.4, 0.1, 0.05],
                0.028,
                0.028,
                bone,
                Mat::Bone,
            );
        }
        P_TORCH | P_TORCH_OUT => {
            // an iron bracket on the wall (behind is -x), the torch leaning out
            // (by day put out, its head charred black)
            prim(
                &mut p,
                [-0.12, 0.0, 0.0],
                [0.06, 0.0, 0.04],
                0.025,
                0.02,
                0x2e2e30ff,
                Mat::Metal,
            );
            prim(
                &mut p,
                [-0.12, 0.0, -0.06],
                [-0.12, 0.0, 0.08],
                0.03,
                0.03,
                0x2e2e30ff,
                Mat::Metal,
            );
            prim(
                &mut p,
                [0.04, 0.0, -0.08],
                [0.12, 0.0, 0.32],
                0.03,
                0.035,
                0x4a3220ff,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.11, 0.0, 0.28],
                [0.13, 0.0, 0.36],
                0.055,
                0.05,
                0x2a1a10ff,
                Mat::Matte,
            );
            if kind == P_TORCH_OUT {
                prim(
                    &mut p,
                    [0.13, 0.0, 0.37],
                    [0.135, 0.0, 0.41],
                    0.04,
                    0.03,
                    0x141010ff,
                    Mat::Matte,
                );
            } else {
                prim(
                    &mut p,
                    [0.13, 0.0, 0.38],
                    [0.16, 0.0, 0.6],
                    0.075,
                    0.01,
                    0xff8a20ff,
                    Mat::Glow,
                );
                prim(
                    &mut p,
                    [0.13, 0.0, 0.38],
                    [0.14, 0.0, 0.5],
                    0.045,
                    0.01,
                    0xffe070ff,
                    Mat::Glow,
                );
            }
        }
        k if k == P_BANNER || k == P_BANNER + 1 => {
            // cloth hanging flat against a wall that faces +x
            let (cloth, mark) = if k == P_BANNER {
                (0x6a1a18ffu32, 0xc8a040ffu32)
            } else {
                (0x1e3a22ff, 0xb8b0a0ff)
            };
            prim(
                &mut p,
                [0.04, -0.3, 0.95],
                [0.04, 0.3, 0.95],
                0.025,
                0.025,
                0x3e2816ff,
                Mat::Matte,
            );
            bx(
                &mut b,
                [0.03, 0.0, 0.55],
                [0.012, 0.24, 0.38],
                cloth,
                Mat::Matte,
            );
            // swallow-tail: two narrower strips below
            bx(
                &mut b,
                [0.03, -0.14, 0.1],
                [0.012, 0.1, 0.08],
                cloth,
                Mat::Matte,
            );
            bx(
                &mut b,
                [0.03, 0.14, 0.1],
                [0.012, 0.1, 0.08],
                cloth,
                Mat::Matte,
            );
            bx(
                &mut b,
                [0.045, 0.0, 0.62],
                [0.008, 0.13, 0.02],
                mark,
                Mat::Metal,
            );
            bx(
                &mut b,
                [0.045, 0.0, 0.6],
                [0.008, 0.02, 0.2],
                mark,
                Mat::Metal,
            );
            bx(
                &mut b,
                [0.045, 0.0, 0.9],
                [0.008, 0.24, 0.02],
                mark,
                Mat::Metal,
            );
        }
        P_STATUE => {
            let stone = 0x7e7a72ff;
            let moss = 0x5a6248ff;
            bx(
                &mut b,
                [0.0, 0.0, 0.28],
                [0.42, 0.42, 0.28],
                shade_col(stone, 0.85),
                Mat::Matte,
            );
            bx(
                &mut b,
                [0.0, 0.0, 0.6],
                [0.36, 0.36, 0.04],
                stone,
                Mat::Matte,
            );
            // a hooded knight resting both hands on a greatsword
            prim(
                &mut p,
                [0.0, 0.0, 0.64],
                [0.0, 0.0, 1.62],
                0.3,
                0.17,
                stone,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, -0.17, 1.6],
                [0.0, 0.17, 1.6],
                0.1,
                0.1,
                stone,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.0, 1.72],
                [0.0, 0.0, 1.86],
                0.12,
                0.13,
                stone,
                Mat::Matte,
            );
            prim(
                &mut p,
                [-0.03, 0.0, 1.9],
                [-0.03, 0.0, 1.9],
                0.13,
                0.13,
                shade_col(stone, 0.9),
                Mat::Matte,
            );
            for side in [-1.0f32, 1.0] {
                prim(
                    &mut p,
                    [0.0, side * 0.19, 1.58],
                    [0.18, side * 0.1, 1.3],
                    0.06,
                    0.05,
                    stone,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [0.18, side * 0.1, 1.3],
                    [0.26, side * 0.03, 1.26],
                    0.05,
                    0.045,
                    stone,
                    Mat::Matte,
                );
            }
            prim(
                &mut p,
                [0.28, 0.0, 0.66],
                [0.28, 0.0, 1.22],
                0.035,
                0.02,
                stone,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.28, -0.12, 1.22],
                [0.28, 0.12, 1.22],
                0.025,
                0.025,
                stone,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.28, 0.0, 1.22],
                [0.28, 0.0, 1.38],
                0.025,
                0.025,
                stone,
                Mat::Matte,
            );
            // weathering
            for i in 0..7 {
                let c = [
                    hsh(i, 80) * 0.5 - 0.25,
                    hsh(i, 81) * 0.5 - 0.25,
                    0.55 + hsh(i, 82) * 0.15,
                ];
                prim(&mut p, c, c, 0.05, 0.05, moss, Mat::Matte);
            }
        }
        P_WELL => {
            let stone = 0x6e6a62ff;
            for k in 0..8 {
                let yaw = k as f32 / 8.0 * std::f32::consts::PI;
                b.push(BoxP {
                    c: [0.0, 0.0, 0.3],
                    h: [0.55, 0.23, 0.3],
                    yaw,
                    color: if k % 2 == 0 {
                        stone
                    } else {
                        shade_col(stone, 0.9)
                    },
                    mat: Mat::Matte,
                });
            }
            b.push(BoxP {
                c: [0.0, 0.0, 0.605],
                h: [0.42, 0.17, 0.01],
                yaw: 0.0,
                color: 0x0a0c10ff,
                mat: Mat::Matte,
            });
            b.push(BoxP {
                c: [0.0, 0.0, 0.605],
                h: [0.42, 0.17, 0.01],
                yaw: std::f32::consts::FRAC_PI_2,
                color: 0x0a0c10ff,
                mat: Mat::Matte,
            });
            b.push(BoxP {
                c: [0.0, 0.0, 0.605],
                h: [0.3, 0.3, 0.01],
                yaw: std::f32::consts::FRAC_PI_4,
                color: 0x0a0c10ff,
                mat: Mat::Matte,
            });
            for side in [-1.0f32, 1.0] {
                bx(
                    &mut b,
                    [0.0, side * 0.5, 1.05],
                    [0.05, 0.05, 0.45],
                    wood,
                    Mat::Matte,
                );
                // a little gabled roof
                b.push(BoxP {
                    c: [side * 0.2, 0.0, 1.62],
                    h: [0.26, 0.62, 0.02],
                    yaw: 0.0,
                    color: dark,
                    mat: Mat::Matte,
                });
            }
            prim(
                &mut p,
                [-0.38, 0.0, 1.55],
                [0.38, 0.0, 1.55],
                0.02,
                0.02,
                dark,
                Mat::Matte,
            );
            prim(
                &mut p,
                [-0.45, 0.0, 1.62],
                [0.0, 0.0, 1.78],
                0.03,
                0.03,
                dark,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.45, 0.0, 1.62],
                [0.0, 0.0, 1.78],
                0.03,
                0.03,
                dark,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.0, 1.5],
                [0.0, 0.0, 1.1],
                0.012,
                0.012,
                0x8a7a5aff,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.0, 0.98],
                [0.0, 0.0, 1.1],
                0.09,
                0.1,
                wood,
                Mat::Matte,
            );
            prim(
                &mut p,
                [-0.1, 0.0, 1.03],
                [0.1, 0.0, 1.03],
                0.105,
                0.105,
                0x2e2e30ff,
                Mat::Metal,
            );
        }
        P_LONGTABLE => {
            // a trestle table two tiles long (along y), benches either side
            bx(
                &mut b,
                [0.0, 0.0, 0.74],
                [0.42, 1.25, 0.035],
                wood,
                Mat::Wood,
            );
            for y in [-1.0f32, 1.0] {
                bx(&mut b, [0.0, y, 0.37], [0.3, 0.04, 0.37], dark, Mat::Wood);
                bx(&mut b, [0.0, y, 0.05], [0.36, 0.06, 0.05], dark, Mat::Wood);
            }
            bx(&mut b, [0.0, 0.0, 0.3], [0.03, 1.0, 0.03], dark, Mat::Wood);
            for x in [-0.68f32, 0.68] {
                bx(&mut b, [x, 0.0, 0.44], [0.12, 1.15, 0.03], wood, Mat::Wood);
                for y in [-0.95f32, 0.95] {
                    bx(&mut b, [x, y, 0.21], [0.03, 0.03, 0.21], dark, Mat::Wood);
                }
            }
            // supper: tankards, a loaf, a candle
            for (i, y) in [-0.8f32, -0.2, 0.5].iter().enumerate() {
                let x = if i % 2 == 0 { 0.2 } else { -0.2 };
                prim(
                    &mut p,
                    [x, *y, 0.79],
                    [x, *y, 0.9],
                    0.045,
                    0.045,
                    0x8a8e94ff,
                    Mat::Metal,
                );
            }
            prim(
                &mut p,
                [-0.1, 0.9, 0.8],
                [0.05, 1.05, 0.82],
                0.08,
                0.07,
                0x9a6a30ff,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.1, 0.78],
                [0.0, 0.1, 0.9],
                0.025,
                0.025,
                0xe8e0c0ff,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.1, 0.93],
                [0.0, 0.1, 0.93],
                0.018,
                0.018,
                0xffc040ff,
                Mat::Glow,
            );
        }
        P_CART => {
            // a hand cart two tiles long (along y): bed, sides, two wheels, shafts
            bx(&mut b, [0.0, -0.2, 0.7], [0.55, 0.9, 0.05], wood, Mat::Wood);
            for x in [-0.53f32, 0.53] {
                bx(&mut b, [x, -0.2, 0.88], [0.03, 0.9, 0.15], dark, Mat::Wood);
            }
            bx(
                &mut b,
                [0.0, -1.08, 0.88],
                [0.55, 0.03, 0.15],
                dark,
                Mat::Wood,
            );
            prim(
                &mut p,
                [-0.7, -0.1, 0.42],
                [0.7, -0.1, 0.42],
                0.04,
                0.04,
                dark,
                Mat::Wood,
            );
            for x in [-0.66f32, 0.66] {
                for k in 0..16 {
                    let a = k as f32 / 16.0 * std::f32::consts::TAU;
                    let a2 = (k + 1) as f32 / 16.0 * std::f32::consts::TAU;
                    prim(
                        &mut p,
                        [x, -0.1 + a.cos() * 0.4, 0.42 + a.sin() * 0.4],
                        [x, -0.1 + a2.cos() * 0.4, 0.42 + a2.sin() * 0.4],
                        0.045,
                        0.045,
                        dark,
                        Mat::Wood,
                    );
                }
                for k in 0..4 {
                    let a = k as f32 / 4.0 * std::f32::consts::PI;
                    prim(
                        &mut p,
                        [x, -0.1 + a.cos() * 0.38, 0.42 + a.sin() * 0.38],
                        [x, -0.1 - a.cos() * 0.38, 0.42 - a.sin() * 0.38],
                        0.02,
                        0.02,
                        wood,
                        Mat::Wood,
                    );
                }
                prim(
                    &mut p,
                    [x * 0.55, 0.7, 0.72],
                    [x * 0.45, 1.3, 0.05],
                    0.035,
                    0.03,
                    wood,
                    Mat::Wood,
                );
            }
            // a load of sacks and a barrel
            for (y, col) in [(-0.7f32, 0x8a7450ffu32), (-0.25, 0x7a6644ff)] {
                prim(
                    &mut p,
                    [0.1, y, 0.85],
                    [0.0, y, 1.0],
                    0.24,
                    0.18,
                    col,
                    Mat::Matte,
                );
            }
            for k in 0..8 {
                let yaw = k as f32 / 8.0 * std::f32::consts::PI;
                b.push(BoxP {
                    c: [0.0, 0.35, 1.03],
                    h: [0.24, 0.1, 0.3],
                    yaw,
                    color: if k % 2 == 0 { wood } else { 0x5e3e22ff },
                    mat: Mat::Matte,
                });
            }
        }
        k if (P_FX_EXPLO..P_FX_EXPLO + 8).contains(&k) => {
            // a burst: white heat, then orange fire, then rolling smoke
            let t = (k - P_FX_EXPLO) as f32 / 7.0;
            for i in 0..18 {
                let a = hsh(i, 50) * std::f32::consts::TAU;
                let up = hsh(i, 51) * 0.9 + 0.1;
                let reach = (0.15 + t * 1.1) * (0.5 + hsh(i, 52) * 0.6);
                let c = [
                    a.cos() * reach * (1.0 - up * 0.5),
                    a.sin() * reach * (1.0 - up * 0.5),
                    0.3 + up * reach * 1.1 + t * 0.4,
                ];
                let r = (0.32 * (1.0 - t * 0.6) + hsh(i, 53) * 0.12) * (0.6 + t * 0.8);
                let heat = (1.0 - t * 1.3 + hsh(i, 54) * 0.3).clamp(0.0, 1.0);
                let (col, mat) = if heat > 0.75 {
                    (0xffd060ffu32, Mat::Glow)
                } else if heat > 0.4 {
                    (0xe86818ff, Mat::Glow)
                } else if heat > 0.15 {
                    (0xa02a0cff, Mat::Glow)
                } else {
                    (0x3a3230ff, Mat::Matte)
                };
                prim(&mut p, c, c, r, r, col, mat);
            }
        }
        k if (P_FX_FLAME..P_FX_FLAME + 8).contains(&k) => {
            // a pillar of fire rising, roaring, then guttering out
            let f = k - P_FX_FLAME;
            let t = f as f32 / 7.0;
            let rise = (t * 3.0).min(1.0);
            let fade = if t > 0.6 { 1.0 - (t - 0.6) / 0.4 } else { 1.0 };
            for i in 0..16 {
                let fi = i as f32 / 16.0;
                let z = fi * 2.6 * rise;
                let wob = (fi * 9.0 + f as f32 * 1.7).sin() * 0.12;
                let r = (0.42 * (1.0 - fi) + 0.06) * (0.5 + fade * 0.5);
                if fi > fade + 0.1 {
                    continue;
                }
                let col = if fi < 0.25 {
                    0xffc848ffu32
                } else if fi < 0.6 {
                    0xe86414ff
                } else {
                    0xa82a0cff
                };
                for j in 0..3 {
                    let a = j as f32 * 2.1 + f as f32 * 0.9 + fi * 4.0;
                    let c = [a.cos() * r * 0.45 + wob, a.sin() * r * 0.45, z];
                    prim(&mut p, c, c, r * 0.7, r * 0.7, col, Mat::Glow);
                }
            }
        }
        k if (P_FX_HEAL..P_FX_HEAL + 8).contains(&k) => {
            // motes of light spiralling up around the figure
            let t = (k - P_FX_HEAL) as f32 / 8.0;
            for i in 0..22 {
                let fi = i as f32 / 22.0;
                let z = ((fi + t) % 1.0) * 2.2;
                let a = fi * 13.0 + t * std::f32::consts::TAU;
                let r = 0.5 - z * 0.08;
                let size = 0.05 + 0.04 * (1.0 - (z / 2.2 - 0.5).abs() * 2.0);
                let col = if i % 3 == 0 {
                    0x5a9ae0ffu32
                } else {
                    0xd8a838ff
                };
                let c = [a.cos() * r, a.sin() * r, z];
                prim(&mut p, c, c, size, size, col, Mat::Glow);
            }
            let c = [0.0, 0.0, 0.0];
            prim(&mut p, c, c, 0.01, 0.01, 0xffe8a0ff, Mat::Glow);
        }
        k if (P_FX_BALL..P_FX_BALL + 4).contains(&k) => {
            let f = k - P_FX_BALL;
            prim(
                &mut p,
                [0.0, 0.0, 0.3],
                [0.0, 0.0, 0.3],
                0.16,
                0.16,
                0xffd060ff,
                Mat::Glow,
            );
            for i in 0..9 {
                let a = i as f32 / 9.0 * std::f32::consts::TAU + f as f32 * 0.7;
                let l = 0.18 + hsh(i + f * 9, 60) * 0.12;
                let c = [a.cos() * l, a.sin() * l, 0.3 + (a * 2.0).sin() * 0.1];
                prim(
                    &mut p,
                    c,
                    c,
                    0.1,
                    0.1,
                    if i % 2 == 0 { 0xe87018ff } else { 0xb8380cff },
                    Mat::Glow,
                );
            }
        }
        k if (P_CRAG..P_CRAG + 6).contains(&k) => {
            // a mass of broken rock filling its tile
            let v = k - P_CRAG;
            let tall = v >= 3;
            let hgt = if tall { 1.25 } else { 0.7 };
            let rock = [0x52483effu32, 0x473e35ff, 0x5c5146ff, 0x3e362eff];
            bx(
                &mut b,
                [0.0, 0.0, hgt * 0.5],
                [0.72, 0.72, hgt * 0.5],
                rock[0],
                Mat::Matte,
            );
            for i in 0..(if tall { 9 } else { 7 }) {
                let (u, w) = (
                    hsh(i, v * 13 + 1) * 1.1 - 0.55,
                    hsh(i, v * 13 + 2) * 1.1 - 0.55,
                );
                let sz = 0.22 + hsh(i, v * 13 + 3) * 0.25;
                let top = hgt + hsh(i, v * 13 + 4) * (if tall { 0.75 } else { 0.4 });
                b.push(BoxP {
                    c: [u, w, top * 0.5],
                    h: [sz, sz * (0.6 + hsh(i, v * 13 + 5) * 0.5), top * 0.5],
                    yaw: hsh(i, v * 13 + 6) * std::f32::consts::PI,
                    color: rock[(hsh(i, v * 13 + 7) * 4.0) as usize % 4],
                    mat: Mat::Matte,
                });
            }
            // rounded boulders breaking up the blocky mass, and moss
            for i in 0..10 {
                let c = [
                    hsh(i, v * 13 + 8) * 1.3 - 0.65,
                    hsh(i, v * 13 + 9) * 1.3 - 0.65,
                    hsh(i, v * 13 + 10) * (hgt + 0.3),
                ];
                let r = 0.18 + hsh(i, v * 13 + 11) * 0.2;
                prim(
                    &mut p,
                    c,
                    [c[0] + 0.08, c[1], c[2] + 0.05],
                    r,
                    r * 0.9,
                    rock[i % 4],
                    Mat::Matte,
                );
            }
            for i in 0..4 {
                let c = [
                    hsh(i, v * 13 + 12) * 1.0 - 0.5,
                    hsh(i, v * 13 + 13) * 1.0 - 0.5,
                    hgt + 0.05,
                ];
                prim(&mut p, c, c, 0.12, 0.12, 0x3e4a30ff, Mat::Leaf);
            }
        }

        k if k == P_DOOR || k == P_DOOR + 1 => {
            // a doorway in a wall running along y: lintel, one post, the leaf swung inward (-x)
            let side = if k == P_DOOR { -1.0f32 } else { 1.0 };
            bx(&mut b, [0.0, 0.0, 1.17], [0.2, 0.72, 0.07], dark, Mat::Wood);
            bx(
                &mut b,
                [0.0, side * 0.66, 0.55],
                [0.2, 0.07, 0.55],
                dark,
                Mat::Wood,
            );
            let hinge = [-0.12, side * 0.58];
            let ang = std::f32::consts::FRAC_PI_2 * 0.85;
            let dir = [-ang.sin(), -side * ang.cos()];
            let len = 0.55;
            b.push(BoxP {
                c: [
                    hinge[0] + dir[0] * len * 0.5,
                    hinge[1] + dir[1] * len * 0.5,
                    0.52,
                ],
                h: [len * 0.5, 0.035, 0.5],
                yaw: dir[1].atan2(dir[0]),
                color: wood,
                mat: Mat::Matte,
            });
            for z in [0.2f32, 0.85] {
                prim(
                    &mut p,
                    [hinge[0], hinge[1], z],
                    [hinge[0] + dir[0] * 0.3, hinge[1] + dir[1] * 0.3, z],
                    0.02,
                    0.02,
                    0x2e2e30ff,
                    Mat::Metal,
                );
            }
        }
        P_FENCE => {
            // wrought iron: spiked posts and two rails along y
            let iron = 0x34343aff;
            for y in [-0.72f32, -0.24, 0.24, 0.72] {
                prim(
                    &mut p,
                    [0.0, y, 0.0],
                    [0.0, y, 0.95],
                    0.03,
                    0.025,
                    iron,
                    Mat::Metal,
                );
                prim(
                    &mut p,
                    [0.0, y, 0.95],
                    [0.0, y, 1.08],
                    0.04,
                    0.005,
                    iron,
                    Mat::Metal,
                );
            }
            for z in [0.3f32, 0.8] {
                prim(
                    &mut p,
                    [0.0, -0.74, z],
                    [0.0, 0.74, z],
                    0.022,
                    0.022,
                    iron,
                    Mat::Metal,
                );
            }
        }
        P_RAIL => {
            // weathered split rails, sagging a little between rough posts
            let wood = 0x6a5a44ff;
            for y in [-0.72f32, 0.72] {
                prim(
                    &mut p,
                    [0.0, y, 0.0],
                    [0.0, y, 1.05],
                    0.06,
                    0.05,
                    shade_col(wood, 0.85),
                    Mat::Matte,
                );
            }
            for (z, sag) in [(0.42f32, 0.03f32), (0.88, 0.05)] {
                prim(
                    &mut p,
                    [0.0, -0.74, z],
                    [0.02, 0.0, z - sag],
                    0.04,
                    0.036,
                    wood,
                    Mat::Wood,
                );
                prim(
                    &mut p,
                    [0.02, 0.0, z - sag],
                    [0.0, 0.74, z],
                    0.036,
                    0.04,
                    wood,
                    Mat::Wood,
                );
            }
        }
        k if k == P_GRAVE || k == P_GRAVE + 1 => {
            let stone = 0x7a7872ff;
            // the plot in front of the stone (+x): a long low mound of
            // earth, flat-topped and settled, with grass at its edges
            let earth = if k == P_GRAVE { 0x4a3a28ff } else { 0x52402aff };
            bx(
                &mut b,
                [0.47, 0.0, 0.035],
                [0.33, 0.21, 0.035],
                shade_col(earth, 0.85),
                Mat::Matte,
            );
            bx(
                &mut b,
                [0.47, 0.0, 0.085],
                [0.29, 0.17, 0.03],
                earth,
                Mat::Matte,
            );
            // a crumb of turned earth and a stone or two on top
            for (x, y, r, c) in [
                (0.32f32, 0.06f32, 0.03f32, shade_col(earth, 1.15)),
                (0.58, -0.08, 0.025, shade_col(earth, 1.2)),
                (0.66, 0.09, 0.022, 0x6a6862ff),
            ] {
                prim(&mut p, [x, y, 0.12], [x, y, 0.12], r, r, c, Mat::Matte);
            }
            // tufts of grass along the edges
            for (x, y) in [
                (0.18f32, 0.2f32),
                (0.42, 0.22),
                (0.7, 0.2),
                (0.78, -0.12),
                (0.3, -0.22),
                (0.6, -0.21),
            ] {
                prim(
                    &mut p,
                    [x, y, 0.0],
                    [x + 0.01, y, 0.09],
                    0.025,
                    0.012,
                    0x4a6a2aff,
                    Mat::Matte,
                );
            }
            if k == P_GRAVE {
                // a kerb of dressed stone round the plot
                for (c, h) in [
                    ([0.47f32, 0.235f32, 0.05f32], [0.34f32, 0.025f32, 0.05f32]),
                    ([0.47, -0.235, 0.05], [0.34, 0.025, 0.05]),
                    ([0.83, 0.0, 0.05], [0.025, 0.26, 0.05]),
                ] {
                    bx(&mut b, c, h, shade_col(stone, 0.92), Mat::Matte);
                }
                bx(
                    &mut b,
                    [-0.2, 0.0, 0.38],
                    [0.07, 0.24, 0.38],
                    stone,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [-0.2, -0.17, 0.76],
                    [-0.2, 0.17, 0.76],
                    0.07,
                    0.07,
                    stone,
                    Mat::Matte,
                );
                bx(
                    &mut b,
                    [-0.2, 0.0, 0.06],
                    [0.12, 0.3, 0.06],
                    shade_col(stone, 0.85),
                    Mat::Matte,
                );
                // a carved cross and lichen
                bx(
                    &mut b,
                    [-0.125, 0.0, 0.5],
                    [0.005, 0.025, 0.14],
                    shade_col(stone, 0.6),
                    Mat::Matte,
                );
                bx(
                    &mut b,
                    [-0.125, 0.0, 0.55],
                    [0.005, 0.09, 0.025],
                    shade_col(stone, 0.6),
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [-0.13, 0.15, 0.2],
                    [-0.13, 0.15, 0.2],
                    0.05,
                    0.05,
                    0x4e5a3eff,
                    Mat::Matte,
                );
            } else {
                let w = 0x5a4430ff;
                prim(
                    &mut p,
                    [-0.2, 0.0, 0.0],
                    [-0.22, 0.03, 1.0],
                    0.045,
                    0.04,
                    w,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [-0.21, -0.28, 0.72],
                    [-0.21, 0.3, 0.74],
                    0.04,
                    0.04,
                    w,
                    Mat::Matte,
                );
            }
        }
        P_TENT => {
            // a hide A-frame along y, its mouth at +y
            let hide = 0x8a7050ff;
            let n = 14;
            for i in 0..n {
                let t = i as f32 / n as f32;
                let zt = t * 1.35;
                for s in [-1.0f32, 1.0] {
                    let x = s * (1.0 - t) * 0.85;
                    prim(
                        &mut p,
                        [x, -0.75, zt],
                        [x, 0.7, zt],
                        0.07,
                        0.07,
                        if i % 4 == 0 {
                            shade_col(hide, 0.85)
                        } else {
                            hide
                        },
                        Mat::Matte,
                    );
                }
            }
            for s in [-1.0f32, 1.0] {
                prim(
                    &mut p,
                    [s * 0.15, -0.8, 1.2],
                    [-s * 0.15, -0.8, 1.6],
                    0.035,
                    0.03,
                    dark,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [s * 0.15, 0.75, 1.2],
                    [-s * 0.15, 0.75, 1.6],
                    0.035,
                    0.03,
                    dark,
                    Mat::Matte,
                );
            }
            // the dark opening
            for i in 0..6 {
                let t = i as f32 / 6.0;
                prim(
                    &mut p,
                    [-(1.0 - t) * 0.45, 0.72, t * 0.7],
                    [(1.0 - t) * 0.45, 0.72, t * 0.7],
                    0.06,
                    0.06,
                    0x18120cff,
                    Mat::Matte,
                );
            }
        }
        k if (P_FIRE..P_FIRE + 4).contains(&k) => {
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                let c = [a.cos() * 0.42, a.sin() * 0.42, 0.06];
                prim(&mut p, c, c, 0.1, 0.1, 0x5e5a54ff, Mat::Matte);
            }
            for a in [0.3f32, 1.9, 3.6] {
                prim(
                    &mut p,
                    [a.cos() * 0.35, a.sin() * 0.35, 0.05],
                    [-a.cos() * 0.1, -a.sin() * 0.1, 0.22],
                    0.06,
                    0.05,
                    0x3a2414ff,
                    Mat::Matte,
                );
            }
            prim(
                &mut p,
                [0.0, 0.0, 0.05],
                [0.0, 0.0, 0.08],
                0.22,
                0.2,
                0xb0380cff,
                Mat::Glow,
            );
            flames(&mut p, [0.0, 0.0, 0.12], 0.45, k - P_FIRE);
        }
        P_ANKH => {
            let gold = 0xd8b050ff;
            bx(
                &mut b,
                [0.0, 0.0, 0.12],
                [0.42, 0.42, 0.12],
                0x6e6a62ff,
                Mat::Matte,
            );
            bx(
                &mut b,
                [0.0, 0.0, 0.3],
                [0.3, 0.3, 0.06],
                0x7e7a72ff,
                Mat::Matte,
            );
            // the ankh faces the viewer: built in the plane through x = y
            let r2 = std::f32::consts::FRAC_1_SQRT_2;
            let q = |h: f32, v: f32| [h * r2, -h * r2, v];
            prim(
                &mut p,
                q(0.0, 0.36),
                q(0.0, 1.45),
                0.07,
                0.06,
                gold,
                Mat::Metal,
            );
            prim(
                &mut p,
                q(-0.38, 1.45),
                q(0.38, 1.45),
                0.06,
                0.06,
                gold,
                Mat::Metal,
            );
            for i in 0..14 {
                let a = i as f32 / 14.0 * std::f32::consts::TAU;
                let a2 = (i + 1) as f32 / 14.0 * std::f32::consts::TAU;
                prim(
                    &mut p,
                    q(a.sin() * 0.2, 1.72 + a.cos() * 0.25),
                    q(a2.sin() * 0.2, 1.72 + a2.cos() * 0.25),
                    0.06,
                    0.06,
                    gold,
                    Mat::Metal,
                );
            }
        }
        k if (P_LAMP..P_LAMP + 4).contains(&k) || k == P_LAMP_OUT => {
            // a stone pillar carrying a shallow iron fire bowl (by day, put
            // out: grey ash and a few dark coals in it)
            let stone = 0x5e5a52ff;
            let iron = 0x2a2624ff;
            bx(
                &mut b,
                [0.0, 0.0, 0.08],
                [0.22, 0.22, 0.08],
                shade_col(stone, 0.85),
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.0, 0.15],
                [0.0, 0.0, 1.2],
                0.12,
                0.1,
                stone,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.0, 1.18],
                [0.0, 0.0, 1.26],
                0.08,
                0.14,
                iron,
                Mat::Metal,
            );
            for i in 0..12 {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                let a2 = (i + 1) as f32 / 12.0 * std::f32::consts::TAU;
                prim(
                    &mut p,
                    [a.cos() * 0.24, a.sin() * 0.24, 1.34],
                    [a2.cos() * 0.24, a2.sin() * 0.24, 1.34],
                    0.045,
                    0.045,
                    iron,
                    Mat::Metal,
                );
                prim(
                    &mut p,
                    [a.cos() * 0.12, a.sin() * 0.12, 1.26],
                    [a.cos() * 0.24, a.sin() * 0.24, 1.34],
                    0.04,
                    0.04,
                    iron,
                    Mat::Metal,
                );
            }
            if k == P_LAMP_OUT {
                prim(
                    &mut p,
                    [0.0, 0.0, 1.3],
                    [0.0, 0.0, 1.34],
                    0.2,
                    0.19,
                    0x5a5652ff,
                    Mat::Matte,
                );
                for i in 0..5 {
                    let a = i as f32 * 1.3;
                    let c = [a.cos() * 0.1, a.sin() * 0.1, 1.35];
                    prim(
                        &mut p,
                        c,
                        [c[0], c[1], c[2] + 0.03],
                        0.045,
                        0.035,
                        0x221c1aff,
                        Mat::Matte,
                    );
                }
            } else {
                prim(
                    &mut p,
                    [0.0, 0.0, 1.31],
                    [0.0, 0.0, 1.33],
                    0.2,
                    0.2,
                    0xb0380cff,
                    Mat::Glow,
                );
                flames(&mut p, [0.0, 0.0, 1.33], 0.38, k - P_LAMP);
            }
        }
        P_BONES => {
            // the remains of someone who fell here: skull, ribs, spine and long bones
            let bone = 0xa89e84ff;
            let old = 0x8a8068ff;
            // spine along y, ribs curving off it
            prim(
                &mut p,
                [0.0, -0.25, 0.04],
                [0.02, 0.2, 0.04],
                0.025,
                0.022,
                old,
                Mat::Bone,
            );
            for i in 0..5 {
                let y = -0.15 + i as f32 * 0.07;
                for s in [-1.0f32, 1.0] {
                    prim(
                        &mut p,
                        [0.0, y, 0.05],
                        [s * 0.1, y + 0.02, 0.09],
                        0.014,
                        0.012,
                        bone,
                        Mat::Bone,
                    );
                    prim(
                        &mut p,
                        [s * 0.1, y + 0.02, 0.09],
                        [s * 0.16, y + 0.05, 0.03],
                        0.012,
                        0.01,
                        bone,
                        Mat::Bone,
                    );
                }
            }
            // skull beyond the neck, turned on its side
            prim(
                &mut p,
                [0.04, 0.3, 0.08],
                [0.04, 0.3, 0.08],
                0.085,
                0.085,
                bone,
                Mat::Bone,
            );
            prim(
                &mut p,
                [0.1, 0.33, 0.05],
                [0.1, 0.33, 0.05],
                0.045,
                0.045,
                old,
                Mat::Bone,
            );
            prim(
                &mut p,
                [0.11, 0.29, 0.1],
                [0.11, 0.29, 0.1],
                0.022,
                0.022,
                0x120c08ff,
                Mat::Matte,
            );
            // a thighbone and an arm flung aside
            prim(
                &mut p,
                [-0.05, -0.28, 0.03],
                [-0.3, -0.45, 0.03],
                0.026,
                0.022,
                bone,
                Mat::Bone,
            );
            prim(
                &mut p,
                [0.08, -0.3, 0.03],
                [0.2, -0.55, 0.03],
                0.024,
                0.02,
                old,
                Mat::Bone,
            );
            prim(
                &mut p,
                [0.15, 0.12, 0.03],
                [0.38, 0.05, 0.03],
                0.018,
                0.015,
                bone,
                Mat::Bone,
            );
        }
        k if k == P_BUSH || k == P_BUSH + 1 => {
            let v = k - P_BUSH;
            let leaf = [0x2e5a22ffu32, 0x3a6a2aff, 0x4a7a32ff];
            for i in 0..14 {
                let a = hsh(i, 40 + v) * std::f32::consts::TAU;
                let r = hsh(i, 42 + v) * 0.35;
                let zc = 0.18 + hsh(i, 44 + v) * 0.35 - r * 0.3;
                let c = [a.cos() * r, a.sin() * r, zc];
                prim(
                    &mut p,
                    c,
                    c,
                    0.14 + hsh(i, 46) * 0.06,
                    0.14,
                    leaf[i % 3],
                    Mat::Hair,
                );
            }
            if v == 1 {
                for i in 0..6 {
                    let a = hsh(i, 48) * std::f32::consts::TAU;
                    let c = [a.cos() * 0.3, a.sin() * 0.3, 0.3 + hsh(i, 49) * 0.2];
                    prim(&mut p, c, c, 0.035, 0.035, 0x6a1a2aff, Mat::Metal);
                }
            }
        }
        k if k == P_BOULDER || k == P_BOULDER + 1 => {
            let v = k - P_BOULDER;
            let rock = [0x6e6a62ffu32, 0x625e56ff, 0x7a766cff];
            for i in 0..(4 + v * 2) {
                let (u, w) = (hsh(i, 30 + v) * 0.6 - 0.3, hsh(i, 32 + v) * 0.6 - 0.3);
                let sz = 0.2 + hsh(i, 34 + v) * 0.2;
                b.push(BoxP {
                    c: [u, w, sz * 0.8],
                    h: [sz, sz * 0.8, sz * 0.8],
                    yaw: hsh(i, 36 + v) * 3.0,
                    color: rock[i % 3],
                    mat: Mat::Matte,
                });
            }
            prim(
                &mut p,
                [0.0, 0.0, 0.5],
                [0.0, 0.0, 0.5],
                0.08,
                0.08,
                0x4e5a3eff,
                Mat::Matte,
            );
        }
        k if k == P_FLOWERS || k == P_FLOWERS + 1 => {
            let v = k - P_FLOWERS;
            let petals = if v == 0 {
                [0xa02030ffu32, 0xc04050ff]
            } else {
                [0xc8b040ff, 0xd8d0c0ff]
            };
            for i in 0..9 {
                let (x, y) = (hsh(i, 20 + v) * 0.9 - 0.45, hsh(i, 22 + v) * 0.9 - 0.45);
                let h = 0.12 + hsh(i, 24 + v) * 0.15;
                prim(
                    &mut p,
                    [x, y, 0.0],
                    [x, y, h],
                    0.012,
                    0.01,
                    0x3a5a22ff,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [x + 0.04, y, 0.0],
                    [x + 0.08, y + 0.03, 0.06],
                    0.03,
                    0.01,
                    0x3a6a26ff,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [x, y, h],
                    [x, y, h],
                    0.04,
                    0.04,
                    petals[i % 2],
                    Mat::Hair,
                );
            }
        }
        P_HOARD => {
            // a mound of coins, a goblet and a few gems
            let gold = [0xd8b050ffu32, 0xc89a40ff, 0xe8c868ff];
            for i in 0..60 {
                let a = hsh(i, 80) * std::f32::consts::TAU;
                let r = hsh(i, 81).sqrt() * 0.7;
                let zc = (0.45 - r * 0.6).max(0.0) + 0.04;
                let c = [a.cos() * r, a.sin() * r, zc];
                prim(&mut p, c, c, 0.07, 0.07, gold[i % 3], Mat::Metal);
            }
            prim(
                &mut p,
                [0.2, -0.25, 0.4],
                [0.2, -0.25, 0.62],
                0.025,
                0.08,
                gold[0],
                Mat::Metal,
            );
            prim(
                &mut p,
                [0.2, -0.25, 0.62],
                [0.2, -0.25, 0.7],
                0.08,
                0.09,
                gold[2],
                Mat::Metal,
            );
            for (i, col) in [0xc01828ffu32, 0x2848c8ff, 0x28a048ff].iter().enumerate() {
                let c = [0.25 - i as f32 * 0.2, 0.2, 0.35 - i as f32 * 0.05];
                prim(&mut p, c, c, 0.05, 0.05, *col, Mat::Metal);
            }
        }
        P_SIGN => {
            // a signpost with a board hanging from an arm, the board facing +x
            prim(
                &mut p,
                [0.0, -0.3, 0.0],
                [0.0, -0.3, 1.5],
                0.05,
                0.045,
                dark,
                Mat::Wood,
            );
            prim(
                &mut p,
                [0.0, -0.3, 1.42],
                [0.0, 0.35, 1.42],
                0.035,
                0.035,
                dark,
                Mat::Wood,
            );
            for y in [-0.15f32, 0.25] {
                prim(
                    &mut p,
                    [0.0, y, 1.4],
                    [0.0, y, 1.25],
                    0.008,
                    0.008,
                    0x2e2e30ff,
                    Mat::Metal,
                );
            }
            bx(
                &mut b,
                [0.0, 0.05, 1.06],
                [0.03, 0.3, 0.19],
                0x7a5630ff,
                Mat::Wood,
            );
            bx(
                &mut b,
                [0.0, 0.05, 1.06],
                [0.035, 0.27, 0.16],
                0x8a6238ff,
                Mat::Wood,
            );
        }
        P_ANVIL => {
            // a stump with an iron anvil and a hammer left on it
            prim(
                &mut p,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.42],
                0.22,
                0.2,
                0x4a3220ff,
                Mat::Matte,
            );
            let iron = 0x4a4e56ff;
            bx(
                &mut b,
                [0.0, 0.0, 0.47],
                [0.11, 0.09, 0.06],
                iron,
                Mat::Metal,
            );
            bx(
                &mut b,
                [0.0, 0.0, 0.6],
                [0.24, 0.12, 0.07],
                iron,
                Mat::Metal,
            );
            prim(
                &mut p,
                [0.24, 0.0, 0.62],
                [0.45, 0.0, 0.64],
                0.07,
                0.01,
                iron,
                Mat::Metal,
            );
            prim(
                &mut p,
                [-0.1, -0.05, 0.69],
                [0.12, 0.1, 0.69],
                0.018,
                0.018,
                0x6a4628ff,
                Mat::Matte,
            );
            bx(
                &mut b,
                [-0.12, -0.06, 0.7],
                [0.03, 0.05, 0.03],
                0x6a6e76ff,
                Mat::Metal,
            );
        }
        k if (P_FORGE..P_FORGE + 4).contains(&k) => {
            // a brick hearth with glowing coals and a hood
            let brick = 0x6a3a2aff;
            bx(
                &mut b,
                [0.0, 0.0, 0.32],
                [0.5, 0.5, 0.32],
                brick,
                Mat::Matte,
            );
            bx(
                &mut b,
                [-0.38, 0.0, 0.9],
                [0.12, 0.5, 0.28],
                shade_col(brick, 0.85),
                Mat::Matte,
            );
            bx(
                &mut b,
                [-0.4, 0.0, 1.45],
                [0.1, 0.2, 0.3],
                shade_col(brick, 0.8),
                Mat::Matte,
            );
            for i in 0..12 {
                let c = [hsh(i, 90) * 0.6 - 0.3, hsh(i, 91) * 0.7 - 0.35, 0.66];
                let hot = (hsh(i + (k - P_FORGE) * 12, 92) * 3.0) as usize;
                let col = [0xffb040ffu32, 0xe05010ff, 0x8a2008ff][hot.min(2)];
                prim(&mut p, c, c, 0.08, 0.08, col, Mat::Glow);
            }
            flames(&mut p, [0.05, 0.0, 0.68], 0.2, k - P_FORGE);
        }
        k if (P_TUFT..P_TUFT + 3).contains(&k) => {
            // a clump of long grass blades leaning every way
            let v = k - P_TUFT;
            let greens = [0x6a8a34ffu32, 0x56782cff, 0x84a040ff, 0x8e9248ff];
            let n = 11 + v * 4;
            for i in 0..n {
                let a = hsh(i, 60 + v) * std::f32::consts::TAU;
                let r = hsh(i, 61 + v) * 0.12;
                let b = [a.cos() * r, a.sin() * r, 0.0];
                let lean = 0.06 + hsh(i, 62 + v) * 0.12;
                let h = 0.24 + hsh(i, 63 + v) * 0.24 + v as f32 * 0.06;
                let tip = [b[0] + a.cos() * lean, b[1] + a.sin() * lean, h];
                prim(&mut p, b, tip, 0.022, 0.006, greens[i % 4], Mat::Leaf);
            }
        }
        P_FERN => {
            for i in 0..7 {
                let a = i as f32 / 7.0 * std::f32::consts::TAU + 0.3;
                let mid = [a.cos() * 0.18, a.sin() * 0.18, 0.2];
                let tip = [a.cos() * 0.38, a.sin() * 0.38, 0.1];
                prim(
                    &mut p,
                    [0.0, 0.0, 0.02],
                    mid,
                    0.035,
                    0.05,
                    0x3a5a22ff,
                    Mat::Leaf,
                );
                prim(&mut p, mid, tip, 0.05, 0.015, 0x44662aff, Mat::Leaf);
            }
        }
        k if k == P_PEBBLES || k == P_PEBBLES + 1 => {
            let v = k - P_PEBBLES;
            let rock = [0x6e6a62ffu32, 0x5a564eff, 0x7e786cff];
            for i in 0..(4 + v * 3) {
                let (x, y) = (hsh(i, 70 + v) * 0.5 - 0.25, hsh(i, 71 + v) * 0.5 - 0.25);
                let r = 0.04 + hsh(i, 72 + v) * 0.05;
                prim(
                    &mut p,
                    [x, y, r * 0.5],
                    [x + r * 0.4, y, r * 0.5],
                    r,
                    r,
                    rock[i % 3],
                    Mat::Matte,
                );
            }
        }
        P_TWIGS => {
            let w = 0x4a3420ff;
            prim(
                &mut p,
                [-0.25, -0.05, 0.02],
                [0.25, 0.1, 0.02],
                0.02,
                0.015,
                w,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.03, 0.02],
                [0.08, 0.2, 0.02],
                0.014,
                0.01,
                w,
                Mat::Matte,
            );
            prim(
                &mut p,
                [-0.1, -0.2, 0.02],
                [0.15, -0.12, 0.02],
                0.016,
                0.012,
                0x3e2c1aff,
                Mat::Matte,
            );
            for i in 0..4 {
                let c = [hsh(i, 75) * 0.5 - 0.25, hsh(i, 76) * 0.5 - 0.25, 0.015];
                prim(
                    &mut p,
                    c,
                    c,
                    0.04,
                    0.04,
                    [0x6a4a22ffu32, 0x7a5a28ff][i % 2],
                    Mat::Matte,
                );
            }
        }
        P_FOUNTAIN => {
            // an octagonal stone basin two tiles across: a raised rim around dark water,
            // a column with a shallow bowl, and water falling back into the pool
            let stone = 0x6e6a62ff;
            let water = 0x1e3a5aff;
            let n = 16;
            for i in 0..n {
                let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
                let r = 1.12;
                let half = r * (std::f32::consts::PI / n as f32).tan() + 0.02;
                b.push(BoxP {
                    c: [a.cos() * r, a.sin() * r, 0.25],
                    h: [0.12, half, 0.25],
                    yaw: a,
                    color: if i % 2 == 0 {
                        stone
                    } else {
                        shade_col(stone, 0.93)
                    },
                    mat: Mat::Matte,
                });
            }
            for i in 0..4 {
                let yaw = i as f32 / 4.0 * std::f32::consts::FRAC_PI_2;
                b.push(BoxP {
                    c: [0.0, 0.0, 0.2],
                    h: [1.05, 0.44, 0.2],
                    yaw,
                    color: water,
                    mat: Mat::Metal,
                });
            }
            prim(
                &mut p,
                [0.0, 0.0, 0.3],
                [0.0, 0.0, 1.05],
                0.14,
                0.1,
                stone,
                Mat::Matte,
            );
            for i in 0..14 {
                let a = i as f32 / 14.0 * std::f32::consts::TAU;
                let a2 = (i + 1) as f32 / 14.0 * std::f32::consts::TAU;
                prim(
                    &mut p,
                    [a.cos() * 0.4, a.sin() * 0.4, 1.12],
                    [a2.cos() * 0.4, a2.sin() * 0.4, 1.12],
                    0.05,
                    0.05,
                    stone,
                    Mat::Matte,
                );
                prim(
                    &mut p,
                    [a.cos() * 0.12, a.sin() * 0.12, 1.02],
                    [a.cos() * 0.4, a.sin() * 0.4, 1.12],
                    0.045,
                    0.045,
                    shade_col(stone, 0.9),
                    Mat::Matte,
                );
            }
            for i in 0..4 {
                let yaw = i as f32 / 4.0 * std::f32::consts::FRAC_PI_2;
                b.push(BoxP {
                    c: [0.0, 0.0, 1.1],
                    h: [0.36, 0.15, 0.015],
                    yaw,
                    color: 0x2a4e72ff,
                    mat: Mat::Metal,
                });
            }
            prim(
                &mut p,
                [0.0, 0.0, 1.1],
                [0.0, 0.0, 1.38],
                0.06,
                0.03,
                stone,
                Mat::Matte,
            );
            for i in 0..10 {
                let a = i as f32 / 10.0 * std::f32::consts::TAU + 0.2;
                prim(
                    &mut p,
                    [a.cos() * 0.44, a.sin() * 0.44, 1.1],
                    [a.cos() * 0.55, a.sin() * 0.55, 0.42],
                    0.02,
                    0.03,
                    0x7aa4c4ff,
                    Mat::Metal,
                );
            }
        }
        _ => {
            // stump
            prim(
                &mut p,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.3],
                0.2,
                0.18,
                0x4a3220ff,
                Mat::Matte,
            );
            prim(
                &mut p,
                [0.0, 0.0, 0.31],
                [0.0, 0.0, 0.32],
                0.17,
                0.17,
                0x9a7a50ff,
                Mat::Matte,
            );
        }
    }
    if kind == P_SKULLS {
        for q in p.iter_mut() {
            q.a = q.a.map(|v| v * 1.7);
            q.b = q.b.map(|v| v * 1.7);
            q.ra *= 1.7;
            q.rb *= 1.7;
        }
    }
    Figure {
        prims: p,
        boxes: b,
        pitch: 0.0,
        roll: 0.0,
        lift: 0.0,
    }
}

/// Bake every prop, facing down-right (mirror for down-left), into one atlas.
pub fn bake_props() -> Atlas {
    let (fw, fh) = (PROP_FW, PROP_FH);
    let rows = N_PROPS.div_ceil(COLS);
    let (w, h) = (fw * COLS, fh * rows);
    let mut rgba = vec![0u8; w * h * 4];
    for k in 0..N_PROPS {
        // light has no outline, nor do the small things in the grass (an ink
        // line round each would speckle the ground)
        NO_INK.with(|f| {
            f.set((P_FX_EXPLO..P_FX_BALL + 4).contains(&k) || (P_TUFT..P_TWIGS + 1).contains(&k))
        });
        render_frame(
            1.0,
            PROP_ANCHOR,
            prop(k),
            (1.0, 0.0),
            &mut rgba,
            w,
            (k % COLS) * fw,
            (k / COLS) * fh,
            fw,
            fh,
        );
    }
    NO_INK.with(|f| f.set(false));
    Atlas { w, h, fw, fh, rgba }
}

/// frames of the great trees' atlas: big enough for a tree three times an oak
pub const GREAT_FW: usize = 256;
pub const GREAT_FH: usize = 256;
pub const GREAT_ANCHOR: (f32, f32) = (128.0, 240.0);

/// how many frames the great trees' atlas has
pub const GREAT_FRAMES: usize = 5;

/// The village's great tree, baked once: frame 0 the old oak, frame 1 the
/// elves' golden tree, then the old oak in spring, in autumn and in winter.
pub fn bake_great_trees() -> Atlas {
    let (fw, fh) = (GREAT_FW, GREAT_FH);
    let (w, h) = (fw * GREAT_FRAMES, fh);
    let mut rgba = vec![0u8; w * h * 4];
    for k in 0..GREAT_FRAMES {
        let mut p: Vec<Prim> = vec![];
        trees::great(&mut p, k);
        let fig = Figure {
            prims: p,
            boxes: vec![],
            pitch: 0.0,
            roll: 0.0,
            lift: 0.0,
        };
        render_frame(
            1.0,
            GREAT_ANCHOR,
            fig,
            (1.0, 0.0),
            &mut rgba,
            w,
            k * fw,
            0,
            fw,
            fh,
        );
    }
    Atlas { w, h, fw, fh, rgba }
}

// ------------------------------------------------------------------ raster

struct Raster {
    w: usize,
    h: usize,
    depth: Vec<f32>,
    nrm: Vec<[f32; 3]>,
    col: Vec<u32>,
    mat: Vec<u8>,
    /// where on a box's face the pixel lies, for wood and stone: distance
    /// along the face's long side and across it (supersampled pixels), and
    /// the box's seed (0 for anything that is not a box face)
    tex: Vec<[f32; 4]>,
}

thread_local! {
    /// the supersampled raster, kept from frame to frame so baking does not
    /// allocate (and fault in) a fresh one for every frame
    static RASTER: std::cell::RefCell<Option<Raster>> = const { std::cell::RefCell::new(None) };
}

impl Raster {
    /// A cleared raster w×h, the kept one if there is one. Only the depth
    /// needs clearing: a pixel's other fields are written whenever its depth
    /// is, and read only where something was drawn.
    fn take(w: usize, h: usize) -> Raster {
        let mut r = RASTER.with(|c| c.borrow_mut().take()).unwrap_or(Raster {
            w: 0,
            h: 0,
            depth: vec![],
            nrm: vec![],
            col: vec![],
            mat: vec![],
            tex: vec![],
        });
        let n = w * h;
        r.w = w;
        r.h = h;
        r.depth.clear();
        r.depth.resize(n, f32::NEG_INFINITY);
        if r.nrm.len() < n {
            r.nrm.resize(n, [0.0; 3]);
            r.col.resize(n, 0);
            r.mat.resize(n, 0);
            r.tex.resize(n, [0.0; 4]);
        }
        r
    }
    /// Hand the raster back to be used again.
    fn give_back(self) {
        RASTER.with(|c| *c.borrow_mut() = Some(self));
    }
    /// c = (pixel x, pixel y, depth in px), r = radius in px; a sphere lit as
    /// part of a mass `vol` (centre in pixels and depth, radius in pixels)
    /// has its normals lean towards the mass's own
    #[allow(clippy::too_many_arguments)]
    fn sphere_in(
        &mut self,
        cx: f32,
        cy: f32,
        cz: f32,
        r: f32,
        color: u32,
        mat: u8,
        vol: Option<(V3, f32)>,
    ) {
        if r < 0.3 {
            return;
        }
        let x0 = ((cx - r).floor().max(0.0)) as usize;
        let x1 = ((cx + r).ceil().min(self.w as f32 - 1.0)).max(0.0) as usize;
        let y0 = ((cy - r).floor().max(0.0)) as usize;
        let y1 = ((cy + r).ceil().min(self.h as f32 - 1.0)).max(0.0) as usize;
        let top = cz + r;
        for y in y0..=y1 {
            let dy = (y as f32 + 0.5 - cy) / r;
            if dy.abs() > 1.0 {
                continue;
            }
            // (only the part of the row the disc is over)
            let half = (1.0 - dy * dy).sqrt() * r + 1.0;
            let a = x0.max((cx - half).max(0.0) as usize);
            let b = x1.min((cx + half).max(0.0) as usize);
            for x in a..=b {
                let i = y * self.w + x;
                // (nor what lies wholly behind)
                if top <= self.depth[i] {
                    continue;
                }
                let dx = (x as f32 + 0.5 - cx) / r;
                let d2 = dx * dx + dy * dy;
                if d2 > 1.0 {
                    continue;
                }
                let dz = (1.0 - d2).sqrt();
                let z = cz + dz * r;
                if z > self.depth[i] {
                    self.depth[i] = z;
                    self.nrm[i] = match vol {
                        Some((c, rv)) => {
                            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                            let m = [(px - c[0]) / rv, -(py - c[1]) / rv, (z - c[2]) / rv];
                            let n = [
                                dx * 0.2 + m[0] * 0.8,
                                -dy * 0.2 + m[1] * 0.8,
                                dz * 0.2 + m[2] * 0.8,
                            ];
                            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-4);
                            [n[0] / l, n[1] / l, n[2] / l]
                        }
                        None => [dx, -dy, dz],
                    };
                    self.col[i] = color;
                    self.mat[i] = mat;
                    self.tex[i] = [0.0; 4];
                }
            }
        }
    }
}

impl Raster {
    /// an oriented box: centre in pixels (+ depth), half-axes in pixels (u, v up, w)
    #[allow(clippy::too_many_arguments)]
    fn boxp(
        &mut self,
        cx: f32,
        cy: f32,
        cz: f32,
        ax: [[f32; 3]; 3],
        color: u32,
        mat: u8,
        seed: f32,
    ) {
        let ext_u: f32 = ax.iter().map(|a| a[0].abs()).sum();
        let ext_v: f32 = ax.iter().map(|a| a[1].abs()).sum();
        let x0 = (cx - ext_u).floor().max(0.0) as usize;
        let x1 = ((cx + ext_u).ceil().min(self.w as f32 - 1.0)).max(0.0) as usize;
        let y0 = (cy - ext_v).floor().max(0.0) as usize;
        let y1 = ((cy + ext_v).ceil().min(self.h as f32 - 1.0)).max(0.0) as usize;
        let l2: Vec<f32> = ax
            .iter()
            .map(|a| (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).max(1e-6))
            .collect();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let du = x as f32 + 0.5 - cx;
                let dv = -(y as f32 + 0.5 - cy);
                let (mut lo, mut hi, mut face, mut sign) =
                    (f32::NEG_INFINITY, f32::INFINITY, 0usize, 1.0f32);
                let mut miss = false;
                for i in 0..3 {
                    let a = (du * ax[i][0] + dv * ax[i][1]) / l2[i];
                    let b = ax[i][2] / l2[i];
                    if b.abs() < 1e-7 {
                        if a.abs() > 1.0 {
                            miss = true;
                            break;
                        }
                        continue;
                    }
                    let (t1, t2) = ((-1.0 - a) / b, (1.0 - a) / b);
                    let (tl, th) = if t1 < t2 { (t1, t2) } else { (t2, t1) };
                    lo = lo.max(tl);
                    if th < hi {
                        hi = th;
                        face = i;
                        sign = if (a + b * th) > 0.0 { 1.0 } else { -1.0 };
                    }
                }
                if miss || lo > hi || !hi.is_finite() {
                    continue;
                }
                let z = cz + hi;
                let i = y * self.w + x;
                if z > self.depth[i] {
                    let a = ax[face];
                    let m = l2[face].sqrt();
                    self.depth[i] = z;
                    self.nrm[i] = [sign * a[0] / m, sign * a[1] / m, sign * a[2] / m];
                    self.col[i] = color;
                    self.mat[i] = mat;
                    if mat >= 8 {
                        // the face's own coordinates: along its two edges, in pixels
                        let at = |k: usize| {
                            let a = (du * ax[k][0] + dv * ax[k][1]) / l2[k];
                            let b = ax[k][2] / l2[k];
                            (a + b * hi).clamp(-1.0, 1.0) * l2[k].sqrt()
                        };
                        let (j, k) = match face {
                            0 => (1, 2),
                            1 => (0, 2),
                            _ => (0, 1),
                        };
                        let (lj, lk) = (l2[j].sqrt(), l2[k].sqrt());
                        // stone lays its courses level; wood runs along the long side
                        let (u, v, across) = if (mat == 9 && face != 2) || lj >= lk {
                            (at(j), at(k), lk)
                        } else {
                            (at(k), at(j), lj)
                        };
                        self.tex[i] = [u, v + across, seed + face as f32 * 0.37, across * 2.0];
                    } else {
                        self.tex[i] = [0.0; 4];
                    }
                }
            }
        }
    }
}

fn shade_px(color: u32, n: [f32; 3], mat: u8) -> [f32; 3] {
    let base = [
        ((color >> 24) & 255) as f32,
        ((color >> 16) & 255) as f32,
        ((color >> 8) & 255) as f32,
    ];
    let l = [-0.52f32, 0.6, 0.61];
    let diff = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
    let hv = {
        let h = [l[0], l[1], l[2] + 1.0];
        let m = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt();
        [h[0] / m, h[1] / m, h[2] / m]
    };
    let spec_dot = (n[0] * hv[0] + n[1] * hv[1] + n[2] * hv[2]).max(0.0);
    let rim = (1.0 - n[2]).powi(2) * 0.1;
    let (k, spec) = match mat {
        1 => (0.28 + 0.6 * diff, spec_dot.powi(18) * 0.95),
        2 => (1.3, 0.0),
        5 => (0.62, 0.0),
        3 => (0.4 + 0.62 * diff, spec_dot.powi(10) * 0.2),
        4 => (0.42 + 0.66 * diff, spec_dot.powi(12) * 0.3),
        6 => (0.22 + 0.95 * diff, 0.0),
        10 => (0.14 + 1.12 * diff, 0.0),
        7 => (0.3 + 0.88 * diff, spec_dot.powi(6) * 0.04),
        _ => (0.4 + 0.72 * diff, spec_dot.powi(8) * 0.06),
    };
    // warm where the key light falls, cool in the shade, and a little
    // light from the sky on whatever faces up
    let w = if mat == 2 { 0.5 } else { diff };
    let sky = if mat == 2 {
        0.0
    } else {
        n[2].max(0.0) * (1.0 - diff) * 0.1
    };
    // leaves shift hue with the light: yellow-green where it falls, blue in
    // the shade, as a painter would
    let warm = (w - 0.45) * if mat == 10 { 0.34 } else { 0.14 };
    [
        base[0] * (k + rim + sky) * (1.0 + warm) + spec * 255.0,
        base[1] * (k + rim + sky) + spec * 250.0,
        base[2] * (k + rim + sky * 1.4) * (1.0 - warm) + spec * 235.0,
    ]
}

const SS: usize = 2;
/// Pagan ran at 320×200 shown on 4:3 screens, so every pixel stood 20% taller
/// than wide. The host stretches the picture the same way; sprites are baked
/// for it: a true orthographic camera at Pagan's steeper angle (ground at
/// 0.6, heights at 0.8), squeezed vertically by this factor.
pub const ASPECT: f32 = 1.2;
const CAM_G: f32 = 0.6;
const CAM_Z: f32 = 0.8;

thread_local! {
    static NO_INK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// the figure stands in water: z = 0 is the surface, it is not grounded,
    /// and nothing below the surface is drawn
    static WATERLINE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// when set, `render_frame` also writes here (a frame's RGBA, fw x fh)
    /// the pixels that are of the shapes marked as in front (their colour's
    /// alpha 0xfe): a carriage's parts nearer the eye than its driver, laid
    /// over the driver after (`bake/carriage.rs`)
    static FRONT_OUT: std::cell::RefCell<Option<Vec<u8>>> = const { std::cell::RefCell::new(None) };
}

/// A posed figure ready to render: its shapes plus whole-body rotations.
/// a box (for furniture), centred at `c`, half sizes `h`, turned `yaw` about z
struct BoxP {
    c: V3,
    h: V3,
    yaw: f32,
    color: u32,
    mat: Mat,
}

struct Figure {
    prims: Vec<Prim>,
    boxes: Vec<BoxP>,
    /// rotation about the side axis (falling backwards), radians
    pitch: f32,
    /// rotation about the forward axis (falling onto the side)
    roll: f32,
    /// height above the ground after grounding (flying), metres
    lift: f32,
}

fn mat_code(m: Mat) -> u8 {
    match m {
        Mat::Matte => 0,
        Mat::Metal => 1,
        Mat::Glow => 2,
        Mat::Hair => 3,
        Mat::Bone => 4,
        Mat::Membrane => 5,
        Mat::Leaf => 6,
        Mat::Cloth => 7,
        Mat::Wood => 8,
        Mat::Stone => 9,
        Mat::Foliage => 10,
        Mat::Detail => 11,
    }
}

fn hash3(a: i32, b: i32, s: u32) -> f32 {
    let mut h = (a as u32).wrapping_mul(0x8da6_b343) ^ (b as u32).wrapping_mul(0xd816_3841) ^ s;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    ((h >> 8) & 0xffff) as f32 / 65535.0
}

/// The light a wood or stone face keeps at one (supersampled) pixel:
/// `tex` is (along, across, seed, width across) from the raster.
fn surface(mat: u8, tex: [f32; 4], x: u32, y: u32) -> f32 {
    let [u, v, seed, wide] = tex;
    let sd = (seed * 97.0) as u32;
    if seed == 0.0 {
        // a rounded shape (a post, a log): faint level streaks
        return 0.92 + hash3(0, (y / 3) as i32, 5 + mat as u32) * 0.14;
    }
    if mat == 8 {
        // planks across a wide face, a dark seam between each
        let plank = 11.0;
        let mut f = 1.0;
        let (row, inrow) = if wide > plank * 1.6 {
            let r = (v / plank).floor();
            (r as i32, v - r * plank)
        } else {
            (0, 99.0)
        };
        if inrow < 1.3 {
            f *= 0.62;
        }
        // each board its own shade, grain lines along it, waving a little
        f *= 0.9 + hash3(row, 0, sd) * 0.16;
        let wave = (u * 0.21 + hash3(row, 1, sd) * 6.0).sin() * 1.3;
        let line = ((v + wave) / 1.7).floor() as i32;
        f *= 0.9 + hash3(line, row, sd ^ 0x55) * 0.17;
        // a knot now and then
        let (ku, kv) = ((u / 7.0).floor() as i32, (v / 5.0).floor() as i32);
        if hash3(ku, kv, sd ^ 0x99) < 0.025 {
            f *= 0.72;
        }
        f
    } else {
        // stone: courses of blocks, every other course shifted by half
        let (ch, bl) = (8.0, 15.0);
        let r = (v / ch).floor();
        let off = if (r as i32) & 1 == 0 { 0.0 } else { bl * 0.5 };
        let c = ((u + off + seed * 3.0) / bl).floor();
        let (dv, du) = (v - r * ch, u + off + seed * 3.0 - c * bl);
        let mut f = 0.84 + hash3(r as i32, c as i32, sd) * 0.24;
        if dv < 1.6 || du < 1.6 {
            f *= 0.6;
        } else if dv > ch - 2.0 {
            // the lower lip of each block in shade
            f *= 0.9;
        }
        f * (0.94 + hash3(x as i32, y as i32, 31) * 0.1)
    }
}

/// Light steps a shade snaps to, relative to the surface's own colour: few
/// enough that a figure reads as hand-pixelled ramps rather than a smooth
/// render, deep in the shadows and bright at the top.
const RAMP: [f32; 7] = [0.22, 0.36, 0.54, 0.76, 1.0, 1.24, 1.46];

fn rgb_of(c: u32) -> [f32; 3] {
    [
        ((c >> 24) & 255) as f32,
        ((c >> 16) & 255) as f32,
        ((c >> 8) & 255) as f32,
    ]
}

fn lum(c: [f32; 3]) -> f32 {
    c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15
}

/// The pixel artist's pass over a baked frame: shading snapped to ramps that
/// shift hue (cool, a little violet in the shadows, warm in the light), stray
/// single pixels taken off the silhouette and pinholes in it filled.
fn pixel_finish(
    alpha: &mut [bool],
    rgb: &mut [[f32; 3]],
    cid: &[u32],
    fmat: &[u8],
    fw: usize,
    fh: usize,
) {
    let at = |a: &[bool], x: i32, y: i32| -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < fw
            && (y as usize) < fh
            && a[y as usize * fw + x as usize]
    };
    // cleanup: a lone pixel with no neighbours goes, a one-pixel hole is filled
    let src = alpha.to_vec();
    for y in 0..fh as i32 {
        for x in 0..fw as i32 {
            let i = y as usize * fw + x as usize;
            let n = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter(|(dx, dy)| at(&src, x + dx, y + dy))
                .count();
            if src[i] && n == 0 {
                alpha[i] = false;
            } else if !src[i] && n == 4 {
                let mut acc = [0.0f32; 3];
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let c = rgb[(y + dy) as usize * fw + (x + dx) as usize];
                    for ch in 0..3 {
                        acc[ch] += c[ch] * 0.25;
                    }
                }
                rgb[i] = acc;
                alpha[i] = true;
            }
        }
    }
    // first each pixel's step on the ramp, measured against its own
    // surface colour
    const NONE: u8 = u8::MAX;
    let mut step = vec![NONE; fw * fh];
    for i in 0..fw * fh {
        // glowing things (fire, magic) keep their light as it is
        if !alpha[i] || fmat[i] == 2 {
            continue;
        }
        let lb = lum(rgb_of(cid[i])).max(8.0);
        let l = lum(rgb[i]);
        if l <= 0.5 {
            continue;
        }
        let f = l / lb;
        // a touch more contrast than the render gives, about the mid-tone,
        // then the nearest step, measured in ratios
        let lf = 0.8f32.ln() + (f / 0.8).ln() * 1.3;
        let mut best = 0;
        for (k, &r) in RAMP.iter().enumerate() {
            if (r.ln() - lf).abs() < (RAMP[best].ln() - lf).abs() {
                best = k;
            }
        }
        step[i] = best as u8;
    }
    // then the clusters cleaned up, as a pixel artist tidies a sprite: a lone
    // pixel whose neighbours on the same surface all sit on one other step
    // joins them, so the shading reads as a few clean shapes, not grain
    let src = step.clone();
    for y in 0..fh {
        for x in 0..fw {
            let i = y * fw + x;
            if src[i] == NONE || fmat[i] == 11 {
                continue;
            }
            let mut same = 0;
            let mut other: Option<u8> = None;
            let mut agree = true;
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx as usize >= fw || ny as usize >= fh {
                    continue;
                }
                let j = ny as usize * fw + nx as usize;
                if src[j] == NONE || cid[j] != cid[i] {
                    continue;
                }
                same += 1;
                match other {
                    None => other = Some(src[j]),
                    Some(o) if o != src[j] => agree = false,
                    _ => {}
                }
            }
            if let (true, Some(o)) = (agree && same >= 3, other) {
                if o != src[i] {
                    step[i] = o;
                }
            }
        }
    }
    // the light falls from above: the top edge of every shape catches it,
    // one step brighter (the rim of a hat, the crown of the hair, the tops
    // of the shoulders, a horse's back), as a pixel artist picks it out
    for y in 1..fh {
        for x in 0..fw {
            let i = y * fw + x;
            if src[i] != NONE
                && !alpha[i - fw]
                && (step[i] as usize) + 1 < RAMP.len()
                && RAMP[step[i] as usize] >= 0.8
            {
                step[i] += 1;
            }
        }
    }
    for i in 0..fw * fh {
        if step[i] == NONE {
            continue;
        }
        let base = rgb_of(cid[i]);
        let q = RAMP[step[i] as usize];
        // hue shift by step: below the surface colour towards blue-violet,
        // above it towards a warm yellow
        let t = ((q - 1.0) * 1.6).clamp(-1.0, 1.0);
        // skin is the exception: its shade goes a warm, ruddy brown, as
        // painters and pixel artists shade flesh (cooled towards violet it
        // looks bloodless, lavender arms on a living man)
        let skin = base[0] > 150.0
            && base[0] > base[1]
            && base[1] > base[2]
            && (40.0..140.0).contains(&(base[0] - base[2]));
        let tint = if t < 0.0 && skin {
            [1.0 - t * 0.04, 1.0 + t * 0.06, 1.0 + t * 0.1]
        } else if t < 0.0 {
            [1.0 + t * 0.1, 1.0 + t * 0.1, 1.0 - t * 0.2]
        } else {
            [1.0 + t * 0.12, 1.0 + t * 0.04, 1.0 - t * 0.2]
        };
        // metal keeps its own glints and leaves their warm and cool light:
        // they are scaled to the step; everything else is the step's own
        // flat colour, so each cluster is one clean tone of its ramp
        let keep = matches!(fmat[i], 1 | 6 | 10);
        let lb = lum(base).max(8.0);
        let k = if keep {
            (q / (lum(rgb[i]) / lb)).min(2.4)
        } else {
            0.0
        };
        for ch in 0..3 {
            rgb[i][ch] = if keep {
                rgb[i][ch] * k * tint[ch]
            } else {
                base[ch] * q * tint[ch]
            };
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_frame(
    s: f32,
    anchor: (f32, f32),
    fig: Figure,
    dir: (f32, f32),
    out: &mut [u8],
    ow: usize,
    ox: usize,
    oy: usize,
    fw: usize,
    fh: usize,
) {
    let m2t = 1.25 / 1.8 * s;
    let prims = fig.prims;
    let boxes = fig.boxes;
    // falling rotations about the feet, then ground the figure
    let (fs, fc) = fig.pitch.sin_cos();
    let (rs, rc) = fig.roll.sin_cos();
    let tf = |v: V3| -> V3 {
        let p = [v[0] * fc + v[2] * fs, v[1], -v[0] * fs + v[2] * fc];
        [p[0], p[1] * rc - p[2] * rs, p[1] * rs + p[2] * rc]
    };
    let mut lowest = f32::INFINITY;
    for pr in prims.iter() {
        for (pt, r) in [(pr.a, pr.ra), (pr.b, pr.rb)] {
            let z = tf(pt)[2] - r;
            lowest = lowest.min(z);
        }
    }
    for bx in boxes.iter() {
        for k in 0..8 {
            let (sx, sy, sz) = (
                if k & 1 == 0 { -1.0 } else { 1.0 },
                if k & 2 == 0 { -1.0 } else { 1.0 },
                if k & 4 == 0 { -1.0 } else { 1.0 },
            );
            let (c, sn) = (bx.yaw.cos(), bx.yaw.sin());
            let p = [
                bx.c[0] + sx * bx.h[0] * c - sy * bx.h[1] * sn,
                bx.c[1] + sx * bx.h[0] * sn + sy * bx.h[1] * c,
                bx.c[2] + sz * bx.h[2],
            ];
            lowest = lowest.min(tf(p)[2]);
        }
    }
    if !lowest.is_finite() {
        lowest = 0.0;
    }
    let water = WATERLINE.with(|c| c.get());
    let ground = if water { fig.lift } else { -lowest + fig.lift };
    let th = dir.1.atan2(dir.0);
    let r2 = std::f32::consts::FRAC_1_SQRT_2;
    let kk = K * SS as f32;
    // rows per output pixel: the vertical supersampling also squeezes by ASPECT
    let ssv = SS as f32 * ASPECT;
    let (aw, ah) = (fw * SS, (fh as f32 * ssv).ceil() as usize + 1);
    let (ax, ay) = (anchor.0 * SS as f32, anchor.1 * ssv);
    // local metres -> view space (u right, v up, w towards the camera), in tile units
    let view = |p: V3, with_ground: bool| -> V3 {
        let x = p[0] * m2t;
        let y = p[1] * m2t;
        let wx = x * th.cos() - y * th.sin();
        let wy = x * th.sin() + y * th.cos();
        let wz = (p[2] + if with_ground { ground } else { 0.0 }) * m2t;
        [
            (wx - wy) * r2,
            -CAM_G * (wx + wy) * r2 + CAM_Z * wz,
            CAM_Z * (wx + wy) * r2 + CAM_G * wz,
        ]
    };
    let mut ras = Raster::take(aw, ah);
    for pr in prims.iter() {
        let a = tf(pr.a);
        let b = tf(pr.b);
        let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
        let step = (pr.ra.min(pr.rb).max(0.012)) * 0.32;
        let n = ((len / step).ceil() as usize).clamp(1, 200);
        let mat = mat_code(pr.mat);
        // the mass it belongs to, in pixels
        let vol = pr.vol.map(|(c, r)| {
            let q = tf(c);
            let (x, y, z) = (q[0] * m2t, q[1] * m2t, (q[2] + ground) * m2t);
            let wx = x * th.cos() - y * th.sin();
            let wy = x * th.sin() + y * th.cos();
            let (u, v, w) = (
                (wx - wy) * r2,
                -CAM_G * (wx + wy) * r2 + CAM_Z * z,
                CAM_Z * (wx + wy) * r2 + CAM_G * z,
            );
            ([ax + u * kk, ay - v * kk, w * kk], r * m2t * kk)
        });
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let pl = [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t + ground,
            ];
            let mut rr = (pr.ra + (pr.rb - pr.ra) * t) * m2t;
            if water {
                // under the surface nothing shows; at it, the shape is cut flat
                let zl = pl[2] - ground;
                if zl < 0.0 {
                    continue;
                }
                rr = rr.min(zl * m2t);
            }
            // local -> tile space (y = right-hand side), then the iso camera
            let x = pl[0] * m2t;
            let y = pl[1] * m2t;
            let wx = x * th.cos() - y * th.sin();
            let wy = x * th.sin() + y * th.cos();
            let wz = pl[2] * m2t;
            let u = (wx - wy) * r2;
            let v = -CAM_G * (wx + wy) * r2 + CAM_Z * wz;
            let w = CAM_Z * (wx + wy) * r2 + CAM_G * wz;
            ras.sphere_in(
                ax + u * kk,
                ay - v * kk,
                w * kk,
                rr * kk,
                pr.color,
                mat,
                vol,
            );
        }
    }
    for (bi, bx) in boxes.iter().enumerate() {
        let c = view(tf(bx.c), true);
        let (cy, sy) = (bx.yaw.cos(), bx.yaw.sin());
        let axes = [
            view(tf([cy * bx.h[0], sy * bx.h[0], 0.0]), false),
            view(tf([-sy * bx.h[1], cy * bx.h[1], 0.0]), false),
            view(tf([0.0, 0.0, bx.h[2]]), false),
        ];
        let px = |v: V3| [v[0] * kk, v[1] * kk, v[2] * kk];
        ras.boxp(
            ax + c[0] * kk,
            ay - c[1] * kk,
            c[2] * kk,
            [px(axes[0]), px(axes[1]), px(axes[2])],
            bx.color,
            mat_code(bx.mat),
            1.0 + bi as f32 * 1.618,
        );
    }
    // shade at 2x, reduce to 1x with a hard alpha edge
    let mut alpha = vec![false; fw * fh];
    let mut depth = vec![f32::NEG_INFINITY; fw * fh];
    let mut rgb = vec![[0.0f32; 3]; fw * fh];
    let mut cid = vec![0u32; fw * fh];
    let mut leafy = vec![false; fw * fh];
    let mut fmat = vec![0u8; fw * fh];
    for y in 0..fh {
        for x in 0..fw {
            let mut acc = [0.0f32; 3];
            let mut cnt = 0;
            let mut dz = f32::NEG_INFINITY;
            let mut detail: Option<([f32; 3], u32)> = None;
            let (r0, r1) = (
                (y as f32 * ssv) as usize,
                (((y + 1) as f32 * ssv) as usize).min(ah),
            );
            let total = (r1 - r0) * SS;
            for ry in r0..r1 {
                for sx in 0..SS {
                    let i = ry * aw + x * SS + sx;
                    if ras.depth[i] > f32::NEG_INFINITY {
                        let mut c = shade_px(ras.col[i], ras.nrm[i], ras.mat[i]);
                        if ras.mat[i] == 6 {
                            // leaves: clumps two pixels across, some catching light, some deep
                            let (lx, ly) = ((x / 2) as u32, (ry / 5) as u32);
                            let hsh2 = |a: u32, b: u32, s: u32| {
                                let mut h =
                                    a.wrapping_mul(0x8da6_b343) ^ b.wrapping_mul(0xd816_3841) ^ s;
                                h ^= h >> 13;
                                h = h.wrapping_mul(0x5bd1_e995);
                                ((h >> 8) & 0xffff) as f32 / 65535.0
                            };
                            let f = 0.62
                                + hsh2(lx, ly, 7) * 0.5
                                + hsh2(x as u32, ry as u32 / 2, 9) * 0.16;
                            c = [c[0] * f, c[1] * f, c[2] * f];
                        } else if ras.mat[i] == 10 {
                            // leaves in little clusters: glints where the mass is
                            // lit, deep gaps where it is in shade
                            let (lx, ly) = ((x / 2) as u32, (ry / 4) as u32);
                            let mut h = lx.wrapping_mul(0x8da6_b343)
                                ^ ly.wrapping_mul(0xd816_3841)
                                ^ 0x5eed;
                            h ^= h >> 13;
                            h = h.wrapping_mul(0x5bd1_e995);
                            let r = ((h >> 8) & 0xffff) as f32 / 65535.0;
                            let n = ras.nrm[i];
                            let lit = (-0.52 * n[0] + 0.6 * n[1] + 0.61 * n[2]).max(0.0);
                            let f = if lit > 0.62 && r > 0.78 {
                                1.28
                            } else if lit < 0.3 && r < 0.3 {
                                0.58
                            } else {
                                0.86 + r * 0.24
                            };
                            c = [c[0] * f, c[1] * f, c[2] * f];
                        } else if ras.mat[i] == 7 {
                            // folds: short vertical streaks of light and shade
                            let mut h = (x as u32).wrapping_mul(0x8da6_b343)
                                ^ ((ry / 7) as u32).wrapping_mul(0xd816_3841)
                                ^ 77;
                            h ^= h >> 13;
                            h = h.wrapping_mul(0x5bd1_e995);
                            let f = 0.9 + ((h >> 8) & 0xffff) as f32 / 65535.0 * 0.2;
                            c = [c[0] * f, c[1] * f, c[2] * f];
                        } else if ras.mat[i] == 8 || ras.mat[i] == 9 {
                            let f = surface(ras.mat[i], ras.tex[i], x as u32, ry as u32);
                            c = [c[0] * f, c[1] * f, c[2] * f];
                        }
                        if ras.mat[i] == 11 {
                            detail = Some((c, ras.col[i]));
                        }
                        acc = [acc[0] + c[0], acc[1] + c[1], acc[2] + c[2]];
                        cnt += 1;
                        if ras.depth[i] > dz {
                            dz = ras.depth[i];
                            cid[y * fw + x] = ras.col[i];
                            leafy[y * fw + x] = ras.mat[i] == 10;
                            fmat[y * fw + x] = ras.mat[i];
                        }
                    }
                }
            }
            if cnt * 2 >= total {
                let i = y * fw + x;
                alpha[i] = true;
                depth[i] = dz / SS as f32;
                rgb[i] = [
                    acc[0] / cnt as f32,
                    acc[1] / cnt as f32,
                    acc[2] / cnt as f32,
                ];
                if let Some((c, col)) = detail {
                    rgb[i] = c;
                    cid[i] = col;
                    fmat[i] = 11;
                }
            }
        }
    }
    ras.give_back();
    // the shapes marked as in front, and their marks taken off again (so
    // they shade and outline as the rest)
    let mut front_px = FRONT_OUT.with(|f| f.borrow_mut().take());
    let front: Vec<bool> = if front_px.is_some() {
        cid.iter().map(|&c| c & 0xff == 0xfe).collect()
    } else {
        vec![]
    };
    if front_px.is_some() {
        for c in cid.iter_mut() {
            *c |= 0xff;
        }
    }
    let inked = !NO_INK.with(|f| f.get());
    if inked {
        pixel_finish(&mut alpha, &mut rgb, &cid, &fmat, fw, fh);
    }
    // inner contour where a nearer part overlaps a farther one, then the ink outline
    // (light itself — fire, magic — has no outline)
    let ink = [20u8, 12, 8, 255];
    let thr = 2.2 * s.max(1.0);
    for y in 0..fh {
        for x in 0..fw {
            let i = y * fw + x;
            let o = ((oy + y) * ow + ox + x) * 4;
            if alpha[i] {
                // the top edge of a shape catches the light: one brighter pixel
                let mut k = if inked && (y == 0 || !alpha[i - fw]) {
                    1.16
                } else {
                    1.0
                };
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < fw && (ny as usize) < fh {
                        let j = ny as usize * fw + nx as usize;
                        let gap = depth[j] - depth[i];
                        let near = if leafy[i] && leafy[j] { thr * 3.0 } else { thr };
                        if inked
                            && alpha[j]
                            && ((gap > near && cid[j] != cid[i]) || gap > thr * 4.0)
                        {
                            k = 0.5;
                        }
                    }
                }
                let c = rgb[i];
                out[o] = (c[0] * k).clamp(0.0, 255.0) as u8;
                out[o + 1] = (c[1] * k).clamp(0.0, 255.0) as u8;
                out[o + 2] = (c[2] * k).clamp(0.0, 255.0) as u8;
                out[o + 3] = 255;
                if let Some(fp) = front_px.as_mut().filter(|_| front[i]) {
                    fp[i * 4..i * 4 + 4].copy_from_slice(&out[o..o + 4]);
                }
            } else {
                // the outline takes a deep shade of what it borders, so a
                // figure is drawn in its own colours rather than boxed in black
                let mut edge: Option<[f32; 3]> = None;
                // does the shape lie below or right of this pixel: then the
                // outline is on its lit (upper-left) side
                let mut lit_side = false;
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0
                        && ny >= 0
                        && (nx as usize) < fw
                        && (ny as usize) < fh
                        && alpha[ny as usize * fw + nx as usize]
                    {
                        let c = rgb[ny as usize * fw + nx as usize];
                        if dx > 0 || dy > 0 {
                            lit_side = true;
                        }
                        edge = Some(match edge {
                            // the darker neighbour wins
                            Some(e) if e[0] + e[1] + e[2] < c[0] + c[1] + c[2] => e,
                            _ => c,
                        });
                    }
                }
                if let (Some(c), true) = (edge, inked) {
                    // selective outline, as a pixel artist draws it: a deep
                    // shade of the colour it borders where the light falls,
                    // near-black ink on the shadow side
                    let (ki, kc) = if lit_side { (0.32, 0.5) } else { (0.78, 0.14) };
                    for ch in 0..3 {
                        out[o + ch] = (ink[ch] as f32 * ki + c[ch] * kc).min(255.0) as u8;
                    }
                    out[o + 3] = 255;
                }
            }
        }
    }
    if let Some(fp) = front_px {
        FRONT_OUT.with(|f| *f.borrow_mut() = Some(fp));
    }
}

/// Cut a finished atlas down to what its frames actually hold: the box
/// round every drawn pixel of every frame (a frame is sized for the widest
/// swing and the longest fall, and most of it is empty air). Returns the
/// trimmed atlas and how far its frames' corner moved in (x, y), to take
/// off the anchor. The host keeps every atlas as a canvas, so this is
/// memory saved for as long as the figure is on screen.
/// One frame's place in a packed atlas (`pack`): where it lies (`sx`,
/// `sy`), its size, and where its top-left corner sat in the full frame
/// (`ox`, `oy`). An empty frame has no size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub sx: u16,
    pub sy: u16,
    pub w: u16,
    pub h: u16,
    pub ox: u16,
    pub oy: u16,
}

/// how wide a packed atlas is, at least
const PACK_W: usize = 1024;

/// A finished atlas packed for the host: each frame cut down to the pixels
/// it holds and set down in rows, a transparent pixel apart so no frame
/// bleeds into the next. A figure's frames are mostly empty space round
/// the widest pose (a fall, a raised arm), so this keeps a fraction of the
/// grid's memory. Returns the atlas and where each frame went.
pub fn pack(a: Atlas) -> (Atlas, Vec<Cell>) {
    let (cols, rows) = (a.w / a.fw, a.h / a.fh);
    let width = PACK_W.max(a.fw + 1);
    let mut cells = vec![Cell::default(); cols * rows];
    let mut boxes = vec![None; cols * rows];
    // each frame's own box
    let mut found = vec![];
    for k in 0..cols * rows {
        let (fx, fy) = ((k % cols) * a.fw, (k / cols) * a.fh);
        let (mut x0, mut y0, mut x1, mut y1) = (a.fw, a.fh, 0, 0);
        for yy in 0..a.fh {
            let row = (fy + yy) * a.w + fx;
            for xx in 0..a.fw {
                if a.rgba[(row + xx) * 4 + 3] != 0 {
                    x0 = x0.min(xx);
                    x1 = x1.max(xx);
                    y0 = y0.min(yy);
                    y1 = y1.max(yy);
                }
            }
        }
        if x0 <= x1 {
            found.push((k, x0, y0, x1 - x0 + 1, y1 - y0 + 1));
        }
    }
    // the tallest first, so each row holds frames of about one height
    found.sort_by_key(|&(k, _, _, _, h)| (std::cmp::Reverse(h), k));
    let (mut x, mut y, mut row_h) = (0usize, 0usize, 0usize);
    for (k, x0, y0, w, h) in found {
        let (fx, fy) = ((k % cols) * a.fw, (k / cols) * a.fh);
        if x + w > width {
            x = 0;
            y += row_h + 1;
            row_h = 0;
        }
        cells[k] = Cell {
            sx: x as u16,
            sy: y as u16,
            w: w as u16,
            h: h as u16,
            ox: x0 as u16,
            oy: y0 as u16,
        };
        boxes[k] = Some((fx + x0, fy + y0));
        x += w + 1;
        row_h = row_h.max(h);
    }
    let height = (y + row_h).max(1);
    let mut rgba = vec![0u8; width * height * 4];
    for (k, c) in cells.iter().enumerate() {
        let Some((sx0, sy0)) = boxes[k] else {
            continue;
        };
        let (w, h) = (c.w as usize, c.h as usize);
        for yy in 0..h {
            let src = ((sy0 + yy) * a.w + sx0) * 4;
            let dst = ((c.sy as usize + yy) * width + c.sx as usize) * 4;
            rgba[dst..dst + w * 4].copy_from_slice(&a.rgba[src..src + w * 4]);
        }
    }
    let fw = cells.iter().map(|c| c.w as usize).max().unwrap_or(1);
    let fh = cells.iter().map(|c| c.h as usize).max().unwrap_or(1);
    (
        Atlas {
            w: width,
            h: height,
            fw,
            fh,
            rgba,
        },
        cells,
    )
}

pub fn trim(a: Atlas) -> (Atlas, usize, usize) {
    let (cols, rows) = (a.w / a.fw, a.h / a.fh);
    let (mut x0, mut y0, mut x1, mut y1) = (a.fw, a.fh, 0, 0);
    for fy in 0..rows {
        for fx in 0..cols {
            for y in 0..a.fh {
                let row = (fy * a.fh + y) * a.w + fx * a.fw;
                for x in 0..a.fw {
                    if a.rgba[(row + x) * 4 + 3] != 0 {
                        x0 = x0.min(x);
                        x1 = x1.max(x);
                        y0 = y0.min(y);
                        y1 = y1.max(y);
                    }
                }
            }
        }
    }
    if x0 > x1 || y0 > y1 {
        return (a, 0, 0);
    }
    let (fw, fh) = (x1 - x0 + 1, y1 - y0 + 1);
    let (w, h) = (fw * cols, fh * rows);
    let mut rgba = vec![0u8; w * h * 4];
    for fy in 0..rows {
        for fx in 0..cols {
            for y in 0..fh {
                let src = ((fy * a.fh + y0 + y) * a.w + fx * a.fw + x0) * 4;
                let dst = ((fy * fh + y) * w + fx * fw) * 4;
                rgba[dst..dst + fw * 4].copy_from_slice(&a.rgba[src..src + fw * 4]);
            }
        }
    }
    (Atlas { w, h, fw, fh, rgba }, x0, y0)
}

/// An empty atlas sized for `look`.
pub fn new_atlas(look: &Look) -> Atlas {
    let (fw, fh) = look.frame_size();
    let rows = total_frames(look).div_ceil(COLS);
    let (w, h) = (fw * COLS, fh * rows);
    Atlas {
        w,
        h,
        fw,
        fh,
        rgba: vec![0u8; w * h * 4],
    }
}

/// Render one frame (0..total_frames) of `look` into its atlas.
pub fn bake_frame(look: &Look, atlas: &mut Atlas, idx: usize) {
    let fpd = frames_per_dir(look);
    let r = idx / fpd;
    let mut f = idx % fpd;
    let mut anim = (Idle, 0usize, 1usize);
    for &(a, n) in anims(look).iter() {
        if f < n {
            anim = (a, f, n);
            break;
        }
        f -= n;
    }
    let fig = figure_for(look, anim.0, anim.1, anim.2);
    let (fw, fh, w) = (atlas.fw, atlas.fh, atlas.w);
    WATERLINE.with(|c| c.set(matches!(look.body_type, Body::Cthulhu | Body::Serpent)));
    render_frame(
        look.s(),
        look.anchor(),
        fig,
        RENDER_DIRS[r],
        &mut atlas.rgba,
        w,
        (idx % COLS) * fw,
        (idx / COLS) * fh,
        fw,
        fh,
    );
    WATERLINE.with(|c| c.set(false));
}

/// Bake every animation frame in the 5 rendered directions into one atlas.
pub fn bake(look: &Look) -> Atlas {
    let mut a = new_atlas(look);
    for idx in 0..total_frames(look) {
        bake_frame(look, &mut a, idx);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    /// horses and riders: every frame drawn, and nothing cut off at the frame's edges
    #[test]
    fn horses_fit_their_frames() {
        let mut horse = Look::creature(Body::Horse, 0x6a4028ff, 100);
        horse.mane = 0x1a1410ff;
        horse.tack = 2;
        let mut rider = Look::human(0xe0b090ff, 0x2e3f9aff, 0x3a3040ff);
        rider.role = 0;
        rider.robe = true;
        rider.hat = 0x2e3f9aff;
        rider.weapon = Weapon::Halberd;
        rider.shield = 0x9a7a40ff;
        rider.mount = 0x8a8680ff;
        rider.mane = 0xc8c4bcff;
        for l in [&horse, &rider] {
            let a = bake(l);
            for idx in 0..total_frames(l) {
                let (ox, oy) = ((idx % COLS) * a.fw, (idx / COLS) * a.fh);
                let at = |x: usize, y: usize| a.rgba[((oy + y) * a.w + ox + x) * 4 + 3] > 0;
                let mut n = 0;
                for y in 0..a.fh {
                    for x in 0..a.fw {
                        if at(x, y) {
                            n += 1;
                            let edge = x == 0 || y == 0 || x == a.fw - 1 || y == a.fh - 1;
                            assert!(
                                !edge,
                                "{:?} frame {idx} touches the edge at {x},{y}",
                                l.body_type
                            );
                        }
                    }
                }
                assert!(n > 400, "{:?} frame {idx} nearly empty ({n})", l.body_type);
            }
        }
        assert_eq!(anims(&rider), RIDER_ANIMS);
        assert_eq!(slot(&rider, Block), slot(&rider, Stance));
    }
    /// a packed atlas holds every frame as it was baked, pixel for pixel, in
    /// a fraction of the grid's room, and no two frames touch
    #[test]
    fn packing_keeps_every_frame_whole() {
        let l = crate::render::elephant_look(0);
        let a = bake(&l);
        let grid = Atlas {
            w: a.w,
            h: a.h,
            fw: a.fw,
            fh: a.fh,
            rgba: a.rgba.clone(),
        };
        let (p, cells) = pack(a);
        assert!(
            p.rgba.len() * 2 < grid.rgba.len(),
            "{} vs {}",
            p.rgba.len(),
            grid.rgba.len()
        );
        assert_eq!(cells.len(), (grid.w / grid.fw) * (grid.h / grid.fh));
        let px = |at: &Atlas, x: usize, y: usize| {
            let i = (y * at.w + x) * 4;
            [at.rgba[i], at.rgba[i + 1], at.rgba[i + 2], at.rgba[i + 3]]
        };
        for (k, c) in cells.iter().enumerate() {
            let (gx, gy) = ((k % COLS) * grid.fw, (k / COLS) * grid.fh);
            for y in 0..grid.fh {
                for x in 0..grid.fw {
                    let g = px(&grid, gx + x, gy + y);
                    let inside = c.w > 0
                        && x >= c.ox as usize
                        && y >= c.oy as usize
                        && x < (c.ox + c.w) as usize
                        && y < (c.oy + c.h) as usize;
                    if !inside {
                        assert_eq!(g[3], 0, "frame {k} lost a pixel at {x},{y}");
                        continue;
                    }
                    let q = px(
                        &p,
                        c.sx as usize + x - c.ox as usize,
                        c.sy as usize + y - c.oy as usize,
                    );
                    assert_eq!(g, q, "frame {k} changed at {x},{y}");
                }
            }
        }
        // a pixel's gap between any two
        for (i, a) in cells.iter().enumerate().filter(|c| c.1.w > 0) {
            for b in cells[i + 1..].iter().filter(|c| c.w > 0) {
                let apart = a.sx + a.w < b.sx + 1
                    || b.sx + b.w < a.sx + 1
                    || a.sy + a.h < b.sy + 1
                    || b.sy + b.h < a.sy + 1;
                assert!(apart, "{a:?} and {b:?} touch");
            }
        }
    }
    /// the monkeys, macaques and langurs, the panda and the elephants: every
    /// frame drawn, nothing cut off
    #[test]
    fn monkeys_and_pandas_fit_their_frames() {
        let mut looks: Vec<Look> = (0..4)
            .map(|seed| crate::render::street_look("monkey", seed).unwrap())
            .collect();
        looks.push(crate::render::panda_look());
        // the elephants: a bull, a cow and a calf
        for kind in 0..3 {
            looks.push(crate::render::elephant_look(kind));
        }
        // a tusker in the Raja's war-cloth, and a rider up on its neck
        let mut dressed = crate::render::elephant_look(0);
        dressed.tack = 2;
        looks.push(dressed);
        let mut rider = Look::human(0xd09a74ff, 0x7a2a2aff, 0x3a3028ff);
        rider.role = 0;
        rider.turban = 0xd8c8a0ff;
        rider.weapon = Weapon::Halberd;
        rider.shield = 0x9a7a40ff;
        rider.mount = crate::render::elephant_look(0).skin;
        rider.on_elephant = true;
        assert_eq!(anims(&rider), RIDER_ANIMS);
        // the Bonemarch's: one that is kept, a calf, and one ridden
        let mut kept = crate::render::mammoth_look(false);
        kept.tack = 2;
        let mut up = rider.clone();
        (up.mount, up.mane) = (kept.skin, kept.mane);
        let mut first = up.clone();
        first.tack = 3;
        looks.extend([rider, kept, crate::render::mammoth_look(true), up, first]);
        for (seed, l) in looks.iter().enumerate() {
            let l = l.clone();
            let a = bake(&l);
            for idx in 0..total_frames(&l) {
                let (ox, oy) = ((idx % COLS) * a.fw, (idx / COLS) * a.fh);
                let mut n = 0;
                for y in 0..a.fh {
                    for x in 0..a.fw {
                        if a.rgba[((oy + y) * a.w + ox + x) * 4 + 3] > 0 {
                            n += 1;
                            let edge = x == 0 || y == 0 || x == a.fw - 1 || y == a.fh - 1;
                            assert!(
                                !edge,
                                "monkey {seed} frame {idx} touches the edge at {x},{y}"
                            );
                        }
                    }
                }
                assert!(n > 60, "monkey {seed} frame {idx} nearly empty ({n})");
            }
        }
    }
    #[test]
    fn bakes_every_frame() {
        let mut l = Look::human(0xe0b090ff, 0x7a5230ff, 0x3a3040ff);
        l.weapon = Weapon::Sword;
        l.shield = 0x9a7a40ff;
        l.hair = 0x3b2414ff;
        let t = std::time::Instant::now();
        let a = bake(&l);
        let ms = t.elapsed().as_millis();
        assert_eq!(a.w, FW * COLS);
        // every frame has a figure in it
        for idx in 0..total_frames(&l) {
            let (ox, oy) = ((idx % COLS) * a.fw, (idx / COLS) * a.fh);
            let mut n = 0;
            for y in 0..a.fh {
                for x in 0..a.fw {
                    if a.rgba[((oy + y) * a.w + ox + x) * 4 + 3] > 0 {
                        n += 1;
                    }
                }
            }
            assert!(n > 150, "frame {idx} nearly empty ({n})");
        }
        eprintln!("bake took {ms} ms");
        assert_eq!(slot(&l, Die).0 + slot(&l, Die).1, frames_per_dir(&l));
        assert_eq!(slot(&l, Talk), slot(&l, Idle));
        let props = bake_props();
        for k in 0..N_PROPS {
            let (ox, oy) = ((k % COLS) * props.fw, (k / COLS) * props.fh);
            let mut n = 0;
            for y in 0..props.fh {
                for x in 0..props.fw {
                    if props.rgba[((oy + y) * props.w + ox + x) * 4 + 3] > 0 {
                        n += 1;
                    }
                }
            }
            // ground clutter is meant to be small
            let min = if (P_TUFT..P_TWIGS + 1).contains(&k) {
                20
            } else {
                60
            };
            assert!(n > min, "prop {k} nearly empty ({n})");
        }
    }
}
