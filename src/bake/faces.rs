//! Portraits of those who set the player tales: small busts painted in code,
//! a pixel at a time, as a pixel artist would lay them. Each is shown beside
//! the red replies when the player speaks with its teller.
//!
//! Every material gets a five-step ramp, its shadows shifted cool and its
//! lights warm; the light comes from the upper left, as on every figure in
//! the world; steps are broken with a fine ordered dither, and the figure is
//! drawn round with the same dark line as the baked sprites. Then the bust is
//! set in a small bronze frame.

pub const FACE_W: usize = 40;
pub const FACE_H: usize = 48;

/// The portraits, in sheet order: which teller each belongs to is decided by
/// the game (`game/quests.rs`).
pub const FACES: &[&str] = &[
    "loremaster",
    "castellan",
    "rao",
    "starwright",
    "priestess",
    "thane",
    "outfitter",
    "guard",
    "minstrel",
];

pub fn face_index(name: &str) -> Option<usize> {
    FACES.iter().position(|f| *f == name)
}

// ------------------------------------------------------------------ colour

type Rgb = [f32; 3];

fn rgb(c: u32) -> Rgb {
    [
        (c >> 24 & 255) as f32 / 255.0,
        (c >> 16 & 255) as f32 / 255.0,
        (c >> 8 & 255) as f32 / 255.0,
    ]
}
fn pack(c: Rgb) -> u32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    b(c[0]) << 24 | b(c[1]) << 16 | b(c[2]) << 8 | 0xff
}
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Five steps from deepest shadow to highlight: shadows sink towards a cool
/// violet, lights rise towards a warm cream.
type Ramp = [u32; 5];
fn ramp(base: u32) -> Ramp {
    let b = rgb(base);
    let cool = [0.09, 0.06, 0.13];
    let warm = [1.0, 0.94, 0.78];
    [
        pack(mix(b, cool, 0.66)),
        pack(mix(b, cool, 0.36)),
        base | 0xff,
        pack(mix(b, warm, 0.24)),
        pack(mix(b, warm, 0.5)),
    ]
}

const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];
fn bayer(x: i32, y: i32) -> f32 {
    (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0
}
/// A lightness 0..1 to a step of the ramp, dithered where it falls between.
fn tone(r: &Ramp, l: f32, x: i32, y: i32) -> u32 {
    let t = l.clamp(0.0, 1.0) * 4.0 + (bayer(x, y) - 0.5) * 0.38;
    r[t.round().clamp(0.0, 4.0) as usize]
}
fn hash(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ s;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h
}

/// the light, from the upper left and towards the viewer
const LIGHT: [f32; 3] = [-0.56, -0.58, 0.59];
fn lambert(n: [f32; 3]) -> f32 {
    (n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2]).max(0.0)
}

// ------------------------------------------------------------------ canvas

#[derive(Clone, Copy, PartialEq, Debug)]
enum L {
    Bg,
    Body,
    Skin,
    Hair,
    Hat,
    Feature,
}

struct Pic {
    c: Vec<u32>,
    l: Vec<L>,
}
impl Pic {
    fn new() -> Pic {
        Pic {
            c: vec![0; FACE_W * FACE_H],
            l: vec![L::Bg; FACE_W * FACE_H],
        }
    }
    fn inside(x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < FACE_W && (y as usize) < FACE_H
    }
    fn set(&mut self, x: i32, y: i32, col: u32, l: L) {
        if Pic::inside(x, y) {
            let i = y as usize * FACE_W + x as usize;
            self.c[i] = col;
            self.l[i] = l;
        }
    }
    fn layer(&self, x: i32, y: i32) -> L {
        if Pic::inside(x, y) {
            self.l[y as usize * FACE_W + x as usize]
        } else {
            L::Bg
        }
    }
    /// every pixel, as (x, y)
    fn each() -> impl Iterator<Item = (i32, i32)> {
        (0..FACE_H as i32).flat_map(|y| (0..FACE_W as i32).map(move |x| (x, y)))
    }
}

// ------------------------------------------------------------------ the sitters

#[derive(Clone, Copy, PartialEq)]
enum Hair {
    None,
    /// bald on top, the sides left
    Fringe,
    Short,
    Long,
    /// flat and glossy, a peak on the brow
    Slick,
    /// parted in the middle and drawn back
    Parted,
    /// long and loose, curling to the shoulders
    Curls,
}
#[derive(Clone, Copy, PartialEq)]
enum Beard {
    None,
    Stubble,
    /// a moustache, its ends turned up
    Curled,
    Short,
    Long,
    /// broad, in two braids bound with rings
    Braids,
}
#[derive(Clone, Copy, PartialEq)]
enum Hat {
    None,
    Hood,
    /// a turban with a jewel and a plume
    Turban,
    /// a desert headcloth held by a dark cord
    Cloth,
    /// a round iron cap with a nose guard, over a mail hood
    Helm,
    /// a dwarven helm with a broad rim, no guard
    DwarfHelm,
    /// the end of a sari drawn over the back of the head
    Veil,
    /// a soft cap with a feather
    Cap,
}
#[derive(Clone, Copy, PartialEq)]
enum Eyes {
    Plain,
    /// wide, unblinking, the whites all round
    Stare,
    /// pale and lit from within
    Glow,
    /// half shut, under heavy lids
    Heavy,
}
#[derive(Clone, Copy, PartialEq)]
enum Garb {
    Robe,
    /// a high stiff collar
    Collar,
    /// mail on the shoulders, a tabard over the chest
    Tabard,
    /// a coat with a jewelled collar
    Court,
    /// cloth draped over one shoulder
    Drape,
    /// a jerkin with a lute's strap across it
    Jerkin,
}

struct Sitter {
    skin: u32,
    hair: u32,
    eye: u32,
    cloth: u32,
    trim: u32,
    hat_col: u32,
    /// background: lit centre, and its dark edge
    bg: (u32, u32),
    hair_style: Hair,
    beard: Beard,
    hat: Hat,
    eyes: Eyes,
    garb: Garb,
    female: bool,
    /// 0 young .. 2 old
    age: u8,
    /// head width, times
    wide: f32,
    /// the nose, broader
    big_nose: bool,
    /// a small smile, the corners up
    smile: bool,
    /// stars in the dark behind (and on the cloth)
    stars: bool,
    /// a red mark on the brow
    bindi: bool,
    /// gold at the ears
    earrings: bool,
}

