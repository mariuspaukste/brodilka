//! Procedural textures and the 256-colour palette, generated at start-up.
//! Ground textures are 128x64 and periodic, which matches the 2:1 diamond
//! lattice, so the host can use them as world-anchored repeating patterns and
//! no tile grid is visible (as in Ultima VIII's rendered terrain).

pub const TEX_GRASS: u32 = 0;
pub const TEX_DIRT: u32 = 1;
pub const TEX_SAND: u32 = 2;
pub const TEX_FLAG: u32 = 3;
pub const TEX_FLOOR: u32 = 4;
pub const TEX_WATER: u32 = 5;
pub const TEX_CAVE: u32 = 6;
pub const TEX_ROCK: u32 = 7;
pub const TEX_BRIDGE: u32 = 8;
pub const TEX_CLIFF: u32 = 9;
pub const TEX_BRICK: u32 = 10;
pub const TEX_WOODWALL: u32 = 11;
pub const TEX_PLASTER: u32 = 12;
pub const TEX_ASHLAR: u32 = 13;
/// the tropics: lush jungle grass, red laterite earth, red sandstone flags
pub const TEX_JUNGLE: u32 = 14;
pub const TEX_LATERITE: u32 = 15;
pub const TEX_REDFLAG: u32 = 16;
/// the south's walls: red sandstone blocks, and lime-wash over plaster
pub const TEX_SANDSTONE: u32 = 17;
pub const TEX_LIMEWASH: u32 = 18;
/// the Ethereal Void's starfield, under its isles
pub const TEX_STARS: u32 = 19;
/// the pale stone of the Void's isles
pub const TEX_ASTRAL: u32 = 20;
/// the desert's wind-rippled sand
pub const TEX_DUNE: u32 = 21;
/// the desert's stony pavement: gravel on hard brown earth
pub const TEX_HAMADA: u32 = 22;
/// the dressed brown stone of Shabwa's tower houses and walls
pub const TEX_YSTONE: u32 = 23;
/// Shabwa's paving
pub const TEX_DFLAG: u32 = 24;
/// a ploughed field: furrows of turned earth
pub const TEX_FIELD: u32 = 25;
/// the mountains' bedded rock: courses of broken blocks, laid along a slope
pub const TEX_CRAG: u32 = 26;
/// the North's grass through the year: fresh in spring, browned and strewn
/// with fallen leaves in autumn, under snow in winter; and bare earth frozen,
/// snow lying in its hollows
pub const TEX_GRASS_SPRING: u32 = 27;
pub const TEX_GRASS_AUTUMN: u32 = 28;
pub const TEX_SNOW: u32 = 29;
pub const TEX_SNOWDIRT: u32 = 30;
/// the empires (`world/empires.rs`): Rome's sun-dried grass, tawny with
/// poppies in it, and China's deep green, plum petals blown over it; Rome's
/// pale paving; Rome's red brick and China's grey; white marble
pub const TEX_GRASS_DRY: u32 = 31;
pub const TEX_GRASS_LUSH: u32 = 32;
pub const TEX_RFLAG: u32 = 33;
pub const TEX_ROMBRICK: u32 = 34;
pub const TEX_GREYBRICK: u32 = 35;
pub const TEX_MARBLE: u32 = 36;
/// Velaquara (`world/vela.rs`): the wave mosaic of its walks and squares,
/// little stones of cream and basalt set in broad swells; the granite of
/// its quays; the fanned basalt setts of its avenues; its gardens' lawns,
/// flowering; their paths of crushed shell; the stucco of its houses; and
/// the patterned tiles of their floors
pub const TEX_VWAVE: u32 = 37;
pub const TEX_VQUAY: u32 = 38;
pub const TEX_VSETT: u32 = 39;
pub const TEX_VLAWN: u32 = 40;
pub const TEX_SHELL: u32 = 41;
pub const TEX_STUCCO: u32 = 42;
pub const TEX_VFLOOR: u32 = 43;
/// a bridge's deck: weathered boards laid along either axis
/// (`render/bridge.rs`)
pub const TEX_DECK_X: u32 = 44;
pub const TEX_DECK_Y: u32 = 45;

pub struct Texture {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d)
        ^ (y as u32).wrapping_mul(0x1656_67b1)
        ^ s.wrapping_mul(0x9e37_79b9);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65536.0
}

/// periodic value noise over a w x h domain with the given cell size
fn pnoise(x: f32, y: f32, cell: f32, w: usize, h: usize, s: u32) -> f32 {
    let gw = (w as f32 / cell).round().max(1.0) as i32;
    let gh = (h as f32 / cell).round().max(1.0) as i32;
    let (fx, fy) = (x / cell, y / cell);
    let (xi, yi) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - xi as f32, fy - yi as f32);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let g = |a: i32, b: i32| hash(a.rem_euclid(gw), b.rem_euclid(gh), s);
    let top = g(xi, yi) + (g(xi + 1, yi) - g(xi, yi)) * sx;
    let bot = g(xi, yi + 1) + (g(xi + 1, yi + 1) - g(xi, yi + 1)) * sx;
    top + (bot - top) * sy
}
fn fbm(x: f32, y: f32, w: usize, h: usize, s: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    for (o, cell) in [32.0, 16.0, 8.0, 4.0].iter().enumerate() {
        sum += pnoise(x, y, *cell, w, h, s + o as u32 * 77) * amp;
        norm += amp;
        amp *= 0.55;
    }
    sum / norm
}

fn rgb(c: u32) -> [f32; 3] {
    [
        ((c >> 16) & 255) as f32,
        ((c >> 8) & 255) as f32,
        (c & 255) as f32,
    ]
}

struct Img {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}
impl Img {
    fn new(w: usize, h: usize) -> Img {
        Img {
            w,
            h,
            px: vec![[0.0; 3]; w * h],
        }
    }
    fn at(&mut self, x: i32, y: i32) -> &mut [f32; 3] {
        let (x, y) = (
            x.rem_euclid(self.w as i32) as usize,
            y.rem_euclid(self.h as i32) as usize,
        );
        &mut self.px[y * self.w + x]
    }
    fn mul(&mut self, x: i32, y: i32, k: f32) {
        let p = self.at(x, y);
        for c in p.iter_mut() {
            *c *= k;
        }
    }
    fn set(&mut self, x: i32, y: i32, c: [f32; 3]) {
        *self.at(x, y) = c;
    }
    fn fill_noise(&mut self, base: u32, lo: f32, hi: f32, s: u32) {
        let b = rgb(base);
        for y in 0..self.h {
            for x in 0..self.w {
                let n = fbm(x as f32, y as f32, self.w, self.h, s);
                let k = lo + (hi - lo) * n;
                self.px[y * self.w + x] = [b[0] * k, b[1] * k, b[2] * k];
            }
        }
    }
    fn done(self) -> Texture {
        let mut rgba = Vec::with_capacity(self.w * self.h * 4);
        for p in self.px {
            rgba.extend_from_slice(&[
                p[0].clamp(0.0, 255.0) as u8,
                p[1].clamp(0.0, 255.0) as u8,
                p[2].clamp(0.0, 255.0) as u8,
                255,
            ]);
        }
        Texture {
            w: self.w,
            h: self.h,
            rgba,
        }
    }
}

