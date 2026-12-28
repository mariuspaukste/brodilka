//! Toolbar and inventory icons, modelled and lit like everything else in the
//! world, then cropped and centred into small square cells.

use super::*;

pub const ICON: usize = 48;

/// Icons in sheet order. The first twelve are fixed for the toolbar and HUD
/// (the toolbar's buttons in order, then the gold).
pub const ICONS: &[&str] = &[
    "war",
    "status",
    "pack",
    "skills",
    "spells",
    "last",
    "bandage",
    "potion",
    "log",
    "help",
    "lamp",
    "gold",
    "dagger",
    "katana",
    "broadsword",
    "longsword",
    "hatchet",
    "mace",
    "warhammer",
    "pickaxe",
    "smithhammer",
    "fishingpole",
    "robe",
    "leather",
    "ringmail",
    "chainmail",
    "platemail",
    "buckler",
    "heater",
    "fish",
    "ore",
    "ingot",
    "logs",
    "ruby",
    "sapphire",
    "diamond",
    "bp",
    "bm",
    "ga",
    "gi",
    "mr",
    "ns",
    "ss",
    "sa",
    "scroll",
    "spellbook",
    "healpotion",
    "ale",
    "bread",
    "horse",
    "lantern",
    "oil",
    "shroud",
    "bow",
    "longbow",
    "arrow",
    "tmap",
    "cookedfish",
    "deed",
    "manapotion",
    "nightsight",
    "mortar",
    "rune",
    "fletchkit",
    "silverore",
    "goldore",
    "mythrilore",
    "silver",
    "mythril",
    "mythrilsword",
    "mythrilmail",
    "wine",
    "ivory",
    "explopotion",
    "powderkeg",
    "torch",
    "bucket",
    "silk",
    "porcelain",
    "tea",
    "mooncake",
    "jian",
    "pearl",
    "coconut",
    "trident",
    "moonpetal",
    "waybread",
    "rosetea",
    "starglass",
    "moonblade",
    "starcloak",
    "hairflower",
    "emberspice",
    "moonsilver",
    "dwarfclock",
    "furs",
    "whaleoil",
    "amber",
    "golddust",
    "gingerbread",
    "mask",
    "goblet",
    "salt",
    "pepper",
    "cotton",
    "frankincense",
    "oliveoil",
    "amphora",
    "greataxe",
    "furmantle",
    "redpot",
    "drinkhorn",
    "curepotion",
    "poisonpotion",
    "greaterheal",
    "strength",
    "swiftness",
    "stoneskin",
    "unseen",
    "silvertongue",
    "foresight",
    "herbs",
];

pub fn icon_index(id: &str) -> Option<usize> {
    let id = if id.starts_with("scroll_") {
        "scroll"
    } else if id.starts_with("horse_") {
        "horse"
    } else {
        id
    };
    ICONS.iter().position(|&n| n == id)
}

const R2: f32 = std::f32::consts::FRAC_1_SQRT_2;
const STEEL: u32 = 0xb8bcc4ff;
const IRON: u32 = 0x5a5e66ff;
const WOOD: u32 = 0x6a4628ff;
const LEATHER: u32 = 0x7a5030ff;
const GOLD: u32 = 0xd8b050ff;

/// a point in the picture plane: h to the right, v up, d towards the viewer
fn ip(h: f32, v: f32, d: f32) -> V3 {
    [(h + d) * R2, (d - h) * R2, v]
}

struct Ic {
    p: Vec<Prim>,
    b: Vec<BoxP>,
}
impl Ic {
    fn seg(&mut self, a: (f32, f32), b: (f32, f32), ra: f32, rb: f32, col: u32, mat: Mat) {
        prim(
            &mut self.p,
            ip(a.0, a.1, 0.0),
            ip(b.0, b.1, 0.0),
            ra,
            rb,
            col,
            mat,
        );
    }
    fn seg3(&mut self, a: V3, b: V3, ra: f32, rb: f32, col: u32, mat: Mat) {
        prim(
            &mut self.p,
            ip(a[0], a[1], a[2]),
            ip(b[0], b[1], b[2]),
            ra,
            rb,
            col,
            mat,
        );
    }
    fn ball(&mut self, c: (f32, f32), r: f32, col: u32, mat: Mat) {
        self.seg(c, c, r, r, col, mat);
    }
    /// a flat shape facing the viewer, filled with horizontal strokes;
    /// `half(v)` gives its half width at height v
    fn plate(&mut self, v0: f32, v1: f32, half: impl Fn(f32) -> f32, col: u32, mat: Mat, th: f32) {
        let n = ((v1 - v0) / (th * 0.8)).ceil() as usize;
        for i in 0..=n {
            let v = v0 + (v1 - v0) * i as f32 / n as f32;
            let w = half(v);
            if w > 0.0 {
                self.seg((-w, v), (w, v), th, th, col, mat);
            }
        }
    }
    /// a box lying in the picture plane, h/v half sizes, d half depth
    fn slab(&mut self, c: (f32, f32, f32), hh: f32, hv: f32, hd: f32, col: u32, mat: Mat) {
        // boxes only turn about z: the picture plane's h axis is a 45° yaw
        self.b.push(BoxP {
            c: ip(c.0, c.1, c.2),
            h: [hh, hd, hv],
            yaw: -std::f32::consts::FRAC_PI_4,
            color: col,
            mat,
        });
    }
    /// a blade along a diagonal from hilt to tip, with guard, grip and pommel
    fn sword(&mut self, base: (f32, f32), dir: (f32, f32), len: f32, wid: f32, curve: f32) {
        let tip = (base.0 + dir.0 * len, base.1 + dir.1 * len);
        let mid = (
            base.0 + dir.0 * len * 0.55 - dir.1 * curve,
            base.1 + dir.1 * len * 0.55 + dir.0 * curve,
        );
        self.seg(base, mid, wid, wid * 0.85, STEEL, Mat::Metal);
        self.seg(mid, tip, wid * 0.85, 0.008, STEEL, Mat::Metal);
        let (px, py) = (-dir.1, dir.0);
        self.seg(
            (base.0 + px * 0.13, base.1 + py * 0.13),
            (base.0 - px * 0.13, base.1 - py * 0.13),
            0.03,
            0.03,
            GOLD,
            Mat::Metal,
        );
        let g = (base.0 - dir.0 * 0.16, base.1 - dir.1 * 0.16);
        self.seg(base, g, 0.03, 0.03, 0x3a2416ff, Mat::Matte);
        self.ball(
            (g.0 - dir.0 * 0.03, g.1 - dir.1 * 0.03),
            0.045,
            GOLD,
            Mat::Metal,
        );
    }
    fn haft(&mut self, a: (f32, f32), b: (f32, f32)) {
        self.seg(a, b, 0.032, 0.028, WOOD, Mat::Matte);
    }
    fn torso(&mut self, col: u32, mat: Mat, robe: bool) {
        if robe {
            self.plate(-0.5, 0.32, |v| 0.17 + (0.32 - v) * 0.28, col, mat, 0.06);
        } else {
            self.plate(-0.28, 0.32, |v| 0.2 + (v + 0.28) * 0.06, col, mat, 0.07);
        }
        for s in [-1.0f32, 1.0] {
            self.seg(
                (s * 0.24, 0.3),
                (s * 0.34, if robe { -0.1 } else { 0.05 }),
                0.08,
                0.07,
                col,
                mat,
            );
        }
        self.seg(
            (-0.08, 0.36),
            (0.08, 0.36),
            0.05,
            0.05,
            shade_col(col, 0.7),
            Mat::Matte,
        );
    }
}