const BASE: Sitter = Sitter {
    skin: 0xc0906cff,
    hair: 0x4a3020ff,
    eye: 0x3a4a5aff,
    cloth: 0x5a4a3aff,
    trim: 0xb08a40ff,
    hat_col: 0x6a5a4aff,
    bg: (0x4a3a2eff, 0x120c0aff),
    hair_style: Hair::Short,
    beard: Beard::None,
    hat: Hat::None,
    eyes: Eyes::Plain,
    garb: Garb::Robe,
    female: false,
    age: 1,
    wide: 1.0,
    big_nose: false,
    smile: false,
    stars: false,
    bindi: false,
    earrings: false,
};

fn sitter(name: &str) -> Sitter {
    match name {
        // the old loremaster of Hollowmere's chapel, who sings the dead down
        "loremaster" => Sitter {
            skin: 0xb89076ff,
            hair: 0xd4d2c8ff,
            eye: 0x6a7a8aff,
            cloth: 0x454c62ff,
            trim: 0xa8aab0ff,
            bg: (0x3a4438ff, 0x0c0e0cff),
            hair_style: Hair::Fringe,
            beard: Beard::Long,
            eyes: Eyes::Heavy,
            age: 2,
            ..BASE
        },
        // Gloamhold's castellan: pale, still, smiling a little too long
        "castellan" => Sitter {
            skin: 0xcfc2b4ff,
            hair: 0x1e1a1eff,
            eye: 0x2a2a30ff,
            cloth: 0x2e2430ff,
            trim: 0x7a1e26ff,
            bg: (0x34283cff, 0x0a080cff),
            hair_style: Hair::Slick,
            eyes: Eyes::Stare,
            garb: Garb::Collar,
            wide: 0.88,
            smile: true,
            ..BASE
        },
        // the Rao of the hill fort
        "rao" => Sitter {
            skin: 0x8e5c3cff,
            hair: 0x1a1210ff,
            eye: 0x2a1a10ff,
            cloth: 0x2e4a34ff,
            trim: 0xd0a440ff,
            hat_col: 0xd08a2cff,
            bg: (0x5a3424ff, 0x140a08ff),
            hair_style: Hair::None,
            beard: Beard::Curled,
            hat: Hat::Turban,
            garb: Garb::Court,
            ..BASE
        },
        // the starwright of Asterhal
        "starwright" => Sitter {
            skin: 0xc4bcc8ff,
            hair: 0xc8ccd8ff,
            eye: 0x9ae0f0ff,
            cloth: 0x2c3a78ff,
            trim: 0xb8c4e0ff,
            hat_col: 0x34428aff,
            bg: (0x2e1c40ff, 0x060408ff),
            hair_style: Hair::Long,
            hat: Hat::Hood,
            eyes: Eyes::Glow,
            female: true,
            stars: true,
            age: 0,
            ..BASE
        },
        // Savitri, priestess of the temple by the bay
        "priestess" => Sitter {
            skin: 0x8a583aff,
            hair: 0x16100eff,
            eye: 0x24160eff,
            cloth: 0x8a2622ff,
            trim: 0xe0c060ff,
            hat_col: 0xcc7c2cff,
            bg: (0x5e4024ff, 0x120a06ff),
            hair_style: Hair::Parted,
            hat: Hat::Veil,
            garb: Garb::Drape,
            female: true,
            bindi: true,
            earrings: true,
            ..BASE
        },
        // the thane of Karak Dhum
        "thane" => Sitter {
            skin: 0xb27a5cff,
            hair: 0x8a3e1cff,
            eye: 0x3a2a20ff,
            cloth: 0x5a4a3cff,
            trim: 0xd0a040ff,
            hat_col: 0x6a6a72ff,
            bg: (0x6a2a14ff, 0x140604ff),
            hair_style: Hair::None,
            beard: Beard::Braids,
            hat: Hat::DwarfHelm,
            garb: Garb::Tabard,
            wide: 1.16,
            big_nose: true,
            age: 2,
            ..BASE
        },
        // the outfitter of Shabwa, who loses caravans to the Queen
        "outfitter" => Sitter {
            skin: 0x9a6844ff,
            hair: 0x1c1410ff,
            eye: 0x2a1c12ff,
            cloth: 0x7a5a3aff,
            trim: 0x3a2a20ff,
            hat_col: 0xc2aa80ff,
            bg: (0x6a5030ff, 0x16100aff),
            hair_style: Hair::None,
            beard: Beard::Short,
            hat: Hat::Cloth,
            garb: Garb::Drape,
            ..BASE
        },
        // a guard of the city, who keeps the bounties
        "guard" => Sitter {
            skin: 0xb88466ff,
            hair: 0x3a2a1eff,
            eye: 0x3a4250ff,
            cloth: 0x7a2420ff,
            trim: 0xc0a050ff,
            hat_col: 0x7a7c86ff,
            bg: (0x3c3c40ff, 0x0c0c0eff),
            hair_style: Hair::None,
            beard: Beard::Stubble,
            hat: Hat::Helm,
            garb: Garb::Tabard,
            ..BASE
        },
        // a wandering player of the pubs and inns
        "minstrel" => Sitter {
            skin: 0xc49272ff,
            hair: 0x6a3a1eff,
            eye: 0x3a5a40ff,
            cloth: 0x2e5048ff,
            trim: 0xc8a050ff,
            hat_col: 0x7a2a3aff,
            bg: (0x5a3a1eff, 0x120a06ff),
            hair_style: Hair::Curls,
            hat: Hat::Cap,
            garb: Garb::Jerkin,
            smile: true,
            age: 0,
            ..BASE
        },
        _ => BASE,
    }
}

// ------------------------------------------------------------------ painting

/// where the head sits, and its half-width and half-height
const CX: f32 = 20.0;
const CY: f32 = 21.0;
const RY: f32 = 11.0;
/// the top of the shoulders
const SH: i32 = 34;

struct Head {
    rx: f32,
    female: bool,
}
impl Head {
    /// (u, v) in the head's own units, and whether it is inside: the jaw
    /// narrows towards the chin, more for a woman's face
    fn at(&self, x: i32, y: i32, grow: f32) -> Option<(f32, f32)> {
        let v = (y as f32 + 0.5 - CY) / (RY + grow);
        let taper = if v > 0.0 {
            1.0 - (if self.female { 0.42 } else { 0.32 }) * v * v
        } else {
            1.0
        };
        let u = (x as f32 + 0.5 - CX) / ((self.rx + grow) * taper);
        (u * u + v * v <= 1.0).then_some((u, v))
    }
    fn normal(u: f32, v: f32) -> [f32; 3] {
        [u, v, (1.0 - u * u - v * v).max(0.0).sqrt()]
    }
}