/// Jungle floor: a deep wet emerald and a bright one in broad patches,
/// broad leaves catching the light, ferns, and fallen blossom.
fn jungle() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let (deep, bright) = (rgb(0x1e4024), rgb(0x3a5c28));
    for y in 0..h {
        for x in 0..w {
            let big = pnoise(x as f32, y as f32, 32.0, w, h, 41);
            let fine = fbm(x as f32, y as f32, w, h, 42);
            let t = (big * 1.4 - 0.2).clamp(0.0, 1.0);
            let k = 0.74 + fine * 0.46;
            m.px[y * w + x] = [
                (deep[0] + (bright[0] - deep[0]) * t) * k,
                (deep[1] + (bright[1] - deep[1]) * t) * k,
                (deep[2] + (bright[2] - deep[2]) * t) * k,
            ];
        }
    }
    // broad leaves: a lit oval over a shadowed one
    for i in 0..150 {
        let (x, y) = (
            (hash(i, 1, 43) * w as f32) as i32,
            (hash(i, 2, 43) * h as f32) as i32,
        );
        let lean = if i % 2 == 0 { 1 } else { -1 };
        for j in 0..3 {
            m.mul(x + j * lean, y + 1, 0.62);
            m.mul(x + j * lean, y, 1.3 + j as f32 * 0.05);
        }
        m.mul(x + 3 * lean, y - 1, 1.2);
    }
    // tall blades
    for i in 0..300 {
        let (x, y) = (
            (hash(i, 3, 44) * w as f32) as i32,
            (hash(i, 4, 44) * h as f32) as i32,
        );
        let len = 2 + (hash(i, 5, 44) * 4.0) as i32;
        for j in 0..len {
            m.mul(x, y - j, if j == len - 1 { 1.5 } else { 1.1 });
        }
    }
    // fallen blossom: hibiscus red, frangipani white, marigold
    for i in 0..18 {
        let (x, y) = (
            (hash(i, 9, 45) * w as f32) as i32,
            (hash(i, 8, 45) * h as f32) as i32,
        );
        let c = [0xc02a2a, 0xe8e0c8, 0xe89a20][i as usize % 3];
        m.set(x, y, rgb(c));
        m.set(x + 1, y, rgb(c));
        m.mul(x, y + 1, 0.55);
    }
    m.done()
}

/// Lime-wash over plaster: a warm cream, stained darker towards the foot,
/// patches flaking to the ochre beneath.
fn limewash() -> Texture {
    let (w, h) = (64usize, 64usize);
    let mut m = Img::new(w, h);
    m.fill_noise(0xc8b48a, 0.88, 1.08, 47);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let blotch = fbm(x as f32, y as f32, w, h, 48);
            if blotch > 0.68 {
                m.mul(x, y, 0.82);
            }
            if hash(x, y, 49) < 0.02 {
                m.mul(x, y, 0.9);
            }
        }
    }
    m.done()
}

fn grass() -> Texture {
    grass_of(0x37441f, 0x55542a, &[0xc8c4a8, 0xc8b040, 0x7a6aa8], 14).done()
}

/// Spring's grass: fresher and brighter, starred with flowers, daisies,
/// primroses, cowslips and violets.
fn grass_spring() -> Texture {
    grass_of(
        0x36501f,
        0x5a6a2a,
        &[0xe8e4d0, 0xe0c850, 0x8a6ab8, 0xf0b8c4],
        40,
    )
    .done()
}

/// Autumn's grass: gone tawny and olive, dead leaves blown over it.
fn grass_autumn() -> Texture {
    let mut m = grass_of(0x3c3e1e, 0x6a5a2a, &[0x8a6a3a], 4);
    let (w, h) = (m.w, m.h);
    for i in 0..90 {
        let (x, y) = (
            (hash(i, 31, 5) * w as f32) as i32,
            (hash(i, 32, 5) * h as f32) as i32,
        );
        let c = rgb([0x9a3a14, 0xb8642a, 0xc89034, 0x7a3a1a, 0xa85a1a][i as usize % 5]);
        m.set(x, y, c);
        if i % 2 == 0 {
            m.set(x + 1, y, c);
        }
        if i % 3 == 0 {
            m.set(x, y - 1, [c[0] * 1.15, c[1] * 1.15, c[2] * 1.1]);
        }
        m.mul(x, y + 1, 0.7);
    }
    m.done()
}

/// Snow over the ground: a blue-white ground in soft drifts, their lee sides
/// cool and blue, the odd blade or dead stalk standing up through it, and
/// sparkles where the light catches.
fn snow() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let (shade, lit) = (rgb(0x9098a8), rgb(0xcdd2da));
    for y in 0..h {
        for x in 0..w {
            let big = pnoise(x as f32, y as f32, 32.0, w, h, 51);
            let fine = fbm(x as f32, y as f32, w, h, 52);
            let t = (big * 1.5 - 0.2).clamp(0.0, 1.0);
            let k = 0.94 + fine * 0.1;
            m.px[y * w + x] = [
                (shade[0] + (lit[0] - shade[0]) * t) * k,
                (shade[1] + (lit[1] - shade[1]) * t) * k,
                (shade[2] + (lit[2] - shade[2]) * t) * k,
            ];
        }
    }
    // drifts: a lit crest with a blue hollow in its lee
    for i in 0..40 {
        let (x, y) = (
            (hash(i, 1, 53) * w as f32) as i32,
            (hash(i, 2, 53) * h as f32) as i32,
        );
        let len = 4 + (hash(i, 3, 53) * 6.0) as i32;
        for j in 0..len {
            m.mul(x + j, y, 1.06);
            m.mul(x + j, y + 1, 0.9);
        }
    }
    // stalks and blades through the snow
    for i in 0..16 {
        let (x, y) = (
            (hash(i, 4, 54) * w as f32) as i32,
            (hash(i, 5, 54) * h as f32) as i32,
        );
        let c = rgb([0x4a4a2a, 0x6a5a34, 0x3a3e22][i as usize % 3]);
        let len = 1 + (hash(i, 6, 54) * 3.0) as i32;
        for j in 0..len {
            m.set(x + if j == len - 1 { i % 2 * 2 - 1 } else { 0 }, y - j, c);
        }
        m.mul(x + 1, y + 1, 0.88);
    }
    for i in 0..20 {
        let (x, y) = (
            (hash(i, 7, 55) * w as f32) as i32,
            (hash(i, 8, 55) * h as f32) as i32,
        );
        m.set(x, y, rgb(0xeef0f4));
    }
    m.done()
}

/// Bare earth in winter, trodden and frozen hard: rimed pale in soft
/// patches, flecked with snow caught in its hollows.
fn snowdirt() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    m.fill_noise(0x4e4034, 0.72, 1.15, 56);
    let rime = rgb(0x8e96a8);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let n = pnoise(x as f32, y as f32, 32.0, w, h, 57);
            let t = (n * 0.7 - 0.05).clamp(0.0, 0.5);
            let p = m.at(x, y);
            *p = [
                p[0] + (rime[0] - p[0]) * t,
                p[1] + (rime[1] - p[1]) * t,
                p[2] + (rime[2] - p[2]) * t,
            ];
            if hash(x, y, 58) < 0.03 {
                m.mul(x, y, 0.85);
            }
        }
    }
    // snow in the hollows: small clusters, lit on top, a shadow under
    for i in 0..110 {
        let (x, y) = (
            (hash(i, 1, 59) * w as f32) as i32,
            (hash(i, 2, 59) * h as f32) as i32,
        );
        let n = 1 + (hash(i, 3, 59) * 3.0) as i32;
        for j in 0..n {
            m.set(x + j, y, rgb(0xb8bcc8));
        }
        m.set(x + n / 2, y - 1, rgb(0xd0d4dc));
        m.mul(x, y + 1, 0.8);
    }
    m.done()
}