fn model(name: &str, color: u32) -> (Figure, f32) {
    let mut m = Ic {
        p: vec![],
        b: vec![],
    };
    let mut scale = 1.27;
    match name {
        "horse" => {
            // the stable's bay, saddled, as it stands in the world
            let (coat, mane) = crate::data::HORSE_COATS[0];
            let h = horse(coat, mane, 2, Anim::Idle, 0, 2);
            // turned to stand side-on to the viewer
            m.p = h.prims;
            for pr in m.p.iter_mut() {
                pr.a = rotz(pr.a, -std::f32::consts::FRAC_PI_4);
                pr.b = rotz(pr.b, -std::f32::consts::FRAC_PI_4);
            }
            scale = 0.5;
        }
        "war" => {
            m.sword((-0.3, -0.3), (R2, R2), 0.75, 0.04, 0.0);
            m.sword((0.3, -0.3), (-R2, R2), 0.75, 0.04, 0.0);
        }
        "status" => {
            let mut l = Look::human(0xe0b090ff, 0x8a6a4aff, 0x3a3040ff);
            l.hair = 0x3b2414ff;
            let f = figure_for(&l, Anim::Idle, 0, 1);
            return (f, 0.78);
        }
        "pack" => {
            m.plate(
                -0.35,
                0.25,
                |v| 0.26 - (v - 0.25).abs().powi(3) * 0.4,
                LEATHER,
                Mat::Matte,
                0.12,
            );
            m.plate(
                0.05,
                0.3,
                |v| 0.27 - (v - 0.05) * 0.1,
                shade_col(LEATHER, 0.8),
                Mat::Matte,
                0.13,
            );
            m.seg3(
                [0.0, 0.1, 0.15],
                [0.0, 0.0, 0.16],
                0.04,
                0.04,
                GOLD,
                Mat::Metal,
            );
            m.seg3(
                [-0.18, 0.3, -0.05],
                [-0.1, 0.45, -0.05],
                0.03,
                0.03,
                shade_col(LEATHER, 0.6),
                Mat::Matte,
            );
            m.seg3(
                [0.18, 0.3, -0.05],
                [0.1, 0.45, -0.05],
                0.03,
                0.03,
                shade_col(LEATHER, 0.6),
                Mat::Matte,
            );
            m.seg3(
                [-0.1, 0.45, -0.05],
                [0.1, 0.45, -0.05],
                0.03,
                0.03,
                shade_col(LEATHER, 0.6),
                Mat::Matte,
            );
            m.plate(
                -0.3,
                -0.12,
                |_| 0.15,
                shade_col(LEATHER, 0.9),
                Mat::Matte,
                0.1,
            );
        }
        "skills" | "scroll" => {
            let paper = 0xd8c8a0ff;
            m.plate(-0.2, 0.22, |_| 0.3, paper, Mat::Matte, 0.03);
            for v in [-0.24f32, 0.26] {
                m.seg(
                    (-0.36, v),
                    (0.36, v),
                    0.07,
                    0.07,
                    shade_col(paper, 0.85),
                    Mat::Matte,
                );
            }
            for i in 0..4 {
                let v = 0.12 - i as f32 * 0.08;
                m.seg3(
                    [-0.2, v, 0.04],
                    [0.15 - (i % 2) as f32 * 0.1, v, 0.04],
                    0.012,
                    0.012,
                    0x3a2a1aff,
                    Mat::Matte,
                );
            }
            let seal = if name == "scroll" {
                0x2a4aa0ff
            } else {
                0x8a1a18ff
            };
            m.seg3(
                [0.18, -0.12, 0.05],
                [0.18, -0.12, 0.06],
                0.06,
                0.06,
                seal,
                Mat::Hair,
            );
        }
        "spells" | "spellbook" | "log" => {
            let cover = match name {
                "log" => 0x5a3a22ff,
                _ => 0x6a1a20ff,
            };
            m.slab((0.0, 0.0, 0.09), 0.3, 0.38, 0.022, cover, Mat::Matte);
            m.slab((0.0, 0.0, -0.09), 0.3, 0.38, 0.022, cover, Mat::Matte);
            m.slab(
                (-0.29, 0.0, 0.0),
                0.03,
                0.38,
                0.1,
                shade_col(cover, 0.8),
                Mat::Matte,
            );
            m.slab((0.01, 0.0, 0.0), 0.27, 0.35, 0.07, 0xe0d4b0ff, Mat::Matte);
            m.seg3(
                [-0.3, 0.0, 0.11],
                [-0.3, 0.0, 0.11],
                0.05,
                0.05,
                GOLD,
                Mat::Metal,
            );
            if name != "log" {
                m.seg3(
                    [-0.12, 0.12, 0.11],
                    [0.12, -0.12, 0.11],
                    0.02,
                    0.02,
                    GOLD,
                    Mat::Metal,
                );
                m.seg3(
                    [0.12, 0.12, 0.11],
                    [-0.12, -0.12, 0.11],
                    0.02,
                    0.02,
                    GOLD,
                    Mat::Metal,
                );
            } else {
                m.seg3(
                    [-0.15, 0.2, 0.11],
                    [0.2, 0.2, 0.11],
                    0.015,
                    0.015,
                    GOLD,
                    Mat::Metal,
                );
            }
        }
        "last" => {
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                let l = if k % 2 == 0 { 0.45 } else { 0.25 };
                m.seg(
                    (0.0, 0.0),
                    (a.cos() * l, a.sin() * l),
                    0.07,
                    0.01,
                    0xffd060ff,
                    Mat::Glow,
                );
            }
            m.ball((0.0, 0.0), 0.12, 0xfff0c0ff, Mat::Glow);
            m.ball((0.3, 0.3), 0.04, 0x80c0ffff, Mat::Glow);
            m.ball((-0.28, -0.32), 0.035, 0x80c0ffff, Mat::Glow);
        }
        "bandage" => {
            m.seg3(
                [-0.22, 0.0, 0.0],
                [0.18, 0.0, 0.0],
                0.22,
                0.22,
                0xe8e4d8ff,
                Mat::Matte,
            );
            m.seg3(
                [0.19, 0.0, 0.0],
                [0.2, 0.0, 0.0],
                0.1,
                0.1,
                0xb8b0a0ff,
                Mat::Matte,
            );
            m.seg3(
                [0.0, -0.2, 0.06],
                [0.35, -0.42, 0.12],
                0.05,
                0.04,
                0xe8e4d8ff,
                Mat::Matte,
            );
            m.seg3(
                [-0.1, 0.05, 0.22],
                [0.05, 0.05, 0.22],
                0.025,
                0.025,
                0x9a1a14ff,
                Mat::Matte,
            );
        }
        "explopotion" => {
            // a squat flask of the purple, its cork wired down and a fuse
            // of waxed cord out of it
            m.ball((0.0, -0.12), 0.3, color, Mat::Metal);
            m.seg((0.0, 0.12), (0.0, 0.3), 0.09, 0.08, 0x9ab0b0ff, Mat::Metal);
            m.seg((0.0, 0.3), (0.0, 0.4), 0.085, 0.08, 0x8a6a40ff, Mat::Matte);
            m.seg(
                (0.02, 0.4),
                (0.16, 0.52),
                0.022,
                0.02,
                0xd8c8a0ff,
                Mat::Matte,
            );
            m.ball((-0.1, -0.03), 0.055, 0xf0d0ffff, Mat::Glow);
        }
        "bucket" => {
            // a wooden bucket, iron-hooped, its handle up
            m.seg((0.0, -0.32), (0.0, 0.18), 0.26, 0.32, WOOD, Mat::Matte);
            for v in [-0.24f32, 0.1] {
                let r = 0.27 + (v + 0.32) * 0.1;
                m.seg3([0.0, v, 0.0], [0.0, v + 0.04, 0.0], r, r, IRON, Mat::Metal);
            }
            m.seg((-0.3, 0.18), (0.0, 0.46), 0.025, 0.025, IRON, Mat::Metal);
            m.seg((0.0, 0.46), (0.3, 0.18), 0.025, 0.025, IRON, Mat::Metal);
        }
        "torch" => {
            // a stave of wood, its head wrapped in pitch-soaked rag, alight
            m.seg((-0.18, -0.45), (0.1, 0.2), 0.05, 0.045, WOOD, Mat::Matte);
            m.seg(
                (0.08, 0.16),
                (0.14, 0.3),
                0.09,
                0.08,
                0x2a2018ff,
                Mat::Matte,
            );
            m.ball((0.16, 0.42), 0.15, 0xff7a20ff, Mat::Glow);
            m.ball((0.15, 0.38), 0.09, 0xffe080ff, Mat::Glow);
        }
        "powderkeg" => {
            // a black keg, banded in iron, the powder-master's red cross
            // daubed on it
            let wood = 0x3a2418ff;
            m.seg((0.0, -0.4), (0.0, 0.0), 0.27, 0.32, wood, Mat::Matte);
            m.seg((0.0, 0.0), (0.0, 0.4), 0.32, 0.27, wood, Mat::Matte);
            for v in [-0.32f32, -0.12, 0.12, 0.32] {
                let r = 0.3 + 0.03 * (1.0 - v.abs() / 0.32);
                m.seg3([0.0, v, 0.0], [0.0, v + 0.04, 0.0], r, r, IRON, Mat::Metal);
            }
            m.seg3(
                [-0.12, -0.06, 0.32],
                [0.12, 0.14, 0.32],
                0.035,
                0.035,
                0xb01a10ff,
                Mat::Matte,
            );
            m.seg3(
                [0.12, -0.06, 0.32],
                [-0.12, 0.14, 0.32],
                0.035,
                0.035,
                0xb01a10ff,
                Mat::Matte,
            );
            m.seg(
                (0.05, 0.42),
                (0.16, 0.56),
                0.02,
                0.018,
                0xd8c8a0ff,
                Mat::Matte,
            );
        }
        "herbs" => {
            // as they come down from the hill: heads up, and a string round
            for j in 0..15 {
                let t = j as f32 / 14.0 * 2.0 - 1.0;
                let top = (
                    t * 0.34,
                    0.3 - t.abs() * 0.12 + 0.07 * ((j * 7) % 4) as f32 * 0.5,
                );
                m.seg((t * 0.09, -0.12), top, 0.02, 0.016, 0x4c7030ff, Mat::Matte);
                let c = [0x6c9c40ff, 0x88b850ff, 0xb090d8ff, 0x5c8838ff, 0xe8d880ff][j % 5];
                for k in 0..4 {
                    let u = 0.62 + k as f32 * 0.12;
                    let (x, y) = (
                        t * 0.09 + (top.0 - t * 0.09) * u,
                        -0.12 + (top.1 + 0.12) * u,
                    );
                    m.ball(
                        (x + if k % 2 == 0 { 0.03 } else { -0.03 }, y),
                        0.045,
                        c,
                        Mat::Matte,
                    );
                }
                m.seg(
                    (t * 0.08, -0.12),
                    (t * 0.2, -0.44),
                    0.02,
                    0.018,
                    0x7c8848ff,
                    Mat::Matte,
                );
            }
            for k in 0..3 {
                let y = -0.16 + k as f32 * 0.045;
                m.seg3(
                    [-0.11, y, 0.1],
                    [0.11, y + 0.02, 0.1],
                    0.024,
                    0.024,
                    0xc8a060ff,
                    Mat::Matte,
                );
            }
        }
        "potion" | "healpotion" | "manapotion" | "nightsight" | "curepotion" | "poisonpotion"
        | "greaterheal" | "strength" | "swiftness" | "stoneskin" | "unseen" | "silvertongue"
        | "foresight" => {
            let liquid = if name == "potion" || name == "healpotion" {
                0xc02818ff
            } else {
                color
            };
            m.ball((0.0, -0.15), 0.27, liquid, Mat::Metal);
            m.seg((0.0, 0.08), (0.0, 0.3), 0.08, 0.07, 0x9ab0b0ff, Mat::Metal);
            m.seg((0.0, 0.3), (0.0, 0.42), 0.075, 0.07, 0x8a6a40ff, Mat::Matte);
            m.ball((-0.09, -0.06), 0.05, 0xffd0c0ff, Mat::Glow);
        }
        "help" | "lantern" | "lamp" => {
            // a lantern
            m.seg((0.0, 0.32), (0.0, 0.45), 0.05, 0.03, IRON, Mat::Metal);
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                let a2 = (k + 1) as f32 / 8.0 * std::f32::consts::TAU;
                m.seg(
                    (a.cos() * 0.1, 0.5 + a.sin() * 0.1),
                    (a2.cos() * 0.1, 0.5 + a2.sin() * 0.1),
                    0.02,
                    0.02,
                    IRON,
                    Mat::Metal,
                );
            }
            m.ball((0.0, 0.0), 0.2, 0xffb040ff, Mat::Glow);
            m.ball((0.0, 0.0), 0.11, 0xfff0b0ff, Mat::Glow);
            for h in [-0.2f32, 0.2] {
                m.seg((h, -0.3), (h, 0.3), 0.03, 0.03, IRON, Mat::Metal);
            }
            m.plate(0.28, 0.34, |_| 0.24, IRON, Mat::Metal, 0.04);
            m.plate(-0.36, -0.28, |_| 0.25, IRON, Mat::Metal, 0.04);
        }
        "gold" => {
            for (i, (h, v, d)) in [
                (0.0f32, -0.2f32, 0.0f32),
                (0.0, -0.13, 0.0),
                (0.0, -0.06, 0.0),
                (0.0, 0.01, 0.0),
                (0.22, -0.25, 0.2),
                (-0.25, -0.24, 0.15),
            ]
            .iter()
            .enumerate()
            {
                for k in 0..8 {
                    m.b.push(BoxP {
                        c: ip(*h, *v, *d),
                        h: [0.2, 0.083, 0.03],
                        yaw: k as f32 / 8.0 * std::f32::consts::PI,
                        color: if i % 2 == 0 { GOLD } else { 0xc89a40ff },
                        mat: Mat::Metal,
                    });
                }
            }
            scale = 1.1;
        }
        "bow" | "longbow" => {
            // a stave drawn as a bent arc, and its string
            let n = 10;
            let (len, bend) = if name == "bow" {
                (0.62, 0.2)
            } else {
                (0.8, 0.16)
            };
            let pt = |t: f32| {
                let s = t * 2.0 - 1.0;
                let (ux, uy) = (-R2, R2);
                let (nx, ny) = (R2, R2);
                let o = bend * (1.0 - s * s);
                (ux * s * len + nx * o - 0.05, uy * s * len + ny * o - 0.05)
            };
            for k in 0..n {
                let (a, b) = (pt(k as f32 / n as f32), pt((k + 1) as f32 / n as f32));
                let mid = ((k as f32 + 0.5) / n as f32 * 2.0 - 1.0).abs();
                m.seg(
                    a,
                    b,
                    0.045 - mid * 0.02,
                    0.045 - mid * 0.02,
                    0x6a4628ff,
                    Mat::Matte,
                );
            }
            m.seg(pt(0.0), pt(1.0), 0.008, 0.008, 0xe0d8c0ff, Mat::Matte);
            m.seg(
                (-0.07, 0.03),
                (0.07, -0.03),
                0.05,
                0.05,
                0x3a2414ff,
                Mat::Matte,
            );
        }
        "fletchkit" => {
            // a small knife and a bundle of shafts with their fletching
            for o in [-0.08f32, 0.0, 0.08] {
                m.seg(
                    (-0.35 + o, 0.3),
                    (0.25 + o, -0.3),
                    0.02,
                    0.02,
                    0x8a6a40ff,
                    Mat::Matte,
                );
                m.seg(
                    (-0.35 + o, 0.3),
                    (-0.22 + o, 0.17),
                    0.05,
                    0.03,
                    0xe8e0d0ff,
                    Mat::Hair,
                );
            }
            m.seg((0.05, 0.3), (0.3, 0.12), 0.03, 0.01, 0xc8ccd2ff, Mat::Metal);
            m.seg(
                (0.05, 0.3),
                (-0.05, 0.38),
                0.035,
                0.035,
                0x3a2414ff,
                Mat::Matte,
            );
        }
        "rune" => {
            // a smooth violet stone with a glowing glyph cut in it
            m.ball((0.0, 0.0), 0.36, 0x6a4a9aff, Mat::Metal);
            m.seg(
                (-0.12, 0.14),
                (0.0, -0.16),
                0.03,
                0.03,
                0xd8c8ffff,
                Mat::Glow,
            );
            m.seg(
                (0.0, -0.16),
                (0.12, 0.14),
                0.03,
                0.03,
                0xd8c8ffff,
                Mat::Glow,
            );
            m.seg(
                (-0.08, 0.02),
                (0.08, 0.02),
                0.03,
                0.03,
                0xd8c8ffff,
                Mat::Glow,
            );
        }
        "mortar" => {
            // a stone bowl and its pestle
            let stone = 0x8a8478ff;
            m.seg((0.0, -0.3), (0.0, -0.05), 0.3, 0.36, stone, Mat::Matte);
            m.seg3(
                [0.0, -0.05, 0.0],
                [0.0, -0.02, 0.0],
                0.34,
                0.33,
                shade_col(stone, 0.6),
                Mat::Matte,
            );
            m.seg(
                (0.1, 0.0),
                (0.32, 0.38),
                0.07,
                0.05,
                shade_col(stone, 1.2),
                Mat::Matte,
            );
        }
        "deed" => {
            // a rolled deed with a red wax seal and a ribbon
            let p = 0xe8dcb8ff;
            m.seg((-0.38, 0.22), (0.38, -0.22), 0.13, 0.13, p, Mat::Matte);
            m.seg(
                (-0.42, 0.24),
                (-0.3, 0.17),
                0.14,
                0.14,
                shade_col(p, 0.8),
                Mat::Matte,
            );
            m.seg(
                (0.02, 0.15),
                (0.12, -0.25),
                0.02,
                0.02,
                0x8a1c18ff,
                Mat::Matte,
            );
            m.ball((0.05, -0.02), 0.09, 0xb02a20ff, Mat::Metal);
        }
        "tmap" => {
            // a torn parchment, a coast inked on it, and a red cross
            let p = 0xc8b088ff;
            for k in 0..6 {
                let y = -0.35 + k as f32 * 0.14;
                let w = 0.42 + if k % 2 == 0 { 0.03 } else { -0.02 };
                m.seg(
                    (-w, y),
                    (w, y + 0.02),
                    0.08,
                    0.08,
                    shade_col(p, 0.9 + k as f32 * 0.03),
                    Mat::Matte,
                );
            }
            m.seg(
                (-0.3, 0.2),
                (-0.05, 0.05),
                0.012,
                0.012,
                0x6a5038ff,
                Mat::Matte,
            );
            m.seg(
                (-0.05, 0.05),
                (0.1, -0.2),
                0.012,
                0.012,
                0x6a5038ff,
                Mat::Matte,
            );
            m.seg(
                (0.12, 0.05),
                (0.3, -0.12),
                0.025,
                0.025,
                0xb0201aff,
                Mat::Matte,
            );
            m.seg(
                (0.12, -0.12),
                (0.3, 0.05),
                0.025,
                0.025,
                0xb0201aff,
                Mat::Matte,
            );
        }
        "arrow" => {
            for (k, o) in [-0.12f32, 0.0, 0.12].into_iter().enumerate() {
                let (a, b) = ((-0.4 + o, -0.4 - o), (0.38 + o, 0.38 - o));
                m.seg(a, b, 0.018, 0.018, 0x8a6a40ff, Mat::Matte);
                m.seg(b, (b.0 + 0.08, b.1 + 0.08), 0.04, 0.005, IRON, Mat::Metal);
                let fl = if k == 1 { 0xc83a2aff } else { 0xe8e0d0ff };
                m.seg(a, (a.0 + 0.14, a.1 + 0.14), 0.05, 0.03, fl, Mat::Hair);
            }
        }
        "dagger" => m.sword((-0.2, -0.2), (R2, R2), 0.45, 0.04, 0.0),
        "katana" => m.sword((-0.33, -0.33), (R2, R2), 0.85, 0.028, 0.05),
        "broadsword" => m.sword((-0.3, -0.3), (R2, R2), 0.72, 0.06, 0.0),
        "longsword" | "mythrilsword" => m.sword((-0.35, -0.35), (R2, R2), 0.9, 0.045, 0.0),
        "hatchet" | "pickaxe" | "smithhammer" | "warhammer" | "mace" => {
            let (a, b) = ((-0.35, -0.38), (0.25, 0.32));
            m.haft(a, b);
            match name {
                "hatchet" => {
                    // a bearded blade fanning out from the haft, drawn in vertical strokes
                    for i in 0..10 {
                        let h = i as f32 * 0.026;
                        let hh = 0.05 + h * h * 2.6;
                        let c = (0.25 + h * R2 * 1.2, 0.32 - h * R2 * 0.6);
                        let col = if i >= 8 { STEEL } else { IRON };
                        m.seg(
                            (c.0, c.1 - hh),
                            (c.0, c.1 + hh * 0.7),
                            0.03,
                            0.03,
                            col,
                            Mat::Metal,
                        );
                    }
                }
                "pickaxe" => {
                    m.seg((0.25, 0.32), (0.5, 0.15), 0.06, 0.015, IRON, Mat::Metal);
                    m.seg((0.25, 0.32), (0.05, 0.5), 0.06, 0.015, IRON, Mat::Metal);
                }
                "mace" => {
                    m.ball((0.27, 0.34), 0.15, IRON, Mat::Metal);
                    for k in 0..6 {
                        let a = k as f32 / 6.0 * std::f32::consts::TAU;
                        m.seg(
                            (0.27, 0.34),
                            (0.27 + a.cos() * 0.22, 0.34 + a.sin() * 0.22),
                            0.05,
                            0.01,
                            IRON,
                            Mat::Metal,
                        );
                    }
                }
                _ => {
                    let w = if name == "warhammer" { 0.17 } else { 0.12 };
                    m.seg(
                        (0.25 - w * R2, 0.32 + w * R2),
                        (0.25 + w * R2, 0.32 - w * R2),
                        0.09,
                        0.09,
                        IRON,
                        Mat::Metal,
                    );
                }
            }
        }
        "fishingpole" => {
            m.seg((-0.4, -0.4), (0.4, 0.42), 0.03, 0.01, WOOD, Mat::Matte);
            m.seg(
                (0.4, 0.42),
                (0.42, -0.1),
                0.006,
                0.006,
                0xc0c0b0ff,
                Mat::Matte,
            );
            m.ball((0.42, -0.12), 0.05, 0xc02020ff, Mat::Hair);
            m.ball((-0.25, -0.24), 0.06, IRON, Mat::Metal);
        }
        "robe" => m.torso(color, Mat::Matte, true),
        // a mantle: the beast's own fur, and a bone to pin it with
        "furmantle" => {
            m.torso(color, Mat::Hair, false);
            for i in 0..13 {
                let t = i as f32 / 12.0;
                let (h, v) = (
                    -0.36 + 0.72 * t,
                    0.2 + 0.12 * (t * std::f32::consts::PI).sin(),
                );
                let c = [0x846448ff, 0x54402eff, 0x9c8060ff][i % 3];
                m.seg((h, v), (h * 1.12, v - 0.2), 0.085, 0.03, c, Mat::Hair);
            }
            m.seg3(
                [-0.1, 0.2, 0.2],
                [0.1, 0.12, 0.2],
                0.03,
                0.02,
                0xe0d4b4ff,
                Mat::Bone,
            );
        }
        // two-handed, and an edge on either side
        "greataxe" => {
            m.haft((-0.4, -0.43), (0.32, 0.39));
            for side in [-1.0f32, 1.0] {
                for i in 0..10 {
                    let k = i as f32 * 0.027;
                    let hh = 0.06 + k * k * 3.0;
                    let c = (0.2 + side * k * 1.1 * R2, 0.27 - side * k * 1.1 * R2);
                    let col = if i >= 8 { STEEL } else { IRON };
                    m.seg(
                        (c.0 - hh * R2, c.1 - hh * R2),
                        (c.0 + hh * R2, c.1 + hh * R2),
                        0.03,
                        0.03,
                        col,
                        Mat::Metal,
                    );
                }
            }
        }
        "starcloak" => {
            m.torso(color, Mat::Matte, true);
            // stars sewn on it, thicker towards the hem
            for (h, v, r) in [
                (-0.12, 0.18, 0.018),
                (0.1, 0.06, 0.022),
                (-0.05, -0.08, 0.016),
                (0.2, -0.16, 0.02),
                (-0.22, -0.22, 0.026),
                (0.04, -0.3, 0.03),
                (0.27, -0.38, 0.026),
                (-0.12, -0.42, 0.024),
                (-0.32, -0.44, 0.02),
            ] {
                m.seg3([h, v, 0.13], [h, v, 0.13], r, r, 0xf4ecc0ff, Mat::Metal);
            }
            m.seg3(
                [-0.05, 0.3, 0.12],
                [0.05, 0.3, 0.12],
                0.03,
                0.03,
                GOLD,
                Mat::Metal,
            );
        }
        "moonblade" => {
            m.sword((-0.35, -0.35), (R2, R2), 0.92, 0.05, 0.05);
            // the light along its edge, and a moonstone in the hilt
            for i in 0..6 {
                let t = 0.12 + i as f32 * 0.12;
                let (h, v) = (-0.35 + R2 * t * 0.92, -0.35 + R2 * t * 0.92);
                m.seg3(
                    [h, v, 0.05],
                    [h + 0.05, v + 0.05, 0.05],
                    0.014,
                    0.012,
                    0xa8d0ffff,
                    Mat::Metal,
                );
            }
            m.seg3(
                [-0.35, -0.35, 0.05],
                [-0.35, -0.35, 0.05],
                0.055,
                0.055,
                0x9cc8ffff,
                Mat::Metal,
            );
        }
        "silk" => {
            for (v, c, d) in [
                (-0.2, 0xc03040ffu32, 0x8a1e2cffu32),
                (0.05, 0xe0a838ff, 0xa87818ff),
                (0.28, 0x3a78b8ff, 0x24507cff),
            ] {
                m.seg(
                    (-0.3, v - 0.08),
                    (0.28, v + 0.08),
                    0.12,
                    0.12,
                    c,
                    Mat::Matte,
                );
                m.seg3(
                    [0.29, v + 0.08, 0.02],
                    [0.3, v + 0.08, 0.02],
                    0.09,
                    0.09,
                    d,
                    Mat::Matte,
                );
                m.seg3(
                    [0.31, v + 0.08, 0.03],
                    [0.32, v + 0.08, 0.03],
                    0.04,
                    0.04,
                    0xe8dcc0ff,
                    Mat::Matte,
                );
                m.seg3(
                    [-0.28, v - 0.02, 0.11],
                    [0.2, v + 0.12, 0.11],
                    0.012,
                    0.012,
                    0xffffffa0,
                    Mat::Metal,
                );
            }
        }
        "porcelain" => {
            m.plate(
                -0.4,
                0.4,
                |v| {
                    let t = (v + 0.4) / 0.8;
                    0.08 + 0.25 * (t * 3.0).sin().max(0.0).powf(0.8)
                        + if t > 0.93 { 0.05 } else { 0.0 }
                },
                0xeef2f8ff,
                Mat::Metal,
                0.05,
            );
            for (v, w) in [(-0.34, 0.12), (0.24, 0.14), (0.36, 0.1)] {
                m.seg3(
                    [-w, v, 0.07],
                    [w, v, 0.07],
                    0.02,
                    0.02,
                    0x2848a0ff,
                    Mat::Matte,
                );
            }
            for i in 0..9 {
                let t = i as f32 / 8.0;
                let (h, v) = (-0.22 + t * 0.44, -0.06 + (t * 8.0).sin() * 0.1);
                m.seg3(
                    [h, v, 0.13],
                    [h, v, 0.13],
                    0.035,
                    0.035,
                    0x2848a0ff,
                    Mat::Matte,
                );
            }
        }
        "tea" => {
            m.slab((0.0, 0.0, 0.0), 0.3, 0.3, 0.08, 0x4a5a2cff, Mat::Matte);
            m.slab((0.0, 0.0, 0.05), 0.24, 0.24, 0.06, 0x64743aff, Mat::Matte);
            for (a, b) in [
                ((-0.12, 0.0), (0.12, 0.0)),
                ((0.0, -0.13), (0.0, 0.13)),
                ((-0.1, 0.1), (0.1, 0.1)),
            ] {
                let (a, b): ((f32, f32), (f32, f32)) = (a, b);
                m.seg3(
                    [a.0, a.1, 0.13],
                    [b.0, b.1, 0.13],
                    0.02,
                    0.02,
                    0x2c3818ff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [-0.32, 0.3, 0.1],
                [0.32, -0.3, 0.1],
                0.03,
                0.03,
                0xb02820ff,
                Mat::Matte,
            );
        }
        "pepper" => {
            // a sack with its mouth rolled down, heaped with black corns, a
            // red pod across them
            m.plate(
                -0.4,
                0.12,
                |v| 0.31 - ((v + 0.14) * 2.4).powi(2) * 0.16,
                0xa88a5cff,
                Mat::Matte,
                0.12,
            );
            m.seg(
                (-0.24, 0.14),
                (0.24, 0.14),
                0.07,
                0.07,
                0xc8ac78ff,
                Mat::Matte,
            );
            for i in 0..26 {
                let a = i as f32 * 2.4;
                let r = 0.045 * (i as f32).sqrt();
                let c = if i % 5 == 0 { 0x6a4030ff } else { 0x2e2420ff };
                m.ball(
                    (a.cos() * r, 0.22 + a.sin() * r * 0.4 + (0.2 - r) * 0.5),
                    0.05,
                    c,
                    Mat::Matte,
                );
            }
            m.seg(
                (-0.06, 0.3),
                (0.2, 0.36),
                0.05,
                0.012,
                0xc83020ff,
                Mat::Hair,
            );
            m.seg(
                (-0.06, 0.3),
                (-0.13, 0.33),
                0.02,
                0.012,
                0x4a6a28ff,
                Mat::Matte,
            );
        }
        "cotton" => {
            // a bale, corded, bursting white at the seams
            m.slab((0.0, 0.0, 0.0), 0.32, 0.26, 0.26, 0xe8e2d2ff, Mat::Matte);
            for h in [-0.16, 0.0, 0.16] {
                m.seg3(
                    [h, 0.27, 0.2],
                    [h, -0.27, 0.2],
                    0.022,
                    0.022,
                    0x7a5a34ff,
                    Mat::Matte,
                );
            }
            for (h, v, r) in [
                (-0.3, 0.24, 0.1),
                (0.1, 0.3, 0.11),
                (0.3, 0.16, 0.1),
                (-0.1, 0.31, 0.1),
                (0.31, -0.18, 0.09),
            ] {
                m.ball((h, v), r, 0xfaf6ecff, Mat::Matte);
            }
        }
        "frankincense" => {
            // a cedar casket, brass-bound, open on the pale tears of resin
            m.slab((0.0, -0.18, 0.0), 0.34, 0.18, 0.2, 0x6a3a20ff, Mat::Matte);
            m.slab((0.0, 0.2, -0.16), 0.34, 0.16, 0.05, 0x7a4626ff, Mat::Matte);
            for h in [-0.3, 0.3] {
                m.seg3(
                    [h, 0.0, 0.2],
                    [h, -0.35, 0.2],
                    0.025,
                    0.025,
                    GOLD,
                    Mat::Metal,
                );
            }
            m.ball((0.0, -0.1), 0.06, GOLD, Mat::Metal);
            for i in 0..14 {
                let h = -0.26 + (i % 7) as f32 * 0.087;
                let v = 0.02 + (i / 7) as f32 * 0.07 + (i * 7 % 5) as f32 * 0.008;
                let c = if i % 3 == 0 { 0xf8e8b0ff } else { 0xe0b860ff };
                m.seg3([h, v, 0.1], [h, v + 0.02, 0.1], 0.055, 0.04, c, Mat::Metal);
            }
        }
        "oliveoil" => {
            // a squat two-handled jar, a sprig of olive against it
            m.plate(
                -0.38,
                0.22,
                |v| {
                    let t = (v + 0.38) / 0.6;
                    0.12 + 0.2 * (t * 3.0).sin().max(0.0).powf(0.7)
                },
                0xb87a48ff,
                Mat::Matte,
                0.12,
            );
            m.seg(
                (-0.09, 0.3),
                (0.09, 0.3),
                0.06,
                0.06,
                0x9a6238ff,
                Mat::Matte,
            );
            m.seg(
                (-0.09, 0.37),
                (0.09, 0.37),
                0.035,
                0.035,
                0xc88a54ff,
                Mat::Matte,
            );
            for d in [-1.0f32, 1.0] {
                m.seg(
                    (d * 0.1, 0.32),
                    (d * 0.27, 0.24),
                    0.03,
                    0.03,
                    0x9a6238ff,
                    Mat::Matte,
                );
                m.seg(
                    (d * 0.27, 0.24),
                    (d * 0.26, 0.1),
                    0.03,
                    0.03,
                    0x9a6238ff,
                    Mat::Matte,
                );
            }
            m.seg(
                (-0.26, -0.05),
                (0.26, -0.05),
                0.02,
                0.02,
                0x5a3420ff,
                Mat::Matte,
            );
            m.seg3(
                [-0.3, -0.36, 0.2],
                [0.24, -0.16, 0.2],
                0.014,
                0.01,
                0x5a4a28ff,
                Mat::Matte,
            );
            for i in 0..6 {
                let t = i as f32 / 5.0;
                let (h, v) = (-0.24 + t * 0.44, -0.34 + t * 0.17);
                let d = if i % 2 == 0 { 0.09 } else { -0.08 };
                m.seg3(
                    [h, v, 0.21],
                    [h + 0.05, v + d, 0.21],
                    0.03,
                    0.01,
                    0x7a8a50ff,
                    Mat::Matte,
                );
            }
            for (h, v) in [(-0.1, -0.22), (0.08, -0.3), (0.16, -0.13)] {
                m.seg3(
                    [h, v, 0.24],
                    [h, v, 0.24],
                    0.05,
                    0.05,
                    0x3e4a24ff,
                    Mat::Hair,
                );
            }
        }
        "amphora" => {
            // tall, pointed at the foot, tarred inside; a stamp and a cork
            m.plate(
                -0.46,
                0.16,
                |v| {
                    let t = (v + 0.46) / 0.62;
                    0.03 + 0.2 * (t * 2.7).sin().max(0.0).powf(0.9)
                },
                0xc07444ff,
                Mat::Matte,
                0.1,
            );
            m.seg(
                (0.0, 0.14),
                (0.0, 0.38),
                0.075,
                0.06,
                0xb06a3cff,
                Mat::Matte,
            );
            m.seg(
                (-0.06, 0.38),
                (0.06, 0.38),
                0.04,
                0.04,
                0xd08a58ff,
                Mat::Matte,
            );
            m.ball((0.0, 0.44), 0.05, 0x5a3a24ff, Mat::Matte);
            for d in [-1.0f32, 1.0] {
                m.seg(
                    (d * 0.06, 0.35),
                    (d * 0.2, 0.33),
                    0.026,
                    0.026,
                    0xa86238ff,
                    Mat::Matte,
                );
                m.seg(
                    (d * 0.2, 0.33),
                    (d * 0.17, 0.12),
                    0.026,
                    0.026,
                    0xa86238ff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [-0.13, 0.02, 0.13],
                [0.13, 0.02, 0.13],
                0.018,
                0.018,
                0x5a2418ff,
                Mat::Matte,
            );
            m.seg3(
                [-0.13, -0.05, 0.13],
                [0.13, -0.05, 0.13],
                0.018,
                0.018,
                0x5a2418ff,
                Mat::Matte,
            );
            m.seg3(
                [0.0, -0.17, 0.13],
                [0.0, -0.17, 0.13],
                0.045,
                0.045,
                0x7a2030ff,
                Mat::Hair,
            );
        }
        "goblet" => {
            // blown thin: a bowl of sea-green, a twist of red in the stem
            m.plate(
                -0.02,
                0.42,
                |v| {
                    let t = (v + 0.02) / 0.44;
                    0.05 + 0.21 * (t * 1.9).sin().max(0.0).powf(0.6)
                },
                0x4ab8a8ff,
                Mat::Metal,
                0.05,
            );
            m.seg(
                (-0.2, 0.43),
                (0.2, 0.43),
                0.025,
                0.025,
                0xc8f4ecff,
                Mat::Metal,
            );
            m.seg3(
                [-0.12, 0.08, 0.1],
                [-0.15, 0.34, 0.1],
                0.025,
                0.018,
                0xe8fffaff,
                Mat::Metal,
            );
            for i in 0..9 {
                let t = i as f32 / 8.0;
                let h = (t * 12.0).sin() * 0.035;
                m.seg3(
                    [h, -0.32 + t * 0.3, 0.02],
                    [h, -0.31 + t * 0.3, 0.02],
                    0.042,
                    0.042,
                    if i % 2 == 0 { 0xd84a50ff } else { 0x9ce4d8ff },
                    Mat::Metal,
                );
            }
            m.seg(
                (-0.19, -0.37),
                (0.19, -0.37),
                0.045,
                0.045,
                0x3a9c90ff,
                Mat::Metal,
            );
        }
        "salt" => {
            for (v, w) in [(-0.3, 0.27), (-0.18, 0.3), (-0.04, 0.28), (0.08, 0.22)] {
                m.seg((-w, v), (w, v), 0.13, 0.13, 0xc8b890ff, Mat::Matte);
            }
            m.seg(
                (-0.2, 0.17),
                (0.2, 0.17),
                0.07,
                0.07,
                0xa8946aff,
                Mat::Matte,
            );
            // heaped white at the mouth, and spilt
            for i in 0..16 {
                let a = i as f32 * 2.4;
                let d = 0.17 * (i as f32 / 16.0).sqrt();
                m.seg3(
                    [
                        a.cos() * d,
                        0.25 + a.sin() * d * 0.45 + (0.17 - d) * 0.6,
                        0.06,
                    ],
                    [
                        a.cos() * d,
                        0.26 + a.sin() * d * 0.45 + (0.17 - d) * 0.6,
                        0.06,
                    ],
                    0.06,
                    0.05,
                    if i % 3 == 0 { 0xd4e0ecff } else { 0xfafcffff },
                    Mat::Matte,
                );
            }
            for (h, v) in [(0.33, -0.4), (0.24, -0.43), (0.4, -0.43)] {
                m.seg3(
                    [h, v, 0.1],
                    [h, v, 0.1],
                    0.045,
                    0.04,
                    0xf4f8ffff,
                    Mat::Matte,
                );
            }
            // a blue wave stamped on the cloth
            for i in 0..8 {
                let t = i as f32 / 7.0;
                m.seg3(
                    [-0.18 + t * 0.36, -0.14 + (t * 12.0).sin() * 0.05, 0.15],
                    [-0.17 + t * 0.36, -0.14 + (t * 12.0).sin() * 0.05, 0.15],
                    0.03,
                    0.03,
                    0x2a6a9cff,
                    Mat::Matte,
                );
            }
        }
        "mooncake" => {
            for i in 0..14 {
                let a = i as f32 * std::f32::consts::TAU / 14.0;
                m.seg(
                    (a.cos() * 0.24, a.sin() * 0.24),
                    (a.cos() * 0.25, a.sin() * 0.25),
                    0.1,
                    0.1,
                    0xb06a28ff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [0.0, 0.0, 0.02],
                [0.0, 0.0, 0.06],
                0.26,
                0.24,
                0xd89040ff,
                Mat::Matte,
            );
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                m.seg3(
                    [a.cos() * 0.07, a.sin() * 0.07, 0.29],
                    [a.cos() * 0.16, a.sin() * 0.16, 0.26],
                    0.025,
                    0.03,
                    0xf0b860ff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [0.0, 0.0, 0.3],
                [0.0, 0.0, 0.3],
                0.045,
                0.045,
                0xf8d880ff,
                Mat::Matte,
            );
        }
        "jian" => {
            m.sword((-0.35, -0.35), (R2, R2), 0.95, 0.036, 0.0);
            m.seg(
                (-0.35, -0.35),
                (-0.42, -0.42),
                0.035,
                0.035,
                0x2a6a58ff,
                Mat::Matte,
            );
            for i in 0..6 {
                let t = i as f32 / 5.0;
                m.seg(
                    (-0.43 - t * 0.03, -0.42 - t * 0.02),
                    (-0.4 + t * 0.12, -0.46 - t * 0.02),
                    0.014,
                    0.012,
                    0xd83028ff,
                    Mat::Matte,
                );
            }
        }
        "pearl" => {
            // in the hollow of its shell
            for i in 0..9 {
                let a = std::f32::consts::PI * (1.12 + i as f32 * 0.095);
                let (c, s) = (a.cos(), a.sin());
                m.seg3(
                    [c * 0.06, 0.02 + s * 0.06, 0.0],
                    [c * 0.4, 0.02 + s * 0.36, 0.0],
                    0.03,
                    0.075,
                    [0xc8b0a8ff, 0xe8d8ccff][i % 2],
                    Mat::Matte,
                );
            }
            m.seg3(
                [0.0, 0.06, 0.1],
                [0.0, 0.06, 0.1],
                0.21,
                0.21,
                0xe8e4f8ff,
                Mat::Metal,
            );
            m.seg3(
                [-0.07, 0.15, 0.27],
                [-0.07, 0.15, 0.27],
                0.05,
                0.05,
                0xffffffff,
                Mat::Matte,
            );
        }
        "coconut" => {
            // cut open, a straw in it
            m.seg3(
                [0.0, -0.08, 0.0],
                [0.0, -0.08, 0.0],
                0.32,
                0.32,
                0x6a4628ff,
                Mat::Matte,
            );
            for i in 0..7 {
                let h = -0.24 + i as f32 * 0.08;
                m.seg3(
                    [h, -0.3, 0.2],
                    [h * 1.1, 0.02, 0.27],
                    0.008,
                    0.008,
                    0x9a7044ff,
                    Mat::Matte,
                );
            }
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::TAU / 16.0;
                m.seg3(
                    [0.0, 0.16, 0.1],
                    [a.cos() * 0.21, 0.16 + a.sin() * 0.06, 0.1],
                    0.03,
                    0.03,
                    0xf4f0e4ff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [0.05, 0.14, 0.18],
                [0.2, 0.44, 0.18],
                0.022,
                0.022,
                0xe8c050ff,
                Mat::Matte,
            );
        }
        "trident" => {
            let d = |t: f32, o: f32| (-0.4 + t * R2 - o * R2, -0.4 + t * R2 + o * R2);
            m.seg(
                d(0.0, 0.0),
                d(0.78, 0.0),
                0.03,
                0.028,
                0xf0d8c0ff,
                Mat::Matte,
            );
            for t in [0.3, 0.38, 0.46] {
                m.seg(d(t, -0.02), d(t, 0.02), 0.042, 0.042, GOLD, Mat::Metal);
            }
            m.seg(
                d(0.76, -0.15),
                d(0.76, 0.15),
                0.042,
                0.042,
                0xe04858ff,
                Mat::Matte,
            );
            for (o, l) in [(-0.16, 1.02), (0.0, 1.14), (0.16, 1.02)] {
                m.seg(
                    d(0.76, o),
                    d(l, o * 1.1),
                    0.042,
                    0.012,
                    0xf0606cff,
                    Mat::Metal,
                );
            }
            m.seg(
                d(0.62, 0.0),
                d(0.68, 0.0),
                0.05,
                0.05,
                0xf4f0ffff,
                Mat::Metal,
            );
        }
        "moonpetal" => {
            for i in 0..5 {
                let a = std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 5.0;
                let (c, s) = (a.cos(), a.sin());
                m.seg(
                    (c * 0.08, s * 0.08),
                    (c * 0.27, s * 0.27),
                    0.05,
                    0.125,
                    0xb8ccffff,
                    Mat::Matte,
                );
                m.seg3(
                    [c * 0.1, s * 0.1, 0.11],
                    [c * 0.3, s * 0.3, 0.1],
                    0.012,
                    0.02,
                    0xf0f4ffff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [0.0, 0.0, 0.1],
                [0.0, 0.0, 0.1],
                0.075,
                0.075,
                0xf0d880ff,
                Mat::Metal,
            );
        }
        "moonsilver" => {
            // two bars, crossed, and a star on the upper
            m.seg(
                (-0.34, -0.26),
                (0.34, -0.1),
                0.13,
                0.13,
                0x8098c8ff,
                Mat::Metal,
            );
            m.seg3(
                [-0.32, 0.0, 0.1],
                [0.32, -0.2, 0.1],
                0.14,
                0.14,
                0xc8dcffff,
                Mat::Metal,
            );
            for j in 0..4 {
                let a = j as f32 * std::f32::consts::PI / 4.0;
                let r = if j % 2 == 0 { 0.26 } else { 0.13 };
                let (c, s) = (a.cos() * r, a.sin() * r);
                m.seg3(
                    [0.12 - c, 0.22 - s, 0.4],
                    [0.12 + c, 0.22 + s, 0.4],
                    0.028,
                    0.028,
                    0xf4fbffff,
                    Mat::Glow,
                );
            }
        }
        "dwarfclock" => {
            // an iron-bound case with a gable, a pale face, two weights on chains
            m.slab((0.0, 0.0, 0.0), 0.27, 0.27, 0.1, 0x6c4c30ff, Mat::Wood);
            for q in [-1.0f32, 1.0] {
                m.seg3(
                    [0.0, 0.46, 0.1],
                    [q * 0.36, 0.26, 0.1],
                    0.055,
                    0.055,
                    0x8088a0ff,
                    Mat::Metal,
                );
                m.seg3(
                    [q * 0.27, 0.26, 0.12],
                    [q * 0.27, -0.27, 0.12],
                    0.035,
                    0.035,
                    0x8088a0ff,
                    Mat::Metal,
                );
                let low = if q < 0.0 { -0.4 } else { -0.34 };
                m.seg3(
                    [q * 0.1, -0.26, 0.1],
                    [q * 0.1, low + 0.06, 0.1],
                    0.018,
                    0.018,
                    0xe8c060ff,
                    Mat::Metal,
                );
                m.seg3(
                    [q * 0.1, low + 0.05, 0.1],
                    [q * 0.1, low - 0.03, 0.1],
                    0.06,
                    0.035,
                    0xb88438ff,
                    Mat::Metal,
                );
            }
            for j in 0..24 {
                let a = j as f32 * std::f32::consts::TAU / 24.0;
                m.seg3(
                    [0.0, 0.0, 0.14],
                    [a.cos() * 0.19, a.sin() * 0.19, 0.14],
                    0.04,
                    0.04,
                    0xf4e8c8ff,
                    Mat::Matte,
                );
                let v = [a.cos() * 0.225, a.sin() * 0.225, 0.17];
                m.seg3(v, v, 0.035, 0.035, 0xe8c060ff, Mat::Metal);
            }
            m.seg3(
                [0.0, 0.0, 0.24],
                [0.0, 0.14, 0.24],
                0.022,
                0.018,
                0x2c201cff,
                Mat::Matte,
            );
            m.seg3(
                [0.0, 0.0, 0.24],
                [0.1, -0.05, 0.24],
                0.024,
                0.02,
                0x2c201cff,
                Mat::Matte,
            );
        }
        "furs" => {
            // three pelts one on another, a tail to each, and a cord
            for (n, (c, lit)) in [
                (0x6c6c78ffu32, 0xb8b8c4ffu32),
                (0xa85424ff, 0xe89454ff),
                (0xe0dcd4ff, 0xffffffff),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 0.2 - n as f32 * 0.19;
                m.seg((-0.3, y), (0.26, y - 0.02), 0.15, 0.13, c, Mat::Cloth);
                for j in 0..5 {
                    let x = -0.3 + j as f32 * 0.14;
                    m.seg(
                        (x, y + 0.06),
                        (x + 0.05, y - 0.05),
                        0.05,
                        0.03,
                        lit,
                        Mat::Cloth,
                    );
                }
                let x = [-0.4, 0.42, -0.38][n];
                m.seg(
                    (x * 0.85, y),
                    (x * 1.12, y + 0.2),
                    0.08,
                    0.05,
                    c,
                    Mat::Cloth,
                );
                m.seg(
                    (x * 1.1, y + 0.17),
                    (x * 1.16, y + 0.26),
                    0.055,
                    0.025,
                    lit,
                    Mat::Cloth,
                );
            }
            m.seg(
                (0.0, -0.32),
                (0.02, 0.34),
                0.035,
                0.035,
                0xd8b060ff,
                Mat::Matte,
            );
        }
        "drinkhorn" => {
            // a horn with gold at its mouth and at its point, and flowers
            let at = |t: f32| (0.34 - 0.7 * t, 0.26 - 0.62 * (t * 1.9).sin() + 0.5 * t * t);
            for j in 0..12 {
                let (t, u) = (j as f32 / 12.0, (j + 1) as f32 / 12.0);
                let r = |t: f32| 0.17 - 0.13 * t;
                let c = [0xf0e4c4ff, 0xdcccA4ff, 0xb89c70ff][j / 3 % 3];
                m.seg(at(t), at(u), r(t), r(u), c, Mat::Bone);
            }
            for (t, r) in [(0.0f32, 0.19f32), (0.45, 0.13), (0.96, 0.055)] {
                m.seg(at(t), at(t + 0.035), r, r, 0xe0b048ff, Mat::Metal);
            }
            m.ball(at(0.0), 0.12, 0xb87020ff, Mat::Matte);
        }
        "redpot" => {
            // out of the Kiln, with a handle on either side of it
            for j in 0..9 {
                let t = j as f32 / 8.0;
                let w = 0.13 + 0.2 * (t * 2.5).sin().max(0.0);
                let c = [0xb4683cff, 0x9c5630ff, 0xc87c4cff][j % 3];
                let v = -0.38 + t * 0.6;
                m.seg(
                    (-w * 0.5, v),
                    (w * 0.5, v),
                    w * 0.62,
                    w * 0.62,
                    c,
                    Mat::Matte,
                );
            }
            m.seg((-0.13, 0.3), (0.13, 0.3), 0.1, 0.1, 0xc87c4cff, Mat::Matte);
            m.seg3(
                [-0.1, -0.33, 0.12],
                [0.1, -0.33, 0.12],
                0.05,
                0.05,
                0x2c1410ff,
                Mat::Matte,
            );
            for d in [-1.0f32, 1.0] {
                let at = |a: f32| (d * (0.24 + 0.17 * a.sin()), 0.08 + 0.19 * a.cos());
                for j in 0..6 {
                    let a = j as f32 * 0.5;
                    m.seg(at(a), at(a + 0.5), 0.042, 0.042, 0x9c5630ff, Mat::Matte);
                }
            }
            for j in 0..5 {
                let x = -0.2 + j as f32 * 0.1;
                m.seg3(
                    [x, 0.0, 0.31],
                    [x + 0.05, -0.05, 0.31],
                    0.02,
                    0.02,
                    0xe8dcc0ff,
                    Mat::Matte,
                );
            }
        }
        "whaleoil" => {
            // a cask of it, and one drop on its way
            for j in 0..7 {
                let v = -0.36 + j as f32 * 0.12;
                let w = 0.2 + 0.08 * ((j as f32 + 0.5) / 7.0 * std::f32::consts::PI).sin();
                let c = [0x8a6038ff, 0x7a5230ff][j % 2];
                m.seg((-w * 0.6, v), (w * 0.6, v), 0.15, 0.15, c, Mat::Wood);
            }
            for v in [-0.24f32, 0.24] {
                m.seg3(
                    [-0.2, -v, 0.17],
                    [0.2, -v, 0.17],
                    0.035,
                    0.035,
                    0x5c6470ff,
                    Mat::Metal,
                );
            }
            m.seg3(
                [0.0, 0.06, 0.2],
                [0.0, 0.06, 0.3],
                0.045,
                0.04,
                0xd8a838ff,
                Mat::Metal,
            );
            m.seg3(
                [0.0, 0.22, 0.3],
                [0.0, 0.12, 0.3],
                0.055,
                0.012,
                0xf4d070ff,
                Mat::Glow,
            );
        }
        "amber" => {
            // a lump one can see into, and what got into it long ago
            m.seg(
                (-0.12, -0.1),
                (0.14, 0.12),
                0.33,
                0.28,
                0xc86c10ff,
                Mat::Metal,
            );
            m.seg(
                (-0.12, -0.12),
                (0.08, 0.08),
                0.25,
                0.2,
                0xf0a020ff,
                Mat::Metal,
            );
            m.seg(
                (-0.12, -0.16),
                (0.0, -0.06),
                0.15,
                0.1,
                0xffd060ff,
                Mat::Metal,
            );
            m.seg(
                (0.02, 0.04),
                (0.13, 0.12),
                0.05,
                0.035,
                0x3c1c08ff,
                Mat::Matte,
            );
            for (x, y) in [(-0.05f32, 0.15f32), (0.05, 0.22), (0.17, 0.0), (0.24, 0.1)] {
                m.seg3(
                    [0.07, -0.04, 0.4],
                    [x, 0.04 - y, 0.4],
                    0.018,
                    0.012,
                    0x3c1c08ff,
                    Mat::Matte,
                );
            }
        }
        "golddust" => {
            // a vulture's quill, stopped with wax, and what is in it
            m.seg(
                (-0.34, 0.36),
                (0.12, -0.12),
                0.1,
                0.12,
                0xf0e4c0ff,
                Mat::Matte,
            );
            m.seg(
                (-0.28, 0.3),
                (0.04, -0.04),
                0.07,
                0.085,
                0xf8c830ff,
                Mat::Metal,
            );
            m.seg(
                (0.14, -0.15),
                (0.2, -0.2),
                0.11,
                0.09,
                0x9c2c20ff,
                Mat::Matte,
            );
            for j in 0..5 {
                let t = j as f32 * 0.05;
                m.seg(
                    (0.2 + t, -0.2 - t),
                    (0.4 + t * 0.6, -0.16 - t * 1.4),
                    0.04,
                    0.016,
                    0x4c4038ff,
                    Mat::Cloth,
                );
                m.seg(
                    (0.2 + t, -0.2 - t),
                    (0.17 + t * 1.4, -0.4 - t * 0.6),
                    0.04,
                    0.016,
                    0x6c5c50ff,
                    Mat::Cloth,
                );
            }
            for (x, y) in [(-0.3f32, 0.1f32), (-0.4, 0.2), (-0.12, 0.36), (0.02, 0.32)] {
                m.seg((x, y), (x, y), 0.04, 0.04, 0xf8c830ff, Mat::Metal);
            }
        }
        "emberspice" => {
            // an open pouch, and a glowing heap spilling out of it
            for s in [-1.0f32, 1.0] {
                m.seg(
                    (s * 0.2, 0.02),
                    (s * 0.26, -0.3),
                    0.14,
                    0.17,
                    0x8c6038ff,
                    Mat::Matte,
                );
            }
            m.seg(
                (-0.24, -0.34),
                (0.24, -0.34),
                0.13,
                0.13,
                0x744c2cff,
                Mat::Matte,
            );
            for (n, (x, y)) in [
                (-0.2f32, 0.06f32),
                (0.2, 0.05),
                (0.0, 0.1),
                (-0.1, 0.2),
                (0.11, 0.2),
                (0.0, 0.32),
            ]
            .into_iter()
            .enumerate()
            {
                let c = [0xe07018ff, 0xf09830ff, 0xffc050ff][n % 3];
                m.seg((x, y), (x + 0.01, y + 0.02), 0.13, 0.1, c, Mat::Matte);
            }
            m.seg((-0.34, 0.0), (0.34, 0.0), 0.035, 0.035, GOLD, Mat::Metal);
        }
        "hairflower" => {
            // a red hibiscus, its long gold thread, two leaves, a pin
            for s in [-1.0f32, 1.0] {
                m.seg(
                    (s * 0.12, -0.16),
                    (s * 0.34, -0.34),
                    0.08,
                    0.03,
                    0x3e7a34ff,
                    Mat::Matte,
                );
            }
            m.seg((0.0, -0.1), (0.06, -0.44), 0.02, 0.014, GOLD, Mat::Metal);
            for i in 0..5 {
                let a = 1.57 + i as f32 * std::f32::consts::TAU / 5.0;
                let (c, s) = (a.cos(), a.sin());
                m.seg(
                    (c * 0.08, s * 0.08),
                    (c * 0.24, s * 0.24),
                    0.06,
                    0.135,
                    0xd8304cff,
                    Mat::Matte,
                );
                m.seg3(
                    [c * 0.06, s * 0.06, 0.12],
                    [c * 0.26, s * 0.26, 0.12],
                    0.02,
                    0.012,
                    0xf88098ff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [0.0, 0.0, 0.12],
                [0.16, 0.2, 0.2],
                0.03,
                0.022,
                0xf8d860ff,
                Mat::Metal,
            );
            for (h, v) in [(0.18f32, 0.24f32), (0.22, 0.2), (0.14, 0.26)] {
                m.seg3(
                    [h, v, 0.2],
                    [h, v, 0.2],
                    0.026,
                    0.026,
                    0xfff0a0ff,
                    Mat::Metal,
                );
            }
        }
        "gingerbread" => {
            const C: u32 = 0xb06c30ff;
            m.seg((0.0, 0.26), (0.0, 0.27), 0.15, 0.15, C, Mat::Matte);
            m.seg((0.0, 0.1), (0.0, -0.1), 0.13, 0.15, C, Mat::Matte);
            for s in [-1.0f32, 1.0] {
                m.seg(
                    (s * 0.08, 0.08),
                    (s * 0.32, 0.14),
                    0.08,
                    0.08,
                    C,
                    Mat::Matte,
                );
                m.seg(
                    (s * 0.07, -0.14),
                    (s * 0.17, -0.38),
                    0.09,
                    0.09,
                    C,
                    Mat::Matte,
                );
                m.seg3(
                    [s * 0.06, 0.3, 0.15],
                    [s * 0.06, 0.3, 0.15],
                    0.026,
                    0.026,
                    0xfff8ecff,
                    Mat::Matte,
                );
                m.seg3(
                    [s * 0.3, 0.06, 0.1],
                    [s * 0.3, 0.2, 0.1],
                    0.02,
                    0.02,
                    0xfff8ecff,
                    Mat::Matte,
                );
                m.seg3(
                    [s * 0.1, -0.35, 0.1],
                    [s * 0.25, -0.35, 0.1],
                    0.02,
                    0.02,
                    0xfff8ecff,
                    Mat::Matte,
                );
            }
            m.seg3(
                [-0.05, 0.2, 0.15],
                [0.05, 0.2, 0.15],
                0.018,
                0.018,
                0xfff8ecff,
                Mat::Matte,
            );
            for v in [0.06f32, -0.06] {
                m.seg3(
                    [0.0, v, 0.15],
                    [0.0, v, 0.15],
                    0.032,
                    0.032,
                    0xd83038ff,
                    Mat::Metal,
                );
            }
        }
        "mask" => {
            for s in [-1.0f32, 1.0] {
                m.seg(
                    (s * 0.1, 0.0),
                    (s * 0.24, 0.03),
                    0.14,
                    0.12,
                    0xf4ecdcff,
                    Mat::Matte,
                );
                m.seg3(
                    [s * 0.15, 0.02, 0.13],
                    [s * 0.22, 0.04, 0.13],
                    0.05,
                    0.035,
                    0x1c1424ff,
                    Mat::Matte,
                );
                m.seg3(
                    [s * 0.06, -0.1, 0.12],
                    [s * 0.36, 0.06, 0.08],
                    0.02,
                    0.02,
                    GOLD,
                    Mat::Metal,
                );
                for (k, c) in [0xd83048ff, 0x3878c8ff, 0x3ca070ff].into_iter().enumerate() {
                    let k = k as f32;
                    m.seg(
                        (s * (0.06 + k * 0.1), 0.12),
                        (s * (0.1 + k * 0.15), 0.42 - k * 0.07),
                        0.05,
                        0.03,
                        c,
                        Mat::Matte,
                    );
                }
            }
            m.seg3(
                [0.0, 0.0, 0.12],
                [0.0, -0.18, 0.22],
                0.05,
                0.025,
                0xf4ecdcff,
                Mat::Matte,
            );
            m.seg3(
                [0.0, 0.16, 0.12],
                [0.0, 0.16, 0.12],
                0.05,
                0.05,
                0xd83048ff,
                Mat::Metal,
            );
        }
        "waybread" => {
            // a pale cake in a folded leaf, tied across
            m.slab((0.0, 0.06, 0.0), 0.26, 0.2, 0.05, 0xe8d8a8ff, Mat::Matte);
            m.plate(
                -0.36,
                0.06,
                |v| 0.36 - (v + 0.16).abs() * 0.5,
                0x4e8a3eff,
                Mat::Matte,
                0.07,
            );
            m.seg3(
                [0.0, -0.36, 0.09],
                [0.0, 0.06, 0.09],
                0.016,
                0.016,
                0x9cc878ff,
                Mat::Matte,
            );
            for s in [-1.0f32, 1.0] {
                for v in [-0.26, -0.12] {
                    m.seg3(
                        [0.0, v, 0.08],
                        [s * 0.22, v + 0.12, 0.08],
                        0.01,
                        0.01,
                        0x86b868ff,
                        Mat::Matte,
                    );
                }
            }
            m.seg3(
                [-0.3, -0.02, 0.1],
                [0.3, -0.02, 0.1],
                0.018,
                0.018,
                0xc8a860ff,
                Mat::Matte,
            );
        }
        "rosetea" => {
            m.plate(
                -0.26,
                0.04,
                |v| 0.13 + (v + 0.26).max(0.0).sqrt() * 0.3,
                0x3a8a96ff,
                Mat::Metal,
                0.05,
            );
            m.seg(
                (-0.1, -0.31),
                (0.1, -0.31),
                0.035,
                0.035,
                0x2a6a76ff,
                Mat::Metal,
            );
            m.seg3(
                [-0.24, 0.05, 0.03],
                [0.24, 0.05, 0.03],
                0.035,
                0.035,
                0xe06a78ff,
                Mat::Matte,
            );
            // a rose afloat in it, and the steam
            for (h, r, col) in [(0.0, 0.1, 0xf08aa0ff), (0.0, 0.06, 0xd04a68ff)] {
                m.seg3([h, 0.13, 0.1], [h, 0.13, 0.1], r, r, col, Mat::Matte);
            }
            m.seg(
                (-0.13, 0.26),
                (-0.06, 0.4),
                0.018,
                0.01,
                0xe8ecf0ff,
                Mat::Matte,
            );
            m.seg(
                (0.13, 0.24),
                (0.18, 0.38),
                0.018,
                0.01,
                0xe8ecf0ff,
                Mat::Matte,
            );
        }
        "starglass" => {
            for (a, b, r, col) in [
                ((-0.02, -0.34), (0.06, 0.42), 0.13, 0x58d0d8ff),
                ((-0.2, -0.34), (-0.3, 0.14), 0.09, 0x3aa0c8ff),
                ((0.2, -0.34), (0.32, 0.06), 0.08, 0x8ae0c8ff),
            ] {
                let (a, b): ((f32, f32), (f32, f32)) = (a, b);
                m.seg(a, b, r, 0.01, col, Mat::Metal);
                m.seg3(
                    [a.0 - r * 0.3, a.1 + 0.05, r],
                    [b.0 - 0.01, b.1 - 0.1, 0.02],
                    0.014,
                    0.008,
                    0xf0ffffff,
                    Mat::Metal,
                );
            }
        }
        "leather" => m.torso(color, Mat::Hair, false),
        "ringmail" | "chainmail" | "mythrilmail" => {
            m.torso(color, Mat::Metal, false);
            for i in 0..5 {
                let v = 0.22 - i as f32 * 0.11;
                m.seg3(
                    [-0.2, v, 0.08],
                    [0.2, v, 0.08],
                    0.012,
                    0.012,
                    shade_col(color, 0.6),
                    Mat::Metal,
                );
            }
        }
        "platemail" => {
            m.torso(color, Mat::Metal, false);
            m.seg3(
                [0.0, 0.3, 0.1],
                [0.0, -0.22, 0.1],
                0.03,
                0.03,
                shade_col(color, 1.15),
                Mat::Metal,
            );
        }
        "buckler" => {
            m.plate(
                -0.36,
                0.36,
                |v| (0.36f32 * 0.36 - v * v).max(0.0).sqrt(),
                color,
                Mat::Matte,
                0.04,
            );
            m.seg3(
                [0.0, 0.0, 0.02],
                [0.0, 0.0, 0.08],
                0.1,
                0.08,
                STEEL,
                Mat::Metal,
            );
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU;
                let a2 = (k + 1) as f32 / 12.0 * std::f32::consts::TAU;
                m.seg3(
                    [a.cos() * 0.35, a.sin() * 0.35, 0.03],
                    [a2.cos() * 0.35, a2.sin() * 0.35, 0.03],
                    0.025,
                    0.025,
                    IRON,
                    Mat::Metal,
                );
            }
        }
        "heater" => {
            m.plate(
                -0.45,
                0.38,
                |v| {
                    if v > 0.0 {
                        0.32
                    } else {
                        0.32 * (1.0 - (v / -0.45).powf(1.6))
                    }
                },
                color,
                Mat::Matte,
                0.04,
            );
            m.seg3(
                [0.0, 0.34, 0.04],
                [0.0, -0.4, 0.04],
                0.03,
                0.02,
                GOLD,
                Mat::Metal,
            );
            m.seg3(
                [-0.28, 0.12, 0.04],
                [0.28, 0.12, 0.04],
                0.03,
                0.03,
                GOLD,
                Mat::Metal,
            );
        }
        "fish" | "cookedfish" => {
            let c = if name == "fish" {
                0x8a9aa0ff
            } else {
                0xa86a32ff
            };
            m.seg((-0.3, 0.0), (0.0, 0.03), 0.06, 0.15, c, Mat::Metal);
            m.seg((0.0, 0.03), (0.28, 0.0), 0.15, 0.06, c, Mat::Metal);
            m.seg((-0.3, 0.0), (-0.45, 0.13), 0.04, 0.07, c, Mat::Metal);
            m.seg((-0.3, 0.0), (-0.45, -0.13), 0.04, 0.07, c, Mat::Metal);
            m.seg3(
                [0.22, 0.04, 0.06],
                [0.22, 0.04, 0.07],
                0.025,
                0.025,
                0x101010ff,
                Mat::Matte,
            );
        }
        "ivory" => {
            // a bull elephant's tusk, curved, yellowed, the root dark
            m.seg(
                (-0.36, -0.2),
                (-0.1, -0.06),
                0.1,
                0.095,
                0xd8caa4ff,
                Mat::Bone,
            );
            m.seg(
                (-0.1, -0.06),
                (0.14, 0.06),
                0.095,
                0.075,
                0xe4d8b8ff,
                Mat::Bone,
            );
            m.seg(
                (0.14, 0.06),
                (0.32, 0.22),
                0.075,
                0.03,
                0xece2c8ff,
                Mat::Bone,
            );
            m.seg(
                (-0.4, -0.22),
                (-0.36, -0.2),
                0.105,
                0.1,
                0x6a5038ff,
                Mat::Matte,
            );
        }
        "wine" => {
            // a dark green bottle, sealed with wax, a pale label
            let glass = 0x24402cff;
            m.seg((0.0, -0.36), (0.0, 0.06), 0.16, 0.16, glass, Mat::Metal);
            m.seg((0.0, 0.06), (0.0, 0.2), 0.16, 0.06, glass, Mat::Metal);
            m.seg((0.0, 0.2), (0.0, 0.36), 0.055, 0.05, glass, Mat::Metal);
            m.seg(
                (0.0, 0.34),
                (0.0, 0.42),
                0.062,
                0.062,
                0x7a1a24ff,
                Mat::Matte,
            );
            m.seg3(
                [-0.12, -0.18, 0.12],
                [0.12, -0.18, 0.12],
                0.07,
                0.07,
                0xd8ccacff,
                Mat::Matte,
            );
        }
        "ale" => {
            // a pewter tankard with a wooden handle and a head of foam
            let pewter = 0x8a8e94ff;
            m.seg((0.0, -0.32), (0.0, 0.22), 0.2, 0.18, pewter, Mat::Metal);
            for v in [-0.26f32, 0.14] {
                m.seg3(
                    [0.0, v, 0.0],
                    [0.0, v + 0.03, 0.0],
                    0.215,
                    0.205,
                    shade_col(pewter, 0.7),
                    Mat::Metal,
                );
            }
            m.seg((0.16, 0.12), (0.34, 0.06), 0.035, 0.035, WOOD, Mat::Matte);
            m.seg((0.34, 0.06), (0.32, -0.2), 0.035, 0.035, WOOD, Mat::Matte);
            m.seg((0.32, -0.2), (0.16, -0.22), 0.035, 0.035, WOOD, Mat::Matte);
            m.seg(
                (-0.08, 0.27),
                (0.08, 0.27),
                0.14,
                0.14,
                0xe8dcc0ff,
                Mat::Matte,
            );
            m.ball((-0.12, 0.3), 0.07, 0xf0e8d0ff, Mat::Matte);
        }
        "shroud" => {
            // a fold of grey-violet gauze, faintly lit at its hem
            let cloth = 0x5a5878ff;
            m.seg((-0.3, 0.25), (0.25, 0.3), 0.1, 0.08, cloth, Mat::Hair);
            m.seg(
                (-0.25, 0.1),
                (0.3, -0.05),
                0.16,
                0.12,
                shade_col(cloth, 0.85),
                Mat::Hair,
            );
            m.seg(
                (-0.3, -0.15),
                (0.2, -0.3),
                0.12,
                0.08,
                shade_col(cloth, 0.7),
                Mat::Hair,
            );
            m.seg(
                (-0.28, -0.32),
                (0.22, -0.38),
                0.03,
                0.03,
                0xa8b8ffff,
                Mat::Glow,
            );
        }
        "oil" => {
            // a squat stoneware flask, glazed dark, a twist of rag in its neck
            let clay = 0x6a4a30ff;
            m.ball((0.0, -0.12), 0.3, clay, Mat::Matte);
            m.seg((0.0, -0.32), (0.0, -0.02), 0.27, 0.29, clay, Mat::Matte);
            m.seg3(
                [0.0, -0.05, 0.0],
                [0.0, 0.0, 0.0],
                0.3,
                0.3,
                shade_col(clay, 0.75),
                Mat::Matte,
            );
            m.seg(
                (0.0, 0.12),
                (0.0, 0.3),
                0.1,
                0.08,
                shade_col(clay, 0.9),
                Mat::Matte,
            );
            m.seg((0.0, 0.3), (0.0, 0.42), 0.07, 0.05, 0xb8a888ff, Mat::Hair);
            // oil sheen down the side
            m.seg(
                (-0.18, -0.05),
                (-0.2, -0.25),
                0.03,
                0.02,
                0xd8a040ff,
                Mat::Metal,
            );
        }
        "bread" => {
            // a dark round loaf, scored across the top
            let crust = 0x7a4a22ff;
            m.seg((-0.3, -0.08), (0.3, -0.08), 0.2, 0.2, crust, Mat::Matte);
            m.ball((0.0, 0.0), 0.22, shade_col(crust, 1.1), Mat::Matte);
            for h in [-0.16f32, 0.0, 0.16] {
                m.seg3(
                    [h - 0.06, 0.1, 0.16],
                    [h + 0.06, 0.16, 0.14],
                    0.02,
                    0.02,
                    0xc8a060ff,
                    Mat::Matte,
                );
            }
        }
        "ore" | "sa" | "silverore" | "goldore" | "mythrilore" => {
            let (c, fleck) = match name {
                "ore" => (0x4a4642ffu32, 0xc08a50ffu32),
                "silverore" => (0x46464cff, 0xe4e8eeff),
                "goldore" => (0x4a4440ff, 0xf2c43cff),
                "mythrilore" => (0x3e4450ff, 0xc8ecffff),
                _ => (0x8a8470ff, 0xd8c860ff),
            };
            for k in 0..7 {
                let h = (hsh(k, 3) - 0.5) * 0.55;
                let v = -0.2 + hsh(k, 4) * 0.3 - h.abs() * 0.3;
                let r = 0.15 + hsh(k, 5) * 0.09;
                m.ball(
                    (h, v),
                    r,
                    if k % 3 == 0 { shade_col(c, 1.2) } else { c },
                    Mat::Matte,
                );
                m.seg3(
                    [h + 0.04, v + 0.04, r * 0.8],
                    [h + 0.04, v + 0.04, r * 0.85],
                    0.03,
                    0.03,
                    fleck,
                    Mat::Metal,
                );
            }
        }
        "ingot" | "silver" | "mythril" => {
            let col = match name {
                "silver" => 0xd8dce4ffu32,
                "mythril" => 0xc4dcf0ff,
                _ => 0xa8acb4ff,
            };
            m.b.push(BoxP {
                c: [0.0, 0.0, 0.0],
                h: [0.4, 0.18, 0.08],
                yaw: -0.4,
                color: col,
                mat: Mat::Metal,
            });
            m.b.push(BoxP {
                c: [0.0, 0.0, 0.11],
                h: [0.34, 0.13, 0.04],
                yaw: -0.4,
                color: shade_col(col, 1.12),
                mat: Mat::Metal,
            });
        }
        "logs" => {
            for (v, d) in [(-0.15f32, 0.14f32), (-0.15, -0.14), (0.08, 0.0)] {
                m.seg3(
                    [-0.4, v, d],
                    [0.3, v + 0.04, d],
                    0.13,
                    0.13,
                    0x5a3a20ff,
                    Mat::Matte,
                );
                m.seg3(
                    [0.31, v + 0.04, d],
                    [0.32, v + 0.04, d],
                    0.11,
                    0.11,
                    0xb08a58ff,
                    Mat::Matte,
                );
            }
        }
        "ruby" | "sapphire" | "diamond" => {
            let c = match name {
                "ruby" => 0xc01828ffu32,
                "sapphire" => 0x2848c8ff,
                _ => 0xd8e8f0ff,
            };
            m.plate(
                -0.3,
                0.12,
                |v| {
                    if v > 0.0 {
                        0.28 - v
                    } else {
                        0.3 * (1.0 + v / 0.3)
                    }
                },
                c,
                Mat::Metal,
                0.07,
            );
            m.ball((-0.08, 0.02), 0.04, 0xffffffff, Mat::Glow);
        }
        "bp" => {
            m.ball((0.0, -0.05), 0.22, 0x1a1a22ff, Mat::Metal);
            m.ball((-0.06, 0.02), 0.04, 0xa0a0c0ff, Mat::Glow);
        }
        "bm" | "ns" => {
            let leaf = if name == "bm" { 0x6a2a1aff } else { 0x2a4a22ff };
            for k in 0..9 {
                let a = hsh(k, 11) * std::f32::consts::TAU;
                let r = hsh(k, 12) * 0.25;
                m.ball(
                    (a.cos() * r, -0.15 + a.sin() * r * 0.6),
                    0.1,
                    leaf,
                    Mat::Hair,
                );
            }
            if name == "ns" {
                for k in 0..5 {
                    m.ball(
                        ((hsh(k, 13) - 0.5) * 0.4, -0.05 + hsh(k, 14) * 0.25),
                        0.05,
                        0x4a1a5aff,
                        Mat::Metal,
                    );
                }
            }
        }
        "ga" => {
            for k in 0..5 {
                let a = (k as f32 - 2.0) * 0.12;
                m.seg(
                    (a, -0.25),
                    (a * 0.5, 0.05),
                    0.12,
                    0.06,
                    0xe8e0d0ff,
                    Mat::Matte,
                );
            }
            m.seg((0.0, 0.05), (0.03, 0.3), 0.04, 0.02, 0xb8b090ff, Mat::Matte);
        }
        "gi" | "mr" => {
            let c = if name == "gi" {
                0xc8a070ffu32
            } else {
                0x8a6a40ff
            };
            m.seg((0.0, 0.2), (0.0, -0.05), 0.09, 0.08, c, Mat::Matte);
            m.seg((0.0, -0.05), (-0.18, -0.4), 0.07, 0.02, c, Mat::Matte);
            m.seg((0.0, -0.05), (0.16, -0.38), 0.07, 0.02, c, Mat::Matte);
            if name == "mr" {
                for s in [-1.0f32, 0.0, 1.0] {
                    m.seg(
                        (0.0, 0.25),
                        (s * 0.18, 0.45),
                        0.06,
                        0.02,
                        0x3a6a2aff,
                        Mat::Matte,
                    );
                }
            }
        }
        "ss" => {
            for k in 0..6 {
                let a = k as f32 / 6.0 * std::f32::consts::PI;
                m.seg(
                    (a.cos() * 0.35, a.sin() * 0.35 - 0.1),
                    (-a.cos() * 0.35, -a.sin() * 0.35 - 0.1),
                    0.012,
                    0.012,
                    0xe8e8e0ff,
                    Mat::Glow,
                );
            }
            for r in [0.12f32, 0.24] {
                for k in 0..6 {
                    let a = k as f32 / 6.0 * std::f32::consts::TAU;
                    let a2 = (k + 1) as f32 / 6.0 * std::f32::consts::TAU;
                    m.seg(
                        (a.cos() * r, a.sin() * r - 0.1),
                        (a2.cos() * r, a2.sin() * r - 0.1),
                        0.01,
                        0.01,
                        0xd8d8d0ff,
                        Mat::Glow,
                    );
                }
            }
        }
        _ => {
            m.ball((0.0, 0.0), 0.25, color, Mat::Matte);
        }
    }
    (
        Figure {
            prims: m.p,
            boxes: m.b,
            pitch: 0.0,
            roll: 0.0,
            lift: 0.0,
        },
        scale,
    )
}

/// Bake every icon, cropped to its pixels and centred in a 48×48 cell.
pub fn bake_icons(color_of: impl Fn(&str) -> u32) -> Atlas {
    let n = ICONS.len();
    let cols = 16;
    let rows = n.div_ceil(cols);
    let (w, h) = (ICON * cols, ICON * rows);
    let mut rgba = vec![0u8; w * h * 4];
    let (bw, bh) = (128usize, 128usize);
    for (k, name) in ICONS.iter().enumerate() {
        let mut s = 0.0;
        let mut buf = vec![0u8; bw * bh * 4];
        let mut bb = (0, 0, 0, 0);
        for pass in 0..2 {
            let (fig, s0) = model(name, color_of(name));
            if pass == 0 {
                s = s0;
            }
            buf.iter_mut().for_each(|b| *b = 0);
            render_frame(
                s,
                (64.0, 110.0),
                fig,
                (1.0, 0.0),
                &mut buf,
                bw,
                0,
                0,
                bw,
                bh,
            );
            let (mut x0, mut y0, mut x1, mut y1) = (bw, bh, 0, 0);
            for y in 0..bh {
                for x in 0..bw {
                    if buf[(y * bw + x) * 4 + 3] > 0 {
                        x0 = x0.min(x);
                        y0 = y0.min(y);
                        x1 = x1.max(x + 1);
                        y1 = y1.max(y + 1);
                    }
                }
            }
            bb = (x0, y0, x1, y1);
            let big = (x1.saturating_sub(x0)).max(y1.saturating_sub(y0));
            if big <= ICON - 4 || big == 0 {
                break;
            }
            s *= (ICON - 5) as f32 / big as f32;
        }
        let (x0, y0, x1, y1) = bb;
        if x1 <= x0 {
            continue;
        }
        let (cw, ch) = ((x1 - x0).min(ICON), (y1 - y0).min(ICON));
        let (ox, oy) = (
            (k % cols) * ICON + (ICON - cw) / 2,
            (k / cols) * ICON + (ICON - ch) / 2,
        );
        for y in 0..ch {
            for x in 0..cw {
                let si = ((y0 + y) * bw + x0 + x) * 4;
                let di = ((oy + y) * w + ox + x) * 4;
                rgba[di..di + 4].copy_from_slice(&buf[si..si + 4]);
            }
        }
    }
    Atlas {
        w,
        h,
        fw: ICON,
        fh: ICON,
        rgba,
    }
}