/// Paint one portrait, framed, as RGBA rows FACE_W wide.
pub fn paint(name: &str) -> Vec<u32> {
    let s = sitter(name);
    let mut p = Pic::new();
    let skin = ramp(s.skin);
    let hair = ramp(s.hair);
    let cloth = ramp(s.cloth);
    let trim = ramp(s.trim);
    let hat = ramp(s.hat_col);
    let head = Head {
        rx: 8.6 * s.wide,
        female: s.female,
    };
    let seed = name
        .bytes()
        .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));

    background(&mut p, &s, seed);
    // things behind the head: long hair, a bun, a veil's back, a hood's back
    if matches!(s.hair_style, Hair::Long | Hair::Curls) {
        long_hair_behind(&mut p, &s, &hair, &head, seed);
    }
    if s.hat == Hat::Hood {
        hood(&mut p, &hat, &head, &s, true);
    }
    if s.hat == Hat::Veil {
        veil_behind(&mut p, &hat, &head);
    }
    body(&mut p, &s, &cloth, &trim, &skin, seed);
    neck(&mut p, &skin, &head);
    ears(&mut p, &skin, &head, &s);
    face(&mut p, &s, &skin, &head);
    features(&mut p, &s, &skin, &hair, &head);
    hair_on(&mut p, &s, &hair, &head, seed);
    beard(&mut p, &s, &hair, &skin, &trim, &head, seed);
    match s.hat {
        Hat::Hood => hood(&mut p, &hat, &head, &s, false),
        Hat::Turban => turban(&mut p, &hat, &head),
        Hat::Cloth => headcloth(&mut p, &hat, &head),
        Hat::Helm => helm(&mut p, &hat, &head, true),
        Hat::DwarfHelm => helm(&mut p, &hat, &head, false),
        Hat::Veil => veil_front(&mut p, &hat, &trim, &head),
        Hat::Cap => cap(&mut p, &hat, &trim, &head),
        Hat::None => {}
    }
    if s.earrings {
        let ey = (CY + 4.0) as i32;
        for side in [-1.0f32, 1.0] {
            let ex = (CX + side * (head.rx + 0.3)).floor() as i32;
            p.set(ex, ey, trim[3], L::Feature);
            p.set(ex, ey + 1, trim[2], L::Feature);
            p.set(ex, ey + 2, trim[1], L::Feature);
        }
    }
    shade_under(&mut p, &skin);
    outline(&mut p);
    frame(&mut p);
    p.c
}

fn background(p: &mut Pic, s: &Sitter, seed: u32) {
    let (lit, dark) = (rgb(s.bg.0), rgb(s.bg.1));
    for (x, y) in Pic::each() {
        let dx = (x as f32 + 0.5 - (CX - 4.0)) / 26.0;
        let dy = (y as f32 + 0.5 - (CY - 2.0)) / 30.0;
        let d = (dx * dx + dy * dy).sqrt();
        // a soft glow behind the head, falling off in four dithered bands
        let t = (1.0 - d * 1.25).clamp(0.0, 1.0);
        let q = (t * 4.0 + (bayer(x, y) - 0.5) * 0.8)
            .round()
            .clamp(0.0, 4.0)
            / 4.0;
        p.set(x, y, pack(mix(dark, lit, q * q * 0.9 + q * 0.1)), L::Bg);
        if s.stars {
            let h = hash(x, y, seed);
            if h % 97 == 0 {
                p.set(x, y, 0xc8d0f0ff, L::Bg);
            } else if h % 173 == 1 {
                p.set(x, y, 0x6a74a8ff, L::Bg);
            }
        }
    }
}

fn long_hair_behind(p: &mut Pic, s: &Sitter, hair: &Ramp, head: &Head, seed: u32) {
    let curls = s.hair_style == Hair::Curls;
    let bottom = if curls { SH + 3 } else { SH + 9 };
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - CX;
        if y < (CY - 6.0) as i32 || y > bottom {
            continue;
        }
        let half = head.rx + 2.5 + if curls { 1.5 } else { 0.0 };
        if dx.abs() > half {
            continue;
        }
        // the ends are ragged
        if y > bottom - 3 && hash(x, 0, seed) % 3 == 0 {
            continue;
        }
        let strand = (hash(x, y / 3, seed) % 3) as f32 * 0.07;
        let l = 0.34 - dx / half * 0.18 + strand
            - if curls {
                ((y + x) % 4 == 0) as i32 as f32 * 0.14
            } else {
                0.0
            };
        p.set(x, y, tone(hair, l, x, y), L::Hair);
    }
}