/// Grass of two greens in broad patches, `deep` a cool one and `warm` a
/// sunlit olive, tufted, with `n` tiny flowers of the colours `flowers`.
fn grass_of(deep: u32, warm: u32, flowers: &[u32], n: i32) -> Img {
    // two greens in broad patches: a deep, cool one and a warm, sunlit olive
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let (deep, warm) = (rgb(deep), rgb(warm));
    for y in 0..h {
        for x in 0..w {
            let big = pnoise(x as f32, y as f32, 32.0, w, h, 11);
            let fine = fbm(x as f32, y as f32, w, h, 1);
            let t = (big * 1.3 - 0.15).clamp(0.0, 1.0);
            let k = 0.86 + fine * 0.26;
            m.px[y * w + x] = [
                (deep[0] + (warm[0] - deep[0]) * t) * k,
                (deep[1] + (warm[1] - deep[1]) * t) * k,
                (deep[2] + (warm[2] - deep[2]) * t) * k,
            ];
        }
    }
    // tufts, as a pixel artist draws them: three to five blades fanned out
    // from one root, each a lit tip over a body over a shaded foot, and a
    // little shadow pooled under the clump
    for i in 0..120 {
        let (x, y) = (
            (hash(i, 1, 2) * w as f32) as i32,
            (hash(i, 2, 2) * h as f32) as i32,
        );
        for dx in -1..=1 {
            m.mul(x + dx, y + 1, 0.74);
        }
        let blades = 2 + (hash(i, 3, 2) * 3.0) as i32;
        for b in 0..blades {
            // fanned, a pixel of ground between each: the middle ones upright
            // and tallest, the outer ones leaning out and shorter
            let off = b * 2 - (blades - 1);
            let len = (5 - off.abs() + (hash(i, b + 10, 2) * 2.0) as i32).max(2);
            for j in 0..len {
                let k = if j == len - 1 {
                    1.7
                } else if j == 0 {
                    0.78
                } else {
                    1.3
                };
                let lean = if j * 2 >= len { off.signum() } else { 0 };
                m.mul(x + off / 2 + lean, y - j, k);
            }
        }
    }
    // and single stray blades between the tufts
    for i in 0..160 {
        let (x, y) = (
            (hash(i, 21, 2) * w as f32) as i32,
            (hash(i, 22, 2) * h as f32) as i32,
        );
        m.mul(x, y, 0.8);
        m.mul(x, y - 1, 1.15);
        m.mul(x + if i % 2 == 0 { 1 } else { -1 }, y - 2, 1.4);
    }
    // clover and moss in small darker clumps
    for i in 0..26 {
        let (x, y) = (
            (hash(i, 4, 3) * w as f32) as i32,
            (hash(i, 5, 3) * h as f32) as i32,
        );
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (1, -1)] {
            m.mul(x + dx, y + dy, 0.72);
        }
        m.mul(x, y - 1, 1.25);
    }
    // a few tiny flowers: white, butter-yellow, harebell
    for i in 0..n {
        let (x, y) = (
            (hash(i, 9, 3) * w as f32) as i32,
            (hash(i, 8, 3) * h as f32) as i32,
        );
        let c = flowers[i as usize % flowers.len()];
        m.set(x, y, rgb(c));
        m.mul(x, y + 1, 0.6);
    }
    m
}

/// A small stone as a pixel artist sets one down: a little blob of
/// `size` (1 to 3) with its top-left catching the light, its underside in
/// shade, and its shadow cast down and to the right on the ground.
fn stone(m: &mut Img, x: i32, y: i32, size: i32, tone: f32) {
    let shape: &[(i32, i32)] = match size {
        1 => &[(0, 0)],
        2 => &[(0, 0), (1, 0), (0, 1), (1, 1)],
        _ => &[
            (1, 0),
            (2, 0),
            (0, 1),
            (1, 1),
            (2, 1),
            (3, 1),
            (1, 2),
            (2, 2),
        ],
    };
    // the cast shadow first, then the stone over it
    for &(dx, dy) in shape {
        m.mul(x + dx + 1, y + dy + 1, 0.72);
    }
    let bottom = shape.iter().map(|p| p.1).max().unwrap_or(0);
    let left = |dy: i32| {
        shape
            .iter()
            .filter(|p| p.1 == dy)
            .map(|p| p.0)
            .min()
            .unwrap_or(0)
    };
    for &(dx, dy) in shape {
        let k = if dy == 0 && dx == left(0) || size == 1 {
            tone * 1.3
        } else if dy == bottom && size > 1 {
            tone * 0.78
        } else {
            tone
        };
        m.mul(x + dx, y + dy, k);
    }
}

fn dirt(base: u32, s: u32) -> Texture {
    let mut m = Img::new(128, 64);
    m.fill_noise(base, 0.72, 1.22, s);
    // stones of a few sizes, lit on top with a shadow cast beneath, and
    // more of them in little drifts than alone
    for i in 0..34 {
        let (cx, cy) = (
            (hash(i, 1, s) * 128.0) as i32,
            (hash(i, 2, s) * 64.0) as i32,
        );
        let n = 1 + (hash(i, 4, s) * 3.0) as i32;
        for j in 0..n {
            let (x, y) = (
                cx + (hash(i, j + 20, s) * 7.0) as i32 - 3,
                cy + (hash(i, j + 30, s) * 4.0) as i32 - 2,
            );
            let size = if j == 0 {
                1 + (hash(i, 3, s) * 2.6) as i32
            } else {
                1
            };
            stone(&mut m, x, y, size, 1.15 + hash(i, j + 40, s) * 0.25);
        }
    }
    // ruts and cracks wandering along the ground
    for i in 0..7 {
        let (mut x, mut y) = (
            (hash(i, 5, s) * 128.0) as i32,
            (hash(i, 6, s) * 64.0) as i32,
        );
        for j in 0..18 {
            m.mul(x, y, 0.6);
            m.mul(x, y - 1, 1.12);
            x += 1;
            if hash(i, j, s + 9) < 0.4 {
                y += if hash(i, j, s + 7) < 0.5 { 1 } else { -1 };
            }
        }
    }
    // dry grass at the edges of the track
    for i in 0..30 {
        let (x, y) = (
            (hash(i, 11, s) * 128.0) as i32,
            (hash(i, 12, s) * 64.0) as i32,
        );
        m.set(x, y, rgb(0x5a5a2a));
        m.set(x, y - 1, rgb(0x7a7238));
    }
    m.done()
}

fn sand() -> Texture {
    let mut m = Img::new(128, 64);
    m.fill_noise(0x7e6e44, 0.88, 1.12, 5);
    let tau = std::f32::consts::TAU;
    for y in 0..64 {
        for x in 0..128 {
            let (fx, fy) = (x as f32 / 128.0, y as f32 / 64.0);
            // wind ripples running along the iso x axis, but wavering and
            // broken, never ruled like planks (every term repeats with the
            // tile, so it still tiles)
            let wob =
                3.0 * (tau * (2.0 * fx + fy)).sin() + 2.0 * (tau * (3.0 * fx - 2.0 * fy)).sin();
            let u = y as f32 - x as f32 * 0.5 + wob;
            let r = (u * std::f32::consts::PI / 8.0).sin();
            let amp = 0.55 + 0.45 * (tau * (fx + 2.0 * fy)).sin() * (tau * (2.0 * fx - fy)).cos();
            m.mul(x, y, 1.0 + r * 0.085 * amp);
            // the crests catch the light, the lee falls dark, in short runs
            if hash(x / 6, y, 7) < 0.7 * amp {
                if r > 0.88 {
                    m.mul(x, y, 1.07);
                } else if r < -0.9 {
                    m.mul(x, y, 0.94);
                }
            }
            // damp and dry patches
            let blot = (tau * (fx * 2.0 + fy)).sin() * (tau * (fy * 2.0 - fx * 3.0)).cos();
            m.mul(x, y, 1.0 + blot * 0.04);
        }
    }
    // shells and pebbles washed up, a few, each a clean little shape
    for i in 0..16 {
        let (x, y) = (
            (hash(i, 1, 13) * 128.0) as i32,
            (hash(i, 2, 13) * 64.0) as i32,
        );
        if i % 3 == 0 {
            stone(&mut m, x, y, 2, 0.85);
        } else {
            stone(&mut m, x, y, 1, 1.2);
        }
    }
    m.done()
}

