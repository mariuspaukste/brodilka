//! Isometric renderer. Produces a compact command buffer that the JS host
//! replays onto a 2D canvas (no wasm-bindgen needed).
use crate::bake::{self, Anim, Look, Weapon};
use crate::data::*;
use crate::game::*;
use crate::tex::*;
use crate::world::*;
use std::collections::{HashMap, VecDeque};

mod blast;
mod blaze;
mod bridge;
pub mod carriage;
mod castle;
mod decked;
mod desert;
mod dolgrim;
mod empire;
mod erg;
mod farms;
mod feast;
mod fetes;
mod gothic;
mod hill;
mod isles;
mod light;
mod march;
mod norse;
mod witches;
use witches::witch_dress;
pub use witches::{flyer_look, hut_look};
mod nyanza;
mod rooms;
mod see;
use light::{SMOKE_FIRE, SMOKE_FORGE, SMOKE_TORCH};
pub use see::{see, set_see, SEE_SIZES};
mod dom;
mod rounds;
mod snow;
mod south;
mod stairs;
mod streets;
mod thieves;
use streets::child_look;
mod studio;
mod terrace;
mod twister;
mod vela;
mod walls;
mod warm;
use south::southern;

/// The texture of a wall in this style.
fn wall_tex(style: u8) -> u32 {
    match style {
        2 | WALL_LONGHOUSE | WALL_RORBU => TEX_WOODWALL,
        WALL_HOWE => TEX_ASHLAR,
        WALL_CROOK => TEX_WOODWALL,
        WALL_BEEHIVE | WALL_THATCH => TEX_PLASTER,
        WALL_SALT => TEX_ASHLAR,
        WALL_REDROCK => TEX_SANDSTONE,
        3 => TEX_PLASTER,
        WALL_CASTLE | WALL_TOWER | WALL_ELVEN | WALL_MOONHALL | WALL_DWARF | WALL_DROWNED
        | WALL_DROWNED_LOW | WALL_GOTHIC | WALL_ABBEY => TEX_ASHLAR,
        WALL_FORT | WALL_BASTION | WALL_PALACE | WALL_TEMPLE | WALL_MANDAPA => TEX_SANDSTONE,
        WALL_HAVELI => TEX_LIMEWASH,
        WALL_TOWERHOUSE | WALL_MUDWALL | WALL_MUDTOWER | WALL_PAGODA => TEX_YSTONE,
        WALL_ROMAN | WALL_CHPALACE => TEX_PLASTER,
        WALL_MARBLE | WALL_ARENA | WALL_AQUEDUCT => TEX_MARBLE,
        WALL_ROMWALL | WALL_ROMTOWER => TEX_ROMBRICK,
        WALL_CHINA | WALL_JIANGNAN => TEX_LIMEWASH,
        WALL_MINNAN => TEX_ROMBRICK,
        WALL_TULOU => TEX_PLASTER,
        WALL_GREATWALL | WALL_GREATTOWER => TEX_GREYBRICK,
        WALL_VILLA | WALL_SHOP | WALL_VTOWER | WALL_VPALACE => TEX_STUCCO,
        _ => TEX_BRICK,
    }
}

/// A baked atlas the host has (or is about to get).
pub struct SpriteInfo {
    pub id: u32,
    pub last: f32,
    pub fw: usize,
    pub fh: usize,
    pub ax: f32,
    pub ay: f32,
    /// which of the rendered directions are baked (a bit each): the one the
    /// figure faced when first seen comes first, the rest follow
    pub dirs: u8,
    /// where each frame lies, once the finished atlas is packed
    /// (`bake::pack`); until then the frames stand in a grid
    pub cells: Vec<bake::Cell>,
}

impl SpriteInfo {
    /// Where frame `frame` lies in the atlas and how it hangs from the
    /// figure's feet: (x, y, width, height, anchor x, anchor y), as
    /// `Canvas::sprite_src` takes them; None if the frame is empty.
    pub fn cell(&self, frame: usize) -> Option<(u32, u32, usize, usize, f32, f32)> {
        if self.cells.is_empty() {
            return Some((
                ((frame % bake::COLS) * self.fw) as u32,
                ((frame / bake::COLS) * self.fh) as u32,
                self.fw,
                self.fh,
                self.ax,
                self.ay,
            ));
        }
        let c = self.cells.get(frame)?;
        if c.w == 0 {
            return None;
        }
        Some((
            c.sx as u32,
            c.sy as u32,
            c.w as usize,
            c.h as usize,
            self.ax - c.ox as f32,
            self.ay - c.oy as f32,
        ))
    }
}

/// A figure's atlas being baked: frames go direction by direction, the
/// first in the order being the way the figure faced when it was wanted.
/// Once that direction is done the atlas is handed over as it stands, so
/// the figure shows within a fifth of the time; the rest follows, and the
/// finished atlas (trimmed) replaces it.
pub struct BakeJob {
    pub key: u64,
    pub look: Look,
    pub atlas: bake::Atlas,
    pub done: usize,
    pub order: [usize; bake::RDIRS],
    /// the id it was handed over under, after its first direction
    pub id: Option<u32>,
}

/// Which land's things a sheet has.
#[derive(Clone, Copy, PartialEq)]
enum Things {
    China,
    Warm,
    /// Nyanza's beasts, and what stands about there
    Wilds,
    Road,
    Towns,
    /// the island that walks (`bake/hill.rs`)
    Hill,
    /// the revue's dancers, the Indian cities', or the elves'
    Revue(usize),
}
/// Baked character atlases: baked on first sight, handed to the host once,
/// dropped after a while off screen.
pub struct SpriteCache {
    pub ids: HashMap<u64, SpriteInfo>,
    pub pending: VecDeque<(u32, bake::Atlas)>,
    pub current: Option<(u32, bake::Atlas)>,
    pub evicted: VecDeque<u32>,
    pub next: u32,
    /// frames baked per game frame, shared by all jobs in progress
    pub budget: usize,
    /// and the milliseconds a game frame may spend baking them
    pub bake_ms: f64,
    pub jobs: Vec<BakeJob>,
    /// the shared atlas of baked props (furniture, trees, mushrooms...)
    pub props: Option<u32>,
    /// China's two sheets (`bake/china.rs`)
    china: Option<(u32, u32)>,
    /// and those of these being baked, a few pictures a frame
    sheets: Vec<(Things, Vec<bake::china::Sheet>)>,
    warm: Option<(u32, u32)>,
    /// Nyanza's: its beasts and small things, and the great ones
    wilds: Option<(u32, u32)>,
    /// the North's wagons (`bake/road.rs`)
    road: Option<u32>,
    /// what founded towns have built themselves (`bake/towns.rs`), baked once
    /// some of it has been in view and could not be drawn
    pub(super) towns: Option<u32>,
    pub(super) hill: Option<u32>,
    pub(super) towns_asked: std::cell::Cell<bool>,
    /// something of China's, the warm lands' or Nyanza's was to be drawn (it
    /// may stand anywhere, set down in the studio), and its sheet is not here
    pub(super) sheet_asked: std::cell::Cell<[bool; 3]>,
    /// the dancers of the Scarlet Parrot (`bake/revue.rs`)
    pub(super) revue: [Option<u32>; 3],
    /// the great trees' atlas, baked the first time one is in view
    pub great: Option<u32>,
    /// the steam carriages' atlases (`render/carriage.rs`)
    pub cars: carriage::CarSprites,
    /// figures handed over only when whole, not first in one direction
    /// (behind the loading screen nobody sees them meanwhile)
    pub whole: bool,
    /// what each figure was last drawn as, by entity id: shown while a new
    /// look of it (fresh armour, a lantern lit) is still being baked
    pub shown: std::cell::RefCell<HashMap<u32, Look>>,
}
impl Default for SpriteCache {
    fn default() -> Self {
        SpriteCache {
            ids: HashMap::new(),
            pending: VecDeque::new(),
            current: None,
            evicted: VecDeque::new(),
            next: 1,
            budget: 24,
            bake_ms: 5.0,
            jobs: vec![],
            props: None,
            china: None,
            sheets: vec![],
            warm: None,
            wilds: None,
            road: None,
            towns: None,
            hill: None,
            towns_asked: Default::default(),
            sheet_asked: Default::default(),
            revue: [None; 3],
            great: None,
            cars: Default::default(),
            whole: false,
            shown: Default::default(),
        }
    }
}

/// The ground (terrain, borders, rock faces) is the same every frame, but
/// zoomed out it is thousands of textured polygons, which the host's canvas
/// fills slowly. So it is drawn once into square chunks of art pixels that the
/// host keeps as canvases, and each frame only puts those down. Water is left
/// as holes in the chunks and drawn live underneath, so it still flows.
pub struct GroundCache {
    pub enabled: bool,
    /// roofs drawn once and kept (see `RoofCache`)
    pub roof_cache: bool,
    /// (zoom, pix, realm, season) the chunks were drawn at; any change
    /// redraws them all
    key: (u32, u32, u8, u8),
    /// chunk (column, row) -> (host id, frame last on screen)
    chunks: HashMap<(i32, i32), (u32, u32)>,
    frame: u32,
    /// frame the zoom last changed on
    zoomed: u32,
    /// tiles whose ground changed: their chunks are drawn again
    stale: Vec<(i32, i32)>,
    /// the houses changed: their roofs are drawn again
    stale_roofs: bool,
    /// roofs drawn once into host canvases (see `roof_cached`)
    roofs: std::cell::RefCell<RoofCache>,
}
/// A town's roofs are the heaviest thing on screen: every course of every
/// face is drawn tile by tile, a few thousand polygons and lines a roof,
/// most of a frame's draw buffer. They don't change while you look at them,
/// so each is drawn once into a canvas the host keeps, like the ground's
/// chunks, and only put down after; its chimney smoke is still drawn live.
#[derive(Default)]
struct RoofCache {
    /// whether roofs come from the cache this frame (not mid-pinch)
    on: bool,
    /// roofs drawn into the cache so far this frame
    built: usize,
    frame: u32,
    /// building (x, y, w, h, style, storeys, vendor) -> its canvas
    map: HashMap<(i32, i32, i32, i32, u8, u8, usize), RoofImg>,
}
#[derive(Clone)]
struct RoofImg {
    /// host canvas id
    id: u32,
    /// its top-left corner, in art pixels of the world
    gx: f32,
    gy: f32,
    /// its size, in art pixels
    w: f32,
    h: f32,
    /// its outline (the hull of its faces), in art pixels of the world:
    /// what it covers, for the circle of transparency (`render/see.rs`)
    hull: std::rc::Rc<[(f32, f32)]>,
    /// frame it was last put down on
    last: u32,
}
#[cfg(test)]
thread_local! {
    /// the houses whose roofs a frame drew (`roof` called), for the tests
    static ROOFS_DRAWN: std::cell::RefCell<Vec<(i32, i32)>> = const { std::cell::RefCell::new(vec![]) };
}
/// What the hour leaves of the light, as the colour the world is seen in
/// where no lamp reaches: white by day, the night's own `deep` colour at the
/// dead of it (`night` 1), and between the two the dusk's or the dawn's
/// `tint`, as bright as it goes.
pub(crate) fn night_light(night: f32, tint: u32, deep: u32) -> u32 {
    let ch = |s: u32| (tint >> s) & 255;
    let top = ch(24).max(ch(16)).max(ch(8)).max(1) as f32;
    let hue = mix(shade(tint, 235.0 / top) | 255, deep, night);
    mix(0xffffffff, hue, night)
}

/// Is (x, y) inside the polygon `p` (its corners in order round it)?
fn inside_poly(p: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut odd = false;
    let n = p.len();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + n - 1) % n]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
    }
    odd
}

/// How strongly each of `n` bands of a light's pool cuts the dark, from
/// the rim inward (each band an ellipse inside the last, cutting what it
/// covers by its share): the dark left over the pool eases from all of it
/// at the rim down to `keep` at the heart along a soft curve, so no step,
/// least of all the first, stands out as a ring.
pub(crate) fn pool_bands(n: usize, keep: f32) -> Vec<f32> {
    // (a smoothstep: flat at the rim, so the light comes up out of the
    // dark without an edge, and flat at the heart)
    let left = |f: f32| {
        let f = f.clamp(0.0, 1.0);
        keep + (1.0 - keep) * f * f * (3.0 - 2.0 * f)
    };
    let mut prev = 1.0;
    (0..n)
        .map(|k| {
            // the dark left in band k: at the middle of the band
            let f = 1.0 - (k as f32 + 0.5) / n as f32;
            let now = left(f);
            let a = 1.0 - now / prev;
            prev = now;
            a
        })
        .collect()
}

thread_local! {
    /// the host canvas of the layer `unroofed_begin` opens
    static UNROOFED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// this frame's lights from this one on are up in the air (spells,
    /// bolts, blasts, flames), not down among the houses: they light roofs
    pub(crate) static AIR_FROM: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
}

/// Of this frame's lights, how many are on the ground (the rest up in the
/// air: `AIR_FROM`).
pub(crate) fn ground_lights(n: usize) -> usize {
    AIR_FROM.with(|a| a.get()).min(n)
}
/// rows below the last one drawn from which a house's roof (with its walls
/// beneath, a tower or a spire) may still reach up into view
const ROOF_REACH: i32 = 14;
/// roofs a frame may draw into the cache; the rest are drawn live till a
/// later frame
const ROOF_BUILDS: usize = 2;
/// frames a cached roof is kept after it was last on screen
const ROOF_KEEP: u32 = 180;
impl GroundCache {
    /// Mark the chunks over these tiles to be drawn again.
    pub fn stale_tiles(&mut self, tiles: &[(i32, i32)]) {
        self.stale.extend_from_slice(tiles);
    }
    /// Mark every roof to be drawn again.
    pub fn stale_roofs(&mut self) {
        self.stale_roofs = true;
    }
}
impl Default for GroundCache {
    fn default() -> Self {
        GroundCache {
            enabled: true,
            roof_cache: true,
            key: (0, 0, 0, 0),
            chunks: HashMap::new(),
            frame: 0,
            zoomed: 0,
            stale: vec![],
            stale_roofs: false,
            roofs: Default::default(),
        }
    }
}
/// side of a ground chunk, in art pixels
const CHUNK: i32 = 256;
/// chunks a frame may draw ahead of need, just outside the screen
const CHUNK_AHEAD: usize = 1;
/// chunks a frame may draw while it still draws the ground the slow way
const CHUNK_FILL: usize = 1;
/// frames the zoom must hold still before chunks are drawn at it: while a
/// pinch is going on they'd be thrown away every frame
const CHUNK_SETTLE: u32 = 10;
/// Host canvas ids for chunks, unique even across a new game.
fn chunk_id() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
const BG: u32 = 0x1d3a57ff;
/// the Shadow's colour over the land: a bruised violet-black
const GLOOM: u32 = 0x160b20ff;

fn weapon_of(id: Option<&str>) -> Weapon {
    match id {
        Some("dagger") | Some("katana") | Some("broadsword") | Some("longsword")
        | Some("mythrilsword") | Some("moonblade") | Some("jian") => Weapon::Sword,
        Some("trident") => Weapon::Halberd,
        Some("hatchet") | Some("greataxe") => Weapon::Axe,
        Some("mace") | Some("warhammer") => Weapon::Mace,
        Some("pickaxe") => Weapon::Pick,
        Some("bow") | Some("longbow") => Weapon::Bow,
        _ => Weapon::None,
    }
}

#[derive(Default)]
pub struct Canvas {
    pub cmd: Vec<u32>,
    pub strs: Vec<u8>,
    /// width of ink borders in CSS px (one "art pixel")
    pub ink: f32,
    /// see-through things are drawn without ink lines, or they leave a wireframe
    pub mute_ink: bool,
    /// the last cut of the circle of transparency (`render/see.rs`)
    pub lens: Lens,
}
/// Where the last cut ended (its op 25), while the next may still be joined
/// to it, and how far what came after has been looked over.
#[derive(Clone, Copy, Default)]
pub struct Lens {
    pub end: Option<usize>,
    pub seen: usize,
}

/// Words that follow op code `op` in the command buffer (`next` is the word
/// after the op code: a polygon's point count).
fn op_len(op: u32, next: u32) -> usize {
    match op {
        3 | 4 => 1 + next as usize * 2,
        17 => 0,
        1 | 9 | 19 | 20 => 1,
        2 | 13 => 2,
        16 | 18 => 3,
        5 | 6 | 7 | 11 | 12 => 4,
        23 => 5,
        24 => 8,
        10 => 6,
        8 | 14 => 7,
        15 => 10,
        22 => 11,
        21 => 13,
        _ => 0,
    }
}

impl Canvas {
    pub fn clear(&mut self) {
        self.cmd.clear();
        self.strs.clear();
        self.lens = Lens::default();
    }
    /// The box (x0, y0, x1, y1) its drawing covers, with room for its
    /// strokes and ink; None when it draws nothing.
    pub fn bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let u = &self.cmd;
        let g = |k: usize| f32::from_bits(u[k]);
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut add = |x: f32, y: f32, r: f32, s: f32| {
            x0 = x0.min(x - r);
            x1 = x1.max(x + r);
            y0 = y0.min(y - s);
            y1 = y1.max(y + s);
        };
        let mut pad: f32 = 0.0;
        let mut i = 0;
        while i < u.len() {
            let op = u[i];
            let a = i + 1;
            let n = op_len(op, u.get(a).copied().unwrap_or(0));
            match op {
                2 => pad = pad.max(g(a + 1)),
                13 => pad = pad.max(g(a + 1)),
                3 | 4 => {
                    for j in 0..u[a] as usize {
                        add(g(a + 1 + j * 2), g(a + 2 + j * 2), 0.0, 0.0);
                    }
                }
                5 | 11 | 23 => add(g(a), g(a + 1), g(a + 2), g(a + 3)),
                6 => {
                    add(g(a), g(a + 1), 0.0, 0.0);
                    add(g(a) + g(a + 2), g(a + 1) + g(a + 3), 0.0, 0.0);
                }
                7 => {
                    add(g(a), g(a + 1), 0.0, 0.0);
                    add(g(a + 2), g(a + 3), 0.0, 0.0);
                }
                12 => add(g(a), g(a + 1), g(a + 2), g(a + 2)),
                8 => add(g(a), g(a + 1), g(a + 2) * 8.0, g(a + 2)),
                _ => {}
            }
            i = a + n;
        }
        (x0 <= x1).then_some((x0 - pad, y0 - pad, x1 + pad, y1 + pad))
    }
    /// Append `src`'s commands, moved by (dx, dy).
    pub fn append_shifted(&mut self, src: &Canvas, dx: f32, dy: f32) {
        let base = self.cmd.len();
        let soff = self.strs.len() as u32;
        self.cmd.extend_from_slice(&src.cmd);
        self.strs.extend_from_slice(&src.strs);
        let u = &mut self.cmd;
        let mv = |u: &mut Vec<u32>, k: usize, d: f32| u[k] = (f32::from_bits(u[k]) + d).to_bits();
        let mut i = base;
        while i < u.len() {
            let op = u[i];
            let a = i + 1;
            let n = op_len(op, u.get(a).copied().unwrap_or(0));
            match op {
                3 | 4 => {
                    for j in 0..u[a] as usize {
                        mv(u, a + 1 + j * 2, dx);
                        mv(u, a + 2 + j * 2, dy);
                    }
                }
                5 | 6 | 7 | 10 | 11 | 12 | 23 | 24 | 8 => {
                    mv(u, a, dx);
                    mv(u, a + 1, dy);
                    if op == 7 {
                        mv(u, a + 2, dx);
                        mv(u, a + 3, dy);
                    }
                    if op == 8 {
                        u[a + 4] += soff;
                    }
                }
                // a pattern's own offset moves with what it fills
                14 => {
                    mv(u, a + 5, dx);
                    mv(u, a + 6, dy);
                }
                15 | 21 | 22 => {
                    mv(u, a + 6, dx);
                    mv(u, a + 7, dy);
                }
                18 => {
                    mv(u, a + 1, dx);
                    mv(u, a + 2, dy);
                }
                _ => {}
            }
            i = a + n;
        }
    }
    #[inline]
    fn f(&mut self, v: f32) {
        self.cmd.push(v.to_bits());
    }
    pub fn fill(&mut self, c: u32) {
        self.cmd.push(1);
        self.cmd.push(c);
    }
    pub fn stroke(&mut self, c: u32, w: f32) {
        self.cmd.push(2);
        self.cmd.push(c);
        self.f(w);
    }
    pub fn poly(&mut self, p: &[(f32, f32)]) {
        self.cmd.push(3);
        self.cmd.push(p.len() as u32);
        for &(x, y) in p {
            self.f(x);
            self.f(y);
        }
    }
    pub fn poly_s(&mut self, p: &[(f32, f32)]) {
        self.cmd.push(4);
        self.cmd.push(p.len() as u32);
        for &(x, y) in p {
            self.f(x);
            self.f(y);
        }
    }
    pub fn ell(&mut self, x: f32, y: f32, rx: f32, ry: f32) {
        self.cmd.push(5);
        self.f(x);
        self.f(y);
        self.f(rx.max(0.1));
        self.f(ry.max(0.1));
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.cmd.push(6);
        self.f(x);
        self.f(y);
        self.f(w);
        self.f(h);
    }
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.cmd.push(7);
        self.f(x1);
        self.f(y1);
        self.f(x2);
        self.f(y2);
    }
    /// align: 0 centre, 1 left
    pub fn text(&mut self, x: f32, y: f32, size: f32, align: u32, s: &str, outline: u32) {
        // the world's pixel font has printable ASCII only
        let s = crate::pack::ascii_fold(s);
        let off = self.strs.len() as u32;
        self.strs.extend_from_slice(s.as_bytes());
        self.cmd.push(8);
        self.f(x);
        self.f(y);
        self.f(size);
        self.cmd.push(align);
        self.cmd.push(off);
        self.cmd.push(s.len() as u32);
        self.cmd.push(outline);
    }
    /// a line with a dark ink border, for limbs and weapons
    pub fn ink_line(&mut self, a: (f32, f32), b: (f32, f32), col: u32, w: f32) {
        self.stroke(INK, w + 2.0 * self.ink.max(1.0));
        self.line(a.0, a.1, b.0, b.1);
        self.stroke(col, w);
        self.line(a.0, a.1, b.0, b.1);
    }
    pub fn alpha(&mut self, a: f32) {
        self.cmd.push(9);
        self.f(a);
    }
    pub fn dark(&mut self, x: f32, y: f32, r0: f32, r1: f32, a: f32, c: u32) {
        self.cmd.push(10);
        self.f(x);
        self.f(y);
        self.f(r0);
        self.f(r1);
        self.f(a);
        self.cmd.push(c);
    }
    pub fn ell_s(&mut self, x: f32, y: f32, rx: f32, ry: f32) {
        self.cmd.push(11);
        self.f(x);
        self.f(y);
        self.f(rx.max(0.1));
        self.f(ry.max(0.1));
    }
    /// While width > 0, every fill (poly/ellipse/rect) also gets an ink outline.
    pub fn outline(&mut self, c: u32, w: f32) {
        self.cmd.push(13);
        self.cmd.push(if self.mute_ink { 0 } else { c });
        self.f(if self.mute_ink { 0.0 } else { w });
    }
    /// a frame from a baked sprite atlas, anchored at the figure's feet
    #[allow(clippy::too_many_arguments)]
    /// a frame drawn leaning: its top pushed sideways by `skew` (screen
    /// pixels across per pixel up), its feet still (a tree in the wind)
    #[allow(clippy::too_many_arguments)]
    pub fn sprite_lean(
        &mut self,
        id: u32,
        frame: usize,
        fw: usize,
        fh: usize,
        ax: f32,
        ay: f32,
        x: f32,
        y: f32,
        scale: f32,
        flags: u32,
        skew: f32,
    ) {
        self.cmd.push(22);
        self.cmd.push(id);
        self.cmd.push(grid_src(frame, fw, fh));
        self.cmd.push(fw as u32);
        self.cmd.push(fh as u32);
        self.f(ax);
        self.f(ay);
        self.f(x);
        self.f(y);
        self.f(scale);
        self.cmd.push(flags);
        self.f(skew);
    }
    /// Frame `frame` of an atlas laid out as a grid of `fw` x `fh` frames.
    pub fn sprite(
        &mut self,
        id: u32,
        frame: usize,
        fw: usize,
        fh: usize,
        ax: f32,
        ay: f32,
        x: f32,
        y: f32,
        scale: f32,
        flags: u32,
    ) {
        let (sx, sy) = ((frame % bake::COLS) * fw, (frame / bake::COLS) * fh);
        self.sprite_src(id, sx as u32, sy as u32, fw, fh, ax, ay, x, y, scale, flags);
    }
    /// The `fw` x `fh` piece of an atlas at (sx, sy), its feet at (ax, ay)
    /// in it, drawn with them at (x, y). (The host takes the piece's place
    /// as one number, x in the low 16 bits and y in the high.)
    #[allow(clippy::too_many_arguments)]
    pub fn sprite_src(
        &mut self,
        id: u32,
        sx: u32,
        sy: u32,
        fw: usize,
        fh: usize,
        ax: f32,
        ay: f32,
        x: f32,
        y: f32,
        scale: f32,
        flags: u32,
    ) {
        self.cmd.push(15);
        self.cmd.push(id);
        self.cmd.push(sx | (sy << 16));
        self.cmd.push(fw as u32);
        self.cmd.push(fh as u32);
        self.f(ax);
        self.f(ay);
        self.f(x);
        self.f(y);
        self.f(scale);
        self.cmd.push(flags);
    }
    /// fill with texture `tex`, mapped by the affine matrix (a b c d e f)
    #[allow(clippy::too_many_arguments)]
    pub fn pattern(&mut self, tex: u32, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) {
        self.cmd.push(14);
        self.cmd.push(tex);
        for v in [a, b, c, d, e, f] {
            self.f(v);
        }
    }
    /// start drawing into the host's chunk canvas `id` (w x h art pixels);
    /// coordinates are CSS pixels from its top-left corner
    pub fn chunk_begin(&mut self, id: u32, w: u32, h: u32) {
        self.cmd.extend_from_slice(&[16, id, w, h]);
    }
    pub fn chunk_end(&mut self) {
        self.cmd.push(17);
    }
    /// put chunk `id` down with its top-left at x,y
    pub fn chunk_draw(&mut self, id: u32, x: f32, y: f32) {
        self.cmd.push(18);
        self.cmd.push(id);
        self.f(x);
        self.f(y);
    }
    pub fn chunk_free(&mut self, id: u32) {
        self.cmd.push(19);
        self.cmd.push(id);
    }
    /// while on, fills cut holes instead of painting
    pub fn erase(&mut self, on: bool) {
        self.cmd.push(20);
        self.cmd.push(on as u32);
    }
    /// What is drawn from here on adds its light to what lies beneath (as
    /// the glows do), or, off, lays over it as usual.
    pub fn additive(&mut self, on: bool) {
        self.cmd.push(20);
        self.cmd.push(if on { 2 } else { 0 });
    }
    /// What is drawn from here on tints what lies beneath with its colour
    /// (multiplies), or, off, lays over it as usual.
    pub fn multiply(&mut self, on: bool) {
        self.cmd.push(20);
        self.cmd.push(if on { 3 } else { 0 });
    }
    /// a sprite's shadow: the frame `sp` (as `sprite` wrote it) drawn as a
    /// flat silhouette from its feet, each unit of height laid `shx`, `shy`
    /// across the ground, at strength `a`
    pub fn shadow_sprite(&mut self, sp: &[u32; 10], shx: f32, shy: f32, a: f32) {
        self.cmd.push(21);
        self.cmd.extend_from_slice(sp);
        self.f(shx);
        self.f(shy);
        self.f(a);
    }
    pub fn glow(&mut self, x: f32, y: f32, r: f32, c: u32) {
        self.cmd.push(12);
        self.f(x);
        self.f(y);
        self.f(r);
        self.cmd.push(c);
    }
    /// The circle of transparency (`render/see.rs`): what is drawn after op
    /// 24 (x, y, r of the circle, the strength inside it, and the box
    /// x0 y0 x1 y1 of the first of it) until `lens_end` stands whole outside
    /// the circle and at that strength inside it. (Op 26 is nothing: where
    /// one cut ended before it was joined to the next.)
    pub fn lens_end(&mut self) {
        self.lens = Lens {
            end: Some(self.cmd.len()),
            seen: self.cmd.len() + 1,
        };
        self.cmd.push(25);
    }
    /// A soft-edged ellipse of colour `c` (its alpha at the middle), thinning
    /// away to nothing at its rim: a bank of mist, a pall of smoke.
    pub fn haze(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
        self.cmd.push(23);
        self.f(x);
        self.f(y);
        self.f(rx);
        self.f(ry);
        self.cmd.push(c);
    }
}

pub fn shade(c: u32, f: f32) -> u32 {
    let r = (((c >> 24) & 255) as f32 * f).clamp(0.0, 255.0) as u32;
    let g = (((c >> 16) & 255) as f32 * f).clamp(0.0, 255.0) as u32;
    let b = (((c >> 8) & 255) as f32 * f).clamp(0.0, 255.0) as u32;
    (r << 24) | (g << 16) | (b << 8) | (c & 255)
}
fn fi32(i: i32) -> f32 {
    i as f32
}
pub fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |c: u32, sh: u32| ((c >> sh) & 255) as f32;
    let m = |sh: u32| ((ch(a, sh) * (1.0 - k) + ch(b, sh) * k).clamp(0.0, 255.0) as u32) << sh;
    m(24) | m(16) | m(8) | (a & 255)
}
pub fn h2(x: i32, y: i32, k: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d)
        ^ (y as u32).wrapping_mul(0x1656_67b1)
        ^ (k as u32).wrapping_mul(0x9e37_79b9);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65536.0
}
pub fn with_a(c: u32, a: f32) -> u32 {
    (c & 0xffffff00) | ((a.clamp(0.0, 1.0) * 255.0) as u32)
}

impl Game {
    /// The season on a tile, 0 spring to 3 winter: only the North turns
    /// through the year so; the tropics have their rains, the desert none,
    /// and the Void and the deeps under the ground no seasons at all (None).
    pub(crate) fn season_at(&self, x: i32, y: i32) -> Option<u8> {
        let now = || self.sim.season_ix(crate::sim::Sim::day(self.time));
        match self.map.realm(x, y) {
            crate::world::R_NORTH => Some(now()),
            // Hrimland has a summer, in its valleys, and then has none
            crate::world::R_NORSE => Some(match now() {
                1 if !self.map.ever_snow(x, y) => 0,
                _ => 3,
            }),
            _ => None,
        }
    }
    /// The season's grass on a tile (turf roofs as well as the ground).
    fn grass_tex(&self, x: i32, y: i32) -> u32 {
        match self.season_at(x, y) {
            Some(0) => TEX_GRASS_SPRING,
            Some(2) => TEX_GRASS_AUTUMN,
            Some(3) => TEX_SNOW,
            _ => TEX_GRASS,
        }
    }
    /// The ground's texture on a tile: the tropics have their own, and the
    /// North's grass and earth follow the season.
    fn ground_tex(&self, x: i32, y: i32, t: u8) -> u32 {
        if t == T_BRIDGE {
            return self.deck_tex(x, y);
        }
        // a field's furrows
        if t == T_DIRT && self.map.obj(x, y) == O_CROP {
            return TEX_FIELD;
        }
        // (nobody laid a floor in a howe)
        if t == T_FLOOR && self.map.in_howes(x, y) {
            return TEX_HAMADA;
        }
        match (t, self.season_at(x, y)) {
            (T_GRASS, Some(_)) => return self.grass_tex(x, y),
            (T_DIRT, Some(3)) => return TEX_SNOWDIRT,
            _ => {}
        }
        // Velaquara: its lawns and shell paths, its three pavings, its
        // tiled floors; the beach as the land's; and in the Sunken Ward the
        // old plain flags, mud and sand the sea left
        if self.map.in_sunken(x, y) {
            return tex_of(t);
        }
        if self.map.in_vela(x, y) {
            match t {
                T_GRASS => return TEX_VLAWN,
                T_SAND if y < crate::world::vela::BEACH_Y0 => return TEX_SHELL,
                T_FLOOR => return TEX_VFLOOR,
                T_COBBLE => {
                    return match self.map.vela_pave(x, y) {
                        1 => TEX_VQUAY,
                        2 => TEX_VSETT,
                        _ => TEX_VWAVE,
                    }
                }
                _ => {}
            }
        }
        // the empires: Rome's dry grass and pale paving, China's green
        if self.map.roman(x, y) {
            match t {
                T_GRASS => return TEX_GRASS_DRY,
                T_COBBLE => return TEX_RFLAG,
                _ => {}
            }
        }
        if self.map.chinese(x, y) {
            match t {
                // the steppe's grass is dry, the Gobi's sand is in dunes
                T_GRASS if y < 950 => return TEX_GRASS_DRY,
                T_GRASS => return TEX_GRASS_LUSH,
                T_SAND if self.map.in_gobi(x, y) => return TEX_DUNE,
                _ => {}
            }
        }
        if self.map.in_nyanza(x, y) {
            match t {
                T_GRASS if self.map.nyanza_jungle(x, y) => return TEX_JUNGLE,
                T_GRASS => return TEX_GRASS_DRY,
                T_DIRT => return TEX_LATERITE,
                _ => {}
            }
        }
        if self.map.in_erg(x, y) && self.map.on_salt(x, y) {
            match t {
                T_SAND => return TEX_SNOW,
                T_DIRT => return TEX_SNOWDIRT,
                T_COBBLE => return TEX_RFLAG,
                _ => {}
            }
        }
        if self.map.in_isles(x, y) {
            match (t, self.map.isle_part(x, y)) {
                (T_FLOOR, 1) => return TEX_MARBLE,
                (T_COBBLE, 1) => return TEX_RFLAG,
                (T_GRASS, 0) => return TEX_GRASS_DRY,
                _ => {}
            }
        }
        if self.map.in_march(x, y) {
            match (t, self.map.march_part(x, y)) {
                (T_GRASS, 1) => return TEX_GRASS_DRY,
                (T_GRASS, 2) => return TEX_JUNGLE,
                (T_DIRT, 0) => return tex_of(t),
                (T_DIRT, _) => return TEX_LATERITE,
                (T_COBBLE, 1) => return TEX_REDFLAG,
                _ => {}
            }
        }
        if t == T_COBBLE && self.map.in_tomb(x, y) {
            return TEX_DFLAG;
        }
        if self.map.in_desert(x, y) {
            match t {
                T_SAND => return TEX_DUNE,
                T_DIRT => return TEX_HAMADA,
                T_COBBLE => return TEX_DFLAG,
                // the oasis's green
                T_GRASS => return TEX_JUNGLE,
                _ => {}
            }
        }
        if self.map.tropic(x, y) {
            match t {
                T_GRASS => return TEX_JUNGLE,
                T_DIRT => return TEX_LATERITE,
                T_COBBLE if self.map.in_raj(x, y) => return TEX_REDFLAG,
                _ => {}
            }
        }
        tex_of(t)
    }
    /// which ground spills over which at borders: jungle over plain grass
    fn prio_at(&self, x: i32, y: i32) -> i32 {
        let t = self.map.tile(x, y);
        if t == T_GRASS
            && (self.map.tropic(x, y)
                || self.map.in_desert(x, y)
                || y >= crate::world::empires::EMP_Y0 - 2)
        {
            5
        } else {
            prio(t)
        }
    }
}

fn tex_of(t: u8) -> u32 {
    match t {
        T_WATER => TEX_WATER,
        T_SAND => TEX_SAND,
        T_DIRT => TEX_DIRT,
        T_COBBLE => TEX_FLAG,
        T_FLOOR => TEX_FLOOR,
        T_MOUNT => TEX_ROCK,
        T_BRIDGE => TEX_BRIDGE,
        T_CAVE => TEX_CAVE,
        T_ASTRAL => TEX_ASTRAL,
        _ => TEX_GRASS,
    }
}
/// which terrain spills over which at borders
fn prio(t: u8) -> i32 {
    match t {
        T_WATER | T_VOID => 0,
        T_CAVE => 1,
        T_SAND => 2,
        T_DIRT => 3,
        T_GRASS => 4,
        _ => 10,
    }
}

#[allow(dead_code)]
fn tile_color(t: u8) -> u32 {
    match t {
        T_WATER => 0x101a3cff,
        T_SAND => 0x7a6a4cff,
        T_GRASS => 0x434826ff,
        T_DIRT => 0x58402eff,
        T_COBBLE => 0x5a5856ff,
        T_FLOOR => 0x583a22ff,
        T_MOUNT => 0x5e5650ff,
        T_BRIDGE => 0x4a321eff,
        T_CAVE => 0x221a16ff,
        T_ASTRAL => 0x5a5470ff,
        _ => 0x000000ff,
    }
}

const INK: u32 = 0x120c08ff;
/// screen pixels per ground level at zoom 1
pub const LH: f32 = 20.0;
/// how far the player's lantern throws its light, in pixels at zoom 1
const LANTERN_R: f32 = 95.0;
/// Heights drawn by hand, scaled to the baked sprites' steeper camera
/// (0.8 / ASPECT per metre instead of the plain 2:1 view's 0.866).
pub const ZS: f32 = 0.77;
/// a storey of a house, in pixels at zoom 1 (a house wall's height)
pub const STOREY_PX: f32 = 38.0 * 1.2 * ZS;
/// a storey, in ground levels (`LH`)
pub const STOREY: f32 = STOREY_PX / LH;

/// Small helper for drawing in "model units" around a screen anchor.
struct P {
    x: f32,
    y: f32,
    s: f32,
    f: f32,
}
impl P {
    #[inline]
    fn at(&self, dx: f32, dy: f32) -> (f32, f32) {
        (self.x + dx * self.f * self.s, self.y + dy * self.s)
    }
}

struct Hum {
    skin: u32,
    body: u32,
    legs: u32,
    robe: bool,
    hair: Option<u32>,
    long_hair: bool,
    helm: Option<u32>,
    hat: Option<u32>,
    weapon: u8,
    shield: Option<u32>,
    heads: u8,
    skull: bool,
    eyes: Option<u32>,
}
const HUM: Hum = Hum {
    skin: 0xe8b890ff,
    body: 0xb09070ff,
    legs: 0x4a3a2aff,
    robe: false,
    hair: None,
    long_hair: false,
    helm: None,
    hat: None,
    weapon: 0,
    shield: None,
    heads: 1,
    skull: false,
    eyes: None,
};

impl Game {
    pub fn render(&mut self) {
        self.prebake();
        let mut c = std::mem::take(&mut self.cmds);
        c.clear();
        c.ink = self.pix.max(1.0);
        // the view moves in whole art pixels, so the ground chunks fit together
        // exactly; the camera itself keeps its smooth position
        let (camx, camy) = (self.camx, self.camy);
        let a = self.zoom / self.pix;
        let (hw, hh) = (self.w / (2.0 * self.pix), self.h / (2.0 * self.pix));
        // (the camera's own art pixel is rounded, and the screen's middle
        // apart: so whatever the camera rests on, the player when it
        // follows them, keeps one pixel of the screen as it moves, rather
        // than shivering by one as the two roundings fall differently)
        self.camx = ((self.camx * a).round() - hw.round() + hw) / a;
        self.camy = ((self.camy * a).round() - hh.round() + hh) / a;
        // a heavy blow on the player shakes the view, by whole art pixels
        if self.shake > 0.0 {
            let amp = (self.shake * 2.5).round();
            let (sx, sy) = (
                ((self.clock * 83.0).sin() * amp).round(),
                ((self.clock * 61.0).cos() * amp * 0.6).round(),
            );
            self.camx += sx / a;
            self.camy += sy / a;
        }
        let chunks = self.ground_chunks(&mut c);
        self.draw(&mut c, chunks.as_deref());
        self.draw_crow(&mut c);
        // asleep, the dark closes over the screen (`game/night.rs`)
        let shade = self.sleep_shade();
        if shade > 0.0 {
            c.alpha(shade);
            c.fill(0x05040aff);
            c.rect(0.0, 0.0, self.w, self.h);
            c.alpha(1.0);
        }
        self.camx = camx;
        self.camy = camy;
        self.cmds = c;
    }

    /// The crow on its way across the view (`game/crow.rs`), and its shadow.
    fn draw_crow(&self, c: &mut Canvas) {
        let Some(t) = self.crow_wing() else { return };
        let way = if self.cam_target().0 < self.camx {
            -1.0
        } else {
            1.0
        };
        let p = self.pix.max(1.0);
        // (down is quicker than up)
        let beat = (t * 13.0 + 0.5 * (t * 13.0).sin()).sin();
        let (x, y) = (self.w / 2.0, self.h * 0.36 - beat * 2.5 * p);
        c.alpha(0.3);
        c.fill(0x08060cff);
        c.ell(x, self.h * 0.4 + 26.0 * self.zoom, 11.0 * p, 3.5 * p);
        c.alpha(1.0);
        let at = |v: &[(f32, f32)], dx: f32, dy: f32, k: f32| -> Vec<(f32, f32)> {
            (v.iter())
                .map(|&(a, b)| (x + way * (a + dx) * p, y + (b * k + dy) * p))
                .collect()
        };
        // a wing, from where it grows to the tips of its feathers
        let wing = [
            (5.0, 0.0),
            (3.0, -9.0),
            (-3.0, -17.0),
            (-6.0, -18.0),
            (-6.5, -14.5),
            (-9.5, -15.0),
            (-9.0, -11.5),
            (-12.0, -11.0),
            (-10.0, -7.0),
            (-12.0, -5.0),
            (-6.0, 0.0),
        ];
        c.fill(0x2c2a3aff);
        c.poly(&at(&wing, 3.0, -2.0, beat * 0.9));
        c.fill(0x16141eff);
        let body = [
            (-19.0, 0.0),
            (-18.0, 4.0),
            (-9.0, 3.0),
            (-2.0, 4.0),
            (6.0, 3.0),
            (11.0, 1.0),
            (13.0, -2.0),
            (11.0, -5.0),
            (7.0, -4.0),
            (0.0, -3.0),
            (-9.0, 0.0),
        ];
        c.poly(&at(&body, 0.0, 0.0, 1.0));
        c.fill(0x5c5460ff);
        c.poly(&at(&[(12.0, -4.0), (18.0, -1.0), (12.0, 0.0)], 0.0, 0.0, 1.0));
        c.fill(0x1e1c2aff);
        c.poly(&at(&wing, 0.0, -1.0, beat));
        c.fill(0xe0d090ff);
        c.rect(x + way * 10.0 * p, y - 3.5 * p, p, p);
    }

    /// Bring the ground chunks on screen up to date, drawing any that are
    /// missing, and say where each goes. None when the cache is off.
    fn ground_chunks(&mut self, c: &mut Canvas) -> Option<Vec<(u32, f32, f32)>> {
        self.ground.frame = self.ground.frame.wrapping_add(1);
        let frame = self.ground.frame;
        let key = (
            self.zoom.to_bits(),
            self.pix.to_bits(),
            self.view_realm(),
            self.sim.season_ix(crate::sim::Sim::day(self.time)),
        );
        if !self.ground.enabled || key != self.ground.key {
            for (_, (id, _)) in self.ground.chunks.drain() {
                c.chunk_free(id);
            }
            for (_, r) in self.ground.roofs.get_mut().map.drain() {
                c.chunk_free(r.id);
            }
            self.ground.key = key;
            self.ground.zoomed = frame;
        }
        if std::mem::take(&mut self.ground.stale_roofs) {
            for (_, r) in self.ground.roofs.get_mut().map.drain() {
                c.chunk_free(r.id);
            }
        }
        {
            let settled = frame.wrapping_sub(self.ground.zoomed) >= CHUNK_SETTLE;
            let r = self.ground.roofs.get_mut();
            r.on = self.ground.enabled && self.ground.roof_cache && settled;
            r.built = 0;
            r.frame = frame;
            let mut gone = vec![];
            r.map.retain(|_, im| {
                let keep = frame.wrapping_sub(im.last) < ROOF_KEEP;
                if !keep {
                    gone.push(im.id);
                }
                keep
            });
            for id in gone {
                c.chunk_free(id);
            }
        }
        let (pix, a) = (self.pix, self.zoom / self.pix);
        // chunks under changed ground (the Shadow moving) are drawn again;
        // a tile's art reaches a diamond's half-width aside and up to four
        // levels of raised ground above
        if !self.ground.stale.is_empty() {
            let k = CHUNK as f32;
            let mut keys = std::collections::HashSet::new();
            for (x, y) in std::mem::take(&mut self.ground.stale) {
                let (ix, iy) = (((x - y) * 32) as f32 * a, ((x + y) * 16) as f32 * a);
                let (rx, up) = (36.0 * a, (4.0 * LH + 20.0) * a);
                for i in ((ix - rx) / k).floor() as i32..=((ix + rx) / k).floor() as i32 {
                    for j in ((iy - up) / k).floor() as i32..=((iy + 20.0 * a) / k).floor() as i32 {
                        keys.insert((i, j));
                    }
                }
            }
            for ij in keys {
                if let Some((id, _)) = self.ground.chunks.remove(&ij) {
                    c.chunk_free(id);
                }
            }
        }
        if !self.ground.enabled || frame.wrapping_sub(self.ground.zoomed) < CHUNK_SETTLE {
            return None;
        }
        // art-pixel position of the screen's top-left corner, a whole number
        let ox = (self.camx * a - self.w / (2.0 * pix)).round();
        let oy = (self.camy * a - self.h / (2.0 * pix)).round();
        let k = CHUNK as f32;
        let (i0, i1) = (
            (ox / k).floor() as i32,
            ((ox + self.w / pix) / k).floor() as i32,
        );
        let (j0, j1) = (
            (oy / k).floor() as i32,
            ((oy + self.h / pix) / k).floor() as i32,
        );
        // Too many missing (just zoomed, or a long way at once)? Draw a few
        // and the ground the slow way this frame, rather than stall.
        let missing = (j0..=j1)
            .flat_map(|j| (i0..=i1).map(move |i| (i, j)))
            .filter(|ij| !self.ground.chunks.contains_key(ij))
            .collect::<Vec<_>>();
        if missing.len() > CHUNK_FILL {
            for &(i, j) in missing.iter().take(CHUNK_FILL) {
                self.build_chunk(c, i, j);
            }
            for j in j0..=j1 {
                for i in i0..=i1 {
                    if let Some(e) = self.ground.chunks.get_mut(&(i, j)) {
                        e.1 = frame;
                    }
                }
            }
            return None;
        }
        let mut out = vec![];
        for j in j0..=j1 {
            for i in i0..=i1 {
                let id = match self.ground.chunks.get_mut(&(i, j)) {
                    Some(e) => {
                        e.1 = frame;
                        e.0
                    }
                    None => self.build_chunk(c, i, j),
                };
                out.push((id, (i as f32 * k - ox) * pix, (j as f32 * k - oy) * pix));
            }
        }
        // the ring just off screen, a few a frame, so walking rarely waits
        let mut ahead = 0;
        'ring: for j in j0 - 1..=j1 + 1 {
            for i in i0 - 1..=i1 + 1 {
                if ahead >= CHUNK_AHEAD {
                    break 'ring;
                }
                if let Some(e) = self.ground.chunks.get_mut(&(i, j)) {
                    e.1 = frame;
                } else {
                    self.build_chunk(c, i, j);
                    ahead += 1;
                }
            }
        }
        // forget chunks well away from the screen
        let mut gone = vec![];
        self.ground.chunks.retain(|&(i, j), &mut (id, last)| {
            let keep = frame.wrapping_sub(last) < 90
                || (i >= i0 - 2 && i <= i1 + 2 && j >= j0 - 2 && j <= j1 + 2);
            if !keep {
                gone.push(id);
            }
            keep
        });
        for id in gone {
            c.chunk_free(id);
        }
        Some(out)
    }

    /// Draw ground chunk (i, j) into a new host canvas.
    fn build_chunk(&mut self, c: &mut Canvas, i: i32, j: i32) -> u32 {
        let id = chunk_id();
        self.ground.chunks.insert((i, j), (id, self.ground.frame));
        let a = self.zoom / self.pix;
        let (gx, gy) = ((i * CHUNK) as f32, (j * CHUNK) as f32);
        let saved = (self.camx, self.camy, self.w, self.h);
        // a camera that puts the chunk's corner at the origin
        self.camx = gx / a;
        self.camy = gy / a;
        self.w = 0.0;
        self.h = 0.0;
        c.chunk_begin(id, CHUNK as u32, CHUNK as u32);
        let side = CHUNK as f32 * self.pix;
        c.fill(BG);
        c.rect(0.0, 0.0, side, side);
        let k = CHUNK as f32 / a;
        let (d0, d1) = (
            (self.camx / 32.0).floor() as i32 - 2,
            ((self.camx + k) / 32.0).ceil() as i32 + 2,
        );
        // raised ground reaches up from rows further down; rock faces hang
        // down from rows above
        let (s0, s1) = (
            (self.camy / 16.0).floor() as i32 - 5,
            ((self.camy + k) / 16.0).ceil() as i32 + 6,
        );
        self.ground_pass(c, s0, s1, d0, d1, true);
        c.chunk_end();
        (self.camx, self.camy, self.w, self.h) = saved;
        id
    }

    /// A woven rug laid in the middle of a building's ground floor.
    /// A drowned town's wall: dressed stone broken off at uneven heights,
    /// the break shared with the next tile so a run of wall reads as one
    /// ruin; dark and weedy where the sea stood, a lichened top, and ink
    /// only on its outline.
    #[allow(clippy::too_many_arguments)]
    fn ruin_wall(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, style: u8, z: f32) {
        let (hw, hh) = (32.0 * z + 0.6, 16.0 * z + 0.6);
        let full = STOREY_PX * z * wall_h(style);
        let ink = self.pix.max(z);
        let wall = |nx: i32, ny: i32| {
            self.map.obj(nx, ny) == O_WALL
                && matches!(self.map.style[idx(nx, ny)], WALL_DROWNED | WALL_DROWNED_LOW)
        };
        // the broken height at a corner (shared by the tiles that meet there)
        let hc = |vx: i32, vy: i32| full * (0.5 + 0.5 * h2(vx, vy, 91));
        let (ht, hr, hb, hl) = (hc(x, y), hc(x + 1, y), hc(x + 1, y + 1), hc(x, y + 1));
        let (pt, pr, pb, pl) = ((sx, sy - hh), (sx + hw, sy), (sx, sy + hh), (sx - hw, sy));
        let up = |p: (f32, f32), h: f32| (p.0, p.1 - h);
        // a bite out of the top halfway along each front face
        let bite = |a: f32, b: f32, k: i32| a.min(b) * (0.62 + 0.3 * h2(x * 3 + k, y * 5 - k, 92));
        let mid = |p: (f32, f32), q: (f32, f32)| ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
        let (ml, mr) = (mid(pl, pb), mid(pb, pr));
        let (hml, hmr) = (bite(hl, hb, 1), bite(hb, hr, 2));
        let (open_l, open_r) = (!wall(x, y + 1), !wall(x + 1, y));
        let left = [pl, ml, pb, up(pb, hb), up(ml, hml), up(pl, hl)];
        let right = [pb, mr, pr, up(pr, hr), up(mr, hmr), up(pb, hb)];
        c.outline(0, 0.0);
        for (face, r, open) in [(&left, false, open_l), (&right, true, open_r)] {
            if !open {
                continue;
            }
            self.face_pat(c, TEX_ASHLAR, r);
            c.poly(face);
            c.fill(if r { 0x0a121828 } else { 0x0a121878 });
            c.poly(face);
            // where the sea stood: a dark wet band with weed at its edge
            let tide = full * 0.32;
            let band = [
                face[0],
                face[1],
                face[2],
                (face[2].0, face[2].1 - tide),
                (face[1].0, face[1].1 - tide),
                (face[0].0, face[0].1 - tide),
            ];
            c.fill(0x14201870);
            c.poly(&band);
            c.stroke(0x3a5a2ab0, ink);
            for k in 0..5 {
                let f = (k as f32 + 0.5) / 5.0;
                let (a, b) = (face[0], face[2]);
                let (wx, wy) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f - tide);
                let l = (2.0 + 4.0 * h2(x * 7 + k, y * 3 + r as i32, 93)) * z;
                c.line(wx, wy, wx + 0.5 * z, wy + l);
            }
        }
        // the broken top, mossed
        let top = [
            up(pt, ht),
            up(pr, hr),
            up(mr, hmr),
            up(pb, hb),
            up(ml, hml),
            up(pl, hl),
        ];
        self.pat(c, TEX_ASHLAR, hb);
        c.poly(&top);
        c.fill(0x4a5a3060);
        c.poly(&top);
        // ink round the ruin's outline
        c.stroke(INK, ink);
        let line = |c: &mut Canvas, a: (f32, f32), b: (f32, f32)| c.line(a.0, a.1, b.0, b.1);
        if open_l {
            line(c, pl, pb);
            line(c, top[5], top[4]);
            line(c, top[4], top[3]);
        }
        if open_r {
            line(c, pb, pr);
            line(c, top[3], top[2]);
            line(c, top[2], top[1]);
        }
        if !wall(x - 1, y) {
            line(c, top[0], top[5]);
            if open_l {
                line(c, pl, top[5]);
            }
        }
        if !wall(x, y - 1) {
            line(c, top[0], top[1]);
            if open_r {
                line(c, pr, top[1]);
            }
        }
        if open_l && open_r {
            line(c, pb, top[3]);
        }
        c.outline(INK, ink);
    }

    /// A wall under the ground: the face of the rock the halls are hewn
    /// from. Only the faces that look into a hall are drawn, dark granite
    /// running on from tile to tile without a seam, and over them the rock
    /// is solid dark; ink only along the rock's edges.
    #[allow(clippy::too_many_arguments)]
    fn under_wall(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, style: u8, z: f32) {
        let (hw, hh) = (32.0 * z + 0.6, 16.0 * z + 0.6);
        let hgt = STOREY_PX * z * wall_h(style) * self.wall_storeys(x, y) as f32;
        let ink = self.pix.max(z);
        // (nobody painted the outside of the King's House)
        let painted = self.map.in_tomb(x, y);
        let rock = |nx: i32, ny: i32| {
            self.map.obj(nx, ny) == O_WALL || painted && self.map.tile(nx, ny) == T_VOID
        };
        let (open_l, open_r) = (!rock(x, y + 1), !rock(x + 1, y));
        let left = [
            (sx - hw, sy),
            (sx, sy + hh),
            (sx, sy + hh - hgt),
            (sx - hw, sy - hgt),
        ];
        let right = [
            (sx, sy + hh),
            (sx + hw, sy),
            (sx + hw, sy - hgt),
            (sx, sy + hh - hgt),
        ];
        let top = [
            (sx, sy - hh - hgt),
            (sx + hw, sy - hgt),
            (sx, sy + hh - hgt),
            (sx - hw, sy - hgt),
        ];
        c.outline(0, 0.0);
        for (face, r, open) in [(&left, false, open_l), (&right, true, open_r)] {
            if !open {
                continue;
            }
            if painted {
                self.painted_wall(c, x, y, face, r, hgt);
                continue;
            }
            self.face_pat(c, TEX_CRAG, r);
            c.poly(face);
            c.fill(if r { 0x10141a80 } else { 0x10141ab8 });
            c.poly(face);
            // darker toward the floor
            c.fill(0x0a060440);
            c.poly(&[
                face[0],
                face[1],
                (face[1].0, face[1].1 - hgt * 0.3),
                (face[0].0, face[0].1 - hgt * 0.3),
            ]);
        }
        c.fill(0x0a0909ff);
        c.poly(&top);
        c.stroke(INK, ink);
        if open_l {
            c.line(top[3].0, top[3].1, top[2].0, top[2].1);
            c.line(left[0].0, left[0].1, left[1].0, left[1].1);
        }
        if open_r {
            c.line(top[2].0, top[2].1, top[1].0, top[1].1);
            c.line(right[0].0, right[0].1, right[1].0, right[1].1);
        }
        if open_l && open_r {
            c.line(left[1].0, left[1].1, left[2].0, left[2].1);
        }
        if open_l && rock(x + 1, y) && !rock(x + 1, y + 1) {
            // the rock turns a corner back along y
            c.line(left[1].0, left[1].1, left[2].0, left[2].1);
        }
        if !rock(x - 1, y) && open_l {
            c.line(left[0].0, left[0].1, left[3].0, left[3].1);
        }
        if !rock(x, y - 1) && open_r {
            c.line(right[1].0, right[1].1, right[2].0, right[2].1);
        }
        c.outline(INK, ink);
    }

    /// The ground round a building's foot, darkened toward its walls, most
    /// on the side away from the light, so it sits on the ground rather
    /// than standing on it like a cut-out.
    fn footing(&self, c: &mut Canvas, b: &crate::world::Building, z: f32) {
        if b.part_of.is_some() {
            return;
        }
        let lift = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let (x0, y0) = (b.x as f32 - 0.5, b.y as f32 - 0.5);
        let (x1, y1) = (x0 + b.w as f32, y0 + b.h as f32);
        let p = |x: f32, y: f32| {
            let (a, bb) = self.to_screen(x, y);
            (a, bb - lift)
        };
        // washes, not ink: the outline may have been left on before
        c.outline(0, 0.0);
        // reach out from the wall: back (-x, -y), then front (+x, +y)
        for (k, a) in [(1.0f32, 0.1f32), (0.5, 0.12), (0.22, 0.14)] {
            let (bx, by, fx, fy) = (0.22 * k, 0.22 * k, 0.6 * k, 0.32 * k);
            let i = [p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)];
            let o = [
                p(x0 - bx, y0 - by),
                p(x1 + fx, y0 - by),
                p(x1 + fx, y1 + fy),
                p(x0 - bx, y1 + fy),
            ];
            c.fill(with_a(0x0a0814ff, a));
            for j in 0..4 {
                let n = (j + 1) % 4;
                c.poly(&[i[j], i[n], o[n], o[j]]);
            }
        }
    }

    fn rug(&self, c: &mut Canvas, b: &crate::world::Building, z: f32) {
        let (ix0, iy0, ix1, iy1) = (b.x + 1, b.y + 1, b.x + b.w - 2, b.y + b.h - 2);
        if ix1 - ix0 < 2 || iy1 - iy0 < 2 || matches!(b.style, 4 | WALL_HOWE) {
            return;
        }
        // no rug across a wall that splits the room, nor under a bear skin
        if (iy0..=iy1).any(|y| {
            (ix0..=ix1).any(|x| matches!(self.map.obj(x, y), O_WALL | O_BEARRUG | O_PARTWALL))
        }) {
            return;
        }
        let hv = h2(b.x, b.y, 81);
        let (field, border, motif) = match b.style {
            WALL_CASTLE | WALL_TOWER => (0x6a1a1aff, 0x2a1a30ff, 0xc8a040ff),
            WALL_ELVEN => (0x2a4a6aff, 0xc8d0d8ff, 0xe8e8f0ff),
            // the dwarves': madder red bordered in soot black, knotwork in gold
            WALL_DWARF => (0x6a2418ff, 0x1e1c1cff, 0xc89a3aff),
            // the chapel's: a worn runner of old crimson, black-bordered
            WALL_GOTHIC => (0x4a161cff, 0x141016ff, 0x7a6a48ff),
            WALL_BURROW => (0x8a5a2aff, 0x3a5a2aff, 0xe8c060ff),
            WALL_MOONHALL => (0x2c3c80ff, 0x182450ff, 0xc8d8f4ff),
            // the south's cotton dhurries: indigo, madder and saffron
            WALL_HAVELI | WALL_PALACE | WALL_TEMPLE | WALL_MANDAPA => [
                (0x2a3a7aff, 0xa83a1aff, 0xe8b040ff),
                (0xa83a1aff, 0x2a3a6aff, 0xe8d8b0ff),
                (0xd87a1aff, 0x6a1a1aff, 0x2a3a7aff),
            ][(hv * 3.0) as usize % 3],
            _ => [
                (0x7a2a20ff, 0x2a2a3aff, 0xd8b060ff),
                (0x2a4a3aff, 0x6a3020ff, 0xd8c890ff),
                (0x5a3a6aff, 0x2a2018ff, 0xc89050ff),
            ][(hv * 3.0) as usize % 3],
        };
        let lift = self.map.level(ix0, iy0) as f32 * LH * z;
        let (xa, xb, ya, yb) = (
            ix0 as f32 + 0.15,
            ix1 as f32 - 0.15,
            iy0 as f32 + 0.15,
            iy1 as f32 - 0.15,
        );
        let sp = |x: f32, y: f32| {
            let (a, b) = self.to_screen(x, y);
            (a, b - lift)
        };
        let quad = |c: &mut Canvas, x0: f32, x1: f32, y0: f32, y1: f32| {
            c.poly(&[sp(x0, y0), sp(x1, y0), sp(x1, y1), sp(x0, y1)]);
        };
        let ink = self.pix.max(z);
        // a shadow, the border, the field
        c.outline(0, 0.0);
        c.fill(0x00000040);
        quad(c, xa + 0.05, xb + 0.08, ya + 0.05, yb + 0.08);
        c.fill(border);
        quad(c, xa, xb, ya, yb);
        c.fill(field);
        quad(c, xa + 0.18, xb - 0.18, ya + 0.18, yb - 0.18);
        // a thin bright line inside the border
        c.stroke(with_a(motif, 0.7), ink);
        let r = [
            sp(xa + 0.1, ya + 0.1),
            sp(xb - 0.1, ya + 0.1),
            sp(xb - 0.1, yb - 0.1),
            sp(xa + 0.1, yb - 0.1),
        ];
        for i in 0..4 {
            let (p, q) = (r[i], r[(i + 1) % 4]);
            c.line(p.0, p.1, q.0, q.1);
        }
        // the medallion
        let (mx, my) = ((xa + xb) / 2.0, (ya + yb) / 2.0);
        let (rx, ry) = (((xb - xa) * 0.28).min(1.4), ((yb - ya) * 0.28).min(1.4));
        c.fill(motif);
        c.poly(&[
            sp(mx - rx, my),
            sp(mx, my - ry),
            sp(mx + rx, my),
            sp(mx, my + ry),
        ]);
        c.fill(border);
        c.poly(&[
            sp(mx - rx * 0.6, my),
            sp(mx, my - ry * 0.6),
            sp(mx + rx * 0.6, my),
            sp(mx, my + ry * 0.6),
        ]);
        c.fill(field);
        c.poly(&[
            sp(mx - rx * 0.25, my),
            sp(mx, my - ry * 0.25),
            sp(mx + rx * 0.25, my),
            sp(mx, my + ry * 0.25),
        ]);
        // small diamonds marching down the border
        c.fill(motif);
        let n = ((xb - xa) * 2.0) as i32;
        for i in 0..n {
            let u = xa + 0.25 + (xb - xa - 0.5) * (i as f32 + 0.5) / n as f32;
            for v in [ya + 0.09, yb - 0.09] {
                let (cx, cy) = sp(u, v);
                c.poly(&[
                    (cx - 2.0 * z, cy),
                    (cx, cy - 1.0 * z),
                    (cx + 2.0 * z, cy),
                    (cx, cy + 1.0 * z),
                ]);
            }
        }
        // the fringe at both ends
        c.stroke(0xd8c8a0c0, ink);
        let m = ((yb - ya) * 5.0) as i32;
        for i in 0..=m {
            let v = ya + (yb - ya) * i as f32 / m as f32;
            for (u0, u1) in [(xa, xa - 0.1), (xb, xb + 0.1)] {
                let (p, q) = (sp(u0, v), sp(u1, v));
                c.line(p.0, p.1, q.0, q.1);
            }
        }
        c.outline(INK, ink);
    }

    /// Terrain, rock faces and ragged borders for rows s0..=s1, d0..=d1.
    /// With `holes`, water is cut out rather than drawn (it is drawn live).
    #[allow(clippy::too_many_arguments)]
    fn ground_pass(&self, c: &mut Canvas, s0: i32, s1: i32, d0: i32, d1: i32, holes: bool) {
        let z = self.zoom;
        let t = self.clock;
        let void = self.in_void();
        let scr = |x: i32, y: i32| self.to_screen(x as f32, y as f32);
        // ---- flat ground; terraces are gathered and drawn on hex cells
        let mut erasing = false;
        let mut terraced = vec![];
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                let (sx, sy) = scr(x, y);
                // the other realms are not seen: nothing there
                let tl = if inb(x, y) && !self.seen(x, y) {
                    T_VOID
                } else {
                    self.map.tile(x, y)
                };
                // on the land, where it falls away into the Void (and beyond)
                // there is only darkness, left as the chunk's ground colour
                if tl == T_VOID && !void {
                    continue;
                }
                // the water is drawn live under the ground chunks, and the
                // stars under the Void
                if holes && (tl == T_WATER || tl == T_VOID) {
                    if !erasing {
                        c.erase(true);
                        c.fill(0xffffffff);
                        erasing = true;
                    }
                    let cn = self.map.corners(x, y);
                    c.poly(&self.diamond(sx, sy, &cn));
                    if self.has_ledges(x, y, &cn) {
                        c.erase(false);
                        erasing = false;
                        self.ledges(c, x, y, sx, sy, &cn, z);
                    }
                    continue;
                }
                if erasing {
                    c.erase(false);
                    erasing = false;
                }
                if self.terraced(x, y) {
                    // its own ground under the cells, for any sliver they miss
                    let lv = self.map.level(x, y) as f32;
                    self.pat(c, self.ground_tex(x, y, tl), lv * LH * z);
                    c.poly(&self.diamond(sx, sy, &[lv; 4]));
                    terraced.push((x, y));
                    continue;
                }
                let sh = if inb(x, y) {
                    self.map.shade[idx(x, y)]
                } else {
                    ((x * 31 + y * 17) & 255) as u8
                };
                self.ground(c, x, y, sx, sy, tl, sh, z, t);
            }
        }
        if erasing {
            c.erase(false);
        }
        self.terraces(c, &terraced, holes);
        // ---- ragged terrain borders
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if inb(x, y) && !self.seen(x, y) {
                    continue;
                }
                let tl = self.map.tile(x, y);
                let pr = self.prio_at(x, y);
                if !(1..10).contains(&pr) {
                    continue;
                }
                let (sx, sy) = scr(x, y);
                if self.map.is_ramp(x, y) {
                    continue;
                }
                let lvl = self.map.level(x, y);
                for dir in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    let (nx, ny) = (x + dir.0, y + dir.1);
                    if self.prio_at(nx, ny) < pr
                        && self.map.level(nx, ny) == lvl
                        && !self.map.is_ramp(nx, ny)
                        && !self.terraced(x, y)
                        && !self.terraced(nx, ny)
                    {
                        self.fringe(c, x, y, sx, sy, tl, dir, z);
                    }
                }
            }
        }
        // ---- rugs on the ground floors of houses and halls: the hall's
        // great rug, or the rugs laid in a house's own rooms
        for (bi, b) in self.map.buildings.iter().enumerate() {
            let (bs0, bs1) = (b.x + b.y, b.x + b.y + b.w + b.h);
            let (bd0, bd1) = (b.x - b.y - b.h, b.x - b.y + b.w);
            if bs1 < s0 || bs0 > s1 || bd1 < d0 || bd0 > d1 || !self.seen(b.x, b.y) {
                continue;
            }
            let mut own = false;
            for r in self.map.rugs.iter().filter(|r| r.b == bi && r.fl == 0) {
                own = true;
                let lift = self.map.level(r.x0, r.y0) as f32 * LH * z;
                let all = (-1e6, -1e6, 1e6, 1e6);
                self.house_rug(c, r, all, lift, z);
            }
            // (a house set out in the studio has only the rugs laid in it)
            if !own && !self.studio_built(bi) {
                self.rug(c, b, z);
            }
            self.footing(c, b, z);
        }
        // ---- foam where the water meets the land, on the water's own edge: a
        // pale line and a fainter one a little way out
        // (the shallows are washes: no ink round them, whatever was drawn
        // before left the outline set to)
        c.outline(0, 0.0);
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if !inb(x, y) || self.map.tile(x, y) != T_WATER || !self.seen(x, y) {
                    continue;
                }
                let (gx, gy) = self.to_screen(x as f32, y as f32);
                let dm = self.diamond(gx, gy, &self.map.corners(x, y));
                // corners: 0 top, 1 right, 2 bottom, 3 left; the edge toward each
                // land neighbour, and the way back in over the water
                let wc = self.map.corners(x, y);
                for (dx, dy, a, b, la, lb) in [
                    (1i32, 0i32, 1usize, 2usize, 0usize, 3usize),
                    (0, 1, 2, 3, 1, 0),
                    (-1, 0, 3, 0, 2, 1),
                    (0, -1, 0, 1, 3, 2),
                ] {
                    let (nx, ny) = (x + dx, y + dy);
                    let t = self.map.tile(nx, ny);
                    if t == T_WATER || t == T_BRIDGE || t == T_VOID || !inb(nx, ny) {
                        continue;
                    }
                    // a terraced bank has its foam on its hex edges
                    if self.terraced(nx, ny) {
                        continue;
                    }
                    // the shallows: the water paler and greener over the
                    // sand along the bank, deepening away from it (and the
                    // tips of a ragged bank over it darkened as wet sand)
                    {
                        let (ox, oy) = (-(dx - dy) as f32, -(dx + dy) as f32 * 0.5);
                        let (p, q) = (dm[a], dm[b]);
                        for (w0, w1, al) in [(8.0f32, 30.0f32, 0.08f32), (11.0, 20.0, 0.1)] {
                            c.fill(with_a(0x4a8a80ff, al));
                            c.poly(&[
                                (p.0 + ox * w0 * z, p.1 + oy * w0 * z),
                                (q.0 + ox * w0 * z, q.1 + oy * w0 * z),
                                (q.0 + ox * w1 * z, q.1 + oy * w1 * z),
                                (p.0 + ox * w1 * z, p.1 + oy * w1 * z),
                            ]);
                        }
                    }
                    // a bank at the water's level spills its ragged edge over
                    // the water, with its own foam (see `fringe`)
                    if self.map.level(nx, ny) == self.map.level(x, y)
                        && !self.map.is_ramp(nx, ny)
                        && !self.map.is_ramp(x, y)
                        && (1..10).contains(&self.prio_at(nx, ny))
                        && self.prio_at(nx, ny) > self.prio_at(x, y)
                    {
                        continue;
                    }
                    // where the bank stands higher, its edge hides the water's:
                    // the foam goes on whichever edge is seen
                    let lc = self.map.corners(nx, ny);
                    let (lx, ly) = self.to_screen(nx as f32, ny as f32);
                    let ld = self.diamond(lx, ly, &lc);
                    // (a bank behind the water shows its face, and the foam
                    // lies at its foot, on the water's own edge)
                    let behind = dx < 0 || dy < 0;
                    let higher = lc[la] > wc[a] || lc[lb] > wc[b];
                    // hex terraces reach over the square tiles beside them,
                    // and their faces have their own foam: a raised bank
                    // next to one is left to it
                    if higher
                        && (-1..=1).any(|ey| (-1..=1).any(|ex| self.terraced(nx + ex, ny + ey)))
                    {
                        continue;
                    }
                    let p = if lc[la] > wc[a] && !behind {
                        ld[la]
                    } else {
                        dm[a]
                    };
                    let q = if lc[lb] > wc[b] && !behind {
                        ld[lb]
                    } else {
                        dm[b]
                    };
                    let (ox, oy) = (-(dx - dy) as f32, -(dx + dy) as f32 * 0.5);
                    let wob = (h2(x * 3 + dx, y * 5 + dy, 17) - 0.5) * 2.0 * z;
                    c.stroke(0xd8e4e070, 1.5 * self.pix.max(z));
                    c.line(p.0 + ox * z, p.1 + oy * z, q.0 + ox * z, q.1 + oy * z);
                    let (fx, fy) = (ox * 5.0 * z, oy * 5.0 * z + wob);
                    c.stroke(0xc8d8dc30, self.pix.max(z));
                    c.line(p.0 + fx, p.1 + fy, q.0 + fx, q.1 + fy);
                }
            }
        }
        self.bridges_ground(c, s0, s1, d0, d1);
        // ---- the Shadow, laid over the land it holds (baked into the chunks,
        // which are drawn again where it moves)
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if !self.seen(x, y) {
                    continue;
                }
                let g = self.map.gloom[idx(x, y)];
                if g == 0 || (holes && self.map.tile(x, y) == T_WATER) {
                    continue;
                }
                let (sx, sy) = scr(x, y);
                let cn = self.map.corners(x, y);
                c.fill(with_a(GLOOM, g as f32 / GLOOM_MAX as f32 * 0.46));
                c.poly(&self.diamond(sx, sy, &cn));
            }
        }
    }

    /// How big an entity stands, for tapping and for what floats over it:
    /// a rider sits as high as a horse's head.
    pub fn ent_size(&self, e: &Ent) -> f32 {
        if e.k == EK::Player && self.pl.riding && self.on_elephant() {
            2.0
        } else if e.k == EK::Player && self.pl.riding {
            1.35
        } else if self.race.runner(e.id).is_some() {
            2.0
        } else if e.tame() == mammoth::CALF {
            0.9
        } else {
            e.guise
                .map(|m| &MONS[m])
                .or(e.mon())
                .map_or(1.0, |m| m.size)
        }
    }

    /// The baked look of an entity, if it is drawn as a baked figure.
    pub fn look_for(&self, i: usize) -> Option<Look> {
        self.look_for_ent(&self.ents[i])
    }
    pub fn look_for_ent(&self, e: &Ent) -> Option<Look> {
        // (Nyanza's beasts are on a sheet, `render/nyanza.rs`)
        if self.wild_row(e).is_some() {
            return None;
        }
        let mut l = self.own_look(e)?;
        // one of the clan's three, up on their own (`game/race.rs`)
        if let Some(r) = self.race.runner(e.id) {
            (l.mount, l.mane) = (shade(r.wool, 0.86), r.wool);
            (l.on_elephant, l.body, l.weapon) = (true, r.coat, Weapon::None);
            return Some(l);
        }
        if self.is_child(e.id) {
            let r = self.map.realm(e.home.0, e.home.1);
            l = child_look(&l, e, !matches!(r, R_NORTH | R_NORSE | R_ROME | R_VELA));
        }
        if self.is_rival(e.id) {
            self.rival_look(&mut l);
            return Some(l);
        }
        if self.is_thief(e.id) {
            l = thieves::thief_look(&l, self.thieves.nobody == Some(e.id));
        }
        if e.size > 0 {
            l.scale = (l.scale as u32 * e.size as u32 / 100) as u16;
        }
        if e.guise.is_some() {
            if e.dress[0] != 0 {
                (l.skin, l.body, l.legs, l.boots) =
                    (e.dress[0], e.dress[0], e.dress[0], e.dress[0]);
            }
            if e.dress[1] != 0 {
                (l.hair, l.patch, l.mane) = (e.dress[1], e.dress[1], e.dress[1]);
            }
            return Some(l);
        }
        if e.dress[0] != 0 && !self.is_child(e.id) {
            l.body = e.dress[0];
            l.robe = true;
        }
        if e.dress[1] != 0 && !self.is_child(e.id) {
            l.hair = e.dress[1];
        }
        Some(l)
    }
    fn own_look(&self, e: &Ent) -> Option<Look> {
        let skin = 0xe0b090ff;
        match e.guise.map_or(e.k, EK::Mon) {
            EK::Player => {
                let pl = &self.pl;
                if pl.ghost {
                    let mut l = Look::human(0xd8e4f0ff, 0xc8d4e8ff, 0xc8d4e8ff);
                    l.role = 0;
                    l.robe = true;
                    l.female = pl.female;
                    return Some(l);
                }
                let arm = pl.armor.as_ref().map(|a| a.def().id);
                let body = pl
                    .armor
                    .as_ref()
                    .map(|a| a.def().color)
                    .unwrap_or(0x8a6a4aff);
                // poison greens the skin (`game/poison.rs`)
                let skin = if e.combat.poison > 0 {
                    0xa8c088ff
                } else if self.fury.on > 0.0 {
                    // (red to the ears: `game/fury.rs`)
                    0xe88860ff
                } else {
                    skin
                };
                let mut l = Look::human(skin, body, 0x3a3040ff);
                l.role = 0;
                l.robe = matches!(arm, Some("robe" | "starcloak"));
                l.metal_body = matches!(
                    arm,
                    Some("ringmail") | Some("chainmail") | Some("platemail") | Some("mythrilmail")
                );
                l.skirt = l.metal_body;
                l.helm = if arm == Some("platemail") {
                    0xc8ced6ff
                } else {
                    0
                };
                l.hair = pl.hair;
                l.female = pl.female;
                if arm == Some("furmantle") {
                    l.furs = 0x846448ff;
                }
                l.long_hair = pl.female;
                l.weapon = if pl.war {
                    weapon_of(pl.weapon.as_ref().map(|w| w.def().id))
                } else {
                    Weapon::None
                };
                if let Action::Gather { skill, .. } = pl.action {
                    l.weapon = match skill {
                        MINING => Weapon::Pick,
                        LUMBER => Weapon::Axe,
                        _ => Weapon::Pole,
                    };
                }
                l.shield = pl.shield.as_ref().map(|s| s.def().color).unwrap_or(0);
                l.lantern = self.lantern_lit();
                l.starlamp = self.pl.starlamp;
                if pl.riding {
                    if let Some(h) = &pl.horse {
                        if h.elephant {
                            // up on a war elephant's neck (`bake/elephant.rs`)
                            l.mount = elephant_look(0).skin;
                            l.on_elephant = true;
                            if h.mammoth {
                                l.mount = mammoth_look(false).skin;
                                l.mane = MAMMOTH_COAT;
                                // (flowers, once she has won)
                                l.tack = if self.race.wins > 0 { 3 } else { 0 };
                            }
                        } else {
                            let (coat, mane) = HORSE_COATS[h.coat as usize % HORSE_COATS.len()];
                            l.mount = coat;
                            l.mane = mane;
                        }
                    }
                }
                Some(l)
            }
            EK::Npc(v) => {
                let vd = &VENDORS[v];
                // every townsperson dressed a little differently, from their look seed
                let r = |k: u32| (e.look.wrapping_mul(0x9e37_79b9).rotate_left(k * 5) >> 8) % 1000;
                const SKINS: [u32; 4] = [0xe0b090ff, 0xd09a74ff, 0xb07850ff, 0xe8c4a8ff];
                const CLOTH: [u32; 8] = [
                    0x5a4a38ff, 0x3e4a3aff, 0x6a3a2aff, 0x4a4652ff, 0x7a6a4aff, 0x3a3a44ff,
                    0x5a2a30ff, 0x6a5e50ff,
                ];
                const LEGS: [u32; 4] = [0x3a3028ff, 0x2a2a30ff, 0x4a3a28ff, 0x3a3a2aff];
                let mut l = Look::human(
                    SKINS[(r(1) % 4) as usize],
                    vd.robe,
                    LEGS[(r(2) % 4) as usize],
                );
                l.role = 1;
                l.hair = HAIR[(r(3) % 5) as usize];
                l.female = e.look % 2 == 0;
                l.long_hair = l.female && r(4) % 3 != 0;
                l.boots = [0x3a2a1aff, 0x2a1e14ff, 0x4a3a2aff][(r(5) % 3) as usize];
                l.bulk = (r(6) % 18) as u8;
                l.scale = 94 + (r(7) % 10) as u16;
                match v {
                    // Greyveil's monks: grey shrouds of undyed linen, the hood
                    // drawn so far forward the face is only a shadow, a cord at
                    // the waist; now and then a lantern or a staff
                    V_MONK => {
                        const SHROUD: [u32; 4] = [0x8a8478ff, 0x9a948aff, 0x7a766eff, 0x8e8a80ff];
                        l.female = e.name.starts_with("Sister");
                        l.long_hair = false;
                        l.robe = true;
                        l.body = SHROUD[(r(8) % 4) as usize];
                        l.legs = l.body;
                        l.hood = shade(l.body, 0.9);
                        l.skin = shade(l.skin, 0.42);
                        l.hair = 0;
                        l.sash = 0x4a4038ff;
                        l.boots = 0x2a241eff;
                        l.hunch = 6;
                        l.lantern = r(9) % 4 == 0;
                        if !l.lantern && r(9) % 3 == 0 {
                            l.weapon = Weapon::Staff;
                        }
                    }
                    // and those who have been at the barrels: hoods thrown
                    // back, red in the face, the habit stained with wine
                    V_DRUNKMONK => {
                        l.female = false;
                        l.long_hair = false;
                        l.robe = true;
                        l.body = vd.robe;
                        l.legs = l.body;
                        l.skin = 0xe0947cff;
                        l.hair = 0x8a8278ff;
                        l.sash = 0x6a1a2aff;
                        l.bulk = 30 + (r(8) % 15) as u8;
                        l.hunch = 10;
                    }
                    // the minstrel: a bright jerkin, a feathered cap worn
                    // aslant, the lute's strap across the chest
                    V_MINSTREL => {
                        l.female = ["Linnet", "Isolde"].iter().any(|n| e.name.starts_with(n));
                        l.long_hair = l.female;
                        l.body = vd.robe;
                        l.hat = 0x7a2a3aff;
                        l.sash = 0x5a3a22ff;
                        l.hair = [0x6a3a1eff, 0x3a2418ff, 0xa87a3aff][(r(9) % 3) as usize];
                    }
                    // the bone-peddler: a hooded robe gone the colour of
                    // the road, bent double under the pack, a lantern
                    V_PEDDLER => {
                        l.robe = true;
                        l.body = vd.robe;
                        l.legs = l.body;
                        l.hood = 0x1e1a16ff;
                        l.skin = shade(l.skin, 0.35);
                        l.hair = 0;
                        l.long_hair = false;
                        l.sash = 0x5a4a30ff;
                        l.hunch = 14;
                        l.bulk = 26;
                        l.lantern = true;
                    }
                    V_WITCH => witch_dress(&mut l, e.look),
                    V_CELLARER => {
                        l.female = e.name.starts_with("Sister");
                        l.long_hair = false;
                        l.robe = true;
                        l.body = vd.robe;
                        l.legs = l.body;
                        l.hood = 0;
                        l.hair = 0x6a6258ff;
                        l.sash = 0x5a1a24ff;
                        l.bulk = 22;
                    }
                    V_GUARD => {
                        l.metal_body = true;
                        l.skirt = true;
                        l.helm = 0xb0b8c0ff;
                        l.weapon = Weapon::Halberd;
                        l.shield = 0x3050a0ff;
                        l.legs = 0x5a5e66ff;
                        l.hair = 0;
                        l.female = false;
                        l.long_hair = false;
                        l.scale = 102;
                        // the watch goes about with a lantern after dark
                        l.lantern = self.lamps_lit();
                    }
                    V_MAGE => {
                        l.robe = true;
                        l.hat = vd.robe;
                        l.weapon = Weapon::Staff;
                        l.hair = 0xd0d0d0ff;
                        l.female = false;
                        l.long_hair = false;
                    }
                    V_HEALER => l.robe = true,
                    V_ODDFOLK => {
                        // all alike: the same pale face, the same black hair
                        // drawn back, the same plum wool, the same height
                        l.skin = 0xe6d8ceff;
                        l.hair = 0x16121aff;
                        l.long_hair = false;
                        l.body = vd.robe;
                        l.legs = vd.robe;
                        l.robe = l.female;
                        l.boots = 0x1a1418ff;
                        l.bulk = 4;
                        l.scale = 100;
                        l.hunch = 0;
                    }
                    V_CASTELLAN => {
                        // tall and gaunt in black, a crimson sash, white hair
                        l.female = false;
                        l.skin = 0xe0d0c8ff;
                        l.hair = 0xe4e0dcff;
                        l.long_hair = true;
                        l.robe = true;
                        l.body = vd.robe;
                        l.legs = vd.robe;
                        l.sash = 0x7a1a24ff;
                        l.bulk = 0;
                        l.scale = 110;
                    }
                    V_OLDMAGE => {
                        // bent and gaunt in a black hooded robe, a long white
                        // beard down his chest, a staff, and a pale green
                        // gleam in the eyes under the hood
                        l.female = false;
                        l.robe = true;
                        l.body = vd.robe;
                        l.legs = vd.robe;
                        l.hood = 0x16121cff;
                        l.hair = 0xd8d4ccff;
                        l.beard = 0xe0dcd4ff;
                        l.long_hair = false;
                        l.skin = 0xc8b4a0ff;
                        l.hunch = 24;
                        l.bulk = 0;
                        l.scale = 98;
                        l.weapon = Weapon::Staff;
                        l.boots = 0x1a1414ff;
                        l.eyes = 0x9ae070ff;
                    }
                    V_LIBRARIAN => {
                        // a scholar's dark robe and grey hair
                        l.robe = true;
                        l.legs = vd.robe;
                        l.hair = 0xb0aca4ff;
                        l.hunch = 8;
                    }
                    V_BARKEEP => {
                        l.bulk = 17;
                        l.legs = 0x3a3028ff;
                    }
                    V_LORD => {
                        // a long crimson robe, a gilt helm and a sword at hand
                        l.robe = true;
                        l.legs = vd.robe;
                        l.helm = 0xc8a040ff;
                        l.weapon = Weapon::Sword;
                        l.long_hair = false;
                        l.scale = 104;
                    }
                    V_SMITH => {
                        l.weapon = Weapon::Mace;
                        l.skin = 0xd8a070ff;
                        l.bulk = 18;
                    }
                    V_VILLAGER => {
                        // the small folk: short and stout, curly-haired,
                        // barefoot, in waistcoats and aprons of garden colours
                        const COATS: [u32; 6] = [
                            0x5a6a32ff, 0x7a5a2aff, 0x3a5a3aff, 0x8a6a3aff, 0x6a3a2aff, 0x4a5a6aff,
                        ];
                        const CURLS: [u32; 4] = [0x5a3a1aff, 0x7a5228ff, 0x3a2614ff, 0x9a6a30ff];
                        l.scale = 70 + (r(7) % 6) as u16;
                        l.bulk = 15 + (r(6) % 4) as u8;
                        l.body = COATS[(r(8) % 6) as usize];
                        l.legs = [0x6a5a3aff, 0x4a4a32ff, 0x5a4630ff][(r(2) % 3) as usize];
                        l.boots = l.skin;
                        l.hair = CURLS[(r(3) % 4) as usize];
                        l.long_hair = l.female && r(4) % 2 == 0;
                        if l.female && r(9) % 2 == 0 {
                            l.robe = true;
                            l.legs = l.body;
                        }
                    }
                    V_FOLK => {
                        l.body = CLOTH[(r(8) % 8) as usize];
                        // shoppers at the market carry baskets
                        l.basket = self.map.in_market(e.home.0, e.home.1) && r(10) % 3 != 0;
                        match r(9) % 6 {
                            // a long dress or a monk's habit
                            0 | 1 => {
                                l.robe = true;
                                l.legs = l.body;
                            }
                            // a hooded traveller with a walking stick
                            2 => {
                                l.hood = shade(l.body, 0.8);
                                l.weapon = Weapon::Staff;
                            }
                            // an old one: grey and bent
                            3 => {
                                l.hair = 0xb0aca4ff;
                                l.hunch = 18;
                                l.weapon = Weapon::Staff;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
                // the people of Shabwa: the men in long white or pale robes,
                // a headcloth wound about the head and the curved dagger at
                // the belt; the women in black, veiled to the eyes, now and
                // then in a bright cloth; the Qayl's guard in indigo
                let desert = self.map.in_shabwa(e.home.0, e.home.1);
                if desert {
                    const SKIN: [u32; 5] =
                        [0xa87850ff, 0x9a6a44ff, 0xb88a5cff, 0x8a5a3aff, 0xc0946aff];
                    const ROBE: [u32; 5] =
                        [0xece6d8ff, 0xe0d8c4ff, 0xd8d0c0ff, 0xc8c0a8ff, 0xe8e0d0ff];
                    const CLOTH: [u32; 6] = [
                        0xe8e0d0ff, 0x8a2a20ff, 0x2a3a6aff, 0x6a4a2aff, 0xd8c890ff, 0x3a3a3aff,
                    ];
                    let pick = |k: u32, a: &[u32]| a[(r(k) % a.len() as u32) as usize];
                    l.skin = pick(1, &SKIN);
                    l.hair = 0x1a1410ff;
                    l.hat = 0;
                    l.helm = 0;
                    l.furs = 0;
                    l.hood = 0;
                    l.metal_body = false;
                    l.skirt = false;
                    l.boots = shade(l.skin, 0.75);
                    l.robe = true;
                    l.body = pick(8, &ROBE);
                    l.legs = l.body;
                    l.turban = pick(11, &CLOTH);
                    l.sash = 0x5a3a22ff;
                    if v == V_GUARD {
                        l.female = false;
                        l.body = 0x2a2e5aff;
                        l.legs = l.body;
                        l.turban = 0x1a1a2aff;
                        l.sash = 0xc8a040ff;
                        l.weapon = Weapon::Sword;
                        l.shield = 0x8a6a3aff;
                        l.boots = 0x3a2418ff;
                    } else if v == V_RAJA {
                        l.female = false;
                        l.body = 0xf0ece0ff;
                        l.legs = l.body;
                        l.turban = 0xf0ece0ff;
                        l.sash = 0xc8a040ff;
                        l.weapon = Weapon::Sword;
                        l.scale = 104;
                    } else if v == V_SMITH {
                        l.female = false;
                        l.body = 0x6a4a30ff;
                        l.legs = l.body;
                        l.turban = 0x8a2a20ff;
                    } else if v == V_MAGE {
                        l.body = 0x3a2a5aff;
                        l.legs = l.body;
                        l.turban = 0xece6d8ff;
                        l.weapon = Weapon::Staff;
                    } else if l.female {
                        l.body = if r(9) % 4 == 0 {
                            pick(10, &CLOTH)
                        } else {
                            0x1a1618ff
                        };
                        l.legs = l.body;
                        l.turban = 0;
                        l.hood = 0x141214ff;
                        l.sash = 0;
                    }
                    if l.turban != 0 {
                        l.hair = 0;
                        l.long_hair = false;
                    }
                    if l.hood != 0 {
                        l.long_hair = false;
                    }
                }
                // the southern cities' people: brown-skinned and black-haired,
                // the men in turbans, kurtas and white dhotis, the women in
                // saris with the end over the shoulder
                let empire = matches!(
                    self.map.realm(e.home.0, e.home.1),
                    R_ROME | R_CHINA | R_VELA | R_NORSE | R_ERG | R_NYANZA | R_MARCH | R_ISLES
                );
                if !desert && !empire && (self.map.in_raj(e.home.0, e.home.1) || v == V_RAJA) {
                    const SKIN: [u32; 5] =
                        [0x8a5a3aff, 0x9a6a44ff, 0x7a4a2eff, 0xa87a52ff, 0x6a4028ff];
                    const BRIGHT: [u32; 8] = [
                        0xd8801aff, 0xa81a2aff, 0xb02a7aff, 0x1a8a8aff, 0x2a7a3aff, 0x2a3a8aff,
                        0xc8a030ff, 0xe8c0a0ff,
                    ];
                    const PALE: [u32; 5] =
                        [0xe8e0d0ff, 0xd8d0b8ff, 0xc8d8e0ff, 0xe0c8c0ff, 0xd8c8a0ff];
                    let pick = |k: u32, a: &[u32]| a[(r(k) % a.len() as u32) as usize];
                    l.skin = pick(1, &SKIN);
                    l.hair = 0x1a1410ff;
                    l.hood = 0;
                    l.hat = 0;
                    l.helm = 0;
                    l.furs = 0;
                    l.metal_body = false;
                    l.skirt = false;
                    l.boots = shade(l.skin, 0.8);
                    if v == V_GUARD {
                        // the sipahi: a red coat, a saffron turban, talwar and a brass shield
                        l.female = false;
                        l.body = 0xa83a1aff;
                        l.legs = 0xe0d8c8ff;
                        l.turban = 0xe8901aff;
                        l.sash = 0xe8d8a0ff;
                        l.weapon = Weapon::Sword;
                        l.shield = 0xc8a040ff;
                        l.boots = 0x4a2a18ff;
                    } else if v == V_MAHOUT {
                        // the mahout: a white dhoti and a short red vest, a
                        // red turban
                        l.female = false;
                        l.robe = false;
                        l.body = 0x8a2a1aff;
                        l.legs = 0xe8e0d0ff;
                        l.turban = 0xa81a2aff;
                        l.sash = 0xd8b050ff;
                        l.weapon = Weapon::None;
                        l.boots = shade(l.skin, 0.75);
                    } else if v == V_RAJA {
                        l.female = false;
                        l.robe = true;
                        l.body = 0xc8a040ff;
                        l.legs = l.body;
                        l.turban = 0xf0e8d8ff;
                        l.sash = 0x9a1a2aff;
                        l.weapon = Weapon::Sword;
                        l.scale = 104;
                    } else if v == V_RAO && e.name.starts_with("Rani") {
                        // a Rani of the hill forts: a deep red sari edged in
                        // gold, its end over her head
                        l.female = true;
                        l.robe = true;
                        l.body = 0x8a1a2aff;
                        l.legs = l.body;
                        l.sash = 0xd8a840ff;
                        l.hood = 0x8a1a2aff;
                        l.long_hair = true;
                        l.scale = 102;
                    } else if v == V_RAO {
                        // a Rao or Rana: a long green angarkha, a saffron
                        // Rajput turban, a sash of gold and a sword
                        l.female = false;
                        l.robe = true;
                        l.body = vd.robe;
                        l.legs = 0xe8e0d0ff;
                        l.turban = 0xe8901aff;
                        l.sash = 0xd8a840ff;
                        l.weapon = Weapon::Sword;
                        l.scale = 104;
                    } else if v == V_HEALER {
                        // the priest: saffron, a white thread, a bare head
                        l.female = false;
                        l.robe = true;
                        l.body = 0xe08a2aff;
                        l.legs = l.body;
                        l.hair = 0x2a2420ff;
                        l.long_hair = false;
                        l.sash = 0xf0e8d8ff;
                    } else if l.female {
                        l.robe = true;
                        l.body = pick(8, &BRIGHT);
                        l.legs = l.body;
                        l.sash = shade(pick(9, &BRIGHT), 1.0);
                        l.long_hair = true;
                        if r(10) % 3 == 0 {
                            // the sari's end drawn over the head
                            l.hood = l.sash;
                        }
                    } else {
                        l.robe = false;
                        l.body = pick(8, &PALE);
                        l.legs = 0xe8e0d0ff;
                        l.turban = pick(11, &BRIGHT);
                        if r(12) % 2 == 0 {
                            l.sash = pick(9, &BRIGHT);
                        }
                        if v == V_SMITH {
                            l.body = l.skin;
                            l.turban = 0x8a2a1aff;
                            l.sash = 0;
                        }
                    }
                    if v == V_MAGE {
                        l.robe = true;
                        l.body = 0x2a2a6aff;
                        l.legs = l.body;
                        l.turban = 0xe8e0d0ff;
                        l.weapon = Weapon::Staff;
                    }
                    if l.turban != 0 {
                        l.hair = 0;
                        l.long_hair = false;
                    }
                    if l.hood != 0 {
                        l.long_hair = false;
                    }
                }
                // the elves: tall and slender, long-haired, in grey, green and
                // silver; their wardens unhelmed, cloaked, sword at hand
                if self.map.in_elf(e.home.0, e.home.1) && v != V_VILLAGER {
                    const ROBES: [u32; 5] =
                        [0x5a6a5aff, 0x6a7a8aff, 0x3a5a4aff, 0x8a8a9aff, 0x4a5a6aff];
                    const HAIRS: [u32; 4] = [0xe8e0c8ff, 0xd8c080ff, 0x1a1a22ff, 0xc8ccd8ff];
                    l.scale = 106 + (r(7) % 6) as u16;
                    l.bulk = (r(6) % 4) as u8;
                    l.hair = HAIRS[(r(3) % 4) as usize];
                    l.long_hair = true;
                    l.ears = true;
                    l.skin = 0xf0d8c0ff;
                    l.hunch = 0;
                    l.helm = 0;
                    l.metal_body = false;
                    l.skirt = false;
                    l.hat = 0;
                    l.hood = 0;
                    l.body = ROBES[(r(8) % 5) as usize];
                    l.boots = 0x4a4a3aff;
                    if v == V_GUARD {
                        l.weapon = Weapon::Sword;
                        l.shield = 0;
                        l.legs = 0x3a4a3aff;
                        l.body = 0x3a5a3aff;
                        l.hood = 0x2a4a2aff;
                    } else {
                        l.robe = true;
                        l.legs = l.body;
                        l.weapon = if v == V_MAGE {
                            Weapon::Staff
                        } else {
                            Weapon::None
                        };
                    }
                }
                // the star-folk of Asterhal: tall and pale, silver-haired,
                // robed in the deep sky's blue; their wardens in silvered
                // mail with long blades
                if self.map.in_astra(e.home.0, e.home.1) {
                    const SKY: [u32; 5] =
                        [0x1a2050ff, 0x22285aff, 0x2a2048ff, 0x182a4aff, 0x30305aff];
                    l.skin = [0xd8dce8ff, 0xc8d0e0ff, 0xe0e0ecff][(r(1) % 3) as usize];
                    l.hair = [0xe8ecf4ff, 0xc8ccd8ff, 0xb0b8d0ff][(r(3) % 3) as usize];
                    l.long_hair = r(4) % 3 != 0;
                    l.eyes = 0x80b0ffff;
                    l.scale = 104 + (r(7) % 8) as u16;
                    l.bulk = (r(6) % 8) as u8;
                    l.turban = 0;
                    l.sash = 0;
                    l.furs = 0;
                    l.hat = 0;
                    l.hood = 0;
                    l.beard = 0;
                    l.boots = 0x2a2a3aff;
                    if v == V_GUARD {
                        l.metal_body = true;
                        l.body = 0xb8c0d8ff;
                        l.legs = 0x2a2e4aff;
                        l.helm = 0xd0d8e8ff;
                        l.shield = 0x1a2050ff;
                        l.weapon = Weapon::Halberd;
                    } else {
                        l.metal_body = false;
                        l.skirt = false;
                        l.robe = true;
                        l.body = SKY[(r(8) % 5) as usize];
                        l.legs = l.body;
                        l.sash = 0xc8ccd8ff;
                        l.weapon = if v == V_MAGE {
                            Weapon::Staff
                        } else {
                            Weapon::None
                        };
                        if v == V_MAGE {
                            l.hat = 0x10143aff;
                        }
                    }
                }
                // the dwarves of Karak Dhum: short and broad, ruddy and
                // bearded, in leather, wool and mail of earth colours
                if self.map.in_hold(e.home.0, e.home.1) || v == V_THANE {
                    dwarf_look(&mut l, v, &r, e.home.0 >= HOLD.0 + HOLD.2);
                }
                // the Romans, and the people of China
                match self.map.realm(e.home.0, e.home.1) {
                    R_ROME if v != V_MINSTREL => roman_look(&mut l, v, &r),
                    R_CHINA if v != V_MINSTREL => chinese_look(&mut l, v, &r),
                    // Velaquara's crowds: dressed from a dozen outfits, so a
                    // street of them asks few figures to be baked
                    R_VELA if v != V_MINSTREL => vela_look(&mut l, v, e.look % 12),
                    R_NORSE => norse::norse_look(&mut l, v, e.look % 14),
                    R_NYANZA => nyanza::nyanza_look(&mut l, v, e.look % 14),
                    R_MARCH => march::march_look(&mut l, v, e.look % 14, e.home),
                    R_ISLES => isles::isle_look(&mut l, v, e.look % 14, e.home),
                    R_ERG => {
                        let place = self.map.erg_place(e.home.0, e.home.1);
                        erg::erg_look(&mut l, v, e.look % 8, place)
                    }
                    _ => {}
                }
                if let Some(side) = self.throne_livery(e.id) {
                    isles::envoy_look(&mut l, side, e.look);
                } else if self.is_moss(e.id) {
                    isles::moss_look(&mut l);
                }
                Some(l)
            }
            EK::Mon(m) => {
                let d = &MONS[m];
                let mut l = Look::human(d.color, d.color, d.color);
                match d.id {
                    // one of the old jarl's: blue, bloated, in what he was
                    // buried in
                    "draugr" => {
                        l.zombie = true;
                        l.weapon = Weapon::Axe;
                        l.body = [0x5a4438ff, 0x3c4a5cff, 0x5c5a50ff][e.look as usize % 3];
                        l.metal_body = e.look % 2 == 0;
                        l.legs = 0x3a342eff;
                        l.boots = 0x2c2620ff;
                        l.furs = 0x4c4844ff;
                        l.helm = if e.look % 3 != 0 { 0x6c6a5cff } else { 0 };
                        l.hair = 0xb8b8a8ff;
                        l.beard = 0xb8b8a8ff;
                        l.long_hair = true;
                        l.shield = [0x6c2c28ff, 0x2c4860ff][e.look as usize / 3 % 2];
                        l.eyes = 0x68e0f0ff;
                        l.bulk = 18;
                    }
                    "skeleton" => {
                        l.skeleton = true;
                        l.weapon = Weapon::Sword;
                        l.shield = 0x6a5a40ff;
                        l.eyes = 0x200808ff;
                        l.boots = d.color;
                        // the Unquiet knight of Hollowmere, in his rusted mail
                        if e.spawner == crate::game::quests::HOLLOW_KNIGHT {
                            l.body = 0x6a6258ff;
                            l.metal_body = true;
                            l.helm = 0x5a524aff;
                            l.shield = 0x3a3a4aff;
                            l.eyes = 0x60a0ffff;
                            l.scale = 108;
                        }
                    }
                    // fired, and not asked
                    "claysoldier" => {
                        let c = [0xb4683cff, 0xa86038ff, 0xc07848ff][e.look as usize % 3];
                        (l.skin, l.body, l.legs, l.boots) = (c, c, shade(c, 0.85), shade(c, 0.7));
                        l.hair = shade(c, 0.8);
                        l.sash = shade(c, 0.62);
                        l.skirt = true;
                        l.weapon = Weapon::Pole;
                        l.eyes = 0xffa040ff;
                        l.bulk = 10;
                    }
                    // of the same stone as the steps, and about the right
                    // height for them
                    "stonewight" => {
                        let c = [0x707880ff, 0x646c74ff][e.look as usize % 2];
                        (l.skin, l.body, l.legs, l.boots) =
                            (c, shade(c, 0.9), shade(c, 0.8), shade(c, 0.7));
                        l.furs = 0x54744cff;
                        l.hair = 0;
                        l.eyes = 0x80f0c0ff;
                        l.weapon = Weapon::Club;
                        l.bulk = 30;
                        l.scale = 128;
                    }
                    "pitchampion" => {
                        l.female = true;
                        l.skin = 0xb87c54ff;
                        l.body = 0x7c1c1cff;
                        l.legs = 0x54342cff;
                        l.metal_body = true;
                        l.skirt = true;
                        l.furs = 0x3c3430ff;
                        l.hair = 0xc8501cff;
                        l.long_hair = true;
                        l.boots = 0x3a2a1aff;
                        l.weapon = Weapon::Axe;
                        l.bulk = 16;
                        l.scale = 112;
                    }
                    "barbarian" => {
                        // a tribesman from over the Alps: furs, a long red
                        // or yellow mane and beard, an axe and a round shield
                        l.skin = 0xe8c0a0ff;
                        l.body = 0x5a4a30ff;
                        l.legs = 0x4a3a2aff;
                        l.furs = 0x6a5a3aff;
                        l.hair = [0xb08a3aff, 0x8a4a1aff, 0xc8a85aff][(e.look % 3) as usize];
                        l.beard = l.hair;
                        l.long_hair = true;
                        l.boots = 0x3a2a1aff;
                        l.weapon = Weapon::Axe;
                        l.shield = 0x5a3a20ff;
                        l.bulk = 14;
                        l.scale = 104;
                    }
                    "brigand" => {
                        // a hooded cutthroat of the roads, a short blade
                        l.skin = 0xd0a07aff;
                        l.body = 0x4a3a2eff;
                        l.legs = 0x3a2e24ff;
                        l.hood = 0x3a2e24ff;
                        l.beard = 0x2a1a10ff;
                        l.hair = 0x2a1a10ff;
                        l.boots = 0x2a1a10ff;
                        l.weapon = Weapon::Sword;
                    }
                    "nomad" => {
                        // a rider of the steppe on foot: a felt coat, a fur
                        // hood, a bow
                        l.skin = 0xc8a078ff;
                        l.body = 0x7a5a3aff;
                        l.legs = 0x4a3a2aff;
                        l.furs = 0x8a7a5aff;
                        l.hood = 0x5a3a24ff;
                        l.hair = 0x141018ff;
                        l.boots = 0x3a2418ff;
                        l.weapon = Weapon::Bow;
                    }
                    "bandit" => {
                        // a hill bandit: dark cotton, a red headcloth, a broad
                        // sabre
                        l.skin = 0xd8b088ff;
                        l.body = 0x3a3a44ff;
                        l.legs = 0x2a2a30ff;
                        l.turban = 0x8a1a1aff;
                        l.sash = 0x8a1a1aff;
                        l.hair = 0x141018ff;
                        l.boots = 0x1e1a18ff;
                        l.weapon = Weapon::Sword;
                    }
                    "corsair" | "corsairmate" => {
                        // stripes, a headcloth, and a blade that is somebody's
                        let k = e.look as usize;
                        l.skin = [0xe0b490ff, 0x8c5c3cff, 0xb8845cff][k % 3];
                        l.body = [0x3c5468ff, 0x7c3430ff, 0xc8bca4ff][k / 3 % 3];
                        l.legs = 0x3c342cff;
                        l.turban = [0xb82c28ff, 0x24242cff][k % 2];
                        l.sash = 0xd8a838ff;
                        l.hair = 0x2c2018ff;
                        l.beard = if k % 4 < 2 { 0x2c2018ff } else { 0 };
                        l.boots = 0x241c18ff;
                        l.weapon = Weapon::Sword;
                        if d.id == "corsairmate" {
                            (l.body, l.turban, l.hat) = (0x5c1c28ff, 0, 0x1c1c24ff);
                            (l.bulk, l.scale) = (16, 107);
                        }
                    }
                    "dacoit" | "dacoitchief" => {
                        // a hillman in a dusty turban and shawl, a blade bared
                        l.skin = 0x8a5a3aff;
                        l.body = if d.id == "dacoit" {
                            0x5a4a34ff
                        } else {
                            0x2a2020ff
                        };
                        l.legs = 0x6a5a44ff;
                        l.boots = 0x2a1a10ff;
                        l.turban = if d.id == "dacoit" {
                            0x8a3a24ff
                        } else {
                            0x1a1414ff
                        };
                        l.sash = 0x4a3a28ff;
                        l.beard = 0x1a1210ff;
                        l.hair = 0x1a1210ff;
                        l.eyes = 0x1a1008ff;
                        l.weapon = Weapon::Sword;
                        if d.id == "dacoitchief" {
                            l.shield = 0x6a4020ff;
                            l.bulk = 15;
                            l.scale = 106;
                        }
                    }
                    "zombie" => {
                        l.body = 0x4a3a2eff;
                        l.legs = 0x3a3a30ff;
                        l.hair = 0x2a2a20ff;
                        l.zombie = true;
                        l.eyes = 0xc0e060ff;
                    }
                    "orc" | "orclord" | "orcarcher" => {
                        l.body = 0x6a4a2aff;
                        l.legs = 0x3a2a1aff;
                        l.weapon = if d.id == "orcarcher" {
                            Weapon::Bow
                        } else {
                            Weapon::Axe
                        };
                        l.eyes = 0xff3020ff;
                        l.bulk = 20;
                        l.scale = 105;
                        l.tusks = true;
                        l.hair = 0x141210ff;
                        l.long_hair = true;
                        l.furs = 0x4a3a2aff;
                        if d.id == "orclord" {
                            l.body = 0x8a8f96ff;
                            l.metal_body = true;
                            l.skirt = true;
                            l.helm = 0x6a6058ff;
                            l.shield = 0x5a3a20ff;
                            l.scale = 112;
                            l.bulk = 25;
                        }
                    }
                    "troll" => {
                        l.body = 0x5a4a30ff;
                        l.weapon = Weapon::Club;
                        l.eyes = 0xffe040ff;
                        l.tusks = true;
                        l.furs = 0x5a5040ff;
                        l.bulk = 45;
                        l.hunch = 30;
                        l.scale = 125;
                        l.skirt = true;
                    }
                    "ettin" => {
                        l.body = 0x6a5038ff;
                        l.weapon = Weapon::Club;
                        l.heads = 2;
                        l.bulk = 50;
                        l.hunch = 15;
                        l.scale = 140;
                        l.skirt = true;
                        l.eyes = 0x200808ff;
                    }
                    // the Bane of Dolgrim: a giant of shadow and flame, horned
                    // and winged, a burning blade in its fist
                    "deepbane" => {
                        l.skin = 0x1c0e0bff;
                        l.body = 0x22100cff;
                        l.legs = 0x1c0e0bff;
                        l.boots = 0x140a08ff;
                        l.eyes = 0xffb020ff;
                        l.horns = 0x2e241cff;
                        l.wings = 0x30160fff;
                        l.bulk = 70;
                        l.hunch = 18;
                        l.scale = 230;
                        l.weapon = Weapon::Sword;
                    }
                    // the vampire: pale as candle-wax, black from collar to
                    // boot, a red sash, red eyes; the Count taller, crowned
                    "vampire" | "vampirelord" => {
                        let lord = d.id == "vampirelord";
                        l.skin = 0xd8ccd0ff;
                        l.robe = true;
                        l.body = if lord { 0x120c10ff } else { 0x1a1418ff };
                        l.legs = 0x100c0eff;
                        l.sash = if lord { 0x8a0a1aff } else { 0x5a0a14ff };
                        l.hair = 0x0c0a0cff;
                        l.long_hair = e.look % 3 == 0 && !lord;
                        l.female = !lord && e.look % 2 == 0;
                        l.boots = 0x0c0a0cff;
                        l.eyes = 0xff2030ff;
                        l.weapon = if lord { Weapon::Sword } else { Weapon::None };
                        if lord {
                            l.hat = 0x8a6a2aff;
                            l.scale = 114;
                        } else {
                            l.scale = 102;
                        }
                    }
                    // the castle's thralls: grey-faced servants in rags,
                    // bent, empty-eyed
                    "thrall" => {
                        l.skin = 0xa8a098ff;
                        l.body = 0x4a4440ff;
                        l.legs = 0x3a3430ff;
                        l.hair = 0x5a5450ff;
                        l.boots = 0x2a2420ff;
                        l.hunch = 10;
                        l.eyes = 0xd0d0c0ff;
                    }
                    "lich" => {
                        l.skin = 0xe8e2cfff;
                        l.skeleton = true;
                        l.robe = true;
                        l.body = 0x5a3c80ff;
                        l.hat = 0x3a2a5aff;
                        l.weapon = Weapon::Staff;
                        l.eyes = 0x60ff60ff;
                    }
                    "rabbit" => return Some(Look::creature(bake::Body::Rabbit, 0x8a6a48ff, 140)),
                    "rat" => return Some(Look::creature(bake::Body::Rat, 0x5e4e42ff, 130)),
                    "wolf" => return Some(Look::creature(bake::Body::Wolf, 0x8a8a86ff, 100)),
                    "jackal" => return Some(Look::creature(bake::Body::Wolf, d.color, 82)),
                    "scorpion" | "dunequeen" => {
                        return Some(Look::creature(bake::Body::Spider, d.color, 128))
                    }
                    "tiger" => return Some(tiger_look()),
                    // the cattle of the farms in the north are not zebu
                    "cow"
                        if !self.map.tropic(e.home.0, e.home.1)
                            && !self.map.in_desert(e.home.0, e.home.1) =>
                    {
                        return street_look("northcow", e.look)
                    }
                    "sheep" if self.is_shorn(e.id) => {
                        let mut l = street_look(d.id, e.look)?;
                        l.shorn = true;
                        l.skin = 0xc8b4a0ff;
                        l.body = 0xc8b4a0ff;
                        l.legs = 0xc8b4a0ff;
                        return Some(l);
                    }
                    "pigeon" | "dog" | "cat" | "cow" | "pig" | "monkey" | "sheep" | "hen"
                    | "parrot" | "capybara" | "camel" => return street_look(d.id, e.look),
                    "panda" => return Some(panda_look()),
                    // (the wild ones are on a sheet, with the wilds' beasts)
                    "mammoth" => {
                        let mut l = mammoth_look(e.tame() == mammoth::CALF);
                        l.tack = match e.tame() {
                            1 if self.race.wins > 0 => 3,
                            1 => 2,
                            _ => 0,
                        };
                        return Some(l);
                    }
                    "elephant" => {
                        // the Raja's tuskers and the player's wear his war-cloth
                        let mut l = elephant_look(e.look);
                        if e.tame() != 0 {
                            l.tack = 2;
                        }
                        return Some(l);
                    }
                    "walkingtree" => {
                        let season = self.season_at(e.home.0, e.home.1);
                        return Some(walking_tree_look(e.look, season));
                    }
                    "henhut" => return Some(hut_look()),
                    "broomwitch" => return Some(flyer_look()),
                    "cthulhu" => return Some(Look::creature(bake::Body::Cthulhu, d.color, 220)),
                    "crab" => return Some(Look::creature(bake::Body::Crab, d.color, 140)),
                    "deeppriest" => {
                        // a deep one in a weed-dark robe and hood, with a staff
                        l.skin = 0x5e7e6cff;
                        l.eyes = 0xd8e8a0ff;
                        l.ears = true;
                        l.hunch = 22;
                        l.robe = true;
                        l.body = 0x22302aff;
                        l.legs = 0x22302aff;
                        l.hood = 0x1a2620ff;
                        l.weapon = Weapon::Staff;
                        l.sash = 0x6a8a4aff;
                    }
                    "deepone" => deep_one(&mut l),
                    // Saltgrave's folk pass for fishermen, until the town
                    // turns and their faces change
                    "saltfolk" if self.salt.turned > 0.0 => deep_one(&mut l),
                    "saltfolk" => {
                        let r = e.look;
                        const COATS: [u32; 5] =
                            [0x5a5a3aff, 0x3a4a5aff, 0x5a5650ff, 0x4a3a2aff, 0x40483eff];
                        l.skin = 0xa8b0a0ff;
                        l.eyes = 0xe8ecd0ff;
                        l.body = COATS[r as usize % 5];
                        l.legs = 0x2e2a26ff;
                        l.boots = 0x24221eff;
                        l.hunch = 10 + (r >> 4) as u8 % 14;
                        l.bulk = (r >> 8) as u8 % 16;
                        l.female = r & 0x100 != 0;
                        l.skirt = l.female;
                        l.hair = if (r >> 10) % 3 == 0 { 0x8a8a80ff } else { 0 };
                        l.long_hair = l.female && l.hair != 0;
                        l.hat = if (r >> 12) % 3 == 0 { 0x6a6a3aff } else { 0 };
                        l.hood = if l.female && l.hat == 0 {
                            0x3a3a34ff
                        } else {
                            0
                        };
                    }
                    "mongbat" => return Some(Look::creature(bake::Body::Bat, 0x6a4e6aff, 100)),
                    // the things of the Void: an indigo bat, a star-flecked
                    // hunting beast, and a hooded thing of bone and starlight
                    "starbat" => return Some(Look::creature(bake::Body::Bat, d.color, 108)),
                    "stalker" => {
                        let mut s = Look::creature(bake::Body::Wolf, d.color, 118);
                        s.stripes = 0xa49ce8ff;
                        return Some(s);
                    }
                    "voidwraith" => {
                        l.skin = 0xbcb4e4ff;
                        l.skeleton = true;
                        l.robe = true;
                        l.body = 0x1c1634ff;
                        l.legs = 0x1c1634ff;
                        l.hood = 0x120e26ff;
                        l.weapon = Weapon::Staff;
                        l.eyes = 0xa8e8ffff;
                    }
                    "slime" => return Some(Look::creature(bake::Body::Slime, 0x5aa83aff, 100)),
                    "spider" => return Some(Look::creature(bake::Body::Spider, d.color, 135)),
                    "dragon" => return Some(Look::creature(bake::Body::Dragon, 0x9a2e24ff, 160)),
                    "seamwyrm" => return Some(Look::creature(bake::Body::Dragon, d.color, 185)),
                    "seaserpent" => return Some(Look::creature(bake::Body::Serpent, d.color, 190)),
                    "horse" => {
                        let (coat, mane) = HORSE_COATS[e.coat() as usize % HORSE_COATS.len()];
                        let mut h = Look::creature(bake::Body::Horse, coat, 100);
                        h.mane = mane;
                        // the player's horse is saddled, the stable's wear halters
                        h.tack = match e.tame() {
                            1 => 2,
                            2 => 1,
                            _ => 0,
                        };
                        return Some(h);
                    }
                    _ => return None,
                }
                Some(l)
            }
        }
    }

    /// Bake ahead, behind the loading screen, for up to `ms` milliseconds:
    /// the shared atlases of props and great trees, then every figure in
    /// view of the player. Returns the work still to do, in figure frames
    /// (the shared atlases count for a few hundred each), those not yet begun
    /// among them, so a progress bar can trust it; 0 when all is baked.
    pub fn preload(&mut self, ms: f64) -> u32 {
        let t0 = crate::now_ms();
        self.snap_camera();
        // the shared atlases take a while each: one a call, so the host's
        // progress bar moves between them
        let shared = |s: &SpriteCache| 400 * (s.props.is_none() as u32 + s.great.is_none() as u32);
        if self.sprites.props.is_none() {
            let atlas = bake::bake_props();
            let id = self.sprites.next;
            self.sprites.next += 1;
            self.sprites.props = Some(id);
            self.sprites.pending.push_back((id, atlas));
            return shared(&self.sprites) + self.unbaked() + 1;
        }
        if self.sprites.great.is_none() {
            let atlas = bake::bake_great_trees();
            let id = self.sprites.next;
            self.sprites.next += 1;
            self.sprites.great = Some(id);
            self.sprites.pending.push_back((id, atlas));
            return self.unbaked() + 1;
        }
        // the steam carriages near the player (`render/carriage.rs`)
        if self.near_cars() {
            let left = self.bake_cars(ms - (crate::now_ms() - t0));
            if left > 0 {
                return self.unbaked() + left;
            }
        }
        let (budget, bake_ms) = (self.sprites.budget, self.sprites.bake_ms);
        self.sprites.budget = usize::MAX / 4;
        self.sprites.whole = true;
        let mut done = false;
        loop {
            let left = ms - (crate::now_ms() - t0);
            if left <= 0.0 {
                break;
            }
            self.sprites.bake_ms = left;
            // queues what is in view (a few at a time) and bakes it; done
            // when a call finds nothing more to queue or finish
            let next = self.sprites.next;
            self.prebake();
            if self.sprites.jobs.is_empty()
                && self.sprites.sheets.is_empty()
                && self.sprites.next == next
            {
                done = true;
                break;
            }
        }
        self.sprites.whole = false;
        (self.sprites.budget, self.sprites.bake_ms) = (budget, bake_ms);
        if done {
            0
        } else {
            self.unbaked() + 1
        }
    }

    /// Figure frames still to bake for everyone in view, begun or not.
    fn unbaked(&self) -> u32 {
        let mut seen: Vec<u64> = vec![];
        let mut left: usize = (self.sprites.sheets.iter().flat_map(|s| &s.1))
            .map(|s| s.left())
            .sum();
        for j in &self.sprites.jobs {
            seen.push(j.key);
            left += bake::total_frames(&j.look) - j.done;
        }
        for (_, l, _) in self.figures_in_view() {
            for f in [stand_in(&l), Some(l)].into_iter().flatten() {
                let k = f.key();
                if !self.sprites.ids.contains_key(&k) && !seen.contains(&k) {
                    seen.push(k);
                    left += bake::total_frames(&f);
                }
            }
        }
        left as u32
    }

    /// Everyone on screen or nearly, the dead too: how far from the player,
    /// their look and the way they face.
    fn figures_in_view(&self) -> Vec<(f32, Look, u8)> {
        let mut want: Vec<(f32, Look, u8)> = vec![];
        let onscreen = |x: f32, y: f32| {
            let (sx, sy) = self.to_screen(x, y);
            sx > -200.0 && sx < self.w + 200.0 && sy > -200.0 && sy < self.h + 300.0
        };
        for (i, e) in self.ents.iter().enumerate() {
            if e.dead || !onscreen(e.x, e.y) {
                continue;
            }
            if let Some(l) = self.look_for(i) {
                want.push((e.dist(self.ents[0].x, self.ents[0].y), l, e.anim.vdir));
            }
        }
        for c in self.corpses.iter() {
            if let Some(l) = &c.look {
                if onscreen(c.x as f32, c.y as f32) {
                    let (dx, dy) = (c.x as f32 - self.ents[0].x, c.y as f32 - self.ents[0].y);
                    want.push(((dx * dx + dy * dy).sqrt(), l.clone(), 3));
                }
            }
        }
        want
    }

    /// Go on with the sheets begun, for as long as a frame may; one that is
    /// whole is handed over.
    fn bake_sheets(&mut self) {
        let t0 = crate::now_ms();
        while let Some((what, v)) = self.sprites.sheets.first_mut() {
            match v.iter_mut().find(|s| s.left() > 0) {
                Some(s) => s.step(),
                None => {
                    let (what, v) = (*what, std::mem::take(v));
                    self.sprites.sheets.remove(0);
                    let id = self.sprites.next;
                    self.sprites.next += v.len() as u32;
                    for (k, s) in v.into_iter().enumerate() {
                        self.sprites.pending.push_back((id + k as u32, s.whole()));
                    }
                    match what {
                        Things::China => self.sprites.china = Some((id, id + 1)),
                        Things::Warm => self.sprites.warm = Some((id, id + 1)),
                        Things::Wilds => self.sprites.wilds = Some((id, id + 1)),
                        Things::Road => self.sprites.road = Some(id),
                        Things::Towns => self.sprites.towns = Some(id),
                        Things::Hill => self.sprites.hill = Some(id),
                        Things::Revue(n) => self.sprites.revue[n] = Some(id),
                    }
                }
            }
            if crate::now_ms() - t0 >= self.sprites.bake_ms {
                break;
            }
        }
    }

    /// Bake atlases for figures on screen that have none yet (a few per frame).
    fn prebake(&mut self) {
        // the player's own figure: baked through all its directions before
        // anyone else's, or on a busy first load it stays stuck facing one way
        let hero = self.look_for(0).map(|l| l.key());
        let mut want = self.figures_in_view();
        if self.sprites.props.is_none() {
            let atlas = bake::bake_props();
            let id = self.sprites.next;
            self.sprites.next += 1;
            self.sprites.props = Some(id);
            self.sprites.pending.push_back((id, atlas));
        }
        if self.sprites.great.is_none() {
            let atlas = bake::bake_great_trees();
            let id = self.sprites.next;
            self.sprites.next += 1;
            self.sprites.great = Some(id);
            self.sprites.pending.push_back((id, atlas));
        }
        // the sheets of a land's own things, once there is anyone to see
        // them: China's, those of Rome, the tropics and the desert, and the
        // wagons, carts and laden elephants
        let (px, py) = self.ents[0].tile();
        let land = self.map.realm(px, py);
        let asked = self.sprites.sheet_asked.get();
        let sheets = &self.sprites.sheets;
        let wants = |have: bool, what: Things| !have && !sheets.iter().any(|s| s.0 == what);
        let china = wants(self.sprites.china.is_some(), Things::China)
            && (self.studio.on
                || asked[0]
                || land == R_CHINA
                // (the ships are among them, and the relief stall)
                || self.map.in_vela(px, py) && self.convoys.iter().any(|c| !c.members.is_empty())
                || self.posts.iter().any(|p| !p.ents.is_empty()));
        let warm = wants(self.sprites.warm.is_some(), Things::Warm)
            && (self.studio.on || asked[1] || matches!(land, R_ROME | R_TROPICS | R_DESERT));
        if wants(self.sprites.wilds.is_some(), Things::Wilds)
            && (self.studio.on || asked[2] || land == R_NYANZA)
        {
            let two = vec![bake::wilds::sheet(), bake::wilds::great_sheet()];
            self.sprites.sheets.push((Things::Wilds, two));
        }
        let sheets = &self.sprites.sheets;
        let wants = |have: bool, what: Things| !have && !sheets.iter().any(|s| s.0 == what);
        let road = wants(self.sprites.road.is_some(), Things::Road)
            && (self.convoys.iter())
                .any(|c| c.way.0 >= crate::economy::TOWN && !c.members.is_empty());
        let revue = (self.shows.iter().find_map(|s| s.dances()))
            .or_else(|| self.fair.as_ref()?.dances())
            .filter(|&n| wants(self.sprites.revue[n].is_some(), Things::Revue(n)));
        if self.sprites.towns_asked.get() && wants(self.sprites.towns.is_some(), Things::Towns) {
            let one = vec![bake::towns::sheet()];
            self.sprites.sheets.push((Things::Towns, one));
        }
        // (as soon as it is up, wherever that is: it is a good while walking)
        let begun = self.sprites.sheets.iter().any(|s| s.0 == Things::Hill);
        if self.hill.on.is_some() && self.sprites.hill.is_none() && !begun {
            let one = vec![bake::hill::sheet()];
            self.sprites.sheets.push((Things::Hill, one));
        }
        if let Some(n) = revue {
            let one = vec![bake::revue::sheet(n)];
            self.sprites.sheets.push((Things::Revue(n), one));
        }
        if china {
            let two = vec![bake::china::small_sheet(), bake::china::great_sheet()];
            self.sprites.sheets.push((Things::China, two));
        }
        if warm {
            let two = vec![bake::warm::small_sheet(), bake::warm::great_sheet()];
            self.sprites.sheets.push((Things::Warm, two));
        }
        if road {
            let one = vec![bake::road::sheet()];
            self.sprites.sheets.push((Things::Road, one));
        }
        self.bake_sheets();
        // the pictures drawn in the studio, when there are new ones
        if std::mem::take(&mut self.studio.art_stale) {
            if let Some(id) = self.studio.art_id.take() {
                self.sprites.evicted.push_back(id);
            }
            if !self.studio.arts.is_empty() {
                let id = self.sprites.next;
                self.sprites.next += 1;
                self.studio.art_id = Some(id);
                let atlas = {
                    let (at, tall) = bake::art::lay_out(&self.studio.arts);
                    let a = bake::art::bake_art(&self.studio.arts, &at, tall);
                    self.studio.art_at = at;
                    a
                };
                self.sprites.pending.push_back((id, atlas));
            }
        }
        // the steam carriages, a frame or so at a time (`render/carriage.rs`)
        if self.near_cars() {
            self.bake_cars(1.0);
        }
        // the nearest first: they're the ones looked at
        want.sort_by(|a, b| a.0.total_cmp(&b.0));
        let now = self.clock;
        let first_dir = |vdir: u8| bake::dir_frame(vdir).0;
        let job = |key: u64, look: Look, vdir: u8| {
            let r0 = first_dir(vdir);
            let mut order = [0; bake::RDIRS];
            order[0] = r0;
            let mut k = 1;
            for r in 0..bake::RDIRS {
                if r != r0 {
                    order[k] = r;
                    k += 1;
                }
            }
            let atlas = bake::new_atlas(&look);
            BakeJob {
                key,
                look,
                atlas,
                done: 0,
                order,
                id: None,
            }
        };
        for (_, l, vdir) in want {
            let k = l.key();
            if let Some(info) = self.sprites.ids.get_mut(&k) {
                info.last = now;
                continue;
            }
            // while it waits, its kind's stock figure stands in: that is
            // baked first, ahead of everything
            if let Some(s) = stand_in(&l) {
                let sk = s.key();
                if let Some(info) = self.sprites.ids.get_mut(&sk) {
                    info.last = now;
                } else if !self.sprites.jobs.iter().any(|j| j.key == sk) {
                    self.sprites.jobs.insert(0, job(sk, s, vdir));
                }
            }
            let fresh = self.sprites.jobs.iter().filter(|j| j.id.is_none()).count();
            if self.sprites.jobs.iter().any(|j| j.key == k) || fresh >= 3 {
                continue;
            }
            self.sprites.jobs.push(job(k, l, vdir));
        }
        // bake a slice of frames per game frame so play never stalls: so many
        // frames, and no longer than so long (zoomed out, many new figures
        // come into view at once and a slow device would stutter for seconds).
        // The player's figure goes first, then any not yet shown at all; the
        // rest of an atlas already shown in one direction can wait its turn.
        let mut left = self.sprites.budget;
        let t0 = crate::now_ms();
        while left > 0
            && !self.sprites.jobs.is_empty()
            && (left == self.sprites.budget || crate::now_ms() - t0 < self.sprites.bake_ms)
        {
            let ji = self
                .sprites
                .jobs
                .iter()
                .position(|j| Some(j.key) == hero)
                .or_else(|| self.sprites.jobs.iter().position(|j| j.id.is_none()))
                .unwrap_or(0);
            let job = &mut self.sprites.jobs[ji];
            let cost = if job.look.scale > 130 {
                4
            } else if job.look.equine() {
                2
            } else {
                1
            };
            let fpd = bake::frames_per_dir(&job.look);
            let frame = job.order[job.done / fpd] * fpd + job.done % fpd;
            bake::bake_frame(&job.look, &mut job.atlas, frame);
            job.done += 1;
            left = left.saturating_sub(cost);
            let total = bake::total_frames(&job.look);
            if job.done == fpd && job.done < total && !self.sprites.whole {
                // its first direction is done: show it as it stands
                let id = self.sprites.next;
                self.sprites.next += 1;
                job.id = Some(id);
                let (ax, ay) = job.look.anchor();
                self.sprites.ids.insert(
                    job.key,
                    SpriteInfo {
                        id,
                        last: now,
                        fw: job.atlas.fw,
                        fh: job.atlas.fh,
                        ax,
                        ay,
                        dirs: 1 << job.order[0],
                        cells: vec![],
                    },
                );
                let copy = bake::Atlas {
                    w: job.atlas.w,
                    h: job.atlas.h,
                    fw: job.atlas.fw,
                    fh: job.atlas.fh,
                    rgba: job.atlas.rgba.clone(),
                };
                self.sprites.pending.push_back((id, copy));
            } else if job.done >= total {
                let job = self.sprites.jobs.remove(ji);
                let id = job.id.unwrap_or_else(|| {
                    let id = self.sprites.next;
                    self.sprites.next += 1;
                    id
                });
                // handed over packed, each frame cut down to what it holds,
                // in place of the first direction's
                let (atlas, cells) = bake::pack(job.atlas);
                let (ax, ay) = job.look.anchor();
                self.sprites.ids.insert(
                    job.key,
                    SpriteInfo {
                        id,
                        last: now,
                        fw: atlas.fw,
                        fh: atlas.fh,
                        ax,
                        ay,
                        dirs: (1 << bake::RDIRS) - 1,
                        cells,
                    },
                );
                self.sprites.pending.push_back((id, atlas));
            }
        }
        let mut gone = vec![];
        self.sprites.ids.retain(|_, v| {
            if now - v.last > 45.0 {
                gone.push(v.id);
                false
            } else {
                true
            }
        });
        self.sprites.evicted.extend(gone);
    }

    /// Which animation an entity is showing right now, and how far into it (0..1).
    fn anim_of(&self, e: &Ent) -> (Anim, f32) {
        let tau = std::f32::consts::TAU;
        let cyc = |rate: f32| (self.clock * rate + e.id as f32 * 0.37).fract();
        if e.down_t > 0.0 {
            // fall (death frames forwards), lie still, then get up (the same frames backwards)
            let t = e.down_total - e.down_t;
            let (fall, rise) = (0.45, e.down_total * 0.4);
            let ph = if t < fall {
                t / fall
            } else if e.down_t > rise {
                0.99
            } else {
                e.down_t / rise
            };
            return (Anim::Die, ph);
        }
        if e.anim.kick > 0.0 {
            return (Anim::Kick, 1.0 - e.anim.kick);
        }
        // in the air (`game/leap.rs`): thrown, flailing as they fall; leaping,
        // in mid-stride, legs gathered at the top
        if let Some(f) = self.flight(e.id) {
            let k = (f.t / f.dur).clamp(0.0, 1.0);
            return if f.thrown {
                (Anim::Die, 0.15 + 0.5 * k)
            } else {
                (Anim::Run, 0.22 + 0.12 * (1.0 - (2.0 * k - 1.0).abs()))
            };
        }
        let is_player = e.k == EK::Player;
        // a hut on its way down, or down
        if crate::game::witches::names_a_hut(e) && e.path.is_empty() {
            let down = self.hut_down(e.id);
            if down > 0.0 {
                return (Anim::Look, down * 0.999);
            }
        }
        // a load held up over the head (`game/carry.rs`)
        if is_player && self.pl.carry.is_some() {
            return (Anim::Cast, 0.3);
        }
        if is_player {
            // climbing: arms up, reaching and hauling, hand over hand
            if let (Some((_, _, up)), false) = (self.pl.climb, e.path.is_empty()) {
                let ph = (self.clock * if up { 1.6 } else { 1.1 }).fract();
                return (Anim::Cast, 0.35 + 0.5 * (1.0 - (ph * 2.0 - 1.0).abs()));
            }
            if self.pl.blocking {
                return (Anim::Block, cyc(1.0));
            }
            if let Action::Cast { t, .. } = self.pl.action {
                return (Anim::Cast, 1.0 - (t / 1.2).min(1.0));
            }
            if matches!(self.pl.action, Action::Gather { .. }) && e.path.is_empty() {
                return (Anim::Work, (self.clock * 1.5).fract());
            }
        }
        if e.anim.atk > 0.0 {
            return (Anim::Attack, 1.0 - e.anim.atk);
        }
        if e.anim.ready > 0.0 {
            return (Anim::Ready, 1.0 - e.anim.ready);
        }
        if e.anim.hurt > 0.45 {
            return (Anim::Hit, if e.anim.hurt > 0.75 { 0.0 } else { 0.6 });
        }
        // a bird on the wing
        if e.anim.air > 0.0 {
            return (Anim::Run, cyc(3.2));
        }
        let fighting = match e.k {
            EK::Player => self.pl.war,
            EK::Mon(_) => e.combat.target != 0,
            EK::Npc(_) => false,
        };
        if !e.path.is_empty() {
            let ph = (e.anim.walk.rem_euclid(tau)) / tau;
            let near_foe = fighting
                && self
                    .find(e.combat.target)
                    .map(|i| self.ents[i].dist(e.x, e.y) < 2.6)
                    .unwrap_or(false);
            if near_foe {
                return (Anim::Advance, ph);
            }
            if e.running || (matches!(e.k, EK::Mon(_)) && e.combat.target != 0) {
                return (Anim::Run, ph);
            }
            return (Anim::Walk, ph);
        }
        if e.say.t > 0.0 && matches!(e.k, EK::Npc(_)) && e.guise.is_none() {
            return (Anim::Talk, cyc(1.2));
        }
        if fighting {
            return (Anim::Stance, cyc(0.75));
        }
        // the beasts of the streets spend long spells grazing, rooting,
        // sniffing, pecking or (a cat) sitting: (how often, how long, how fast)
        if let EK::Mon(m) = e.k {
            let spell = match MONS[m].id {
                "pigeon" | "parrot" => Some((0.2, 0.45, 1.5)),
                "capybara" => Some((0.07, 0.65, 0.6)),
                "cat" => Some((0.035, 0.6, 0.4)),
                "cow" | "camel" => Some((0.04, 0.6, 0.6)),
                "sheep" => Some((0.05, 0.7, 0.7)),
                "hen" => Some((0.18, 0.5, 1.4)),
                "pig" => Some((0.08, 0.5, 1.0)),
                "dog" => Some((0.07, 0.3, 1.2)),
                // a monkey with something to eat does nothing else
                "monkey" if e.stolen.is_some() => Some((1.0, 1.0, 0.9)),
                "monkey" => Some((0.09, 0.45, 0.9)),
                // a panda at its meal does nothing else
                "panda" if e.busy_t > 0.0 => Some((1.0, 1.0, 0.7)),
                "panda" => Some((0.04, 0.15, 0.6)),
                // an elephant at its meal does nothing else; between, it
                // fans its ears
                "elephant" if e.busy_t > 0.0 => Some((1.0, 1.0, 0.45)),
                "elephant" => Some((0.03, 0.12, 0.45)),
                _ => None,
            };
            if let Some((rate, frac, speed)) = spell {
                let w = (self.clock * rate + e.id as f32 * 0.61).fract();
                return if w < frac {
                    (Anim::Look, cyc(speed))
                } else {
                    (Anim::Idle, cyc(0.6))
                };
            }
        }
        // now and then a figure glances left and right
        let w = (self.clock * 0.14 + e.id as f32 * 0.61).fract();
        if w < 0.16 {
            return (Anim::Look, w / 0.16);
        }
        (Anim::Idle, cyc(0.6))
    }

    /// Draw an entity as its baked figure; false if it has none (yet).
    fn draw_sprite(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32) -> bool {
        if self.wild_beast(c, e, sx, sy, z) {
            return true;
        }
        let Some(look) = self.look_for_ent(e) else {
            return false;
        };
        // not baked yet: what it last looked like, or a stock figure of its
        // kind, rather than a crude stand-in drawn by hand
        let look = if self.sprites.ids.contains_key(&look.key()) {
            let mut shown = self.sprites.shown.borrow_mut();
            if shown.len() > 4096 {
                shown.clear();
            }
            shown.insert(e.id, look.clone());
            look
        } else if let Some(prev) = self
            .sprites
            .shown
            .borrow()
            .get(&e.id)
            .filter(|l| l.role == look.role && self.sprites.ids.contains_key(&l.key()))
        {
            prev.clone()
        } else if let Some(s) = stand_in(&look).filter(|s| self.sprites.ids.contains_key(&s.key()))
        {
            s
        } else {
            // (an elephant or a mammoth is not shown as a man meanwhile)
            return look.body_type == bake::Body::Elephant || self.race.runner(e.id).is_some();
        };
        let Some(info) = self.sprites.ids.get(&look.key()) else {
            return false;
        };
        let (a, ph) = self.anim_of(e);
        let (frame, flip) = bake::frame_index(&look, a, ph, e.anim.vdir);
        let frame = ready_frame(info, &look, frame);
        let ghost = e.k == EK::Player && self.pl.ghost;
        let lift = if ghost {
            4.0 * z + (self.clock * 2.0).sin() * 2.0 * z
        } else {
            // a flying bird, eased up and down
            let a = e.anim.air;
            a * a * (3.0 - 2.0 * a) * crate::game::critters::FLIGHT * LH * z
        };
        // hidden, the player shows only as a faint shape
        let faint = e.k == EK::Player && self.pl.hidden;
        if faint {
            c.alpha(0.3);
        }
        if let Some((cx, cy, w, h, ax, ay)) = info.cell(frame) {
            c.sprite_src(
                info.id,
                cx,
                cy,
                w,
                h,
                ax,
                ay,
                sx,
                sy - lift,
                z,
                flip as u32 | if ghost { 2 } else { 0 },
            );
        }
        if faint {
            c.alpha(1.0);
        }
        true
    }

    fn darkness(&self) -> f32 {
        let ph = (self.time / 480.0).fract();
        // 0..0.55 day, 0.55..0.65 dusk, 0.65..0.92 night, 0.92..1 dawn
        if ph < 0.55 {
            0.0
        } else if ph < 0.65 {
            (ph - 0.55) / 0.1 * 0.62
        } else if ph < 0.92 {
            0.62
        } else {
            (1.0 - (ph - 0.92) / 0.08) * 0.62
        }
    }
    /// Are the lamps, the wall torches and the lanterns lit? From dusk till
    /// dawn: by day they stand put out.
    pub fn lamps_lit(&self) -> bool {
        self.view_light().0 > 0.15
    }
    pub fn is_night(&self) -> bool {
        self.darkness() > 0.3
    }
    /// Pagan's six four-hour periods of the day
    pub fn period(&self) -> &'static str {
        const P: [&str; 6] = [
            "Daytide",
            "Threemoons",
            "Lastebb",
            "Eventide",
            "Bloodwatch",
            "Firstebb",
        ];
        P[(((self.time / 480.0).fract() * 6.0) as usize).min(5)]
    }

    fn draw(&self, c: &mut Canvas, chunks: Option<&[(u32, f32, f32)]>) {
        let z = self.zoom;
        let t = self.clock;
        c.fill(BG);
        c.rect(0.0, 0.0, self.w, self.h);
        let cd = self.camx / 32.0;
        let cs = self.camy / 16.0;
        let dr = (self.w * 0.5 / (32.0 * z)).ceil() as i32 + 2;
        let sr = (self.h * 0.5 / (16.0 * z)).ceil() as i32 + 2;
        let (s0, s1) = (cs.floor() as i32 - sr, cs.ceil() as i32 + sr + 6);
        let (d0, d1) = (cd.floor() as i32 - dr, cd.ceil() as i32 + dr);
        let p = &self.ents[0];
        let ps = p.x + p.y;

        // ---- the ground: live water under the cached chunks, or all of it;
        // in the Void, the stars under everything
        let void = self.in_void();
        let under = self.below();
        if void {
            self.stars(c, t);
        }
        if under {
            // under the ground there is only the dark past the walls
            c.fill(0x050406ff);
            c.rect(0.0, 0.0, self.w, self.h);
        }
        match chunks {
            Some(list) => {
                if !void && !under {
                    self.pat(c, TEX_WATER, 0.0);
                    c.rect(0.0, 0.0, self.w, self.h);
                }
                for &(id, x, y) in list {
                    c.chunk_draw(id, x, y);
                }
            }
            None => self.ground_pass(c, s0, s1, d0, d1, false),
        }
        if let Some((dx, dy)) = self.dest {
            let (sx, sy) = self.scr_h(dx as f32, dy as f32, self.map.surface(dx, dy));
            let k = 0.6 + (t * 6.0).sin() * 0.15;
            c.stroke(0xfff0a0cc, 1.5);
            c.poly_s(&[
                (sx, sy - 10.0 * z * k),
                (sx + 20.0 * z * k, sy),
                (sx, sy + 10.0 * z * k),
                (sx - 20.0 * z * k, sy),
            ]);
        }

        // ---- the Proving Ground's wet and mud, and the wheels' marks
        self.course_ground(c, z, t);

        // ---- blood and gore on the ground
        for d in self.decals.iter() {
            if !self.seen(d.x.round() as i32, d.y.round() as i32) {
                continue;
            }
            let (dx, dy) = self.scr_h(
                d.x,
                d.y,
                self.map.surface(d.x.round() as i32, d.y.round() as i32),
            );
            if dx < -60.0 || dx > self.w + 60.0 || dy < -60.0 || dy > self.h + 60.0 {
                continue;
            }
            let k = if d.t < 0.0 {
                ((d.t + 1.5) / 1.5).clamp(0.15, 1.0)
            } else {
                1.0
            };
            let a = ((90.0 - d.t) / 25.0).clamp(0.0, 1.0) * 0.85;
            let (rx, ry) = (d.r * 32.0 * z * k, d.r * 16.0 * z * k);
            c.fill(with_a(d.color, a));
            c.ell(dx, dy, rx, ry);
            c.fill(with_a(shade(d.color, 0.6), a));
            c.ell(dx - rx * 0.2, dy + ry * 0.1, rx * 0.55, ry * 0.5);
            let j = (d.x * 13.0).sin();
            c.fill(with_a(d.color, a));
            c.ell(
                dx + rx * (1.1 + j * 0.2),
                dy - ry * 0.4,
                rx * 0.18,
                ry * 0.18,
            );
            c.ell(
                dx - rx * 1.05,
                dy + ry * (0.3 + j * 0.2),
                rx * 0.12,
                ry * 0.12,
            );
        }

        // ---- the wake behind a boat: rings spreading and fading on the water
        for w in self.blast.wake.iter() {
            let (tx, ty) = (w[0].round() as i32, w[1].round() as i32);
            let (sx, sy) = self.scr_h(w[0], w[1], self.map.surface(tx, ty));
            let k = w[2] / 2.6;
            let r = (0.35 + w[2] * 0.75) * 32.0 * z;
            c.outline(0, 0.0);
            c.stroke(with_a(0xd8e8f4ff, 0.6 * (1.0 - k)), self.pix.max(z * 0.9));
            c.ell_s(sx, sy, r, r * 0.5);
            if k < 0.4 {
                c.fill(with_a(0xe8f4ffff, 0.35 * (1.0 - k / 0.4)));
                c.ell(sx, sy, r * 0.5, r * 0.22);
            }
        }

        self.chalk(c, z, t);

        // ---- shadows on the ground, and where the lights are (the smoke
        // is gathered again as the fires are drawn below)
        let pools = self.shadows(c, s0, s1, d0, d1, z, t);
        self.smoke.borrow_mut().clear();
        self.roof_shade.borrow_mut().clear();
        self.beams.borrow_mut().clear();
        self.rays.borrow_mut().clear();
        self.glints.borrow_mut().clear();

        // ---- entity buckets
        let mut order: Vec<(i32, usize)> = self
            .ents
            .iter()
            .enumerate()
            // (who is nowhere near the view first: they are most)
            .filter(|(_, e)| {
                let (s, d) = (e.x + e.y, e.x - e.y);
                s > s0 as f32 - 14.0
                    && s < s1 as f32 + 14.0
                    && d > d0 as f32 - 14.0
                    && d < d1 as f32 + 14.0
            })
            .filter(|(_, e)| !e.dead && self.ent_visible(e))
            .map(|(i, e)| {
                // (one high in the air is drawn over the low things in
                // front of where they are: `game/leap.rs`)
                let lift = if self.flights.is_empty() || self.flight(e.id).is_none() {
                    0.0
                } else {
                    let (tx, ty) = e.tile();
                    ((e.anim.vz - self.map.surface(tx, ty)) * 1.6).clamp(0.0, 2.0)
                };
                ((e.x + e.y + lift).round() as i32, i)
            })
            .collect();
        order.sort_by_key(|o| o.0);
        let mut oi = 0;
        let mut lights: Vec<(f32, f32, f32, u32)> = vec![];
        self.feast_water(c, z, t, &mut lights);

        // the circle of transparency eases open or shut (`render/see.rs`)
        self.see_frame(t);
        // the building and storey the player is up in, if any: there the view
        // is cut away above their floor
        let upstairs = self.floor_view().filter(|&(_, f)| f > 0);
        // ---- pass 2: objects + entities in depth order
        let defer = self.roof_holds(s0, s1, d0, d1);
        let nb = self.map.buildings.len();
        let mut held_tiles: Vec<Vec<(i32, i32, bool)>> = vec![vec![]; nb];
        let mut held_ents: Vec<Vec<usize>> = vec![vec![]; nb];
        for s in s0..=s1 {
            for d in d0..=d1 {
                if (s + d) & 1 != 0 {
                    continue;
                }
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if !self.seen(x, y) {
                    continue;
                }
                let i = idx(x, y);
                let (sx, sy) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
                let tl = self.map.t[i];
                // ground scorched by fire (`game/blaze.rs`)
                if !self.blaze.char.is_empty() && self.blaze.char[i] > 0 {
                    self.scorch(c, x, y, sx, sy, z, t);
                }
                // drawn after the player, so able to hide them
                let in_front = (s as f32) > ps + 0.3;
                if tl == T_MOUNT {
                    // rock in front of the player turns see-through inside
                    // the circle about them, as anything else does
                    let from = c.cmd.len();
                    self.mountain(c, x, y, None, z);
                    self.veil(c, from, (s as f32) > ps + 0.3, None, z);
                }
                // the front walls of a house just behind this tile
                self.thin_walls_at(c, x, y, in_front, false, 0, z, t, &mut lights);
                if let Some((b, f)) = upstairs {
                    if self.map.buildings[b].room(x, y) {
                        // (its back walls drawn in it, after its floor and
                        // before what stands against them)
                        self.upper_tile(c, x, y, f, z, t, &mut lights);
                        continue;
                    }
                }
                self.thin_walls_at(c, x, y, in_front, true, 0, z, t, &mut lights);
                let o = self.map.o[i];
                if o == O_NONE {
                    self.clutter(c, x, y, sx, sy, tl, z);
                    if self.watch.round.is_some() {
                        self.watch_lamp(c, x, y, sx, sy, z, &mut lights);
                    }
                    // the arches under Velaquara's bridges
                    if self.map.style[i] & crate::world::vela::VBRIDGE != 0
                        && tl == T_COBBLE
                        && self.map.in_vela(x, y)
                    {
                        self.vela_bridge(c, x, y, sx, sy, z);
                    }
                }
                let deck = self.has_deck(x, y);
                if o != O_NONE || deck {
                    // what stands just east or south of a house waits for
                    // its roof, which it stands in front of
                    if let Some(&bi) = defer.get(&(x, y)) {
                        held_tiles[bi].push((x, y, in_front));
                    } else {
                        if o != O_NONE {
                            self.pass_object(c, x, y, in_front, z, t, &mut lights);
                        }
                        if deck {
                            self.deck_tile(c, (x, y), in_front, z, &mut lights);
                        }
                    }
                }
            }
            // the steam carriages, and the player at the controls of one
            if !self.garage.cars.is_empty() {
                self.cars_row(c, s, z, t, &mut lights);
            }
            for cp in self
                .corpses
                .iter()
                .filter(|cp| cp.x + cp.y == s && self.seen(cp.x, cp.y))
            {
                let (sx, sy) = self.scr_h(cp.x as f32, cp.y as f32, self.map.surface(cp.x, cp.y));
                self.corpse(c, cp, sx, sy, z);
            }
            // kegs, bottles and rubble lying or flying on this row
            if !self.blast.bodies.is_empty() {
                self.bodies_row(c, s, z, t, &mut lights);
            }
            self.erg_row(c, s, z, t, &mut lights);
            self.falls_row(c, s, z, t);
            self.hill_row(c, s, z, t, &mut lights);
            if !self.twisters.list.is_empty() {
                self.twisters_row(c, s, z, t);
            }
            while oi < order.len() && order[oi].0 <= s {
                // (at the controls of a carriage, the player is drawn with it)
                if order[oi].1 == 0 && self.pl.driving.is_some() {
                    oi += 1;
                    continue;
                }
                let k = order[oi].1;
                match defer.get(&self.ents[k].tile()) {
                    Some(&bi) => held_ents[bi].push(k),
                    None => self.pass_ent(c, k, z, t, &mut lights),
                }
                oi += 1;
            }
            // the near rails of the bridges, before whoever is on them
            for d in d0..=d1 {
                let (x, y) = ((s + d) / 2, (s - d) / 2);
                if (s + d) & 1 == 0 && self.seen(x, y) && self.near_rail(x, y) {
                    self.bridge_front(c, x, y, z);
                }
            }
            // roofs close over everything inside once their front corner is
            // reached; one whose front corner lies below the last row drawn
            // may still reach up into view, over the bottom of the screen,
            // and is put down with that row (it is in front of all of it)
            for (bi, b) in self.map.buildings.iter().enumerate() {
                let front = b.x + b.w - 1 + b.y + b.h - 1;
                let below = s == s1 && front > s1 && b.x + b.y <= s1 + ROOF_REACH;
                if (front == s || below) && self.seen(b.x, b.y) {
                    self.roof(c, b, z);
                }
                if front == s || below || s == s1 {
                    // and then what stood before it, waiting
                    for (x, y, f) in std::mem::take(&mut held_tiles[bi]) {
                        if self.map.o[idx(x, y)] != O_NONE {
                            self.pass_object(c, x, y, f, z, t, &mut lights);
                        }
                        self.deck_tile(c, (x, y), f, z, &mut lights);
                    }
                    for k in std::mem::take(&mut held_ents[bi]) {
                        self.pass_ent(c, k, z, t, &mut lights);
                    }
                }
            }
        }
        // (Maidenburg's towers reach up from below the view)
        self.dom_below(c, s1, z, &mut lights);
        while oi < order.len() {
            oi += 1;
        }

        // ---- effects (their lights, from here on, are up in the air: a
        // fireball over a roof lights it; `night_layer`, `light_pools`)
        AIR_FROM.with(|a| a.set(lights.len()));
        self.feast_flash(z, &mut lights);
        for f in self.fx.iter() {
            if !self.seen(f.x0.round() as i32, f.y0.round() as i32) {
                continue;
            }
            self.effect(c, f, z, t, &mut lights);
        }
        // the blasts' fire and what they throw up, and fires burning
        self.blast_fx(c, z, t, &mut lights);
        self.flames(c, z, t, &mut lights);
        self.bolts(c, z, &mut lights);
        self.fair_air(c, z);

        // ---- smoke rising from the fires, over everything it rises past
        self.draw_smoke(c, z, t);

        // ---- the fires' light pooling on the ground and on folk near them
        c.outline(0, 0.0);
        // (the shadow pass found the lamps and fires that stand; to them go
        // the lights that move or come and go: spells, fires burning, blasts,
        // carriages, the train, what the night layer also cuts the dark for)
        let on_ground = ground_lights(lights.len());
        // a scene is lit by the moon where the camera looks, whoever holds
        // the lantern (`game/scene.rs`)
        if self.in_scene() && self.is_night() {
            lights.push((self.w / 2.0, self.h / 2.0, 230.0, 0x2c3446ff));
        }
        let mut all = pools;
        for l in &lights[..on_ground] {
            if !all.contains(l) {
                all.push(*l);
            }
        }
        self.light_pools(c, &all, &lights[on_ground..], z, t);

        // ---- Pagan-style perpetual twilight: violet haze and a dark vignette
        // (no mist or ash drifts about under a roof)
        let house = self.house_shapes(z);
        // (none of it under the ground or out among the stars: no open sky)
        let (qx, qy) = self.ents[0].tile();
        let sky = !self.map.below(qx, qy) && !self.map.in_void(qx, qy) && !self.studio.bright();
        let layer = sky && self.outdoors_begin(c, &house);
        // drifting fog banks, thick and dark in the Shadow
        let gv = self.gloom_view;
        let fog = if gv > 0.02 {
            with_a(0x4a3a58ff, (10.0 + gv * 26.0) / 255.0)
        } else {
            // (after dark only a breath of it: a pale wash muddies the night)
            with_a(0xa8a09000, 0.04 * (1.0 - self.view_light().0 / 0.52 * 0.7))
        };
        for i in 0..if sky { 6 + (gv * 6.0) as i32 } else { 0 } {
            let fi = i as f32;
            let fx = (h2(i, 3, 1) * (self.w + 500.0) + t * (5.0 + fi)) % (self.w + 500.0) - 250.0;
            let fy = h2(i, 5, 2) * self.h;
            c.haze(fx, fy, 300.0 * z, 80.0 * z, fog);
            c.haze(fx + 90.0 * z, fy + 20.0 * z, 210.0 * z, 58.0 * z, fog);
        }
        // falling ash and the odd ember (in the same layer as the banks)
        let px1 = self.pix.max(1.0);
        for i in 0..if sky { 44 + (gv * 90.0) as i32 } else { 0 } {
            let (a, b) = (h2(i, 11, 3), h2(i, 13, 4));
            let ax = (a * self.w + t * (6.0 + b * 10.0) + (t * 0.7 + fi32(i)).sin() * 12.0)
                .rem_euclid(self.w);
            let ay = (b * self.h + t * (10.0 + a * 14.0)).rem_euclid(self.h);
            c.fill(if i % 9 == 0 {
                with_a(0xff7a30ff, 0.5 + (t * 6.0 + fi32(i)).sin() * 0.3)
            } else {
                0x9a948870
            });
            c.rect(ax, ay, 1.5 * px1, 1.5 * px1);
        }
        if layer {
            self.outdoors_end(c, &house);
        }
        c.fill(0x2a120a16);
        c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        if gv > 0.02 {
            c.fill(with_a(GLOOM, gv * 0.3));
            c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        }
        c.dark(
            self.w / 2.0,
            self.h / 2.0,
            self.w.min(self.h) * (0.34 - gv * 0.1),
            self.w.max(self.h) * 0.75,
            // (less of it after dark, when the corners are dark enough)
            0.38 * (1.0 - self.view_light().0.min(0.62)) + gv * 0.3,
            0x050302ff,
        );

        // the hour, the weather and the forest's shade
        self.draw_sky(c, z, t, &lights);
        self.twister_gloom(c);

        // ---- overhead texts, bars, floats (above everything)
        let tid = p.combat.target;
        for e in self.ents.iter() {
            // (where they are first: most are nowhere near)
            let (sx, sy) = self.scr_h(e.x, e.y, e.anim.vz);
            if sx < -100.0 || sx > self.w + 100.0 || sy < -100.0 || sy > self.h + 200.0 {
                continue;
            }
            if e.dead || !self.ent_visible(e) {
                continue;
            }
            let size = self.ent_size(e);
            let top = sy - (44.0 * size * ZS + 18.0) * z;
            let ts = (12.0 * z.max(0.85)).min(16.0);
            let targeted = e.id == tid && tid != 0;
            let show_bar = targeted
                || (e.hp < e.mhp && e.k != EK::Player && matches!(e.k, EK::Mon(_)))
                || (e.k == EK::Player && e.hp < e.mhp && !self.pl.ghost);
            if show_bar {
                let bw = 30.0 * z;
                c.fill(0x000000b0);
                c.rect(
                    sx - bw / 2.0 - 1.0,
                    top - 1.0,
                    bw + 2.0,
                    5.0 * z.max(0.8) + 2.0,
                );
                c.fill(0xc02020ff);
                c.rect(sx - bw / 2.0, top, bw, 5.0 * z.max(0.8));
                c.fill(if e.k == EK::Player {
                    0x3070ffff
                } else {
                    0x30d040ff
                });
                c.rect(
                    sx - bw / 2.0,
                    top,
                    bw * (e.hp.max(0) as f32 / e.mhp.max(1) as f32),
                    5.0 * z.max(0.8),
                );
            }
            if targeted {
                let col = match e.k {
                    EK::Mon(m) if MONS[m].karma < 0 => 0xff5050ff,
                    EK::Mon(_) => 0xc8c8c8ff,
                    _ => 0x60a0ffff,
                };
                c.text(sx, top - 6.0 * z, ts, 0, &e.name, 0x000000ff);
                let _ = col;
                c.stroke(with_a(col, 0.9), 2.0);
                c.ell_s(sx, sy, 16.0 * z * size.max(0.7), 7.0 * z * size.max(0.7));
            }
            if let Some(p) = self
                .plaything(e.id)
                .filter(|p| p.0 == crate::game::streets::Play::Kite)
            {
                self.play_with(c, e, p, sx, sy, z, self.clock);
            }
            if e.say.t > 0.0 && !e.say.text.is_empty() {
                let a = (e.say.t * 2.0).min(1.0);
                c.alpha(a);
                c.fill(e.say.col);
                c.text(
                    sx,
                    top - if targeted { 22.0 } else { 8.0 } * z,
                    ts,
                    0,
                    &e.say.text,
                    0x000000ff,
                );
                c.alpha(1.0);
            }
        }
        for cp in self.corpses.iter().filter(|cp| cp.player) {
            let (sx, sy) = self.scr_h(cp.x as f32, cp.y as f32, self.map.surface(cp.x, cp.y));
            c.fill(0xffd070ff);
            c.text(
                sx,
                sy - 16.0 * z,
                (11.0 * z).max(10.0),
                0,
                "your corpse",
                0x000000ff,
            );
        }
        for f in self.floats.iter() {
            let (sx, sy) = self.scr_h(
                f.x,
                f.y,
                self.map.surface(f.x.round() as i32, f.y.round() as i32),
            );
            c.alpha((1.2 - f.t).min(1.0));
            c.fill(f.color);
            c.text(
                sx + 10.0 * z,
                sy - (50.0 + f.t * 40.0) * z,
                (14.0 * z).max(12.0),
                0,
                &f.text,
                0x000000ff,
            );
            c.alpha(1.0);
        }
        self.quest_glints(c, z, t);
        if self.studio.on {
            self.studio_overlay(c, z, t);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn ground(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        tl: u8,
        _sh: u8,
        z: f32,
        _t: f32,
    ) {
        let lz = LH * z;
        let cn = self.map.corners(x, y);
        let base = self.map.level(x, y) as f32;
        // the Void: nothing, and the stars behind
        if tl == T_VOID {
            return;
        }
        if tl == T_MOUNT {
            // rock underfoot, under the mountain drawn over it later: where
            // the rock's edge and the ground's don't quite meet, rock shows
            // through rather than the sky colour
            let pts = self.diamond(sx, sy, &cn);
            self.pat(c, TEX_CRAG, base * lz);
            c.poly(&pts);
            c.fill(0x0c0a2070);
            c.poly(&pts);
        } else {
            let pts = self.diamond(sx, sy, &cn);
            self.pat(c, self.ground_tex(x, y, tl), base * lz);
            c.poly(&pts);
        }
        self.ledges(c, x, y, sx, sy, &cn, z);
    }

    /// A tile's top, its corners raised to their levels.
    fn diamond(&self, sx: f32, sy: f32, cn: &[f32; 4]) -> [(f32, f32); 4] {
        let z = self.zoom;
        let (hw, hh, lz) = (32.0 * z + 0.7, 16.0 * z + 0.7, LH * z);
        [
            (sx, sy - hh - cn[0] * lz),
            (sx + hw, sy - cn[1] * lz),
            (sx, sy + hh - cn[2] * lz),
            (sx - hw, sy - cn[3] * lz),
        ]
    }
    /// whether `ledges` would draw anything for this tile
    fn has_ledges(&self, x: i32, y: i32, cn: &[f32; 4]) -> bool {
        let n1 = self.map.corners(x + 1, y);
        let n2 = self.map.corners(x, y + 1);
        cn[1] > n1[0] + 0.01 || cn[2] > n1[3] + 0.01 || cn[3] > n2[0] + 0.01 || cn[2] > n2[1] + 0.01
    }

    /// Rock faces where this tile stands above its front neighbours.
    #[allow(clippy::too_many_arguments)]
    fn ledges(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, cn: &[f32; 4], z: f32) {
        let hw = 32.0 * z + 0.7;
        let hh = 16.0 * z + 0.7;
        let lz = LH * z;
        let n1 = self.map.corners(x + 1, y);
        if cn[1] > n1[0] + 0.01 || cn[2] > n1[3] + 0.01 {
            let face = [
                (sx + hw, sy - cn[1] * lz),
                (sx, sy + hh - cn[2] * lz),
                (sx, sy + hh - n1[3] * lz),
                (sx + hw, sy - n1[0] * lz),
            ];
            // a slope's side is an earth bank, a full step is rock
            if cn[1] <= n1[0] + 0.01 || cn[2] <= n1[3] + 0.01 {
                self.pat(
                    c,
                    self.ground_tex(x, y, self.map.tile(x, y)),
                    self.map.level(x, y) as f32 * lz,
                );
            } else {
                self.face_pat(c, TEX_CLIFF, true);
            }
            c.poly(&face);
            c.fill(0x00000030);
            c.poly(&face);
            self.ledge_lip(c, x, y, &face, 1, z);
        }
        let n2 = self.map.corners(x, y + 1);
        if cn[3] > n2[0] + 0.01 || cn[2] > n2[1] + 0.01 {
            let face = [
                (sx - hw, sy - cn[3] * lz),
                (sx, sy + hh - cn[2] * lz),
                (sx, sy + hh - n2[1] * lz),
                (sx - hw, sy - n2[0] * lz),
            ];
            // a slope's side is an earth bank, a full step is rock
            if cn[3] <= n2[0] + 0.01 || cn[2] <= n2[1] + 0.01 {
                self.pat(
                    c,
                    self.ground_tex(x, y, self.map.tile(x, y)),
                    self.map.level(x, y) as f32 * lz,
                );
            } else {
                self.face_pat(c, TEX_CLIFF, false);
            }
            c.poly(&face);
            c.fill(0x00000070);
            c.poly(&face);
            self.ledge_lip(c, x, y, &face, 2, z);
        }
    }

    /// The top of a ledge's face: the ground above curling over its edge in
    /// a ragged lip, a lit rim, and the foot of the face in shadow, so a
    /// step of rock reads as the edge of a terrace.
    fn ledge_lip(&self, c: &mut Canvas, x: i32, y: i32, face: &[(f32, f32); 4], k: i32, z: f32) {
        let ink = self.pix.max(z);
        let tl = self.map.tile(x, y);
        let drop = |i: usize| (face[3 - i].1 - face[i].1).max(0.0);
        // the foot, darker where it meets the ground below
        let foot = |f: f32| {
            [
                (face[3].0, face[3].1 - drop(0) * f),
                (face[2].0, face[2].1 - drop(1) * f),
                face[2],
                face[3],
            ]
        };
        c.fill(0x0000002c);
        c.poly(&foot(0.45));
        c.fill(0x00000030);
        c.poly(&foot(0.2));
        if tl != T_MOUNT && tl != T_WATER && drop(0) > 4.0 * z && drop(1) > 4.0 * z {
            let n = 8;
            let mut pts = Vec::with_capacity(2 * n + 2);
            let lerp = |a: (f32, f32), b: (f32, f32), t: f32| {
                (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
            };
            for i in 0..=n {
                pts.push(lerp(face[0], face[1], i as f32 / n as f32));
            }
            for i in (0..=n).rev() {
                let t = i as f32 / n as f32;
                let (px, py) = lerp(face[0], face[1], t);
                let d = (1.2 + h2(x * 2 + k, y * 2 - k, i as i32) * 3.2) * z;
                pts.push((px, py + d.min(drop(0).min(drop(1)) * 0.5)));
            }
            self.pat(
                c,
                self.ground_tex(x, y, tl),
                self.map.level(x, y) as f32 * LH * z,
            );
            c.poly(&pts);
            c.fill(0x00000030);
            c.poly(&pts);
            // the rim catches the light
            c.stroke(0xd8d0a03a, ink);
            c.line(face[0].0, face[0].1 + ink, face[1].0, face[1].1 + ink);
        }
        c.stroke(INK, ink);
        c.line(face[0].0, face[0].1, face[1].0, face[1].1);
    }

    /// Ragged border of a tile's texture spilling into a lower-priority neighbour,
    /// so terrain types blend instead of meeting on the diamond grid.
    #[allow(clippy::too_many_arguments)]
    fn fringe(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        tl: u8,
        dir: (i32, i32),
        z: f32,
    ) {
        let lift = self.map.level(x, y) as f32 * LH * z;
        let sy = sy - lift;
        let pt = |u: f32, v: f32| (sx + (u - v) * 32.0 * z, sy - 16.0 * z + (u + v) * 16.0 * z);
        let edge = |s: f32, d: f32| match dir {
            (1, 0) => (1.0 + d, s),
            (-1, 0) => (-d, s),
            (0, 1) => (s, 1.0 + d),
            _ => (s, -d),
        };
        let (kx, ky) = (x * 2 + dir.0, y * 2 + dir.1);
        // a smooth, wandering line rather than a row of spikes: random
        // depths at a few knots, eased between them
        let n = 12;
        let knots = 4;
        let depth = |k: usize| -> f32 {
            if k == 0 || k == n {
                return 0.0;
            }
            let f = k as f32 / n as f32 * knots as f32;
            let (i, u) = (f.floor() as i32, f.fract());
            let u = u * u * (3.0 - 2.0 * u);
            let a = 0.08 + h2(kx, ky, i) * 0.26;
            let b = 0.08 + h2(kx, ky, i + 1) * 0.26;
            // taper to nothing at the corners, so neighbouring edges meet
            let taper = (k.min(n - k) as f32 / 2.0).min(1.0);
            (a + (b - a) * u) * taper + (h2(kx, ky, k as i32 + 40) - 0.5) * 0.05 * taper
        };
        let mut pts = Vec::with_capacity(2 * n + 2);
        for k in 0..=n {
            let (u, v) = edge(k as f32 / n as f32, -0.02);
            pts.push(pt(u, v));
        }
        for k in (0..=n).rev() {
            let (u, v) = edge(k as f32 / n as f32, depth(k));
            pts.push(pt(u, v));
        }
        self.pat(c, self.ground_tex(x, y, tl), lift);
        c.poly(&pts);
        if self.map.tile(x + dir.0, y + dir.1) == T_WATER {
            // foam along the shore's own ragged line, and a fainter line a
            // little way out on the water
            let ink = self.pix.max(z);
            c.stroke(0xc8d4d880, 1.4 * ink);
            let foam: Vec<(f32, f32)> = pts[n + 1..].to_vec();
            c.poly_s(&foam);
            let out: Vec<(f32, f32)> = (0..=n)
                .rev()
                .filter(|&k| k > 0 && k < n)
                .map(|k| {
                    let w = (h2(kx, ky, k as i32 + 80) - 0.5) * 0.03;
                    let (u, v) = edge(k as f32 / n as f32, depth(k) + 0.1 + w);
                    pt(u, v)
                })
                .collect();
            c.stroke(0xb8c8d038, ink);
            c.poly_s(&out);
        }
    }

    /// set a world-anchored texture pattern as the fill
    fn pat(&self, c: &mut Canvas, tex: u32, lift: f32) {
        let z = self.zoom;
        let mut e = -self.camx * z + self.w / 2.0;
        let f = -self.camy * z + self.h / 2.0 - lift;
        if tex == TEX_WATER {
            e += (self.clock * 4.0).rem_euclid(128.0) * z;
        }
        c.pattern(tex, z, 0.0, 0.0, z, e, f);
    }
    /// textured vertical face; `right` faces slope up to the right
    fn face_pat(&self, c: &mut Canvas, tex: u32, right: bool) {
        let z = self.zoom;
        let e = -self.camx * z + self.w / 2.0;
        let f = -self.camy * z + self.h / 2.0;
        c.pattern(tex, z, if right { -0.5 * z } else { 0.5 * z }, 0.0, z, e, f);
    }

    /// How deep into a range the snow comes down to, by the season: the
    /// high peaks in summer, the upper slopes in spring and autumn, further
    /// down in winter. None in the tropics.
    fn snow_line(&self, x: i32, y: i32) -> u8 {
        if self.map.tropic(x, y) || self.map.in_desert(x, y) {
            return u8::MAX;
        }
        if self.map.in_norse(x, y) {
            return 1;
        }
        match self.sim.season(crate::sim::Sim::day(self.time)) {
            "winter" => 3,
            "summer" => 5,
            _ => 4,
        }
    }

    /// The height (in ground levels) of the rock at a corner of the
    /// mountain tiles: the corner at the top of tile (vx, vy) as drawn. It is
    /// the mean of the four tiles that meet there (open ground at its own
    /// level), so the rock rises out of the ground at a range's edge, and
    /// inside a range the corners are pushed about and now and then thrown
    /// up into a crag or a summit.
    fn rock_vertex(&self, vx: i32, vy: i32) -> f32 {
        let mut sum = 0.0;
        let mut dmin = u8::MAX;
        for (x, y) in [(vx - 1, vy - 1), (vx, vy - 1), (vx - 1, vy), (vx, vy)] {
            let t = self.map.tile(x, y);
            sum += if t == T_MOUNT {
                self.map.surface(x, y)
            } else if t == T_WATER {
                0.0
            } else {
                self.map.level(x, y) as f32
            };
            dmin = dmin.min(if t == T_MOUNT {
                self.map.rock_depth(x, y)
            } else {
                0
            });
        }
        let mut h = sum / 4.0;
        if dmin >= 1 {
            let d = dmin.min(4) as f32;
            h += (h2(vx, vy, 77) - 0.5) * 0.9 * d;
            if dmin >= 3 && h2(vx, vy, 78) < 0.3 {
                h += (1.0 + h2(vx, vy, 79) * 1.6) * (dmin - 2).min(3) as f32;
            }
        }
        h
    }

    /// The height of the rock halfway along a tile edge or at a tile's
    /// middle, in ground levels: the mean of the corners it lies between,
    /// pushed up or down by as much as the rock is deep there (nothing at a
    /// range's edge, so the rock still meets the ground). `hx`, `hy` are
    /// in half tiles, odd on the axis the point lies halfway along; the
    /// tiles that share an edge agree on its middle.
    fn rock_mid(&self, hx: i32, hy: i32, mean: f32) -> f32 {
        let depth = |x: i32, y: i32| -> u8 {
            if self.map.tile(x, y) == T_MOUNT {
                self.map.rock_depth(x, y)
            } else {
                0
            }
        };
        let d = match (hx & 1, hy & 1) {
            // a tile's middle
            (1, 1) => depth(hx >> 1, hy >> 1),
            // halfway along an edge running down-right: the tiles above and below it
            (1, _) => depth(hx >> 1, (hy >> 1) - 1).min(depth(hx >> 1, hy >> 1)),
            // halfway along an edge running down-left
            _ => depth((hx >> 1) - 1, hy >> 1).min(depth(hx >> 1, hy >> 1)),
        };
        if d == 0 {
            return mean;
        }
        let d = d.min(4) as f32;
        mean + (h2(hx, hy, 81) - 0.45) * 0.55 * d
    }

    /// A mountain tile: its piece of the range's rock. The tile is a 3x3
    /// grid of heights (`rock_vertex` at its corners, `rock_mid` between),
    /// so each tile is four small quads, each cut along its higher diagonal
    /// into two faces, and the rock breaks up into crags and gullies rather
    /// than a few big planes. Each face is lit by which way it slopes, from
    /// the upper left like everything else, in a few hard steps; steep faces
    /// carry the bedded crag texture laid along the slope's contour, so the
    /// strata run round the mountain; gentle ones the plain rock; above the
    /// season's snow line, snow.
    #[allow(clippy::too_many_arguments)]
    ///
    /// `cut`: the rock stands between the player and the eye, and they stand
    /// this high; the faces above them are cut back to a faint glass so they
    /// show through, while the rock below them stays solid.
    fn mountain(&self, c: &mut Canvas, x: i32, y: i32, cut: Option<f32>, z: f32) {
        let pt = |hx: i32, hy: i32, h: f32| -> ([f32; 3], (f32, f32)) {
            let (wx, wy) = (hx as f32 * 0.5 - 0.5, hy as f32 * 0.5 - 0.5);
            let (px, py) = self.to_screen(wx, wy);
            ([wx, wy, h * 0.44], (px, py - h * LH * z))
        };
        let corner = [
            self.rock_vertex(x, y),
            self.rock_vertex(x + 1, y),
            self.rock_vertex(x, y + 1),
            self.rock_vertex(x + 1, y + 1),
        ];
        // g[j][i]: i across (x), j down (y), in half tiles from the tile's top
        let mut g = [[([0.0f32; 3], (0.0f32, 0.0f32)); 3]; 3];
        let (bx, by) = (x * 2, y * 2);
        g[0][0] = pt(bx, by, corner[0]);
        g[0][2] = pt(bx + 2, by, corner[1]);
        g[2][0] = pt(bx, by + 2, corner[2]);
        g[2][2] = pt(bx + 2, by + 2, corner[3]);
        g[0][1] = pt(
            bx + 1,
            by,
            self.rock_mid(bx + 1, by, (corner[0] + corner[1]) / 2.0),
        );
        g[2][1] = pt(
            bx + 1,
            by + 2,
            self.rock_mid(bx + 1, by + 2, (corner[2] + corner[3]) / 2.0),
        );
        g[1][0] = pt(
            bx,
            by + 1,
            self.rock_mid(bx, by + 1, (corner[0] + corner[2]) / 2.0),
        );
        g[1][2] = pt(
            bx + 2,
            by + 1,
            self.rock_mid(bx + 2, by + 1, (corner[1] + corner[3]) / 2.0),
        );
        let mean = corner.iter().sum::<f32>() / 4.0;
        g[1][1] = pt(bx + 1, by + 1, self.rock_mid(bx + 1, by + 1, mean));
        let snow_at = {
            let sl = self.snow_line(x, y);
            if sl == u8::MAX {
                f32::INFINITY
            } else {
                let i = idx(x, y);
                self.map.mbase.get(i).copied().unwrap_or(0) as f32 + rock_height(sl) - 0.3
            }
        };
        let mined = self.map.res[idx(x, y)] == 0;
        let l = {
            let (a, b, cz) = (-0.7f32, -0.35f32, 0.6f32);
            let m = (a * a + b * b + cz * cz).sqrt();
            [a / m, b / m, cz / m]
        };
        c.outline(0, 0.0);
        let pw = self.pix.max(z);
        // the four small quads back to front: the far one, the two beside,
        // the near one; zoomed far out (where a crag is a few pixels and
        // the ranges fill the screen) the tile's own corners make one quad
        let fine = z >= 0.7;
        let quads: &[(usize, usize)] = if fine {
            &[(0, 0), (1, 0), (0, 1), (1, 1)]
        } else {
            &[(0, 0)]
        };
        for &(qi, qj) in quads {
            let st = if fine { 1 } else { 2 };
            // top, right, bottom, left as drawn
            let q = [
                g[qj][qi],
                g[qj][qi + st],
                g[qj + st][qi + st],
                g[qj + st][qi],
            ];
            // split along the higher diagonal: a ridge, not a valley
            let tris: [[usize; 3]; 2] = if q[0].0[2] + q[2].0[2] >= q[1].0[2] + q[3].0[2] {
                [[0, 1, 2], [0, 2, 3]]
            } else {
                [[0, 1, 3], [1, 2, 3]]
            };
            let mut lits = [0.0f32; 2];
            let mut glass = false;
            for (ti, t) in tris.iter().enumerate() {
                let (a, b, d) = (q[t[0]].0, q[t[1]].0, q[t[2]].0);
                let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let w = [d[0] - a[0], d[1] - a[1], d[2] - a[2]];
                let mut n = [
                    u[1] * w[2] - u[2] * w[1],
                    u[2] * w[0] - u[0] * w[2],
                    u[0] * w[1] - u[1] * w[0],
                ];
                if n[2] < 0.0 {
                    n = [-n[0], -n[1], -n[2]];
                }
                let nm = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
                let lit = ((n[0] * l[0] + n[1] * l[1] + n[2] * l[2]) / nm).clamp(0.0, 1.0);
                lits[ti] = lit;
                let up = n[2] / nm;
                // stepped, as a pixel artist would shade it: graded against
                // how level ground is lit, so the slopes facing the light
                // stand out bright from those turned away
                let rel = (1.0 + (lit - l[2]) * 2.8).clamp(0.25, 1.45);
                let k = [0.3, 0.5, 0.72, 0.92, 1.12, 1.36]
                    [(((rel - 0.25) / 1.2 * 6.0) as usize).min(5)];
                let pts = [q[t[0]].1, q[t[1]].1, q[t[2]].1];
                let hm = (a[2] + b[2] + d[2]) / 3.0 / 0.44;
                if cut.is_some_and(|ph| hm > ph + 0.5) {
                    // one flat pane in the face's own light, no texture
                    // over texture to show the faces behind it
                    c.fill(with_a(shade(0x5a5048ff, k), 0.3));
                    c.poly(&pts);
                    glass = true;
                    continue;
                }
                // snow lies on the gentler slopes above the line, sheer rock
                // shows through it
                // how thick the snow lies: more the higher above the line
                // and the gentler the slope; sheer rock shows through it
                let snow = ((hm - snow_at) * 0.8 + 0.5).clamp(0.0, 1.0)
                    * ((up - 0.42) * 3.0).clamp(0.0, 1.0);
                self.crag_pat(c, n, hm * LH * z);
                c.poly(&pts);
                // (the range's warm grey-brown is in the crag texture itself)
                // the Burning Sea's is sandstone, and red about Hajar
                if self.map.in_erg(x, y) {
                    let red = self.map.erg_place(x, y) == 2;
                    c.fill(if red { 0xb84c2890 } else { 0xb88c5480 });
                    c.poly(&pts);
                }
                if snow > 0.05 {
                    c.fill(with_a(0xd4dae4ff, snow * 0.8));
                    c.poly(&pts);
                }
                // the shade turns cool and violet, the light warm
                if k < 1.0 {
                    c.fill(with_a(0x0c0a20ff, (1.0 - k) * 0.85));
                    c.poly(&pts);
                } else if k > 1.0 {
                    c.fill(with_a(0xffe8c0ff, (k - 1.0) * 0.55));
                    c.poly(&pts);
                }
                if mined {
                    c.fill(0x00000050);
                    c.poly(&pts);
                }
            }
            // a crisp line along the fold where the light breaks sharply over it
            if !glass && (lits[0] - lits[1]).abs() > 0.3 {
                let (i, j) = if tris[0] == [0, 1, 2] { (0, 2) } else { (1, 3) };
                c.stroke(0x0a081890, pw);
                c.line(q[i].1 .0, q[i].1 .1, q[j].1 .0, q[j].1 .1);
            }
        }
        // ink where the rock stands out against what is behind it: along
        // the back edges much higher than the tile behind them
        c.stroke(INK, pw);
        let ci = [corner[0], corner[1], corner[2]];
        for (nx, ny, row) in [(x - 1, y, false), (x, y - 1, true)] {
            let behind = self.map.tile(nx, ny) != T_MOUNT
                || self.map.surface(nx, ny) + 1.5 < self.map.surface(x, y);
            let (h0, h1) = if row { (ci[0], ci[1]) } else { (ci[0], ci[2]) };
            if cut.is_none() && behind && (h0 + h1) / 2.0 > self.map.level(nx, ny) as f32 + 0.6 {
                for k in 0..2 {
                    let (p0, p1) = if row {
                        (g[0][k].1, g[0][k + 1].1)
                    } else {
                        (g[k][0].1, g[k + 1][0].1)
                    };
                    c.line(p0.0, p0.1, p1.0, p1.1);
                }
            }
        }
        c.outline(INK, pw);
    }

    /// The crag texture as the fill of a sloping face with normal `n`: its
    /// rows laid along the face's contour as it shows on screen (so the
    /// beds of the rock run level round the mountain) and its columns
    /// straight down, anchored to the world and lifted with the face.
    fn crag_pat(&self, c: &mut Canvas, n: [f32; 3], lift: f32) {
        let z = self.zoom;
        // the contour runs across the slope: perpendicular to its fall
        let (cx, cy) = (-n[1], n[0]);
        // on screen
        let (dx, dy) = ((cx - cy) * 32.0, (cx + cy) * 16.0);
        let (dx, dy) = if dx < 0.0 { (-dx, -dy) } else { (dx, dy) };
        let sk = if dx.abs() < 1e-3 {
            0.0
        } else {
            (dy / dx).clamp(-0.7, 0.7)
        };
        let e = -self.camx * z + self.w / 2.0;
        let f = -self.camy * z + self.h / 2.0 - lift;
        c.pattern(TEX_CRAG, z, sk * z, 0.0, z, e, f);
    }

    /// Grass tufts, ferns, pebbles and twigs scattered over open ground, as
    /// Pagan's wilds are littered with small things.
    #[allow(clippy::too_many_arguments)]
    fn clutter(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, tl: u8, z: f32) {
        let Some(pid) = self.sprites.props else {
            return;
        };
        if self.map.in_town(x, y) && tl != T_GRASS {
            return;
        }
        let h = ((x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b))
            .wrapping_mul(0xc2b2_ae35);
        let r = (h >> 24) as usize; // 0..255
                                    // the winter's snow covers all but the odd tall tuft and the twigs
        let snowed = self.season_at(x, y) == Some(3);
        let k = match tl {
            T_GRASS if snowed && r < 18 => bake::P_TUFT + 2,
            T_GRASS | T_SAND if snowed => return,
            T_DIRT if snowed && (40..60).contains(&r) => bake::P_TWIGS,
            T_DIRT if snowed => return,
            T_GRASS if r < 70 => bake::P_TUFT + r % 3,
            T_GRASS if r < 84 => bake::P_FERN,
            T_GRASS if r < 92 => bake::P_PEBBLES + r % 2,
            T_DIRT if r < 40 => bake::P_PEBBLES + r % 2,
            T_DIRT if r < 60 => bake::P_TWIGS,
            T_DIRT if r < 75 => bake::P_TUFT + r % 3,
            T_SAND if r < 30 => bake::P_PEBBLES + r % 2,
            _ => return,
        };
        // somewhere inside the tile, not always its middle
        let (ox, oy) = (
            ((h >> 4) & 15) as f32 / 15.0 - 0.5,
            ((h >> 8) & 15) as f32 / 15.0 - 0.5,
        );
        let (px, py) = (sx + (ox - oy) * 22.0 * z, sy + (ox + oy) * 11.0 * z);
        let (ax, ay) = bake::PROP_ANCHOR;
        c.outline(0, 0.0);
        c.sprite(
            pid,
            k,
            bake::PROP_FW,
            bake::PROP_FH,
            ax,
            ay,
            px,
            py,
            z,
            (h >> 12) & 1,
        );
    }

    /// What the shop sign at a tile says.
    fn sign_label(&self, x: i32, y: i32) -> Option<&'static str> {
        if let Some(s) = self.studio.sign_at(x, y) {
            return Some(s);
        }
        self.map
            .buildings
            .iter()
            .find(|b| b.part_of.is_none() && b.x + 4 == x && b.y + 6 == y)
            .map(|b| match (b.vendor, b.style) {
                (V_SMITH, _) => "SMITH",
                (V_MAGE, _) => "MAGE",
                (V_PROV, 2) => "INN",
                (V_PROV, WALL_MANDAPA | WALL_MOONHALL) => "DANCING",
                (V_PROV, _) => "GOODS",
                (V_HEALER, _) => "HEALER",
                (V_BANKER, _) => "BANK",
                (V_BARKEEP, _) => "PUB",
                (V_LIBRARIAN, _) => "BOOKS",
                _ => "",
            })
    }

    /// Torches and banners hung on the outside faces of a wall.
    #[allow(clippy::too_many_arguments)]
    /// Merlons along every edge of a castle wall's walk that faces open
    /// ground or lower wall, drawn back to front.
    #[allow(clippy::too_many_arguments)]
    fn battlements(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        hgt: f32,
        z: f32,
    ) {
        let hw = 32.0 * z;
        let hh = 16.0 * z;
        // a point on the wall top, in tile-local units (u along x, v along y)
        let at = |u: f32, v: f32, h: f32| (sx + (u - v) * hw, sy + (u + v) * hh - hgt - h);
        let open = |nx: i32, ny: i32| {
            self.map.obj(nx, ny) != O_WALL || {
                let ns = self.map.style[idx(nx, ny)];
                wall_h(ns) < wall_h(style)
            }
        };
        let mh = 9.0 * z;
        let ink = self.pix.max(z);
        let mud = matches!(style, WALL_MUDWALL | WALL_MUDTOWER);
        let fort = matches!(style, WALL_FORT | WALL_BASTION) || mud;
        let stone = if let Some(s) = empire::empire_merlon(style) {
            s
        } else if mud {
            0x9a7650ff
        } else if fort {
            0xa85a40ff
        } else {
            0x6a6660ff
        };
        // back edges first (towards -y, -x), then the front ones
        let edges = [
            (x, y - 1, false, -0.36f32),
            (x - 1, y, true, -0.36),
            (x + 1, y, true, 0.36),
            (x, y + 1, false, 0.36),
        ];
        for (nx, ny, along_v, off) in edges {
            if !open(nx, ny) {
                continue;
            }
            for k in [-0.25f32, 0.25] {
                // centre of this merlon, and its half sizes along u and v
                let (cu, cv) = if along_v { (off, k) } else { (k, off) };
                let (a, b) = if along_v { (0.1, 0.13) } else { (0.13, 0.1) };
                let right = [
                    at(cu + a, cv - b, 0.0),
                    at(cu + a, cv + b, 0.0),
                    at(cu + a, cv + b, mh),
                    at(cu + a, cv - b, mh),
                ];
                let left = [
                    at(cu - a, cv + b, 0.0),
                    at(cu + a, cv + b, 0.0),
                    at(cu + a, cv + b, mh),
                    at(cu - a, cv + b, mh),
                ];
                let top = [
                    at(cu - a, cv - b, mh),
                    at(cu + a, cv - b, mh),
                    at(cu + a, cv + b, mh),
                    at(cu - a, cv + b, mh),
                ];
                c.outline(INK, ink);
                c.fill(shade(stone, 0.55));
                c.poly(&left);
                c.fill(shade(stone, 0.75));
                c.poly(&right);
                c.fill(shade(stone, 1.0));
                c.poly(&top);
                if fort {
                    // the south's merlons end in rounded caps
                    let (tx, ty) = at(cu, cv, mh);
                    c.ell(tx, ty - 1.5 * z, 4.0 * z, 3.0 * z);
                }
            }
        }
        c.outline(INK, ink);
    }

    #[allow(clippy::too_many_arguments)]
    /// Half-timbering on a plastered wall: posts, rails and a brace on each
    /// storey of both faces.
    #[allow(clippy::too_many_arguments)]
    fn timbers(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, storeys: u8, z: f32) {
        self.timbers_on(c, x, y, sx, sy, storeys, z, 3, 0.0);
    }
    /// Timbers on the faces in `mask` (1: the left face, 2: the right),
    /// from `from` storeys up.
    #[allow(clippy::too_many_arguments)]
    fn timbers_on(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        storeys: u8,
        z: f32,
        mask: u8,
        from: f32,
    ) {
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let st = STOREY_PX * z;
        let w = 2.2 * self.pix.max(z);
        c.outline(0, 0.0);
        c.stroke(0x2e1c10ff, w);
        // (bottom-left corner, bottom-right corner) of each face
        let faces = [
            ((sx - hw, sy), (sx, sy + hh), 0),
            ((sx, sy + hh), (sx + hw, sy), 1),
        ];
        for k in 0..storeys {
            let up = k as f32 * st;
            if (k as f32) < from - 0.01 {
                continue;
            }
            for (a, b, side) in faces {
                if mask & (1 << side) == 0 {
                    continue;
                }
                let (a, b) = ((a.0, a.1 - up), (b.0, b.1 - up));
                let top = st - 1.5 * z;
                // the rail at the foot and the one at the top
                c.line(a.0, a.1 - 2.0 * z, b.0, b.1 - 2.0 * z);
                c.line(a.0, a.1 - top, b.0, b.1 - top);
                // a post at the near end
                c.line(b.0, b.1, b.0, b.1 - top);
                // a mid rail, and a brace on the faces without a window
                let window = side == 0 && (x + y) % 3 == 0;
                if !window {
                    if (x * 3 + y + k as i32 + side) % 2 == 0 {
                        c.line(a.0, a.1 - 2.0 * z, b.0, b.1 - top);
                    } else {
                        c.line(a.0, a.1 - top, b.0, b.1 - 2.0 * z);
                    }
                }
            }
        }
        c.outline(INK, self.pix.max(z));
    }

    /// The same window with its shutters to, in a house where there is a fever:
    /// two boards nailed over them, and now and then the sign for it.
    fn boarded(&self, c: &mut Canvas, x: i32, y: i32, p: &P, k: u8, z: f32) {
        let up = k as f32 * STOREY_PX;
        let at = |u: f32, h: f32| p.at(u - 32.0, u * 0.5 - h - up);
        let quad = |c: &mut Canvas, u0: f32, u1: f32, h0: f32, h1: f32| {
            c.poly(&[at(u0, h0), at(u1, h0), at(u1, h1), at(u0, h1)]);
        };
        let ink = self.pix.max(z);
        c.outline(INK, ink);
        c.fill(0x2a1a10ff);
        quad(c, 8.0, 24.0, 8.0, 29.0);
        c.outline(0, 0.0);
        for (u0, u1, col) in [(9.5, 15.6, 0x4e4238ff), (16.4, 22.5, 0x463a32ff)] {
            c.fill(col);
            quad(c, u0, u1, 10.0, 27.0);
            c.stroke(0x00000050, ink);
            for h in [13.5, 17.0, 20.5, 24.0] {
                let (a, b) = (at(u0 + 0.5, h), at(u1 - 0.5, h));
                c.line(a.0, a.1, b.0, b.1);
            }
        }
        c.outline(INK, ink);
        c.fill(0x8a6a44ff);
        c.poly(&[at(6.0, 12.0), at(26.0, 20.0), at(26.0, 23.0), at(6.0, 15.0)]);
        c.fill(0x7a5c3aff);
        c.poly(&[at(6.0, 22.0), at(26.0, 13.0), at(26.0, 16.0), at(6.0, 25.0)]);
        c.outline(0, 0.0);
        if k == 0 && h2(x, y, 79) < 0.6 {
            // a cross of yellow paint on the wall beside it, that has run
            c.fill(0xd8b028ff);
            quad(c, 28.0, 29.6, 8.0, 24.0);
            quad(c, 25.8, 31.8, 17.0, 19.0);
            c.fill(0xb89020c0);
            quad(c, 28.4, 29.0, 4.0, 8.0);
        }
        c.outline(INK, ink);
    }

    /// Shutters to, and two boards nailed over them, on any wall: `f` gives a
    /// point of it, by how far along and how high.
    pub(super) fn nailed_up(
        &self,
        c: &mut Canvas,
        f: &dyn Fn(f32, f32) -> (f32, f32),
        (s0, s1): (f32, f32),
        (h0, h1): (f32, f32),
        z: f32,
    ) {
        let ink = self.pix.max(z);
        let quad = |c: &mut Canvas, a: f32, b: f32, lo: f32, hi: f32| {
            c.poly(&[f(a, lo), f(b, lo), f(b, hi), f(a, hi)]);
        };
        c.outline(INK, ink);
        c.fill(0x2a1a10ff);
        quad(c, s0, s1, h0, h1);
        c.outline(0, 0.0);
        let (mid, e) = ((s0 + s1) / 2.0, 1.5 * z);
        for (a, b, col) in [(s0 + 0.03, mid - 0.01, 0x4e4238ff), (mid + 0.01, s1 - 0.03, 0x463a32ff)] {
            c.fill(col);
            quad(c, a, b, h0 + e, h1 - e);
            c.stroke(0x00000050, ink);
            let mut h = h0 + 4.0 * z;
            while h < h1 - e {
                let (p, q) = (f(a, h), f(b, h));
                c.line(p.0, p.1, q.0, q.1);
                h += 3.5 * z;
            }
        }
        c.outline(INK, ink);
        let (a, b, d, w) = (s0 - 0.05, s1 + 0.05, h1 - h0, 3.0 * z);
        for (l, r, col) in [(0.2, 0.55, 0x8a6a44ff), (0.75, 0.35, 0x7a5c3aff)] {
            let (l, r) = (h0 + d * l, h0 + d * r);
            c.fill(col);
            c.poly(&[f(a, l), f(b, r), f(b, r + w), f(a, l + w)]);
        }
        c.outline(0, 0.0);
    }
    /// The sign for a fever: a cross of yellow paint, that has run.
    pub(super) fn fever_cross(
        &self,
        c: &mut Canvas,
        f: &dyn Fn(f32, f32) -> (f32, f32),
        s: f32,
        h: f32,
        z: f32,
    ) {
        let quad = |c: &mut Canvas, a: f32, b: f32, lo: f32, hi: f32| {
            c.poly(&[f(a, lo), f(b, lo), f(b, hi), f(a, hi)]);
        };
        c.outline(0, 0.0);
        c.fill(0xd8b028ff);
        quad(c, s - 0.03, s + 0.03, h - 9.0 * z, h + 8.0 * z);
        quad(c, s - 0.11, s + 0.11, h, h + 2.5 * z);
        c.fill(0xb89020c0);
        quad(c, s - 0.01, s + 0.01, h - 13.0 * z, h - 9.0 * z);
    }

    /// A window on the left face of a wall, storey `k`: frame, panes lit
    /// warm after dark, shutters, and on a house's ground floor a box of
    /// flowers.
    #[allow(clippy::too_many_arguments)]
    fn house_window(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        p: &P,
        k: u8,
        style: u8,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let up = k as f32 * STOREY_PX;
        // a point on the face: along it from its left end, and up from the ground
        let at = |u: f32, h: f32| p.at(u - 32.0, u * 0.5 - h - up);
        let quad = |c: &mut Canvas, u0: f32, u1: f32, h0: f32, h1: f32| {
            c.poly(&[at(u0, h0), at(u1, h0), at(u1, h1), at(u0, h1)]);
        };
        let ink = self.pix.max(z);
        if self.shut_up(x, y) {
            self.boarded(c, x, y, p, k, z);
            return;
        }
        let house = style == 2 || style == 3;
        let lit = self.window_lit(x, y, k as usize, 0.75);
        let h2v = h2(x, y, 71);
        c.outline(INK, ink);
        // shutters, folded back
        if house {
            c.fill([0x34502eff, 0x6a2a1eff, 0x2e3e5eff][(h2v * 3.0) as usize % 3]);
            quad(c, 4.0, 9.0, 10.0, 27.0);
            quad(c, 23.0, 28.0, 10.0, 27.0);
        }
        // frame and glass
        c.fill(0x2a1a10ff);
        quad(c, 9.0, 23.0, 9.0, 28.0);
        c.outline(0, 0.0);
        c.fill(if lit { 0xe8a040ff } else { 0x141a22ff });
        quad(c, 10.5, 21.5, 10.5, 26.5);
        if lit {
            c.fill(0xffd080ff);
            quad(c, 12.0, 16.0, 12.0, 18.0);
        } else {
            // the sky caught in the glass
            c.fill(0x4a5a6a90);
            c.poly(&[
                at(11.0, 20.0),
                at(14.0, 26.0),
                at(16.0, 26.0),
                at(12.0, 18.0),
            ]);
        }
        // the cross of the mullions
        c.stroke(0x2a1a10ff, ink);
        let (a, b) = (at(16.0, 10.0), at(16.0, 27.0));
        c.line(a.0, a.1, b.0, b.1);
        let (a, b) = (at(10.0, 18.5), at(22.0, 18.5));
        c.line(a.0, a.1, b.0, b.1);
        if house {
            {
                c.stroke(0x00000040, ink);
                for h in [14.0, 18.0, 22.0] {
                    for (u0, u1) in [(4.5, 8.5), (23.5, 27.5)] {
                        let (a, b) = (at(u0, h), at(u1, h));
                        c.line(a.0, a.1, b.0, b.1);
                    }
                }
            }
            if k == 0 && h2v > 0.35 {
                // a window box, spilling flowers
                c.outline(INK, ink);
                c.fill(0x4a2e18ff);
                quad(c, 8.0, 24.0, 5.0, 9.0);
                c.outline(0, 0.0);
                for i in 0..7 {
                    let u = 9.0 + i as f32 * 2.2;
                    let hh = 9.5 + h2(x + i, y, 73) * 2.5;
                    let (fx, fy) = at(u, hh);
                    c.fill(0x3a6a2aff);
                    c.ell(fx, fy + 1.0 * z, 1.6 * z, 1.3 * z);
                    c.fill(
                        [0xc83a3aff, 0xe8d060ff, 0xe8e0e8ff, 0xc860a0ff]
                            [(i as usize + (h2v * 4.0) as usize) % 4],
                    );
                    c.ell(fx, fy, 1.0 * z, 1.0 * z);
                }
            }
        }
        if lit {
            let (gx, gy) = at(16.0, 18.0);
            c.alpha(0.3);
            c.glow(gx, gy, 10.0 * z, 0xffa040ff);
            c.alpha(1.0);
            lights.push((gx, gy, 20.0, 0xffa050ff));
            // a window on the ground floor spills onto the street before it
            if k == 0 {
                let (fx, fy) = at(16.0, 0.0);
                lights.push((fx, fy + 4.0 * z, 34.0, 0xffa050ff));
            }
        }
        c.outline(INK, ink);
    }

    fn wall_deco(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        self.wall_deco_on(c, x, y, sx, sy, style, z, t, lights, 3);
    }
    /// Torches and banners on the outward faces in `mask` (1: the right
    /// face, toward x+1; 2: the left, toward y+1).
    #[allow(clippy::too_many_arguments)]
    fn wall_deco_on(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
        mask: u8,
    ) {
        let Some(pid) = self.sprites.props else {
            return;
        };
        if style == 4 && (x + y) % 2 == 0 {
            return;
        }
        let hw = 32.0 * z;
        let hh = 16.0 * z;
        // right face looks toward x+1, left face toward y+1 (drawn mirrored)
        for (nx, ny, flip, fx) in [(x + 1, y, false, 0.5f32), (x, y + 1, true, -0.5)] {
            if mask & if flip { 2 } else { 1 } == 0 {
                continue;
            }
            let nt = self.map.tile(nx, ny);
            let no = self.map.obj(nx, ny);
            if nt == T_FLOOR || no == O_WALL || no == O_DOOR || no == O_SIGN {
                continue;
            }
            if nt == T_VOID && self.map.in_tomb(x, y) {
                continue;
            }
            if flip && (x + y) % 3 == 0 {
                continue; // a window already
            }
            let k = ((x * 7 + y * 13) as u32).wrapping_mul(2654435761) >> 28;
            let (cx, cy) = (sx + hw * fx, sy + hh * 0.5);
            let (ax, ay) = bake::PROP_ANCHOR;
            if k < 3 {
                let (tx, ty) = (cx, cy - 14.0 * z);
                // the torches burn from dusk till dawn
                let lit = self.lamps_lit();
                c.sprite(
                    pid,
                    if lit {
                        bake::P_TORCH
                    } else {
                        bake::P_TORCH_OUT
                    },
                    bake::PROP_FW,
                    bake::PROP_FH,
                    ax,
                    ay,
                    tx,
                    ty,
                    z,
                    flip as u32,
                );
                let fl = 0.85
                    + (t * 11.0 + (x * 3 + y) as f32).sin() * 0.1
                    + (t * 23.0 + x as f32).sin() * 0.05;
                let fxo = if flip { -4.0 } else { 4.0 } * z;
                if lit {
                    c.outline(0, 0.0);
                    c.alpha(0.5);
                    c.glow(tx + fxo, ty - 11.0 * z, 16.0 * z * fl, 0xff8a30ff);
                    c.alpha(1.0);
                    c.outline(INK, self.pix.max(z));
                    lights.push((tx + fxo, ty - 11.0 * z, 110.0, 0xff9040ff));
                    self.smoke_from(x, y, tx + fxo, ty - 15.0 * z, 0.3, SMOKE_TORCH);
                }
            } else if k < 5 && style != 4 && !southern(style) {
                let v = bake::P_BANNER + ((x + y) as usize & 1);
                c.sprite(
                    pid,
                    v,
                    bake::PROP_FW,
                    bake::PROP_FH,
                    ax,
                    ay,
                    cx,
                    cy - 4.0 * z,
                    z,
                    flip as u32,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn object(
        &self,
        c: &mut Canvas,
        o: u8,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        sh: u8,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        // the Powder Yard's (`render/blast.rs`)
        match o {
            O_TESTWALL => return self.test_wall(c, x, y, sx, sy, style, z),
            O_RUBBLE => return self.rubble(c, x, y, sx, sy, style, z),
            O_SANDBAG => return self.sandbags(c, x, y, z),
            O_FLAGPOLE => return self.flagpole(c, x, y, sx, sy, z, t),
            // the Proving Ground's kickers and bank (`render/carriage.rs`)
            O_KICKER => return self.kicker_tile(c, x, y, z),
            // a house's inner walls (`render/rooms.rs`)
            O_PARTWALL | O_ARCH => return self.inner_wall(c, o, x, y, sx, sy, style, z),
            // set down by the studio (`render/studio.rs`)
            O_PROP | O_PROP_SOFT => {
                let res = self.map.res[idx(x, y)];
                return self.planned_prop(c, res as usize, x, y, sx, sy, style, z, t, lights);
            }
            O_ART | O_ART_SOFT => {
                let id = self.map.res[idx(x, y)];
                return self.planned_art(c, id, x, y, sx, sy, style, z, t, lights);
            }
            _ => {}
        }
        // the hatch in Gloamhold's keep
        if o == O_HATCH {
            self.hatch(c, x, y, sx, sy, z);
            return;
        }
        // a shaft of daylight from the roof of a hall of Dolgrim
        if o == O_SHAFT {
            self.light_shaft(c, x, y, sx, sy, z, t, lights);
            return;
        }
        // a field's crop, as the year has it
        if o == O_CROP {
            self.crop(c, x, y, sx, sy, style & 0x7f, z, t);
            return;
        }
        // a house's door is drawn in its thin wall, and swung in when open
        if o == O_DOOR && self.map.thin_at(x, y).is_some() {
            if !self.map.door_shut(x, y) {
                self.open_door(c, x, y, z);
            }
            return;
        }
        let hw = 32.0 * z + 0.6;
        let hh = 16.0 * z + 0.6;
        let p = P {
            x: sx,
            y: sy,
            s: z,
            f: 1.0,
        };
        if let Some(pid) = self.sprites.props {
            let flip_v = sh & 4 != 0;
            let anim4 = ((t * 9.0) as usize + (x * 3 + y) as usize) % 4;
            // a street lamp is lit when the lamplighter has been by: each
            // its own moment in the dusk, out again each its own at dawn
            let lamps = if o == O_LAMP {
                self.view_light().0 > 0.1 + 0.1 * h2(x, y, 0x1a7)
            } else {
                self.lamps_lit()
            };
            let pick = match o {
                // the desert's date palms; any other tree there is a dead
                // thorn
                O_TREE if self.map.in_desert(x, y) => {
                    let k = if style & 0x7f == crate::world::PALM {
                        if self.map.res[idx(x, y)] == 0 {
                            bake::P_STUMP
                        } else {
                            bake::P_PALM + (sh as usize / 5 % 2)
                        }
                    } else {
                        bake::P_DEAD + (sh as usize % 2)
                    };
                    Some((k, flip_v))
                }
                // Rome's cypresses, olives and umbrella pines
                O_TREE if self.map.roman(x, y) => {
                    let s = style & 0x7f;
                    let k = if s == 1 {
                        bake::P_DEAD + (sh as usize % 2)
                    } else if self.map.res[idx(x, y)] == 0 {
                        bake::P_STUMP
                    } else if s == crate::world::empires::CYPRESS {
                        bake::P_CYPRESS + (sh as usize / 5 % 2)
                    } else if s == crate::world::empires::OLIVE {
                        bake::P_OLIVE + (sh as usize % 2)
                    } else {
                        match sh % 5 {
                            0 | 1 => bake::P_CYPRESS + (sh as usize / 5 % 2),
                            2 => bake::P_STONEPINE,
                            _ => bake::P_OLIVE + (sh as usize / 5 % 2),
                        }
                    };
                    Some((k, flip_v))
                }
                // China's pines, plum and cherry, oaks, and bamboo
                O_TREE if self.map.chinese(x, y) => {
                    let k = if style & 0x7f == 1 {
                        bake::P_DEAD + (sh as usize % 2)
                    } else if self.map.res[idx(x, y)] == 0 {
                        bake::P_STUMP
                    } else {
                        match sh % 6 {
                            0 | 1 => bake::P_PINE + (sh as usize / 6 % 2),
                            2 => {
                                let (_, month, _) = self.sim.date(crate::sim::Sim::day(self.time));
                                bake::P_CHERRY
                                    + match month {
                                        1..=4 => sh as usize % 2,
                                        5..=8 => 2,
                                        9..=11 => 3,
                                        _ => 4,
                                    }
                            }
                            3 => bake::P_BAMBOO,
                            _ => bake::P_OAK + (sh as usize % 3),
                        }
                    };
                    Some((k, flip_v))
                }
                // Velaquara's palms, royal and coconut, the traveller's
                // palm, the flame trees; the dead in the Sunken Ward
                O_TREE if self.map.in_vela(x, y) => {
                    use crate::world::vela::{FAN, FLAME, ROYAL};
                    let s = style & 0x7f;
                    let k = if s == 1 {
                        bake::P_DEAD + (sh as usize % 2)
                    } else if self.map.res[idx(x, y)] == 0 {
                        bake::P_STUMP
                    } else if s == ROYAL {
                        bake::P_ROYALPALM + (sh as usize / 5 % 2)
                    } else if s == FAN {
                        bake::P_FANPALM
                    } else if s == FLAME {
                        bake::P_FLAMETREE + (sh as usize % 3)
                    } else {
                        bake::P_PALM + (sh as usize / 5 % 2)
                    };
                    Some((k, flip_v))
                }
                O_TREE if self.map.tropic(x, y) => {
                    // palms, mostly; a banyan or a stand of bamboo in the jungle
                    let k = if style & 0x7f == 1 {
                        bake::P_DEAD + (sh as usize % 2)
                    } else if self.map.res[idx(x, y)] == 0 {
                        bake::P_STUMP
                    } else if self.map.tile(x, y) == T_SAND || sh % 5 < 3 {
                        bake::P_PALM + (sh as usize / 5 % 2)
                    } else if sh % 5 == 3 {
                        bake::P_BANYAN
                    } else {
                        bake::P_BAMBOO
                    };
                    Some((k, flip_v))
                }
                // a grove's bamboo, the same clumps as the jungle's; eaten
                // down, its stumps are drawn below
                O_BAMBOO if self.map.res[idx(x, y)] > 0 => Some((bake::P_BAMBOO, flip_v)),
                O_TREE if self.map.in_nyanza(x, y) && self.map.res[idx(x, y)] > 0 => {
                    if !self.map.nyanza_jungle(x, y) {
                        let k = crate::world::nyanza::GREAT_WILD as usize
                            + bake::wilds::VG_ACACIA
                            + sh as usize % 2;
                        self.wild_prop(c, k, x, y, sx, sy, flip_v as u32, z, t);
                        return;
                    }
                    Some((
                        match sh % 7 {
                            0 => bake::P_BANYAN,
                            1 | 2 => bake::P_PALM + (sh as usize / 7 % 2),
                            3 => bake::P_BAMBOO,
                            _ => bake::P_OAK + (sh as usize / 7 % 2),
                        },
                        flip_v,
                    ))
                }
                // the marsh's have been dead for some time; and up in the
                // hills they are pines
                O_TREE if self.map.in_isles(x, y) && self.map.res[idx(x, y)] > 0 => Some((
                    if self.map.isle_part(x, y) == 2 {
                        bake::P_DEAD + (sh as usize / 6 % 2)
                    } else {
                        bake::P_PALM + (sh as usize / 7 % 2)
                    },
                    flip_v,
                )),
                O_TREE if self.map.in_march(x, y) && self.map.res[idx(x, y)] > 0 => Some((
                    match (self.map.march_part(x, y), sh % 6) {
                        (2, 0) => bake::P_OAK + (sh as usize / 6 % 2),
                        (2, _) | (1, 0..=3) => bake::P_DEAD + (sh as usize / 6 % 2),
                        (1, _) => bake::P_OAK + (sh as usize / 6 % 2),
                        _ => bake::P_PINE + (sh as usize / 6 % 2),
                    },
                    flip_v,
                )),
                O_TREE if self.map.in_norse(x, y) => Some((
                    match (self.map.res[idx(x, y)], sh % 7) {
                        (0, _) => bake::P_STUMP,
                        (_, 0) => bake::P_NORSE + 20,
                        _ => bake::P_NORSE + 18 + (sh as usize / 7 % 2),
                    },
                    flip_v,
                )),
                O_TREE => {
                    let k = if style & 0x7f == 1 {
                        bake::P_DEAD + (sh as usize % 2)
                    } else if self.map.res[idx(x, y)] == 0 {
                        bake::P_STUMP
                    } else {
                        self.north_tree(x, y, sh)
                    };
                    Some((k, flip_v))
                }
                O_MUSHROOM => Some((bake::P_SHROOM + (sh as usize % 2), flip_v)),
                O_BARREL => Some((bake::P_BARREL, false)),
                O_CRATE => Some((bake::P_CRATE, flip_v)),
                O_BED => Some((bake::P_BED, style & FACE_S != 0)),
                O_TABLE => Some((bake::P_TABLE, style & FACE_S != 0)),
                O_CHAIR => Some((bake::P_CHAIR, style & FACE_S != 0)),
                O_THRONE => Some((bake::P_THRONE, style & FACE_S != 0)),
                O_SHELF => Some((bake::P_SHELF, style & FACE_S != 0)),
                O_HEARTH => Some((bake::P_HEARTH, style & FACE_S != 0)),
                O_CHEST => Some((bake::P_CHEST, style & FACE_S != 0)),
                O_SACKS => Some((bake::P_SACKS, flip_v)),
                O_SKULLS => Some((bake::P_SKULLS, flip_v)),
                // Dolgrim's kings stand worn on their plinths
                O_STATUE if style & 0x7f == 1 => Some((bake::P_DWARFKING, flip_v)),
                O_STATUE if style & 0x7f == 2 => Some((bake::P_LION, flip_v)),
                O_STATUE => Some((bake::P_STATUE, false)),
                O_VEIN => Some((bake::P_VEIN + (style as usize & 3), flip_v)),
                // Greyveil's vines: heavy with grapes in late summer and
                // autumn, in leaf from spring, bare sticks in winter
                O_VINE => {
                    let (_, month, _) = self.sim.date(crate::sim::Sim::day(self.time));
                    let k = match month {
                        7..=10 => 0,
                        4..=6 | 11 => 1,
                        _ => 2,
                    };
                    Some((bake::P_VINE + k, false))
                }
                O_PILLAR if style & 0x7f == 2 => Some((bake::P_COLUMN, false)),
                O_PILLAR if style & 1 == 1 => Some((bake::P_PILLAR_BROKEN, flip_v)),
                O_PILLAR => Some((bake::P_PILLAR, false)),
                O_DEEPDOOR if self.map.below(x, y) => Some((bake::P_STAIR_UP, false)),
                O_DEEPDOOR => Some((bake::P_DIMGATE, false)),
                O_FISSURE => Some((bake::P_FISSURE + (style as usize % 3), flip_v)),
                O_WELL => Some((bake::P_WELL, false)),
                O_LONGTABLE => Some((bake::P_LONGTABLE, style & FACE_S != 0)),
                O_CART => Some((bake::P_CART, style & FACE_S != 0)),
                O_WARDROBE => Some((bake::P_WARDROBE, style & FACE_S != 0)),
                O_DRESSER => Some((bake::P_DRESSER, style & FACE_S != 0)),
                O_RACK => Some((bake::P_RACK, style & FACE_S != 0)),
                O_ARMOUR => Some((bake::P_ARMOUR, style & FACE_S != 0)),
                O_CAULDRON => Some((bake::P_CAULDRON, flip_v)),
                O_PLANT => Some((bake::P_PLANT + (sh as usize % 2), flip_v)),
                O_CANDLES => Some((bake::P_CANDLES, style & FACE_S != 0)),
                O_JARS => Some((bake::P_JARS, flip_v)),
                O_SPINWHEEL => Some((bake::P_SPINWHEEL, style & FACE_S != 0)),
                O_DESK => Some((bake::P_DESK, style & FACE_S != 0)),
                O_ORRERY => Some((bake::P_ORRERY, false)),
                O_STOOL => Some((bake::P_STOOL, flip_v)),
                O_HERBS => Some((bake::P_HERBS, style & FACE_S != 0)),
                // the player's own house (`bake/home.rs`)
                O_BEARRUG => Some((bake::P_BEARRUG, style & FACE_S != 0)),
                O_PELT => Some((bake::P_PELT, style & FACE_S != 0)),
                O_PAINT_SHIP => Some((bake::P_PAINT_SHIP, style & FACE_S != 0)),
                O_PAINT_LAND => Some((bake::P_PAINT_SHIP + 1, style & FACE_S != 0)),
                O_PAINT_FACE => Some((bake::P_PAINT_SHIP + 2, style & FACE_S != 0)),
                O_PAINT_STILL => Some((bake::P_PAINT_SHIP + 3, style & FACE_S != 0)),
                O_TIGERHEAD => Some((bake::P_TIGERHEAD, style & FACE_S != 0)),
                O_ANTLERS => Some((bake::P_ANTLERS, style & FACE_S != 0)),
                O_FIREPLACE => Some((bake::P_FIREPLACE, style & FACE_S != 0)),
                O_ARMCHAIR => Some((bake::P_ARMCHAIR, style & FACE_S != 0)),
                O_STOVE => Some((bake::P_STOVE, style & FACE_S != 0)),
                O_CUPBOARD => Some((bake::P_CUPBOARD, style & FACE_S != 0)),
                O_WORKTABLE => Some((bake::P_WORKTABLE, style & FACE_S != 0)),
                O_BIGBED => Some((bake::P_BIGBED, style & FACE_S != 0)),
                O_WASHSTAND => Some((bake::P_WASHSTAND, style & FACE_S != 0)),
                O_CRADLE => Some((bake::P_CRADLE, style & FACE_S != 0)),
                O_TUB => Some((bake::P_TUB, style & FACE_S != 0)),
                O_COFFIN => {
                    // one in four stands open
                    let open = h2(x, y, 0xc0ff) > 0.75;
                    Some((bake::P_COFFIN + open as usize, style & FACE_S != 0))
                }
                O_LOOM => Some((bake::P_LOOM, style & FACE_S != 0)),
                O_SCREEN => Some((bake::P_SCREEN, style & FACE_S != 0)),
                O_CLOCK => Some((bake::P_CLOCK, style & FACE_S != 0)),
                O_TAPESTRY => Some((bake::P_TAPESTRY, style & FACE_S != 0)),
                O_ROSES => Some((bake::P_ROSES, style & FACE_S != 0)),
                O_CABBAGES => Some((bake::P_CABBAGES, flip_v)),
                O_PUMPKINS => Some((bake::P_PUMPKINS, flip_v)),
                O_BEEHIVE => Some((bake::P_BEEHIVE, flip_v)),
                O_BENCH => Some((bake::P_BENCH, style & FACE_S != 0)),
                O_WOODPILE => Some((bake::P_WOODPILE, style & FACE_S != 0)),
                O_RUIN => Some((bake::P_RUIN + (style as usize % 5), flip_v)),
                O_DOOR if self.map.door_shut(x, y) && !self.odd_door(x, y) => Some((
                    bake::P_DOOR + (self.map.obj(x - 1, y) != O_WALL) as usize,
                    true,
                )),
                O_FENCE if style & 0x7f != HEDGE => Some((
                    if style & 0x7f == 1 {
                        bake::P_RAIL
                    } else {
                        bake::P_FENCE
                    },
                    self.map.obj(x + 1, y) == O_FENCE || self.map.obj(x - 1, y) == O_FENCE,
                )),
                O_GRAVE => Some((bake::P_GRAVE + (sh as usize % 2), flip_v)),
                O_TENT => Some((bake::P_TENT, flip_v)),
                O_FIRE => Some((bake::P_FIRE + anim4, false)),
                O_ANKH => Some((bake::P_ANKH, false)),
                // Velaquara's lamps of cast iron, two lanterns to a post
                O_LAMP if self.map.in_vela(x, y) => Some((
                    if lamps {
                        bake::P_VLAMP
                    } else {
                        bake::P_VLAMP_OUT
                    },
                    flip_v,
                )),
                // and its bougainvillea
                O_BUSH if self.map.in_vela(x, y) => Some((
                    bake::P_BOUGAIN + ((style as usize + sh as usize) % 2),
                    flip_v,
                )),
                // China's red lanterns
                O_LAMP if self.map.chinese(x, y) => Some((
                    if lamps {
                        bake::P_LANTERN
                    } else {
                        bake::P_LANTERN_OUT
                    },
                    false,
                )),
                O_LAMP if lamps => Some((bake::P_LAMP + anim4, false)),
                O_LAMP => Some((bake::P_LAMP_OUT, false)),
                O_BONES => Some((bake::P_BONES, flip_v)),
                O_BUSH => Some((
                    match self.season_at(x, y) {
                        Some(2) => bake::P_BUSH_AUTUMN,
                        Some(3) => bake::P_BUSH_SNOW,
                        _ => bake::P_BUSH,
                    } + (sh as usize % 2),
                    flip_v,
                )),
                // the flowers die back under the snow, and come again
                O_FLOWERS if self.season_at(x, y) == Some(3) => return,
                O_BOULDER => Some((bake::P_BOULDER + (sh as usize % 2), flip_v)),
                O_FLOWERS => Some((bake::P_FLOWERS + (sh as usize % 2), flip_v)),
                O_HOARD => Some((bake::P_HOARD, flip_v)),
                O_SIGN => Some((bake::P_SIGN, true)),
                O_ANVIL => Some((bake::P_ANVIL, false)),
                O_FORGE => Some((bake::P_FORGE + anim4, false)),
                O_FOUNTAIN => {
                    // one basin over four tiles, drawn from the front one
                    if self.map.obj(x + 1, y) == O_FOUNTAIN || self.map.obj(x, y + 1) == O_FOUNTAIN
                    {
                        return;
                    }
                    Some((bake::P_FOUNTAIN, false))
                }
                _ => None,
            };
            if let Some((k, flip)) = pick {
                // Pagan draws no drop shadows; light comes from fires and magic
                let fl = 0.85 + (t * 11.0 + (x * 3 + y) as f32).sin() * 0.1;
                let glow = |c: &mut Canvas, gy: f32, r: f32, col: u32, a: f32| {
                    c.outline(0, 0.0);
                    c.alpha(a);
                    c.glow(sx, sy - gy * z, r * z * fl, col);
                    c.alpha(1.0);
                    c.outline(INK, self.pix.max(z));
                };
                match o {
                    O_HEARTH => lights.push((sx, sy - 10.0 * z, 130.0, 0xff9040ff)),
                    O_FIREPLACE => {
                        glow(c, 8.0, 22.0, 0xff8030ff, 0.4);
                        lights.push((sx, sy - 10.0 * z, 170.0, 0xff9040ff));
                    }
                    O_STOVE => lights.push((sx, sy - 8.0 * z, 70.0, 0xff8a40ff)),
                    O_FIRE => {
                        glow(c, 8.0, 26.0, 0xff8030ff, 0.5);
                        lights.push((sx, sy - 6.0 * z, 140.0, 0xff9040ff));
                        self.smoke_from(x, y, sx, sy - 14.0 * z, 1.0, SMOKE_FIRE);
                    }
                    // Velaquara's glass lanterns, a pair to a post, warm and
                    // smokeless; the old ones in the Sunken Ward burn green,
                    // and gutter
                    O_LAMP if lamps && self.map.in_vela(x, y) => {
                        self.glint_by(
                            x,
                            y,
                            33.0,
                            z,
                            if self.map.in_sunken(x, y) {
                                0x60ff90ff
                            } else {
                                0xffc070ff
                            },
                        );
                        if self.map.in_sunken(x, y) {
                            let fl = 0.38 + (t * 3.1 + x as f32 * 1.7).sin() * 0.16;
                            glow(c, 33.0, 20.0, 0x60ff90ff, fl);
                            lights.push((sx, sy - 33.0 * z, 120.0, 0x50e080ff));
                        } else {
                            glow(c, 33.0, 20.0, 0xffb050ff, 0.5);
                            lights.push((sx, sy - 33.0 * z, 160.0, 0xffb060ff));
                        }
                    }
                    O_LAMP if lamps && self.map.chinese(x, y) => {
                        self.glint_by(x, y, 28.0, z, 0xff5030ff);
                        glow(c, 28.0, 18.0, 0xff4020ff, 0.55);
                        lights.push((sx, sy - 28.0 * z, 140.0, 0xff7040ff));
                    }
                    O_LAMP if lamps => {
                        self.glint_by(x, y, 31.0, z, 0xffa050ff);
                        glow(c, 31.0, 22.0, 0xff8030ff, 0.5);
                        lights.push((sx, sy - 31.0 * z, 150.0, 0xffa050ff));
                        self.smoke_from(x, y, sx, sy - 36.0 * z, 0.45, SMOKE_FIRE);
                    }
                    O_FORGE => {
                        glow(c, 16.0, 24.0, 0xff7020ff, 0.45);
                        lights.push((sx, sy - 14.0 * z, 90.0, 0xff9040ff));
                        self.smoke_from(x, y, sx, sy - 22.0 * z, 1.15, SMOKE_FORGE);
                    }
                    O_ANKH => {
                        let gl = 0.5 + (t * 2.0).sin() * 0.2;
                        glow(c, 34.0, 30.0, 0xffe090ff, gl * 0.6);
                        lights.push((sx, sy - 30.0 * z, 110.0, 0xffe090ff));
                    }
                    O_HOARD => lights.push((sx, sy - 6.0 * z, 70.0, 0xffd060ff)),
                    // mythril shines in the dark of its own
                    O_VEIN if style & 3 == crate::world::VEIN_MYTHRIL => {
                        let gl = 0.35 + (t * 1.7 + x as f32).sin() * 0.12;
                        glow(c, 26.0, 26.0, 0xa8d8ffff, gl);
                        lights.push((sx, sy - 26.0 * z, 90.0, 0x9cc8ffff));
                    }
                    // a glint of silver or gold in the dark
                    O_VEIN if style & 3 != crate::world::VEIN_IRON => {
                        let gl = 0.16 + (t * 2.3 + (x * 5 + y) as f32).sin().max(0.0) * 0.12;
                        let col = if style & 3 == crate::world::VEIN_GOLD {
                            0xffd860ff
                        } else {
                            0xe8f0ffff
                        };
                        glow(c, 22.0, 14.0, col, gl);
                    }
                    O_FISSURE => {
                        glow(c, 2.0, 24.0, 0xff5a14ff, 0.3);
                        lights.push((sx, sy - 2.0 * z, 100.0, 0xd04818ff));
                        if (x + y) % 3 == 0 {
                            self.smoke_from(x, y, sx, sy - 4.0 * z, 0.5, SMOKE_FIRE);
                        }
                    }
                    // the runes of the Dimgate, glimmering
                    O_DEEPDOOR if !self.map.below(x, y) => {
                        let gl = 0.18 + (t * 0.9).sin() * 0.08;
                        glow(c, 46.0, 30.0, 0x9cc8ffff, gl);
                    }
                    O_CANDLES => {
                        glow(c, 36.0, 12.0, 0xffb050ff, 0.35);
                        lights.push((sx, sy - 34.0 * z, 90.0, 0xffb060ff));
                    }
                    O_CAULDRON => {
                        glow(c, 20.0, 12.0, 0x80e050ff, 0.3);
                        lights.push((sx, sy - 6.0 * z, 60.0, 0xff9040ff));
                    }
                    _ => {}
                }
                let (ax, ay) = bake::PROP_ANCHOR;
                // larger objects are drawn from their front tile at the middle of their footprint
                let (len, _) = size(o);
                let back = (len - 1) as f32 * 0.5;
                let (sx, sy) = if o == O_FOUNTAIN {
                    (sx, sy - 16.0 * z)
                } else if style & FACE_S != 0 {
                    (sx - back * 32.0 * z, sy - back * 16.0 * z)
                } else {
                    (sx + back * 32.0 * z, sy - back * 16.0 * z)
                };
                // trees and bushes bend in the wind (`wind`), each in its own time
                let lean = if matches!(o, O_TREE | O_BUSH | O_BAMBOO | O_FLOWERS) {
                    let w = self.wind();
                    let ph = (x * 7 + y * 13) as f32 * 0.37;
                    let gust = 0.6 * (t * 1.6 + ph).sin() + 0.4 * (t * 2.9 + ph * 1.7).sin();
                    let bend = if o == O_FLOWERS { 0.6 } else { 1.0 };
                    w * bend
                        * (0.35 + 0.65 * (gust * 0.5 + 0.5))
                        * if gust < 0.0 { 0.6 } else { 1.0 }
                } else {
                    0.0
                };
                // and they spring: from a blast's shock, whipping round in a
                // tornado's wind, shaken in an earthquake
                let lean = if matches!(o, O_TREE | O_BUSH | O_BAMBOO | O_FLOWERS) {
                    lean + self.spring(x, y, t)
                } else {
                    lean
                };
                if lean.abs() > 0.002 {
                    c.sprite_lean(
                        pid,
                        k,
                        bake::PROP_FW,
                        bake::PROP_FH,
                        ax,
                        ay,
                        sx,
                        sy,
                        z,
                        flip as u32,
                        lean,
                    );
                } else {
                    c.sprite(
                        pid,
                        k,
                        bake::PROP_FW,
                        bake::PROP_FH,
                        ax,
                        ay,
                        sx,
                        sy,
                        z,
                        flip as u32,
                    );
                }
                if o == O_TREE {
                    self.drift(c, x, y, sx, sy, k, z, t);
                }
                if o == O_SIGN {
                    if let Some(l) = self.sign_label(x, y) {
                        // (the words float over the world: faint while
                        // someone stands in front of the board)
                        let hid = self.sign_hidden(x, y);
                        if hid {
                            c.alpha(0.18);
                        }
                        c.fill(0xf0e0b0ff);
                        c.text(sx + 2.0 * z, sy - 23.0 * z, 6.5 * z, 0, l, 0x00000000);
                        if hid {
                            c.alpha(1.0);
                        }
                    }
                }
                if o == O_HOARD && (t * 3.0 + x as f32).sin() > 0.6 {
                    c.outline(0, 0.0);
                    c.fill(0xffffffff);
                    c.ell(sx + 5.0 * z, sy - 12.0 * z, 1.5 * z, 4.0 * z);
                    c.ell(sx + 5.0 * z, sy - 12.0 * z, 4.0 * z, 1.5 * z);
                    c.outline(INK, self.pix.max(z));
                }
                return;
            }
        }
        match o {
            O_MOONGATE => self.moongate(c, x, y, sx, sy, z, t, lights),
            O_CRYSTAL => self.crystal(c, x, y, sx, sy, style, z, t, lights),
            O_GAMEBOARD => self.gameboard(c, x, y, sx, sy, z),
            O_EASEL => self.easel(c, sx, sy, z),
            O_BAMBOO => self.bamboo(c, x, y, sx, sy, sh, z, t),
            O_TREE => {
                let depleted = self.map.res[idx(x, y)] == 0;
                c.fill(0x00000040);
                c.ell(sx, sy, 16.0 * z, 7.0 * z);
                c.fill(0x3e2a18ff);
                c.poly(&[
                    p.at(-4.0, 0.0),
                    p.at(4.0, 0.0),
                    p.at(2.5, -26.0),
                    p.at(-2.5, -26.0),
                ]);
                if style == 1 {
                    // dead, gnarled tree
                    c.outline(0, 0.0);
                    c.stroke(INK, 4.5 * z);
                    let br = [
                        (-2.0, -18.0, -14.0, -34.0),
                        (1.0, -24.0, 12.0, -40.0),
                        (0.0, -26.0, -3.0, -48.0),
                        (-8.0, -28.0, -16.0, -30.0),
                        (6.0, -32.0, 15.0, -30.0),
                    ];
                    for &(ax, ay, bx, by) in br.iter() {
                        let (a, b) = (p.at(ax, ay), p.at(bx, by));
                        c.line(a.0, a.1, b.0, b.1);
                    }
                    c.stroke(0x4a3826ff, 2.5 * z);
                    for &(ax, ay, bx, by) in br.iter() {
                        let (a, b) = (p.at(ax, ay), p.at(bx, by));
                        c.line(a.0, a.1, b.0, b.1);
                    }
                    c.outline(INK, self.pix.max(z));
                    return;
                }
                let g = if depleted { 0x4e5028ff } else { 0x263c18ff };
                let f = 0.85 + sh as f32 / 255.0 * 0.3;
                if sh % 3 == 0 {
                    for k in 0..3 {
                        let kf = k as f32;
                        c.fill(shade(g, f * (0.8 + kf * 0.12)));
                        c.poly(&[
                            p.at(-15.0 + kf * 4.0, -16.0 - kf * 12.0),
                            p.at(15.0 - kf * 4.0, -16.0 - kf * 12.0),
                            p.at(0.0, -38.0 - kf * 12.0),
                        ]);
                    }
                } else {
                    c.fill(shade(g, f * 0.75));
                    c.ell(sx, sy - 34.0 * z, 21.0 * z, 15.0 * z);
                    c.fill(shade(g, f));
                    c.ell(sx - 7.0 * z, sy - 41.0 * z, 13.0 * z, 10.0 * z);
                    c.fill(shade(g, f * 1.25));
                    c.ell(sx + 5.0 * z, sy - 46.0 * z, 9.0 * z, 7.0 * z);
                    c.outline(0, 0.0);
                    for k in 0..5 {
                        let (u, v) = (h2(x, y, k) * 34.0 - 17.0, h2(x, y, k + 9) * 22.0 - 48.0);
                        c.fill(shade(g, if k % 2 == 0 { 0.6 } else { 1.45 }));
                        c.rect(
                            sx + u * z,
                            sy + v * z,
                            2.0 * self.pix.max(z),
                            self.pix.max(z),
                        );
                    }
                    c.outline(INK, self.pix.max(z));
                }
            }
            O_WALL if style == WALL_BURROW => self.burrow_wall(c, x, y, sx, sy, z),
            // Gloamhold's round towers, drawn whole from their front tile
            // (and Maidenburg's cathedral towers)
            O_WALL if style == WALL_TOWER && self.dom_tile(c, x, y, sx, sy, z, lights) => {}
            O_WALL if style == WALL_TOWER && self.map.in_turret(x, y) => {
                self.gloam_tower_tile(c, x, y, sx, sy, z, t, lights)
            }
            O_WALL if matches!(style, WALL_DROWNED | WALL_DROWNED_LOW) => {
                self.ruin_wall(c, x, y, sx, sy, style, z)
            }
            // (the halls dwarves built in Dolgrim stand on their own floor,
            // and are drawn as built walls, not the face of the rock)
            O_WALL if self.map.below(x, y) && self.map.tile(x, y) != T_FLOOR => {
                self.under_wall(c, x, y, sx, sy, style, z);
                self.wall_deco(c, x, y, sx, sy, style, z, t, lights);
            }
            O_WALL => {
                // the dwarves' gate walls are battlemented; their halls are not
                let castle = matches!(
                    style,
                    WALL_CASTLE
                        | WALL_TOWER
                        | WALL_FORT
                        | WALL_BASTION
                        | WALL_MUDWALL
                        | WALL_MUDTOWER
                        | WALL_ROMWALL
                        | WALL_ROMTOWER
                        | WALL_GREATWALL
                        | WALL_GREATTOWER
                ) || (style == WALL_DWARF
                    && self.map.tile(x, y) != T_FLOOR
                    // under the ground a wall is the face of the rock: no
                    // battlements against the roof of the earth
                    && !self.map.below(x, y));
                let storeys = self.wall_storeys(x, y);
                let hgt = STOREY_PX * z * wall_h(style) * storeys as f32;
                let tex = wall_tex(style);
                let left = [
                    (sx - hw, sy),
                    (sx, sy + hh),
                    (sx, sy + hh - hgt),
                    (sx - hw, sy - hgt),
                ];
                let right = [
                    (sx, sy + hh),
                    (sx + hw, sy),
                    (sx + hw, sy - hgt),
                    (sx, sy + hh - hgt),
                ];
                let top = [
                    (sx, sy - hh - hgt),
                    (sx + hw, sy - hgt),
                    (sx, sy + hh - hgt),
                    (sx - hw, sy - hgt),
                ];
                if style == WALL_HAVELI {
                    // lime-wash runs on unbroken from tile to tile
                    c.outline(0x12100c30, self.pix.max(z));
                }
                self.face_pat(c, tex, false);
                c.poly(&left);
                self.face_pat(c, tex, true);
                c.poly(&right);
                c.outline(0, 0.0);
                let tint = empire::style_tint(style);
                if tint != 0 {
                    c.fill(tint);
                    c.poly(&left);
                    c.poly(&right);
                }
                if style == WALL_ELVEN {
                    // pale, nearly white stone
                    c.fill(0xe8ecf070);
                    c.poly(&left);
                    c.fill(0xf0f4f890);
                    c.poly(&right);
                    c.fill(0x2a3a5020);
                    c.poly(&left);
                } else if style == WALL_DWARF {
                    // dark granite, with a band of bronze knotwork high on
                    // each face where the old runes are cut
                    c.fill(0x10141aa8);
                    c.poly(&left);
                    c.fill(0x10141a70);
                    c.poly(&right);
                    // (the Undercroft's granite is plain: no dwarf cut runes
                    // in it, only the dark)
                    if !self.map.in_under(x, y) {
                        let band = hgt * 0.8;
                        c.stroke(0x8a6a2aff, 2.0 * self.pix.max(z));
                        c.line(sx - hw, sy - band, sx, sy + hh - band);
                        c.line(sx, sy + hh - band, sx + hw, sy - band);
                        c.stroke(0xd8b050c0, self.pix.max(z));
                        c.line(sx - hw, sy - band - z, sx, sy + hh - band - z);
                        c.line(sx, sy + hh - band - z, sx + hw, sy - band - z);
                    }
                } else {
                    c.fill(if style == 4 { 0x000000a0 } else { 0x00000068 });
                    c.poly(&left);
                    c.fill(if style == 4 { 0x00000070 } else { 0x00000028 });
                    c.poly(&right);
                }
                // soot towards the ground
                c.fill(0x0a060430);
                c.poly(&[
                    (sx - hw, sy),
                    (sx, sy + hh),
                    (sx, sy + hh - hgt * 0.3),
                    (sx - hw, sy - hgt * 0.3),
                ]);
                c.poly(&[
                    (sx, sy + hh),
                    (sx + hw, sy),
                    (sx + hw, sy - hgt * 0.3),
                    (sx, sy + hh - hgt * 0.3),
                ]);
                c.outline(INK, self.pix.max(z));
                self.pat(c, tex, hgt);
                c.poly(&top);
                c.outline(0, 0.0);
                c.fill(0x0c080660);
                c.poly(&top);
                c.outline(INK, self.pix.max(z));
                // battlements on the open walls; the keep's lie under its roof
                if castle && self.map.tile(x, y) != T_FLOOR {
                    if style == WALL_CASTLE {
                        self.gloam_wall(c, x, y, sx, sy, hgt, z);
                    }
                    self.battlements(c, x, y, sx, sy, style, hgt, z);
                } else if matches!(style, WALL_ARENA | WALL_AQUEDUCT) {
                    self.arches(c, x, y, sx, sy, hgt, style, z);
                } else if style == WALL_JIANGNAN && self.map.building_at(x, y).is_none() {
                    self.garden_wall(c, x, y, sx, sy, hgt, z);
                } else if style == WALL_TULOU {
                    self.tulou_wall(c, x, y, sx, sy, hgt, z);
                } else if style != 4 {
                    if style == 3 {
                        self.timbers(c, x, y, sx, sy, storeys, z);
                    }
                    let out = self.map.tile(x, y + 1) != T_FLOOR
                        && !matches!(self.map.obj(x, y + 1), O_WALL | O_DOOR);
                    if (x + y) % 3 == 0 && out && style != WALL_TEMPLE {
                        for k in 0..storeys {
                            if southern(style) {
                                self.jharokha(c, x, y, &p, k, style, z, lights);
                            } else {
                                self.house_window(c, x, y, &p, k, style, z, lights);
                            }
                        }
                    }
                }
                // the shade under the eaves
                if !castle
                    && style != 4
                    && style != WALL_ELVEN
                    && self.map.building_at(x, y).is_some()
                {
                    c.outline(0, 0.0);
                    let e = 5.0 * z;
                    c.fill(0x00000050);
                    c.poly(&[
                        (sx - hw, sy - hgt),
                        (sx, sy + hh - hgt),
                        (sx, sy + hh - hgt + e),
                        (sx - hw, sy - hgt + e),
                    ]);
                    c.poly(&[
                        (sx, sy + hh - hgt),
                        (sx + hw, sy - hgt),
                        (sx + hw, sy - hgt + e),
                        (sx, sy + hh - hgt + e),
                    ]);
                    c.outline(INK, self.pix.max(z));
                }
                // a timber beam where each storey meets the next
                if storeys > 1 {
                    c.stroke(0x2a1a10ff, 1.5 * self.pix.max(z));
                    for k in 1..storeys {
                        let up = k as f32 * STOREY_PX * z;
                        c.line(sx - hw, sy - up, sx, sy + hh - up);
                        c.line(sx, sy + hh - up, sx + hw, sy - up);
                    }
                }
                self.wall_deco(c, x, y, sx, sy, style, z, t, lights);
            }
            O_DOOR if self.odd_door(x, y) => self.odd_door_draw(c, x, y, sx, sy, z),
            O_FENCE if style & 0x7f == HEDGE => self.hedge(c, x, y, sx, sy, z),
            O_WHEEL => self.water_wheel(c, x, y, z, t),
            O_STALL => self.stall(c, x, y, sx, sy, style, z, t, lights),
            O_SHIP => self.ship(c, x, y, z, t),
            O_BOAT => self.vela_boat(c, x, y, sx, sy, style, z, t),
            O_CAFE => self.vela_cafe(c, sx, sy, style, z, t, lights),
            O_URN => self.vela_urn(c, sx, sy, z),
            O_LIGHTHOUSE => self.vela_lighthouse(c, x, y, sx, sy, z, t, lights),
            O_KIOSK => self.vela_kiosk(c, sx, sy, style, z, lights),
            O_BANDSTAND => self.vela_bandstand(c, sx, sy, z, lights),
            O_BIGTREE => self.great_tree(c, x, y, sx, sy, z, t, lights),
            O_DOOR if self.map.door_shut(x, y) => {
                c.fill(0x4a2e18ff);
                c.poly(&[
                    p.at(-30.0, -1.0),
                    p.at(-20.0, 4.0),
                    p.at(-20.0, -26.0),
                    p.at(-30.0, -31.0),
                ]);
            }
            O_DOOR => self.open_door(c, x, y, z),
            O_STAIRS | O_FLIGHT => {
                let base = self.map.level(x, y) as f32;
                self.stairs(c, o, x, y, base, style, z);
            }
            O_ANVIL => {
                c.fill(0x00000050);
                c.ell(sx, sy, 14.0 * z, 6.0 * z);
                c.fill(0x404448ff);
                c.rect(sx - 4.0 * z, sy - 12.0 * z, 8.0 * z, 12.0 * z);
                c.fill(0x5a6066ff);
                c.poly(&[
                    p.at(-14.0, -12.0),
                    p.at(10.0, -12.0),
                    p.at(16.0, -16.0),
                    p.at(-10.0, -18.0),
                ]);
            }
            O_FORGE => {
                c.fill(0x6a3a2aff);
                c.poly(&[
                    p.at(-16.0, 0.0),
                    p.at(0.0, 8.0),
                    p.at(16.0, 0.0),
                    p.at(16.0, -18.0),
                    p.at(0.0, -10.0),
                    p.at(-16.0, -18.0),
                ]);
                c.fill(0x8a4a32ff);
                c.poly(&[
                    p.at(-16.0, -18.0),
                    p.at(0.0, -26.0),
                    p.at(16.0, -18.0),
                    p.at(0.0, -10.0),
                ]);
                let fl = 0.8 + (t * 9.0 + x as f32).sin() * 0.2;
                c.fill(0xff8a20ff);
                c.ell(sx, sy - 18.0 * z, 9.0 * z * fl, 4.0 * z);
                c.fill(0xffe060ff);
                c.ell(sx, sy - 19.0 * z, 4.0 * z * fl, 2.0 * z);
                lights.push((sx, sy - 18.0 * z, 90.0, 0xff9040ff));
            }
            O_GRAVE => {
                c.fill(0x00000040);
                c.ell(sx, sy, 10.0 * z, 4.0 * z);
                c.fill(0x8a8a88ff);
                c.rect(sx - 6.0 * z, sy - 16.0 * z, 12.0 * z, 16.0 * z);
                c.ell(sx, sy - 16.0 * z, 6.0 * z, 4.0 * z);
                c.stroke(0x505050ff, 1.2 * z);
                c.line(sx, sy - 16.0 * z, sx, sy - 6.0 * z);
                c.line(sx - 3.0 * z, sy - 12.0 * z, sx + 3.0 * z, sy - 12.0 * z);
                c.fill(0x6a5a40ff);
                c.poly(&[
                    p.at(-8.0, 4.0),
                    p.at(10.0, 10.0),
                    p.at(16.0, 6.0),
                    p.at(-2.0, 0.0),
                ]);
            }
            O_TENT => {
                c.fill(0x00000040);
                c.ell(sx, sy, 24.0 * z, 10.0 * z);
                c.fill(0x8a7050ff);
                c.poly(&[p.at(-24.0, 0.0), p.at(0.0, 10.0), p.at(0.0, -30.0)]);
                c.fill(0xa88a62ff);
                c.poly(&[p.at(0.0, 10.0), p.at(24.0, 0.0), p.at(0.0, -30.0)]);
                c.fill(0x2a2018ff);
                c.poly(&[p.at(-4.0, 8.0), p.at(4.0, 8.0), p.at(0.0, -8.0)]);
            }
            O_FIRE => {
                c.fill(0x4a3020ff);
                c.rect(sx - 10.0 * z, sy - 3.0 * z, 20.0 * z, 4.0 * z);
                for k in 0..3 {
                    let kf = k as f32;
                    let fl = (t * 10.0 + kf * 2.1).sin() * 3.0 * z;
                    c.fill(if k == 2 { 0xffe070ff } else { 0xff7a20e0 });
                    c.ell(
                        sx + (kf - 1.0) * 4.0 * z,
                        sy - 8.0 * z - fl.abs(),
                        (6.0 - kf) * z,
                        (10.0 - kf * 2.0) * z + fl,
                    );
                }
                lights.push((sx, sy - 8.0 * z, 140.0, 0xff9040ff));
            }
            O_ANKH => {
                c.fill(0x8a8478ff);
                c.poly(&[
                    p.at(-12.0, 0.0),
                    p.at(0.0, 6.0),
                    p.at(12.0, 0.0),
                    p.at(0.0, -6.0),
                ]);
                c.stroke(0xe8c040ff, 3.5 * z);
                c.ell_s(sx, sy - 40.0 * z, 5.0 * z, 7.0 * z);
                c.line(sx, sy - 33.0 * z, sx, sy - 4.0 * z);
                c.line(sx - 9.0 * z, sy - 30.0 * z, sx + 9.0 * z, sy - 30.0 * z);
                let gl = 0.5 + (t * 2.0).sin() * 0.2;
                c.fill(with_a(0xfff0a0ff, gl * 0.25));
                c.ell(sx, sy - 25.0 * z, 16.0 * z, 26.0 * z);
                lights.push((sx, sy - 25.0 * z, 110.0, 0xffe090ff));
            }
            O_LAMP => {
                // stone pedestal with an iron fire bowl
                c.fill(0x5a5650ff);
                c.poly(&[
                    p.at(-6.0, 0.0),
                    p.at(6.0, 0.0),
                    p.at(4.0, -20.0),
                    p.at(-4.0, -20.0),
                ]);
                c.fill(0x2a2420ff);
                c.ell(sx, sy - 22.0 * z, 10.0 * z, 4.5 * z);
                c.outline(0, 0.0);
                // put out by day
                for k in 0..if self.lamps_lit() { 3 } else { 0 } {
                    let kf = k as f32;
                    let fl = (t * 11.0 + kf * 2.3 + x as f32).sin() * 2.5 * z;
                    c.fill(if k == 2 { 0xffe070ff } else { 0xff6a18e0 });
                    c.ell(
                        sx + (kf - 1.0) * 3.5 * z,
                        sy - 27.0 * z - fl.abs(),
                        (5.0 - kf) * z,
                        (8.0 - kf * 1.5) * z + fl,
                    );
                }
                c.outline(INK, self.pix.max(z));
                if self.lamps_lit() {
                    lights.push((sx, sy - 26.0 * z, 150.0, 0xffa050ff));
                }
            }
            O_MUSHROOM => {
                let big = 0.8 + h2(x, y, 5) * 0.6;
                let cap = if sh % 2 == 0 { 0x8a3a2aff } else { 0x6a5a8aff };
                c.fill(0xc8bca0ff);
                c.poly(&[
                    p.at(-4.0 * big, 0.0),
                    p.at(4.0 * big, 0.0),
                    p.at(3.0 * big, -26.0 * big),
                    p.at(-3.0 * big, -26.0 * big),
                ]);
                c.fill(cap);
                c.ell(sx, sy - 28.0 * z * big, 18.0 * z * big, 9.0 * z * big);
                c.fill(shade(cap, 1.3));
                c.ell(
                    sx - 4.0 * z * big,
                    sy - 31.0 * z * big,
                    8.0 * z * big,
                    4.0 * z * big,
                );
                c.outline(0, 0.0);
                c.fill(0xe8dcc0ff);
                for k in 0..4 {
                    let (u, v) = (h2(x, y, k) * 24.0 - 12.0, h2(x, y, k + 7) * 6.0 - 32.0);
                    c.rect(sx + u * z * big, sy + v * z * big, 2.0 * z, 1.5 * z);
                }
                c.outline(INK, self.pix.max(z));
            }
            O_BARREL => {
                c.fill(0x6a4424ff);
                c.rect(sx - 7.0 * z, sy - 18.0 * z, 14.0 * z, 16.0 * z);
                c.ell(sx, sy - 2.0 * z, 7.0 * z, 3.0 * z);
                c.fill(0x8a5a30ff);
                c.ell(sx, sy - 18.0 * z, 7.0 * z, 3.0 * z);
                c.outline(0, 0.0);
                c.stroke(0x2a2420ff, 1.5 * z);
                c.line(sx - 7.0 * z, sy - 7.0 * z, sx + 7.0 * z, sy - 7.0 * z);
                c.line(sx - 7.0 * z, sy - 14.0 * z, sx + 7.0 * z, sy - 14.0 * z);
                c.outline(INK, self.pix.max(z));
            }
            O_CRATE => {
                let hgt = 14.0 * z;
                let (w2, h2_) = (13.0 * z, 6.5 * z);
                c.fill(0x5a4026ff);
                c.poly(&[
                    (sx - w2, sy),
                    (sx, sy + h2_),
                    (sx, sy + h2_ - hgt),
                    (sx - w2, sy - hgt),
                ]);
                c.fill(0x7a5632ff);
                c.poly(&[
                    (sx, sy + h2_),
                    (sx + w2, sy),
                    (sx + w2, sy - hgt),
                    (sx, sy + h2_ - hgt),
                ]);
                c.fill(0x92683cff);
                c.poly(&[
                    (sx, sy - h2_ - hgt),
                    (sx + w2, sy - hgt),
                    (sx, sy + h2_ - hgt),
                    (sx - w2, sy - hgt),
                ]);
                c.outline(0, 0.0);
                c.stroke(0x3a2814ff, self.pix.max(z));
                c.line(sx - w2, sy - hgt, sx, sy + h2_);
                c.line(sx, sy + h2_ - hgt, sx + w2, sy);
                c.outline(INK, self.pix.max(z));
            }
            O_BONES => {
                c.outline(0, 0.0);
                c.stroke(0xd8d0b8ff, 2.0 * z);
                let a = h2(x, y, 1) * 6.0;
                c.line(sx - 8.0 * z, sy + a * z * 0.3, sx + 6.0 * z, sy - 3.0 * z);
                c.line(
                    sx - 3.0 * z,
                    sy + 4.0 * z,
                    sx + 2.0 * z,
                    sy - 4.0 * z + a * 0.3,
                );
                c.fill(0xe0d8c0ff);
                c.ell(sx + 9.0 * z, sy + 1.0 * z, 4.0 * z, 3.5 * z);
                c.fill(0x1a1410ff);
                c.rect(
                    sx + 7.5 * z,
                    sy,
                    1.2 * self.pix.max(z),
                    1.2 * self.pix.max(z),
                );
                c.rect(
                    sx + 10.0 * z,
                    sy,
                    1.2 * self.pix.max(z),
                    1.2 * self.pix.max(z),
                );
                c.outline(INK, self.pix.max(z));
            }
            O_FOUNTAIN => {
                c.fill(0x9a9a98ff);
                c.poly(&[(sx, sy - hh), (sx + hw, sy), (sx, sy + hh), (sx - hw, sy)]);
                c.fill(0x7a7a78ff);
                c.poly(&[
                    (sx - hw, sy),
                    (sx, sy + hh),
                    (sx, sy + hh - 6.0 * z),
                    (sx - hw, sy - 6.0 * z),
                ]);
                c.poly(&[
                    (sx, sy + hh),
                    (sx + hw, sy),
                    (sx + hw, sy - 6.0 * z),
                    (sx, sy + hh - 6.0 * z),
                ]);
                let w = shade(0x3a7ab0ff, 1.0 + (t * 2.0 + x as f32).sin() * 0.08);
                c.fill(w);
                c.poly(&[
                    (sx, sy - hh * 0.7 - 6.0 * z),
                    (sx + hw * 0.75, sy - 6.0 * z),
                    (sx, sy + hh * 0.7 - 6.0 * z),
                    (sx - hw * 0.75, sy - 6.0 * z),
                ]);
                if (x + y) % 2 == 0 {
                    c.fill(0xd0e8ffc0);
                    let j = (t * 8.0).sin() * 2.0 * z;
                    c.ell(sx, sy - 14.0 * z + j, 2.0 * z, 8.0 * z);
                }
            }
            O_BUSH => {
                c.fill(0x00000030);
                c.ell(sx, sy, 10.0 * z, 4.0 * z);
                c.fill(shade(0x3d7a2aff, 0.9 + sh as f32 / 900.0));
                c.ell(sx - 4.0 * z, sy - 6.0 * z, 7.0 * z, 6.0 * z);
                c.ell(sx + 4.0 * z, sy - 7.0 * z, 7.0 * z, 6.0 * z);
                c.fill(0x4f9036ff);
                c.ell(sx, sy - 10.0 * z, 6.0 * z, 5.0 * z);
            }
            O_BOULDER => {
                c.fill(0x00000040);
                c.ell(sx, sy, 14.0 * z, 6.0 * z);
                c.fill(0x7a766cff);
                c.ell(sx, sy - 8.0 * z, 13.0 * z, 10.0 * z);
                c.fill(0x9a968aff);
                c.ell(sx - 3.0 * z, sy - 12.0 * z, 6.0 * z, 4.0 * z);
            }
            O_FENCE => {
                c.stroke(0x3a3a3aff, 2.0 * z);
                let horiz = self.map.obj(x + 1, y) == O_FENCE || self.map.obj(x - 1, y) == O_FENCE;
                let (a, b) = if horiz {
                    (p.at(-16.0, -8.0), p.at(16.0, 8.0))
                } else {
                    (p.at(16.0, -8.0), p.at(-16.0, 8.0))
                };
                for k in [0.0f32, 0.5, 1.0] {
                    let (px, py) = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
                    c.line(px, py, px, py - 16.0 * z);
                }
                c.line(a.0, a.1 - 12.0 * z, b.0, b.1 - 12.0 * z);
                c.line(a.0, a.1 - 6.0 * z, b.0, b.1 - 6.0 * z);
            }
            O_FLOWERS => {
                let cols = [0xe04060ff, 0xf0d040ff, 0xffffffff, 0x8060e0ff];
                for k in 0..5 {
                    let kf = k as f32;
                    let ox = ((sh as f32 + kf * 47.0) % 24.0 - 12.0) * z;
                    let oy = ((sh as f32 * 0.7 + kf * 31.0) % 10.0 - 5.0) * z;
                    c.fill(cols[(k + sh as usize) % 4]);
                    c.ell(sx + ox, sy + oy - 2.0 * z, 2.0 * z, 1.6 * z);
                }
            }
            O_HOARD => {
                c.fill(0xc89a28ff);
                c.ell(sx, sy - 4.0 * z, 20.0 * z, 9.0 * z);
                c.fill(0xf0c840ff);
                c.ell(sx - 3.0 * z, sy - 8.0 * z, 12.0 * z, 6.0 * z);
                let sp = (t * 3.0 + x as f32).sin();
                if sp > 0.6 {
                    c.fill(0xffffffff);
                    c.ell(sx + 5.0 * z, sy - 10.0 * z, 1.5 * z, 4.0 * z);
                    c.ell(sx + 5.0 * z, sy - 10.0 * z, 4.0 * z, 1.5 * z);
                }
                lights.push((sx, sy - 6.0 * z, 70.0, 0xffd060ff));
            }
            O_SIGN => {
                c.stroke(0x4a3020ff, 2.0 * z);
                c.line(sx, sy, sx, sy - 22.0 * z);
                c.fill(0x8a6238ff);
                c.rect(sx - 10.0 * z, sy - 30.0 * z, 20.0 * z, 10.0 * z);
                if let Some(l) = self.sign_label(x, y) {
                    let hid = self.sign_hidden(x, y);
                    if hid {
                        c.alpha(0.18);
                    }
                    c.fill(0xf0e0b0ff);
                    c.text(sx, sy - 22.0 * z, 6.5 * z, 0, l, 0x00000000);
                    if hid {
                        c.alpha(1.0);
                    }
                }
            }
            _ => {}
        }
    }

    /// Whether someone stands just in front of the sign at (x, y), so that
    /// their figure covers its board: its words, drawn over the world for
    /// crispness, would show through them.
    fn sign_hidden(&self, x: i32, y: i32) -> bool {
        let (sd, sc) = ((x + y) as f32, (x - y) as f32);
        self.ents.iter().any(|e| {
            if e.dead {
                return false;
            }
            let (d, col) = (e.x + e.y - sd, e.x - e.y - sc);
            d > 0.4 && d < 3.2 && col.abs() < 1.2
        })
    }

    /// Draw the object on tile (x, y) in pass 2 (`in_front`: in front of the
    /// player, so see-through inside the circle about them).
    #[allow(clippy::too_many_arguments)]
    fn pass_object(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        in_front: bool,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let i = idx(x, y);
        let o = self.map.o[i];
        let (sx, sy) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
        // walls and anything tall in front of the player turn
        // see-through inside the circle about them (`render/see.rs`)
        let occl = match o {
            O_PART => false,
            O_WALL => in_front,
            _ => in_front && size(o).1 >= 1.4,
        };
        c.outline(INK, self.pix.max(z));
        let from = c.cmd.len();
        let lit = lights.len();
        self.object(
            c,
            o,
            x,
            y,
            sx,
            sy,
            self.map.shade[i],
            self.map.style[i],
            z,
            t,
            lights,
        );
        // a candle or hearth under a closed roof lights only
        // its room: none of it shows outside but at the windows
        if self.shut_in(x, y) {
            lights.truncate(lit);
        }
        c.outline(0, 0.0);
        // the storeys above a doorway are wall
        if o == O_DOOR {
            self.over_door(c, x, y, sx, sy, z, t, lights);
        }
        self.veil(c, from, occl, None, z);
    }

    /// Draw entity `k` in pass 2.
    fn pass_ent(
        &self,
        c: &mut Canvas,
        k: usize,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let e = &self.ents[k];
        let (sx, sy) = self.scr_h(e.x, e.y, e.anim.vz);
        if sx > -150.0 && sx < self.w + 150.0 && sy > -150.0 && sy < self.h + 250.0 {
            // a lantern carried after dark lights the way (a monk of
            // Greyveil's now and then, the bone-peddler always, the watch on
            // its rounds)
            if matches!(e.k, EK::Npc(V_MONK | V_PEDDLER | V_GUARD))
                && self.lamps_lit()
                && self.look_for_ent(e).is_some_and(|l| l.lantern)
            {
                lights.push((sx + 5.0 * z, sy - 10.0 * z, 85.0, 0xffb050ff));
            }
            // Nobody's lantern, open a finger's breadth; and as much of a thief
            // as the eye makes out, once it is used to the dark
            if self.is_thief(e.id) {
                let nobody = self.thieves.nobody == Some(e.id);
                lights.push(if nobody {
                    (sx + 24.0 * z, sy, 78.0, 0xffb050ff)
                } else {
                    (sx, sy - 16.0 * z, 52.0, 0x7c8cb4ff)
                });
            }
            // the windows of a hut that is out by night
            if self.lamps_lit() && !e.dead && crate::game::witches::names_a_hut(e) {
                lights.push((sx, sy - 50.0 * z, 130.0, 0xffb850ff));
            }
            // and the lamp on a broom
            if matches!(e.k, EK::Mon(m) if MONS[m].id == crate::game::witches::FLYER) {
                c.outline(0, 0.0);
                c.alpha(0.5);
                c.glow(sx, sy - 34.0 * z, 30.0 * z, 0x8c70c0ff);
                c.alpha(1.0);
                lights.push((sx, sy - 30.0 * z, 120.0, 0xe0c8ffff));
            }
            // the Bane of Dolgrim burns: a red light about it in the dark
            if matches!(e.k, EK::Mon(m) if MONS[m].id == "deepbane") && !e.dead {
                let fl = 0.85 + (t * 9.0).sin() * 0.1 + (t * 21.0).sin() * 0.05;
                c.outline(0, 0.0);
                c.alpha(0.22);
                c.glow(sx, sy - 60.0 * z, 70.0 * z * fl, 0xff4a10ff);
                c.alpha(1.0);
                lights.push((sx, sy - 20.0 * z, 200.0 * fl, 0xb03010ff));
            }
            c.outline(INK, self.pix.max(z));
            // a boat with goods in it: the boatman is part of its picture
            if let Some(k) = self.cargo_boat(e.id) {
                self.goods_boat(c, k, e, sx, sy, z, t, lights);
                return;
            }
            self.entity(c, e, sx, sy, z, t);
            c.outline(0, 0.0);
        }
    }

    /// The tiles whose things are drawn after a house's roof rather than
    /// in their row: those just east and south of it, in front of it, that
    /// come before its front corner (which is where its roof is put down),
    /// so a tree or a passer-by beside a house is not hidden by its roof.
    /// Each waits for the latest roof it is in front of, unless that would
    /// put it over a roof it stands behind.
    fn roof_holds(
        &self,
        s0: i32,
        s1: i32,
        d0: i32,
        d1: i32,
    ) -> std::collections::HashMap<(i32, i32), usize> {
        const R: i32 = 3;
        let mut held: std::collections::HashMap<(i32, i32), usize> = Default::default();
        let front = |b: &Building| b.x + b.w - 1 + b.y + b.h - 1;
        let near = |b: &Building| {
            let f = front(b);
            f >= s0 - 1 && b.x + b.y <= s1 + ROOF_REACH && {
                let (dl, dr) = (b.x - b.y - b.h - R, b.x - b.y + b.w + R);
                dr >= d0 && dl <= d1
            }
        };
        let bs = &self.map.buildings;
        for (bi, b) in bs.iter().enumerate() {
            if !near(b) {
                continue;
            }
            let f = front(b);
            let mut claim = |x: i32, y: i32| {
                if x + y > f || !inb(x, y) || self.map.building_at(x, y).is_some() {
                    return;
                }
                match held.get(&(x, y)) {
                    Some(&o) if front(&bs[o]) >= f => {}
                    _ => {
                        held.insert((x, y), bi);
                    }
                }
            };
            for x in b.x + b.w..b.x + b.w + R {
                for y in b.y - 1..b.y + b.h {
                    claim(x, y);
                }
            }
            for y in b.y + b.h..b.y + b.h + R {
                for x in b.x - 1..b.x + b.w {
                    claim(x, y);
                }
            }
        }
        // none held past a roof it stands behind (north or west of a house
        // whose roof comes down before the one it waits for)
        // (of the houses only those whose fronts are between)
        let lo = held.keys().map(|&(x, y)| x + y).min().unwrap_or(0);
        let hi = held.values().map(|&b| front(&bs[b])).max().unwrap_or(0);
        let about: Vec<&Building> = (bs.iter())
            .filter(|c| (lo..hi).contains(&front(c)))
            .collect();
        held.retain(|&(x, y), bi| {
            let until = front(&bs[*bi]);
            !about.iter().any(|c| {
                let fc = front(c);
                fc >= x + y
                    && fc < until
                    && x < c.x + c.w
                    && y < c.y + c.h
                    && x >= c.x - R
                    && y >= c.y - R
            })
        });
        held
    }

    /// A hipped roof over a building: lifted away while the player is inside,
    /// see-through while the player is just behind it.
    fn roof(&self, c: &mut Canvas, b: &Building, z: f32) {
        #[cfg(test)]
        ROOFS_DRAWN.with(|r| r.borrow_mut().push((b.x, b.y)));
        // the build studio may lift them all
        if self.studio.on && !self.studio.roofs {
            return;
        }
        // a house burnt out, or unroofed by a tornado, has no roof
        // (`game/blaze.rs`, `game/twister.rs`)
        if !self.map.open.is_empty() {
            if let Some(me) = self.map.buildings.iter().position(|o| std::ptr::eq(o, b)) {
                if self.map.opened(me) {
                    // being mended: scaffolding (`game/rebuild.rs`)
                    if b.part_of.is_none() && self.scaffolded(me) {
                        self.scaffold(c, b, z);
                    }
                    return;
                }
            }
        }
        let (px, py) = self.ents[0].tile();
        let (bw, bh) = (b.w - 1, b.h - 1);
        if px >= b.x && px <= b.x + bw && py >= b.y && py <= b.y + bh {
            return;
        }
        // a house built of several parts opens up all together
        let bs = &self.map.buildings;
        let house = |i: usize| bs[i].part_of.unwrap_or(i);
        if let (Some(me), Some(at)) = (
            bs.iter().position(|o| std::ptr::eq(o, b)),
            self.map.building_at(px, py),
        ) {
            if bs[at].room(px, py) && house(me) == house(at) {
                return;
            }
        }
        if b.style == WALL_BURROW {
            return self.mound(c, b, z);
        }
        // a roof is drawn at its front corner: after the player when they
        // are behind it, and then it turns see-through inside the circle
        // about them (`render/see.rs`)
        let p = &self.ents[0];
        let front = ((b.x + bw + b.y + bh) as f32) > p.x + p.y + 0.3;
        let from = c.cmd.len();
        let drawn = self.tower_roof(c, b, z, 1.0)
            || self.south_roof(c, b, z, 1.0)
            || self.gothic_roof(c, b, z, 1.0)
            || self.gloam_keep_roof(c, b, z, 1.0)
            || self.china_roof(c, b, z, 1.0)
            || self.vela_roof(c, b, z, 1.0)
            || self.longhouse_roof(c, b, z)
            || self.howe_roof(c, b, z)
            || self.crooked_roof(c, b, z)
            || self.beehive_roof(c, b, z)
            || self.thatch_roof(c, b, z);
        // one put down from the cache tells where it lies
        let mut seen = None;
        if !drawn {
            seen = self.roof_cached(c, b, z);
            self.roof_generic(c, b, z, seen.is_none(), true);
        }
        self.veil(c, from, front, seen.as_ref(), z);
        // its outline, for the night to keep dark (`render/light.rs`)
        self.shade_roof(c, b, from, front, seen.as_ref(), z);
    }

    /// Put a common pitched roof down from the cache, drawing it into the
    /// cache first if it isn't there yet, and give where it lies on screen
    /// (its box, and its outline). None when the cache is off or this frame
    /// has drawn enough into it: then draw it live.
    fn roof_cached(&self, c: &mut Canvas, b: &Building, z: f32) -> Option<see::Seen> {
        let mut rc = self.ground.roofs.borrow_mut();
        if !rc.on {
            return None;
        }
        let key = (b.x, b.y, b.w, b.h, b.style, b.storeys(), b.vendor);
        let (pix, a) = (self.pix, self.zoom / self.pix);
        // art-pixel position of the screen's top-left corner, a whole number
        // (the camera moves in whole art pixels; see `render`)
        let ox = (self.camx * a - self.w / (2.0 * pix)).round();
        let oy = (self.camy * a - self.h / (2.0 * pix)).round();
        let frame = rc.frame;
        let im = match rc.map.get_mut(&key) {
            Some(im) => {
                im.last = frame;
                im.clone()
            }
            None => {
                if rc.built >= ROOF_BUILDS {
                    return None;
                }
                rc.built += 1;
                let mut s = Canvas {
                    ink: c.ink,
                    mute_ink: c.mute_ink,
                    ..Default::default()
                };
                self.roof_generic(&mut s, b, z, true, false);
                let Some((x0, y0, x1, y1)) = s.bounds() else {
                    return None;
                };
                // a whole art pixel of room all round
                let gx = (x0 / pix).floor() - 1.0 + ox;
                let gy = (y0 / pix).floor() - 1.0 + oy;
                let w = ((x1 / pix).ceil() + 1.0 + ox - gx).max(1.0) as u32;
                let h = ((y1 / pix).ceil() + 1.0 + oy - gy).max(1.0) as u32;
                let id = chunk_id();
                c.chunk_begin(id, w, h);
                c.append_shifted(&s, -(gx - ox) * pix, -(gy - oy) * pix);
                c.chunk_end();
                let hull: Vec<(f32, f32)> = see::hull(&s.cmd)
                    .into_iter()
                    .map(|(x, y)| (x / pix + ox, y / pix + oy))
                    .collect();
                let im = RoofImg {
                    id,
                    gx,
                    gy,
                    w: w as f32,
                    h: h as f32,
                    hull: hull.into(),
                    last: frame,
                };
                rc.map.insert(key, im.clone());
                im
            }
        };
        c.chunk_draw(im.id, (im.gx - ox) * pix, (im.gy - oy) * pix);
        // as the roof drawn live leaves it
        c.outline(0, 0.0);
        let at = |x: f32, y: f32| ((x - ox) * pix, (y - oy) * pix);
        let (x0, y0) = at(im.gx, im.gy);
        let (x1, y1) = at(im.gx + im.w, im.gy + im.h);
        Some(see::Seen {
            bx: (x0, y0, x1, y1),
            hull: im.hull.iter().map(|&(x, y)| at(x, y)).collect(),
        })
    }

    /// A common pitched roof of shingle courses: its `body` and the `smoke`
    /// from its chimney, if it has one.
    fn roof_generic(&self, c: &mut Canvas, b: &Building, z: f32, body: bool, smoke: bool) {
        let bw = b.w - 1;
        let bh = b.h - 1;
        let (x0, y0, x1, y1) = (
            b.x as f32 - 0.8,
            b.y as f32 - 0.8,
            (b.x + bw) as f32 + 0.8,
            (b.y + bh) as f32 + 0.8,
        );
        let ym = (y0 + y1) / 2.0;
        let hw = (y1 - y0) / 2.0;
        let (rx0, rx1) = (x0 + hw, x1 - hw);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let ridge = eave + 34.0 * z * (b.h as f32 / 6.0);
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let sp = |x: f32, y: f32, h: f32| {
            let (a, b) = self.to_screen(x, y);
            (a, b - h - floor)
        };
        let inn = b.vendor == V_PROV && b.style == 2;
        let base = match b.style {
            1 => 0x4a505eff,
            2 => 0x5a3a24ff,
            // plastered houses: tiles of red clay, some older and browner
            3 => [0x7a3a28ff, 0x8a4a2cff, 0x6a3a2eff][(b.x * 7 + b.y * 3).rem_euclid(3) as usize],
            WALL_CASTLE => 0x34383fff,
            WALL_ELVEN => 0x6a8098ff,
            // heavy slabs of dark slate
            WALL_DWARF => 0x2a2e34ff,
            // old brown slate, mossed
            WALL_ABBEY => 0x4a3e36ff,
            // Velaquara's: a villa's tiles of red clay, sun-faded; the
            // shophouses' older, browner, mossed
            WALL_VILLA => {
                [0xb05a34ff, 0xa04e2eff, 0xb8683aff][(b.x * 5 + b.y * 3).rem_euclid(3) as usize]
            }
            WALL_SHOP => [0x8a4a2cff, 0x7a4632ff, 0x9a5230ff, 0x6a4a3aff]
                [(b.x * 7 + b.y).rem_euclid(4) as usize],
            // Rome's tiles of red clay
            WALL_ROMAN | WALL_MARBLE => {
                [0x9a4a2aff, 0xa8562eff, 0x8a4228ff][(b.x * 7 + b.y * 3).rem_euclid(3) as usize]
            }
            _ => 0x3a3a40ff,
        };
        let faces: [(Vec<(f32, f32)>, f32); 4] = [
            (
                vec![
                    sp(x0, y0, eave),
                    sp(x1, y0, eave),
                    sp(rx1, ym, ridge),
                    sp(rx0, ym, ridge),
                ],
                0.6,
            ),
            (
                vec![sp(x0, y0, eave), sp(rx0, ym, ridge), sp(x0, y1, eave)],
                0.95,
            ),
            (
                vec![sp(x1, y0, eave), sp(x1, y1, eave), sp(rx1, ym, ridge)],
                0.7,
            ),
            (
                vec![
                    sp(x0, y1, eave),
                    sp(rx0, ym, ridge),
                    sp(rx1, ym, ridge),
                    sp(x1, y1, eave),
                ],
                1.0,
            ),
        ];
        let ink = self.pix.max(z);
        // the halls under the mountain have a mountain for a roof above them
        let snowy = self.snowy(b.x, b.y) && b.style != WALL_DWARF;
        if body {
            for (fi, (pts, k)) in faces.iter().enumerate() {
                c.outline(INK, ink);
                c.fill(shade(base, *k));
                c.poly(pts);
                c.outline(0, 0.0);
                // courses of shingles running parallel to the eaves: course r runs
                // from l0 to l1, r = 0 at the eave and n at the ridge
                let n = 7;
                let course = |r: i32| {
                    let f = r as f32 / n as f32;
                    let lerp = |p: (f32, f32), q: (f32, f32)| {
                        (p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f)
                    };
                    if pts.len() == 4 {
                        // trapezoid: eave edge pts[0]-pts[1] (north) or pts[0]-pts[3] (south)
                        if *k < 0.65 {
                            (lerp(pts[0], pts[3]), lerp(pts[1], pts[2]))
                        } else {
                            (lerp(pts[0], pts[1]), lerp(pts[3], pts[2]))
                        }
                    } else {
                        let apex = if *k > 0.9 { pts[1] } else { pts[2] };
                        let (e0, e1) = if *k > 0.9 {
                            (pts[0], pts[2])
                        } else {
                            (pts[0], pts[1])
                        };
                        (lerp(e0, apex), lerp(e1, apex))
                    }
                };
                let tiled = b.style != WALL_ELVEN;
                for r in 0..n {
                    let (l0, l1) = course(r);
                    let (m0, m1) = course(r + 1);
                    let at = |p: (f32, f32), q: (f32, f32), f: f32| {
                        (p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f)
                    };
                    // each tile laid in its own tone, as a pixel artist varies
                    // them, with the shade of the course above falling across
                    // its top
                    if tiled {
                        let len = ((l1.0 - l0.0).powi(2) + (l1.1 - l0.1).powi(2)).sqrt();
                        let m = (len / (9.0 * z)).floor() as i32;
                        let off = if r % 2 == 0 { 0.5 } else { 1.0 };
                        let mut cuts = vec![0.0f32];
                        for j in 0..m {
                            let f = (j as f32 + off) / (m as f32 + 0.5);
                            if f < 1.0 {
                                cuts.push(f);
                            }
                        }
                        cuts.push(1.0);
                        for (j, w) in cuts.windows(2).enumerate() {
                            let hv =
                                h2(b.x * 13 + r * 7, b.y * 11 + j as i32, (k * 10.0) as i32 + 3);
                            let tone = [0.86, 0.95, 1.04, 1.13][(hv * 4.0) as usize % 4];
                            let (a0, a1) = (at(l0, l1, w[0]), at(l0, l1, w[1]));
                            let (b0, b1) = (at(m0, m1, w[0]), at(m0, m1, w[1]));
                            c.fill(shade(base, k * tone));
                            c.poly(&[a0, a1, b1, b0]);
                            let (s0, s1) = (at(b0, a0, 0.16), at(b1, a1, 0.16));
                            c.fill(shade(base, k * tone * 0.78));
                            c.poly(&[s0, s1, b1, b0]);
                        }
                    }
                    if r > 0 {
                        c.stroke(shade(base, k * 0.62), ink);
                        c.line(l0.0, l0.1, l1.0, l1.1);
                    }
                    // a lit lip along the lower edge of each course
                    c.stroke(with_a(shade(base, k * 1.25), 0.5), ink);
                    let (o0, o1) = (
                        (l0.0 + (m0.0 - l0.0) * 0.18, l0.1 + (m0.1 - l0.1) * 0.18),
                        (l1.0 + (m1.0 - l1.0) * 0.18, l1.1 + (m1.1 - l1.1) * 0.18),
                    );
                    c.line(o0.0, o0.1, o1.0, o1.1);
                    if !tiled {
                        continue;
                    }
                    // the joints between tiles, staggered course by course
                    let len = ((l1.0 - l0.0).powi(2) + (l1.1 - l0.1).powi(2)).sqrt();
                    let m = (len / (9.0 * z)).floor() as i32;
                    c.stroke(shade(base, k * 0.55), ink);
                    for j in 0..m {
                        let f = (j as f32 + if r % 2 == 0 { 0.5 } else { 1.0 }) / (m as f32 + 0.5);
                        if f >= 1.0 {
                            continue;
                        }
                        let a = (l0.0 + (l1.0 - l0.0) * f, l0.1 + (l1.1 - l0.1) * f);
                        let bq = (m0.0 + (m1.0 - m0.0) * f, m0.1 + (m1.1 - m0.1) * f);
                        let e = (a.0 + (bq.0 - a.0) * 0.8, a.1 + (bq.1 - a.1) * 0.8);
                        c.line(a.0, a.1, e.0, e.1);
                        // the odd tile darker, or green with moss
                        let hv = h2(b.x * 31 + r, b.y * 17 + j, (k * 10.0) as i32);
                        if hv < 0.12 || (hv > 0.94 && b.style != 1) {
                            let g = (j as f32 + 0.5 + if r % 2 == 0 { 0.5 } else { 1.0 })
                                / (m as f32 + 0.5);
                            if g < 1.0 {
                                let q = (l0.0 + (l1.0 - l0.0) * g, l0.1 + (l1.1 - l0.1) * g);
                                let q2 = (m0.0 + (m1.0 - m0.0) * g, m0.1 + (m1.1 - m0.1) * g);
                                let (cx, cy) = (
                                    (a.0 + q.0 + bq.0 + q2.0) / 4.0,
                                    (a.1 + q.1 + bq.1 + q2.1) / 4.0,
                                );
                                c.fill(if hv < 0.12 { 0x00000038 } else { 0x4a6a2a70 });
                                c.ell(cx, cy, 3.5 * z, 2.2 * z);
                            }
                        }
                    }
                }
                // the eave board
                let (e0, e1) = course(0);
                c.stroke(shade(base, k * 0.4), 1.5 * ink);
                c.line(e0.0, e0.1, e1.0, e1.1);
                if snowy {
                    // as eave left, eave right, ridge right, ridge left
                    let q = match fi {
                        0 => [pts[0], pts[1], pts[2], pts[3]],
                        1 => [pts[0], pts[2], pts[1], pts[1]],
                        2 => [pts[0], pts[1], pts[2], pts[2]],
                        _ => [pts[0], pts[3], pts[2], pts[1]],
                    };
                    let seed = b.x * 13 + b.y * 7 + fi as i32 * 101;
                    self.snow_slope(c, &q, *k, seed, z, fi >= 2, base);
                }
            }
            // ridge cap
            c.stroke(shade(base, 0.45), 2.0 * ink);
            let (r0, r1) = (sp(rx0, ym, ridge), sp(rx1, ym, ridge));
            c.line(r0.0, r0.1, r1.0, r1.1);
            if snowy {
                self.snow_ridge(c, r0, r1, z);
            }
            if b.style == WALL_DWARF {
                // a bronze ridge cap, catching what light reaches the hold
                c.stroke(0xa8823aff, ink);
                c.line(r0.0, r0.1 - 0.5 * z, r1.0, r1.1 - 0.5 * z);
            }
            if b.style == WALL_ELVEN {
                // slender silver spires at the ridge's ends, each with a star
                for (sx, sy) in [r0, r1] {
                    c.stroke(0xd8e0e8ff, 1.5 * ink);
                    c.line(sx, sy, sx, sy - 22.0 * z);
                    c.fill(0xf0f4ffff);
                    c.ell(sx, sy - 23.0 * z, 2.0 * z, 2.0 * z);
                    c.alpha(0.5);
                    c.glow(sx, sy - 23.0 * z, 9.0 * z, 0xc0d8ffff);
                    c.alpha(1.0);
                }
            }
        }
        // every hall under the mountain keeps a fire going
        if inn
            || b.vendor == V_SMITH
            || b.vendor == V_BARKEEP
            || b.vendor == V_LORD
            || b.style == WALL_DWARF
        {
            // a stone chimney with a wisp of smoke
            let (cx, cy) = sp(rx1 - 0.6, ym - 0.4, ridge - 6.0 * z);
            if body {
                c.outline(INK, ink);
                c.fill(0x5a5650ff);
                c.rect(cx - 5.0 * z, cy - 22.0 * z, 10.0 * z, 26.0 * z);
                c.fill(0x2a2624ff);
                c.rect(cx - 6.0 * z, cy - 24.0 * z, 12.0 * z, 4.0 * z);
                c.outline(0, 0.0);
                if snowy {
                    // snow on the cap, but for the flue the heat keeps clear
                    c.fill(shade(snow::ROOF_SNOW, 0.95));
                    c.rect(cx - 6.0 * z, cy - 26.0 * z, 4.0 * z, 2.5 * z);
                    c.rect(cx + 2.0 * z, cy - 26.0 * z, 4.0 * z, 2.5 * z);
                }
            }
            if smoke {
                for k in 0..4 {
                    let kf = k as f32;
                    let t = (self.clock * 0.4 + kf * 0.25).fract();
                    c.fill(with_a(0x8a8680ff, 0.35 * (1.0 - t)));
                    c.ell(
                        cx + (t * 9.0 + kf).sin() * 6.0 * z,
                        cy - 28.0 * z - t * 40.0 * z,
                        (4.0 + t * 8.0) * z,
                        (3.0 + t * 6.0) * z,
                    );
                }
            }
        }
    }

    fn corpse(&self, c: &mut Canvas, cp: &Corpse, sx: f32, sy: f32, z: f32) {
        if cp.name == crate::game::treasure::CHEST {
            self.chest(c, cp, sx, sy, z);
            return;
        }
        if let Some(id) = self
            .sprites
            .road
            .filter(|_| cp.name == crate::game::cargo::WRECK)
        {
            c.outline(0, 0.0);
            self.wagon(c, id, bake::road::WAGON_WRECK, sx, sy, z, 0);
            return;
        }
        if let Some(row) = (MONS.iter())
            .find(|m| m.name == cp.name)
            .and_then(|m| bake::wilds::row_of(m.id))
        {
            self.wild_corpse(c, row, cp.dir8 % 2 == 0, sx, sy, z);
            return;
        }
        if let Some(l) = &cp.look {
            if let Some(info) = self.sprites.ids.get(&l.key()) {
                let (frame, flip) =
                    bake::frame_index(l, Anim::Die, (cp.age / 0.6).min(1.0), cp.dir8);
                let frame = ready_frame(info, l, frame);
                if let Some((cx, cy, w, h, ax, ay)) = info.cell(frame) {
                    c.sprite_src(info.id, cx, cy, w, h, ax, ay, sx, sy, z, flip as u32);
                }
                if cp.player || !cp.items.is_empty() || cp.gold > 0 {
                    c.outline(0, 0.0);
                    c.fill(0xffd84060);
                    c.ell(sx, sy + 2.0 * z, 3.0 * z, 1.5 * z);
                }
                return;
            }
        }
        let s = z * cp.size.clamp(0.5, 1.8);
        c.fill(0x00000050);
        c.ell(sx, sy, 16.0 * s, 6.0 * s);
        c.fill(shade(cp.color, 0.6));
        c.ell(sx, sy - 3.0 * s, 13.0 * s, 5.0 * s);
        c.fill(0xe0d8c0ff);
        c.ell(sx + 9.0 * s, sy - 5.0 * s, 3.5 * s, 3.0 * s);
        c.stroke(0xe0d8c0ff, 1.5 * s);
        c.line(sx - 8.0 * s, sy - 2.0 * s, sx - 2.0 * s, sy - 6.0 * s);
        if cp.player || !cp.items.is_empty() || cp.gold > 0 {
            c.fill(0xffd84080);
            c.ell(sx, sy - 3.0 * s, 3.0 * s, 1.5 * s);
        }
    }

    /// A treasure chest dug up: iron-bound oak in its pit, the lid thrown
    /// back on a glint of gold while anything is left in it.
    fn chest(&self, c: &mut Canvas, cp: &Corpse, sx: f32, sy: f32, z: f32) {
        let ink = self.pix.max(z);
        // the pit and the thrown earth
        c.outline(0, 0.0);
        c.fill(0x2a1e14c0);
        c.ell(sx, sy, 20.0 * z, 9.0 * z);
        c.fill(0x5a4430ff);
        for (dx, dy) in [(-16.0, -2.0), (15.0, 1.0), (4.0, 7.0)] {
            c.ell(sx + dx * z, sy + dy * z, 6.0 * z, 3.0 * z);
        }
        let (w, d, h) = (9.0 * z, 4.5 * z, 7.0 * z);
        let wood = 0x6a4628ff;
        c.outline(INK, ink);
        // front and side faces
        c.fill(shade(wood, 0.75));
        c.poly(&[
            (sx - w, sy - 2.0 * z),
            (sx, sy + d - 2.0 * z),
            (sx, sy + d - 2.0 * z - h),
            (sx - w, sy - 2.0 * z - h),
        ]);
        c.fill(shade(wood, 1.0));
        c.poly(&[
            (sx, sy + d - 2.0 * z),
            (sx + w, sy - 2.0 * z),
            (sx + w, sy - 2.0 * z - h),
            (sx, sy + d - 2.0 * z - h),
        ]);
        // the open top, gold within if anything is left
        let full = !cp.items.is_empty() || cp.gold > 0;
        let top = [
            (sx - w, sy - 2.0 * z - h),
            (sx, sy - 2.0 * z - h - d),
            (sx + w, sy - 2.0 * z - h),
            (sx, sy + d - 2.0 * z - h),
        ];
        c.fill(if full { 0xd8b040ff } else { 0x1a120cff });
        c.poly(&top);
        // the lid thrown back
        c.fill(shade(wood, 0.6));
        c.poly(&[
            top[0],
            top[1],
            (top[1].0, top[1].1 - h),
            (top[0].0, top[0].1 - h),
        ]);
        c.outline(0, 0.0);
        // iron bands
        c.stroke(0x2a2a30ff, 1.6 * z);
        for f in [0.25f32, 0.75] {
            let (ax, ay) = (sx - w + w * f, sy - 2.0 * z + d * f);
            c.line(ax, ay, ax, ay - h);
            let (bx, by) = (sx + w * f, sy + d - 2.0 * z - d * f);
            c.line(bx, by, bx, by - h);
        }
        if full {
            c.fill(0xfff0a0c0);
            c.ell(sx + 2.0 * z, sy - 2.0 * z - h - 1.0 * z, 2.0 * z, 1.0 * z);
        }
    }

    /// The player's boat about them: its hull and floor under the figure
    /// (`front` false), or its near gunwale over their legs (`front` true).
    fn boat(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32, t: f32, front: bool) {
        // the way it points, from the facing, in screen terms
        let oct = (e.dir8 as i32 + 6) % 8;
        let a = oct as f32 * std::f32::consts::FRAC_PI_4;
        let (dx, dy) = (a.cos(), a.sin());
        // along and across the keel, on the ground (so foreshortened)
        let (ux, uy) = ((dx - dy) * 0.7071, (dx + dy) * 0.3536);
        let (vx, vy) = ((-dy - dx) * 0.7071, (-dy + dx) * 0.3536);
        let bob = (t * 2.1 + e.x * 0.7).sin() * 1.2 * z;
        let (cx, cy) = (sx, sy + bob);
        let len = 26.0 * z;
        let wid = 11.0 * z;
        // the outline, bow to stern down one side and back up the other
        let k = 10;
        let side = |s: f32| -> Vec<(f32, f32)> {
            (0..=k)
                .map(|j| {
                    let f = j as f32 / k as f32 * 2.0 - 1.0;
                    let w = wid
                        * (1.0 - f * f).max(0.0).sqrt()
                        * if f > 0.0 { 1.0 - 0.3 * f } else { 1.0 };
                    (
                        cx + ux * len * f + vx * w * s,
                        cy + uy * len * f + vy * w * s,
                    )
                })
                .collect()
        };
        let (l, r) = (side(1.0), side(-1.0));
        let ink = self.pix.max(z);
        let wood = 0x6a4628ff;
        let rise = 6.0 * z;
        if !front {
            // wake rings on the water, the hull's sides, then its floor
            c.outline(0, 0.0);
            c.fill(0xd8e8ff30);
            c.ell(cx, cy + 2.0 * z, len * 1.1, wid * 0.9);
            let mut hull: Vec<(f32, f32)> = l.clone();
            hull.extend(r.iter().rev());
            c.outline(INK, ink);
            c.fill(shade(wood, 0.7));
            c.poly(&hull);
            let top: Vec<(f32, f32)> = hull.iter().map(|&(x, y)| (x, y - rise)).collect();
            c.fill(shade(wood, 1.05));
            c.poly(&top);
            let floor: Vec<(f32, f32)> = top
                .iter()
                .map(|&(x, y)| {
                    (
                        cx + (x - cx) * 0.78,
                        cy - rise + (y - cy + rise) * 0.78 + 1.5 * z,
                    )
                })
                .collect();
            c.outline(0, 0.0);
            c.fill(shade(wood, 0.45));
            c.poly(&floor);
        } else {
            // the near gunwale: whichever side lies lower on the screen
            let near = if l.iter().map(|p| p.1).sum::<f32>() > r.iter().map(|p| p.1).sum::<f32>() {
                &l
            } else {
                &r
            };
            let mut strip: Vec<(f32, f32)> = near.iter().map(|&(x, y)| (x, y - rise)).collect();
            strip.extend(near.iter().rev().map(|&(x, y)| (x, y - rise * 0.25)));
            c.outline(INK, ink);
            c.fill(shade(wood, 0.85));
            c.poly(&strip);
            c.outline(0, 0.0);
        }
    }

    fn entity(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32, t: f32) {
        let afloat = e.k == EK::Player && self.pl.sailing;
        if afloat {
            self.boat(c, e, sx, sy, z, t, false);
            let drawn = self.draw_sprite(c, e, sx, sy - 4.0 * z, z);
            self.boat(c, e, sx, sy, z, t, true);
            if drawn {
                return;
            }
        }
        if e.k != EK::Player && self.abed(e.id) && self.asleep(c, e, sx, sy, z, t) {
            return;
        }
        if !afloat {
            self.sack_on(c, e, sx, sy, z, false);
        }
        if !afloat && self.draw_sprite(c, e, sx, sy, z) {
            self.sack_on(c, e, sx, sy, z, true);
            if e.k == EK::Player {
                self.stone_aloft(c, sx, sy, z);
            }
            self.by_nobody(c, e, sx, sy, z);
            // (a kite is above the roofs, and is drawn after them)
            if let Some(p) = self
                .plaything(e.id)
                .filter(|p| p.0 != crate::game::streets::Play::Kite)
            {
                self.play_with(c, e, p, sx, sy, z, t);
            }
            if crate::game::witches::names_a_hut(e) {
                // (a small one has a small smoke)
                let of = if e.size > 0 {
                    e.size as f32 / 100.0
                } else {
                    1.0
                };
                let down = 58.0 * self.hut_down(e.id) * of;
                self.hut_smoke(c, sx, sy + down * z, z * of, e.id);
            }
            return;
        }
        // (its picture is not made yet: a dog or a house that is somebody in a
        // quest is not a man in the meantime)
        if e.guise.is_some() && matches!(e.k, EK::Npc(_)) {
            return;
        }
        let moving = !e.path.is_empty();
        let wk = if moving { e.anim.walk.sin() } else { 0.0 };
        let flash = e.anim.hurt > 0.5;
        match e.k {
            EK::Player => {
                let pl = &self.pl;
                let body = pl
                    .armor
                    .as_ref()
                    .map(|a| a.def().color)
                    .unwrap_or(0x8a6a4aff);
                let robe = pl
                    .armor
                    .as_ref()
                    .map(|a| matches!(a.def().id, "robe" | "starcloak"))
                    .unwrap_or(false);
                let weapon = match pl.weapon.as_ref().map(|w| w.def().id) {
                    None => 0,
                    Some("hatchet") => 2,
                    Some("mace") | Some("warhammer") | Some("pickaxe") => 3,
                    Some(_) => 1,
                };
                let h = Hum {
                    body,
                    robe,
                    legs: if robe { body } else { 0x3a3040ff },
                    hair: Some(pl.hair),
                    long_hair: pl.female,
                    weapon: if pl.war || matches!(pl.action, Action::Gather { .. }) {
                        weapon
                    } else {
                        0
                    },
                    shield: pl.shield.as_ref().map(|s| s.def().color),
                    helm: if pl
                        .armor
                        .as_ref()
                        .map(|a| a.def().id == "platemail")
                        .unwrap_or(false)
                    {
                        Some(0xc8ced6ff)
                    } else {
                        None
                    },
                    ..HUM
                };
                if pl.ghost {
                    c.alpha(0.45);
                    let g = Hum {
                        skin: 0xe8f0ffff,
                        body: 0xe8f0ffff,
                        legs: 0xe8f0ffff,
                        robe: true,
                        hair: None,
                        weapon: 0,
                        shield: None,
                        helm: None,
                        ..HUM
                    };
                    self.humanoid(
                        c,
                        e,
                        sx,
                        sy - 4.0 * z - (t * 2.0).sin() * 2.0 * z,
                        z,
                        1.0,
                        &g,
                        wk,
                        false,
                    );
                    c.alpha(1.0);
                } else {
                    if pl.war {
                        c.stroke(0xd0302080, 1.5);
                        c.ell_s(sx, sy, 14.0 * z, 6.0 * z);
                    }
                    self.humanoid(c, e, sx, sy, z, 1.0, &h, wk, flash);
                }
                if let Action::Cast { .. } = pl.action {
                    c.fill(with_a(0x80b0ffff, 0.4 + (t * 12.0).sin() * 0.2));
                    let (hx, hy) = (sx + e.anim.face * 10.0 * z, sy - 30.0 * z);
                    c.ell(hx, hy, 5.0 * z, 5.0 * z);
                }
            }
            EK::Npc(v) => {
                let vd = &VENDORS[v];
                let hair = HAIR[(e.look as usize) % HAIR.len()];
                let h = match v {
                    V_GUARD => Hum {
                        body: 0xc8ced6ff,
                        legs: 0x7a8088ff,
                        helm: Some(0xb0b8c0ff),
                        weapon: 5,
                        shield: Some(0x3050a0ff),
                        ..HUM
                    },
                    V_MAGE => Hum {
                        body: vd.robe,
                        legs: vd.robe,
                        robe: true,
                        hat: Some(vd.robe),
                        hair: Some(0xd0d0d0ff),
                        weapon: 4,
                        ..HUM
                    },
                    V_HEALER => Hum {
                        body: vd.robe,
                        legs: vd.robe,
                        robe: true,
                        hair: Some(hair),
                        long_hair: e.look % 2 == 0,
                        ..HUM
                    },
                    V_BANKER => Hum {
                        body: vd.robe,
                        legs: 0x2a2030ff,
                        hair: Some(hair),
                        ..HUM
                    },
                    V_LIBRARIAN => Hum {
                        body: vd.robe,
                        legs: vd.robe,
                        robe: true,
                        hair: Some(0xb0aca4ff),
                        ..HUM
                    },
                    V_LORD => Hum {
                        body: vd.robe,
                        legs: vd.robe,
                        robe: true,
                        hair: Some(hair),
                        ..HUM
                    },
                    V_SMITH => Hum {
                        body: vd.robe,
                        legs: 0x3a3028ff,
                        hair: Some(hair),
                        weapon: 3,
                        skin: 0xd8a070ff,
                        ..HUM
                    },
                    _ => Hum {
                        body: vd.robe,
                        legs: 0x4a3a2aff,
                        hair: Some(hair),
                        long_hair: e.look % 3 == 0,
                        ..HUM
                    },
                };
                self.humanoid(c, e, sx, sy, z, 1.0, &h, wk, false);
            }
            EK::Mon(m) => {
                let d = &MONS[m];
                let s = d.size;
                let col = if flash {
                    mix(d.color, 0xc02010ff, 0.5)
                } else {
                    d.color
                };
                match d.id {
                    "rabbit" | "rat" | "wolf" | "horse" => {
                        self.quad(c, e, sx, sy, z * s, col, d.id, wk, t)
                    }
                    // until their figures are baked
                    "tiger" | "dog" | "cow" | "pig" | "sheep" | "jackal" | "capybara" | "camel" => {
                        self.quad(c, e, sx, sy, z * s, col, "wolf", wk, t)
                    }
                    "cat" | "pigeon" | "monkey" | "hen" | "parrot" => {
                        self.quad(c, e, sx, sy, z * s, col, "rabbit", wk, t)
                    }
                    "crab" => self.slime(c, e, sx, sy, z * s, col, t),
                    "mongbat" | "starbat" => self.mongbat(c, e, sx, sy, z * s, col, t),
                    "stalker" | "panda" | "elephant" | "henhut" | "broomwitch" => {
                        self.quad(c, e, sx, sy, z * s, col, "wolf", wk, t)
                    }
                    "slime" | "spider" | "scorpion" | "dunequeen" | "seaserpent" => {
                        self.slime(c, e, sx, sy, z * s, col, t)
                    }
                    "dragon" | "seamwyrm" => self.dragon(c, e, sx, sy, z * s, col, wk, t),
                    "skeleton" => self.humanoid(
                        c,
                        e,
                        sx,
                        sy,
                        z,
                        s,
                        &Hum {
                            skin: col,
                            body: col,
                            legs: col,
                            skull: true,
                            weapon: 1,
                            shield: Some(0x6a5a40ff),
                            eyes: Some(0x000000ff),
                            ..HUM
                        },
                        wk,
                        flash,
                    ),
                    "zombie" => self.humanoid(
                        c,
                        e,
                        sx,
                        sy,
                        z,
                        s,
                        &Hum {
                            skin: col,
                            body: 0x5a4a3aff,
                            legs: 0x3a3a30ff,
                            hair: Some(0x2a2a20ff),
                            eyes: Some(0xd0ff60ff),
                            ..HUM
                        },
                        wk,
                        flash,
                    ),
                    "orc" => self.humanoid(
                        c,
                        e,
                        sx,
                        sy,
                        z,
                        s,
                        &Hum {
                            skin: col,
                            body: 0x6a4a2aff,
                            legs: 0x3a2a1aff,
                            weapon: 2,
                            eyes: Some(0xff3020ff),
                            ..HUM
                        },
                        wk,
                        flash,
                    ),
                    "orclord" => self.humanoid(
                        c,
                        e,
                        sx,
                        sy,
                        z,
                        s,
                        &Hum {
                            skin: col,
                            body: 0x8a8f96ff,
                            legs: 0x3a2a1aff,
                            weapon: 2,
                            helm: Some(0x6a6058ff),
                            shield: Some(0x5a3a20ff),
                            eyes: Some(0xff3020ff),
                            ..HUM
                        },
                        wk,
                        flash,
                    ),
                    "troll" => self.humanoid(
                        c,
                        e,
                        sx,
                        sy,
                        z,
                        s,
                        &Hum {
                            skin: col,
                            body: 0x5a4a30ff,
                            legs: col,
                            weapon: 6,
                            eyes: Some(0xffe040ff),
                            ..HUM
                        },
                        wk,
                        flash,
                    ),
                    "ettin" => self.humanoid(
                        c,
                        e,
                        sx,
                        sy,
                        z,
                        s,
                        &Hum {
                            skin: col,
                            body: 0x6a5038ff,
                            legs: col,
                            weapon: 6,
                            heads: 2,
                            eyes: Some(0x000000ff),
                            ..HUM
                        },
                        wk,
                        flash,
                    ),
                    "lich" => {
                        c.fill(with_a(0x80ff80ff, 0.12 + (t * 3.0).sin() * 0.05));
                        c.ell(sx, sy - 24.0 * z * s, 22.0 * z * s, 30.0 * z * s);
                        self.humanoid(
                            c,
                            e,
                            sx,
                            sy - 3.0 * z,
                            z,
                            s,
                            &Hum {
                                skin: 0xe8e2cfff,
                                body: col,
                                legs: col,
                                robe: true,
                                skull: true,
                                weapon: 4,
                                eyes: Some(0x60ff60ff),
                                hat: Some(0x3a2a5aff),
                                ..HUM
                            },
                            wk,
                            flash,
                        )
                    }
                    _ => self.humanoid(c, e, sx, sy, z, s, &Hum { body: col, ..HUM }, wk, flash),
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn humanoid(
        &self,
        c: &mut Canvas,
        e: &Ent,
        sx: f32,
        sy: f32,
        z: f32,
        scale: f32,
        h: &Hum,
        wk: f32,
        flash: bool,
    ) {
        let t = self.clock;
        let ink = self.pix.max(z);
        let moving = !e.path.is_empty();
        let recoil = e.anim.hurt * e.anim.hurt * 3.0;
        let sx = sx - e.anim.face * recoil * z;
        let breathe = if moving {
            0.0
        } else {
            (t * 2.2 + e.id as f32 * 0.7).sin() * 0.7
        };
        let bob = if moving {
            -(e.anim.walk.sin()).abs() * 1.8
        } else {
            0.0
        };
        let up = bob + breathe * 0.5;
        let p = P {
            x: sx,
            y: sy,
            s: z * scale * 1.12,
            f: e.anim.face,
        };
        let s = p.s;
        let tint = |col: u32| {
            if flash {
                mix(col, 0xc02010ff, 0.5)
            } else {
                col
            }
        };
        let casting = e.k == EK::Player && matches!(self.pl.action, Action::Cast { .. });

        // ---- arm & weapon kinematics (model units, facing right)
        let shoulder = (6.5, -27.0 + up);
        let rest = (8.5 - wk * 3.0, -17.0 + up);
        let windup = (1.5, -39.0 + up);
        let strike = (15.0, -12.0 + up);
        let lerp =
            |a: (f32, f32), b: (f32, f32), k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        let hand_at = |ph: f32| {
            if ph < 0.3 {
                lerp(rest, windup, ph / 0.3)
            } else if ph < 0.62 {
                lerp(windup, strike, (ph - 0.3) / 0.32)
            } else {
                lerp(strike, rest, (ph - 0.62) / 0.38)
            }
        };
        let blade_len = match h.weapon {
            4 => 22.0,
            5 => 28.0,
            _ => 15.0,
        };
        let tip_of = |hand: (f32, f32)| {
            let (dx, dy) = (
                (hand.0 - shoulder.0) * 0.6 + 0.8,
                (hand.1 - shoulder.1) * 0.6 - 0.6,
            );
            let l = (dx * dx + dy * dy).sqrt().max(0.01);
            (hand.0 + dx / l * blade_len, hand.1 + dy / l * blade_len)
        };
        let attacking = e.anim.atk > 0.0 && !casting;
        let phase = 1.0 - e.anim.atk;
        let hand = if casting {
            (7.0, -41.0 + up)
        } else if attacking {
            hand_at(phase)
        } else {
            rest
        };
        let back_hand = if casting {
            (-7.0, -41.0 + up)
        } else {
            (-8.0 + wk * 3.0, -16.0 + up)
        };

        let draw_weapon_arm = |c: &mut Canvas| {
            let (a, b) = (p.at(shoulder.0, shoulder.1), p.at(hand.0, hand.1));
            c.ink_line(a, b, tint(h.skin), 2.7 * s);
            if h.weapon > 0 && !casting {
                let tip = tip_of(hand);
                let wcol = match h.weapon {
                    4 | 6 => 0x5a3e22ff,
                    5 => 0x7a7e84ff,
                    _ => 0xc8ccd0ff,
                };
                let (a, b) = (p.at(hand.0, hand.1), p.at(tip.0, tip.1));
                c.ink_line(a, b, wcol, if h.weapon == 6 { 4.0 * s } else { 2.0 * s });
                match h.weapon {
                    2 | 5 => {
                        c.fill(0x9aa0a8ff);
                        c.ell(b.0, b.1, 4.0 * s, 3.0 * s);
                    }
                    3 => {
                        c.fill(0x4a5058ff);
                        c.rect(b.0 - 3.5 * s, b.1 - 3.0 * s, 7.0 * s, 6.0 * s);
                    }
                    4 => {
                        c.fill(0x60a0e0ff);
                        c.ell(b.0, b.1, 2.8 * s, 2.8 * s);
                    }
                    6 => {
                        c.fill(0x4a3018ff);
                        c.ell(b.0, b.1, 4.0 * s, 4.0 * s);
                    }
                    _ => {}
                }
            }
            if casting {
                for hp in [hand, back_hand] {
                    let (x, y) = p.at(hp.0, hp.1);
                    c.fill(with_a(0x80b0ffff, 0.5 + (t * 14.0).sin() * 0.25));
                    c.ell(x, y, 4.0 * s, 4.0 * s);
                }
            }
        };

        // shadow (no ink)
        c.outline(0, 0.0);
        c.fill(0x00000030);
        c.ell(sx, sy, 9.0 * s, 3.5 * s);
        // slash trail
        if attacking && h.weapon > 0 && phase > 0.3 && phase < 0.8 {
            let mut pts = vec![];
            let end = phase.min(0.62);
            for k in 0..7 {
                let ph = 0.3 + (end - 0.3) * k as f32 / 6.0;
                let tp = tip_of(hand_at(ph));
                pts.push(p.at(tp.0, tp.1));
            }
            c.stroke(
                with_a(0xe8e0d0ff, 0.45 * (1.0 - (phase - 0.3) / 0.5)),
                3.0 * s,
            );
            c.poly_s(&pts);
        }
        c.outline(INK, ink);

        if e.anim.back {
            draw_weapon_arm(c);
        }
        // legs / robe
        if h.robe {
            c.fill(tint(shade(h.body, 0.8)));
            c.poly(&[
                p.at(-7.0, -27.0 + up),
                p.at(7.0, -27.0 + up),
                p.at(9.5 + wk, -1.0),
                p.at(-9.5 + wk, -1.0),
            ]);
        } else {
            let (a, b) = (p.at(-3.0, -14.0 + up), p.at(-3.0 + wk * 4.5, -0.5));
            c.ink_line(a, b, tint(h.legs), 3.4 * s);
            let (a, b) = (p.at(3.0, -14.0 + up), p.at(3.0 - wk * 4.5, -0.5));
            c.ink_line(a, b, tint(h.legs), 3.4 * s);
        }
        // torso, lit from the upper left
        let torso = [
            p.at(-7.0, -13.0 + up),
            p.at(7.0, -13.0 + up),
            p.at(6.5, -29.0 + up),
            p.at(-6.5, -29.0 + up),
        ];
        c.fill(tint(h.body));
        c.poly(&torso);
        c.outline(0, 0.0);
        c.fill(0x00000048);
        c.poly(&[
            (sx + 1.0 * s, sy + (-13.0 + up) * s),
            (sx + 7.0 * s, sy + (-13.0 + up) * s),
            (sx + 6.5 * s, sy + (-29.0 + up) * s),
            (sx + 1.5 * s, sy + (-29.0 + up) * s),
        ]);
        if h.skull {
            c.stroke(0x00000080, 1.0 * s);
            for k in 0..3 {
                let yy = -25.0 + up + k as f32 * 4.0;
                let (a, b) = (p.at(-5.0, yy), p.at(5.0, yy));
                c.line(a.0, a.1, b.0, b.1);
            }
        }
        c.fill(shade(h.body, 0.5));
        let (a, b) = (p.at(-7.0, -15.0 + up), p.at(7.0, -15.0 + up));
        c.poly(&[a, b, (b.0, b.1 + 2.0 * s), (a.0, a.1 + 2.0 * s)]);
        c.outline(INK, ink);
        // shield arm
        let sh = p.at(-6.5, -27.0 + up);
        c.ink_line(sh, p.at(back_hand.0, back_hand.1), tint(h.skin), 2.7 * s);
        if let Some(scol) = h.shield {
            if !casting {
                c.fill(scol);
                let (x, y) = p.at(-9.0, -19.0 + up);
                c.ell(x, y, 4.5 * s, 7.0 * s);
                c.fill(shade(scol, 1.4));
                c.ell(x, y, 1.5 * s, 2.0 * s);
            }
        }
        if !e.anim.back {
            draw_weapon_arm(c);
        }
        // heads
        let offs: &[f32] = if h.heads == 2 { &[-4.5, 4.5] } else { &[0.0] };
        for &ox in offs {
            let (hx, hy) = p.at(ox, -34.0 + up);
            if h.long_hair {
                if let Some(hc) = h.hair {
                    c.fill(hc);
                    c.poly(&[
                        p.at(ox - 5.5, -36.0 + up),
                        p.at(ox + 5.5, -36.0 + up),
                        p.at(ox + 5.0, -26.0 + up),
                        p.at(ox - 6.0, -25.0 + up),
                    ]);
                }
            }
            c.fill(tint(h.skin));
            c.ell(hx, hy, 5.2 * s, 5.4 * s);
            c.outline(0, 0.0);
            c.fill(0x00000040);
            c.ell(hx + 2.0 * s, hy + 1.0 * s, 3.0 * s, 4.0 * s);
            if !e.anim.back {
                if let Some(ec) = h.eyes {
                    c.fill(ec);
                    let (ex, ey) = p.at(ox + 2.5, -34.5 + up);
                    c.ell(ex, ey, 1.1 * s, 1.1 * s);
                    let (ex, ey) = p.at(ox - 0.5, -34.5 + up);
                    c.ell(ex, ey, 1.1 * s, 1.1 * s);
                }
            }
            c.outline(INK, ink);
            if let Some(hc) = h.hair {
                c.fill(hc);
                if e.anim.back {
                    c.ell(hx, hy - 0.5 * s, 5.5 * s, 5.2 * s);
                } else {
                    let (x, y) = p.at(ox - 0.5, -37.5 + up);
                    c.ell(x, y, 5.6 * s, 3.2 * s);
                }
            }
            if let Some(hc) = h.helm {
                c.fill(hc);
                let (x, y) = p.at(ox, -36.5 + up);
                c.ell(x, y, 6.0 * s, 4.5 * s);
                if !e.anim.back {
                    c.stroke(shade(hc, 0.5), 1.2 * s);
                    let (a, b) = (p.at(ox + 2.5, -37.0 + up), p.at(ox + 2.5, -32.0 + up));
                    c.line(a.0, a.1, b.0, b.1);
                }
            }
            if let Some(hc) = h.hat {
                c.fill(hc);
                c.poly(&[
                    p.at(ox - 8.0, -37.0 + up),
                    p.at(ox + 8.0, -37.0 + up),
                    p.at(ox - 2.0, -52.0 + up),
                ]);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn quad(
        &self,
        c: &mut Canvas,
        e: &Ent,
        sx: f32,
        sy: f32,
        s: f32,
        col: u32,
        kind: &str,
        wk: f32,
        _t: f32,
    ) {
        let p = P {
            x: sx,
            y: sy,
            s,
            f: e.anim.face,
        };
        c.fill(0x00000050);
        c.ell(sx, sy, 13.0 * s, 5.0 * s);
        let leg = shade(col, 0.7);
        c.stroke(INK, 3.6 * s);
        for (lx, ph) in [(-7.0, 1.0), (-4.0, -1.0), (5.0, -1.0), (8.0, 1.0)] {
            let (a, b) = (p.at(lx, -6.0), p.at(lx + wk * ph * 3.0, 0.0));
            c.line(a.0, a.1, b.0, b.1);
        }
        c.stroke(leg, 2.2 * s);
        for (lx, ph) in [(-7.0, 1.0), (-4.0, -1.0), (5.0, -1.0), (8.0, 1.0)] {
            let (a, b) = (p.at(lx, -6.0), p.at(lx + wk * ph * 3.0, 0.0));
            c.line(a.0, a.1, b.0, b.1);
        }
        let bob = if kind == "rabbit" {
            wk.abs() * -3.0
        } else {
            0.0
        };
        // tail
        c.stroke(col, if kind == "rat" { 1.4 * s } else { 2.6 * s });
        let (a, b) = (
            p.at(-10.0, -9.0 + bob),
            p.at(
                if kind == "rat" { -20.0 } else { -16.0 },
                if kind == "wolf" { -13.0 } else { -5.0 },
            ),
        );
        if kind == "rabbit" {
            c.fill(0xf0f0f0ff);
            c.ell(a.0, a.1, 3.0 * s, 3.0 * s);
        } else {
            c.line(a.0, a.1, b.0, b.1);
        }
        c.fill(col);
        let (bx, by) = p.at(0.0, -9.0 + bob);
        c.ell(bx, by, 11.0 * s, 5.5 * s);
        c.fill(shade(col, 1.15));
        let (hx, hy) = p.at(10.0, -12.0 + bob);
        c.ell(hx, hy, 4.5 * s, 4.0 * s);
        let (nx, ny) = p.at(14.0, -11.0 + bob);
        c.ell(nx, ny, 3.0 * s, 2.0 * s);
        c.fill(0x101010ff);
        let (ex, ey) = p.at(11.5, -13.5 + bob);
        c.ell(ex, ey, 0.9 * s, 0.9 * s);
        c.fill(shade(col, 0.9));
        match kind {
            "rabbit" => {
                let (ax, ay) = p.at(8.5, -19.0 + bob);
                c.ell(ax, ay, 1.5 * s, 5.0 * s);
                let (ax, ay) = p.at(10.5, -19.5 + bob);
                c.ell(ax, ay, 1.5 * s, 5.0 * s);
            }
            "wolf" => {
                c.poly(&[
                    p.at(7.0, -15.0 + bob),
                    p.at(9.0, -20.0 + bob),
                    p.at(11.0, -15.0 + bob),
                ]);
            }
            _ => {
                let (ax, ay) = p.at(9.0, -16.0 + bob);
                c.ell(ax, ay, 2.0 * s, 2.0 * s);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn mongbat(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, s: f32, col: u32, t: f32) {
        let p = P {
            x: sx,
            y: sy,
            s,
            f: e.anim.face,
        };
        let bob = (t * 5.0 + e.id as f32).sin() * 3.0;
        let flap = (t * 16.0 + e.id as f32).sin();
        c.fill(0x00000040);
        c.ell(sx, sy, 9.0 * s, 3.5 * s);
        c.fill(shade(col, 0.8));
        c.poly(&[
            p.at(-2.0, -24.0 + bob),
            p.at(-20.0, -32.0 + bob + flap * 9.0),
            p.at(-12.0, -20.0 + bob),
            p.at(-6.0, -18.0 + bob),
        ]);
        c.poly(&[
            p.at(2.0, -24.0 + bob),
            p.at(20.0, -32.0 + bob + flap * 9.0),
            p.at(12.0, -20.0 + bob),
            p.at(6.0, -18.0 + bob),
        ]);
        c.fill(col);
        let (x, y) = p.at(0.0, -22.0 + bob);
        c.ell(x, y, 6.0 * s, 7.0 * s);
        let (x, y) = p.at(2.0, -30.0 + bob);
        c.ell(x, y, 4.5 * s, 4.0 * s);
        c.poly(&[
            p.at(-1.0, -32.0 + bob),
            p.at(0.0, -38.0 + bob),
            p.at(2.0, -33.0 + bob),
        ]);
        c.poly(&[
            p.at(3.0, -33.0 + bob),
            p.at(5.0, -38.0 + bob),
            p.at(6.0, -32.0 + bob),
        ]);
        c.fill(0xffe040ff);
        let (x, y) = p.at(4.0, -30.0 + bob);
        c.ell(x, y, 1.0 * s, 1.0 * s);
    }

    #[allow(clippy::too_many_arguments)]
    fn slime(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, s: f32, col: u32, t: f32) {
        let q = (t * 4.0 + e.id as f32).sin() * 0.12;
        c.fill(0x00000040);
        c.ell(sx, sy, 12.0 * s, 4.5 * s);
        c.fill(with_a(col, 0.9));
        c.ell(
            sx,
            sy - 6.0 * s * (1.0 - q),
            11.0 * s * (1.0 + q),
            8.0 * s * (1.0 - q),
        );
        c.fill(0xffffff90);
        c.ell(sx - 4.0 * s, sy - 10.0 * s, 3.0 * s, 2.0 * s);
        c.fill(0x102010ff);
        c.ell(sx + e.anim.face * 3.0 * s, sy - 8.0 * s, 1.2 * s, 1.6 * s);
        c.ell(sx + e.anim.face * 6.5 * s, sy - 8.0 * s, 1.2 * s, 1.6 * s);
    }

    #[allow(clippy::too_many_arguments)]
    fn dragon(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, s: f32, col: u32, wk: f32, t: f32) {
        let p = P {
            x: sx,
            y: sy,
            s,
            f: e.anim.face,
        };
        let flap = (t * 2.5).sin();
        c.fill(0x00000060);
        c.ell(sx, sy, 22.0 * s, 8.0 * s);
        // far wing
        c.fill(shade(col, 0.6));
        c.poly(&[
            p.at(-2.0, -22.0),
            p.at(-12.0, -46.0 - flap * 6.0),
            p.at(-26.0, -40.0 - flap * 4.0),
            p.at(-14.0, -20.0),
        ]);
        // tail
        c.fill(shade(col, 0.85));
        c.poly(&[
            p.at(-10.0, -16.0),
            p.at(-28.0, -6.0),
            p.at(-34.0, -10.0),
            p.at(-10.0, -10.0),
        ]);
        // legs
        c.stroke(shade(col, 0.7), 4.0 * s);
        for (lx, ph) in [(-8.0, 1.0), (-4.0, -1.0), (6.0, -1.0), (9.0, 1.0)] {
            let (a, b) = (p.at(lx, -10.0), p.at(lx + wk * ph * 2.0, 0.0));
            c.line(a.0, a.1, b.0, b.1);
        }
        // body
        c.fill(col);
        let (bx, by) = p.at(0.0, -15.0);
        c.ell(bx, by, 14.0 * s, 8.0 * s);
        c.fill(0xe0a060ff);
        let (bx, by) = p.at(2.0, -11.0);
        c.ell(bx, by, 9.0 * s, 3.5 * s);
        // neck & head
        c.fill(col);
        c.poly(&[
            p.at(6.0, -20.0),
            p.at(10.0, -12.0),
            p.at(16.0, -28.0),
            p.at(12.0, -32.0),
        ]);
        let (hx, hy) = p.at(16.0, -32.0);
        c.ell(hx, hy, 6.0 * s, 4.0 * s);
        let (hx, hy) = p.at(21.0, -31.0);
        c.ell(hx, hy, 4.0 * s, 2.5 * s);
        c.stroke(0xe8e0c8ff, 1.5 * s);
        let (a, b) = (p.at(14.0, -35.0), p.at(10.0, -41.0));
        c.line(a.0, a.1, b.0, b.1);
        let (a, b) = (p.at(17.0, -35.5), p.at(15.0, -42.0));
        c.line(a.0, a.1, b.0, b.1);
        c.fill(0xffe040ff);
        let (ex, ey) = p.at(17.5, -33.0);
        c.ell(ex, ey, 1.2 * s, 1.0 * s);
        // near wing
        c.fill(shade(col, 0.9));
        c.poly(&[
            p.at(0.0, -22.0),
            p.at(4.0, -50.0 - flap * 7.0),
            p.at(-16.0, -44.0 - flap * 5.0),
            p.at(-8.0, -20.0),
        ]);
        c.stroke(shade(col, 0.5), 1.0 * s);
        let (a, b) = (p.at(0.0, -22.0), p.at(-6.0, -46.0 - flap * 6.0));
        c.line(a.0, a.1, b.0, b.1);
    }

    fn effect(
        &self,
        c: &mut Canvas,
        f: &Fx,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let k = (f.t / f.dur).clamp(0.0, 1.0);
        let (x0, y0) = self.scr_h(
            f.x0,
            f.y0,
            self.map.surface(f.x0.round() as i32, f.y0.round() as i32),
        );
        let (x1, y1) = self.scr_h(
            f.x1,
            f.y1,
            self.map.surface(f.x1.round() as i32, f.y1.round() as i32),
        );
        let (y0, y1) = (y0 - 26.0 * ZS * z, y1 - 24.0 * ZS * z);
        let lerp = |k: f32| (x0 + (x1 - x0) * k, y0 + (y1 - y0) * k);
        // baked frame animations for the big spells
        if let Some(pid) = self.sprites.props {
            let (ax, ay) = bake::PROP_ANCHOR;
            let fr = ((k * bake::FX_FRAMES as f32) as usize).min(bake::FX_FRAMES - 1);
            let pick = match f.kind {
                FX_EXPLOSION => Some((bake::P_FX_EXPLO + fr, x1, y1 + 24.0 * ZS * z, 0xff8030ff)),
                FX_FLAMESTRIKE => Some((bake::P_FX_FLAME + fr, x1, y1 + 24.0 * ZS * z, 0xff6020ff)),
                FX_HEAL | FX_RES => {
                    Some((bake::P_FX_HEAL + fr, x0, y0 + 26.0 * ZS * z, 0xffe090ff))
                }
                FX_FIREBALL => {
                    let (x, y) = lerp(k);
                    Some((
                        bake::P_FX_BALL + ((t * 14.0) as usize % 4),
                        x,
                        y + 12.0 * z,
                        0xff8030ff,
                    ))
                }
                _ => None,
            };
            if let Some((frame, x, y, glow)) = pick {
                // and they light the night about them: the fireball as it
                // flies, a blast or a strike of flame in a burst that
                // swells and dies, a healing a soft gold
                let burst = (k * 4.0).min(1.0) * (1.0 - k).powf(0.6);
                let lit = match f.kind {
                    FX_FIREBALL => Some((70.0, 0xff8030ff)),
                    FX_EXPLOSION => Some((80.0 + 120.0 * burst, 0xff8a30ff)),
                    FX_FLAMESTRIKE => Some((70.0 + 100.0 * burst, 0xff6a20ff)),
                    FX_HEAL | FX_RES => Some((90.0 * (1.0 - k * 0.6), 0xffe090ff)),
                    _ => None,
                };
                if let Some((r, col)) = lit {
                    lights.push((x, y - 20.0 * z, r, col));
                }
                c.outline(0, 0.0);
                c.alpha(0.45 * (1.0 - k * 0.7));
                c.glow(x, y - 20.0 * z, 34.0 * z, glow);
                c.alpha(if k > 0.85 { (1.0 - k) / 0.15 } else { 1.0 });
                c.sprite(pid, frame, bake::PROP_FW, bake::PROP_FH, ax, ay, x, y, z, 0);
                c.alpha(1.0);
                if f.kind == FX_RES {
                    c.fill(with_a(0xfff0b0ff, 0.3 * (1.0 - k)));
                    c.rect(x0 - 14.0 * z, y0 - 200.0 * z, 28.0 * z, 230.0 * z);
                }
                return;
            }
        }
        match f.kind {
            FX_SHAFT => {
                // a shaft with its fletching, loosed in an arc that rises and
                // drops onto its mark, the head leading
                let apex = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt() * 0.12;
                let lerp = |k: f32| {
                    let (x, y) = lerp(k);
                    (x, y - apex * 4.0 * k * (1.0 - k))
                };
                let (a, b) = (lerp((k - 0.12).max(0.0)), lerp(k));
                c.stroke(0x5a3c22ff, 2.0 * z);
                c.line(a.0, a.1, b.0, b.1);
                c.stroke(0xe8e0d0ff, 2.6 * z);
                let f = lerp((k - 0.1).max(0.0));
                c.line(a.0, a.1, f.0 * 0.4 + a.0 * 0.6, f.1 * 0.4 + a.1 * 0.6);
                c.fill(0xb8bcc4ff);
                c.ell(b.0, b.1, 1.6 * z, 1.6 * z);
            }
            FX_STONE => {
                // thrown by hand, high, and turning over
                let (x, y) = lerp(k);
                let y = y - 26.0 * z * 4.0 * k * (1.0 - k);
                c.outline(INK, z);
                c.fill(0x8c8880ff);
                c.ell(x, y, 3.4 * z, (2.4 + 0.7 * (k * 30.0).sin()) * z);
                c.outline(0, 0.0);
                c.fill(0xc0bcb0ff);
                c.ell(x - z, y - z, 1.2 * z, z);
            }
            FX_ARROW => {
                let (a, b) = (lerp((k - 0.15).max(0.0)), lerp(k));
                c.stroke(0xff4040ff, 3.0 * z);
                c.line(a.0, a.1, b.0, b.1);
                c.fill(0xffc0c0ff);
                c.ell(b.0, b.1, 2.5 * z, 2.5 * z);
            }
            FX_FIREBALL | FX_BREATH => {
                let n = if f.kind == FX_BREATH { 6 } else { 3 };
                for i in 0..n {
                    let kk = (k - i as f32 * 0.07).max(0.0);
                    let (x, y) = lerp(kk);
                    let j = if f.kind == FX_BREATH {
                        ((i as f32 * 2.3 + t * 9.0).sin()) * 8.0 * z
                    } else {
                        0.0
                    };
                    let r = (8.0 - i as f32 * 1.5).max(2.0) * z;
                    if i == 0 {
                        c.alpha(0.8);
                        c.glow(x + j, y + j * 0.5, r * 3.5, 0xff8030ff);
                        c.alpha(1.0);
                        // it lights the night as it flies
                        lights.push((x, y, 70.0, 0xff8030ff));
                    }
                    c.fill(0xff7020d0);
                    c.ell(x + j, y + j * 0.5, r, r);
                    c.fill(0xffe070ff);
                    c.ell(x + j, y + j * 0.5, r * 0.5, r * 0.5);
                }
            }
            FX_EBOLT => {
                let (x, y) = lerp(k);
                let (a, _) = (lerp((k - 0.2).max(0.0)), 0);
                c.alpha(0.8);
                c.glow(x, y, 22.0 * z, 0x6080ffff);
                c.alpha(1.0);
                lights.push((x, y, 55.0, 0x8098ffff));
                c.stroke(0x6080ffa0, 6.0 * z);
                c.line(a.0, a.1, x, y);
                c.fill(0xa0c0ffff);
                c.ell(x, y, 7.0 * z, 7.0 * z);
                c.fill(0xffffffff);
                c.ell(x, y, 3.5 * z, 3.5 * z);
            }
            FX_LIGHTNING => {
                let mut pts = vec![];
                let top = y1 - 260.0 * z;
                for i in 0..=8 {
                    let yy = top + (y1 - top) * i as f32 / 8.0;
                    let j = if i == 0 || i == 8 {
                        0.0
                    } else {
                        ((i as f32 * 12.9898 + f.x1 * 7.0 + (t * 30.0).floor()).sin() * 43758.5)
                            .fract()
                            - 0.5
                    };
                    pts.push((x1 + j * 30.0 * z, yy));
                }
                // forks off the main stroke, thinner and shorter
                let rnd = |i: f32, s: f32| {
                    ((i * 12.9898 + s * 78.233 + f.x1 * 7.0 + (t * 30.0).floor()).sin() * 43758.5)
                        .fract()
                };
                let mut forks: Vec<Vec<(f32, f32)>> = vec![];
                for b in 0..2 {
                    let at = 2 + (rnd(b as f32, 3.0) * 4.0) as usize;
                    let side = if b == 0 { -1.0 } else { 1.0 };
                    let mut q = pts[at];
                    let mut fk = vec![q];
                    for j in 0..3 {
                        q = (
                            q.0 + side * (8.0 + rnd(j as f32, 5.0 + b as f32) * 14.0) * z,
                            q.1 + (12.0 + rnd(j as f32, 7.0 + b as f32) * 14.0) * z,
                        );
                        fk.push(q);
                    }
                    forks.push(fk);
                }
                // the air lit round it
                let fl = 1.0 - k;
                c.alpha(0.5 * fl);
                for p in pts.iter().step_by(2) {
                    c.glow(p.0, p.1, 26.0 * z, 0x8ab0ffff);
                }
                c.alpha(0.9 * fl);
                c.glow(x1, y1, 60.0 * z, 0xc0d4ffff);
                c.alpha(1.0);
                // the flash lights everything round the strike
                if fl > 0.3 {
                    lights.push((x1, y1, 160.0 * fl, 0xc0d4ffff));
                }
                c.stroke(0x8ab0ffc0, 6.0 * z);
                c.poly_s(&pts);
                c.stroke(0x8ab0ff90, 3.0 * z);
                for fk in &forks {
                    c.poly_s(fk);
                }
                c.stroke(0xffffffff, 2.0 * z);
                c.poly_s(&pts);
                c.stroke(0xe8f0ffd0, 1.0 * z);
                for fk in &forks {
                    c.poly_s(fk);
                }
                c.haze(
                    x1,
                    y1 + 4.0 * z,
                    30.0 * z,
                    13.0 * z,
                    with_a(0xffffffff, 0.55 * fl),
                );
            }
            FX_EXPLOSION => {
                let r = (10.0 + k * 34.0) * z;
                c.fill(with_a(0xff8030ff, 0.85 * (1.0 - k)));
                c.ell(x1, y1, r, r * 0.8);
                c.fill(with_a(0xffe080ff, 0.9 * (1.0 - k)));
                c.ell(x1, y1, r * 0.5, r * 0.4);
            }
            FX_FLAMESTRIKE => {
                for i in 0..6 {
                    let fi = i as f32;
                    let yy = y1 + 20.0 * z - fi * 12.0 * z * (0.4 + k);
                    let w = (12.0 - fi) * z * (1.0 - k * 0.5);
                    c.fill(if i % 2 == 0 {
                        with_a(0xff6020ff, 0.8 * (1.0 - k))
                    } else {
                        with_a(0xffd060ff, 0.8 * (1.0 - k))
                    });
                    c.ell(x1 + (fi * 1.7 + t * 10.0).sin() * 3.0 * z, yy, w, w * 0.9);
                }
            }
            FX_HARM => {
                c.fill(with_a(0xa040e0ff, 0.6 * (1.0 - k)));
                c.ell(x1, y1, (8.0 + k * 18.0) * z, (6.0 + k * 12.0) * z);
            }
            FX_HEAL | FX_RES | FX_SPARK => {
                let col = if f.kind == FX_RES {
                    0xffe080ff
                } else {
                    0x80ffb0ff
                };
                for i in 0..8 {
                    let a = i as f32 * 0.785 + k * 3.0;
                    let r = 12.0 * z;
                    let yy = y0 + 20.0 * z - k * 40.0 * z + (i as f32 * 1.3).sin() * 6.0 * z;
                    c.fill(with_a(col, 1.0 - k));
                    c.ell(x0 + a.cos() * r, yy, 2.2 * z, 2.2 * z);
                }
                if f.kind == FX_RES {
                    c.fill(with_a(0xfff0b0ff, 0.35 * (1.0 - k)));
                    c.rect(x0 - 14.0 * z, y0 - 200.0 * z, 28.0 * z, 230.0 * z);
                }
            }
            // coins, and flowers after them, on whoever dances
            FX_PETALS => {
                let ground = self.map.surface(f.x0.round() as i32, f.y0.round() as i32);
                let (bx, by) = self.scr_h(f.x0, f.y0, ground);
                let n = if f.by_player { 34 } else { 7 };
                for j in 0..n {
                    let h = |s: i32| crate::world::hash(j, s, 77);
                    let coin = j < 7;
                    // (the coins come first; each falls, and lies a little)
                    let from = if coin {
                        h(1) * 0.08
                    } else {
                        0.04 + h(1) * 0.34
                    };
                    let t = ((k - from) / if coin { 0.14 } else { 0.36 }).clamp(0.0, 1.0);
                    if t <= 0.0 {
                        continue;
                    }
                    let (u, v) = (h(2) - 0.5, h(3) - 0.5);
                    let sway = if coin {
                        0.0
                    } else {
                        (t * 9.0 + h(4) * 6.0).sin() * 5.0 * (1.0 - t)
                    };
                    let x = bx + (u * 62.0 + sway) * z;
                    let up = if coin {
                        t * (1.0 - t) * 190.0 + 40.0 * (1.0 - t)
                    } else {
                        84.0 * (1.0 - t)
                    };
                    let y = by + (v * 26.0 + 2.0 - up) * z;
                    let a = ((1.0 - k) * 5.0).min(1.0);
                    let col = if coin {
                        0xf8d058ff
                    } else {
                        [0xe83858ff, 0xf8a038ff, 0xf8e8d8ff, 0xf070a0ff][j as usize % 4]
                    };
                    // (it turns as it falls)
                    let w = if t < 1.0 {
                        (t * 22.0 + h(5) * 6.0).cos().abs().max(0.3)
                    } else {
                        1.0
                    };
                    c.fill(with_a(shade(col, 0.6), a));
                    c.ell(x, y + 0.8 * z, 3.4 * z * w, 2.2 * z);
                    c.fill(with_a(col, a));
                    c.ell(x, y, 3.1 * z * w, 2.0 * z);
                }
            }
            FX_BLOOD => {
                let (bx, by) = self.scr_h(
                    f.x0,
                    f.y0,
                    self.map.surface(f.x0.round() as i32, f.y0.round() as i32),
                );
                let col = f.tgt;
                for j in 0..8 {
                    let jf = j as f32;
                    let ang = jf * 0.8 + f.x0 * 3.0;
                    let (vx, vy) = (
                        ang.cos() * (10.0 + jf * 2.0),
                        -14.0 - (jf * 1.7).sin().abs() * 10.0,
                    );
                    let x = bx + vx * k * z;
                    let y = by - 22.0 * z + (vy * k + 46.0 * k * k) * z;
                    c.fill(with_a(col, 1.0 - k * 0.6));
                    let r = (2.2 - k) * z.max(0.8);
                    c.rect(x, y, r, r);
                }
            }
            FX_FIZZLE => {
                for i in 0..5 {
                    let fi = i as f32;
                    c.fill(with_a(0x909090ff, 0.6 * (1.0 - k)));
                    c.ell(
                        x0 + (fi - 2.0) * 5.0 * z,
                        y0 - k * 20.0 * z - fi * 2.0 * z,
                        (3.0 + k * 4.0) * z,
                        (3.0 + k * 4.0) * z,
                    );
                }
            }
            _ => {}
        }
    }
}

/// How tall a wall of this style stands, relative to a house wall.
/// `frame` of `look`'s atlas, or the same frame in the nearest direction
/// already baked while the atlas is still being finished.
/// Where frame `frame` of a grid of `fw` x `fh` frames lies, as the host
/// takes it: x in the low 16 bits, y in the high.
fn grid_src(frame: usize, fw: usize, fh: usize) -> u32 {
    (((frame % bake::COLS) * fw) | (((frame / bake::COLS) * fh) << 16)) as u32
}

pub(crate) fn ready_frame(info: &SpriteInfo, look: &Look, frame: usize) -> usize {
    let fpd = bake::frames_per_dir(look);
    let r = frame / fpd;
    if info.dirs & (1 << r) != 0 {
        return frame;
    }
    let near = (0..bake::RDIRS)
        .filter(|&d| info.dirs & (1 << d) != 0)
        .min_by_key(|&d| d.abs_diff(r))
        .unwrap_or(r);
    near * fpd + frame % fpd
}

/// A stock figure to show in place of a townsperson whose own look is still
/// being baked: of the same build (man or woman, robed or not) in plain
/// homespun, so the crowd never shows crude placeholders.
fn stand_in(l: &Look) -> Option<Look> {
    if l.body_type != bake::Body::Human || l.role != 1 || l.mount != 0 {
        return None;
    }
    let mut s = Look::human(0xd09a74ff, 0x5a4a38ff, 0x3a3028ff);
    s.role = 1;
    s.female = l.female;
    s.robe = l.robe;
    if s.robe {
        s.legs = s.body;
    }
    s.hair = 0x3a2a1aff;
    s.long_hair = l.female;
    s.boots = 0x2a1e14ff;
    Some(s)
}

fn wall_h(style: u8) -> f32 {
    match style & !FACE_S {
        WALL_CASTLE => 1.45,
        WALL_TOWER => 1.9,
        WALL_BURROW => 0.95,
        WALL_ELVEN => 1.15,
        WALL_FORT => 1.6,
        WALL_BASTION => 2.05,
        WALL_PALACE => 1.35,
        WALL_TEMPLE => 1.1,
        WALL_MANDAPA | WALL_MOONHALL => 1.5,
        WALL_LONGHOUSE => 0.8,
        WALL_RORBU => 1.04,
        WALL_HOWE => 0.7,
        WALL_CROOK => 1.0,
        WALL_BEEHIVE => 0.85,
        WALL_THATCH => 0.72,
        WALL_SALT => 1.05,
        WALL_REDROCK => 1.2,
        WALL_DWARF => 1.25,
        WALL_GOTHIC => 2.0,
        WALL_ABBEY => 1.3,
        WALL_DROWNED => 0.7,
        WALL_DROWNED_LOW => 0.35,
        WALL_MUDWALL => 1.6,
        WALL_MUDTOWER => 2.1,
        WALL_ROMWALL => 1.5,
        WALL_ROMTOWER => 1.95,
        WALL_ARENA => 2.7,
        WALL_AQUEDUCT => 2.3,
        WALL_MARBLE => 1.25,
        WALL_CHPALACE => 1.15,
        WALL_PAGODA => 0.95,
        WALL_GREATWALL => 1.5,
        WALL_GREATTOWER => 2.0,
        WALL_TULOU => 2.5,
        WALL_VILLA => 1.15,
        WALL_SHOP => 1.05,
        WALL_VTOWER => 0.95,
        WALL_VPALACE => 1.35,
        _ => 1.0,
    }
}

// ---------------------------------------------------------------- storeys and doors
impl Game {
    /// How many storeys of wall to draw on this tile: all of a building's
    /// from outside, up to the player's own floor from within.
    fn wall_storeys(&self, x: i32, y: i32) -> u8 {
        let Some(b) = self.map.building_at(x, y) else {
            return 1;
        };
        // (its upper storeys fell in with its roof, or flew off with it)
        if self.map.opened(b) {
            return 1;
        }
        match self.floor_view() {
            Some((pb, f)) if pb == b => f + 1,
            // (nor, its roof lifted in the studio, the storeys above)
            _ if self.studio.on && !self.studio.roofs => 1,
            _ => self.map.buildings[b].storeys(),
        }
    }

    /// A shut-able wall face from `base` up `hgt` pixels on this tile: the
    /// storeys over a doorway.
    #[allow(clippy::too_many_arguments)]
    fn wall_box(&self, c: &mut Canvas, sx: f32, sy: f32, hgt: f32, style: u8, z: f32) {
        let (hw, hh) = (32.0 * z + 0.6, 16.0 * z + 0.6);
        let tex = wall_tex(style);
        let left = [
            (sx - hw, sy),
            (sx, sy + hh),
            (sx, sy + hh - hgt),
            (sx - hw, sy - hgt),
        ];
        let right = [
            (sx, sy + hh),
            (sx + hw, sy),
            (sx + hw, sy - hgt),
            (sx, sy + hh - hgt),
        ];
        let top = [
            (sx, sy - hh - hgt),
            (sx + hw, sy - hgt),
            (sx, sy + hh - hgt),
            (sx - hw, sy - hgt),
        ];
        c.outline(INK, self.pix.max(z));
        self.face_pat(c, tex, false);
        c.poly(&left);
        self.face_pat(c, tex, true);
        c.poly(&right);
        c.outline(0, 0.0);
        c.fill(0x00000068);
        c.poly(&left);
        c.fill(0x00000028);
        c.poly(&right);
        c.outline(INK, self.pix.max(z));
        self.pat(c, tex, hgt);
        c.poly(&top);
        c.outline(0, 0.0);
        c.fill(0x0c080660);
        c.poly(&top);
        // the beam the upper storey rests on
        c.stroke(0x2a1a10ff, 1.5 * self.pix.max(z));
        c.line(sx - hw, sy, sx, sy + hh);
        c.line(sx, sy + hh, sx + hw, sy);
    }

    /// The upper storeys of wall over a doorway, when they are drawn.
    #[allow(clippy::too_many_arguments)]
    fn over_door(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        _t: f32,
        _lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let st = self.wall_storeys(x, y);
        if st <= 1 || self.map.thin_at(x, y).is_some() {
            return;
        }
        let Some(b) = self.map.building_at(x, y) else {
            return;
        };
        let style = self.map.buildings[b].style;
        let base = STOREY_PX * z;
        self.wall_box(c, sx, sy - base, base * (st - 1) as f32, style, z);
        c.outline(0, 0.0);
    }

    /// An open door: its leaf swung in against the jamb.
    fn open_door(&self, c: &mut Canvas, x: i32, y: i32, z: f32) {
        let lz = LH * z;
        let base = self.map.level(x, y) as f32 * lz;
        let hinge = if self.map.obj(x - 1, y) != O_DOOR {
            x as f32 - 0.45
        } else {
            x as f32 + 0.45
        };
        let sp = |wx: f32, wy: f32, h: f32| {
            let (a, b) = self.to_screen(wx, wy);
            (a, b - base - h)
        };
        let (y0, y1) = (y as f32 + 0.35, y as f32 - 0.55);
        let h = 26.0 * z;
        c.outline(INK, self.pix.max(z));
        c.fill(0x3a2412ff);
        c.poly(&[
            sp(hinge, y0, 0.0),
            sp(hinge, y1, 0.0),
            sp(hinge, y1, h),
            sp(hinge, y0, h),
        ]);
        c.outline(0, 0.0);
        // planks
        c.stroke(0x24160aff, self.pix.max(z));
        for k in 1..3 {
            let f = k as f32 / 3.0;
            let yy = y0 + (y1 - y0) * f;
            let (a, b) = (sp(hinge, yy, 0.0), sp(hinge, yy, h));
            c.line(a.0, a.1, b.0, b.1);
        }
    }

    /// An inside tile of a building the player is upstairs in: the storeys
    /// below as a solid block, then the floor and what stands on it.
    #[allow(clippy::too_many_arguments)]
    fn upper_tile(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        f: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let lz = LH * z;
        let (hw, hh) = (32.0 * z + 0.6, 16.0 * z + 0.6);
        let lvl = self.map.level(x, y) as f32;
        let e = lvl + f as f32 * STOREY;
        let (gx, gy) = self.to_screen(x as f32, y as f32);
        let (uo, us) = self.map.obj_on(x, y, f);
        let hole = matches!(uo, O_STAIRS | O_FLIGHT) && us & STAIR_DOWN != 0;
        let solid = if hole { e - STOREY } else { e };
        // a rug's floor is laid all at once, with the rug, at its back
        // corner; its other tiles leave their floor (and the faces under
        // it, toward the rug's own tiles) be
        let rug = if hole { None } else { self.whole_rug(x, y, f) };
        let first = rug.is_some_and(|r| (r.x0, r.y0) == (x, y));
        // a face under the floor shows only toward what is not floor of
        // this storey (outside the house, or down a stairwell): toward a
        // floor it would be covered by that floor, which may already be
        // down (a rug's)
        let bi = self.map.building_at(x, y);
        let floored = |px: i32, py: i32| {
            bi.is_some_and(|b| self.map.buildings[b].room(px, py)) && {
                let (o, s) = self.map.obj_on(px, py, f);
                !(matches!(o, O_STAIRS | O_FLIGHT) && s & STAIR_DOWN != 0)
            }
        };
        let on_rug = |px: i32, py: i32| floored(px, py);
        if solid > lvl {
            c.outline(0, 0.0);
            if !on_rug(x, y + 1) {
                c.fill(0x23170fff);
                c.poly(&[
                    (gx - hw, gy - lvl * lz),
                    (gx, gy + hh - lvl * lz),
                    (gx, gy + hh - solid * lz),
                    (gx - hw, gy - solid * lz),
                ]);
            }
            if !on_rug(x + 1, y) {
                c.fill(0x2e1f14ff);
                c.poly(&[
                    (gx, gy + hh - lvl * lz),
                    (gx + hw, gy - lvl * lz),
                    (gx + hw, gy - solid * lz),
                    (gx, gy + hh - solid * lz),
                ]);
            }
        }
        if hole {
            // the stairwell: the flight up from the floor below
            self.stairs(c, uo, x, y, e - STOREY, us, z);
            self.thin_walls_at(c, x, y, false, true, f, z, t, lights);
            return;
        }
        match rug {
            Some(r) if first => {
                for ry in r.y0..=r.y1 {
                    for rx in r.x0..=r.x1 {
                        let (ax, ay) = self.to_screen(rx as f32, ry as f32);
                        self.pat(c, tex_of(T_FLOOR), e * lz);
                        c.poly(&self.diamond(ax, ay, &[e; 4]));
                        c.fill(0x0000002a);
                        c.poly(&self.diamond(ax, ay, &[e; 4]));
                    }
                }
                self.house_rug(c, r, (-1e6, -1e6, 1e6, 1e6), e * lz, z);
            }
            Some(_) => {}
            None => {
                self.pat(c, tex_of(T_FLOOR), e * lz);
                c.poly(&self.diamond(gx, gy, &[e; 4]));
                c.fill(0x0000002a);
                c.poly(&self.diamond(gx, gy, &[e; 4]));
                self.rugs_on_tile(c, x, y, f, e * lz, z);
            }
        }
        // the back walls, before what stands against them
        self.thin_walls_at(c, x, y, false, true, f, z, t, lights);
        if matches!(uo, O_STAIRS | O_FLIGHT) {
            self.stairs(c, uo, x, y, e, us, z);
        } else if uo != O_NONE && uo != O_WALL && uo != O_PART {
            c.outline(INK, self.pix.max(z));
            let sh = self.map.shade[idx(x, y)];
            self.object(c, uo, x, y, gx, gy - e * lz, sh, us, z, t, lights);
            c.outline(0, 0.0);
        }
    }
}

// ---------------------------------------------------------------- the village
impl Game {
    /// A door drawn its own way: a gate in the village hedge, or the round
    /// door of a burrow house.
    fn odd_door(&self, x: i32, y: i32) -> bool {
        match self.map.building_at(x, y) {
            None => true,
            Some(b) => self.map.buildings[b].style == WALL_BURROW,
        }
    }
    fn odd_door_draw(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        if self.map.building_at(x, y).is_some() {
            self.burrow_face(c, x, y, sx, sy, z, true);
        } else {
            self.gate(c, x, y, sx, sy, z);
        }
    }

    /// One tile of a burrow's earthen front: a bank of earth faced with
    /// timber, turf on top; a round window now and then, or the round door.
    fn burrow_wall(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        self.burrow_face(c, x, y, sx, sy, z, false);
    }
    #[allow(clippy::too_many_arguments)]
    fn burrow_face(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32, door: bool) {
        let (hw, hh) = (32.0 * z + 0.6, 16.0 * z + 0.6);
        let hgt = STOREY_PX * z * wall_h(WALL_BURROW);
        let ink = self.pix.max(z);
        // is the bank carried on at a neighbouring tile (a wall or the door)?
        let bank = |nx: i32, ny: i32| -> bool {
            matches!(self.map.obj(nx, ny), O_WALL | O_DOOR)
                && self
                    .map
                    .building_at(nx, ny)
                    .is_some_and(|b| self.map.buildings[b].style == WALL_BURROW)
        };
        let (open_l, open_r) = (!bank(x, y + 1), !bank(x + 1, y));
        let (open_bl, open_br) = (!bank(x - 1, y), !bank(x, y - 1));
        let left = [
            (sx - hw, sy),
            (sx, sy + hh),
            (sx, sy + hh - hgt),
            (sx - hw, sy - hgt),
        ];
        let right = [
            (sx, sy + hh),
            (sx + hw, sy),
            (sx + hw, sy - hgt),
            (sx, sy + hh - hgt),
        ];
        let top = [
            (sx, sy - hh - hgt),
            (sx + hw, sy - hgt),
            (sx, sy + hh - hgt),
            (sx - hw, sy - hgt),
        ];
        // the faces: earth packed with stones, the side toward the light
        // (x+1) lit, the one toward y+1 in shade; a bank running on along a
        // row shows no seam, only its outer edges are inked
        c.outline(0, 0.0);
        for (face, right_face, open) in [(&left, false, open_l), (&right, true, open_r)] {
            if !open {
                continue;
            }
            self.face_pat(c, TEX_CLIFF, right_face);
            c.poly(face);
            c.fill(if right_face { 0x6a4a2c38 } else { 0x0c0a1478 });
            c.poly(face);
            // a course of dressed stones at the foot
            let foot = |k: f32| -> [(f32, f32); 4] {
                [
                    face[0],
                    face[1],
                    (face[1].0, face[1].1 - hgt * k),
                    (face[0].0, face[0].1 - hgt * k),
                ]
            };
            c.fill(if right_face { 0x5a544cc0 } else { 0x3a3632c8 });
            c.poly(&foot(0.2));
            c.stroke(0x0a0810a0, ink);
            c.line(
                face[0].0,
                face[0].1 - hgt * 0.2,
                face[1].0,
                face[1].1 - hgt * 0.2,
            );
            // shadow under the turf's lip
            c.fill(0x0a081060);
            c.poly(&[
                face[3],
                face[2],
                (face[2].0, face[2].1 + 4.0 * z),
                (face[3].0, face[3].1 + 4.0 * z),
            ]);
        }
        // turf over the top, the same grass as the ground
        self.pat(c, self.grass_tex(x, y), hgt);
        c.poly(&top);
        c.fill(0xc0e0600c);
        c.poly(&top);
        // the turf hangs a ragged lip over the open faces
        for (a, b, open) in [(top[3], top[2], open_l), (top[2], top[1], open_r)] {
            if !open {
                continue;
            }
            let n = 6;
            let mut lip = vec![a, b];
            for k in (0..=n).rev() {
                let f = k as f32 / n as f32;
                let dip = (1.5 + 2.5 * h2(x * 7 + k, y * 5, 61)) * z;
                lip.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f + dip));
            }
            c.fill(0x3e5a24ff);
            c.poly(&lip);
        }
        // ink along the bank's outer edges only
        c.stroke(INK, ink);
        if open_l {
            c.line(left[0].0, left[0].1, left[1].0, left[1].1);
        }
        if open_r {
            c.line(right[0].0, right[0].1, right[1].0, right[1].1);
        }
        if open_bl {
            c.line(top[3].0, top[3].1, top[0].0, top[0].1);
            if open_l {
                c.line(left[0].0, left[0].1, left[3].0, left[3].1);
            }
        }
        if open_br {
            c.line(top[0].0, top[0].1, top[1].0, top[1].1);
            if open_r {
                c.line(right[1].0, right[1].1, right[2].0, right[2].1);
            }
        }
        if open_l && open_r {
            c.stroke(0x0a0810a0, ink);
            c.line(left[1].0, left[1].1, left[2].0, left[2].1 + 3.0 * z);
        }
        // the face toward y+1 is the front of the house
        let front = self.map.obj(x, y + 1) != O_WALL
            && !self
                .map
                .buildings
                .iter()
                .any(|b| b.style == WALL_BURROW && b.interior(x, y + 1));
        let (fx, fy) = (sx - hw * 0.5, sy + hh * 0.5);
        if door {
            let r = 13.5 * z;
            let (cx, cy) = (fx, fy - r - 1.0 * z);
            c.outline(INK, ink);
            c.fill(0x8a6a3aff);
            c.ell(cx, cy, r + 2.0 * z, r + 2.0 * z);
            if self.map.door_shut(x, y) {
                const GREENS: [u32; 3] = [0x2f6a2aff, 0x3a5a7aff, 0x7a3a24ff];
                c.fill(GREENS[(x as usize + y as usize) % 3]);
                c.ell(cx, cy, r, r);
                c.outline(0, 0.0);
                c.fill(0xe0c050ff);
                c.ell(cx, cy, 2.0 * z, 2.0 * z);
            } else {
                c.fill(0x140c06ff);
                c.ell(cx, cy, r, r);
            }
            c.outline(0, 0.0);
        } else if front && (x + y) % 2 == 0 {
            let (cx, cy) = (fx, fy - hgt * 0.55);
            c.outline(INK, ink);
            c.fill(0x8a6a3aff);
            c.ell(cx, cy, 7.5 * z, 7.0 * z);
            c.fill(0x1a1410ff);
            c.ell(cx, cy, 5.5 * z, 5.0 * z);
            c.outline(0, 0.0);
            c.stroke(0x8a6a3aff, ink);
            c.line(cx - 5.5 * z, cy, cx + 5.5 * z, cy);
            c.line(cx, cy - 5.0 * z, cx, cy + 5.0 * z);
            // a warm glow within
            c.fill(0xffb04830);
            c.ell(cx, cy, 4.0 * z, 3.5 * z);
        }
    }

    /// A burrow's roof: a low turf mound grown over it, with a chimney pot.
    fn mound(&self, c: &mut Canvas, b: &Building, z: f32) {
        let (bw, bh) = (b.w - 1, b.h - 1);
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        let eave = STOREY_PX * z * wall_h(WALL_BURROW);
        let rise = 26.0 * z + 5.0 * z * b.h as f32;
        let (x0, y0, x1, y1) = (
            b.x as f32 - 0.3,
            b.y as f32 - 0.3,
            (b.x + bw) as f32 + 0.3,
            (b.y + bh) as f32 + 0.3,
        );
        let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let sp = |x: f32, y: f32, h: f32| {
            let (a, b) = self.to_screen(x, y);
            (a, b - h - floor)
        };
        // rings from the eaves to the crown, each a little smaller and higher,
        // so the mound swells like a hill
        let ink = self.pix.max(z);
        let n = 9;
        let mut rings: Vec<[(f32, f32); 8]> = Vec::new();
        for k in 0..n {
            let f = k as f32 / n as f32;
            // a dome's profile: steep at the eaves, flat on the crown
            let s = (1.0 - f * f).sqrt() * 0.92 + 0.08 * (1.0 - f);
            let h = eave + rise * f;
            let (ax, ay, bx2, by2) = (
                mx + (x0 - mx) * s,
                my + (y0 - my) * s,
                mx + (x1 - mx) * s,
                my + (y1 - my) * s,
            );
            // rounded corners: an octagon round the rectangle
            let cut = 0.35 * s;
            let pts = [
                sp(ax + cut, ay, h),
                sp(bx2 - cut, ay, h),
                sp(bx2, ay + cut, h),
                sp(bx2, by2 - cut, h),
                sp(bx2 - cut, by2, h),
                sp(ax + cut, by2, h),
                sp(ax, by2 - cut, h),
                sp(ax, ay + cut, h),
            ];
            if k == 0 {
                c.outline(INK, ink);
            } else {
                c.outline(0, 0.0);
            }
            // the turf is the same grass as the ground, darker at the eaves
            // and lighter up toward the crown
            self.pat(c, self.grass_tex(b.x, b.y), h + floor);
            c.poly(&pts);
            let k2 = 0.72 + f * 0.5;
            c.fill(if k2 < 1.0 {
                with_a(0x0a1408ff, (1.0 - k2) * 0.9)
            } else {
                with_a(0xe0f0a0ff, (k2 - 1.0) * 0.35)
            });
            c.poly(&pts);
            rings.push(pts);
        }
        c.outline(0, 0.0);
        // the light: the slope toward x+1 catches it, the one toward y+1 is
        // in shade, as on every wall
        for k in 0..n - 1 {
            let (r, q) = (&rings[k], &rings[k + 1]);
            let fade = 1.0 - k as f32 / n as f32;
            c.fill(with_a(0x0a1408ff, 0.3 * fade));
            c.poly(&[r[4], r[5], r[6], q[6], q[5], q[4]]);
            c.fill(with_a(0xe0f0a0ff, 0.12 * fade));
            c.poly(&[r[1], r[2], r[3], q[3], q[2], q[1]]);
        }
        // a bright crown
        let (cx, cy) = sp(mx + 0.3, my - 0.3, eave + rise);
        c.fill(0xc0e08030);
        c.ell(cx, cy, 26.0 * z, 12.0 * z);
        // hummocks of lighter and darker turf, and tufts and flowers in it
        // (none under the winter's snow)
        let spots = if self.season_at(b.x, b.y) == Some(3) {
            0
        } else {
            b.w * b.h
        };
        for k in 0..spots / 2 {
            let hx = h2(k, b.x * 3 + b.y, 47);
            let hy = h2(k, b.y * 3 + b.x, 49);
            let (tx, ty) = (
                x0 + 0.6 + hx * (x1 - x0 - 1.2),
                y0 + 0.6 + hy * (y1 - y0 - 1.2),
            );
            let d =
                (((tx - mx) / (x1 - x0)).powi(2) + ((ty - my) / (y1 - y0)).powi(2)).sqrt() * 2.0;
            let h = eave + rise * (1.0 - d.min(1.0).powi(2)).max(0.0).sqrt();
            let (a, bb) = sp(tx, ty, h);
            c.fill(if k % 2 == 0 { 0x5e8236a0 } else { 0x34521c90 });
            c.ell(a, bb, 7.0 * z, 3.5 * z);
        }
        for k in 0..spots as u32 {
            let hx = h2(k as i32, b.x * 7 + b.y, 41);
            let hy = h2(k as i32, b.y * 5 + b.x, 43);
            let (tx, ty) = (
                x0 + 0.5 + hx * (x1 - x0 - 1.0),
                y0 + 0.5 + hy * (y1 - y0 - 1.0),
            );
            let d =
                (((tx - mx) / (x1 - x0)).powi(2) + ((ty - my) / (y1 - y0)).powi(2)).sqrt() * 2.0;
            let h = eave + rise * (1.0 - d.min(1.0).powi(2)).max(0.0).sqrt();
            let (a, bb) = sp(tx, ty, h);
            if k % 5 == 0 {
                c.fill([0xe8d070ff, 0xd8a0c0ff, 0xf0f0e0ff][(k / 5 % 3) as usize]);
                c.ell(a, bb, 1.5 * z, 1.2 * z);
            } else {
                c.stroke(0x3a5a20ff, ink);
                c.line(a, bb, a + 1.0 * z, bb - 3.0 * z);
            }
        }
        // the chimney pot, smoking
        let (cx, cy) = sp(mx + 0.8, my - 0.6, eave + rise * 0.9);
        c.outline(INK, ink);
        c.fill(0x7a5a44ff);
        c.rect(cx - 3.0 * z, cy - 12.0 * z, 6.0 * z, 12.0 * z);
        c.outline(0, 0.0);
        let t = self.clock;
        for k in 0..3 {
            let f = (t * 0.4 + k as f32 / 3.0) % 1.0;
            c.haze(
                cx + f * 8.0 * z,
                cy - 14.0 * z - f * 26.0 * z,
                (4.0 + f * 7.0) * z,
                (3.4 + f * 5.5) * z,
                with_a(0xb0aaa0ff, 0.42 * (1.0 - f)),
            );
        }
    }

    /// One tile of a market stall: a counter with a cloth skirt and its
    /// wares on top, poles at the stall's ends and a striped awning with a
    /// scalloped valance. After dark the wares are covered and a lantern is lit.
    #[allow(clippy::too_many_arguments)]
    fn stall(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let kind = style as usize % 6;
        let ink = self.pix.max(z);
        // a point on the tile: u along x, v along y (both -0.5..0.5), h up
        let at =
            |u: f32, v: f32, h: f32| (sx + (u - v) * 32.0 * z, sy + (u + v) * 16.0 * z - h * z);
        let quad = |c: &mut Canvas, p: [(f32, f32); 4]| c.poly(&p);
        let left_end = self.map.obj(x - 1, y) != O_STALL;
        let right_end = self.map.obj(x + 1, y) != O_STALL;
        let (awn_a, awn_b, skirt) = [
            (0x3a6a2aff, 0xe0d8b8ff, 0x2e4a22ff),
            (0xa02a22ff, 0xe8dcc0ff, 0x6a2018ff),
            (0x2a5a8aff, 0xe8ecf0ff, 0x203a5aff),
            (0x5a2a6aff, 0xd8b048ff, 0x3a1a48ff),
            (0xb07a2aff, 0x5a3a1eff, 0x6a4a1aff),
            (0x2a7a72ff, 0xe8f0e8ff, 0x1a4a46ff),
        ][kind];
        let open = self.market_open();
        let (v0, v1, top) = (-0.12f32, 0.3f32, 13.0f32);
        let (u0, u1) = (
            if left_end { -0.46 } else { -0.5 },
            if right_end { 0.46 } else { 0.5 },
        );
        // the back poles, behind the counter
        c.outline(INK, ink);
        let pole = |c: &mut Canvas, u: f32, v: f32, h: f32| {
            let (a, b) = (at(u, v, 0.0), at(u, v, h));
            c.fill(0x4a3220ff);
            c.rect(a.0 - 1.5 * z, b.1, 3.0 * z, a.1 - b.1);
        };
        if left_end {
            pole(c, -0.46, -0.42, 46.0);
        }
        if right_end {
            pole(c, 0.46, -0.42, 46.0);
        }
        // the counter
        c.fill(0x5a3c22ff);
        quad(
            c,
            [
                at(u0, v1, 0.0),
                at(u1, v1, 0.0),
                at(u1, v1, top),
                at(u0, v1, top),
            ],
        );
        if right_end {
            c.fill(0x6e4c2cff);
            quad(
                c,
                [
                    at(u1, v1, 0.0),
                    at(u1, v0, 0.0),
                    at(u1, v0, top),
                    at(u1, v1, top),
                ],
            );
        }
        c.fill(0x8a6a42ff);
        quad(
            c,
            [
                at(u0, v0, top),
                at(u1, v0, top),
                at(u1, v1, top),
                at(u0, v1, top),
            ],
        );
        // the cloth hung over the front, in the stall's colour
        c.outline(0, 0.0);
        c.fill(skirt);
        quad(
            c,
            [
                at(u0, v1 + 0.01, top),
                at(u1, v1 + 0.01, top),
                at(u1, v1 + 0.01, top - 8.0),
                at(u0, v1 + 0.01, top - 8.0),
            ],
        );
        c.fill(with_a(awn_b, 0.5));
        for k in 0..3 {
            let u = u0 + (u1 - u0) * (k as f32 + 0.5) / 3.0;
            let (a, b) = (
                at(u - 0.05, v1 + 0.01, top - 8.0),
                at(u + 0.05, v1 + 0.01, top - 8.0),
            );
            c.poly(&[a, b, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 + 3.0 * z)]);
        }
        // the wares
        let hv = |k: i32, s: i32| h2(x * 7 + k, y * 3 + k * 5, s);
        if !open {
            // covered for the night
            c.outline(INK, ink);
            c.fill(0x5a5650ff);
            quad(
                c,
                [
                    at(u0 + 0.04, v0 + 0.02, top),
                    at(u1 - 0.04, v0 + 0.02, top),
                    at(u1 - 0.04, v1 - 0.02, top + 4.0),
                    at(u0 + 0.04, v1 - 0.02, top + 4.0),
                ],
            );
            c.outline(0, 0.0);
        } else {
            match kind {
                0 => {
                    // bundles of herbs, bulbs of garlic, gnarled roots
                    for k in 0..7 {
                        let (u, v) = (-0.38 + k as f32 * 0.12, -0.02 + hv(k, 1) * 0.22);
                        let p = at(u, v, top + 2.0);
                        match k % 3 {
                            0 => {
                                c.fill(0x3a6a2aff);
                                c.ell(p.0, p.1 - 1.0 * z, 3.5 * z, 2.5 * z);
                                c.fill(0x5a8a3aff);
                                c.ell(p.0 - 1.0 * z, p.1 - 2.0 * z, 2.0 * z, 1.5 * z);
                            }
                            1 => {
                                c.fill(0xe8e0d0ff);
                                c.ell(p.0, p.1, 2.4 * z, 2.0 * z);
                                c.fill(0xffffffff);
                                c.ell(p.0 - 0.8 * z, p.1 - 0.8 * z, 0.8 * z, 0.8 * z);
                            }
                            _ => {
                                c.fill(0x8a5a32ff);
                                c.ell(p.0, p.1, 3.0 * z, 1.4 * z);
                            }
                        }
                    }
                }
                1 => {
                    // a basket of loaves
                    for k in 0..5 {
                        let (u, v) = (-0.34 + k as f32 * 0.17, 0.02 + hv(k, 2) * 0.16);
                        let p = at(u, v, top + 2.5);
                        c.fill(0x9a6024ff);
                        c.ell(p.0, p.1, 4.5 * z, 2.6 * z);
                        c.fill(0xd09a4cff);
                        c.ell(p.0 - 0.5 * z, p.1 - 1.0 * z, 3.4 * z, 1.6 * z);
                        c.stroke(0x7a4a1aff, ink);
                        c.line(p.0 - 1.5 * z, p.1 - 1.5 * z, p.0 + 0.5 * z, p.1 - 0.2 * z);
                    }
                }
                2 => {
                    // fish laid out on straw
                    c.fill(0xc8b060ff);
                    quad(
                        c,
                        [
                            at(u0 + 0.06, v0 + 0.04, top + 0.5),
                            at(u1 - 0.06, v0 + 0.04, top + 0.5),
                            at(u1 - 0.06, v1 - 0.04, top + 0.5),
                            at(u0 + 0.06, v1 - 0.04, top + 0.5),
                        ],
                    );
                    for k in 0..6 {
                        let (u, v) = (-0.36 + k as f32 * 0.14, 0.0 + hv(k, 3) * 0.2);
                        let p = at(u, v, top + 1.5);
                        c.fill(0x6a8a9aff);
                        c.ell(p.0, p.1, 4.0 * z, 1.4 * z);
                        c.fill(0xc0d0d8ff);
                        c.ell(p.0 - 0.5 * z, p.1 - 0.5 * z, 2.5 * z, 0.6 * z);
                        c.fill(0x4a6a7aff);
                        c.poly(&[
                            (p.0 + 3.5 * z, p.1),
                            (p.0 + 6.0 * z, p.1 - 1.6 * z),
                            (p.0 + 6.0 * z, p.1 + 1.6 * z),
                        ]);
                    }
                }
                3 => {
                    // bolts of cloth and a folded hide
                    for k in 0..4 {
                        let (u, v) = (-0.33 + k as f32 * 0.22, 0.08);
                        let p = at(u, v, top + 3.0);
                        let col =
                            [0x8a2a2aff, 0x2a4a7aff, 0x4a6a3aff, 0xb09040ff][(k + x) as usize % 4];
                        c.outline(INK, ink);
                        c.fill(col);
                        c.rect(p.0 - 4.0 * z, p.1 - 3.0 * z, 8.0 * z, 6.0 * z);
                        c.outline(0, 0.0);
                        c.fill(shade(col, 1.3));
                        c.rect(p.0 - 4.0 * z, p.1 - 3.0 * z, 8.0 * z, 1.5 * z);
                    }
                }
                4 => {
                    // a keg on its cradle and jugs of ale
                    let p = at(-0.2, 0.05, top + 5.0);
                    c.outline(INK, ink);
                    c.fill(0x6a4424ff);
                    c.ell(p.0, p.1, 7.0 * z, 5.0 * z);
                    c.outline(0, 0.0);
                    c.stroke(0x2a2a2aff, ink);
                    c.line(p.0 - 3.0 * z, p.1 - 4.5 * z, p.0 - 3.0 * z, p.1 + 4.5 * z);
                    c.line(p.0 + 3.0 * z, p.1 - 4.5 * z, p.0 + 3.0 * z, p.1 + 4.5 * z);
                    for k in 0..3 {
                        let q = at(0.12 + k as f32 * 0.11, 0.1 + hv(k, 4) * 0.1, top + 3.0);
                        c.outline(INK, ink);
                        c.fill(0xa07a50ff);
                        c.rect(q.0 - 2.0 * z, q.1 - 3.0 * z, 4.0 * z, 5.0 * z);
                        c.outline(0, 0.0);
                        c.fill(0xe8d8a8ff);
                        c.ell(q.0, q.1 - 3.0 * z, 2.0 * z, 0.8 * z);
                    }
                }
                _ => {
                    // rows of little bottles, red, blue and green, catching the light
                    for k in 0..8 {
                        let (u, v) = (-0.38 + (k % 4) as f32 * 0.25, 0.0 + (k / 4) as f32 * 0.16);
                        let p = at(u, v, top + 3.0);
                        let col =
                            [0xb02a2aff, 0x2a4ab0ff, 0x3a9a3aff][(k as usize + x as usize) % 3];
                        c.fill(col);
                        c.ell(p.0, p.1, 1.8 * z, 2.4 * z);
                        c.fill(0xd8d0c0ff);
                        c.rect(p.0 - 0.6 * z, p.1 - 4.5 * z, 1.2 * z, 2.0 * z);
                        c.fill(0xffffffc0);
                        c.rect(p.0 - 1.0 * z, p.1 - 1.5 * z, 0.8 * z, 0.8 * z);
                    }
                }
            }
        }
        // the front poles
        c.outline(INK, ink);
        if left_end {
            pole(c, -0.46, 0.46, 37.0);
        }
        if right_end {
            pole(c, 0.46, 0.46, 37.0);
        }
        // the awning, striped along the stall, sloping down to the front
        let (av0, av1, ah0, ah1) = (-0.5f32, 0.58f32, 47.0f32, 35.0f32);
        let n = 4;
        for j in 0..n {
            let (ua, ub) = (-0.5 + j as f32 / n as f32, -0.5 + (j + 1) as f32 / n as f32);
            c.outline(0, 0.0);
            c.fill(if (x * n + j) % 2 == 0 { awn_a } else { awn_b });
            quad(
                c,
                [
                    at(ua, av0, ah0),
                    at(ub, av0, ah0),
                    at(ub, av1, ah1),
                    at(ua, av1, ah1),
                ],
            );
        }
        // shade on the awning's far half, light on its near
        c.fill(0x00000020);
        quad(
            c,
            [
                at(-0.5, av0, ah0),
                at(0.5, av0, ah0),
                at(0.5, 0.0, (ah0 + ah1) / 2.0),
                at(-0.5, 0.0, (ah0 + ah1) / 2.0),
            ],
        );
        // the scalloped valance hanging from the front edge
        for j in 0..(n * 2) {
            let u = -0.5 + (j as f32 + 0.5) / (n * 2) as f32;
            let p = at(u, av1, ah1);
            c.fill(if (x * n + j / 2) % 2 == 0 {
                awn_a
            } else {
                awn_b
            });
            c.ell(p.0, p.1 + 1.0 * z, 4.0 * z, 3.0 * z);
        }
        c.stroke(INK, ink);
        let (a, b) = (at(-0.5, av1, ah1), at(0.5, av1, ah1));
        c.line(a.0, a.1, b.0, b.1);
        let (a, b) = (at(-0.5, av0, ah0), at(0.5, av0, ah0));
        c.line(a.0, a.1, b.0, b.1);
        if left_end {
            let (a, b) = (at(-0.5, av0, ah0), at(-0.5, av1, ah1));
            c.line(a.0, a.1, b.0, b.1);
        }
        if right_end {
            let (a, b) = (at(0.5, av0, ah0), at(0.5, av1, ah1));
            c.line(a.0, a.1, b.0, b.1);
        }
        // after dark, a lantern on the front pole
        if !open && left_end {
            let p = at(-0.46, 0.46, 30.0);
            let fl = 0.9 + (t * 9.0 + x as f32).sin() * 0.1;
            c.outline(INK, ink);
            c.fill(0x2a2a2aff);
            c.rect(p.0 - 2.5 * z, p.1 - 3.0 * z, 5.0 * z, 6.0 * z);
            c.outline(0, 0.0);
            c.fill(0xffc060ff);
            c.rect(p.0 - 1.5 * z, p.1 - 2.0 * z, 3.0 * z, 4.0 * z);
            c.alpha(0.45);
            c.glow(p.0, p.1, 14.0 * z * fl, 0xffa040ff);
            c.alpha(1.0);
            lights.push((p.0, p.1, 55.0, 0xffa050ff));
        }
        c.outline(INK, ink);
    }

    /// A tile of the village's thick hedge: a bank of leafy clumps, uneven
    /// along the top, darker toward the roots, lit on its upper side.
    fn hedge(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        let (hw, hh) = (28.0 * z, 14.0 * z);
        let hgt = STOREY_PX * z * (0.8 + h2(x, y, 57) * 0.25);
        let ink = self.pix.max(z);
        // the body, in shade
        c.outline(INK, ink);
        c.fill(0x1e3616ff);
        c.poly(&[
            (sx - hw, sy),
            (sx, sy + hh),
            (sx + hw, sy),
            (sx + hw, sy - hgt * 0.8),
            (sx, sy + hh - hgt * 0.8),
            (sx - hw, sy - hgt * 0.8),
        ]);
        c.outline(0, 0.0);
        // clumps, low to high, so the top reads as leaves
        for k in 0..16 {
            let a = h2(x * 13 + k, y * 7, 51) * 2.0 - 1.0;
            let b = (k as f32 + h2(x * 5, y * 11 + k, 53)) / 16.0;
            let up = b * hgt;
            let (lx, ly) = (sx + a * hw * 0.85, sy + hh * 0.4 * (1.0 - a.abs()) - up);
            let r = (7.0 + h2(x + k, y, 55) * 5.0) * z;
            let light = b > 0.6;
            c.fill(match (light, k % 3) {
                (true, 0) => 0x5e8a36ff,
                (true, _) => 0x4a7430ff,
                (false, 0) => 0x2a4a1eff,
                _ => 0x345a24ff,
            });
            c.ell(lx, ly, r, r * 0.75);
        }
        // the odd pale bloom
        if h2(x, y, 59) < 0.3 {
            let (lx, ly) = (sx + (h2(x, y, 60) - 0.5) * hw, sy - hgt * 0.7);
            c.fill(0xe8dcc8ff);
            c.ell(lx, ly, 1.5 * z, 1.5 * z);
        }
    }

    /// A gate in the hedge: two posts and, when shut, a barred wooden gate.
    fn gate(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        let along_x = matches!(self.map.obj(x - 1, y), O_FENCE | O_DOOR)
            || matches!(self.map.obj(x + 1, y), O_FENCE | O_DOOR);
        let p = P {
            x: sx,
            y: sy,
            s: z,
            f: 1.0,
        };
        let (a, b) = if along_x {
            (p.at(-16.0, -8.0), p.at(16.0, 8.0))
        } else {
            (p.at(16.0, -8.0), p.at(-16.0, 8.0))
        };
        let ink = self.pix.max(z);
        if self.map.in_hollow(x, y) {
            // Hollowmere's: wrought iron between stone piers, spear-tipped
            // bars and a scroll over the top, rust where the hands go
            if self.map.door_shut(x, y) {
                let n = 7;
                c.stroke(0x18161cff, 1.5 * z);
                for k in 0..=n {
                    let t = (k as f32 + 0.5) / (n as f32 + 1.0);
                    let (px, py) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    let top = 25.0 + (t * std::f32::consts::PI).sin() * 6.0;
                    c.line(px, py, px, py - top * z);
                    c.fill(0x18161cff);
                    c.poly(&[
                        (px - 1.3 * z, py - top * z),
                        (px, py - (top + 3.5) * z),
                        (px + 1.3 * z, py - top * z),
                    ]);
                }
                c.stroke(0x221e24ff, 2.0 * z);
                for k in [4.0f32, 15.0] {
                    c.line(a.0, a.1 - k * z, b.0, b.1 - k * z);
                }
                c.stroke(0x5a3420c0, 1.5 * z);
                let (m0, m1) = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
                c.line(m0 - 3.0 * z, m1 - 15.0 * z, m0 + 3.0 * z, m1 - 15.0 * z);
            }
            c.outline(INK, ink);
            for (px, py) in [a, b] {
                c.fill(0x5a5a56ff);
                c.rect(px - 3.0 * z, py - 30.0 * z, 6.0 * z, 30.0 * z);
                c.fill(0x3a3a38ff);
                c.rect(px, py - 30.0 * z, 3.0 * z, 30.0 * z);
                c.fill(0x6a6a64ff);
                c.rect(px - 4.0 * z, py - 32.0 * z, 8.0 * z, 3.0 * z);
                c.fill(0x5a5a56ff);
                c.ell(px, py - 35.0 * z, 2.8 * z, 2.8 * z);
            }
            c.outline(0, 0.0);
            return;
        }
        if self.map.door_shut(x, y) {
            c.stroke(0x6a4a2aff, 3.0 * z);
            for k in [6.0f32, 13.0, 20.0] {
                c.line(a.0, a.1 - k * z, b.0, b.1 - k * z);
            }
            c.stroke(0x4a3018ff, 2.0 * z);
            c.line(a.0, a.1 - 6.0 * z, b.0, b.1 - 20.0 * z);
        }
        c.outline(INK, ink);
        c.fill(0x4a3018ff);
        for (px, py) in [a, b] {
            c.rect(px - 2.0 * z, py - 24.0 * z, 4.0 * z, 24.0 * z);
        }
        c.outline(0, 0.0);
    }

    /// The mill's water wheel, turning in the river beside it.
    fn water_wheel(&self, c: &mut Canvas, x: i32, y: i32, z: f32, t: f32) {
        let r = 0.95f32;
        let lz = 32.0 * z;
        let base = self.map.level(x, y) as f32 * LH * z;
        let pt = |a: f32, rr: f32, dx: f32| {
            let (sx, sy) = self.to_screen(x as f32 + dx, y as f32 + 0.5 + a.cos() * rr);
            (sx, sy - base - (0.45 + a.sin()) * rr * lz)
        };
        let spin = -t * 0.9;
        let ink = self.pix.max(z);
        // the far rim, the paddles, then the near rim
        for side in [-0.18f32, 0.18] {
            let rim: Vec<(f32, f32)> = (0..20)
                .map(|k| pt(k as f32 / 20.0 * std::f32::consts::TAU, r, side))
                .collect();
            c.stroke(if side < 0.0 { 0x3a2614ff } else { 0x5a3e22ff }, 2.5 * z);
            c.poly_s(&rim);
            if side < 0.0 {
                for k in 0..10 {
                    let a = spin + k as f32 / 10.0 * std::f32::consts::TAU;
                    let (p0, p1) = (pt(a, r, -0.18), pt(a, r, 0.18));
                    c.outline(INK, ink);
                    c.fill(0x6a4a2aff);
                    let (q0, q1) = (pt(a, r * 0.78, -0.18), pt(a, r * 0.78, 0.18));
                    c.poly(&[p0, p1, q1, q0]);
                    c.outline(0, 0.0);
                }
            }
        }
        c.stroke(0x4a3018ff, 1.5 * z);
        for k in 0..5 {
            let a = spin + k as f32 / 5.0 * std::f32::consts::TAU;
            let (p0, p1) = (pt(a, r, 0.18), pt(a + std::f32::consts::PI, r, 0.18));
            c.line(p0.0, p0.1, p1.0, p1.1);
        }
        // foam where the paddles meet the water
        let (fx, fy) = self.to_screen(x as f32, y as f32 + 0.5);
        c.fill(0xe0e8f060);
        c.ell(fx, fy - base, 18.0 * z, 5.0 * z);
    }

    /// Which of the North's trees stands on a tile, and how the year finds
    /// it: pines (snow-laden in winter), birches (gold in autumn, bare in
    /// winter), cherries, and the oaks between them (fresh in spring, amber
    /// in autumn, bare in winter).
    fn north_tree(&self, x: i32, y: i32, sh: u8) -> usize {
        let s = self.season_at(x, y).unwrap_or(1);
        let sh = sh as usize;
        if sh % 3 == 0 {
            return if s == 3 {
                bake::P_PINE_SNOW
            } else {
                bake::P_PINE
            } + sh / 3 % 2;
        }
        if sh % 7 == 1 {
            let k = match s {
                2 => bake::P_BIRCH_GOLD,
                3 => bake::P_BIRCH_BARE,
                _ => bake::P_BIRCH,
            };
            return k + sh / 7 % 2;
        }
        if self.cherry(x, y) {
            let (_, month, _) = self.sim.date(crate::sim::Sim::day(self.time));
            return bake::P_CHERRY
                + match month {
                    // in blossom from the first spring month into the second,
                    // in leaf through the summer, crimson in the autumn
                    3 | 4 => sh % 2,
                    5..=8 => 2,
                    9..=11 => 3,
                    _ => 4,
                };
        }
        match s {
            0 => bake::P_SPRING + sh % 2,
            2 => bake::P_AUTUMN + sh % 2,
            3 => bake::P_WINTER + sh % 2,
            _ => bake::P_OAK + sh % 3,
        }
    }

    /// Is the broadleaf on this tile a cherry? The folk plant them in the
    /// village and round the towns, the elves in their own towns; a wild
    /// one stands here and there in the woods. Only in the North.
    fn cherry(&self, x: i32, y: i32) -> bool {
        if self.map.realm(x, y) != crate::world::R_NORTH {
            return false;
        }
        let h = h2(x, y, 0xc4e7);
        let near_folk = self.map.in_village(x, y)
            || self.map.in_elf(x, y)
            || [self.map.town, self.map.city]
                .iter()
                .any(|&(x0, y0, x1, y1)| {
                    x >= x0 - 10 && y >= y0 - 10 && x < x1 + 10 && y < y1 + 10
                });
        h < if near_folk { 0.45 } else { 0.08 }
    }

    /// Petals drifting down from a cherry in blossom, and leaves from the
    /// trees turned for the autumn, each falling slowly, swaying, borne on
    /// the wind, and gone as it reaches the ground. `k` is the tree's sprite.
    #[allow(clippy::too_many_arguments)]
    fn drift(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, k: usize, z: f32, t: f32) {
        let (n, cols, top): (usize, &[u32], f32) =
            if (bake::P_CHERRY..bake::P_CHERRY + 2).contains(&k) {
                (6, &[0xf6a8b8ff, 0xfdd0dcff, 0xe8889eff], 48.0)
            } else if (bake::P_AUTUMN..bake::P_AUTUMN + 2).contains(&k) {
                (2, &[0xb87020ff, 0xa85a1aff, 0xc89030ff], 62.0)
            } else if k == bake::P_CHERRY + 3 {
                (2, &[0x9a3024ff, 0xb8482aff], 48.0)
            } else if (bake::P_BIRCH_GOLD..bake::P_BIRCH_GOLD + 2).contains(&k) {
                (2, &[0xcaa83aff, 0xe0c456ff], 66.0)
            } else {
                return;
            };
        let wind = self.wind();
        let ink = self.pix.max(z);
        c.outline(0, 0.0);
        for i in 0..n {
            let seed = (x * 31 + y * 17) * 8 + i as i32;
            let period = 5.0 + h2(seed, 1, 0x51) * 4.0;
            let ph = (t / period + h2(seed, 2, 0x52)).fract();
            // from somewhere in the crown down to the ground before it
            let (x0, y0) = (
                (h2(seed, 3, 0x53) - 0.5) * 46.0,
                -top + (h2(seed, 4, 0x54) - 0.5) * 18.0,
            );
            let y1 = 4.0 + h2(seed, 5, 0x55) * 10.0;
            let sway = (t * (1.3 + h2(seed, 6, 0x56)) + seed as f32).sin() * 5.0;
            let px = sx + (x0 + sway + wind * ph * 40.0) * z;
            let py = sy + (y0 + (y1 - y0) * ph) * z;
            let a = (ph * 8.0).min(1.0) * ((1.0 - ph) * 6.0).min(1.0);
            c.alpha(a);
            c.fill(cols[i % cols.len()]);
            // a petal turning over as it falls: now flat, now edge-on
            let flip = (t * 3.0 + seed as f32).sin().abs();
            c.rect(px, py, 2.0 * z * (0.4 + flip * 0.6), 1.5 * z);
        }
        c.alpha(1.0);
        c.outline(INK, ink);
    }

    /// The village's great tree, lanterns hung in its boughs.
    #[allow(clippy::too_many_arguments)]
    fn great_tree(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let golden = self.map.style[idx(x, y)] & 0x7f == GOLDEN;
        // the tree is baked like every other (`bake::bake_great_trees`);
        // the old oak turns with the year, the elves' tree keeps its gold
        let frame = if golden {
            1
        } else {
            match self.season_at(x, y) {
                Some(0) => 2,
                Some(2) => 3,
                Some(3) => 4,
                _ => 0,
            }
        };
        if let Some(gid) = self.sprites.great {
            let (ax, ay) = bake::GREAT_ANCHOR;
            c.outline(0, 0.0);
            c.sprite(
                gid,
                frame,
                bake::GREAT_FW,
                bake::GREAT_FH,
                ax,
                ay,
                sx,
                sy,
                z,
                0,
            );
        }
        c.outline(0, 0.0);
        // lanterns on strings through the lower boughs
        for k in 0..7 {
            let a = k as f32 / 7.0 * std::f32::consts::TAU + 0.3;
            let (lx, ly) = (sx + a.cos() * 56.0 * z, sy - 70.0 * z + a.sin() * 18.0 * z);
            let fl = 0.8 + (t * 5.0 + k as f32).sin() * 0.15;
            // lit from dusk till dawn
            let lit = self.lamps_lit();
            if lit {
                c.alpha(0.5);
                c.glow(lx, ly, 10.0 * z * fl, 0xffb050ff);
                c.alpha(1.0);
            }
            c.fill(if !lit {
                0x6a5a48ff
            } else if golden {
                [0xe0f0ffff, 0xc0d8ffff, 0xffffffff][k % 3]
            } else {
                [0xffd070ff, 0xff9050ff, 0xfff0a0ff][k % 3]
            });
            c.ell(lx, ly, 2.5 * z, 3.0 * z);
            if lit && k % 2 == 0 {
                lights.push((lx, ly, 60.0, if golden { 0xc0d8ffff } else { 0xffb050ff }));
            }
        }
        let _ = (x, y);
    }
}

impl Game {
    /// The elves' white ship at the haven quay: a long clinker hull of
    /// limewashed planks gone grey with salt, grimed and weedy at the
    /// waterline, a planked deck inside its gunwales, a swan's neck for a
    /// prow, and one mast with a weathered square sail bellied by the wind,
    /// ragged at the foot; stays to prow and stern, a lantern aft. Rides the
    /// swell; ink only on its outline.
    fn ship(&self, c: &mut Canvas, x: i32, y: i32, z: f32, t: f32) {
        use std::f32::consts::PI;
        let lz = LH * z;
        let bob = (t * 1.3).sin() * 1.5 * z;
        let sp = |wx: f32, wy: f32, h: f32| {
            let (a, b) = self.to_screen(wx, wy);
            (a, b - h * lz + bob)
        };
        let ink = self.pix.max(z);
        let (xf, yf) = (x as f32, y as f32);
        // the keel runs along x, stern (f = -1) to prow (f = 1)
        let (xm, half) = (xf - 0.05, 1.6);
        let beam = 0.5;
        let k = 14;
        let fs: Vec<f32> = (0..=k).map(|j| j as f32 / k as f32 * 2.0 - 1.0).collect();
        // half-beam: full amidships, fine at the prow, a blunter stern
        let wof = |f: f32| {
            let r = (1.0 - f * f).max(0.0).sqrt();
            beam * if f > 0.0 {
                r.powf(1.3)
            } else {
                r.powf(0.6).max(0.35)
            }
        };
        // the sheer: the gunwale sweeps up to prow and stern
        let gun = |f: f32| 1.0 + 0.32 * f * f + 0.1 * f.max(0.0);
        let (wl, deck) = (0.08, 0.6);
        let at = |f: f32, side: f32, h: f32, sq: f32| sp(xm + half * f, yf + side * wof(f) * sq, h);
        // the wash of dark water about the hull
        c.outline(0, 0.0);
        c.fill(0x060c1450);
        let (wx, wy) = sp(xm, yf + 0.05, 0.0);
        c.ell(wx, wy + 2.0 * z, 64.0 * z, 30.0 * z);
        // inside of the far side, then the deck
        let far: Vec<(f32, f32)> = fs
            .iter()
            .map(|&f| at(f, -1.0, gun(f), 1.0))
            .chain(fs.iter().rev().map(|&f| at(f, -1.0, deck, 0.86)))
            .collect();
        let (_, fy) = sp(0.0, 0.0, 0.0);
        let (e0, f0) = (-self.camx * z + self.w / 2.0, fy + bob);
        c.pattern(TEX_WOODWALL, 0.0, z, z, 0.5 * z, e0, f0);
        c.poly(&far);
        c.fill(0x2a2e3490);
        c.poly(&far);
        let dk: Vec<(f32, f32)> = fs
            .iter()
            .map(|&f| at(f, -1.0, deck, 0.86))
            .chain(fs.iter().rev().map(|&f| at(f, 1.0, deck, 0.86)))
            .collect();
        c.pattern(TEX_FLOOR, z, 0.5 * z, -z, 0.5 * z, e0, f0 - deck * lz);
        c.poly(&dk);
        c.fill(0x8a8a8070);
        c.poly(&dk);
        c.fill(0x10141c50);
        c.poly(&dk);
        // the near side: planks run along the hull, limewash worn thin
        let side: Vec<(f32, f32)> = fs
            .iter()
            .map(|&f| at(f, 1.0, wl, 0.92))
            .chain(fs.iter().rev().map(|&f| at(f, 1.0, gun(f), 1.0)))
            .collect();
        c.pattern(TEX_WOODWALL, 0.0, z, z, 0.5 * z, e0, f0);
        c.poly(&side);
        c.fill(0xbcc0b89c);
        c.poly(&side);
        // darker toward the waterline, where the hull turns under
        let low: Vec<(f32, f32)> = fs
            .iter()
            .map(|&f| at(f, 1.0, wl, 0.92))
            .chain(
                fs.iter()
                    .rev()
                    .map(|&f| at(f, 1.0, wl + 0.45 * (gun(f) - wl), 0.97)),
            )
            .collect();
        c.fill(0x1a222c40);
        c.poly(&low);
        // the grime of the tide line, and weed hanging from it
        let tide: Vec<(f32, f32)> = fs
            .iter()
            .map(|&f| at(f, 1.0, wl, 0.92))
            .chain(fs.iter().rev().map(|&f| at(f, 1.0, wl + 0.16, 0.93)))
            .collect();
        c.fill(0x1c241c90);
        c.poly(&tide);
        c.stroke(0x3a5a2ac0, ink);
        for j in 1..k {
            if h2(x * 5 + j as i32, y, 94) < 0.45 {
                continue;
            }
            let (a, b) = at(fs[j], 1.0, wl + 0.16, 0.93);
            let l = (2.0 + 4.0 * h2(x + j as i32, y * 3, 95)) * z;
            c.line(a, b, a + 0.5 * z, b + l);
        }
        // strake lines: the clinker laps, following the sheer
        c.stroke(0x5a5e6060, ink * 0.8);
        for s in [0.3f32, 0.55, 0.78] {
            let pts: Vec<(f32, f32)> = fs
                .iter()
                .map(|&f| at(f, 1.0, wl + s * (gun(f) - wl), 0.92 + 0.08 * s))
                .collect();
            c.poly_s(&pts);
        }
        // the gunwale's capping rail, catching the light
        let rail: Vec<(f32, f32)> = fs.iter().map(|&f| at(f, 1.0, gun(f), 1.0)).collect();
        c.stroke(0xe4e6e0ff, 1.6 * z);
        c.poly_s(&rail);
        // ink round the hull's outline
        c.stroke(INK, ink);
        let base: Vec<(f32, f32)> = fs.iter().map(|&f| at(f, 1.0, wl, 0.92)).collect();
        c.poly_s(&base);
        let farrail: Vec<(f32, f32)> = fs.iter().map(|&f| at(f, -1.0, gun(f), 1.0)).collect();
        c.poly_s(&farrail);
        let (s0, s1) = (at(-1.0, 1.0, wl, 0.92), at(-1.0, 1.0, gun(-1.0), 1.0));
        c.line(s0.0, s0.1, s1.0, s1.1);
        // the swan's neck rising from the prow, and its head
        let neck = [
            sp(xm + half, yf, gun(1.0) - 0.1),
            sp(xm + half + 0.28, yf, gun(1.0) + 0.6),
            sp(xm + half + 0.22, yf, gun(1.0) + 1.3),
            sp(xm + half - 0.02, yf, gun(1.0) + 1.75),
            sp(xm + half + 0.1, yf, gun(1.0) + 2.0),
        ];
        let wdt = [4.5f32, 3.6, 3.0, 2.6];
        for i in 0..4 {
            c.stroke(INK, (wdt[i] + 2.0) * z);
            c.line(neck[i].0, neck[i].1, neck[i + 1].0, neck[i + 1].1);
        }
        for i in 0..4 {
            c.stroke(0xd8dad4ff, wdt[i] * z);
            c.line(neck[i].0, neck[i].1, neck[i + 1].0, neck[i + 1].1);
        }
        let hd = neck[4];
        c.outline(INK, ink);
        c.fill(0xd8dad4ff);
        c.ell(hd.0, hd.1, 2.6 * z, 2.0 * z);
        c.fill(0x9a7a30ff);
        c.poly(&[
            (hd.0 + 1.8 * z, hd.1 - 1.0 * z),
            (hd.0 + 6.0 * z, hd.1 + 1.2 * z),
            (hd.0 + 1.8 * z, hd.1 + 1.0 * z),
        ]);
        c.outline(0, 0.0);
        c.fill(0x101010ff);
        c.ell(hd.0 + 0.6 * z, hd.1 - 0.4 * z, 0.6 * z, 0.6 * z);
        // mast and yard
        let (mx, my) = (xf - 0.1, yf);
        let foot = sp(mx, my, 0.95);
        let head = sp(mx, my, 6.3);
        c.ink_line(foot, head, 0x5a4a38ff, 2.2 * z);
        let (ya, yb) = (sp(mx + 0.05, my - 0.9, 5.6), sp(mx + 0.05, my + 0.9, 5.6));
        c.ink_line(ya, yb, 0x4a3c2eff, 1.6 * z);
        // stays, fore and aft
        c.stroke(0x1a140ec0, 0.8 * z);
        let bow = sp(xm + half + 0.1, yf, gun(1.0) + 0.3);
        let stern = sp(xm - half, yf, gun(-1.0));
        c.line(head.0, head.1, bow.0, bow.1);
        c.line(head.0, head.1, stern.0, stern.1);
        // the sail: hung from the yard, bellied forward, ragged at the foot
        let (nv, ns) = (8usize, 5usize);
        let pt = |v: f32, s: f32| {
            let belly = 0.32 * (1.0 - v * v) * (PI * (0.15 + 0.75 * s)).sin();
            let rag = if s >= 1.0 {
                (h2((v * 40.0) as i32, x, 96) - 0.5) * 0.25
            } else {
                0.0
            };
            sp(mx + 0.06 + belly, my + v * 0.85, 5.55 - 3.0 * s + rag)
        };
        for i in 0..nv {
            let (v0, v1) = (
                i as f32 / nv as f32 * 2.0 - 1.0,
                (i + 1) as f32 / nv as f32 * 2.0 - 1.0,
            );
            let mut q: Vec<(f32, f32)> = (0..=ns).map(|j| pt(v0, j as f32 / ns as f32)).collect();
            q.extend((0..=ns).rev().map(|j| pt(v1, j as f32 / ns as f32)));
            // lit where it turns toward the light, grey where it falls away
            let vm = (v0 + v1) * 0.5;
            let lit = 0.78 + 0.16 * (-vm * 1.2).tanh() + 0.06 * (1.0 - vm * vm);
            c.fill(shade(0xc6c2b6ff, lit));
            c.poly(&q);
        }
        // the cloths' seams, and the stains of salt and weather
        c.stroke(0x6a665c70, ink * 0.8);
        for j in 1..4 {
            let v = j as f32 / 4.0 * 2.0 - 1.0;
            let seam: Vec<(f32, f32)> = (0..=ns).map(|s| pt(v, s as f32 / ns as f32)).collect();
            c.poly_s(&seam);
        }
        c.fill(0x5a564c30);
        for j in 0..4 {
            let (a, b) = pt(h2(x + j, y, 97) * 1.6 - 0.8, 0.55 + 0.4 * h2(x, y + j, 98));
            c.ell(
                a,
                b,
                (2.0 + 3.0 * h2(j, x, 99)) * z,
                (3.0 + 4.0 * h2(j, y, 100)) * z,
            );
        }
        let mut edge: Vec<(f32, f32)> = (0..=ns).map(|j| pt(-1.0, j as f32 / ns as f32)).collect();
        edge.extend((0..=nv * 2).map(|i| pt(i as f32 / (nv * 2) as f32 * 2.0 - 1.0, 1.0)));
        edge.extend((0..=ns).rev().map(|j| pt(1.0, j as f32 / ns as f32)));
        edge.push(edge[0]);
        c.stroke(INK, ink);
        c.poly_s(&edge);
        // a lantern at the stern
        let (lx, ly) = sp(xm - half + 0.05, yf, gun(-1.0) + 0.9);
        c.stroke(0x2a2018ff, 1.2 * z);
        c.line(lx, ly, lx, ly + 0.9 * lz);
        c.alpha(0.5);
        c.glow(lx, ly, 12.0 * z, 0xc0d8ffff);
        c.alpha(1.0);
        c.outline(INK, ink);
        c.fill(0xf0f8ffff);
        c.ell(lx, ly, 2.0 * z, 2.5 * z);
        c.outline(0, 0.0);
    }
}

impl Game {
    /// The light of the hour, the weather, and the gloom under trees, laid
    /// over the world: see `game/sky.rs`.
    /// The Void behind its isles: the dark, the starfield (fixed to the
    /// isles), and nearer stars that twinkle and drift past slower, farther
    /// off, with a haze of violet and blue.
    fn stars(&self, c: &mut Canvas, t: f32) {
        let z = self.zoom;
        let full = |c: &mut Canvas| c.rect(0.0, 0.0, self.w, self.h);
        c.outline(0, 0.0);
        c.fill(0x05040bff);
        full(c);
        self.pat(c, TEX_STARS, 0.0);
        full(c);
        let (sw, sh) = (self.w + 600.0, self.h + 600.0);
        for i in 0..3 {
            let (a, b) = (h2(i, 81, 5), h2(i, 83, 6));
            let x = (a * sw - self.camx * z * 0.2).rem_euclid(sw) - 300.0;
            let y = (b * sh - self.camy * z * 0.2).rem_euclid(sh) - 300.0;
            c.alpha(0.16);
            c.glow(
                x,
                y,
                (220.0 + 160.0 * a) * z,
                [0x5a2a9aff, 0x2a4aaaff, 0x7a2a6aff][i as usize],
            );
        }
        for i in 0..46 {
            let (a, b) = (h2(i, 61, 3), h2(i, 67, 4));
            let x = (a * sw - self.camx * z * 0.5).rem_euclid(sw) - 300.0;
            let y = (b * sh - self.camy * z * 0.5).rem_euclid(sh) - 300.0;
            let tw = 0.5 + 0.5 * (t * (0.8 + a * 2.2) + i as f32).sin();
            c.alpha(0.25 + 0.55 * tw);
            let col = if i % 5 == 0 { 0xc8b0ffff } else { 0xe0e8ffff };
            c.glow(x, y, (2.5 + 4.0 * b) * z, col);
        }
        c.alpha(1.0);
    }

    /// A moongate: a tall oval of blue light, turning, over a ring of runes;
    /// on the land, a ring of standing stones about it. Shut, only a faint
    /// shimmer hangs between the stones.
    #[allow(clippy::too_many_arguments)]
    fn moongate(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let k = self
            .map
            .gates
            .iter()
            .position(|&g| g == (x, y))
            .unwrap_or(1);
        let open = self.gate_open(k);
        let ink = self.pix.max(z);
        // its light is the colour of where it leads: blue to the North,
        // green to the Tropics, amber to the Desert, violet to the Void
        // (glow, rim, body, swirls, core, light, rune ring)
        let astra = |k: usize| {
            let (gx, gy) = self.map.gates[k];
            self.map.in_astra(gx, gy)
        };
        let to_astra = k < self.map.gates.len() && (astra(k) || astra(k ^ 1));
        let hue: [u32; 7] = match self.map.gate_leads_to(k) {
            // the way to Asterhal and back shines silver-white
            _ if to_astra => [
                0xd0d8ffff, 0x3a4a7ad0, 0xa8b8f0c0, 0xf0f4ffff, 0xffffffd0, 0xc8d4ffff, 0xe0e8ffa0,
            ],
            R_TROPICS => [
                0x3ac86aff, 0x0e6a3ad0, 0x2aba6ac0, 0xb0ffc8ff, 0xf0ffe8d0, 0x5ae08aff, 0x80e0a0a0,
            ],
            R_DESERT => [
                0xffa03aff, 0x8a3a0ad0, 0xe08a2ac0, 0xffe0a0ff, 0xfff8e0d0, 0xffb05aff, 0xffc080a0,
            ],
            R_VOID => [
                0x9a4affff, 0x3a1a8ad0, 0x7a4ae8c0, 0xd8b8ffff, 0xf4ecffd0, 0xa070ffff, 0xb090ffa0,
            ],
            // crimson and gold to Rome, jade to China
            R_ROME => [
                0xe0303aff, 0x7a0a1ad0, 0xd83a3ac0, 0xffd8a0ff, 0xfff4e0d0, 0xf05a4aff, 0xffb070a0,
            ],
            R_CHINA => [
                0x2ad0a0ff, 0x0a6a5ad0, 0x2ac0a0c0, 0xb0fff0ff, 0xf0fff8d0, 0x5ae8c0ff, 0x80f0d0a0,
            ],
            // the ice's own blue-green to Hrimland
            R_NORSE => [
                0x4ae8f0ff, 0x0a4a6ad0, 0x4ad0e0c0, 0xd0fff8ff, 0xf4ffffd0, 0x80f0f0ff, 0xa0f0e8a0,
            ],
            // the green and gold of its own grass to Nyanza
            R_NYANZA => [
                0xb0d840ff, 0x3a6a0ad0, 0x90c030c0, 0xf0ffa0ff, 0xfcffe0d0, 0xc8e860ff, 0xe0f080a0,
            ],
            // bone, and what is dried on it, to the Bonemarch
            R_MARCH => [
                0xd84838ff, 0x5a2418d0, 0xb06048c0, 0xf4e4c0ff, 0xfff8e8d0, 0xe89068ff, 0xe8c8a0a0,
            ],
            // embers to the Burning Sea
            R_ERG => [
                0xff8020ff, 0x7a2a0ad0, 0xf07020c0, 0xffd890ff, 0xfff4d0d0, 0xffa040ff, 0xffc060a0,
            ],
            // the coral and rose-gold of a tropic sunset to Velaquara
            R_VELA => [
                0xff6a5aff, 0x8a1a3ad0, 0xf05a6ac0, 0xffd0b0ff, 0xfff0e0d0, 0xff8a6aff, 0xffb090a0,
            ],
            _ => [
                0x4a6affff, 0x1a2aa0d0, 0x3a6affc0, 0xa8c8ffff, 0xe8f0ffd0, 0x6a8affff, 0x80a0ffa0,
            ],
        };
        // the stones, the back half before the gate and the front half after
        // a ring of standing stones round every gate on the land; the Void's
        // hangs in the starlight alone
        let in_void = self.map.in_void(x, y);
        let stones = |c: &mut Canvas, front: bool| {
            if in_void {
                return;
            }
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU + 0.2;
                let (dx, dy) = (a.cos() * 1.25, a.sin() * 1.25);
                let (px, py) = ((dx - dy) * 32.0 * z, (dx + dy) * 16.0 * z);
                if (py > 0.0) != front {
                    continue;
                }
                let (bx, by) = (sx + px, sy + py);
                // baked standing stones, three shapes turned about
                if let Some(pid) = self.sprites.props {
                    let v = ((h2(x + i, y, 9) * 3.0) as usize).min(2);
                    let (ax, ay) = bake::PROP_ANCHOR;
                    c.outline(0, 0.0);
                    c.sprite(
                        pid,
                        bake::P_MENHIR + v,
                        bake::PROP_FW,
                        bake::PROP_FH,
                        ax,
                        ay,
                        bx,
                        by,
                        z,
                        (i as u32) & 1,
                    );
                }
            }
        };
        stones(c, false);
        // the rune ring on the ground
        c.outline(0, 0.0);
        c.stroke(if open { hue[6] } else { 0x8088a040 }, 1.5 * ink);
        c.poly_s(
            &(0..24)
                .map(|i| {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU;
                    (sx + a.cos() * 26.0 * z, sy + a.sin() * 13.0 * z)
                })
                .collect::<Vec<_>>(),
        );
        let (gx, gy) = (sx, sy - 27.0 * z);
        let oval = |c: &mut Canvas, rx: f32, ry: f32| c.ell(gx, gy, rx * z, ry * z);
        if open {
            c.alpha(0.55);
            c.glow(gx, gy, 46.0 * z, hue[0]);
            c.alpha(1.0);
            c.fill(hue[1]);
            oval(c, 12.0, 26.0);
            c.fill(hue[2]);
            oval(c, 9.5, 22.0);
            // light turning inside it
            for j in 0..3 {
                let ph = t * 1.6 + j as f32 * 2.1;
                let w = (ph.sin() * 0.5 + 0.5) * 7.0 + 1.5;
                c.fill(with_a(hue[3], 0.35 + 0.15 * (ph * 1.3).cos()));
                c.ell(
                    gx + ph.cos() * 3.0 * z,
                    gy + (ph * 0.7).sin() * 6.0 * z,
                    w * z,
                    16.0 * z,
                );
            }
            c.fill(hue[4]);
            oval(c, 2.0, 12.0);
            lights.push((gx, gy, 150.0, hue[5]));
        } else {
            let a = 0.08 + 0.04 * (t * 1.5).sin();
            c.fill(with_a(0x8aa0d8ff, a));
            oval(c, 11.0, 25.0);
        }
        stones(c, true);
        c.outline(INK, ink);
    }

    /// A stand of bamboo eaten down by the pandas: a few short stumps until
    /// it grows again (standing, it is the baked jungle clump; this draws it
    /// whole only until the props are baked): tall jointed green canes,
    /// swaying a little, with leaves at their tops.
    #[allow(clippy::too_many_arguments)]
    fn bamboo(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, sh: u8, z: f32, t: f32) {
        let ink = self.pix.max(z);
        let eaten = self.map.res[idx(x, y)] == 0;
        let n = 4 + (sh % 3) as i32;
        c.outline(0, 0.0);
        c.fill(0x00000030);
        c.ell(sx, sy, 14.0 * z, 6.0 * z);
        for i in 0..n {
            let a = h2(x * 5 + i, y * 3, 51);
            let b = h2(x + i, y * 7 - i, 53);
            let (bx, by) = (sx + (a - 0.5) * 22.0 * z, sy + (b - 0.5) * 9.0 * z);
            let (h, w) = if eaten {
                ((5.0 + a * 6.0) * z, 2.2 * z)
            } else {
                ((44.0 + b * 34.0) * z, (2.0 + a * 0.8) * z)
            };
            let sway = if eaten {
                0.0
            } else {
                (t * 0.9 + a * 6.0).sin() * 2.5 * z * (h / (60.0 * z))
            };
            let (tx, ty) = (bx + sway + (a - 0.5) * 6.0 * z, by - h);
            let green = mix(0x4e7a22ff, 0x7a9a30ff, b);
            c.stroke(INK, w + 2.0 * ink);
            c.line(bx, by, tx, ty);
            c.stroke(green, w);
            c.line(bx, by, tx, ty);
            // the joints
            c.stroke(shade(green, 0.6), w + 0.6 * z);
            let joints = (h / (11.0 * z)) as i32;
            for k in 1..=joints {
                let f = k as f32 * 11.0 * z / h;
                let (jx, jy) = (bx + (tx - bx) * f, by + (ty - by) * f);
                c.line(jx - 0.1 * z, jy, jx + 0.1 * z, jy);
            }
            if eaten {
                continue;
            }
            // leaves: slim blades from the top joints
            for k in 0..4 {
                let f = 1.0 - k as f32 * 0.13;
                let (lx, ly) = (bx + (tx - bx) * f, by + (ty - by) * f);
                let dir = if (i + k) % 2 == 0 { 1.0 } else { -1.0 };
                let len = (7.0 + h2(i, k, 57) * 6.0) * z;
                c.outline(INK, ink);
                c.fill(mix(0x5a7a24ff, 0x8aa83aff, h2(k, i, 59)));
                c.poly(&[
                    (lx, ly),
                    (lx + dir * len * 0.5, ly - 1.8 * z),
                    (lx + dir * len, ly + 2.0 * z),
                    (lx + dir * len * 0.5, ly + 1.0 * z),
                ]);
                c.outline(0, 0.0);
            }
        }
        c.outline(INK, ink);
    }

    /// A little pub table with a board of Lines on it: nine by nine grey
    /// cells, and a few coloured balls in play.
    #[allow(clippy::too_many_arguments)]
    fn gameboard(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) {
        let ink = self.pix.max(z);
        let top = 15.0 * z;
        let (hw, hh) = (22.0 * z, 11.0 * z);
        // legs, then the table top and its edge
        c.outline(INK, ink);
        c.fill(0x3a2616ff);
        for (dx, dy) in [(-0.7, 0.0), (0.7, 0.0), (0.0, 0.7)] {
            let (lx, ly) = (sx + dx * hw, sy + dy * hh);
            c.rect(lx - 1.5 * z, ly - top, 3.0 * z, top);
        }
        let ty = sy - top;
        c.fill(0x4a3220ff);
        c.poly(&[
            (sx - hw, ty + 2.5 * z),
            (sx, ty + hh + 2.5 * z),
            (sx + hw, ty + 2.5 * z),
            (sx + hw, ty),
            (sx, ty + hh),
            (sx - hw, ty),
        ]);
        c.fill(0x6a4a2eff);
        c.poly(&[(sx, ty - hh), (sx + hw, ty), (sx, ty + hh), (sx - hw, ty)]);
        // the board
        let k = 0.78;
        let (bw, bh) = (hw * k, hh * k);
        c.fill(0xb8bcc2ff);
        c.poly(&[(sx, ty - bh), (sx + bw, ty), (sx, ty + bh), (sx - bw, ty)]);
        c.outline(0, 0.0);
        let at = |u: f32, v: f32| (sx + (u - v) * bw, ty - bh + (u + v) * bh);
        c.stroke(0x7a7e86ff, 0.6 * ink);
        for i in 1..9 {
            let f = i as f32 / 9.0;
            let (a, b) = (at(f, 0.0), at(f, 1.0));
            c.line(a.0, a.1, b.0, b.1);
            let (a, b) = (at(0.0, f), at(1.0, f));
            c.line(a.0, a.1, b.0, b.1);
        }
        const BALLS: [u32; 7] = [
            0xd02028ff, 0x18a840ff, 0x2050d0ff, 0xd8c010ff, 0xc020a8ff, 0x10b0c0ff, 0x8a5020ff,
        ];
        for i in 0..11 {
            let cell = (h2(x * 7 + i, y * 3 - i, 41) * 81.0) as i32;
            let (u, v) = ((cell % 9) as f32 + 0.5, (cell / 9) as f32 + 0.5);
            let (bx, by) = at(u / 9.0, v / 9.0);
            let col = BALLS[(h2(x + i, y, 43) * 7.0) as usize % 7];
            c.fill(col);
            c.ell(bx, by - 0.8 * z, 1.4 * z, 1.2 * z);
        }
        c.outline(INK, ink);
    }

    /// An easel in the Library of Velaquara with its first picture on it,
    /// in small: a dragon breathing fire against a blood-red moon.
    fn easel(&self, c: &mut Canvas, sx: f32, sy: f32, z: f32) {
        let ink = self.pix.max(z);
        c.fill(0x00000040);
        c.outline(0, 0.0);
        c.ell(sx, sy, 12.0 * z, 5.0 * z);
        // three legs: two splayed in front, one leaning back
        c.outline(INK, ink);
        c.stroke(0x5a3a22ff, 2.2 * z);
        c.line(sx + 2.0 * z, sy - 34.0 * z, sx + 9.0 * z, sy + 1.0 * z);
        c.stroke(0x6a4a2eff, 2.4 * z);
        c.line(sx - 2.0 * z, sy - 36.0 * z, sx - 9.0 * z, sy + 2.0 * z);
        c.line(sx + 1.0 * z, sy - 36.0 * z, sx + 6.0 * z, sy + 3.0 * z);
        // the ledge the picture stands on
        c.fill(0x7a5634ff);
        c.rect(sx - 13.0 * z, sy - 12.0 * z, 26.0 * z, 2.5 * z);
        // the picture in its frame
        let (x0, y0, w, h) = (sx - 12.0 * z, sy - 29.0 * z, 24.0 * z, 17.0 * z);
        c.fill(0x8a6a2aff);
        c.rect(x0 - 1.5 * z, y0 - 1.5 * z, w + 3.0 * z, h + 3.0 * z);
        c.outline(0, 0.0);
        c.fill(0x150d1aff);
        c.rect(x0, y0, w, h * 0.55);
        c.fill(0x3a1622ff);
        c.rect(x0, y0 + h * 0.55, w, h * 0.45);
        // the moon behind it, the sea under it
        c.fill(0xc8603aff);
        c.ell(x0 + w * 0.68, y0 + h * 0.36, 4.2 * z, 4.2 * z);
        c.fill(0x0a0810ff);
        c.rect(x0, y0 + h * 0.74, w, h * 0.26);
        // the crag, the dragon on it with its wings up, and its fire
        c.fill(0x08060aff);
        c.poly(&[
            (x0 + w * 0.15, y0 + h),
            (x0 + w * 0.32, y0 + h * 0.72),
            (x0 + w * 0.55, y0 + h * 0.7),
            (x0 + w * 0.7, y0 + h),
        ]);
        c.ell(x0 + w * 0.42, y0 + h * 0.62, 3.6 * z, 1.8 * z);
        c.poly(&[
            (x0 + w * 0.44, y0 + h * 0.58),
            (x0 + w * 0.92, y0 + h * 0.08),
            (x0 + w * 0.82, y0 + h * 0.5),
        ]);
        c.poly(&[
            (x0 + w * 0.4, y0 + h * 0.58),
            (x0 + w * 0.2, y0 + h * 0.06),
            (x0 + w * 0.3, y0 + h * 0.5),
        ]);
        c.stroke(0x08060aff, 1.3 * z);
        c.line(x0 + w * 0.48, y0 + h * 0.6, x0 + w * 0.5, y0 + h * 0.3);
        c.line(x0 + w * 0.5, y0 + h * 0.3, x0 + w * 0.42, y0 + h * 0.26);
        c.fill(0xffa02aff);
        c.poly(&[
            (x0 + w * 0.4, y0 + h * 0.27),
            (x0 + w * 0.04, y0 + h * 0.3),
            (x0 + w * 0.06, y0 + h * 0.46),
        ]);
        c.fill(0xffe070ff);
        c.poly(&[
            (x0 + w * 0.4, y0 + h * 0.28),
            (x0 + w * 0.14, y0 + h * 0.33),
            (x0 + w * 0.16, y0 + h * 0.4),
        ]);
        c.outline(INK, ink);
    }

    /// A cluster of the Void's crystals: long six-sided shards leaning out
    /// from a common root, glowing from within.
    #[allow(clippy::too_many_arguments)]
    fn crystal(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        const COLS: [u32; 3] = [0x9a70e0ff, 0x58c8e0ff, 0xc8b8f4ff];
        let col = COLS[style as usize % 3];
        let ink = self.pix.max(z);
        let pulse = 0.5 + 0.5 * (t * 1.3 + (x * 7 + y * 3) as f32).sin();
        c.outline(0, 0.0);
        c.alpha(0.25 + 0.15 * pulse);
        c.glow(sx, sy - 12.0 * z, 26.0 * z, col);
        c.alpha(1.0);
        c.outline(INK, ink);
        let n = 3 + (h2(x, y, 31) * 3.0) as i32;
        for i in 0..n {
            let lean = (i as f32 - (n - 1) as f32 * 0.5) * 0.35 + (h2(x + i, y, 33) - 0.5) * 0.3;
            let len = (14.0 + h2(x, y + i, 35) * 16.0) * z;
            let w = (3.0 + h2(x - i, y, 37) * 2.5) * z;
            let (bx, by) = (
                sx + (i as f32 - n as f32 * 0.5) * 3.0 * z,
                sy + (i % 2) as f32 * 2.0 * z,
            );
            let (tx, ty) = (bx + lean.sin() * len, by - lean.cos() * len);
            let (nx, ny) = (lean.cos() * w, lean.sin() * w);
            c.fill(shade(col, 0.75));
            c.poly(&[
                (bx - nx, by - ny),
                (bx + nx, by + ny),
                (tx + nx * 0.7, ty + ny * 0.7),
                (tx, ty - 3.0 * z),
                (tx - nx * 0.7, ty - ny * 0.7),
            ]);
            c.outline(0, 0.0);
            c.fill(with_a(0xffffffff, 0.35));
            c.poly(&[
                (bx, by),
                (bx - nx, by - ny),
                (tx - nx * 0.7, ty - ny * 0.7),
                (tx, ty - 3.0 * z),
            ]);
            c.outline(INK, ink);
        }
        lights.push((sx, sy - 12.0 * z, 70.0, col));
    }

    /// The night, as light falling on the frame: a layer drawn aside in the
    /// colour of what light the hour leaves, every fire, lamp and candle
    /// adding its own to it, and the frame then seen by it (multiplied). So
    /// the dark keeps its shapes and only loses its colour, and a lamp shows
    /// the ground, the walls and the folk near it as they are, warm, and
    /// never brighter than they are painted, however many lamps stand
    /// together (glows laid over the picture washed it out to a pale fog).
    /// Under a roof only the house is lit; the roofs above the street take
    /// little of what burns below them.
    fn night_layer(
        &self,
        c: &mut Canvas,
        z: f32,
        t: f32,
        dark: f32,
        tint: u32,
        lights: &[(f32, f32, f32, u32)],
    ) {
        static LAYER: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        let id = *LAYER.get_or_init(chunk_id);
        let pix = self.pix.max(0.01);
        let (aw, ah) = ((self.w / pix).ceil() as u32, (self.h / pix).ceil() as u32);
        if aw == 0 || ah == 0 {
            return;
        }
        let full = |c: &mut Canvas| c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        let on_screen = |x: f32, y: f32, rr: f32| {
            x > -rr && x < self.w + rr && y > -rr && y < self.h + rr * 1.5
        };
        let under = self.below();
        let void = self.in_void();
        let red = self.blood_moon_day() && !under && !void;
        let night = (dark / 0.52).clamp(0.0, 1.0);
        // the colour of the dead of night: in the open the moon's, blue, and
        // the brighter the fuller she is; under the red moon that of old
        // blood; under the ground next to nothing
        let deep = if red {
            0x622026ff
        } else if under {
            0x23232eff
        } else if void {
            0x6a6496ff
        } else {
            mix(0x2a3250ff, 0x44527cff, self.moonlight())
        };
        // a nightsight potion thins the dark (fading as it wears off), and a
        // vampire sees as if by one
        let ns = if self.pl.vampire {
            1.0
        } else {
            (self.pl.nightsight / 20.0).min(1.0)
        };
        let deep = mix(deep, 0xd8dce8ff, 0.45 * ns);
        // a flash of lightning shows it all, cold and blue
        let hour = mix(
            night_light(night, tint, deep),
            0xd0dcffff,
            0.8 * self.sheet_flash(t),
        );
        c.outline(0, 0.0);
        c.chunk_begin(id, aw, ah);
        c.outline(0, 0.0);
        c.fill(hour);
        full(c);
        // the house the player is in, lit from within
        let house = self.house_shapes(z);
        if !house.is_empty() {
            c.fill(mix(hour, 0xc8b8a8ff, 0.62));
            for p in &house {
                c.poly(p);
            }
        }
        // a pool of light on the ground, seen aslant: a bright heart in a
        // wide soft fall, nothing at its rim
        let pool = |c: &mut Canvas, x: f32, y: f32, r: f32, col: u32, k: f32| {
            for (f, a) in [(1.2, 0.34), (0.78, 0.4), (0.4, 0.36)] {
                c.haze(x, y, r * f, r * f * 0.78, with_a(col, a * k * night));
            }
        };
        // (a flame's light is paler than the flame)
        let shed = |c: &mut Canvas, n: usize, &(lx, ly, r, col): &(f32, f32, f32, u32)| {
            if !on_screen(lx, ly, r * z * 1.2) {
                return;
            }
            let rr = r * z * (1.0 + (t * 9.0 + n as f32 * 1.7).sin() * 0.03);
            pool(c, lx, ly + 8.0 * z, rr, mix(col, 0xffe4c0ff, 0.2), 0.88);
        };
        let on_ground = ground_lights(lights.len());
        c.additive(true);
        for (n, l) in lights[..on_ground].iter().enumerate() {
            shed(c, n, l);
        }
        // the player's lantern; a ghost carries none, nor does one without a
        // lantern or oil, and they see only as far as eyes grown used to the
        // dark
        if let Some((lx, ly)) = self.lantern_at(z) {
            let rr = LANTERN_R * z * (1.0 + (t * 11.0).sin() * 0.025 + (t * 23.0).sin() * 0.015);
            let col = if self.pl.starlamp {
                0xc4d8ffff
            } else {
                0xffba70ff
            };
            pool(c, lx, ly + 14.0 * z, rr * 1.1, col, 0.85);
        } else {
            let (sx, sy) = self.scr_h(self.ents[0].x, self.ents[0].y, self.ents[0].anim.vz);
            let col = if red { 0xb07c78ff } else { 0x90a0c0ff };
            pool(c, sx, sy - 10.0 * z, 125.0 * z, col, 0.42);
        }
        // what is alive and wild stands a little out of the dark, so that it
        // is seen coming
        for e in self.ents.iter().skip(1) {
            if e.dead || !matches!(e.mon(), Some(d) if !d.domestic) || !self.ent_visible(e) {
                continue;
            }
            let (sx, sy) = self.scr_h(e.x, e.y, e.anim.vz);
            let k = self.ent_size(e).max(0.8) * z;
            if on_screen(sx, sy, 60.0 * k) {
                pool(c, sx, sy - 14.0 * k, 40.0 * k, 0xa8a4b0ff, 0.42);
            }
        }
        c.additive(false);
        // the carriages' headlamps: each a fan of bands along the road
        for (bands, col) in self.beams.borrow().iter() {
            for (poly, a) in bands {
                c.fill(with_a(*col, *a * night));
                c.poly(poly);
            }
        }
        // the roofs stand above it all, and what burns in the street below
        // only just catches them; but what is up in the air lights them too
        let roofs = self.roof_shade.borrow();
        c.fill(with_a(hour, 0.82));
        for h in roofs.iter() {
            c.poly(h);
        }
        c.additive(true);
        for (n, l) in lights.iter().enumerate().skip(on_ground) {
            shed(c, n, l);
        }
        c.additive(false);
        c.chunk_end();
        c.multiply(true);
        c.chunk_draw(id, 0.0, 0.0);
        c.multiply(false);
        // and about each flame itself a small glow in the air, the roofs
        // aside (a wide one is a fog, and hides what the lamp shows)
        let bloom = |c: &mut Canvas, &(lx, ly, r, col): &(f32, f32, f32, u32)| {
            let rr = (r * 0.42).min(40.0) * z;
            if on_screen(lx, ly, rr) {
                c.alpha(0.3 * night);
                c.glow(lx, ly, rr, col);
            }
        };
        let layer = !roofs.is_empty() && self.unroofed_begin(c);
        for l in &lights[..on_ground] {
            bloom(c, l);
        }
        c.alpha(1.0);
        if layer {
            self.unroofed_end(c, &roofs);
        }
        for l in &lights[on_ground..] {
            bloom(c, l);
        }
        c.alpha(1.0);
        // lamplight broken in the water below the lamps at its edge: short
        // bright dashes down the surface, wavering, thinner and fainter
        // further down, as a canal at night shows a lamp
        let glints = self.glints.borrow();
        if !glints.is_empty() {
            c.additive(true);
            let pw = self.pix.max(z);
            for (n, &(gx, gy, len, col, s)) in glints.iter().enumerate() {
                let steps = (len / 3.0).max(3.0) as i32;
                for k in 0..steps {
                    let f = k as f32 / steps as f32;
                    let ph = t * 2.3 + n as f32 * 1.9 + k as f32 * 0.9;
                    let w = (7.0 - 4.5 * f) * z * (0.6 + 0.4 * ph.sin().abs());
                    let x = gx + (ph * 1.3).sin() * 1.5 * z * (0.4 + f);
                    let y = gy + f * len * z;
                    c.fill(with_a(
                        col,
                        0.8 * s * (1.0 - f * 0.85) * (dark / 0.52).min(1.0),
                    ));
                    c.rect(x - w, y, w * 2.0, pw);
                }
            }
            c.additive(false);
        }
        // shafts of light through the dark air, added over it all
        let rays = self.rays.borrow();
        if !rays.is_empty() {
            c.additive(true);
            for (poly, col, a) in rays.iter() {
                c.fill(with_a(*col, (a * dark / 0.52).min(1.0)));
                c.poly(poly);
            }
            c.additive(false);
        }
        c.alpha(1.0);
    }

    /// How hard the wind blows where the player is: how far the trees lean
    /// (screen pixels across per pixel up). A breath on a clear day, more in
    /// rain and snow, hard in a storm; none under the ground or in the Void.
    fn wind(&self) -> f32 {
        use crate::game::sky::Weather;
        let (x, y) = self.ents[0].tile();
        if self.map.below(x, y) || self.map.in_void(x, y) {
            return 0.0;
        }
        let (w, k) = self.weather();
        let blow = match w {
            Weather::Storm => 0.11,
            Weather::Rain => 0.045,
            Weather::Snow => 0.035,
            Weather::Fog => 0.008,
            Weather::Clear => 0.015,
        };
        0.015 + (blow - 0.015) * k
    }

    /// The house the player is in, as it stands on the screen: each room's
    /// floor and walls (none when out of doors).
    fn house_shapes(&self, z: f32) -> Vec<[(f32, f32); 6]> {
        let (px, py) = self.ents[0].tile();
        let Some(at) = self.map.building_at(px, py) else {
            return vec![];
        };
        let home = self.map.house_of(at);
        let mut out = vec![];
        for (bi, b) in self.map.buildings.iter().enumerate() {
            if self.map.house_of(bi) != home {
                continue;
            }
            let base = self.map.surface(b.x, b.y);
            let (x0, y0) = (b.x as f32 - 0.5, b.y as f32 - 0.5);
            let (x1, y1) = (x0 + b.w as f32, y0 + b.h as f32);
            let up = b.storeys() as f32 * STOREY_PX * z;
            let top = self.scr_h(x0, y0, base);
            let right = self.scr_h(x1, y0, base);
            let bottom = self.scr_h(x1, y1, base);
            let left = self.scr_h(x0, y1, base);
            out.push([
                (left.0, left.1 - up),
                (top.0, top.1 - up),
                (right.0, right.1 - up),
                right,
                bottom,
                left,
            ]);
        }
        out
    }

    /// Weather drawn while the player is indoors goes into a layer of its
    /// own, so the house they are in can be cut out of it: the rain and the
    /// mist go on outside the walls, but not in the room. Returns whether a
    /// layer was begun (`outdoors_end` finishes it).
    fn outdoors_begin(&self, c: &mut Canvas, house: &[[(f32, f32); 6]]) -> bool {
        if house.is_empty() {
            return false;
        }
        let id = self.outdoors_id();
        let pix = self.pix.max(0.01);
        let (aw, ah) = ((self.w / pix).ceil() as u32, (self.h / pix).ceil() as u32);
        if aw == 0 || ah == 0 {
            return false;
        }
        c.outline(0, 0.0);
        c.chunk_begin(id, aw, ah);
        c.outline(0, 0.0);
        c.erase(true);
        c.fill(0xffffffff);
        c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        c.erase(false);
        true
    }
    /// A layer for light that falls on the ground and on what stands on
    /// it, not on the roofs above: drawn into, then put down with this
    /// frame's roofs cut out of it (`unroofed_end`).
    pub(super) fn unroofed_begin(&self, c: &mut Canvas) -> bool {
        static LAYER: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        let id = *LAYER.get_or_init(chunk_id);
        let pix = self.pix.max(0.01);
        let (aw, ah) = ((self.w / pix).ceil() as u32, (self.h / pix).ceil() as u32);
        if aw == 0 || ah == 0 {
            return false;
        }
        UNROOFED.with(|u| u.set(id));
        c.outline(0, 0.0);
        c.chunk_begin(id, aw, ah);
        c.outline(0, 0.0);
        c.erase(true);
        c.fill(0xffffffff);
        c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        c.erase(false);
        true
    }
    pub(super) fn unroofed_end(&self, c: &mut Canvas, roofs: &[Vec<(f32, f32)>]) {
        c.alpha(1.0);
        c.erase(true);
        c.fill(0xffffffff);
        for h in roofs {
            c.poly(h);
        }
        c.erase(false);
        c.chunk_end();
        // (its glows add their light, as they would have drawn straight)
        c.additive(true);
        c.chunk_draw(UNROOFED.with(|u| u.get()), 0.0, 0.0);
        c.additive(false);
    }
    fn outdoors_id(&self) -> u32 {
        static LAYER: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *LAYER.get_or_init(chunk_id)
    }
    fn outdoors_end(&self, c: &mut Canvas, house: &[[(f32, f32); 6]]) {
        c.alpha(1.0);
        c.erase(true);
        c.fill(0xffffffff);
        for p in house {
            c.poly(p);
        }
        c.erase(false);
        c.chunk_end();
        c.chunk_draw(self.outdoors_id(), 0.0, 0.0);
    }

    /// Whether the player carries a lit lantern: from dusk till dawn, while
    /// there is oil in it (`game/lamp.rs`).
    pub(crate) fn lantern_lit(&self) -> bool {
        self.lamp_lit()
    }

    /// Where on the screen the player's lantern hangs, if lit: at the left
    /// hand (or the right hip, behind a shield), about knee high.
    pub(super) fn lantern_at(&self, z: f32) -> Option<(f32, f32)> {
        if !self.lantern_lit() {
            return None;
        }
        let e = &self.ents[0];
        // the side it hangs on: the figure's left (its facing turned a
        // quarter), or its right hip when a shield is on the left arm
        let a = (e.anim.vdir as f32 - 2.0) * std::f32::consts::FRAC_PI_4;
        let (fx, fy) = (a.cos(), a.sin());
        let k = if self.pl.shield.is_some() { -0.2 } else { 0.28 };
        let (sx, sy) = self.scr_h(e.x + fy * k, e.y - fx * k, e.anim.vz);
        let lift = self.lantern_lift();
        Some((sx, sy - lift * z))
    }

    /// How high the player's lantern hangs: by the knee, higher in the
    /// saddle, and higher still up on an elephant.
    pub fn lantern_lift(&self) -> f32 {
        match (self.pl.riding, self.on_elephant()) {
            (true, true) => 46.0,
            (true, false) => 30.0,
            _ => 16.0,
        }
    }

    fn draw_sky(&self, c: &mut Canvas, z: f32, t: f32, lights: &[(f32, f32, f32, u32)]) {
        use crate::game::sky::Weather;
        let house = self.house_shapes(z);
        let (w, k) = self.weather();
        let (dark, tint) = self.view_light();
        let fv = self.forest_view;
        let full = |c: &mut Canvas| c.rect(-10.0, -10.0, self.w + 20.0, self.h + 20.0);
        c.outline(0, 0.0);
        // under the trees: green gloom, light coming through in patches
        if fv > 0.02 {
            c.fill(with_a(0x0a1a08ff, 0.42 * fv));
            full(c);
            for i in 0..9 {
                let (a, b) = (h2(i, 21, 5), h2(i, 23, 6));
                let x = a * self.w + (t * 0.15 + i as f32).sin() * 18.0 * z;
                let y = b * self.h + (t * 0.11 + i as f32 * 2.0).cos() * 10.0 * z;
                c.alpha(0.22 * fv * (1.0 - dark));
                c.glow(x, y, (34.0 + 30.0 * a) * z, 0xe8f0a0ff);
            }
            c.alpha(1.0);
        }
        // the shadows of clouds passing over on a fair day (out of doors)
        let shades = self.cloud_shadows(z, t);
        if !shades.is_empty() {
            let layer = self.outdoors_begin(c, &house);
            for &(x, y, rx, ry, a) in &shades {
                c.haze(x, y, rx, ry, with_a(0x141a2aff, a));
            }
            if layer {
                self.outdoors_end(c, &house);
            }
        }
        // grey skies
        let grey = match w {
            Weather::Rain => 0.14,
            Weather::Storm => 0.3,
            Weather::Snow => 0.06,
            Weather::Fog => 0.1,
            Weather::Clear => 0.0,
        } * k;
        // the mist takes the colour of the hour: pale by day, a deep
        // blue-grey after dark (a pale wash under the night makes every lamp's
        // pool a milky disc)
        let night = (dark / 0.52).clamp(0.0, 1.0);
        let fogged = w == Weather::Fog && k > 0.0;
        // (all of it outdoors only: cut out of the house the player is in)
        let layer = (grey > 0.0 || fogged) && self.outdoors_begin(c, &house);
        if grey > 0.0 {
            c.fill(with_a(0x1a2028ff, grey));
            full(c);
        }
        if fogged {
            let bank = mix(0xb4b4acff, 0x3a404cff, night);
            for i in 0..14 {
                let fi = i as f32;
                let fx = (h2(i, 31, 7) * (self.w + 600.0) + t * (4.0 + fi * 0.5))
                    % (self.w + 600.0)
                    - 300.0;
                let fy = h2(i, 37, 8) * self.h;
                // (thin after dark: there it is the lamps that show it, and laid
                // on as by day it hid the very ground)
                let a = 0.2 * (1.0 - 0.82 * night);
                c.haze(fx, fy, 340.0 * z, 100.0 * z, with_a(bank, a * k));
            }
            c.fill(with_a(
                mix(0x9a9a96ff, 0x262a32ff, night),
                (0.18 - 0.12 * night) * k,
            ));
            full(c);
        }
        // the golden hour: a warm light low over the land (out of doors, and
        // only under the open sky)
        let (gold, rose) = if self.below() || self.in_void() {
            (0.0, 0.0)
        } else {
            (self.golden_hour(), self.dawn_rose())
        };
        let layer = if (gold > 0.01 || rose > 0.01) && !layer {
            self.outdoors_begin(c, &house)
        } else {
            layer
        };
        if gold > 0.01 {
            if house.is_empty() {
                // low sun: what it lights goes warm and the blues and
                // greens sink, so the shadows deepen as the light yellows;
                // and a breath of gold haze in the air
                c.multiply(true);
                c.fill(with_a(0xffc890ff, 0.55 * gold));
                full(c);
                c.multiply(false);
                c.fill(with_a(0xe8922eff, 0.05 * gold));
                full(c);
            } else {
                // (seen from a room, the street beyond is drawn in a layer
                // of its own, where nothing lies beneath to tint)
                c.fill(with_a(0xe8922eff, 0.14 * gold));
                full(c);
            }
        }
        // the dawn: rose light before the gold, the same way
        if rose > 0.01 {
            if house.is_empty() {
                c.multiply(true);
                c.fill(with_a(0xffb4b0ff, 0.5 * rose));
                full(c);
                c.multiply(false);
                c.fill(with_a(0xf08a90ff, 0.06 * rose));
                full(c);
            } else {
                c.fill(with_a(0xf08a90ff, 0.12 * rose));
                full(c);
            }
        }
        if layer {
            self.outdoors_end(c, &house);
        }
        // night: dark, the lamps and fires shining through it
        if dark > 0.01 {
            self.night_layer(c, z, t, dark, tint, lights);
            self.fireflies(c, z, t, night, w, k);
            self.moon_on_water(c, z, t, night);
            self.feast_rockets(c, z);
            self.aurora(c, t);
        }
        if k <= 0.0 {
            return;
        }
        let layer = self.outdoors_begin(c, &house);
        // a light behind or under a roof (a window on a house's far side) is
        // hidden by it: no halo in the mist, no glint in the rain
        let roofs = self.roof_shade.borrow();
        // (what is up in the air is hidden by nothing)
        let on_ground = ground_lights(lights.len());
        let shown: Vec<(f32, f32, f32, u32)> = lights
            .iter()
            .enumerate()
            .filter(|&(n, &(lx, ly, _, _))| {
                n >= on_ground || !roofs.iter().any(|h| inside_poly(h, lx, ly))
            })
            .map(|(_, &l)| l)
            .collect();
        drop(roofs);
        let lights = &shown[..];
        // after dark the mist catches the light: a soft halo hangs in the air
        // round every lamp and fire, wider than the pool it throws
        if fogged && night > 0.05 {
            for (n, &(lx, ly, r, col)) in lights.iter().enumerate() {
                let rr = r * z * 1.25;
                if lx < -rr || lx > self.w + rr || ly < -rr || ly > self.h + rr {
                    continue;
                }
                let flick = 1.0 + (t * 7.0 + n as f32 * 1.3).sin() * 0.04;
                let warm = mix(col, 0xfff0d8ff, 0.35);
                c.alpha(0.08 * k * night);
                c.glow(lx, ly - 4.0 * z, rr * flick, warm);
                c.alpha(0.14 * k * night);
                c.glow(lx, ly - 4.0 * z, rr * 0.45 * flick, warm);
            }
            if let Some((lx, ly)) = self.lantern_at(z) {
                c.alpha(0.07 * k * night);
                c.glow(lx, ly, LANTERN_R * z * 0.9, 0xffd9a0ff);
            }
            c.alpha(1.0);
        }
        // what falls from the sky (thinner under the trees)
        let under = 1.0 - 0.6 * fv;
        // by night it is all but lost in the dark, and glints where a lamp
        // or a fire catches it
        let lantern = self.lantern_at(z);
        let lit = |x: f32, y: f32| -> Option<u32> {
            if night < 0.05 {
                return None;
            }
            let near = |lx: f32, ly: f32, r: f32| {
                let (dx, dy) = ((x - lx) / r, (y - ly) / (r * 0.8));
                dx * dx + dy * dy < 1.0
            };
            lights
                .iter()
                .find(|&&(lx, ly, r, _)| near(lx, ly, r * z * 0.8))
                .map(|l| l.3)
                .or_else(|| {
                    lantern
                        .filter(|&(lx, ly)| near(lx, ly, LANTERN_R * z * 0.7))
                        .map(|_| 0xffb050ff)
                })
        };
        match w {
            Weather::Rain | Weather::Storm => {
                let n = ((if w == Weather::Storm { 170.0 } else { 90.0 }) * k * under) as i32;
                // by night the rain is all but lost in the dark, and glints
                // where a lamp or a fire catches it
                let dim = with_a(
                    mix(0x9ab0c8ff, 0x4a5a74ff, night),
                    0.66 * (1.0 - 0.55 * night),
                );
                let pw = self.pix.max(z);
                let mut cur = 0u32;
                for i in 0..n {
                    let (a, b) = (h2(i, 41, 9), h2(i, 43, 10));
                    let sp = 520.0 + b * 200.0;
                    let x = (a * (self.w + 60.0) - t * 90.0).rem_euclid(self.w + 60.0);
                    let y = (b * self.h + t * sp).rem_euclid(self.h + 40.0) - 20.0;
                    let col = match lit(x, y) {
                        Some(lc) => with_a(mix(lc, 0xfff4e0ff, 0.5), 0.75),
                        None => dim,
                    };
                    if col != cur {
                        c.stroke(col, pw);
                        cur = col;
                    }
                    c.line(x, y, x - 4.0 * z, y + 13.0 * z);
                }
                // and where it lands, small rings spreading on the ground
                // and the puddles, each gone in a moment
                let m = (n / 3).max(1);
                for i in 0..m {
                    let speed = 2.2 + h2(i, 61, 14);
                    let ph = t * speed + h2(i, 67, 15);
                    let cycle = ph.floor() as i32;
                    let f = ph.fract();
                    let x = h2(i * 7 + cycle, 71, 16) * self.w;
                    let y = h2(i * 13 + cycle, 73, 17) * self.h;
                    let col = match lit(x, y) {
                        Some(lc) => with_a(mix(lc, 0xfff4e0ff, 0.5), 0.6 * (1.0 - f)),
                        None => with_a(dim, (dim & 255) as f32 / 255.0 * (1.0 - f)),
                    };
                    c.stroke(col, pw);
                    c.ell_s(x, y, (1.0 + 5.0 * f) * z, (0.5 + 2.5 * f) * z);
                }
                // now and then the lightning: a wash of cold light (and by
                // night the dark itself drawn back for the instant of the
                // flash, `night_layer`, so the whole street shows)
                let flash = self.sheet_flash(t);
                if flash > 0.0 {
                    c.fill(with_a(0xe8f0ffff, (0.55 - 0.3 * night) * flash));
                    full(c);
                }
            }
            Weather::Snow => {
                let n = (140.0 * k * under) as i32;
                let dim = with_a(
                    mix(0xf4f8ffff, 0x8a94a8ff, night),
                    0.88 * (1.0 - 0.6 * night),
                );
                let mut cur = 0u32;
                for i in 0..n {
                    let (a, b) = (h2(i, 51, 12), h2(i, 53, 13));
                    let x = (a * self.w + (t * 0.8 + i as f32).sin() * 14.0 * z - t * 12.0)
                        .rem_euclid(self.w);
                    let y = (b * self.h + t * (26.0 + a * 20.0)).rem_euclid(self.h);
                    let r = (1.0 + a * 1.2) * self.pix.max(1.0);
                    let col = match lit(x, y) {
                        Some(lc) => with_a(mix(lc, 0xfff8f0ff, 0.6), 0.9),
                        None => dim,
                    };
                    if col != cur {
                        c.fill(col);
                        cur = col;
                    }
                    c.rect(x, y, r, r);
                }
            }
            _ => {}
        }
        if layer {
            self.outdoors_end(c, &house);
        }
    }
}

/// Dress a dwarf of Karak Dhum: `r` draws from their look seed, and `mine`
/// says they work down in the mines.
/// The Romans: olive-skinned and dark-haired, in tunics of undyed wool or
/// red, the citizens of standing in white togas, the women in a long stola
/// with a palla about the shoulders; the legionaries in red under segmented
/// iron, a crested bronze helm, the red scutum and the gladius; the Emperor
/// in purple and gold.
fn roman_look(l: &mut Look, v: usize, r: &dyn Fn(u32) -> u32) {
    const SKIN: [u32; 4] = [0xd8a880ff, 0xc89870ff, 0xe0b890ff, 0xb88a60ff];
    const HAIR: [u32; 4] = [0x2a1a10ff, 0x3a2414ff, 0x1a1210ff, 0x5a3a1aff];
    const TUNIC: [u32; 6] = [
        0xd8cdb0ff, 0xa83a2aff, 0x6a7a3aff, 0x3a5a8aff, 0xc8a060ff, 0x8a5a3aff,
    ];
    const STOLA: [u32; 5] = [0xb8506aff, 0x5a7aa0ff, 0xd8c080ff, 0x7a4a7aff, 0xe8dcc8ff];
    const TOGA: u32 = 0xece4d0ff;
    let pick = |k: u32, a: &[u32]| a[(r(k) % a.len() as u32) as usize];
    l.skin = pick(1, &SKIN);
    l.hair = pick(3, &HAIR);
    l.long_hair = l.female;
    l.turban = 0;
    l.sash = 0;
    l.hat = 0;
    l.hood = 0;
    l.helm = 0;
    l.furs = 0;
    l.beard = 0;
    l.metal_body = false;
    l.skirt = false;
    l.robe = false;
    l.basket = false;
    l.boots = 0x6a4a2aff;
    l.weapon = Weapon::None;
    l.shield = 0;
    if l.female {
        l.robe = true;
        l.body = pick(8, &STOLA);
        l.legs = l.body;
        l.sash = pick(9, &STOLA);
        if r(10) % 3 == 0 {
            // the palla drawn over the head
            l.hood = l.sash;
            l.long_hair = false;
        }
    } else if r(10) % 3 == 0 {
        // a citizen in his toga
        l.robe = true;
        l.body = TOGA;
        l.legs = TOGA;
        l.sash = TOGA;
    } else {
        l.body = pick(8, &TUNIC);
        l.legs = l.skin;
    }
    match v {
        V_GUARD => {
            l.female = false;
            l.long_hair = false;
            l.robe = false;
            l.hood = 0;
            l.body = 0x8a8e94ff;
            l.metal_body = true;
            l.skirt = true;
            l.legs = l.skin;
            l.helm = if r(4) % 2 == 0 {
                0xb8964aff
            } else {
                0x9a9ea4ff
            };
            l.crest = 0xb8201aff;
            l.shield = 0xa81e14ff;
            l.sash = 0xa82a1aff;
            l.weapon = Weapon::Sword;
            l.boots = 0x5a3a20ff;
            l.bulk = 10;
        }
        V_RAJA => {
            l.female = false;
            l.long_hair = false;
            l.robe = true;
            l.hood = 0;
            l.body = 0x5a1a5aff;
            l.legs = l.body;
            l.sash = 0xd8b040ff;
            l.hair = 0x3a2414ff;
            l.weapon = Weapon::Sword;
            l.scale = 104;
        }
        V_SMITH => {
            l.female = false;
            l.robe = false;
            l.hood = 0;
            l.body = 0x6a5040ff;
            l.legs = l.skin;
            l.bulk = 18;
        }
        V_MAGE | V_HEALER => {
            // the augur and the priest: white, the head veiled
            l.robe = true;
            l.body = TOGA;
            l.legs = TOGA;
            l.hood = TOGA;
            l.sash = if v == V_HEALER {
                0x8a1a2aff
            } else {
                0x5a3a6aff
            };
            l.long_hair = false;
            if v == V_MAGE {
                l.weapon = Weapon::Staff;
            }
        }
        V_BANKER => {
            l.robe = true;
            l.body = TOGA;
            l.legs = TOGA;
            l.sash = 0x6a2a5aff;
        }
        V_BARKEEP => {
            l.bulk = 17;
        }
        _ => {}
    }
}

/// The people of Velaquara (`world/vela.rs`): every shade of skin the
/// sea has brought to the city; the men in white and pastel linen, now and
/// then a straw hat, the women in bright cotton, a scarf tied over the hair;
/// the City Watch in white with blue sashes and cutlasses; the Governor in
/// white and gold. All of it from `o`, one of a dozen outfits.
fn vela_look(l: &mut Look, v: usize, o: u32) {
    const SKIN: [u32; 6] = [
        0x5a3a26ff, 0x8a5a3aff, 0xb07850ff, 0xd09a74ff, 0x6e4630ff, 0xe0b090ff,
    ];
    const HAIR: [u32; 4] = [0x14100cff, 0x2a1a10ff, 0x3a2414ff, 0x1e1410ff];
    const LINEN: [u32; 6] = [
        0xece6d8ff, 0xe8d8b0ff, 0xb8d0e0ff, 0xe8c0b0ff, 0xc8e0c0ff, 0xf0e8c8ff,
    ];
    const BRIGHT: [u32; 6] = [
        0xd8401eff, 0xe8a81aff, 0x1a8a8aff, 0xb02a6aff, 0x2a6ac0ff, 0x3a9a3aff,
    ];
    const SCARF: [u32; 4] = [0xe8c82aff, 0xc8281eff, 0x2a8ab0ff, 0xf0ece0ff];
    let q = |k: u32| (o.wrapping_mul(0x9e37_79b9).rotate_left(k * 5) >> 8) % 1000;
    let pick = |k: u32, a: &[u32]| a[(q(k) % a.len() as u32) as usize];
    l.female = o % 2 == 0;
    l.skin = pick(1, &SKIN);
    l.hair = pick(3, &HAIR);
    l.long_hair = l.female;
    l.turban = 0;
    l.sash = 0;
    l.hat = 0;
    l.hood = 0;
    l.helm = 0;
    l.furs = 0;
    l.beard = 0;
    l.metal_body = false;
    l.skirt = false;
    l.robe = false;
    l.basket = false;
    l.lantern = false;
    l.boots = 0x4a3020ff;
    l.weapon = Weapon::None;
    l.shield = 0;
    l.bulk = (q(6) % 14) as u8;
    l.scale = 95 + (q(7) % 8) as u16;
    if l.female {
        l.robe = true;
        l.body = BRIGHT[(o / 2) as usize % BRIGHT.len()];
        l.legs = l.body;
        l.sash = pick(9, &LINEN);
        if q(10) % 3 == 0 {
            l.hood = pick(11, &SCARF);
            l.long_hair = false;
        }
        l.basket = q(12) % 4 == 0;
    } else {
        l.body = LINEN[(o / 2) as usize % LINEN.len()];
        l.legs = [0xe8e0d0ff, 0x3a3a44ff, 0x6a5a48ff][(q(9) % 3) as usize];
        if q(10) % 3 == 0 {
            l.hat = 0xd8c080ff;
        }
        if q(11) % 3 == 0 {
            l.beard = l.hair;
        }
    }
    match v {
        V_GUARD => {
            l.female = false;
            l.long_hair = false;
            l.robe = false;
            l.hood = 0;
            l.basket = false;
            l.body = 0xeae6dcff;
            l.legs = 0xeae6dcff;
            l.sash = 0x1e3a8aff;
            l.hat = 0x1e2a5aff;
            l.weapon = Weapon::Sword;
            l.boots = 0x1a1410ff;
            l.bulk = 10;
        }
        V_RAJA => {
            l.robe = true;
            l.basket = false;
            l.hood = 0;
            l.body = 0xf4f0e4ff;
            l.legs = l.body;
            l.sash = 0xd8b040ff;
            l.hat = if l.female { 0 } else { 0xf0ece0ff };
            l.scale = 104;
        }
        V_SMITH => {
            l.female = false;
            l.long_hair = false;
            l.robe = false;
            l.hat = 0;
            l.body = 0x5a4a3aff;
            l.legs = 0x3a3028ff;
            l.bulk = 18;
        }
        V_MAGE => {
            l.robe = true;
            l.basket = false;
            l.body = 0x3a1a4aff;
            l.legs = l.body;
            l.hood = 0x2a1238ff;
            l.long_hair = false;
            l.sash = 0xd8a82aff;
            l.weapon = Weapon::Staff;
        }
        V_HEALER => {
            l.robe = true;
            l.basket = false;
            l.body = 0xf0ece4ff;
            l.legs = l.body;
            l.hood = 0x2a7a9aff;
            l.long_hair = false;
            l.sash = 0x2a7a9aff;
        }
        V_BANKER => {
            l.female = false;
            l.long_hair = false;
            l.robe = false;
            l.body = 0x2a2a30ff;
            l.legs = 0x2a2a30ff;
            l.hat = 0x1a1a1eff;
            l.sash = 0xb8963aff;
        }
        V_BARKEEP => {
            l.bulk = 20;
            l.basket = false;
        }
        V_STALL | V_PROV => {
            l.basket = false;
            l.sash = 0xe8e0d0ff;
        }
        // the powder-master: a scorched leather coat and apron, a broad
        // hat, grey in the beard
        V_POWDER => {
            l.female = false;
            l.long_hair = false;
            l.robe = false;
            l.basket = false;
            l.hood = 0;
            l.body = 0x4a3426ff;
            l.legs = 0x2a2420ff;
            l.sash = 0x1e1a18ff;
            l.hat = 0x2a2018ff;
            l.boots = 0x1a1410ff;
            l.hair = 0x8a8478ff;
            l.beard = 0x8a8478ff;
            l.bulk = 14;
        }
        _ => {}
    }
}

/// The people of China: black-haired, the men's hair up in a knot, in long
/// robes crossed at the breast and sashed, the field hands in blue cotton
/// under straw hats; the Imperial Guard in red lamellar with halberds; the
/// monks shaven in brown and saffron; the Son of Heaven in yellow.
fn chinese_look(l: &mut Look, v: usize, r: &dyn Fn(u32) -> u32) {
    const SKIN: [u32; 4] = [0xe8c8a0ff, 0xd8b088ff, 0xf0d0b0ff, 0xc8a078ff];
    const ROBE: [u32; 6] = [
        0x3a5a8aff, 0x8a2a2aff, 0x4a7a5aff, 0xd8c8a0ff, 0x5a3a6aff, 0xe8e0d0ff,
    ];
    const SASH: [u32; 4] = [0x2a2a3aff, 0xc8a040ff, 0x8a1a1aff, 0x3a6a5aff];
    let pick = |k: u32, a: &[u32]| a[(r(k) % a.len() as u32) as usize];
    l.skin = pick(1, &SKIN);
    l.hair = 0x141018ff;
    l.long_hair = l.female;
    l.topknot = true;
    l.turban = 0;
    l.hat = 0;
    l.hood = 0;
    l.helm = 0;
    l.furs = 0;
    l.beard = 0;
    l.metal_body = false;
    l.skirt = false;
    l.basket = false;
    l.boots = 0x1e1a18ff;
    l.weapon = Weapon::None;
    l.shield = 0;
    l.robe = true;
    l.body = pick(8, &ROBE);
    l.legs = l.body;
    l.sash = pick(9, &SASH);
    if !l.female && r(10) % 3 == 0 {
        // a field hand or a porter: blue cotton, a straw hat
        l.robe = false;
        l.body = 0x4a5a72ff;
        l.legs = 0x2e3440ff;
        l.sash = 0;
        l.douli = 0xc8a868ff;
    }
    match v {
        V_GUARD => {
            l.female = false;
            l.long_hair = false;
            l.robe = false;
            l.douli = 0;
            l.body = 0x8a2a1aff;
            l.metal_body = true;
            l.skirt = true;
            l.legs = 0x2a2a30ff;
            l.helm = 0x6a6058ff;
            l.crest = 0xc8201aff;
            l.sash = 0x2a2a30ff;
            l.weapon = Weapon::Halberd;
            l.boots = 0x1e1a18ff;
            l.bulk = 8;
        }
        V_RAJA => {
            l.female = false;
            l.long_hair = false;
            l.robe = true;
            l.douli = 0;
            l.body = 0xd8b02aff;
            l.legs = l.body;
            l.sash = 0x9a1a1aff;
            l.scale = 104;
        }
        V_SMITH => {
            l.female = false;
            l.robe = false;
            l.douli = 0;
            l.body = 0x4a4a52ff;
            l.legs = 0x2a2a30ff;
            l.sash = 0;
            l.bulk = 18;
        }
        V_MAGE => {
            // the Taoist: black robe, white collar, a staff
            l.robe = true;
            l.douli = 0;
            l.body = 0x22222eff;
            l.legs = l.body;
            l.sash = 0xe8e0d0ff;
            l.weapon = Weapon::Staff;
            l.beard = 0xd8d4ccff;
            l.hair = 0xd8d4ccff;
        }
        V_HEALER => {
            // a monk: shaven, brown under a saffron robe over one shoulder
            l.female = false;
            l.robe = true;
            l.douli = 0;
            l.body = 0x7a5a32ff;
            l.legs = l.body;
            l.sash = 0xc8681aff;
            l.hair = 0;
            l.topknot = false;
            l.long_hair = false;
        }
        V_BANKER => {
            l.robe = true;
            l.douli = 0;
            l.body = 0x2a4a3aff;
            l.legs = l.body;
            l.sash = 0xc8a040ff;
        }
        V_BARKEEP => {
            l.douli = 0;
            l.bulk = 17;
        }
        _ => {}
    }
}

fn dwarf_look(l: &mut Look, v: usize, r: &dyn Fn(u32) -> u32, mine: bool) {
    const SKIN: [u32; 4] = [0xd8a080ff, 0xc89070ff, 0xe0b090ff, 0xb87a58ff];
    const BEARD: [u32; 7] = [
        0x6a3a1aff, 0x3a2a1aff, 0x8a8680ff, 0xa8501eff, 0x1a1612ff, 0x7a5a2aff, 0xc8c4bcff,
    ];
    const WOOL: [u32; 6] = [
        0x5a3a2aff, 0x4a4a52ff, 0x6a2a20ff, 0x3a4a5aff, 0x5a5030ff, 0x2e3a2eff,
    ];
    let pick = |k: u32, a: &[u32]| a[(r(k) % a.len() as u32) as usize];
    l.scale = 76 + (r(7) % 7) as u16;
    l.bulk = 22 + (r(6) % 6) as u8;
    l.hunch = 0;
    l.skin = pick(1, &SKIN);
    l.hair = pick(3, &BEARD);
    l.beard = if l.female { 0 } else { l.hair };
    l.long_hair = l.female;
    l.robe = false;
    l.ears = false;
    l.turban = 0;
    l.sash = 0;
    l.basket = false;
    l.hat = 0;
    l.hood = 0;
    l.helm = 0;
    l.furs = 0;
    l.metal_body = false;
    l.skirt = false;
    l.body = pick(8, &WOOL);
    l.legs = shade(pick(2, &WOOL), 0.7);
    l.boots = [0x2a1e14ff, 0x3a2a1aff, 0x1e1a18ff][(r(5) % 3) as usize];
    l.weapon = Weapon::None;
    l.shield = 0;
    match v {
        V_GUARD => {
            // the gatewardens: mail to the knee, a steel cap, axe and a
            // round shield bossed in bronze
            l.female = false;
            l.long_hair = false;
            l.beard = l.hair;
            l.metal_body = true;
            l.skirt = true;
            l.body = 0x7a8088ff;
            l.helm = 0x9aa0a8ff;
            l.legs = 0x5a5e66ff;
            l.weapon = Weapon::Axe;
            l.shield = 0x8a5a2aff;
            l.scale = 82;
        }
        V_THANE => {
            // the King: a long crimson robe, a gilt crown-helm, a white
            // beard to the belt and his war-hammer at hand
            l.female = false;
            l.long_hair = false;
            l.hair = 0xd8d4ccff;
            l.beard = l.hair;
            l.robe = true;
            l.body = 0x7a1a1aff;
            l.legs = l.body;
            l.helm = 0xd8b040ff;
            l.furs = 0x4a3a2aff;
            l.weapon = Weapon::Mace;
            l.scale = 84;
        }
        V_SMITH => {
            // bare-armed in a leather apron, hammer in hand
            l.body = 0x4a3020ff;
            l.bulk = 28;
            l.weapon = Weapon::Mace;
        }
        V_MAGE => {
            // the runecaster: a hooded robe of deep blue and a staff
            l.robe = true;
            l.body = 0x24305aff;
            l.legs = l.body;
            l.hood = 0x1e2648ff;
            l.weapon = Weapon::Staff;
        }
        V_HEALER => {
            l.robe = true;
            l.body = 0x6a6a5aff;
            l.legs = l.body;
            l.hair = 0xb0aca4ff;
            l.beard = if l.female { 0 } else { l.hair };
        }
        V_BARKEEP => {
            l.bulk = 30;
            l.body = 0x7a5a3aff;
        }
        _ => {
            // miners with picks and hoods, smiths at the forge with
            // hammers, the rest about their business
            if mine || r(9).is_multiple_of(4) {
                l.weapon = Weapon::Pick;
                l.hood = shade(l.body, 0.75);
                l.long_hair = false;
            } else if r(9) % 4 == 1 {
                l.weapon = Weapon::Mace;
                l.body = 0x4a3020ff;
            } else if r(9) % 4 == 2 && !l.female {
                // an elder, grey to the belt
                l.hair = 0xc8c4bcff;
                l.beard = l.hair;
                l.hunch = 10;
            }
        }
    }
}

/// A giant panda: white, its legs, shoulders, ears and eye patches black.
/// A walking tree (`bake/treefolk.rs`): one of a few shapes by its `look`,
/// its crown in the season's leaves (bare in the winter).
pub fn walking_tree_look(look: u32, season: Option<u8>) -> Look {
    let mut l = Look::creature(bake::Body::Tree, 0x4a3524ff, 185);
    l.hair = match season {
        Some(0) => 0x426826ff,
        Some(2) => 0xa85a1aff,
        Some(3) => 0,
        _ => 0x2e4520ff,
    };
    l.beard = 0x4e6a28ff;
    l.bulk = (look % bake::treefolk::SHAPES as u32) as u8;
    l
}

pub fn panda_look() -> Look {
    let mut l = Look::creature(bake::Body::Panda, 0xe8e4dcff, 100);
    l.body = 0x1e1c1cff;
    l
}

/// The elephants of a herd (`game/elephant.rs`, its kind in the low bits
/// of `seed`): a tusked bull, a cow, or a calf, a cow drawn small.
pub fn elephant_look(seed: u32) -> Look {
    let kind = crate::game::elephant::kind_of(seed);
    let scale = if kind == crate::game::elephant::CALF {
        58
    } else {
        100
    };
    let mut l = Look::creature(bake::Body::Elephant, 0x5e5954ff, scale);
    l.body = 0x48433fff;
    l.legs = bake::ELEPHANT_MUD;
    l.patch = bake::ELEPHANT_FRECKLE;
    l.tusks = kind == crate::game::elephant::BULL;
    l
}

/// A mammoth of the Bonemarch that somebody keeps (`game/mammoth.rs`): a
/// grown one, or a calf.
pub fn mammoth_look(calf: bool) -> Look {
    let mut l = Look::creature(
        bake::Body::Elephant,
        0x74482cff,
        if calf { 56 } else { 104 },
    );
    l.body = 0x5c3820ff;
    l.legs = 0x5c3820ff;
    l.mane = if calf { 0x9c6438ff } else { MAMMOTH_COAT };
    l.patch = l.mane;
    l.tusks = !calf;
    l
}
pub const MAMMOTH_COAT: u32 = 0x7c4c2cff;

/// the jungle's tiger: a great striped cat, low and long
pub fn tiger_look() -> Look {
    let mut t = Look::creature(bake::Body::Tiger, 0xc8681cff, 128);
    t.stripes = 0x140c08ff;
    t
}

/// The beasts of the streets, each in one of a few coats picked by `seed`
/// (a monkey's: 0 and 1 are macaques, 2 and 3 langurs).
pub fn street_look(id: &str, seed: u32) -> Option<Look> {
    use bake::Body;
    let k = seed as usize;
    let l = match id {
        "hen" => {
            // body, wings and tail, neck: brown, white, speckled grey, black
            const COATS: [(u32, u32, u32); 4] = [
                (0xb0682aff, 0x8a4a1cff, 0xc87a3aff),
                (0xeae6dcff, 0xdedad0ff, 0xf0ece4ff),
                (0x9a968eff, 0x6e6a64ff, 0xb8b4aaff),
                (0x2a2626ff, 0x1a2430ff, 0x3a3434ff),
            ];
            let (b, w, n) = COATS[k % 4];
            let mut l = Look::creature(Body::Bird, b, 175);
            l.body = w;
            l.legs = n;
            l.horns = 0xc8281eff;
            l
        }
        "camel" => {
            // sand, pale, dun, dark brown; every other one in its
            // saddle-cloth
            const COATS: [u32; 4] = [0xc49a64ff, 0xd8c09aff, 0xa87c4eff, 0x7a5636ff];
            let mut l = Look::creature(Body::Camel, COATS[k % 4], 100);
            l.tack = (k % 2) as u8;
            l
        }
        "sheep" => {
            // fleece and face: white with a black face, all cream, brown
            const COATS: [(u32, u32); 4] = [
                (0xe6e0d0ff, 0x24201eff),
                (0xe0d8c4ff, 0),
                (0xd8d0bcff, 0x3a2e28ff),
                (0x7a5a3eff, 0x3a2a22ff),
            ];
            let (c, f) = COATS[k % 4];
            let mut l = Look::creature(Body::Sheep, c, 100);
            l.patch = f;
            l
        }
        // the cattle of the north: no hump, black and white or red and white
        // or plain brown
        "northcow" => {
            const COATS: [(u32, u32); 4] = [
                (0xe8e4dcff, 0x1e1c1cff),
                (0xe8e4dcff, 0x8a3a1eff),
                (0x7a4a2aff, 0),
                (0x2a2626ff, 0xe8e4dcff),
            ];
            let (c, p) = COATS[k % 4];
            let mut l = Look::creature(Body::Cow, c, 100);
            l.patch = p;
            l.hunch = 1;
            l
        }
        "pigeon" => {
            // body, wings, neck: blue-bar grey, purple-necked, white, brown
            const COATS: [(u32, u32, u32); 4] = [
                (0x86889aff, 0xa2a4b0ff, 0x4e7a6eff),
                (0x7e8092ff, 0x9a9caaff, 0x6e5a86ff),
                (0xe2e0daff, 0xeceae4ff, 0xd0d4c8ff),
                (0x7a5e50ff, 0x957666ff, 0x5a6a5aff),
            ];
            let (b, w, n) = COATS[k % 4];
            let mut l = Look::creature(Body::Bird, b, 150);
            l.body = w;
            l.legs = n;
            l
        }
        "dog" => {
            // coat, markings, pricked ears: the tan pariah, black and tan,
            // brown and white, grey
            const COATS: [(u32, u32, bool); 4] = [
                (0xb4844eff, 0xe6d8bcff, true),
                (0x2e2a28ff, 0xb88a58ff, true),
                (0x6a4a30ff, 0xe0d8c8ff, false),
                (0x8e8880ff, 0, false),
            ];
            let (c, p, ears) = COATS[k % 4];
            let mut l = Look::creature(Body::Dog, c, 108);
            l.patch = p;
            l.ears = ears;
            l
        }
        "cat" => {
            // ginger tabby, grey tabby, black, cream
            const COATS: [(u32, u32); 4] = [
                (0xc4783aff, 0x8a4a1cff),
                (0x8a8884ff, 0x3e3c3aff),
                (0x1e1c1cff, 0),
                (0xe0d4bcff, 0),
            ];
            let (c, st) = COATS[k % 4];
            let mut l = Look::creature(Body::Cat, c, 125);
            l.stripes = st;
            l
        }
        "cow" => {
            // white, grey and red zebu; one with its horns painted
            const COATS: [(u32, u32); 4] = [
                (0xe2ddd2ff, 0),
                (0xa8a298ff, 0),
                (0x8e5430ff, 0),
                (0xe2ddd2ff, 0xa83020ff),
            ];
            let (c, h) = COATS[k % 4];
            let mut l = Look::creature(Body::Cow, c, 100);
            l.horns = h;
            l
        }
        // Velaquara's macaws: scarlet with blue wings, blue and gold, green
        // with a gold breast, the great hyacinth blue (body, wings, neck)
        "parrot" => {
            const COATS: [(u32, u32, u32); 4] = [
                (0xc8281eff, 0x2a4ab0ff, 0xd83a1eff),
                (0x2a6ac8ff, 0x2456a8ff, 0xe8b82aff),
                (0x3a9a32ff, 0x2a7a8aff, 0xd8c83aff),
                (0x3a3a9aff, 0x2e2e86ff, 0x4a4aaaff),
            ];
            let (b, w, n) = COATS[k % 4];
            let mut l = Look::creature(Body::Bird, b, 150);
            l.body = w;
            l.legs = n;
            l
        }
        // a capybara: a barrel of russet fur on short legs, blunt-nosed
        "capybara" => {
            const COATS: [u32; 3] = [0x8a6440ff, 0x7a5a3eff, 0x9a7048ff];
            Look::creature(Body::Pig, COATS[k % 3], 100)
        }
        "pig" => {
            // pink, black, pink with black spots
            const COATS: [(u32, u32); 3] =
                [(0xd8a090ff, 0), (0x34302eff, 0), (0xd8a090ff, 0x34302eff)];
            let (c, p) = COATS[k % 3];
            let mut l = Look::creature(Body::Pig, c, 100);
            l.patch = p;
            l
        }
        "monkey" => {
            // fur, belly, face, hands and feet, long tail: rhesus macaques
            // brown and greyer, Hanuman langurs buff and grey
            const COATS: [(u32, u32, u32, u32, bool); 4] = [
                (0x8e6a44ff, 0xb89870ff, 0xd88878ff, 0x6a5048ff, false),
                (0x8a7c62ff, 0xb0a488ff, 0xc87a6cff, 0x5e504aff, false),
                (0xc4baa6ff, 0xe0d8c8ff, 0x24201eff, 0x2a2624ff, true),
                (0xa29c92ff, 0xc8c2b6ff, 0x1e1a1aff, 0x242020ff, true),
            ];
            let (c, b, f, h, long) = COATS[k % 4];
            let mut l = Look::creature(Body::Monkey, c, 120);
            l.body = b;
            l.patch = f;
            l.legs = h;
            l.long_hair = long;
            l
        }
        _ => return None,
    };
    Some(l)
}

/// A deep one's look: hunched, scaled and grey-green, with gill-fins for
/// ears, pale bulging eyes and a spear.
fn deep_one(l: &mut Look) {
    l.skin = 0x5e7e6cff;
    l.body = 0x4a6a5aff;
    l.legs = 0x4a6a5aff;
    l.boots = 0x3e5a4cff;
    l.eyes = 0xd8e8a0ff;
    l.ears = true;
    l.hunch = 28;
    l.bulk = 12;
    l.weapon = Weapon::Halberd;
    l.skirt = true;
    l.furs = 0x3a4a30ff;
    l.hair = 0;
    l.hat = 0;
    l.hood = 0;
    l.female = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifted_commands_keep_their_shape() {
        let mut s = Canvas::default();
        s.fill(0x112233ff);
        s.poly(&[(10.0, 20.0), (30.0, 20.0), (20.0, 40.0)]);
        s.stroke(0x445566ff, 2.0);
        s.line(5.0, 6.0, 7.0, 8.0);
        s.text(50.0, 60.0, 8.0, 0, "Hi", 0);
        let (x0, y0, x1, y1) = s.bounds().unwrap();
        assert!(x0 <= 3.0 && y0 <= 4.0 && x1 >= 30.0 && y1 >= 60.0);
        let mut c = Canvas::default();
        c.text(0.0, 0.0, 8.0, 0, "Yo", 0);
        let n = c.cmd.len();
        c.append_shifted(&s, -10.0, 100.0);
        assert_eq!(c.cmd.len(), n + s.cmd.len());
        let g = |k: usize| f32::from_bits(c.cmd[k]);
        // the triangle's first point, moved
        assert_eq!((g(n + 4), g(n + 5)), (0.0, 120.0));
        // the text's string still found
        let t = n + s.cmd.iter().position(|&w| w == 8).unwrap();
        let (off, len) = (c.cmd[t + 5] as usize, c.cmd[t + 6] as usize);
        assert_eq!(&c.strs[off..off + len], b"Hi");
        assert!(Canvas::default().bounds().is_none());
    }

    #[test]
    fn roofs_come_from_the_cache() {
        let mut g = Game::new(1997);
        g.w = 390.0;
        g.h = 650.0;
        g.pix = 4.0 / 3.0;
        g.apply_zoom();
        g.create("R", false, 0, "warrior", [0, 0, 0]);
        g.snap_camera();
        let mut live = 0;
        for f in 0..30 {
            g.render();
            if f == 0 {
                live = g.cmds.cmd.len();
            }
        }
        let cached = g.cmds.cmd.len();
        assert!(
            !g.ground.roofs.borrow().map.is_empty(),
            "no roof was cached"
        );
        assert!(cached * 3 < live, "draw buffer {live} -> {cached}");
    }
}
#[cfg(test)]
mod roof_tests {
    use super::*;

    /// Walking about the town with the ground and roofs cached as the page
    /// keeps them, no roof is ever put down from a canvas the page hasn't
    /// been told to make.
    #[test]
    fn roofs_are_never_put_down_from_missing_canvases() {
        let mut g = Game::new(1997);
        g.w = 390.0;
        g.h = 650.0;
        g.pix = 4.0 / 3.0;
        g.apply_zoom();
        g.create("R", false, 0, "warrior", [0, 0, 0]);
        g.ground.enabled = true;
        g.snap_camera();
        let mut have: std::collections::HashSet<u32> = Default::default();
        let mut rng = 7u32;
        let mut bad = 0;
        let mut veiled_frames = 0;
        for f in 0..6000 {
            if g.ents[0].path.is_empty() {
                rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
                let tx = 64 + (rng >> 8) as i32 % 34;
                let ty = 60 + (rng >> 16) as i32 % 44;
                g.walk_to(tx, ty, 0);
            }
            g.update(1.0 / 30.0);
            g.render();
            let u = &g.cmds.cmd;
            let mut i = 0;
            let mut v = false;
            while i < u.len() {
                let op = u[i];
                match op {
                    16 => {
                        have.insert(u[i + 1]);
                    }
                    19 => {
                        have.remove(&u[i + 1]);
                    }
                    18 => {
                        if !have.contains(&u[i + 1]) {
                            bad += 1;
                            if bad < 10 {
                                eprintln!(
                                    "frame {f}: chunk {} drawn, never made (player at {:?})",
                                    u[i + 1],
                                    g.ents[0].tile()
                                );
                            }
                        }
                    }
                    24 => v = true,
                    _ => {}
                }
                i += 1 + op_len(op, u.get(i + 1).copied().unwrap_or(0));
            }
            veiled_frames += v as usize;
        }
        assert!(veiled_frames > 0, "never behind anything");
        assert_eq!(bad, 0);
    }

    /// Every house whose roof would show on screen has it drawn, even one
    /// whose front corner lies below the bottom of the screen.
    #[test]
    fn roofs_on_screen_are_drawn() {
        let mut g = Game::new(1997);
        g.w = 390.0;
        g.h = 650.0;
        g.pix = 4.0 / 3.0;
        g.apply_zoom();
        g.create("R", false, 0, "warrior", [0, 0, 0]);
        g.ground.enabled = false;
        g.ground.roof_cache = false;
        let mut missing = 0;
        for &(x, y) in &[
            (80, 60),
            (80, 64),
            (75, 70),
            (90, 74),
            (70, 90),
            (85, 95),
            (66, 58),
            (95, 62),
        ] {
            g.ents[0].x = x as f32;
            g.ents[0].y = y as f32;
            g.ents[0].path.clear();
            g.snap_camera();
            ROOFS_DRAWN.with(|r| r.borrow_mut().clear());
            g.render();
            let drawn = ROOFS_DRAWN.with(|r| r.borrow().clone());
            for bi in 0..g.map.buildings.len() {
                let b = &g.map.buildings[bi];
                let mut one = Canvas {
                    ink: g.cmds.ink,
                    ..Default::default()
                };
                g.roof(&mut one, b, g.zoom);
                let Some((x0, y0, x1, y1)) = super::see::span_bounds_pub(&one.cmd) else {
                    continue;
                };
                // on screen, with some to spare
                if x1 < 0.0 || x0 > g.w || y1 < 20.0 || y0 > g.h - 20.0 {
                    continue;
                }
                let found = drawn.contains(&(b.x, b.y));
                if !found {
                    missing += 1;
                    eprintln!("at {x},{y}: roof of house {},{} {}x{} on screen ({x0:.0},{y0:.0})-({x1:.0},{y1:.0}) not drawn", b.x, b.y, b.w, b.h);
                }
            }
        }
        assert_eq!(missing, 0);
    }
}