fn body(p: &mut Pic, s: &Sitter, cloth: &Ramp, trim: &Ramp, skin: &Ramp, seed: u32) {
    let wide = if s.hat == Hat::DwarfHelm { 1.12 } else { 1.0 };
    for (x, y) in Pic::each() {
        if y < SH {
            continue;
        }
        let k = (y - SH) as f32;
        let hw = ((6.5 + (k * 15.0).sqrt() * 1.9) * wide).min(23.5);
        let dx = x as f32 + 0.5 - CX;
        if dx.abs() > hw {
            continue;
        }
        // rounded over the shoulders, lit from the left, a fold or two
        let edge = dx / hw;
        let mut l = 0.56 - edge * 0.3 - k * 0.012;
        if edge.abs() > 0.78 {
            l -= (edge.abs() - 0.78) * 1.2;
        }
        if k < 3.0 {
            l += 0.08;
        }
        let fold = hash((x as f32 / 3.0) as i32, 0, seed) % 5;
        if fold == 0 && k > 4.0 {
            l -= 0.12;
        }
        let mut col = tone(cloth, l, x, y);
        // the neckline: a V for most, a high collar or a jewelled one
        let v_half = 1.5 + k * 0.5;
        match s.garb {
            Garb::Robe | Garb::Jerkin => {
                if dx.abs() < v_half && k < 9.0 {
                    col = tone(skin, 0.35 - dx * 0.03, x, y);
                } else if (dx.abs() - v_half).abs() < 1.0 && k < 10.0 {
                    col = tone(trim, 0.6 - edge * 0.3, x, y);
                }
            }
            Garb::Court => {
                if dx.abs() < v_half * 0.7 && k < 7.0 {
                    col = tone(skin, 0.35, x, y);
                } else if (dx.abs() - v_half * 0.7).abs() < 1.2 && k < 9.0 {
                    col = tone(trim, 0.7 - edge * 0.3, x, y);
                }
                // a string of pearls round the neck
                if k as i32 == 4 && dx.abs() < 7.0 && (x % 2 == 0) {
                    col = 0xe8e0d0ff;
                }
            }
            Garb::Collar => {
                if dx.abs() < 2.5 && k < 12.0 {
                    col = tone(trim, 0.3, x, y);
                }
            }
            Garb::Tabard => {
                // mail on the shoulders and arms, the tabard down the middle
                if dx.abs() > hw * 0.55 || k < 2.0 {
                    let ring = ((x + (y & 1)) & 1) == 0;
                    let ml = 0.5 - edge * 0.3 + if ring { 0.18 } else { -0.14 };
                    col = tone(&ramp(0x6e7078ff), ml, x, y);
                } else if (dx.abs() - hw * 0.55).abs() < 1.0 {
                    col = tone(trim, 0.55, x, y);
                }
            }
            Garb::Drape => {
                if dx.abs() < v_half * 0.8 && k < 6.0 {
                    col = tone(skin, 0.4 - dx * 0.03, x, y);
                }
            }
        }
        if s.garb == Garb::Jerkin {
            // the lute's strap, from the right shoulder down across the chest
            let along = dx + k * 0.9 - 6.0;
            if along.abs() < 1.3 {
                col = tone(&ramp(0x5a3a22ff), 0.45 - edge * 0.2, x, y);
            }
        }
        if s.stars && hash(x, y, seed ^ 0x55) % 61 == 0 {
            col = 0xb8c4e8ff;
        }
        p.set(x, y, col, L::Body);
    }
    if s.garb == Garb::Collar {
        // a stiff collar standing up round the neck, flaring out
        for (x, y) in Pic::each() {
            let k = y as f32 + 0.5 - (CY + 8.0);
            if !(0.0..=(SH as f32 - CY - 6.0)).contains(&k) {
                continue;
            }
            let dx = x as f32 + 0.5 - CX;
            let inner = 3.6 + k * 0.1;
            let outer = 6.0 + k * 0.45;
            if dx.abs() >= inner && dx.abs() <= outer {
                let l = if dx < 0.0 { 0.62 } else { 0.28 } - k * 0.02;
                p.set(x, y, tone(trim, l, x, y), L::Body);
            }
        }
    }
}

fn neck(p: &mut Pic, skin: &Ramp, head: &Head) {
    let half = (head.rx * 0.42).max(3.2);
    for y in (CY + 6.0) as i32..SH + 3 {
        for x in 0..FACE_W as i32 {
            let dx = x as f32 + 0.5 - CX;
            if dx.abs() <= half && p.layer(x, y) != L::Body {
                // in the jaw's shadow, darker to the right
                let l = 0.3 - dx / half * 0.12;
                p.set(x, y, tone(skin, l, x, y), L::Skin);
            }
        }
    }
}

fn ears(p: &mut Pic, skin: &Ramp, head: &Head, s: &Sitter) {
    if matches!(s.hat, Hat::Hood | Hat::Cloth | Hat::Veil | Hat::Helm) {
        return;
    }
    for side in [-1.0f32, 1.0] {
        let ex = CX + side * (head.rx + 0.2);
        for y in (CY - 1.0) as i32..(CY + 4.0) as i32 {
            for x in (ex - 2.0) as i32..=(ex + 1.0) as i32 {
                let dx = x as f32 + 0.5 - ex;
                let dy = (y as f32 + 0.5 - (CY + 1.5)) / 2.6;
                if dx * dx / 2.0 + dy * dy <= 1.0 {
                    let l = if side < 0.0 { 0.55 } else { 0.32 }
                        + if dx * side > 0.6 { -0.1 } else { 0.0 };
                    p.set(x, y, tone(skin, l, x, y), L::Skin);
                }
            }
        }
    }
}

fn face(p: &mut Pic, s: &Sitter, skin: &Ramp, head: &Head) {
    for (x, y) in Pic::each() {
        let Some((u, v)) = head.at(x, y, 0.0) else {
            continue;
        };
        let n = Head::normal(u, v);
        let mut l = 0.18 + lambert(n) * 0.78;
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - CY;
        // the sockets of the eyes, and the hollow under the cheekbone
        for side in [-1.0f32, 1.0] {
            let ex = dx - side * 3.6 * s.wide.min(1.05);
            if ex.abs() < 2.8 && (-3.0..1.5).contains(&dy) {
                l -= if s.eyes == Eyes::Stare { 0.2 } else { 0.1 }
                    * if side > 0.0 { 0.7 } else { 1.0 };
            }
        }
        if (3.0..6.0).contains(&dx) && (2.5..5.0).contains(&dy) {
            l -= 0.05;
        }
        // a bald crown shines
        if s.hair_style == Hair::Fringe && dy < -5.0 && (dx + 3.0).abs() < 3.0 && dy > -10.0 {
            l += 0.12;
        }
        p.set(x, y, tone(skin, l, x, y), L::Skin);
    }
}