/// irregular flagstones from periodic Voronoi cells, each bevelled: the edges
/// facing the upper-left light catch it, the far edges fall into shadow
fn flag() -> Texture {
    flag_of(0x4e4a44, 11)
}

fn flag_of(base: u32, s: u32) -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let pts: Vec<(f32, f32, f32)> = (0..52)
        .map(|i| {
            (
                hash(i, 1, s) * w as f32,
                hash(i, 2, s) * h as f32,
                0.78 + hash(i, 3, s) * 0.4,
            )
        })
        .collect();
    let b = rgb(base);
    for y in 0..h {
        for x in 0..w {
            let (mut d1, mut d2, mut best, mut v) = (1e9f32, 1e9f32, 0usize, (0.0f32, 0.0f32));
            for (k, &(px, py, _)) in pts.iter().enumerate() {
                for ox in [-1.0f32, 0.0, 1.0] {
                    for oy in [-1.0f32, 0.0, 1.0] {
                        let dx = x as f32 - (px + ox * w as f32);
                        let dy = (y as f32 - (py + oy * h as f32)) * 2.0;
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                            best = k;
                            v = (dx, dy);
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                }
            }
            // the face in a few flat tones, as a pixel artist would lay it,
            // with sparse grit and a pit here and there
            let n = fbm(x as f32, y as f32, w, h, 12);
            let tone = if n < 0.4 {
                0.9
            } else if n > 0.62 {
                1.07
            } else {
                1.0
            };
            let g = hash(x as i32, y as i32, 13);
            let grit = if g < 0.05 {
                0.84
            } else if g > 0.975 {
                1.12
            } else {
                1.0
            };
            let edge = d2 - d1;
            let mut k = pts[best].2 * tone * grit;
            let len = (v.0 * v.0 + v.1 * v.1).sqrt().max(0.01);
            let lit = (-v.0 - v.1 * 0.5) / len;
            if edge < 1.2 {
                k = 0.34;
            } else if edge < 2.6 {
                // a hard one-texel bevel: the rim facing the light catches
                // it, the far rim drops into shadow
                if lit > 0.25 {
                    k *= 1.3;
                } else if lit < -0.25 {
                    k *= 0.66;
                }
            } else if edge < 4.0 && lit < -0.25 {
                k *= 0.86;
            }
            // each stone a little warmer or cooler than the next
            let hue = hash(best as i32, 4, s) * 0.1 - 0.05;
            m.px[y * w + x] = [b[0] * k * (1.0 + hue), b[1] * k, b[2] * k * (1.0 - hue)];
        }
    }
    m.done()
}

fn planks(base: u32, along_x: bool, s: u32) -> Texture {
    let mut m = Img::new(128, 64);
    let b = rgb(base);
    for y in 0..64i32 {
        for x in 0..128i32 {
            let v = if along_x {
                y as f32 - x as f32 * 0.5
            } else {
                y as f32 + x as f32 * 0.5
            };
            let idx = (v / 8.0).floor() as i32;
            let within = v.rem_euclid(8.0);
            let grain = pnoise(x as f32, y as f32 * 4.0, 8.0, 128, 256, s) * 0.25;
            // each board is laid in lengths of 64 px, butted end to end, the
            // joints staggered from board to board; each length its own shade
            let row = idx.rem_euclid(8);
            let off = (hash(row, 1, s) * 64.0).floor();
            let along = (x as f32 - off).rem_euclid(128.0);
            let piece = (along / 64.0) as i32;
            let mut k = 0.8 + hash(row, piece + 2, s) * 0.3 + grain;
            let end = along.rem_euclid(64.0);
            if within < 1.0 {
                k = 0.4;
            } else if end < 1.0 {
                k = 0.45;
            } else if end < 2.0 || within < 2.0 {
                k *= 1.12;
            } else if (end - 3.0).abs() < 0.5
                && (within - 4.0).abs() < 2.5
                && (within as i32) % 3 == 1
            {
                // a nail head by the joint
                k *= 0.55;
            }
            *m.at(x, y) = [b[0] * k, b[1] * k, b[2] * k];
        }
    }
    m.done()
}

fn water() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    m.fill_noise(0x123038, 0.72, 1.18, 21);
    for y in 0..h {
        for x in 0..w {
            // long low swells running along the iso x axis
            let a = (y as f32 - x as f32 * 0.5) * std::f32::consts::TAU / 16.0;
            let swell = a.sin() * 0.08 + (a * 2.0 + 1.3).sin() * 0.04;
            m.mul(x as i32, y as i32, 1.0 + swell);
        }
    }
    // wavelets, as a pixel artist paints open water: each a low arch of
    // pale crest over a dark trough, scattered in loose rows, brighter at
    // the arch's top where it catches the sky
    let mut i = 0;
    for row in 0..8 {
        let ry = row as f32 * h as f32 / 8.0;
        for k in 0..5 {
            i += 1;
            if hash(i, 5, 22) < 0.2 {
                continue;
            }
            let x = ((k as f32 + hash(i, 1, 22)) * w as f32 / 5.0 + row as f32 * 13.0) as i32;
            let y = (ry + hash(i, 2, 22) * 5.0) as i32;
            let len = 6 + (hash(i, 3, 22) * 10.0) as i32;
            let bright = hash(i, 4, 22);
            for j in 0..len {
                let u = (j as f32 + 0.5) / len as f32 * 2.0 - 1.0;
                let lift = ((1.0 - u * u) * 1.2).round() as i32;
                let top = u.abs() < 0.4;
                let crest = if top && bright > 0.6 {
                    0x6a9a9c
                } else if top || u.abs() < 0.7 {
                    0x3e6a72
                } else {
                    0x26505a
                };
                m.set(x + j, y - lift, rgb(crest));
                m.mul(x + j, y - lift + 1, 0.66);
                m.mul(x + j, y - lift + 2, 0.86);
            }
        }
    }
    // glints of sky
    for i in 0..10 {
        let (x, y) = (
            (hash(i, 7, 23) * w as f32) as i32,
            (hash(i, 8, 23) * h as f32) as i32,
        );
        m.set(x, y, rgb(0xa8c8c8));
    }
    m.done()
}

fn rock() -> Texture {
    let mut m = Img::new(128, 64);
    m.fill_noise(0x5e5650, 0.65, 1.25, 31);
    // cracks
    for i in 0..9 {
        let (mut x, mut y) = (
            (hash(i, 7, 33) * 128.0) as i32,
            (hash(i, 8, 33) * 64.0) as i32,
        );
        for j in 0..12 {
            m.mul(x, y, 0.55);
            m.mul(x + 1, y + 1, 1.15);
            x += if hash(i, j, 34) < 0.5 { 1 } else { -1 };
            y += 1;
        }
    }
    // lichen: grey-green and rust blotches
    for i in 0..40 {
        let (x, y) = (
            (hash(i, 1, 32) * 128.0) as i32,
            (hash(i, 2, 32) * 64.0) as i32,
        );
        let c = match i % 5 {
            0 => 0x5a6a34,
            1 => 0x7a5a34,
            _ => 0x7a7268,
        };
        m.set(x, y, rgb(c));
        m.set(x + 1, y, rgb(c));
        m.mul(x + 1, y + 1, 0.6);
    }
    m.done()
}