fn features(p: &mut Pic, s: &Sitter, skin: &Ramp, hair: &Ramp, head: &Head) {
    let cx = CX as i32;
    let cy = CY as i32;
    let sp = if s.wide > 1.05 { 4 } else { 3 };
    let white = pack(mix(rgb(skin[4]), [0.86, 0.84, 0.78], 0.6));
    let iris = ramp(s.eye);
    // brows: heavy for the old and the dwarf, a fine arch for a woman
    let brow = if s.age == 2 && s.hair_style == Hair::Fringe {
        hair[3]
    } else {
        hair[1]
    };
    for side in [-1i32, 1] {
        let ex = cx + side * (sp + 1) - (side < 0) as i32;
        // the eye: three pixels, white, iris, white, the lid dark above
        let (ix, row) = (ex, cy - 1);
        match s.eyes {
            Eyes::Plain | Eyes::Heavy => {
                p.set(ix - 1, row, white, L::Feature);
                p.set(ix, row, iris[1], L::Feature);
                p.set(
                    ix + 1,
                    row,
                    if side > 0 { skin[1] } else { white },
                    L::Feature,
                );
                for k in -1..=1 {
                    p.set(ix + k, row - 1, skin[0], L::Feature);
                }
                if s.eyes == Eyes::Heavy {
                    p.set(ix - 1, row, skin[1], L::Feature);
                    p.set(ix + 1, row, skin[1], L::Feature);
                    // and the bags beneath, and the lines at the corners
                    p.set(ix, row + 1, skin[1], L::Feature);
                    p.set(ix + side * 2, row + 1, skin[1], L::Feature);
                }
            }
            Eyes::Stare => {
                for k in -1..=1 {
                    p.set(ix + k, row, white, L::Feature);
                    p.set(ix + k, row - 1, white, L::Feature);
                    p.set(ix + k, row - 2, skin[0], L::Feature);
                }
                p.set(ix, row, iris[0], L::Feature);
                p.set(ix, row + 1, skin[0], L::Feature);
            }
            Eyes::Glow => {
                p.set(ix - 1, row, iris[2], L::Feature);
                p.set(ix, row, iris[4], L::Feature);
                p.set(ix + 1, row, iris[2], L::Feature);
                for k in -1..=1 {
                    p.set(ix + k, row - 1, skin[0], L::Feature);
                }
            }
        }
        if s.female {
            // lashes past the outer corner
            p.set(ix + side * 2, row - 1, skin[0], L::Feature);
        }
        // the brow
        let by = cy - 3 - (s.eyes == Eyes::Stare) as i32;
        let n = if s.female { 3 } else { 4 };
        for k in 0..n {
            let bx = ix - side + side * k - if side > 0 { 0 } else { n - 3 };
            let lift = if s.female && (k == 1 || k == 2) { 1 } else { 0 };
            p.set(bx, by - lift, brow, L::Feature);
            if s.age == 2 || s.wide > 1.05 {
                p.set(
                    bx,
                    by - 1 - lift,
                    if k % 2 == 0 { brow } else { hair[2] },
                    L::Feature,
                );
            }
        }
    }
    // the nose: lit down the left of the bridge, shadowed on the right
    let nb = if s.big_nose { 1 } else { 0 };
    for y in cy..cy + 3 + nb {
        p.set(cx - 1, y, skin[3], L::Feature);
        p.set(cx + 1, y, skin[1], L::Feature);
    }
    p.set(cx, cy + 3 + nb, skin[4], L::Feature);
    p.set(cx - 1, cy + 3 + nb, skin[3], L::Feature);
    p.set(cx + 1, cy + 3 + nb, skin[2], L::Feature);
    if nb > 0 {
        p.set(cx - 2, cy + 4, skin[2], L::Feature);
        p.set(cx + 2, cy + 4, skin[1], L::Feature);
    }
    p.set(cx - 1, cy + 4 + nb, skin[0], L::Feature);
    p.set(cx, cy + 4 + nb, skin[1], L::Feature);
    p.set(cx + 1, cy + 4 + nb, skin[0], L::Feature);
    // the mouth: a dark line, the lower lip catching the light
    let my = cy + 6 + nb;
    let lip = if s.female {
        pack(mix(rgb(skin[1]), [0.62, 0.22, 0.24], 0.45))
    } else {
        skin[0]
    };
    let w: i32 = if s.smile { 3 } else { 2 };
    for k in -w..=w {
        let up = s.smile && k.abs() == w;
        p.set(cx + k, my - up as i32, lip, L::Feature);
    }
    for k in -1..=1 {
        p.set(
            cx + k,
            my + 1,
            if s.female {
                pack(mix(rgb(skin[3]), [0.7, 0.36, 0.36], 0.3))
            } else {
                skin[3]
            },
            L::Feature,
        );
    }
    p.set(cx, my + 2, skin[1], L::Feature);
    // age: lines across the brow and down from the nose
    if s.age == 2 {
        for k in -3..=3 {
            if k != 0 {
                p.set(cx + k, cy - 6, skin[1], L::Feature);
            }
        }
        p.set(cx - 3, my - 1, skin[1], L::Feature);
        p.set(cx + 3, my - 1, skin[1], L::Feature);
    }
    if s.bindi {
        p.set(cx, cy - 4, 0xb82020ff, L::Feature);
        p.set(cx, cy - 5, 0x8a1818ff, L::Feature);
    }
    let _ = head;
}

fn hair_on(p: &mut Pic, s: &Sitter, hair: &Ramp, head: &Head, seed: u32) {
    if s.hair_style == Hair::None {
        return;
    }
    for (x, y) in Pic::each() {
        let Some((u, v)) = head.at(x, y, 1.4) else {
            continue;
        };
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - CY;
        let side = dx.abs() / head.rx;
        let on = match s.hair_style {
            // the hairline arcs over the brow and comes down by the ears
            Hair::Short | Hair::Long | Hair::Curls => {
                dy < -5.2 + side * side * 4.5 || (side > 0.86 && dy < 1.0)
            }
            Hair::Slick => {
                // a widow's peak
                dy < -5.8 + side * side * 3.0 + (1.0 - (dx.abs() / 2.0).min(1.0)) * 1.6
                    || (side > 0.9 && dy < 0.0)
            }
            Hair::Parted => {
                (dy < -5.6 + side * side * 3.6 && dx.abs() > 0.6) || (side > 0.86 && dy < 2.0)
            }
            Hair::Fringe => side > 0.78 && (-6.5..1.5).contains(&dy),
            Hair::None => false,
        };
        if !on {
            continue;
        }
        let n = Head::normal(u, v);
        let strand = (hash(x, (y + x / 3) / 2, seed) % 4) as f32 * 0.05;
        let mut l = 0.12 + lambert(n) * 0.7 + strand;
        if s.hair_style == Hair::Slick {
            // dark and flat, but for a hard gloss in one streak along the top
            l = 0.08
                + lambert(n) * 0.4
                + if (dy + 8.0 + dx * 0.25).abs() < 0.6 && dx < 3.0 {
                    0.45
                } else {
                    0.0
                };
        }
        if s.hair_style == Hair::Parted && dx.abs() < 1.2 {
            l -= 0.3;
        }
        if s.hair_style == Hair::Curls && (x + y * 2) % 5 == 0 {
            l -= 0.15;
        }
        p.set(x, y, tone(hair, l, x, y), L::Hair);
    }
}

fn beard(p: &mut Pic, s: &Sitter, hair: &Ramp, skin: &Ramp, trim: &Ramp, head: &Head, seed: u32) {
    let cx = CX as i32;
    let cy = CY as i32;
    let nb = s.big_nose as i32;
    let my = cy + 6 + nb;
    match s.beard {
        Beard::None => {}
        Beard::Stubble => {
            for (x, y) in Pic::each() {
                let Some((_, v)) = head.at(x, y, 0.0) else {
                    continue;
                };
                if v > 0.38 && p.layer(x, y) == L::Skin && bayer(x, y) > 0.45 {
                    p.set(x, y, pack(mix(rgb(skin[1]), rgb(hair[1]), 0.35)), L::Skin);
                }
            }
        }
        Beard::Curled => {
            // a moustache, its ends turned up and out
            for k in -3..=3 {
                p.set(
                    cx + k,
                    my - 1,
                    if k < 0 { hair[2] } else { hair[1] },
                    L::Hair,
                );
            }
            for (k, side) in [(4, 1), (4, -1)] {
                p.set(cx + side * k, my - 2, hair[1], L::Hair);
                p.set(cx + side * (k + 1), my - 3, hair[2], L::Hair);
                p.set(cx + side * (k + 1), my - 4, hair[3], L::Hair);
            }
        }
        Beard::Short | Beard::Long | Beard::Braids => {
            let long = s.beard != Beard::Short;
            let braids = s.beard == Beard::Braids;
            let low = if long { SH + 14 } else { 0 };
            for (x, y) in Pic::each() {
                let dx = x as f32 + 0.5 - CX;
                let dy = y as f32 + 0.5 - CY;
                let in_jaw = head
                    .at(x, y, 0.8)
                    .is_some_and(|(u, v)| v > 0.3 || (u.abs() > 0.82 && v > -0.05));
                // below the chin it falls, tapering
                let start = CY + RY - 1.0;
                let below = long && dy > RY - 2.0 && y < low && {
                    let t = (y as f32 - start) / (low as f32 - start);
                    let half = (head.rx - 0.5) * (1.0 - t * if braids { 0.35 } else { 0.75 });
                    if braids {
                        // two braids, a gap between them
                        let off = dx.abs() - head.rx * 0.42;
                        off.abs() < half * 0.42 || t < 0.25 && dx.abs() < half
                    } else {
                        dx.abs() < half
                    }
                };
                if !in_jaw && !below {
                    continue;
                }
                // the mouth stays clear
                if dx.abs() < 2.6 && (my as f32 - 0.5..my as f32 + 2.5).contains(&(y as f32)) {
                    continue;
                }
                let strand = (hash(x, y / 2, seed) % 4) as f32 * 0.05;
                let mut l =
                    0.5 - dx / (head.rx + 2.0) * 0.32 - (dy - 6.0).max(0.0) * 0.012 + strand;
                if braids && below && dy > RY {
                    // the plaits: a slanting weave, and rings of gold
                    let w = ((y + if dx < 0.0 { x } else { -x }) & 3) as f32;
                    l += if w < 2.0 { 0.12 } else { -0.15 };
                    if (y - SH - 4) % 7 == 0 {
                        p.set(x, y, tone(trim, 0.7 - dx * 0.03, x, y), L::Hair);
                        continue;
                    }
                }
                p.set(x, y, tone(hair, l, x, y), L::Hair);
            }
            // and a moustache over the lip
            for k in -3..=3 {
                p.set(
                    cx + k,
                    my - 1,
                    if k < 0 { hair[3] } else { hair[2] },
                    L::Hair,
                );
            }
            p.set(cx - 3, my, hair[2], L::Hair);
            p.set(cx + 3, my, hair[1], L::Hair);
        }
    }
}

fn hood(p: &mut Pic, hat: &Ramp, head: &Head, s: &Sitter, behind: bool) {
    let (rx, ry) = (head.rx + 4.0, RY + 3.5);
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - (CY - 1.5);
        let in_cowl = (dx / rx).powi(2) + (dy / ry).powi(2) <= 1.0;
        // below the cowl it spreads over the shoulders
        let k = y as f32 + 0.5 - (CY + 4.0);
        let drape = k > 0.0 && y < SH + 6 && dx.abs() < rx + k * 0.55;
        if !in_cowl && !drape {
            continue;
        }
        let opening = head.at(x, y, 0.0).is_some() && dy > -6.5
            || (dx.abs() < head.rx * 0.6 && y > (CY + 6.0) as i32 && y < SH);
        if behind {
            if !opening {
                let l = 0.3 - dx / rx * 0.25;
                p.set(x, y, tone(hat, l, x, y), L::Hat);
            }
            continue;
        }
        if opening {
            // the hood's shadow on the face, under its rim
            if p.layer(x, y) == L::Skin && dy < -3.5 {
                let i = y as usize * FACE_W + x as usize;
                let c = p.c[i];
                p.c[i] = pack(mix(rgb(c), [0.08, 0.06, 0.1], 0.4));
            }
            continue;
        }
        // the rim round the face lit, the folds dark
        let near_face = head.at(x, y, 1.6).is_some() && dy > -7.5;
        let mut l = 0.56 - dx / rx * 0.3 - (dy / ry).max(0.0) * 0.15;
        if near_face {
            l = if dx < 0.0 { 0.72 } else { 0.4 };
        }
        if (dx + dy * 0.4).abs() % 6.0 < 1.0 && !near_face {
            l -= 0.15;
        }
        let mut col = tone(hat, l, x, y);
        if s.stars && hash(x, y, 0x5eed) % 53 == 0 {
            col = 0xc0ccf0ff;
        }
        p.set(x, y, col, L::Hat);
    }
}