/// a natural rock face: irregular boulders packed in earth, each lit along its
/// upper rim and shadowed at its foot
fn cliff() -> Texture {
    let (w, h) = (64usize, 64usize);
    let mut m = Img::new(w, h);
    let rock = rgb(0x5e5448);
    let earth = rgb(0x3e3024);
    let pts: Vec<(f32, f32, f32)> = (0..22)
        .map(|i| {
            (
                hash(i, 1, 48) * w as f32,
                hash(i, 2, 48) * h as f32,
                0.78 + hash(i, 3, 48) * 0.35,
            )
        })
        .collect();
    for y in 0..h {
        for x in 0..w {
            let (mut d1, mut d2, mut best, mut v) = (1e9f32, 1e9f32, 0usize, (0.0f32, 0.0f32));
            for (k, &(px, py, _)) in pts.iter().enumerate() {
                for ox in [-1.0f32, 0.0, 1.0] {
                    for oy in [-1.0f32, 0.0, 1.0] {
                        let dx = (x as f32 - (px + ox * w as f32)) * 0.75;
                        let dy = y as f32 - (py + oy * h as f32);
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                            best = k;
                            v = (dx, dy);
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                }
            }
            let n = fbm(x as f32, y as f32, w, h, 42);
            let edge = d2 - d1;
            let (c, k) = if edge < 1.3 {
                (earth, 0.6 + n * 0.3)
            } else {
                let len = (v.0 * v.0 + v.1 * v.1).sqrt().max(0.01);
                // rounded boulder: lit toward the top, dark toward the foot
                let up = -v.1 / len;
                let rim = (1.0 - ((edge - 1.3) / 5.0).min(1.0)) * up * 0.3;
                (
                    rock,
                    pts[best].2 * (0.85 + n * 0.3) * (1.0 + rim) * (1.0 + up * 0.08),
                )
            };
            m.px[y * w + x] = [c[0] * k, c[1] * k, c[2] * k];
        }
    }
    m.done()
}

fn brick(base: u32, s: u32) -> Texture {
    let (w, h) = (64usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(base);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let row = y / 8;
            let off = if row % 2 == 0 { 0 } else { 8 };
            let col = (x + off) / 16;
            let (bx, by) = ((x + off) % 16, y % 8);
            let n = fbm(x as f32, y as f32, w, h, s);
            let mut k = 0.78 + hash(col.rem_euclid(4), row, s) * 0.3 + n * 0.2;
            if bx == 0 || by == 0 {
                k = 0.42;
            } else if by == 1 || bx == 1 {
                k *= 1.12;
            } else if by == 7 {
                k *= 0.8;
            }
            *m.at(x, y) = [b[0] * k, b[1] * k, b[2] * k];
        }
    }
    m.done()
}

/// Big dressed stone blocks in staggered courses, for the castle.
fn ashlar() -> Texture {
    ashlar_of(0x5e5c58)
}

fn ashlar_of(base: u32) -> Texture {
    let (w, h) = (64usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(base);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let row = y / 16;
            let off = if row % 2 == 0 { 0 } else { 16 };
            let col = (x + off) / 32;
            let (bx, by) = ((x + off) % 32, y % 16);
            let n = fbm(x as f32, y as f32, w, h, 63);
            let mut k = 0.72 + hash(col.rem_euclid(2), row, 64) * 0.3 + n * 0.3;
            if bx == 0 || by == 0 {
                k = 0.38;
            } else if by == 1 || bx == 1 {
                k *= 1.15;
            } else if by >= 14 || bx >= 30 {
                k *= 0.78;
            }
            *m.at(x, y) = [b[0] * k, b[1] * k, b[2] * k];
        }
    }
    m.done()
}

/// A ploughed field: ridges of turned earth lit along their tops, the
/// furrows between them in shade, clods here and there.
fn field() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(0x5e4430);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            let n = pnoise(fx, fy, 16.0, w, h, 91) * 0.16;
            // the furrows run along the tile's x, 6 px apart
            let r = (fy + fx * 0.5).rem_euclid(6.0);
            let k = if r < 1.0 {
                1.2
            } else if r < 2.5 {
                1.0
            } else if r < 4.0 {
                0.86
            } else {
                0.64
            } + n;
            m.px[y * w + x] = [b[0] * k, b[1] * k, b[2] * k];
            if hash(x as i32, y as i32, 92) < 0.03 {
                m.mul(x as i32, y as i32, 1.25);
                m.mul(x as i32, y as i32 + 1, 0.6);
            }
        }
    }
    m.done()
}

/// Wind-rippled sand: broad swells of light and shade, the ripples on
/// them in hard little steps, their crests catching the light, and here
/// and there a darker grain.
fn dune() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(0xb4905a);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            let swell = pnoise(fx, fy * 2.0, 32.0, w, h * 2, 71);
            // the ripples meander and now and then fork: their line wanders
            // on two scales, the wide one also crowding and spreading them
            let wob = pnoise(fx, fy, 8.0, w, h, 72) * 3.0 + pnoise(fx, fy, 32.0, w, h, 74) * 9.0;
            // ripples running across the wind, about 8 px apart (eight to a
            // tile either way, so the texture still repeats)
            let t = ((fy - fx * 0.5 + wob) / 8.0).rem_euclid(1.0);
            // a long gentle slope up to the crest, lit, then the steep lee
            // falling into shadow
            let rip = if t < 0.72 {
                0.92 + t * 0.2
            } else if t < 0.8 {
                1.2
            } else {
                0.8
            };
            let k = (0.82 + swell * 0.32) * rip;
            m.px[y * w + x] = [b[0] * k, b[1] * k, b[2] * k];
            let g = hash(x as i32, y as i32, 73);
            if g < 0.025 {
                m.mul(x as i32, y as i32, 0.8);
            } else if g > 0.985 {
                m.mul(x as i32, y as i32, 1.12);
            }
        }
    }
    m.done()
}

/// Stony desert pavement: hard brown earth packed with gravel, pebbles lit
/// on top and shaded below, a few cracks.
fn hamada() -> Texture {
    let mut m = Img::new(128, 64);
    m.fill_noise(0x6e563c, 0.82, 1.12, 81);
    // gravel: stones of every size strewn thick, dark and pale
    for i in 0..160 {
        let (x, y) = (
            (hash(i, 1, 82) * 128.0) as i32,
            (hash(i, 2, 82) * 64.0) as i32,
        );
        let tone = [1.12, 1.22, 1.34, 0.92][(hash(i, 3, 82) * 4.0) as usize % 4];
        let size = [1, 1, 1, 2, 2, 3][(hash(i, 4, 82) * 6.0) as usize % 6];
        stone(&mut m, x, y, size, tone);
    }
    for i in 0..6 {
        let (mut x, mut y) = (
            (hash(i, 5, 83) * 128.0) as i32,
            (hash(i, 6, 83) * 64.0) as i32,
        );
        for j in 0..14 {
            m.mul(x, y, 0.62);
            x += 1;
            if hash(i, j, 84) < 0.45 {
                y += if hash(i, j, 85) < 0.5 { 1 } else { -1 };
            }
        }
    }
    m.done()
}

/// Dressed stone in courses: long and short blocks laid in rows of
/// different heights, each its own shade, with deep joints.
fn coursed_stone(base: u32, s: u32) -> Texture {
    let (w, h) = (64usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(base);
    // course heights summing to 64
    let rows = [7, 9, 8, 10, 7, 8, 9, 6];
    let mut y0 = 0;
    for (r, &rh) in rows.iter().enumerate() {
        let mut x0 = (hash(r as i32, 0, s) * 16.0) as i32;
        let mut blk = 0;
        while x0 < w as i32 + 32 {
            let bw = 9 + (hash(r as i32, blk, s ^ 1) * 14.0) as i32;
            let tone = 0.78 + hash(r as i32, blk, s ^ 2) * 0.3;
            for y in y0..y0 + rh {
                for x in x0..x0 + bw {
                    let (bx, by) = (x - x0, y - y0);
                    let n = hash(x, y, s ^ 3) * 0.08;
                    let k = if bx == 0 || by == 0 {
                        0.42
                    } else if by == 1 {
                        tone * 1.14
                    } else if by == rh - 1 || bx == bw - 1 {
                        tone * 0.8
                    } else {
                        tone + n
                    };
                    *m.at(x, y) = [b[0] * k, b[1] * k, b[2] * k];
                }
            }
            x0 += bw;
            blk += 1;
        }
        y0 += rh;
    }
    m.done()
}

fn woodwall() -> Texture {
    let (w, h) = (64usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(0x5e4228);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let col = x / 8;
            let grain = pnoise(x as f32 * 4.0, y as f32, 8.0, 256, 64, 51) * 0.25;
            let mut k = 0.78 + hash(col, 0, 52) * 0.25 + grain;
            if x % 8 == 0 {
                k = 0.4;
            }
            *m.at(x, y) = [b[0] * k, b[1] * k, b[2] * k];
        }
    }
    m.done()
}