fn turban(p: &mut Pic, hat: &Ramp, head: &Head) {
    let (rx, ry) = (head.rx + 2.4, RY + 0.5);
    let cy = CY - 3.0;
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - cy;
        if dy > -1.0 || (dx / rx).powi(2) + (dy / ry).powi(2) > 1.0 {
            continue;
        }
        let n = [
            dx / rx,
            dy / ry,
            (1.0 - (dx / rx).powi(2) - (dy / ry).powi(2))
                .max(0.0)
                .sqrt(),
        ];
        // the wraps run up and across in bands
        let wrap = (((dy * 1.6 + dx * if dx < 0.0 { 0.6 } else { -0.6 }) + 40.0) % 4.0) < 1.0;
        let l = 0.15 + lambert(n) * 0.75 - if wrap { 0.22 } else { 0.0 };
        p.set(x, y, tone(hat, l, x, y), L::Hat);
    }
    // the jewel on the brow, and a plume rising from it
    let (jx, jy) = (CX as i32, (CY - 8.0) as i32);
    p.set(jx, jy, 0xc02030ff, L::Feature);
    p.set(jx + 1, jy, 0x801018ff, L::Feature);
    p.set(jx, jy + 1, 0x801018ff, L::Feature);
    p.set(jx + 1, jy + 1, 0x500810ff, L::Feature);
    p.set(jx, jy, 0xff8080ff, L::Feature);
    for k in 0..7 {
        let x = jx + 1 + k / 2;
        let y = jy - 1 - k;
        p.set(
            x,
            y,
            if k % 2 == 0 { 0xe8e0d0ff } else { 0xb0a898ff },
            L::Feature,
        );
        if k > 2 {
            p.set(x + 1, y, 0x8a8478ff, L::Feature);
        }
    }
}

fn headcloth(p: &mut Pic, hat: &Ramp, head: &Head) {
    let rx = head.rx + 2.6;
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - CY;
        let top = (dx / rx).powi(2) + ((dy + 1.5) / (RY + 2.2)).powi(2) <= 1.0 && dy < 2.0;
        // falling straight down the sides to the shoulders, and spreading
        let k = (dy - 2.0).max(0.0);
        let sides = dy >= -2.0
            && y < SH + 5
            && dx.abs() < rx + k * 0.35
            && dx.abs() > head.rx * 0.78 - k * 0.15;
        if !top && !sides {
            continue;
        }
        let face_open = head.at(x, y, 0.0).is_some() && dy > -4.5 && dx.abs() < head.rx * 0.86;
        if face_open || (p.layer(x, y) == L::Hair && dy > 2.0 && dx.abs() < head.rx * 0.8) {
            continue;
        }
        let mut l = 0.58 - dx / rx * 0.32 - k * 0.01;
        // the folds hang straight
        if (x % 5 == 0) && dy > 0.0 {
            l -= 0.16;
        }
        let mut col = tone(hat, l, x, y);
        // the cord that holds it, twice round
        if (dy + 6.3).abs() < 0.6 || (dy + 4.8).abs() < 0.6 {
            col = if dx < 0.0 { 0x3a2c24ff } else { 0x1e1612ff };
        }
        p.set(x, y, col, L::Hat);
    }
}

fn helm(p: &mut Pic, hat: &Ramp, head: &Head, guard: bool) {
    let iron = ramp(0x70727cff);
    let mail = ramp(0x5e6068ff);
    if guard {
        // the mail hood: round the face and over the neck
        for (x, y) in Pic::each() {
            let dx = x as f32 + 0.5 - CX;
            let dy = y as f32 + 0.5 - CY;
            let ring = head.at(x, y, 2.6).is_some() && head.at(x, y, -0.2).is_none();
            let throat =
                dy > RY - 3.0 && y < SH + 2 && dx.abs() < head.rx + 2.0 - (dy - RY).max(0.0) * 0.1;
            if !(ring || throat) || dy < -4.0 {
                continue;
            }
            if head.at(x, y, -0.2).is_some() && !throat {
                continue;
            }
            if throat && head.at(x, y, 0.0).is_some() && dy < RY - 1.0 {
                continue;
            }
            let link = ((x + (y & 1)) & 1) == 0;
            let l = 0.48 - dx / (head.rx + 3.0) * 0.3 + if link { 0.16 } else { -0.16 };
            p.set(x, y, tone(&mail, l, x, y), L::Hat);
        }
    }
    let rim = if guard { -3.5 } else { -3.0 };
    let rx = head.rx + if guard { 1.4 } else { 2.2 };
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - CY;
        let dome = dy < rim && (dx / rx).powi(2) + ((dy - rim) / (RY - 1.0)).powi(2) <= 1.0;
        let band = (dy - rim + 0.5).abs() < 1.3 && dx.abs() < rx + if guard { 0.5 } else { 2.0 };
        if !dome && !band {
            continue;
        }
        let n = [
            dx / rx,
            ((dy - rim) / (RY - 1.0)).clamp(-1.0, 0.0),
            (1.0 - (dx / rx).powi(2) - ((dy - rim) / (RY - 1.0)).powi(2))
                .max(0.0)
                .sqrt(),
        ];
        let lam = lambert(n);
        // bright metal: hard light, deep shade, a sharp highlight
        let mut l = 0.1 + lam * lam * 0.95;
        if band {
            l = 0.55 - dx / rx * 0.35;
        }
        let r = if band && !guard {
            &ramp(0xd0a040ff)
        } else if dome {
            &iron
        } else {
            hat
        };
        let mut col = tone(r, l, x, y);
        if band && x % 4 == 1 {
            col = r[4];
        }
        p.set(x, y, col, L::Hat);
    }
    if guard {
        // the nose guard
        let cx = CX as i32;
        for y in (CY + rim) as i32..(CY + 3.0) as i32 {
            p.set(cx, y, iron[3], L::Hat);
            p.set(cx + 1, y, iron[1], L::Hat);
        }
        p.set(cx, (CY + 3.0) as i32, iron[1], L::Hat);
    } else {
        // a crest of iron down the middle
        for y in (CY - RY - 2.0) as i32..(CY + rim - 1.0) as i32 {
            p.set(CX as i32 - 1, y, iron[3], L::Hat);
            p.set(CX as i32, y, iron[1], L::Hat);
        }
    }
}

fn veil_behind(p: &mut Pic, hat: &Ramp, head: &Head) {
    let (rx, ry) = (head.rx + 3.0, RY + 2.5);
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - (CY - 1.0);
        let k = (y as f32 - CY).max(0.0);
        let hang = y > CY as i32 && y < SH + 4 && dx.abs() < rx + k * 0.3;
        if (dx / rx).powi(2) + (dy / ry).powi(2) <= 1.0 && dy > -6.0 || hang {
            let l = 0.28 - dx / rx * 0.2;
            p.set(x, y, tone(hat, l, x, y), L::Hat);
        }
    }
}