// ---------------------------------------------------------------- Velaquara
//
// The ground textures repeat with the 2:1 diamond lattice: over a texel
// (px, py) the world's tile coordinates are u = px/64 + py/32 and
// v = py/32 - px/64, and anything periodic in u and in v with a period of
// two tiles (or one) tiles seamlessly.

/// world tile coordinates of a ground texel
fn uv(x: i32, y: i32) -> (f32, f32) {
    (
        x as f32 / 64.0 + y as f32 / 32.0,
        y as f32 / 32.0 - x as f32 / 64.0,
    )
}

/// The wave mosaic of Velaquara's walks: tesserae a span across, cream and
/// basalt, laid in broad swells running along the iso x axis; each stone a
/// little lighter or darker than the next, the joints between them dark.
fn vwave() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let (cream, basalt) = (rgb(0xb4ac9a), rgb(0x34302e));
    let pi = std::f32::consts::PI;
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let (u, v) = uv(x, y);
            // the stones: 7 to a tile, set square to the lattice
            let (su, sv) = (u * 7.0, v * 7.0);
            let (cu, cv) = (su.floor() as i32, sv.floor() as i32);
            let (fu, fv) = (su - su.floor(), sv - sv.floor());
            // the swell: which band a stone's middle falls in
            let (mu, mv) = ((cu as f32 + 0.5) / 7.0, (cv as f32 + 0.5) / 7.0);
            let wave = mv + 0.28 * (pi * mu).sin();
            let dark = wave.rem_euclid(1.0) < 0.5;
            let base = if dark { basalt } else { cream };
            let k0 = 0.86 + hash(cu.rem_euclid(14), cv.rem_euclid(14), 77) * 0.26;
            let mut k = k0;
            // joints: the far edges dark, the near ones lit
            if fu < 0.14 || fv < 0.14 {
                k = 0.45;
            } else if fu > 0.86 || fv > 0.86 {
                k *= 0.78;
            } else if fu < 0.3 && fv < 0.3 {
                k *= 1.14;
            }
            m.px[y as usize * w + x as usize] = [base[0] * k, base[1] * k, base[2] * k];
        }
    }
    m.done()
}

/// The granite of the quays: long slabs laid along the water in staggered
/// courses, speckled pink and grey, the joints dark, the near edges worn
/// and lit.
fn vquay() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(0x847a74);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let (u, v) = uv(x, y);
            // courses half a tile deep, slabs a tile long, staggered
            let row = (v * 2.0).floor() as i32;
            let off = if row.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
            let col = (u + off).floor() as i32;
            let (fu, fv) = ((u + off).rem_euclid(1.0), (v * 2.0).rem_euclid(1.0));
            let mut k = 0.84 + hash(col.rem_euclid(2), row.rem_euclid(4), 91) * 0.24;
            // the grain: feldspar pink and black mica
            let g = hash(x, y, 92);
            if g < 0.08 {
                k *= 0.7;
            } else if g > 0.93 {
                k *= 1.18;
            }
            if fu < 0.03 || fv < 0.07 {
                k = 0.4;
            } else if fu < 0.07 || fv < 0.15 {
                k *= 1.16;
            } else if fv > 0.88 {
                k *= 0.82;
            }
            let pink = 1.0 + 0.06 * (hash(col.rem_euclid(2), row.rem_euclid(4), 93) - 0.5);
            m.px[y as usize * w + x as usize] = [b[0] * k * pink, b[1] * k, b[2] * k];
        }
    }
    m.done()
}

/// The avenues' setts: small blocks of dark basalt laid in fans, arc on arc,
/// each fan's row set off half a fan from the last.
fn vsett() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let b = rgb(0x4c4c50);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let (u, v) = uv(x, y);
            let row = v.floor() as i32;
            let off = if row.rem_euclid(2) == 0 { 0.0 } else { 0.5 };
            let (fu, fv) = ((u + off).rem_euclid(1.0), v.rem_euclid(1.0));
            // rings about the foot of the fan
            let (du, dv) = (fu - 0.5, fv - 1.0);
            let r = (du * du + dv * dv).sqrt();
            let ring = (r * 7.0).floor() as i32;
            let fr = r * 7.0 - ring as f32;
            let a = du.atan2(-dv);
            let n = (ring + 2) * 2;
            let seg = ((a + 1.6) / 3.2 * n as f32).floor() as i32;
            let fs = ((a + 1.6) / 3.2 * n as f32).rem_euclid(1.0);
            let cell = (ring * 31 + seg).rem_euclid(64);
            let mut k = 0.82 + hash(cell, row.rem_euclid(2), 95) * 0.3;
            if fr < 0.16 || fs < 0.12 {
                k = 0.42;
            } else if fr < 0.32 {
                k *= 1.15;
            } else if fr > 0.85 {
                k *= 0.84;
            }
            m.px[y as usize * w + x as usize] = [b[0] * k, b[1] * k * 1.01, b[2] * k * 1.04];
        }
    }
    m.done()
}

/// Crushed shell for the garden paths: pale and fine, flecked white and
/// coral, a little rough.
fn shell() -> Texture {
    let mut m = Img::new(128, 64);
    m.fill_noise(0xa89c84, 0.9, 1.08, 97);
    for y in 0..64 {
        for x in 0..128 {
            let g = hash(x, y, 98);
            if g < 0.06 {
                m.mul(x, y, 0.8);
            } else if g > 0.95 {
                m.set(x, y, rgb(0xe0dad0));
            } else if g > 0.935 {
                m.set(x, y, rgb(0xd0907a));
            }
        }
    }
    for i in 0..22 {
        let (x, y) = (
            (hash(i, 1, 99) * 128.0) as i32,
            (hash(i, 2, 99) * 64.0) as i32,
        );
        stone(&mut m, x, y, 1 + (i % 2), 1.2);
    }
    m.done()
}

/// Stucco: smooth lime plaster, faintly clouded, with hairline cracks and
/// the odd patch where it has been made good.
fn stucco() -> Texture {
    let (w, h) = (64usize, 64usize);
    let mut m = Img::new(w, h);
    m.fill_noise(0xd8d0c0, 0.94, 1.04, 101);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            if fbm(x as f32, y as f32, w, h, 102) > 0.7 {
                m.mul(x, y, 0.93);
            }
        }
    }
    // hairline cracks, wandering down
    for i in 0..4 {
        let (mut x, mut y) = (
            (hash(i, 1, 103) * 64.0) as i32,
            (hash(i, 2, 103) * 64.0) as i32,
        );
        for j in 0..10 {
            m.mul(x, y, 0.72);
            y += 1;
            if hash(i, j, 104) < 0.4 {
                x += if hash(i, j, 105) < 0.5 { 1 } else { -1 };
            }
        }
    }
    m.done()
}

/// Encaustic floor tiles: squares half a tile across, each a lozenge of
/// terracotta in a cream field with a blue star at the corners, glazed and
/// worn.
fn vfloor() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    let (cream, terra, blue) = (rgb(0xb8ac94), rgb(0x8a4a30), rgb(0x2e4a6a));
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let (u, v) = uv(x, y);
            let (fu, fv) = ((u * 2.0).rem_euclid(1.0), (v * 2.0).rem_euclid(1.0));
            let (du, dv) = ((fu - 0.5).abs(), (fv - 0.5).abs());
            let corner = (fu.min(1.0 - fu)).hypot(fv.min(1.0 - fv));
            let mut c = if du + dv < 0.3 {
                terra
            } else if corner < 0.22 {
                blue
            } else {
                cream
            };
            let mut k = 0.92 + fbm(x as f32, y as f32, w, h, 107) * 0.14;
            if fu < 0.04 || fv < 0.04 {
                k = 0.5;
                c = cream;
            } else if (du + dv - 0.3).abs() < 0.035 {
                k *= 0.8;
            }
            m.px[y as usize * w + x as usize] = [c[0] * k, c[1] * k, c[2] * k];
        }
    }
    m.done()
}

pub fn textures() -> Vec<Texture> {
    let mut t = vec![
        grass(),
        dirt(0x58402e, 2),
        sand(),
        flag(),
        planks(0x583a22, true, 3),
        water(),
        dirt(0x241c18, 7),
        rock(),
        planks(0x5a3e22, false, 8),
        cliff(),
        brick(0x6a6660, 61),
        woodwall(),
        brick(0x7e7462, 62),
        ashlar(),
        jungle(),
        dirt(0x7a3e24, 21),
        flag_of(0x7a4a34, 23),
        ashlar_of(0x9a5038),
        limewash(),
        stars(),
        astral(),
        dune(),
        hamada(),
        coursed_stone(0x8c6c4c, 91),
        flag_of(0x8a6c4a, 29),
        field(),
        crag(),
        grass_spring(),
        grass_autumn(),
        snow(),
        snowdirt(),
        grass_of(0x4c4a22, 0x8a7a3a, &[0xe8d890, 0xb8301a, 0xd8c8a0], 10).done(),
        grass_of(0x2a461e, 0x46642a, &[0xe8a8c0, 0xf0ece0, 0xc86a8a], 16).done(),
        flag_of(0xa89a80, 31),
        brick(0x8a4a34, 63),
        brick(0x5e6064, 64),
        ashlar_of(0xd8d0c0),
        vwave(),
        vquay(),
        vsett(),
        grass_of(
            0x1c4a22,
            0x467a28,
            &[0xe83a2a, 0xf0e8c8, 0xe8c83a, 0xc86ab0],
            30,
        )
        .done(),
        shell(),
        stucco(),
        vfloor(),
        planks(0x6e5236, true, 5),
        planks(0x6e5236, false, 9),
    ];
    // all but the water and the skies are shaded in steps, as on a pixel
    // artist's ramp, not in smooth gradients
    for (i, x) in t.iter_mut().enumerate() {
        let i = i as u32;
        if i != TEX_WATER && i != TEX_STARS && i != TEX_ASTRAL {
            stepped(x, 0.13);
        }
    }
    t
}