fn veil_front(p: &mut Pic, hat: &Ramp, trim: &Ramp, head: &Head) {
    // the end of the sari over the crown, the parting showing in front
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - CX;
        let dy = y as f32 + 0.5 - CY;
        let over = head.at(x, y, 2.6).is_some() && dy < -7.2 + (dx.abs() / head.rx) * 3.0;
        // and across the chest from the left shoulder, a gold border at its edge
        let k = y as f32 - SH as f32;
        let across = k >= 0.0 && dx < 8.0 - k * 0.9 && p.layer(x, y) == L::Body;
        if !(over || across) {
            continue;
        }
        let edge = if over {
            (dy - (-7.2 + (dx.abs() / head.rx) * 3.0)).abs() < 1.1
        } else {
            (dx - (8.0 - k * 0.9)).abs() < 1.2
        };
        let col = if edge {
            tone(trim, 0.7 - dx * 0.02, x, y)
        } else {
            tone(
                hat,
                0.6 - dx / 24.0 * 0.4 + if (x + y) % 6 == 0 { -0.15 } else { 0.0 },
                x,
                y,
            )
        };
        p.set(x, y, col, L::Hat);
    }
}

fn cap(p: &mut Pic, hat: &Ramp, trim: &Ramp, head: &Head) {
    let rx = head.rx + 2.0;
    for (x, y) in Pic::each() {
        let dx = x as f32 + 0.5 - (CX + 1.0);
        let dy = y as f32 + 0.5 - (CY - 6.0);
        // a soft cap worn aslant, drooping to the right
        let lean = dy - dx * 0.18;
        if lean > 0.5 || (dx / rx).powi(2) + (lean / 7.0).powi(2) > 1.0 {
            continue;
        }
        let band = lean > -1.6;
        let l = 0.6 - dx / rx * 0.35 + lean * 0.02;
        p.set(
            x,
            y,
            if band {
                tone(&ramp(0x3a2418ff), l, x, y)
            } else {
                tone(hat, l, x, y)
            },
            L::Hat,
        );
    }
    // a feather swept back from the band
    let (fx, fy) = (CX as i32 - 7, (CY - 7.0) as i32);
    for k in 0..9 {
        let x = fx - k;
        let y = fy - k / 2 - (k * k) / 14;
        p.set(x, y, trim[3 - (k % 2) as usize], L::Feature);
        p.set(x, y + 1, trim[1], L::Feature);
    }
}

/// skin just beneath hair or a hat lies in its shadow
fn shade_under(p: &mut Pic, skin: &Ramp) {
    let snap = p.l.clone();
    let at = |x: i32, y: i32| -> L {
        if Pic::inside(x, y) {
            snap[y as usize * FACE_W + x as usize]
        } else {
            L::Bg
        }
    };
    for (x, y) in Pic::each() {
        if at(x, y) == L::Skin && matches!(at(x, y - 1), L::Hair | L::Hat) {
            p.set(x, y, skin[0], L::Skin);
        }
    }
}

/// the dark line round the figure, as on the baked sprites
fn outline(p: &mut Pic) {
    let snap = p.l.clone();
    let at = |x: i32, y: i32| -> L {
        if Pic::inside(x, y) {
            snap[y as usize * FACE_W + x as usize]
        } else {
            L::Body
        }
    };
    for (x, y) in Pic::each() {
        if at(x, y) == L::Bg {
            continue;
        }
        if [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dx, dy)| at(x + dx, y + dy) == L::Bg)
        {
            let i = y as usize * FACE_W + x as usize;
            // the lit side's line is softer than the shadowed side's
            let base = if x < CX as i32 {
                [0.16, 0.1, 0.1]
            } else {
                [0.06, 0.04, 0.06]
            };
            p.c[i] = pack(mix(rgb(p.c[i]), base, 0.82));
        }
    }
}

/// a narrow bronze frame, lit on the top and left
fn frame(p: &mut Pic) {
    let (w, h) = (FACE_W as i32, FACE_H as i32);
    for (x, y) in Pic::each() {
        let d = x.min(y).min(w - 1 - x).min(h - 1 - y);
        let col = match d {
            0 => 0x0a0606ff,
            1 => {
                if x == 1 || y == 1 {
                    0xa88048ff
                } else {
                    0x4a3018ff
                }
            }
            2 => {
                if x == 2 || y == 2 {
                    0x6a4a24ff
                } else {
                    0x2a1a0cff
                }
            }
            3 => 0x0a0606ff,
            _ => continue,
        };
        p.set(x, y, col, L::Feature);
    }
}

/// Every portrait side by side, as RGBA bytes: (bytes, width, height).
pub fn bake_faces() -> (Vec<u8>, usize, usize) {
    let (w, h) = (FACE_W * FACES.len(), FACE_H);
    let mut rgba = vec![0u8; w * h * 4];
    for (k, name) in FACES.iter().enumerate() {
        let px = paint(name);
        for y in 0..FACE_H {
            for x in 0..FACE_W {
                let c = px[y * FACE_W + x];
                let i = (y * w + k * FACE_W + x) * 4;
                rgba[i..i + 4].copy_from_slice(&c.to_be_bytes());
            }
        }
    }
    (rgba, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_portrait_is_painted_and_framed() {
        let (rgba, w, h) = bake_faces();
        assert_eq!((w, h), (FACE_W * FACES.len(), FACE_H));
        for k in 0..FACES.len() {
            let px = |x: usize, y: usize| {
                let i = (y * w + k * FACE_W + x) * 4;
                [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
            };
            // opaque all over, the frame's corner dark
            assert!((0..FACE_H).all(|y| (0..FACE_W).all(|x| px(x, y)[3] == 255)));
            assert_eq!(px(0, 0), [10, 6, 6, 255]);
            // and someone in it: many colours in the middle, not a blank
            let mut seen = std::collections::HashSet::new();
            for y in 8..40 {
                for x in 8..32 {
                    seen.insert(px(x, y));
                }
            }
            assert!(seen.len() > 20, "{} has {} colours", FACES[k], seen.len());
        }
    }

    #[test]
    fn no_two_portraits_alike() {
        let all: Vec<Vec<u32>> = FACES.iter().map(|n| paint(n)).collect();
        for a in 0..all.len() {
            for b in a + 1..all.len() {
                let same = all[a].iter().zip(&all[b]).filter(|(x, y)| x == y).count();
                assert!(same < FACE_W * FACE_H / 2, "{} and {}", FACES[a], FACES[b]);
            }
        }
    }
}