/// Snap a texture's shading to steps of `step` in lightness about its own
/// mean, the way a pixel artist shades with a ramp of a few tones: broad
/// flat clusters instead of smooth noise. Each step darker leans cool and
/// violet, each step lighter warm, as hand-made ramps shift their hue.
fn stepped(t: &mut Texture, step: f32) {
    let lum = |p: &[u8]| 0.3 * p[0] as f32 + 0.55 * p[1] as f32 + 0.15 * p[2] as f32 + 1.0;
    let n = (t.w * t.h) as f32;
    let mean = (t.rgba.chunks(4).map(|p| lum(p).ln()).sum::<f32>() / n).exp();
    let ls = (1.0 + step).ln();
    for p in t.rgba.chunks_mut(4) {
        let l = (lum(p) / mean).ln() / ls;
        let q = l.round();
        let k = (1.0 + step).powf(q - l);
        let s = (q.clamp(-4.0, 4.0)) * 0.025;
        let tint = if s > 0.0 {
            [1.0, 1.0 - 0.1 * s, 1.0 - 0.4 * s]
        } else {
            [1.0 + 0.32 * s, 1.0 + 0.2 * s, 1.0 - 0.32 * s]
        };
        for c in 0..3 {
            p[c] = (p[c] as f32 * k * tint[c]).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// A mountain's bedded rock, as Pagan's crags are drawn: slabs of stone
/// much wider than they are tall, packed in broken beds; each slab catches
/// the light along its upper edge and falls into shadow at its foot, with
/// dark clefts between them and a few softer beds weathered back.
fn crag() -> Texture {
    let (w, h) = (128usize, 96usize);
    let mut m = Img::new(w, h);
    // a grey-brown, a touch warm
    let stone = rgb(0x84745e);
    let deep = rgb(0x221c1a);
    // slab centres, loosely in beds: rows of points jittered about
    let mut pts: Vec<(f32, f32, f32)> = vec![];
    let rows = 8;
    for r in 0..rows {
        let ry = (r as f32 + 0.5) * h as f32 / rows as f32;
        let n = 3 + (hash(r, 1, 54) * 3.0) as i32;
        for k in 0..n {
            let i = r * 8 + k;
            pts.push((
                (k as f32 + hash(i, 2, 54) * 0.8) * w as f32 / n as f32,
                ry + (hash(i, 3, 54) - 0.5) * 7.0,
                0.72 + hash(i, 4, 54) * 0.5,
            ));
        }
    }
    for y in 0..h {
        for x in 0..w {
            let (mut d1, mut d2, mut best, mut v) = (1e9f32, 1e9f32, 0usize, (0.0f32, 0.0f32));
            for (k, &(px, py, _)) in pts.iter().enumerate() {
                for ox in [-1.0f32, 0.0, 1.0] {
                    for oy in [-1.0f32, 0.0, 1.0] {
                        // slabs about three times as wide as tall
                        let dx = (x as f32 - (px + ox * w as f32)) * 0.36;
                        let dy = y as f32 - (py + oy * h as f32);
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                            best = k;
                            v = (dx, dy);
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                }
            }
            let n = fbm(x as f32, y as f32, w, h, 55);
            // a crack wandering through some slabs
            let crack = pnoise(x as f32, y as f32 * 0.5, 6.0, w, h, 57);
            let edge = d2 - d1;
            let px = if edge < 1.0 {
                // a cleft between slabs
                let k = 0.8 + n * 0.4;
                [deep[0] * k, deep[1] * k, deep[2] * k]
            } else {
                let len = (v.0 * v.0 + v.1 * v.1).sqrt().max(0.01);
                let up = -v.1 / len;
                // lit along the upper rim, dark toward the foot, the slab's
                // face rounding off below
                let rim = if edge < 2.4 { up * 0.42 } else { up * 0.12 };
                let mut k = pts[best].2 * (0.74 + n * 0.5) * (1.0 + rim);
                if (crack - 0.5).abs() < 0.018 && pts[best].2 > 0.9 {
                    k *= 0.55;
                }
                [stone[0] * k, stone[1] * k, stone[2] * k]
            };
            m.px[y * w + x] = px;
        }
    }
    // lichen
    for i in 0..40 {
        let (x, y) = (
            (hash(i, 1, 53) * w as f32) as i32,
            (hash(i, 2, 53) * h as f32) as i32,
        );
        let c = if i % 3 == 0 { 0x5a6a34 } else { 0x7a6a50 };
        m.set(x, y, rgb(c));
        if i % 2 == 0 {
            m.set(x + 1, y, rgb(c));
        }
    }
    m.done()
}

/// The starfield of the Void: black with a blue-violet haze, and stars of
/// every brightness, a few of them coloured.
fn stars() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    m.fill_noise(0x0c0a1c, 0.4, 1.3, 71);
    for i in 0..70 {
        let (x, y) = (
            (hash(i, 1, 72) * w as f32) as i32,
            (hash(i, 2, 72) * h as f32) as i32,
        );
        let b = hash(i, 3, 72);
        let c = match i % 9 {
            0 => 0xb0c8ff,
            1 => 0xffd8b0,
            2 => 0xd0b0ff,
            _ => 0xe8e8f0,
        };
        let k = 0.25 + b * 0.75;
        let col = rgb(c).map(|v| v * k);
        m.set(x, y, col);
        if b > 0.85 {
            // the brightest with a little cross of light
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                m.set(x + dx, y + dy, col.map(|v| v * 0.45));
            }
        }
    }
    m.done()
}

/// The isles' stone: pale violet-grey slabs, finely cracked, with glints
/// of crystal in them.
fn astral() -> Texture {
    let (w, h) = (128usize, 64usize);
    let mut m = Img::new(w, h);
    m.fill_noise(0x6e6888, 0.78, 1.14, 81);
    for i in 0..5 {
        let (mut x, mut y) = (
            (hash(i, 7, 83) * w as f32) as i32,
            (hash(i, 8, 83) * h as f32) as i32,
        );
        for j in 0..10 {
            m.mul(x, y, 0.8);
            m.mul(x + 1, y, 1.06);
            x += if hash(i, j, 84) < 0.5 { 2 } else { -2 };
            y += 1;
        }
    }
    for i in 0..26 {
        let (x, y) = (
            (hash(i, 1, 85) * w as f32) as i32,
            (hash(i, 2, 85) * h as f32) as i32,
        );
        m.set(x, y, rgb(if i % 3 == 0 { 0xa8e8f0 } else { 0xc8b8f0 }));
    }
    m.done()
}

/// A Pagan-ish 256-colour VGA palette built from hue ramps.
/// The screen's 256 colours. Like a VGA game's, they were picked for the
/// art rather than laid out in even ramps: fitted (`tools/palette.py`) to
/// the world as the game draws it, by day, dusk and night, in fog, rain and
/// snow, so that every surface finds close tones of its own hue and the
/// screen needs only a light dither between them. Refit it when the art
/// changes a good deal.
pub fn palette() -> Vec<u8> {
    PALETTE
        .iter()
        .flat_map(|&c| [(c >> 16) as u8, (c >> 8) as u8, c as u8])
        .collect()
}

pub const PALETTE: [u32; 256] = [
    0x000000, 0x050409, 0x080610, 0x0a0a11, 0x0c0a0c, 0x110f12, 0x161311, 0x15131e, 0x211411,
    0x141b17, 0x1d191b, 0x191f14, 0x1f1b29, 0x291a15, 0x221f1f, 0x1f2417, 0x34152d, 0x3b1415,
    0x1c1e3f, 0x2f1f17, 0x252231, 0x182a2e, 0x2a2625, 0x35231a, 0x232b19, 0x25264a, 0x481c19,
    0x322b22, 0x2b2a3a, 0x3f251a, 0x26331b, 0x332e2e, 0x1f3536, 0x402c1f, 0x282e57, 0x561f18,
    0x303240, 0x32361e, 0x521c3e, 0x4d2b1d, 0x3a3534, 0x3a3149, 0x273d20, 0x433325, 0x393d20,
    0x4d3624, 0x294141, 0x3b385a, 0x583121, 0x423c35, 0x66271d, 0x393e4b, 0x463a42, 0x2f4725,
    0x7a0c08, 0x414324, 0x523c2a, 0x48433f, 0x2a3c86, 0x633724, 0x47405c, 0x344f28, 0x464a27,
    0x5c402b, 0x534528, 0x772351, 0x51463c, 0x374e4c, 0x434a56, 0x554550, 0x7c2f1e, 0x6c3e28,
    0x4c4f33, 0x5d4832, 0x514c48, 0x3b572a, 0x50496b, 0x68492d, 0x4f552c, 0x5d4f43, 0x3748a1,
    0x49565e, 0x585353, 0x78462b, 0x86383e, 0x415f2d, 0x60552f, 0x5c5066, 0x375f55, 0x6c5037,
    0x525a48, 0x8d3922, 0x66574a, 0x66507a, 0x6b545a, 0x596031, 0x555881, 0x5f5c59, 0x7d5232,
    0x476932, 0x6f5a3e, 0x735b2b, 0x51626a, 0x894d30, 0x9b3269, 0x59644f, 0xb02010, 0x675c71,
    0x4757b8, 0x715f53, 0x9e452a, 0x626b37, 0x805d41, 0x686562, 0x507231, 0x7652a1, 0x79653c,
    0x6f6085, 0x8f5a34, 0x656c56, 0x556f6d, 0x3a5ad8, 0x5e6c7c, 0x7b646f, 0x7a685a, 0x387d49,
    0x62679d, 0xa05a32, 0xb3482f, 0x716f6d, 0x876948, 0x75743b, 0x607956, 0x8c6a30, 0x5f7d39,
    0x6f7561, 0x796d89, 0x9d663b, 0x62797e, 0x8c6d65, 0x807567, 0x90724d, 0xc2457a, 0x8b62ba,
    0x886e98, 0x5f893d, 0x5872d9, 0x82797c, 0x768066, 0x6f76b2, 0x977838, 0x798445, 0xab6c3d,
    0xbf5e34, 0x698291, 0x668882, 0x917c6a, 0x9d7950, 0x509263, 0xd84c34, 0x877f9c, 0x878683,
    0xb97340, 0x7f8d69, 0xa07d82, 0x9a6ae0, 0xa78158, 0xac8039, 0x789647, 0x71909b, 0x9b7cb3,
    0x978d47, 0x7686d0, 0x9a8974, 0x71988f, 0xa46cf2, 0xe06a1a, 0xc67e47, 0x949092, 0x6fa075,
    0x918eaf, 0xb18b5c, 0x4daa68, 0x6a8aff, 0xb18a7a, 0xbb8c3d, 0x949d72, 0x76a0a9, 0xa59784,
    0x8ba650, 0xd88340, 0xb47fe7, 0xad9c4d, 0x80a69c, 0xaf8dc6, 0xf3713f, 0xd08d55, 0x819be7,
    0xa29ca0, 0xbf966a, 0x71b285, 0xc99942, 0xc49795, 0xa1a0c3, 0xb0a38e, 0x7eafb6, 0xe4914c,
    0x59c177, 0x8ab5a6, 0xcea077, 0x9cb958, 0xb0aaac, 0xc3ad4d, 0xb4b17d, 0xc69ce4, 0xbdae9d,
    0xf59954, 0xe1a64b, 0x7cc694, 0x7ac1c5, 0xafb2d6, 0xff9a2a, 0xdfaa79, 0xdda8ac, 0x40d0d0,
    0x98c4b0, 0xcfb699, 0xc1bab5, 0xcebf52, 0x71d988, 0x60e060, 0xf9ae5c, 0xcfc596, 0xedba90,
    0xf0be58, 0x80d8db, 0xe7b2f2, 0x99dab3, 0xc4c7df, 0xbed75c, 0xd4c7b9, 0xe0d040, 0xf7bebe,
    0xddd696, 0xf8cc9f, 0xffd060, 0xe5d5c3, 0x9af4a9, 0xdbdae5, 0x96eef0, 0xf2e166, 0xf4e2af,
    0xf0ecdc, 0xfdf770, 0xfef7bf, 0xffffff,
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn textures_are_periodic_sized() {
        let t = textures();
        assert_eq!(t.len(), TEX_DECK_Y as usize + 1);
        for x in t.iter() {
            assert_eq!(x.rgba.len(), x.w * x.h * 4);
            assert_eq!(x.w % 64, 0);
            assert_eq!(x.h % 32, 0);
        }
        assert_eq!(palette().len(), 768);
    }
}
