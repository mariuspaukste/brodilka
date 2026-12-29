//! The plates in the books (`game/library.rs`): small paintings made in
//! code, a pixel at a time, laid down light over dark and then brought to
//! the game's own colours with its own dither. One for each book, by its id.
use std::f32::consts::{PI, TAU};

mod brood;
mod clay;
mod cure;
mod drowned;
mod erg;
mod fetes;
mod lost;
mod lotus;
mod nobody;
mod norse;
mod nyanza;
mod star;

pub const W: usize = 176;
pub const H: usize = 104;
type C = [f32; 3];

fn rgb(c: u32) -> C {
    [
        (c >> 16 & 255) as f32,
        (c >> 8 & 255) as f32,
        (c & 255) as f32,
    ]
}
fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ s;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}
/// Smooth noise along a line.
fn wave(x: f32, s: u32) -> f32 {
    let i = x.floor();
    let t = x - i;
    let t = t * t * (3.0 - 2.0 * t);
    hash(i as i32, 0, s) * (1.0 - t) + hash(i as i32 + 1, 0, s) * t
}

struct Art {
    px: Vec<C>,
}
impl Art {
    fn new(top: u32, low: u32) -> Art {
        let (a, b) = (rgb(top), rgb(low));
        let px = (0..W * H)
            .map(|i| mix(a, b, ((i / W) as f32 / H as f32).powf(1.2)))
            .collect();
        Art { px }
    }
    fn at(&mut self, x: i32, y: i32) -> Option<&mut C> {
        (x >= 0 && y >= 0 && x < W as i32 && y < H as i32)
            .then(|| &mut self.px[y as usize * W + x as usize])
    }
    fn dot(&mut self, x: f32, y: f32, c: u32) {
        if let Some(p) = self.at(x.floor() as i32, y.floor() as i32) {
            *p = rgb(c);
        }
    }
    /// A filled shape, lit a little from its upper left.
    fn poly(&mut self, v: &[(f32, f32)], c: u32) {
        let c = rgb(c);
        let (y0, y1) = v
            .iter()
            .fold((1e9f32, -1e9f32), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        for y in (y0.floor() as i32).max(0)..=(y1.ceil() as i32).min(H as i32 - 1) {
            let yy = y as f32 + 0.5;
            let mut cut: Vec<f32> = vec![];
            for k in 0..v.len() {
                let (a, b) = (v[k], v[(k + 1) % v.len()]);
                if (a.1 > yy) != (b.1 > yy) {
                    cut.push(a.0 + (yy - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            cut.sort_by(f32::total_cmp);
            for p in cut.chunks(2) {
                if let [a, b] = *p {
                    for x in a.round() as i32..b.round() as i32 {
                        if let Some(p) = self.at(x, y) {
                            *p = c;
                        }
                    }
                }
            }
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32) {
        self.poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], c);
    }
    fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
        let v: Vec<_> = (0..40)
            .map(|k| {
                let a = k as f32 / 40.0 * TAU;
                (x + a.cos() * rx, y + a.sin() * ry)
            })
            .collect();
        self.poly(&v, c);
    }
    fn line(&mut self, a: (f32, f32), b: (f32, f32), w: f32, c: u32) {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) * 1.5) as i32 + 1;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            if w <= 1.0 {
                self.dot(x, y, c);
            } else {
                self.oval(x, y, w / 2.0, w / 2.0, c);
            }
        }
    }
    /// Light, falling off from (x, y).
    fn glow(&mut self, x: f32, y: f32, r: f32, c: u32, k: f32) {
        let c = rgb(c);
        for py in (y - r) as i32..=(y + r) as i32 {
            for px in (x - r) as i32..=(x + r) as i32 {
                let d = (px as f32 - x).hypot(py as f32 - y) / r;
                if d < 1.0 {
                    if let Some(p) = self.at(px, py) {
                        let f = (1.0 - d).powi(2) * k;
                        for i in 0..3 {
                            // (what is there takes the light, by its own colour)
                            p[i] += c[i] * f * (0.35 + p[i] / 180.0);
                        }
                    }
                }
            }
        }
    }
    /// Hills: everything below a wandering line.
    fn hills(&mut self, y: f32, amp: f32, wide: f32, seed: u32, top: u32, low: u32) {
        let (a, b) = (rgb(top), rgb(low));
        for x in 0..W as i32 {
            let f = x as f32 / wide;
            let h = y - amp * (wave(f, seed) * 0.7 + wave(f * 2.7, seed ^ 9) * 0.3);
            for py in h as i32..H as i32 {
                let t = (py as f32 - h) / 26.0;
                let grain = (hash(x, py, seed) - 0.5) * 0.18;
                if let Some(p) = self.at(x, py) {
                    *p = mix(a, b, t + grain);
                }
            }
        }
    }
    fn stars(&mut self, n: i32, low: f32, seed: u32) {
        for k in 0..n {
            let (x, y) = (hash(k, 1, seed) * W as f32, hash(k, 2, seed) * low);
            let c = [0x8890a8, 0xc8d0e0, 0xf0ecd8][(hash(k, 3, seed) * 2.99) as usize];
            self.dot(x, y, c);
        }
    }
    fn moon(&mut self, x: f32, y: f32, r: f32, full: bool, back: u32) {
        self.glow(x, y, r * 5.0, 0xa8b4d0, 0.6);
        self.oval(x, y, r, r, 0xf0ecd0);
        if full {
            self.oval(x - r * 0.3, y - r * 0.1, r * 0.25, r * 0.2, 0xd0c8a8);
            self.oval(x + r * 0.3, y + r * 0.35, r * 0.2, r * 0.16, 0xd8d0b0);
        } else {
            self.oval(x + r * 0.5, y - r * 0.25, r * 0.92, r * 0.92, back);
        }
    }
    fn snow(&mut self, n: i32, seed: u32) {
        for k in 0..n {
            let (x, y) = (hash(k, 5, seed) * W as f32, hash(k, 6, seed) * H as f32);
            self.dot(x, y, 0xe8ecf4);
            if k % 5 == 0 {
                self.dot(x + 1.0, y, 0xc0c8d8);
            }
        }
    }
    /// Somebody in a long gown, `h` high, feet at (x, y): the gown, its lit
    /// side, the face, the hair; leaning by `lean`.
    #[allow(clippy::too_many_arguments)]
    fn one(
        &mut self,
        x: f32,
        y: f32,
        h: f32,
        lean: f32,
        gown: u32,
        lit: u32,
        hair: u32,
        side: f32,
    ) {
        let l = lean * h;
        let at = |u: f32, v: f32| (x + u * h + l * v, y - v * h);
        self.poly(
            &[
                at(-0.2, 0.0),
                at(-0.13, 0.45),
                at(-0.15, 0.74),
                at(-0.07, 0.83),
                at(0.07, 0.83),
                at(0.15, 0.74),
                at(0.13, 0.45),
                at(0.2, 0.0),
            ],
            gown,
        );
        let s = side;
        self.poly(
            &[
                at(s * 0.1, 0.0),
                at(s * 0.06, 0.5),
                at(s * 0.08, 0.78),
                at(s * 0.15, 0.74),
                at(s * 0.13, 0.45),
                at(s * 0.2, 0.0),
            ],
            lit,
        );
        let (hx, hy) = at(0.0, 0.92);
        self.oval(hx, hy, h * 0.085, h * 0.1, 0xc89a78);
        self.oval(hx - s * h * 0.035, hy - h * 0.03, h * 0.08, h * 0.09, hair);
        self.oval(
            hx + s * h * 0.03,
            hy + h * 0.015,
            h * 0.055,
            h * 0.075,
            0xd8ac88,
        );
    }
    fn crown(&mut self, x: f32, y: f32, w: f32) {
        self.rect(x - w, y, w * 2.0, w * 0.7, 0xc89830);
        for k in 0..3 {
            let u = (k as f32 - 1.0) * w * 0.85;
            self.poly(
                &[(x + u - w * 0.35, y), (x + u, y - w), (x + u + w * 0.35, y)],
                0xe8c050,
            );
        }
    }
    fn lamp(&mut self, x: f32, y: f32, r: f32) {
        self.glow(x, y, r, 0xffb050, 1.5);
        self.rect(x - 2.0, y - 3.0, 4.0, 6.0, 0x4a3018);
        self.rect(x - 1.0, y - 2.0, 2.0, 4.0, 0xffe8a0);
        self.dot(x, y - 5.0, 0x6a4a28);
        self.dot(x, y - 4.0, 0x6a4a28);
    }
    fn dog(&mut self, x: f32, y: f32, s: f32, dir: f32, c: u32) {
        let at = |u: f32, v: f32| (x + u * s * dir, y - v * s);
        self.poly(
            &[
                at(-0.5, 0.35),
                at(-0.45, 0.62),
                at(0.35, 0.65),
                at(0.45, 0.35),
            ],
            c,
        );
        for u in [-0.44f32, -0.3, 0.26, 0.4] {
            self.line(at(u, 0.4), at(u + 0.05, 0.0), (s * 0.1).max(1.0), c);
        }
        self.poly(
            &[
                at(0.3, 0.6),
                at(0.45, 0.95),
                at(0.62, 0.92),
                at(0.85, 0.75),
                at(0.6, 0.62),
            ],
            c,
        );
        self.poly(&[at(0.42, 0.9), at(0.4, 1.12), at(0.56, 0.95)], c);
        self.line(at(-0.48, 0.6), at(-0.78, 0.95), (s * 0.08).max(1.0), c);
    }
    fn tree(&mut self, x: f32, y: f32, h: f32, dark: u32, mid: u32, lit: u32, seed: u32) {
        self.poly(
            &[
                (x - h * 0.06, y),
                (x - h * 0.03, y - h * 0.5),
                (x + h * 0.03, y - h * 0.5),
                (x + h * 0.07, y),
            ],
            0x3a2818,
        );
        for k in 0..46 {
            let (a, r) = (hash(k, 1, seed) * TAU, hash(k, 2, seed).sqrt());
            let (u, v) = (a.cos() * r * h * 0.42, a.sin() * r * h * 0.28);
            let c = if v + u * 0.4 < -h * 0.08 {
                lit
            } else if v < h * 0.08 {
                mid
            } else {
                dark
            };
            self.oval(x + u, y - h * 0.68 + v, h * 0.1, h * 0.075, c);
        }
    }
    /// To the game's colours, dithered as the screen is.
    fn done(self) -> Vec<u8> {
        const BAY: [f32; 16] = [
            0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.,
        ];
        let pal = crate::tex::palette();
        let mut near = std::collections::HashMap::new();
        let mut out = Vec::with_capacity(W * H * 4);
        for (i, c) in self.px.iter().enumerate() {
            let (x, y) = (i % W, i / W);
            let o = (BAY[(y % 4) * 4 + x % 4] / 16.0 - 0.47) * 13.0;
            let q: [u8; 3] = std::array::from_fn(|k| (c[k] + o).clamp(0.0, 255.0) as u8 & 0xfc);
            let p = *near.entry(q).or_insert_with(|| {
                let far = |k: &usize| {
                    let d = |j: usize| pal[k * 3 + j] as i32 - q[j] as i32;
                    d(0).pow(2) * 3 + d(1).pow(2) * 4 + d(2).pow(2) * 2
                };
                (0..256).min_by_key(far).unwrap_or(0)
            });
            out.extend_from_slice(&[pal[p * 3], pal[p * 3 + 1], pal[p * 3 + 2], 255]);
        }
        out
    }
}

/// The books' plates by their ids, and those held up in quests' scenes.
const PLATES: [(&str, fn() -> Art); 109] = [
    ("one of them has turned round", clay::yard),
    ("what the spade turned up", clay::ring),
    ("forty on the north road", clay::road),
    ("forty times why", clay::why),
    ("a handle on either side", clay::handle),
    ("under the thorn", clay::thorn),
    ("what forty would like", clay::forty),
    ("a mender of spoons", nobody::mender),
    ("the hard winter", nobody::winter),
    ("somebody is there already", nobody::candle),
    ("two on one line", nobody::two),
    ("a basket on the step", nobody::gone),
    ("nobody may pass", nobody::pass),
    ("nobody is steering", lost::round),
    ("that one is harald", lost::harald),
    ("the jarl at home", lost::jarl),
    ("he takes the tiller", lost::tiller),
    ("they come in", lost::shore),
    ("forty oars", lost::oars),
    ("they go ahead", lost::ahead),
    ("under the house", brood::beneath),
    ("what it says", brood::says),
    ("is that thee", brood::home),
    ("on the chain", brood::chain),
    ("a hen upon an egg", brood::hen),
    ("the small house", brood::small),
    ("four cups", star::cups),
    ("the fourth", star::fourth),
    ("the barrel", star::barrel),
    ("all four of them", star::lifted),
    ("the same laugh", star::same_laugh),
    ("by the brook", star::brook),
    ("the birds sing", nyanza::sing),
    ("room for one", nyanza::gap),
    ("the court", nyanza::court),
    ("the old gentleman", nyanza::porridge),
    ("seven and seven", nyanza::seven),
    ("the last in the queue", erg::queue),
    ("the broom", erg::broom),
    ("the tongue", erg::tongue),
    ("the trial", erg::trial),
    ("under the ice", norse::under),
    ("the eye", norse::eye),
    ("the town sings", norse::sings),
    ("in the snow", norse::unveiled),
    ("two cups", norse::cups),
    ("the brown one", fetes::brown),
    ("the mittens", fetes::mittens),
    ("forty-one parcels", fetes::street),
    ("who reads the names", fetes::reader),
    ("the left foot", left_foot),
    ("the aunt", aunt),
    ("as she is now", sitting),
    ("the tenth dancer", tenth),
    ("kings", || kings(false)),
    // (once somebody has put him back)
    ("kings+", || kings(true)),
    ("daybook", fire),
    ("howes", howes),
    ("courtesy", pool),
    ("door", door),
    ("promises", promise),
    ("passenger", ship),
    ("letters", letters),
    ("invoice", casks),
    ("tables", eclipse),
    ("cure", sickroom),
    ("well", well),
    ("envoy", envoy),
    ("ninth", examiner),
    ("rubbing", rubbing),
    ("the stone", stone),
    ("the stars", stars),
    ("the workings", workings),
    ("the witch", witch),
    ("the last wall", wall),
    ("the nameless", nameless),
    ("the oak", oak),
    ("the swallower", swallower),
    ("the play", play),
    ("the drums", drums),
    ("the twelfth game", twelfth),
    ("the apples", apples),
    ("the bowls", bowls),
    ("eight horses", horses),
    ("the tap", tap),
    ("the cellar of hours", cellar),
    ("the spare hour", spare),
    ("the hand on the cloth", hand),
    ("eleven socks", socks),
    ("the general plays", eleventh),
    // (`plates/lotus.rs`: two old tales, and a quest that they are both in)
    ("bowl", lotus::bowl),
    ("pearl", lotus::pearl),
    ("audited", lotus::audited),
    ("the first line in the book", lotus::first),
    ("twelve on a string", lotus::twelve),
    ("an hour with nothing in it", lotus::empty),
    ("two of them and a bowl", lotus::two),
    // (`plates/drowned.rs`)
    ("two lamps", drowned::both),
    ("a dark window", drowned::dark),
    ("boots on the step", drowned::boots),
    ("violets", drowned::violets),
    // (`plates/cure.rs`; and `drops:11010000`, below)
    ("a blue cart", cure::cart),
    ("two at the barrel", || cure::night(2)),
    ("three at the barrel", || cure::night(3)),
    ("under the lid", cure::lid),
    ("staves", cure::staves),
    ("two purses", cure::purses),
    ("the manager speaks", manager),
    ("the doe and the moon", doe),
];
pub fn known(id: &str) -> bool {
    if let Some(who) = id.strip_prefix("portrait:") {
        return super::portraits::PORTRAITS.contains(&who);
    }
    if let Some(men) = id.strip_prefix("board:") {
        return men_of(men).is_some();
    }
    if let Some(room) = id.strip_prefix("mirrors:") {
        return room_of(room).is_some();
    }
    if let Some(lady) = id.strip_prefix("shadow:") {
        return lady_of(lady).is_some();
    }
    if let Some(h) = id.strip_prefix("hands:") {
        return h.len() == 3 && h.bytes().all(|c| c == b'-' || (b'a'..=b'f').contains(&c));
    }
    if let Some(f) = id.strip_prefix("face:") {
        return f.len() == 3 && f.bytes().all(|c| c == b'-' || (b'a'..=b'c').contains(&c));
    }
    // (the parcels under the Midwinter tree)
    if let Some(t) = id.strip_prefix("tags:") {
        return t.len() == 4 && t.bytes().all(|c| b"-jhpm".contains(&c));
    }
    // (eight bottles, and which of them have been tasted)
    if let Some(w) = id.strip_prefix("drops:") {
        return w.len() == 8 && w.bytes().all(|c| c == b'0' || c == b'1');
    }
    // (the scales in the King's House)
    if let Some(w) = id.strip_prefix("scales:") {
        return erg::pans(w);
    }
    // (a bird of Dzimba, and which way it looks)
    if let Some(w) = id.strip_prefix("bird:") {
        return nyanza::bird_of(w).is_some();
    }
    // (a dead man's stone)
    if let Some(w) = id.strip_prefix("runes:") {
        return norse::stone_of(w);
    }
    // (the pages of the calendar: `plates/fetes.rs`)
    if let Some(k) = id.strip_prefix("fete:") {
        return k
            .parse::<usize>()
            .is_ok_and(|k| k < crate::game::fetes::FETES.len());
    }
    // (a page of the Roll of Duskhold; and a corridor there, by night)
    if let Some(k) = id.strip_prefix("roll:") {
        return matches!(k, "p" | "2" | "b" | "n");
    }
    if let Some(s) = id.strip_prefix("watch:") {
        return nobody::watch_of(s).is_some();
    }
    // (the slips of clay on a rack: what a man of clay is to do)
    if let Some(s) = id.strip_prefix("orders:") {
        return clay::orders_of(s);
    }
    // (two lights over a bow, by night)
    if let Some(s) = id.strip_prefix("lights:") {
        return lost::lights_of(s).is_some();
    }
    // (an egg held up to a lamp, and what is in it)
    if let Some(s) = id.strip_prefix("egg:") {
        return brood::egg_of(s);
    }
    // (the fourth part of a dance)
    if let Some(s) = id.strip_prefix("steps:") {
        return star::steps_of(s);
    }
    // (the paintings of the Scarlet Parrot)
    if let Some(k) = id.strip_prefix("painting:") {
        return k
            .parse::<usize>()
            .is_ok_and(|k| k < super::revue::PAINTINGS);
    }
    PLATES.iter().any(|p| p.0 == id)
}
/// How large a plate is: the portraits stand upright.
pub fn size(id: &str) -> (usize, usize) {
    if id.starts_with("portrait:") {
        (super::portraits::PW, super::portraits::PH)
    } else {
        (W, H)
    }
}
/// The plate of this id: `size` of it, RGBA.
pub fn plate(id: &str) -> Option<Vec<u8>> {
    if let Some(who) = id.strip_prefix("portrait:") {
        return super::portraits::portrait(who);
    }
    if let Some(men) = id.strip_prefix("board:") {
        return Some(board(&men_of(men)?).done());
    }
    if let Some(room) = id.strip_prefix("mirrors:") {
        let (from, rows) = room_of(room)?;
        return Some(mirrors(from, &rows).done());
    }
    if let Some(h) = id.strip_prefix("hands:").filter(|_| known(id)) {
        return Some(hands(h.as_bytes()).done());
    }
    if let Some(t) = id.strip_prefix("tags:").filter(|_| known(id)) {
        return Some(fetes::parcels(t.as_bytes()).done());
    }
    if let Some(w) = id.strip_prefix("scales:").filter(|_| known(id)) {
        return Some(erg::scales(w).done());
    }
    if let Some(w) = id.strip_prefix("bird:") {
        return Some(nyanza::bird(nyanza::bird_of(w)?).done());
    }
    if let Some(w) = id.strip_prefix("runes:").filter(|_| known(id)) {
        return Some(norse::runes(w.as_bytes()).done());
    }
    if let Some(k) = id.strip_prefix("fete:").filter(|_| known(id)) {
        return Some(fetes::page(k.parse().ok()?).done());
    }
    if let Some(w) = id.strip_prefix("drops:").filter(|_| known(id)) {
        return Some(cure::drops(w).done());
    }
    if let Some(f) = id.strip_prefix("face:").filter(|_| known(id)) {
        return Some(face(f.as_bytes()).done());
    }
    if let Some(k) = id.strip_prefix("roll:").filter(|_| known(id)) {
        return Some(nobody::roll(k.as_bytes()[0]).done());
    }
    if let Some(s) = id.strip_prefix("watch:") {
        return Some(nobody::watch(nobody::watch_of(s)?).done());
    }
    if let Some(s) = id.strip_prefix("orders:").filter(|_| known(id)) {
        return Some(clay::orders(s.as_bytes()).done());
    }
    if let Some(s) = id.strip_prefix("lights:") {
        return Some(lost::lights(lost::lights_of(s)?).done());
    }
    if let Some(s) = id.strip_prefix("egg:").filter(|_| known(id)) {
        return Some(brood::egg(s.as_bytes()).done());
    }
    if let Some(s) = id.strip_prefix("steps:").filter(|_| known(id)) {
        return Some(star::steps(s.as_bytes()).done());
    }
    if let Some(k) = id.strip_prefix("painting:") {
        let k = k
            .parse()
            .ok()
            .filter(|&k: &usize| k < super::revue::PAINTINGS)?;
        let mut a = Art::new(0, 0);
        a.px = super::revue::close_to(k, W, H);
        return Some(a.done());
    }
    if let Some(lady) = id.strip_prefix("shadow:") {
        let l = lady_of(lady)?;
        let mut a = cloth();
        a.lady(l, 82.0, 0.0);
        return Some(a.done());
    }
    let p = PLATES.iter().find(|p| p.0 == id)?;
    Some(p.1().done())
}

/// Ten arches with a king in each; the ninth has nobody.
fn kings(whole: bool) -> Art {
    let mut a = Art::new(0xd8c490, 0xc0a870);
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            if hash(x, y, 3) < 0.06 {
                if let Some(p) = a.at(x, y) {
                    *p = mix(*p, rgb(0x8a6a3c), 0.4);
                }
            }
        }
    }
    a.rect(2.0, 2.0, 172.0, 1.0, 0x7a3020);
    a.rect(2.0, 101.0, 172.0, 1.0, 0x7a3020);
    let robes = [
        0x6a2a24, 0x2c4a6c, 0x3a5a34, 0x5a3a5c, 0x7a5a24, 0x3a4a4a, 0x74304a, 0x34406a, 0xc8c0b0,
        0x4a2c20,
    ];
    let hairs = [
        0x8a6a3a, 0xa8906a, 0xb8602c, 0x5a4028, 0x3a2a20, 0xc8a060, 0x7a3a24, 0xb0aca0, 0x7a4c28,
        0x4a3828,
    ];
    for k in 0..10 {
        let (x, y) = (21.0 + (k % 5) as f32 * 33.5, 50.0 + (k / 5) as f32 * 48.0);
        let arch: Vec<_> = (0..=16)
            .map(|j| {
                let t = PI * j as f32 / 16.0;
                (x - t.cos() * 13.0, y - 26.0 - t.sin() * 14.0)
            })
            .chain([(x + 13.0, y), (x - 13.0, y)])
            .collect();
        let grown: Vec<_> = arch
            .iter()
            .map(|p| (x + (p.0 - x) * 1.14, y + 1.0 + (p.1 - y) * 1.05))
            .collect();
        a.poly(&grown, 0x5a3a20);
        a.poly(&arch, if k == 8 && !whole { 0xb49c68 } else { 0x243048 });
        if k == 8 && !whole {
            // rubbed out: the ghost of a shape, and a hole worn in the page
            a.poly(
                &[
                    (x - 8.0, y),
                    (x - 6.0, y - 16.0),
                    (x + 6.0, y - 16.0),
                    (x + 8.0, y),
                ],
                0xa89060,
            );
            a.oval(x, y - 22.0, 5.0, 6.0, 0xa89060);
            for j in 0..60 {
                let t = j as f32;
                let q = (x + (t * 1.7).sin() * 8.0, y - 17.0 + (t * 2.3).cos() * 7.0);
                a.dot(q.0, q.1, 0x6a5a40);
            }
            a.oval(x + 1.0, y - 18.0, 3.0, 2.4, 0x1a1410);
            continue;
        }
        a.poly(
            &[
                (x - 11.0, y),
                (x - 8.0, y - 14.0),
                (x + 8.0, y - 14.0),
                (x + 11.0, y),
            ],
            robes[k],
        );
        a.poly(
            &[
                (x - 3.0, y),
                (x - 2.0, y - 14.0),
                (x + 2.0, y - 14.0),
                (x + 3.0, y),
            ],
            0xd8d0b8,
        );
        a.oval(x, y - 21.0, 6.4, 7.6, hairs[k]);
        a.oval(x, y - 20.0, 4.6, 6.0, 0xd8ac88);
        a.dot(x - 2.0, y - 21.0, 0x2a1a14);
        a.dot(x + 2.0, y - 21.0, 0x2a1a14);
        if !matches!(k, 2 | 6 | 8) {
            a.poly(
                &[
                    (x - 4.0, y - 18.0),
                    (x, y - 10.0 - (k % 3) as f32 * 2.0),
                    (x + 4.0, y - 18.0),
                ],
                hairs[k],
            );
        }
        a.rect(x - 1.0, y - 17.0, 3.0, 1.0, 0x8a3a30);
        if k == 8 {
            // (he had no crown; they have given him his lamp)
            a.lamp(x + 8.0, y - 7.0, 14.0);
            continue;
        }
        a.crown(x, y - 29.0, 5.0);
    }
    a
}

/// The library burns over the town; five carts go down from it, unlit.
fn fire() -> Art {
    let mut a = Art::new(0x141428, 0x5a2a20);
    a.stars(40, 40.0, 4);
    a.hills(62.0, 16.0, 60.0, 11, 0x2a2030, 0x141018);
    // the castle on its rock
    a.poly(
        &[(62.0, 74.0), (74.0, 50.0), (122.0, 46.0), (142.0, 74.0)],
        0x1e1820,
    );
    a.glow(100.0, 32.0, 62.0, 0xff7020, 1.5);
    for (x, y, w, h) in [
        (72.0, 34.0, 10.0, 24.0),
        (118.0, 30.0, 11.0, 28.0),
        (82.0, 42.0, 36.0, 16.0),
    ] {
        a.rect(x, y, w, h, 0x2c2028);
        for k in 0..(w / 4.0) as i32 {
            a.rect(x + k as f32 * 4.0, y - 2.0, 2.0, 2.0, 0x2c2028);
        }
    }
    // the hall itself, all its windows alight, and the roof gone
    for k in 0..5 {
        a.rect(86.0 + k as f32 * 6.4, 46.0, 3.0, 8.0, 0xffd060);
    }
    for k in 0..90 {
        let (u, v) = (hash(k, 1, 7), hash(k, 2, 7));
        let (x, y) = (84.0 + u * 32.0, 42.0 - v * 26.0 * (1.0 - (u - 0.5).abs()));
        let c = [0xd84010, 0xff8020, 0xffc040, 0xfff0a0][(3.99 * (1.0 - v)) as usize];
        a.poly(
            &[
                (x - 2.5, y + 3.0),
                (x + (hash(k, 3, 7) - 0.5) * 3.0, y - 5.0),
                (x + 2.5, y + 3.0),
            ],
            c,
        );
    }
    for k in 0..60 {
        // pages, going up
        let (x, y) = (70.0 + hash(k, 4, 7) * 70.0, hash(k, 5, 7) * 40.0);
        a.dot(x, y, if k % 3 == 0 { 0xffe0a0 } else { 0xe07030 });
    }
    a.hills(92.0, 10.0, 80.0, 21, 0x3a2820, 0x18100c);
    // the road, and the carts on it, drawing apart
    a.poly(
        &[(100.0, 72.0), (108.0, 72.0), (70.0, 104.0), (30.0, 104.0)],
        0x6a4a34,
    );
    a.poly(
        &[(104.0, 78.0), (112.0, 76.0), (160.0, 104.0), (128.0, 104.0)],
        0x5a3e2c,
    );
    for (x, y, s) in [
        (103.0, 78.0, 0.6f32),
        (90.0, 85.0, 0.8),
        (122.0, 86.0, 0.85),
        (66.0, 96.0, 1.15),
        (144.0, 98.0, 1.2),
    ] {
        a.rect(x - 7.0 * s, y - 7.0 * s, 13.0 * s, 5.0 * s, 0x2a1a14);
        a.poly(
            &[
                (x - 7.0 * s, y - 7.0 * s),
                (x - 3.0 * s, y - 12.0 * s),
                (x + 4.0 * s, y - 12.0 * s),
                (x + 6.0 * s, y - 7.0 * s),
            ],
            0x9a7a54,
        );
        for w in [-4.0f32, 4.0] {
            a.oval(x + w * s, y - 1.0, 2.6 * s, 2.6 * s, 0x140c08);
        }
        a.dog(x + 14.0 * s, y + 1.0, 9.0 * s, 1.0, 0x140c0a);
        a.oval(x + 8.0 * s, y - 10.0 * s, 1.8 * s, 2.0 * s, 0xc88a60);
    }
    a
}

/// The mounds by night, little lights on them, and the herb-wife going home.
fn howes() -> Art {
    let mut a = Art::new(0x10182c, 0x3c5060);
    a.stars(70, 50.0, 2);
    a.moon(136.0, 20.0, 9.0, false, 0x162034);
    a.hills(64.0, 10.0, 70.0, 5, 0x24343c, 0x18242a);
    for (x, y, r, c) in [
        (38.0, 74.0, 30.0, 0x1e302c),
        (98.0, 70.0, 26.0, 0x223630),
        (150.0, 78.0, 30.0, 0x1c2c28),
    ] {
        a.oval(x, y, r, r * 0.55, c);
        a.oval(x - 3.0, y - 2.0, r * 0.86, r * 0.44, 0x2e4640);
        a.poly(
            &[
                (x - 4.0, y + 4.0),
                (x - 4.0, y - 5.0),
                (x + 4.0, y - 5.0),
                (x + 4.0, y + 4.0),
            ],
            0x080c10,
        );
        a.rect(x - 6.0, y - 7.0, 12.0, 2.0, 0x5a6460);
        // cold lights, that nobody has lit
        for k in 0..3 {
            let q = (
                x + (k as f32 - 1.0) * r * 0.5,
                y - r * 0.55 - 4.0 - (k % 2) as f32 * 5.0,
            );
            a.glow(q.0, q.1, 13.0, 0x70c0e0, 0.9);
            a.rect(q.0 - 1.0, q.1 - 1.0, 2.0, 3.0, 0xd8f4ff);
        }
    }
    a.hills(96.0, 9.0, 50.0, 8, 0x2a3a2a, 0x101810);
    a.poly(
        &[(70.0, 104.0), (92.0, 80.0), (97.0, 80.0), (100.0, 104.0)],
        0x4a4434,
    );
    a.one(82.0, 100.0, 30.0, 0.05, 0x3a2c34, 0x7a5a48, 0x8a8a88, -1.0);
    a.lamp(69.0, 86.0, 30.0);
    a.line((78.0, 87.0), (70.0, 81.0), 2.0, 0x5a4438);
    a
}

/// Under a great pale tree by a pool: two at chess, and a swan.
fn pool() -> Art {
    let mut a = Art::new(0x243a58, 0xc8a880);
    a.stars(24, 26.0, 9);
    a.hills(50.0, 14.0, 50.0, 31, 0x5a6a80, 0x46586c);
    a.hills(62.0, 8.0, 36.0, 33, 0x3a5a50, 0x2a4640);
    a.tree(48.0, 82.0, 78.0, 0x7a6a30, 0xb89a40, 0xf0d880, 3);
    a.tree(148.0, 70.0, 44.0, 0x2e5a48, 0x4a7a58, 0x86a868, 5);
    // the pool, with the evening in it
    a.oval(126.0, 90.0, 58.0, 14.0, 0x2c4a60);
    for k in 0..50 {
        let (x, y) = (74.0 + hash(k, 1, 6) * 100.0, 79.0 + hash(k, 2, 6) * 22.0);
        if ((x - 126.0) / 56.0).powi(2) + ((y - 90.0) / 12.5).powi(2) < 1.0 {
            let c = [0xc8a880, 0x5a7c90, 0x88a0a8][k as usize % 3];
            a.rect(x, y, 3.0 + hash(k, 3, 6) * 6.0, 1.0, c);
        }
    }
    a.oval(132.0, 88.0, 9.0, 4.0, 0xf0ece0);
    a.line((139.0, 87.0), (143.0, 79.0), 2.4, 0xf0ece0);
    a.oval(144.0, 78.0, 2.4, 1.8, 0xf8f4ec);
    a.rect(146.0, 78.0, 3.0, 1.0, 0xd87830);
    a.poly(&[(124.0, 87.0), (131.0, 81.0), (138.0, 87.0)], 0xd8d4d0);
    // a stone table, the board, the two of them
    a.rect(54.0, 82.0, 22.0, 3.0, 0xb8b4a8);
    a.rect(62.0, 85.0, 6.0, 9.0, 0x8a867c);
    for k in 0..8 {
        a.rect(
            57.0 + k as f32 * 2.0,
            81.0 - (k % 3) as f32,
            1.0,
            2.0 + (k % 3) as f32,
            if k % 2 == 0 { 0x3a2820 } else { 0xf0ead8 },
        );
    }
    a.one(46.0, 98.0, 32.0, 0.03, 0x8c9cc0, 0xd0dcf0, 0xe8e4f0, 1.0);
    a.poly(
        &[(43.0, 70.0), (43.0, 60.0), (50.0, 61.0), (52.0, 66.0)],
        0xe8e4f0,
    );
    a.one(86.0, 98.0, 31.0, -0.05, 0x7a3428, 0xb85a3c, 0x7a4c28, -1.0);
    a.line((82.0, 82.0), (74.0, 79.0), 2.4, 0xb85a3c);
    a.dog(100.0, 99.0, 13.0, -1.0, 0x6a4a30);
    a.glow(60.0, 60.0, 50.0, 0xffe0a0, 0.15);
    a
}

/// A round stone going over a stair; those who sang; a small light below.
fn door() -> Art {
    let mut a = Art::new(0x0c1020, 0x28304c);
    a.stars(60, 44.0, 12);
    a.hills(72.0, 44.0, 120.0, 40, 0x24303c, 0x141c24);
    a.oval(88.0, 72.0, 44.0, 32.0, 0x3a4450);
    a.oval(88.0, 73.0, 40.0, 29.0, 0x4e5862);
    a.oval(88.0, 74.0, 27.0, 22.0, 0x04050a);
    // steps, lit from beneath, and somebody going down them backwards
    for k in 0..6 {
        let f = k as f32;
        let w = 21.0 - f * 2.6;
        a.rect(
            88.0 - w,
            88.0 - f * 4.0,
            w * 2.0,
            3.0,
            [0x8a6a48, 0x76583c, 0x604630, 0x4a3626, 0x34261c, 0x201812][k],
        );
    }
    a.glow(88.0, 70.0, 40.0, 0xffb050, 1.2);
    a.one(88.0, 80.0, 22.0, 0.0, 0xd8d0c0, 0xfff0d0, 0x7a4c28, 1.0);
    a.lamp(98.0, 66.0, 26.0);
    // the stone, rolled half across
    a.oval(132.0, 66.0, 25.0, 30.0, 0x2c343e);
    a.oval(130.0, 65.0, 23.0, 28.0, 0x66707a);
    for r in [18.0f32, 11.0, 5.0] {
        for k in 0..70 {
            let t = k as f32 / 70.0 * TAU;
            a.dot(130.0 + t.cos() * r * 0.84, 65.0 + t.sin() * r, 0x3a424c);
        }
    }
    a.hills(100.0, 6.0, 40.0, 44, 0x1c2620, 0x0c120e);
    // seven, singing, one of them on her knees
    for (k, x) in [14.0f32, 28.0, 42.0, 56.0, 122.0, 142.0, 160.0]
        .into_iter()
        .enumerate()
    {
        let y = 101.0 - (k % 2) as f32 * 3.0;
        let h = if k == 3 { 15.0 } else { 28.0 };
        let c = [0x2c3a5a, 0x34466a][k % 2];
        a.one(
            x,
            y,
            h,
            if x < 88.0 { 0.04 } else { -0.04 },
            c,
            0x98a8cc,
            0xd8d4e4,
            if x < 88.0 { 1.0 } else { -1.0 },
        );
    }
    a
}

/// Snow, a hill, one line of footprints; a crown left at the bottom of it.
fn promise() -> Art {
    let mut a = Art::new(0x101830, 0x44587c);
    a.stars(80, 46.0, 15);
    a.hills(54.0, 12.0, 60.0, 50, 0x5c6c8c, 0x44546e);
    let slope = |x: f32| 84.0 - 40.0 * (-(x - 122.0f32).powi(2) / 1500.0).exp();
    for x in 0..W as i32 {
        let h = slope(x as f32);
        for y in h as i32..H as i32 {
            let t = (y as f32 - h) / 50.0;
            let grain = (hash(x, y, 51) - 0.5) * 0.2;
            if let Some(p) = a.at(x, y) {
                *p = mix(rgb(0xd0dcf0), rgb(0x6c80a4), t + grain);
            }
        }
    }
    // up at the top, a man on his face by a flat stone, and his light
    a.rect(114.0, 42.0, 20.0, 4.0, 0x4a5264);
    a.rect(114.0, 41.0, 20.0, 1.0, 0xe8f0fa);
    a.poly(
        &[
            (92.0, 50.0),
            (96.0, 45.0),
            (112.0, 41.0),
            (118.0, 40.0),
            (117.0, 44.0),
            (102.0, 50.0),
        ],
        0x5a2430,
    );
    a.oval(119.0, 40.0, 3.0, 2.6, 0x8a6a48);
    a.lamp(109.0, 36.0, 46.0);
    // the way he came
    for k in 0..15 {
        let t = k as f32 / 15.0;
        let x = 24.0 + t * 68.0;
        let y = slope(x) + 9.0 - t * 5.0;
        a.rect(x, y + (k % 2) as f32 * 2.0, 3.0, 1.0, 0x4c5e84);
    }
    // the crown, with a glove on it
    a.oval(20.0, 98.0, 13.0, 6.0, 0x6a7080);
    a.oval(20.0, 96.0, 12.0, 4.0, 0xdce6f4);
    a.crown(20.0, 88.0, 8.0);
    a.poly(
        &[
            (13.0, 86.0),
            (14.0, 82.0),
            (26.0, 81.0),
            (30.0, 85.0),
            (27.0, 87.0),
            (16.0, 88.0),
        ],
        0x5a3420,
    );
    a.snow(90, 52);
    a
}

/// The Good Intent, close-hauled, and one at the rail who does not go below.
fn ship() -> Art {
    let mut a = Art::new(0x1c2434, 0x6a7a84);
    for k in 0..26 {
        let (x, y) = (hash(k, 1, 61) * 180.0, 4.0 + hash(k, 2, 61) * 40.0);
        a.oval(
            x,
            y,
            16.0 + hash(k, 3, 61) * 18.0,
            4.0 + hash(k, 4, 61) * 4.0,
            [0x2a3444, 0x3a4654, 0x4c5a66][k as usize % 3],
        );
    }
    a.glow(134.0, 26.0, 40.0, 0xc8d0c0, 0.5);
    a.hills(76.0, 12.0, 22.0, 62, 0x3a5a68, 0x1c3440);
    // hull and masts, heeling
    let at = |u: f32, v: f32| (84.0 + u * 0.98 + v * 0.14, 80.0 - v + u * 0.09);
    for (m, h) in [(-22.0f32, 50.0f32), (12.0, 58.0)] {
        a.line(at(m, 6.0), at(m, h), 2.0, 0x3a2414);
        for (z0, z1, w) in [(14.0f32, 32.0f32, 17.0f32), (34.0, 47.0, 12.0)] {
            if z1 > h {
                continue;
            }
            let bulge = 6.0;
            a.poly(
                &[
                    at(m - w, z0),
                    at(m - w * 0.8, z1),
                    at(m + w * 0.8, z1),
                    at(m + w + bulge, (z0 + z1) / 2.0),
                    at(m + w, z0),
                ],
                0xa89c84,
            );
            a.poly(
                &[
                    at(m + 2.0, z0),
                    at(m + 2.0, z1),
                    at(m + w * 0.8, z1),
                    at(m + w + bulge, (z0 + z1) / 2.0),
                    at(m + w, z0),
                ],
                0xe0d4b8,
            );
        }
    }
    a.poly(&[at(26.0, 10.0), at(13.0, 46.0), at(52.0, 12.0)], 0xc8bca0);
    a.poly(
        &[
            at(-46.0, 12.0),
            at(-40.0, -4.0),
            at(30.0, -5.0),
            at(46.0, 9.0),
            at(30.0, 7.0),
            at(-28.0, 6.0),
            at(-30.0, 13.0),
        ],
        0x3a2418,
    );
    a.poly(
        &[
            at(-45.0, 9.0),
            at(-43.0, 5.0),
            at(38.0, 4.0),
            at(42.0, 7.0),
            at(-28.0, 5.0),
        ],
        0x8a5c34,
    );
    a.line(at(44.0, 9.0), at(62.0, 17.0), 2.0, 0x3a2414);
    // her, and the spade
    let (x, y) = at(-20.0, 7.0);
    a.one(x, y, 17.0, 0.04, 0x54202c, 0x8c3c40, 0xb8602c, 1.0);
    a.line((x + 6.0, y), (x + 8.0, y - 17.0), 1.0, 0xc8a070);
    a.poly(
        &[
            (x + 6.0, y - 17.0),
            (x + 10.0, y - 17.0),
            (x + 9.0, y - 23.0),
            (x + 7.0, y - 23.0),
        ],
        0xa8b0b8,
    );
    let (lx, ly) = at(-42.0, 17.0);
    a.lamp(lx, ly, 24.0);
    a.hills(94.0, 12.0, 17.0, 64, 0x4a7080, 0x142c38);
    for k in 0..60 {
        let (x, y) = (hash(k, 7, 61) * 176.0, 80.0 + hash(k, 8, 61) * 22.0);
        a.rect(
            x,
            y,
            2.0 + hash(k, 9, 61) * 5.0,
            1.0,
            if k % 3 == 0 { 0xdce8e8 } else { 0x7a9aa4 },
        );
    }
    for k in 0..90 {
        let (x, y) = (hash(k, 10, 61) * 180.0, hash(k, 11, 61) * 90.0);
        a.line((x, y), (x - 2.0, y + 5.0), 1.0, 0x7c8c98);
    }
    a
}

/// A desk at a window over the lagoon; letters, a leaning bottle, a mirror
/// that has a hill in it.
fn letters() -> Art {
    let mut a = Art::new(0x2a1c1c, 0x1c1214);
    // the window
    a.rect(14.0, 8.0, 66.0, 56.0, 0x4a3020);
    a.rect(17.0, 11.0, 60.0, 50.0, 0x1c2c50);
    for y in 11..61 {
        for x in 17..77 {
            if let Some(p) = a.at(x, y) {
                *p = mix(rgb(0x1a2850), rgb(0x6a6480), (y - 11) as f32 / 34.0);
            }
        }
    }
    a.oval(62.0, 22.0, 5.0, 5.0, 0xf0ecd0);
    a.rect(17.0, 46.0, 60.0, 15.0, 0x203c50);
    for k in 0..9 {
        let x = 17.0 + k as f32 * 6.6;
        let h = 5.0 + hash(k, 1, 71) * 9.0;
        a.rect(x, 46.0 - h, 6.0, h, 0x141c30);
        a.rect(x + 2.0, 46.0 - h * 0.6, 1.0, 2.0, 0xffc860);
    }
    for k in 0..12 {
        a.rect(
            57.0 + (hash(k, 2, 71) - 0.5) * 8.0,
            47.0 + k as f32,
            5.0,
            1.0,
            0xd8d4b8,
        );
    }
    a.rect(46.0, 11.0, 2.0, 50.0, 0x4a3020);
    a.rect(17.0, 34.0, 60.0, 2.0, 0x4a3020);
    // the mirror: not this room at all, but the back of a hill, and fires
    a.oval(130.0, 36.0, 25.0, 31.0, 0x8a6428);
    a.oval(130.0, 36.0, 22.0, 28.0, 0x281418);
    for y in 8..65 {
        for x in 107..153 {
            let (u, v) = ((x as f32 - 130.0) / 22.0, (y as f32 - 36.0) / 28.0);
            if u * u + v * v < 0.97 {
                let hill = 40.0 - 15.0 * (1.0 - u * u) + wave(x as f32 / 5.0, 72) * 4.0;
                let c = if (y as f32) < hill {
                    mix(rgb(0x301420), rgb(0x9a3c24), y as f32 / 44.0)
                } else {
                    rgb(0x18100f)
                };
                if let Some(p) = a.at(x, y) {
                    *p = c;
                }
            }
        }
    }
    for (x, y) in [(120.0, 50.0), (131.0, 46.0), (140.0, 52.0), (127.0, 56.0)] {
        a.glow(x, y, 9.0, 0xff7020, 1.4);
        a.rect(x, y - 1.0, 1.0, 2.0, 0xffd070);
        a.one(
            x + 4.0,
            y + 3.0,
            7.0,
            0.1,
            0x0a0808,
            0x3a1c14,
            0x0a0808,
            -1.0,
        );
    }
    // the desk
    a.poly(
        &[(4.0, 104.0), (12.0, 74.0), (166.0, 74.0), (174.0, 104.0)],
        0x6a4426,
    );
    a.rect(12.0, 74.0, 154.0, 2.0, 0x9a6c3c);
    for (x, y, r) in [
        (44.0, 88.0, 0.12f32),
        (56.0, 84.0, -0.2),
        (70.0, 92.0, 0.05),
        (62.0, 88.0, 0.3),
    ] {
        let at = |u: f32, v: f32| {
            (
                x + u * r.cos() - v * r.sin(),
                y + (u * r.sin() + v * r.cos()) * 0.6,
            )
        };
        a.poly(
            &[
                at(-13.0, -9.0),
                at(13.0, -9.0),
                at(13.0, 9.0),
                at(-13.0, 9.0),
            ],
            0xe8dcb8,
        );
        for k in 0..5 {
            let v = -6.0 + k as f32 * 3.0;
            a.line(
                at(-10.0, v),
                at(4.0 + hash(k, 3, 73) * 6.0, v),
                1.0,
                0x5a4a50,
            );
        }
    }
    // the first bottle, that leans; a candle; a pen
    a.poly(
        &[
            (98.0, 88.0),
            (97.0, 76.0),
            (101.0, 70.0),
            (102.0, 63.0),
            (106.0, 64.0),
            (105.0, 71.0),
            (110.0, 78.0),
            (108.0, 89.0),
        ],
        0x3a7a6a,
    );
    a.line((100.0, 86.0), (100.0, 77.0), 1.0, 0x9ce0c8);
    a.rect(22.0, 74.0, 5.0, 12.0, 0xe8e0c8);
    a.poly(&[(23.0, 73.0), (24.5, 67.0), (26.0, 73.0)], 0xffe890);
    a.glow(24.5, 70.0, 58.0, 0xffa850, 1.1);
    a.line((82.0, 96.0), (92.0, 80.0), 1.0, 0xf0ece0);
    a
}

/// Forty casks by night in a yard; a small king and a man with a torch.
fn casks() -> Art {
    let mut a = Art::new(0x0e0e18, 0x241c20);
    a.rect(0.0, 0.0, 176.0, 70.0, 0x2a2428);
    for y in 0..12 {
        for x in 0..14 {
            let o = (y % 2) as f32 * 7.0;
            let c = [0x342c30, 0x2e272b, 0x3a3034][(hash(x, y, 81) * 2.99) as usize];
            a.rect(x as f32 * 14.0 - o, y as f32 * 6.0, 13.0, 5.0, c);
        }
    }
    // the library's one lit window, books in it
    a.rect(112.0, 8.0, 34.0, 30.0, 0x1a1210);
    a.rect(114.0, 10.0, 30.0, 26.0, 0xe0a848);
    for r in 0..3 {
        for k in 0..13 {
            let c = [0x6a2a20, 0x2c3c5c, 0x3c5a38, 0x7a5a2c, 0x4a2c4a]
                [(hash(k, r, 82) * 4.99) as usize];
            let h = 5.0 + hash(k, r, 83) * 2.0;
            a.rect(115.0 + k as f32 * 2.2, 18.0 + r as f32 * 8.0 - h, 2.0, h, c);
        }
        a.rect(114.0, 18.0 + r as f32 * 8.0, 30.0, 1.0, 0x5a3818);
    }
    a.rect(128.0, 10.0, 2.0, 26.0, 0x1a1210);
    a.glow(129.0, 24.0, 40.0, 0xffb858, 0.6);
    a.rect(0.0, 70.0, 176.0, 34.0, 0x342c2a);
    for k in 0..60 {
        a.rect(
            hash(k, 4, 81) * 176.0,
            72.0 + hash(k, 5, 81) * 30.0,
            7.0,
            1.0,
            0x443a36,
        );
    }
    // casks, on their sides, in a stack
    let mut cask = |x: f32, y: f32| {
        a.oval(x, y, 9.0, 9.0, 0x2a180c);
        a.oval(x, y, 8.0, 8.0, 0x7a4c26);
        a.oval(x - 1.0, y - 1.0, 6.0, 6.0, 0x96622f);
        for k in -1..=1 {
            a.line(
                (x + k as f32 * 3.0, y - 5.0),
                (x + k as f32 * 3.0, y + 5.0),
                1.0,
                0x5a3418,
            );
        }
        a.rect(x - 1.0, y - 1.0, 2.0, 2.0, 0x1a0e08);
    };
    for (row, n) in [(0, 6), (1, 5), (2, 4)] {
        for k in 0..n {
            cask(
                12.0 + k as f32 * 17.0 + row as f32 * 8.5,
                90.0 - row as f32 * 14.5,
            );
        }
    }
    a.poly(
        &[(20.0, 100.0), (60.0, 98.0), (72.0, 101.0), (40.0, 103.0)],
        0x1a1c28,
    );
    // the man, his torch, and the king in a night-shirt with his crown on
    a.glow(116.0, 58.0, 66.0, 0xff9030, 1.4);
    a.one(
        122.0, 100.0, 36.0, -0.02, 0x3a2c24, 0x7a5434, 0x5a5048, -1.0,
    );
    a.line((118.0, 76.0), (115.0, 62.0), 2.0, 0x5a3418);
    a.poly(
        &[
            (111.0, 63.0),
            (113.0, 53.0),
            (115.0, 48.0),
            (118.0, 54.0),
            (119.0, 63.0),
        ],
        0xff9028,
    );
    a.poly(&[(113.0, 62.0), (115.0, 54.0), (117.0, 62.0)], 0xfff0a0);
    a.one(152.0, 100.0, 30.0, 0.0, 0xb8b0a0, 0xf0e4c8, 0x6a4a30, -1.0);
    a.crown(152.0, 68.0, 4.0);
    a
}

/// The stone instruments of Suryagarh, at the moment of the shadow.
fn eclipse() -> Art {
    let mut a = Art::new(0x201430, 0xb85c34);
    a.stars(40, 40.0, 91);
    for k in 0..40 {
        let t = k as f32 / 40.0 * TAU;
        let r = 17.0 + hash(k, 1, 92) * 16.0;
        a.line(
            (88.0 + t.cos() * 11.0, 26.0 + t.sin() * 11.0),
            (88.0 + t.cos() * r, 26.0 + t.sin() * r),
            1.0,
            0xc87848,
        );
    }
    a.glow(88.0, 26.0, 52.0, 0xffc080, 1.0);
    a.oval(88.0, 26.0, 12.0, 12.0, 0xffe0a0);
    a.oval(88.5, 26.5, 11.0, 11.0, 0x0c0814);
    a.hills(70.0, 6.0, 50.0, 93, 0x6a3428, 0x4a241e);
    // domes on the skyline
    for (x, h, r) in [
        (18.0f32, 16.0f32, 8.0f32),
        (38.0, 11.0, 6.0),
        (152.0, 18.0, 9.0),
        (170.0, 12.0, 6.0),
    ] {
        a.rect(x - r, 72.0 - h, r * 2.0, h, 0x3c1c20);
        a.oval(x, 72.0 - h, r, r * 1.1, 0x3c1c20);
        a.line((x, 72.0 - h - r), (x, 72.0 - h - r - 5.0), 1.0, 0x3c1c20);
    }
    a.rect(0.0, 72.0, 176.0, 32.0, 0xa8623c);
    for k in 0..12 {
        a.line((88.0, 60.0), (k as f32 * 32.0 - 88.0, 104.0), 1.0, 0x8a4c30);
    }
    // the great stair of the sundial, and its two wings
    a.poly(
        &[(66.0, 90.0), (112.0, 40.0), (118.0, 40.0), (118.0, 90.0)],
        0xd88c58,
    );
    a.poly(
        &[(118.0, 40.0), (126.0, 46.0), (126.0, 94.0), (118.0, 90.0)],
        0x8c4c34,
    );
    for k in 0..15 {
        let t = k as f32 / 15.0;
        a.rect(68.0 + t * 44.0, 87.0 - t * 48.0, 5.0, 1.0, 0x9c5c3c);
    }
    for s in [-1.0f32, 1.0] {
        for j in 0..7 {
            for k in 0..=24 {
                let t = PI * (0.08 + 0.42 * k as f32 / 24.0);
                let x = 96.0 + s * (18.0 + t.cos() * 34.0);
                a.dot(
                    x,
                    78.0 + t.sin() * 18.0 + j as f32 * 0.8 - 6.0,
                    if j < 2 { 0xf0b078 } else { 0xb87048 },
                );
            }
        }
    }
    // the reckoner, with his papers, and a small daughter who looks up
    a.one(38.0, 99.0, 32.0, 0.0, 0xd8b890, 0xfff0d0, 0x2a1a18, 1.0);
    a.poly(
        &[(33.0, 70.0), (34.0, 65.0), (43.0, 65.0), (44.0, 70.0)],
        0xc84830,
    );
    a.poly(
        &[(42.0, 82.0), (53.0, 79.0), (54.0, 85.0), (43.0, 88.0)],
        0xf0e8cc,
    );
    a.one(58.0, 100.0, 19.0, 0.0, 0x8c2c4c, 0xd85878, 0x1a1014, 1.0);
    a
}

/// A sick man in bed, and on his feet a child of about four, pointing.
fn sickroom() -> Art {
    let mut a = Art::new(0x5a3428, 0x3a2220);
    // a lattice, with the day behind it
    a.rect(12.0, 8.0, 40.0, 48.0, 0xf0c070);
    for k in 0..7 {
        a.line(
            (12.0 + k as f32 * 6.6, 8.0),
            (12.0 + k as f32 * 6.6, 56.0),
            1.0,
            0x5a2c1c,
        );
        a.line(
            (12.0, 8.0 + k as f32 * 8.0),
            (52.0, 8.0 + k as f32 * 8.0),
            1.0,
            0x5a2c1c,
        );
    }
    a.poly(
        &[(12.0, 56.0), (52.0, 56.0), (96.0, 104.0), (30.0, 104.0)],
        0x7a4a34,
    );
    a.glow(40.0, 40.0, 90.0, 0xffc070, 0.7);
    // shelves of jars
    for r in 0..2 {
        let y = 24.0 + r as f32 * 17.0;
        a.rect(112.0, y, 56.0, 2.0, 0x3a2014);
        for k in 0..7 {
            let c = [0x3a6a6a, 0xa8683a, 0x7a8a4a, 0xc8a060, 0x6a3a4a]
                [(hash(k, r, 101) * 4.99) as usize];
            let h = 6.0 + hash(k, r, 102) * 5.0;
            a.rect(114.0 + k as f32 * 7.6, y - h, 5.0, h, c);
            a.rect(115.0 + k as f32 * 7.6, y - h - 2.0, 3.0, 2.0, 0xd8c8a0);
        }
    }
    // the bed
    a.rect(62.0, 78.0, 104.0, 8.0, 0x4a2a18);
    a.rect(64.0, 86.0, 5.0, 12.0, 0x4a2a18);
    a.rect(158.0, 62.0, 6.0, 36.0, 0x4a2a18);
    a.poly(
        &[
            (62.0, 78.0),
            (64.0, 68.0),
            (92.0, 63.0),
            (126.0, 66.0),
            (136.0, 78.0),
        ],
        0xa83c34,
    );
    for k in 0..7 {
        a.line(
            (68.0 + k as f32 * 10.0, 77.0),
            (70.0 + k as f32 * 10.0, 67.0),
            1.0,
            0xe0a050,
        );
    }
    a.poly(
        &[(132.0, 78.0), (134.0, 66.0), (158.0, 62.0), (158.0, 78.0)],
        0xf0e8d8,
    );
    a.oval(142.0, 62.0, 8.0, 7.5, 0xe0b490);
    a.poly(
        &[(134.0, 64.0), (137.0, 74.0), (147.0, 72.0), (149.0, 64.0)],
        0x9a5a30,
    );
    a.oval(146.0, 57.0, 7.0, 4.0, 0x9a5a30);
    a.dot(139.0, 61.0, 0x2a1814);
    a.dot(137.0, 63.0, 0x90c0d8);
    a.dot(137.0, 65.0, 0x90c0d8);
    // the boy
    a.poly(
        &[(76.0, 68.0), (78.0, 52.0), (90.0, 52.0), (94.0, 68.0)],
        0xe8dcc0,
    );
    a.oval(85.0, 45.0, 7.0, 7.0, 0x1c1210);
    a.oval(87.0, 46.0, 5.0, 5.5, 0xa8704c);
    a.dot(89.0, 45.0, 0x1c1210);
    a.line((90.0, 56.0), (104.0, 50.0), 2.4, 0xa8704c);
    // a lamp, a jug
    a.rect(100.0, 90.0, 24.0, 3.0, 0x6a4020);
    a.lamp(107.0, 85.0, 22.0);
    a.poly(
        &[
            (114.0, 90.0),
            (113.0, 82.0),
            (116.0, 78.0),
            (120.0, 82.0),
            (119.0, 90.0),
        ],
        0xc88a3c,
    );
    // the physician, who has given up
    a.one(40.0, 101.0, 44.0, 0.02, 0x2c5a54, 0x5a9a80, 0x2a1c1c, 1.0);
    a
}

/// A king looks into a well, and it is not he who looks back.
fn well() -> Art {
    let mut a = Art::new(0x2c4a3c, 0x6a8a4c);
    for k in 0..90 {
        let (x, y) = (hash(k, 1, 111) * 180.0, hash(k, 2, 111) * 44.0);
        a.oval(
            x,
            y,
            8.0,
            5.0,
            [0x1e3a2c, 0x2c5438, 0x44703c, 0x6a9048][(hash(k, 3, 111) * 3.99) as usize],
        );
    }
    for k in 0..7 {
        // the banyan's hanging roots
        let x = 10.0 + k as f32 * 27.0 + hash(k, 4, 111) * 9.0;
        a.line(
            (x, 26.0),
            (x + hash(k, 5, 111) * 5.0, 66.0),
            1.0 + (k % 3) as f32,
            0x5a4430,
        );
    }
    a.rect(0.0, 64.0, 176.0, 40.0, 0xb88a54);
    for k in 0..90 {
        a.rect(
            hash(k, 6, 111) * 176.0,
            65.0 + hash(k, 7, 111) * 38.0,
            3.0,
            1.0,
            0xa07444,
        );
    }
    // the well, seen from above
    a.oval(92.0, 80.0, 50.0, 22.0, 0x5a4438);
    a.oval(92.0, 77.0, 50.0, 22.0, 0xd0b48c);
    for k in 0..22 {
        let t = k as f32 / 22.0 * TAU;
        a.line(
            (92.0 + t.cos() * 39.0, 77.0 + t.sin() * 16.0),
            (92.0 + t.cos() * 49.0, 77.0 + t.sin() * 21.0),
            1.0,
            0x8c7050,
        );
    }
    a.oval(92.0, 78.0, 39.0, 16.0, 0x0c1420);
    a.oval(92.0, 80.0, 36.0, 13.0, 0x18304a);
    // in it: a tired young man, a lamp, his back to something
    a.glow(100.0, 80.0, 30.0, 0xffb860, 0.9);
    a.oval(88.0, 80.0, 9.0, 7.0, 0x7a4c28);
    a.oval(88.0, 81.0, 7.0, 6.0, 0xe0b894);
    a.rect(84.0, 80.0, 2.0, 1.0, 0x2a1a18);
    a.rect(90.0, 80.0, 2.0, 1.0, 0x2a1a18);
    a.rect(86.0, 84.0, 5.0, 1.0, 0xa05848);
    a.poly(
        &[
            (74.0, 91.0),
            (82.0, 87.0),
            (95.0, 87.0),
            (104.0, 91.0),
            (92.0, 93.0),
        ],
        0xd8d4c8,
    );
    a.lamp(106.0, 80.0, 14.0);
    for k in 0..4 {
        let r = 14.0 + k as f32 * 6.0;
        for j in 0..40 {
            let t = j as f32 / 40.0 * TAU + k as f32;
            if j % 5 < 3 && r < 34.0 {
                a.dot(90.0 + t.cos() * r, 80.0 + t.sin() * r * 0.36, 0x5a84a0);
            }
        }
    }
    // the king, leaning over
    a.one(40.0, 88.0, 54.0, 0.24, 0x8c2434, 0xd84c44, 0x1c1214, 1.0);
    a.poly(
        &[(46.0, 40.0), (50.0, 34.0), (62.0, 35.0), (63.0, 41.0)],
        0xf0e0c0,
    );
    a.oval(56.0, 35.0, 2.0, 2.0, 0x3ca0a0);
    a.line((48.0, 58.0), (62.0, 68.0), 4.0, 0xd84c44);
    a
}

/// Two go up through the snow, one with a lamp, one with a paper umbrella.
fn envoy() -> Art {
    let mut a = Art::new(0xc8ccc8, 0xe8e4d8);
    // as such things are painted there: mist, ink, a red seal
    for (y, amp, c, d) in [
        (48.0, 40.0, 0xa8b0b4, 0xd8dcd8),
        (62.0, 34.0, 0x7c8890, 0xccd2d0),
        (78.0, 22.0, 0x5c6870, 0xc8ccc8),
    ] {
        a.hills(y, amp, 44.0, c ^ 7, c, d);
    }
    for k in 0..14 {
        let (x, h) = (8.0 + hash(k, 1, 121) * 164.0, 9.0 + hash(k, 2, 121) * 14.0);
        let y = 74.0 + hash(k, 3, 121) * 6.0;
        a.line((x, y), (x, y - h), 1.0, 0x343a3c);
        for j in 0..4 {
            let f = j as f32;
            a.line(
                (x - 1.0 - f, y - h + 3.0 + f * 2.6),
                (x + 1.0 + f, y - h + 3.0 + f * 2.6),
                1.0,
                if j % 2 == 0 { 0x2c3434 } else { 0xf0f0ec },
            );
        }
    }
    for x in 0..W as i32 {
        let h = 92.0 - x as f32 * 0.16 - wave(x as f32 / 30.0, 122) * 5.0;
        for y in h as i32..H as i32 {
            if let Some(p) = a.at(x, y) {
                *p = mix(
                    rgb(0xf4f2ea),
                    rgb(0xc4ccd0),
                    (y as f32 - h) / 34.0 + (hash(x, y, 123) - 0.5) * 0.15,
                );
            }
        }
    }
    a.glow(118.0, 60.0, 34.0, 0xffb060, 0.5);
    a.one(110.0, 86.0, 34.0, 0.06, 0x3a2028, 0x7a3a38, 0x8a7a68, 1.0);
    a.poly(
        &[(102.0, 86.0), (104.0, 64.0), (108.0, 58.0), (106.0, 86.0)],
        0x2a1820,
    );
    a.lamp(121.0, 67.0, 20.0);
    a.line((114.0, 68.0), (121.0, 63.0), 2.0, 0x7a3a38);
    a.one(78.0, 91.0, 32.0, 0.05, 0x2c4c6c, 0x5c84a0, 0x181414, 1.0);
    a.line((84.0, 78.0), (86.0, 48.0), 1.0, 0x3a2418);
    a.poly(
        &[
            (66.0, 54.0),
            (76.0, 45.0),
            (86.0, 42.0),
            (97.0, 45.0),
            (106.0, 54.0),
        ],
        0xc84830,
    );
    for k in 0..5 {
        a.line((86.0, 42.0), (68.0 + k as f32 * 9.0, 54.0), 1.0, 0x8c2c20);
    }
    for k in 0..9 {
        let x = 6.0 + k as f32 * 8.0;
        a.rect(
            x,
            97.0 - x * 0.16 + (k % 2) as f32 * 3.0,
            3.0,
            1.0,
            0x8c98a4,
        );
    }
    a.snow(80, 124);
    a.rect(156.0, 8.0, 12.0, 12.0, 0xb83428);
    for (x, y, w, h) in [
        (158.0, 10.0, 8.0, 1.0),
        (161.0, 10.0, 1.0, 8.0),
        (158.0, 14.0, 8.0, 1.0),
        (158.0, 17.0, 8.0, 1.0),
        (164.0, 12.0, 1.0, 6.0),
    ] {
        a.rect(x, y, w, h, 0xf0e0d0);
    }
    a
}

/// A candidate's cell; ten tallies on the wall, and the ninth turned round.
fn examiner() -> Art {
    let mut a = Art::new(0x4a3428, 0x2c1e1a);
    // the round window, bamboo, the moon
    a.oval(42.0, 34.0, 27.0, 27.0, 0x2a1812);
    a.oval(42.0, 34.0, 24.0, 24.0, 0x34507c);
    a.oval(50.0, 26.0, 7.0, 7.0, 0xf4f0d8);
    a.glow(50.0, 26.0, 28.0, 0xc8d4e8, 0.5);
    for (x, l) in [(28.0f32, 0.1f32), (37.0, -0.06), (56.0, 0.08)] {
        for y in 11..58 {
            let xx = x + (y as f32 - 34.0) * l;
            if (xx - 42.0).powi(2) + (y as f32 - 34.0).powi(2) < 560.0 {
                a.rect(
                    xx,
                    y as f32,
                    2.0,
                    1.0,
                    if y % 9 == 0 { 0x0e1a18 } else { 0x1e3a30 },
                );
                if y % 7 == 0 {
                    a.line((xx, y as f32), (xx + 7.0, y as f32 + 3.0), 1.0, 0x1e3a30);
                }
            }
        }
    }
    // the tallies
    a.rect(80.0, 12.0, 90.0, 2.0, 0x1c100c);
    for k in 0..10 {
        let x = 82.0 + k as f32 * 8.8;
        if k == 8 {
            a.rect(x, 16.0, 6.0, 22.0, 0x1a100c);
            a.rect(x + 1.0, 17.0, 4.0, 20.0, 0x3a241a);
            a.glow(x + 3.0, 27.0, 14.0, 0xffc870, 0.6);
            continue;
        }
        a.rect(x, 16.0, 6.0, 22.0, 0xc8a468);
        a.rect(x + 5.0, 16.0, 1.0, 22.0, 0x8a6838);
        for j in 0..4 {
            a.rect(x + 1.0, 19.0 + j as f32 * 4.6, 3.0, 1.0, 0x2a1814);
            a.rect(
                x + 1.0 + (hash(k, j, 131) * 2.0).floor(),
                18.0 + j as f32 * 4.6,
                1.0,
                3.0,
                0x2a1814,
            );
        }
        a.dot(x + 3.0, 14.0, 0xc83828);
        a.dot(x + 3.0, 15.0, 0xc83828);
    }
    // the desk, the paper with drops on it, and the candidate, who has wept
    a.rect(60.0, 76.0, 112.0, 5.0, 0x8a4428);
    a.rect(60.0, 81.0, 112.0, 3.0, 0x4a2014);
    a.rect(66.0, 84.0, 6.0, 20.0, 0x5a2c1a);
    a.rect(160.0, 84.0, 6.0, 20.0, 0x5a2c1a);
    a.one(
        118.0, 104.0, 56.0, -0.07, 0x2c4460, 0x587c9c, 0x181214, -1.0,
    );
    a.poly(
        &[(108.0, 50.0), (110.0, 43.0), (121.0, 43.0), (123.0, 50.0)],
        0x181214,
    );
    a.rect(60.0, 76.0, 112.0, 5.0, 0x8a4428);
    a.poly(
        &[(78.0, 76.0), (84.0, 72.0), (116.0, 72.0), (112.0, 76.0)],
        0xf4ecd4,
    );
    for k in 0..7 {
        a.rect(86.0 + k as f32 * 3.6, 73.0, 1.0, 2.0, 0x2a2020);
    }
    a.dot(102.0, 74.0, 0x7ca0b8);
    a.dot(98.0, 73.0, 0x7ca0b8);
    a.line((104.0, 74.0), (107.0, 60.0), 1.0, 0x3a2014);
    a.rect(148.0, 66.0, 4.0, 10.0, 0xc83828);
    a.poly(&[(148.5, 65.0), (150.0, 59.0), (151.5, 65.0)], 0xfff0a0);
    a.glow(150.0, 62.0, 56.0, 0xffa850, 1.0);
    a.dot(112.0, 57.0, 0xb8dcec);
    a
}

/// Black wax on paper: dogs, a hand that has begun to close, what is left
/// of a name.
fn rubbing() -> Art {
    let mut a = Art::new(0xd8ccb0, 0xc8b894);
    let (x0, y0, x1, y1) = (10i32, 5i32, 166i32, 99i32);
    for y in y0..y1 {
        for x in x0..x1 {
            let edge = (x - x0).min(x1 - 1 - x).min((y - y0).min(y1 - 1 - y)) as f32;
            let g = hash(x, y, 141);
            // (the folds, where the wax has cracked)
            let fold = (x - 88).abs() == 0
                || (x - 49).abs() == 0
                || (x - 127).abs() == 0
                || (y - 52).abs() == 0;
            if g < 0.05 + 0.4 * (1.0 - edge / 4.0).max(0.0) || fold && g < 0.6 {
                continue;
            }
            if let Some(p) = a.at(x, y) {
                *p = rgb(if g > 0.8 { 0x34302e } else { 0x1e1b1c });
            }
        }
    }
    let pale = 0xd0c4a8;
    for k in 0..9 {
        a.dog(24.0 + k as f32 * 16.0, 17.0, 9.0, 1.0, pale);
        a.dog(20.0 + k as f32 * 16.0, 96.0, 9.0, -1.0, pale);
    }
    a.rect(14.0, 20.0, 148.0, 1.0, pale);
    a.rect(14.0, 84.0, 148.0, 1.0, pale);
    // the hand, its fingers bent in a little
    a.oval(52.0, 60.0, 11.0, 12.0, pale);
    for (dx, l, b) in [
        (-9.0f32, 14.0f32, 4.0f32),
        (-3.5, 18.0, 2.0),
        (2.5, 17.0, -1.5),
        (8.0, 13.0, -4.0),
    ] {
        a.line(
            (52.0 + dx, 54.0),
            (52.0 + dx * 1.1, 54.0 - l * 0.6),
            4.6,
            pale,
        );
        a.line(
            (52.0 + dx * 1.1, 54.0 - l * 0.6),
            (52.0 + dx * 1.1 + b, 54.0 - l),
            4.2,
            pale,
        );
    }
    a.line((61.0, 63.0), (69.0, 55.0), 5.0, pale);
    a.line((69.0, 55.0), (68.0, 49.0), 4.0, pale);
    a.oval(52.0, 62.0, 5.0, 5.0, 0x8a8270);
    // three worn away, and three that are not
    for k in 0..3 {
        let x = 86.0 + k as f32 * 12.0;
        for j in 0..26 {
            a.dot(
                x + hash(j, k, 142) * 8.0,
                46.0 + hash(j, k, 143) * 14.0,
                0x5a5448,
            );
        }
    }
    let mut cut = |v: &[((f32, f32), (f32, f32))]| {
        for (p, q) in v {
            a.line((p.0, p.1), (q.0, q.1), 2.4, pale);
        }
    };
    cut(&[
        ((123.0, 46.0), (123.0, 60.0)),
        ((123.0, 46.0), (129.0, 48.0)),
        ((129.0, 48.0), (124.0, 53.0)),
        ((125.0, 53.0), (130.0, 60.0)),
    ]);
    cut(&[((137.0, 46.0), (137.0, 60.0))]);
    cut(&[
        ((152.0, 47.0), (146.0, 47.0)),
        ((146.0, 47.0), (144.0, 53.0)),
        ((144.0, 53.0), (146.0, 60.0)),
        ((146.0, 60.0), (152.0, 59.0)),
    ]);
    for k in 0..34 {
        // what somebody scratched under it, smaller and smaller
        let x = 82.0 + k as f32 * 2.2;
        let h = 4.0 - k as f32 * 0.08;
        if k % 6 != 5 {
            a.line(
                (x, 72.0),
                (x + hash(k, 1, 144) * 2.0 - 0.5, 72.0 + h),
                1.0,
                0x9a907c,
            );
        }
    }
    a
}

// ------------------------------------------------- held up in quests' scenes

impl Art {
    /// Dug earth or rock: courses of stones, darker away from (lx, ly).
    fn rock(&mut self, seed: u32, lit: u32, dark: u32, lx: f32, ly: f32, reach: f32) {
        let (a, b) = (rgb(lit), rgb(dark));
        for y in 0..H as i32 {
            for x in 0..W as i32 {
                let row = y / 7;
                let u = x + (hash(row, 0, seed) * 11.0) as i32;
                let one = hash(u / 11, row, seed ^ 5);
                let edge = u % 11 == 0 || y % 7 == 0;
                let d = (x as f32 - lx).hypot((y as f32 - ly) * 1.2) / reach;
                let t = d + (one - 0.5) * 0.4 + edge as i32 as f32 * 0.35;
                self.px[y as usize * W + x as usize] = mix(a, b, t);
            }
        }
    }
    /// An orc at work, `h` high, a pick over the shoulder or a lamp in hand.
    fn orc(&mut self, x: f32, y: f32, h: f32, side: f32, cloth: u32) {
        self.one(x, y, h, side * 0.06, 0x3a4a2a, 0x5f8a3a, 0x3a5a28, side);
        self.poly(
            &[
                (x - h * 0.17, y - h * 0.1),
                (x - h * 0.13, y - h * 0.55),
                (x + h * 0.13, y - h * 0.55),
                (x + h * 0.17, y - h * 0.1),
            ],
            cloth,
        );
        // the head, broad, green, with the tusks up
        let (hx, hy) = (x + side * h * 0.09, y - h * 0.9);
        self.oval(hx, hy, h * 0.12, h * 0.11, 0x5f8a3a);
        self.oval(
            hx - side * h * 0.03,
            hy - h * 0.07,
            h * 0.13,
            h * 0.06,
            0xc89830,
        );
        self.dot(hx + side * h * 0.06, hy, 0x1a1010);
        self.dot(hx + side * h * 0.09, hy + h * 0.06, 0xf0ead0);
        self.dot(hx + side * h * 0.05, hy + h * 0.06, 0xf0ead0);
    }
    /// The black dog that has no inside: a hole of that shape, with stars.
    fn hole_dog(&mut self, x: f32, y: f32, s: f32, dir: f32) {
        for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            self.dog(x + dx, y + dy, s, dir, 0x7480b8);
        }
        self.dog(x, y, s, dir, 0x04040a);
        for k in 0..(s * 0.5) as i32 {
            let (u, v) = (hash(k, 1, 77) - 0.5, hash(k, 2, 77));
            self.dot(x + u * s * 0.8, y - s * (0.4 + v * 0.2), 0xc8d0f0);
        }
        self.dot(x + s * 0.55 * dir, y - s * 0.86, 0xf0ecd0);
    }
}

/// The flat stone from close to, dogs round it, and a light in the hole.
fn stone() -> Art {
    let mut a = Art::new(0x0e1424, 0x2a3850);
    a.stars(70, 40.0, 161);
    a.hills(46.0, 12.0, 50.0, 162, 0x26343c, 0x141c22);
    a.hills(70.0, 5.0, 26.0, 163, 0x2e4434, 0x141e18);
    a.oval(88.0, 78.0, 70.0, 23.0, 0x2a3038);
    a.oval(88.0, 74.0, 70.0, 23.0, 0x6a727c);
    a.oval(88.0, 74.0, 64.0, 20.0, 0x7c848c);
    for k in 0..11 {
        let t = k as f32 / 11.0 * TAU;
        let (x, y) = (88.0 + t.cos() * 53.0, 77.0 + t.sin() * 15.5);
        a.dog(x, y, 9.0, if t.sin() > 0.0 { -1.0 } else { 1.0 }, 0x4a525c);
    }
    for k in 0..70 {
        let (x, y) = (62.0 + hash(k, 1, 164) * 52.0, 68.0 + hash(k, 2, 164) * 12.0);
        a.dot(x, y, 0x98a0a6);
    }
    // the hole as big as a coin, and what comes up out of it
    for y in 2..74 {
        let up = (74 - y) as f32 / 72.0;
        let half = 2.5 + up * 11.0;
        for x in 70..107 {
            let d = (x as f32 - 88.0).abs() / half;
            if let Some(p) = a.at(x, y).filter(|_| d < 1.0) {
                *p = mix(
                    *p,
                    rgb(0xffd890),
                    (1.0 - d * d) * (1.0 - up).powf(0.8) * 0.7,
                );
            }
        }
    }
    a.glow(88.0, 74.0, 22.0, 0xffb050, 0.8);
    a.oval(88.0, 74.0, 3.6, 1.8, 0xfff0b0);
    for k in 0..22 {
        a.dot(
            80.0 + hash(k, 3, 164) * 16.0,
            18.0 + hash(k, 4, 164) * 52.0,
            0xffe8b0,
        );
    }
    a.one(24.0, 100.0, 46.0, 0.12, 0x4a2c34, 0x9a5c48, 0x2a1c18, 1.0);
    a.lamp(40.0, 72.0, 34.0);
    a.line((29.0, 74.0), (39.0, 68.0), 2.6, 0x9a5c48);
    a
}

/// One night off: on his back in the grass, with other people's dogs.
fn stars() -> Art {
    let mut a = Art::new(0x0a1028, 0x34486c);
    for k in 0..260 {
        // the Milky Way, over the hill
        let t = hash(k, 1, 171);
        let w = (hash(k, 2, 171) + hash(k, 3, 171) - 1.0) * 26.0;
        let (x, y) = (t * 190.0 - 6.0, 66.0 - t * 62.0 + w);
        a.dot(x, y, [0x6a78a8, 0xa8b0d8, 0xf0ecd8][k as usize % 3]);
    }
    a.glow(60.0, 40.0, 60.0, 0x5a68a8, 0.6);
    a.glow(130.0, 16.0, 56.0, 0x6a68a8, 0.6);
    a.stars(120, 70.0, 172);
    for (x, y) in [(30.0f32, 18.0f32), (118.0, 44.0), (150.0, 60.0)] {
        a.rect(x - 2.0, y, 5.0, 1.0, 0xc8d4f0);
        a.rect(x, y - 2.0, 1.0, 5.0, 0xc8d4f0);
        a.dot(x, y, 0xffffff);
    }
    a.line((100.0, 10.0), (124.0, 20.0), 1.0, 0xf0ecd8);
    a.hills(84.0, 14.0, 110.0, 173, 0x34543c, 0x101c18);
    for k in 0..120 {
        let x = hash(k, 5, 171) * 176.0;
        let y = 84.0 + hash(k, 6, 171) * 18.0;
        a.line(
            (x, y),
            (x + 1.0, y - 4.0),
            1.0,
            [0x2a4632, 0x4a7048][k as usize % 2],
        );
    }
    // him, and an arm up at a star
    a.poly(
        &[
            (66.0, 92.0),
            (68.0, 85.0),
            (96.0, 84.0),
            (112.0, 89.0),
            (112.0, 93.0),
        ],
        0xd8d0c0,
    );
    a.poly(
        &[(68.0, 86.0), (96.0, 84.5), (110.0, 88.5), (96.0, 88.0)],
        0xf4ecdc,
    );
    a.oval(61.0, 86.0, 6.0, 5.0, 0x7a4c28);
    a.oval(62.5, 85.0, 4.4, 4.2, 0xe0b894);
    a.line((74.0, 86.0), (82.0, 68.0), 2.6, 0xf4ecdc);
    a.line((82.0, 68.0), (84.0, 62.0), 1.6, 0xe0b894);
    a.dog(42.0, 95.0, 16.0, 1.0, 0x6a4a30);
    a.dog(126.0, 96.0, 15.0, -1.0, 0x9a8468);
    a.dog(144.0, 92.0, 11.0, -1.0, 0x3a3430);
    a.dog(22.0, 90.0, 10.0, 1.0, 0xb8a890);
    a
}

/// Two hundred years' digging: props, rails, lamps of leaning glass, and
/// orcs who are proud of it.
fn workings() -> Art {
    let mut a = Art::new(0, 0);
    a.rock(181, 0x8a5c3c, 0x1c1412, 92.0, 46.0, 88.0);
    a.poly(
        &[
            (20.0, 104.0),
            (34.0, 24.0),
            (60.0, 10.0),
            (122.0, 10.0),
            (146.0, 24.0),
            (160.0, 104.0),
        ],
        0x2a1c16,
    );
    a.poly(
        &[
            (80.0, 60.0),
            (81.0, 42.0),
            (86.0, 38.0),
            (94.0, 38.0),
            (99.0, 42.0),
            (100.0, 60.0),
        ],
        0xffd890,
    );
    a.poly(
        &[(20.0, 104.0), (80.0, 60.0), (100.0, 60.0), (160.0, 104.0)],
        0x5a3c28,
    );
    a.glow(90.0, 50.0, 60.0, 0xffa040, 0.55);
    // the frames, going away
    for k in 0..5 {
        let f = [1.0f32, 0.72, 0.52, 0.38, 0.28][k];
        let (l, r) = (90.0 - 62.0 * f, 90.0 + 62.0 * f);
        let (t, b) = (50.0 - 38.0 * f, 58.0 + 44.0 * f);
        let c = [0x4a3020, 0x5e3e28, 0x7a5232, 0x9a6a40, 0xc08a50][k];
        let w = 9.0 * f;
        a.rect(l, t, w, b - t, c);
        a.rect(r - w, t, w, b - t, c);
        a.rect(l - 3.0 * f, t - 2.0, r - l + 6.0 * f, w, c);
        a.line((l + w, t + w * 2.4), (l + w * 2.4, t + w), 2.0 * f + 1.0, c);
        a.line((r - w, t + w * 2.4), (r - w * 2.4, t + w), 2.0 * f + 1.0, c);
    }
    for s in [-1.0f32, 1.0] {
        a.line(
            (90.0 + s * 3.0, 60.0),
            (90.0 + s * 22.0, 104.0),
            1.6,
            0xa8a49c,
        );
    }
    for k in 0..7 {
        let t = (k as f32 / 7.0).powf(1.7);
        a.rect(
            90.0 - 5.0 - 22.0 * t,
            61.0 + 42.0 * t,
            10.0 + 44.0 * t,
            1.0 + 2.0 * t,
            0x3a2418,
        );
    }
    // a tub of spoil, those who push it, one with a pick, one with his tea
    a.poly(
        &[(78.0, 84.0), (75.0, 70.0), (107.0, 70.0), (104.0, 84.0)],
        0x4a4e56,
    );
    a.poly(
        &[
            (75.0, 70.0),
            (82.0, 63.0),
            (92.0, 65.0),
            (100.0, 62.0),
            (107.0, 70.0),
        ],
        0x8a6a4c,
    );
    a.rect(75.0, 70.0, 32.0, 2.0, 0x7a8088);
    a.oval(82.0, 86.0, 3.4, 3.4, 0x1a1614);
    a.oval(100.0, 86.0, 3.4, 3.4, 0x1a1614);
    a.orc(120.0, 96.0, 34.0, -1.0, 0x6a3a2a);
    a.orc(58.0, 98.0, 36.0, 1.0, 0x3a4a6a);
    a.line((62.0, 78.0), (52.0, 58.0), 2.0, 0x8a5c34);
    a.line((44.0, 62.0), (60.0, 55.0), 2.0, 0xa8b0b8);
    a.oval(148.0, 98.0, 9.0, 6.0, 0x3a2a20);
    a.orc(147.0, 95.0, 25.0, -1.0, 0x7a6a34);
    a.rect(137.0, 80.0, 4.0, 4.0, 0xe8e0c8);
    a.dot(138.0, 77.0, 0xd8d0c0);
    a.dot(139.0, 75.0, 0xa8a090);
    for (x, y, r) in [
        (42.0f32, 30.0f32, 34.0f32),
        (138.0, 30.0, 34.0),
        (66.0, 38.0, 20.0),
        (114.0, 38.0, 20.0),
    ] {
        a.glow(x, y, r, 0x90e0b0, 1.2);
        a.line((x, y - 6.0), (x, y - 12.0), 1.0, 0x1a1210);
        let s = r / 12.0;
        a.poly(
            &[
                (x - s, y + s * 1.6),
                (x - s * 0.4, y - s * 1.8),
                (x + s * 0.9, y - s * 1.7),
                (x + s * 1.4, y + s * 1.4),
            ],
            0x9ce0b8,
        );
        a.dot(x, y, 0xf4ffe8);
    }
    a
}

/// Her own place, under the hill: glass, and a chair nobody has sat in.
fn witch() -> Art {
    let mut a = Art::new(0, 0);
    a.rock(191, 0x6a5470, 0x18121c, 100.0, 60.0, 96.0);
    // round glasses on the wall, and what is in each
    for (x, y, r, k) in [
        (26.0f32, 28.0f32, 13.0f32, 0),
        (58.0, 20.0, 10.0, 1),
        (150.0, 26.0, 14.0, 2),
        (122.0, 16.0, 8.0, 3),
        (160.0, 60.0, 9.0, 1),
    ] {
        a.oval(x, y, r + 2.0, r + 2.0, 0x8a6428);
        let c = [0x24405c, 0x5a2a20, 0x2a4a34, 0x8890b0][k];
        a.oval(x, y, r, r, c);
        match k {
            0 => {
                a.poly(
                    &[
                        (x - 11.0, y + 7.0),
                        (x - 2.0, y - 3.0),
                        (x + 3.0, y - 3.0),
                        (x + 11.0, y + 7.0),
                    ],
                    0xc8d4e8,
                );
                a.rect(x - 1.0, y - 5.0, 3.0, 2.0, 0x5a6474);
            }
            1 => {
                a.rect(x - 4.0, y - 1.0, 8.0, 6.0, 0x1a1010);
                a.poly(
                    &[(x - 4.0, y - 1.0), (x, y - 7.0), (x + 4.0, y - 1.0)],
                    0xff9030,
                );
            }
            2 => a.tree(x, y + 9.0, 19.0, 0x2e5a34, 0x4a7a40, 0x86a858, 192),
            _ => a.oval(x, y, 3.0, 3.0, 0xf0ecd0),
        }
        a.line(
            (x - r * 0.6, y - r * 0.3),
            (x - r * 0.1, y - r * 0.8),
            1.0,
            0xe8f0f8,
        );
    }
    a.rect(0.0, 88.0, 176.0, 16.0, 0x2c2024);
    for k in 0..40 {
        a.rect(
            hash(k, 1, 193) * 176.0,
            89.0 + hash(k, 2, 193) * 14.0,
            6.0,
            1.0,
            0x3e2e32,
        );
    }
    // the furnace, with a bottle on the pipe
    a.poly(
        &[
            (4.0, 90.0),
            (6.0, 62.0),
            (14.0, 54.0),
            (30.0, 54.0),
            (38.0, 62.0),
            (40.0, 90.0),
        ],
        0x6a4a40,
    );
    a.oval(22.0, 74.0, 9.0, 8.0, 0xffb040);
    a.oval(22.0, 75.0, 6.0, 5.0, 0xfff0b0);
    a.glow(22.0, 74.0, 60.0, 0xff8a30, 1.1);
    // a table, laid for two, and years and years of bottles
    a.rect(112.0, 74.0, 50.0, 3.0, 0x7a5232);
    a.rect(116.0, 77.0, 3.0, 17.0, 0x5a3a24);
    a.rect(155.0, 77.0, 3.0, 17.0, 0x5a3a24);
    a.oval(122.0, 73.0, 5.0, 1.4, 0xe8e0c8);
    a.oval(150.0, 73.0, 5.0, 1.4, 0xe8e0c8);
    for k in 0..6 {
        let x = 129.0 + k as f32 * 3.0;
        a.rect(
            x,
            67.0 + (k % 3) as f32,
            2.0,
            7.0 - (k % 3) as f32,
            [0x3a7a6a, 0x5a6aa8, 0xa86a4a][k % 3],
        );
    }
    a.rect(163.0, 70.0, 3.0, 26.0, 0x5a3a24);
    a.rect(156.0, 84.0, 10.0, 2.0, 0x7a5232);
    // Maerwyn: red hair gone white in one lock; the spade
    a.one(80.0, 100.0, 60.0, 0.0, 0x40203c, 0x8a3c50, 0xb8602c, -1.0);
    a.poly(
        &[
            (81.0, 38.0),
            (87.0, 40.0),
            (92.0, 62.0),
            (88.0, 66.0),
            (82.0, 52.0),
        ],
        0xb8602c,
    );
    a.poly(
        &[(82.0, 40.0), (84.0, 40.0), (88.0, 62.0), (86.0, 62.0)],
        0xf0e8e0,
    );
    a.dot(75.0, 45.0, 0x1a1418);
    a.line((66.0, 100.0), (63.0, 52.0), 2.0, 0xa8784c);
    a.poly(
        &[
            (59.0, 52.0),
            (67.0, 51.0),
            (66.0, 38.0),
            (63.0, 34.0),
            (60.0, 39.0),
        ],
        0xb8c0c8,
    );
    a.line((73.0, 66.0), (65.0, 68.0), 4.0, 0x8a3c50);
    a.oval(65.0, 68.0, 2.4, 2.4, 0xd8ac88);
    a.glow(76.0, 52.0, 34.0, 0xffa050, 0.35);
    a
}

/// The hill cut through: she on this side of a hand's breadth of stone, he
/// on that; and behind him, nothing.
fn wall() -> Art {
    let mut a = Art::new(0, 0);
    a.rock(201, 0x7a5a48, 0x1e1614, 70.0, 60.0, 84.0);
    a.poly(
        &[
            (0.0, 96.0),
            (0.0, 34.0),
            (26.0, 26.0),
            (70.0, 30.0),
            (74.0, 96.0),
        ],
        0x3a2620,
    );
    a.poly(
        &[
            (84.0, 96.0),
            (84.0, 34.0),
            (104.0, 28.0),
            (134.0, 32.0),
            (136.0, 96.0),
        ],
        0x242838,
    );
    // what is behind the door
    for y in 0..H as i32 {
        for x in 134..W as i32 {
            let d = (x - 134) as f32 / 9.0 + (wave(y as f32 / 7.0, 202) - 0.5) * 1.4;
            if let Some(p) = a.at(x, y) {
                *p = mix(*p, rgb(0x000000), d);
            }
        }
    }
    a.glow(38.0, 62.0, 52.0, 0x90e0b0, 0.8);
    a.glow(104.0, 66.0, 40.0, 0xffb050, 1.1);
    // she, her hand flat to the wall
    a.one(52.0, 95.0, 52.0, 0.06, 0x40203c, 0x8a3c50, 0xb8602c, 1.0);
    a.poly(
        &[
            (50.0, 42.0),
            (45.0, 46.0),
            (43.0, 64.0),
            (48.0, 66.0),
            (53.0, 52.0),
        ],
        0xb8602c,
    );
    a.line((57.0, 62.0), (71.0, 56.0), 4.0, 0x8a3c50);
    a.line((72.0, 58.0), (73.0, 50.0), 3.0, 0xd8ac88);
    a.line((22.0, 96.0), (28.0, 60.0), 2.0, 0xa8784c);
    a.poly(
        &[
            (25.0, 60.0),
            (32.0, 61.0),
            (32.0, 49.0),
            (29.0, 46.0),
            (26.0, 49.0),
        ],
        0xb8c0c8,
    );
    // he, his back to the dark, his arms out, and turning his head
    a.one(120.0, 95.0, 50.0, 0.1, 0x8a8478, 0xd8d0c0, 0x7a4c28, -1.0);
    a.line((126.0, 62.0), (133.0, 44.0), 3.6, 0xd8d0c0);
    a.line((126.0, 66.0), (134.0, 84.0), 3.6, 0xd8d0c0);
    a.line((118.0, 62.0), (92.0, 56.0), 3.6, 0xd8d0c0);
    a.line((91.0, 58.0), (87.0, 52.0), 3.0, 0xe0b894);
    a.lamp(103.0, 90.0, 16.0);
    // roots at the top, and the stone with its hole, far up
    for k in 0..9 {
        let x = 8.0 + k as f32 * 15.0;
        a.line(
            (x, 0.0),
            (
                x + hash(k, 1, 203) * 12.0 - 6.0,
                12.0 + hash(k, 2, 203) * 16.0,
            ),
            1.0,
            0x4a3a28,
        );
    }
    a.line((112.0, 0.0), (112.0, 30.0), 1.0, 0xffe0a0);
    a
}

/// It is asked what it is called; and comes to see who is asking.
fn nameless() -> Art {
    let mut a = Art::new(0, 0);
    a.rock(211, 0x6a5a5c, 0x161218, 88.0, 74.0, 92.0);
    a.poly(
        &[
            (34.0, 104.0),
            (34.0, 36.0),
            (52.0, 12.0),
            (88.0, 3.0),
            (124.0, 12.0),
            (142.0, 36.0),
            (142.0, 104.0),
        ],
        0x020206,
    );
    // stars in there, where there was never anything to have a star
    for k in 0..46 {
        let (x, y) = (42.0 + hash(k, 1, 212) * 92.0, 12.0 + hash(k, 2, 212) * 60.0);
        a.dot(x, y, [0x3a4468, 0x8890c0, 0xf0ecd8][k as usize % 3]);
    }
    a.rect(0.0, 92.0, 176.0, 12.0, 0x3a3034);
    a.poly(
        &[(34.0, 92.0), (142.0, 92.0), (150.0, 104.0), (26.0, 104.0)],
        0x1c181e,
    );
    a.hole_dog(84.0, 96.0, 48.0, 1.0);
    a.glow(24.0, 66.0, 40.0, 0xffb050, 0.9);
    a.glow(156.0, 66.0, 40.0, 0x90e0b0, 0.8);
    a.one(20.0, 101.0, 46.0, 0.02, 0x8a8478, 0xe8e0d0, 0x7a4c28, 1.0);
    a.line((25.0, 74.0), (40.0, 84.0), 3.4, 0xe8e0d0);
    a.oval(42.0, 85.0, 2.4, 2.0, 0xe0b894);
    a.one(
        158.0, 101.0, 46.0, -0.02, 0x40203c, 0x8a3c50, 0xb8602c, -1.0,
    );
    a.poly(
        &[(158.0, 54.0), (163.0, 58.0), (165.0, 74.0), (160.0, 76.0)],
        0xb8602c,
    );
    a.lamp(8.0, 84.0, 14.0);
    a
}

/// The Midsummer Oak, that they all said was a stick.
fn oak() -> Art {
    let mut a = Art::new(0x5a8cb8, 0xf0d8a0);
    for k in 0..12 {
        let (x, y) = (hash(k, 1, 221) * 176.0, 8.0 + hash(k, 2, 221) * 24.0);
        a.oval(x, y, 14.0, 3.6, 0xe8e4dc);
    }
    a.hills(64.0, 14.0, 50.0, 222, 0x8aa888, 0x6a9064);
    a.hills(76.0, 8.0, 34.0, 223, 0x7aa850, 0x3e6a34);
    // a village, a mill
    for (x, w) in [(14.0f32, 13.0f32), (32.0, 10.0), (150.0, 12.0)] {
        a.rect(x, 62.0, w, 8.0, 0xe0d0b0);
        a.poly(
            &[(x - 2.0, 62.0), (x + w / 2.0, 54.0), (x + w + 2.0, 62.0)],
            0x9a5a3c,
        );
        a.rect(x + 3.0, 65.0, 2.0, 2.0, 0x3a2a24);
    }
    a.tree(94.0, 92.0, 104.0, 0x2a5a30, 0x4a8438, 0x90b850, 224);
    a.poly(
        &[(84.0, 94.0), (89.0, 62.0), (100.0, 62.0), (106.0, 94.0)],
        0x5a3e28,
    );
    a.poly(
        &[(95.0, 94.0), (96.0, 62.0), (100.0, 62.0), (106.0, 94.0)],
        0x8a6440,
    );
    a.oval(94.0, 95.0, 58.0, 5.0, 0x3a6430);
    // two with their backs to it, a chess-board between, and the dog
    let sit = |a: &mut Art, x: f32, side: f32, gown: u32, lit: u32, hair: u32| {
        a.one(x, 95.0, 27.0, 0.0, gown, lit, hair, side);
        a.poly(
            &[
                (x, 95.0),
                (x, 88.0),
                (x + side * 14.0, 90.0),
                (x + side * 17.0, 95.0),
            ],
            lit,
        );
    };
    sit(&mut a, 58.0, 1.0, 0x8a8478, 0xe8e0d0, 0x7a4c28);
    sit(&mut a, 112.0, -1.0, 0x5a2c4c, 0xa84c60, 0xb8602c);
    a.poly(
        &[(78.0, 96.0), (81.0, 92.0), (94.0, 92.0), (92.0, 96.0)],
        0xe8dcc0,
    );
    for k in 0..5 {
        a.rect(
            81.0 + k as f32 * 2.6,
            90.0 + (k % 2) as f32,
            1.0,
            3.0,
            if k % 2 == 0 { 0x2a1c18 } else { 0xfff8e8 },
        );
    }
    a.hole_dog(142.0, 98.0, 17.0, -1.0);
    a.glow(150.0, 30.0, 80.0, 0xffd080, 0.12);
    a
}

impl Art {
    /// The Swallower: a great round head, dark as plums, with gold in its
    /// ears, and no more of it than that.
    fn head(&mut self, x: f32, y: f32, r: f32, open: f32) {
        let q = |v: f32| v * r;
        // where a body would begin there is only a rag of night
        for k in 0..9 {
            let u = (k as f32 / 8.0 - 0.5) * 1.1;
            let l = 0.35 + hash(k, 1, 301) * 0.4;
            self.poly(
                &[
                    (x + q(u - 0.12), y + q(0.75)),
                    (x + q(u + 0.12), y + q(0.75)),
                    (x + q(u * 1.2), y + q(0.95 + l)),
                ],
                [0x241c40, 0x342a58][k as usize % 2],
            );
        }
        self.oval(x, y, r, q(0.96), 0x2a2048);
        self.oval(x - q(0.06), y - q(0.05), q(0.92), q(0.88), 0x4a3a78);
        self.oval(x - q(0.16), y - q(0.2), q(0.66), q(0.56), 0x5c4a90);
        for s in [-1.0f32, 1.0] {
            self.oval(x + s * q(1.02), y + q(0.02), q(0.14), q(0.24), 0x4a3a78);
            self.oval(x + s * q(1.06), y + q(0.42), q(0.17), q(0.2), 0xe8b840);
            self.oval(x + s * q(1.06), y + q(0.42), q(0.09), q(0.11), 0x3a2a30);
            self.oval(x + s * q(0.38), y - q(0.14), q(0.2), q(0.17), 0xf4ecd8);
            self.oval(x + s * q(0.36), y - q(0.1), q(0.09), q(0.11), 0x1a1018);
            self.dot(x + s * q(0.36) - 1.0, y - q(0.14), 0xffffff);
            // brows, that go up in the middle, and moustaches
            self.line(
                (x + s * q(0.18), y - q(0.46)),
                (x + s * q(0.62), y - q(0.34)),
                q(0.09).max(1.0),
                0x141024,
            );
            self.line(
                (x + s * q(0.08), y + q(0.24)),
                (x + s * q(0.5), y + q(0.2)),
                q(0.1).max(1.0),
                0x141024,
            );
            self.line(
                (x + s * q(0.5), y + q(0.2)),
                (x + s * q(0.74), y + q(0.02)),
                q(0.07).max(1.0),
                0x141024,
            );
        }
        self.oval(x, y + q(0.06), q(0.12), q(0.14), 0x6a58a0);
        self.oval(x, y + q(0.48), q(0.36), q(0.08 + 0.26 * open), 0x180c18);
        // the crown, a little on one side
        self.poly(
            &[
                (x - q(0.62), y - q(0.66)),
                (x - q(0.68), y - q(1.12)),
                (x - q(0.32), y - q(0.92)),
                (x + q(0.04), y - q(1.36)),
                (x + q(0.34), y - q(0.94)),
                (x + q(0.72), y - q(1.08)),
                (x + q(0.62), y - q(0.66)),
            ],
            0xd8a030,
        );
        self.line(
            (x - q(0.62), y - q(0.7)),
            (x + q(0.62), y - q(0.7)),
            q(0.1).max(1.0),
            0xf0cc60,
        );
        self.oval(x + q(0.03), y - q(0.98), q(0.09), q(0.1), 0xc83848);
    }
    /// One of a crowd, from behind: a head and shoulders.
    fn back(&mut self, x: f32, y: f32, s: f32, cloth: u32, hair: u32) {
        self.oval(x, y + s * 0.9, s * 0.8, s * 0.7, cloth);
        self.rect(x - s * 0.8, y + s * 0.9, s * 1.6, s * 2.0, cloth);
        self.oval(x, y, s * 0.42, s * 0.48, hair);
    }
}
const CROWD: [u32; 7] = [
    0xb84a34, 0xd89a3c, 0x3a7a6a, 0x8a3458, 0xe0d0a8, 0x44588c, 0x9c6a34,
];

/// At the bottom of the stepwell, with a slice of noon that it has saved.
fn swallower() -> Art {
    let mut a = Art::new(0x3a2c30, 0x14101c);
    // steps coming down on both sides, and a hand's breadth of sky
    for k in 0..9 {
        let f = k as f32;
        let c = mix(rgb(0xb08458), rgb(0x2a1e28), f / 9.0);
        let c = (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
        let w = 78.0 - f * 6.4;
        a.rect(88.0 - w - 14.0, f * 9.0, 14.0, 104.0, c);
        a.rect(88.0 + w, f * 9.0, 14.0, 104.0, c);
        a.rect(88.0 - w - 14.0, f * 9.0, 14.0, 1.0, 0xc89868);
        a.rect(88.0 + w, f * 9.0, 14.0, 1.0, 0xc89868);
    }
    a.rect(60.0, 0.0, 56.0, 6.0, 0x90c0d8);
    a.poly(
        &[(66.0, 6.0), (110.0, 6.0), (124.0, 96.0), (52.0, 96.0)],
        0x30262e,
    );
    a.rect(0.0, 90.0, 176.0, 14.0, 0x241a24);
    for k in 0..40 {
        let (x, y) = (
            20.0 + hash(k, 1, 302) * 136.0,
            90.0 + hash(k, 2, 302) * 12.0,
        );
        a.rect(x, y, 3.0, 1.0, [0x3a2c34, 0x6a5038][k as usize % 2]);
    }
    a.glow(88.0, 74.0, 74.0, 0xffd070, 1.1);
    a.head(88.0, 56.0, 27.0, 0.8);
    // the slice, held very carefully between the teeth
    a.glow(88.0, 71.0, 26.0, 0xffd870, 1.2);
    a.poly(
        &[
            (78.0, 68.0),
            (98.0, 68.0),
            (94.0, 74.0),
            (88.0, 76.0),
            (82.0, 74.0),
        ],
        0xfff4b0,
    );
    // what people have thrown down to it, by way of rubbish
    a.poly(
        &[(30.0, 96.0), (38.0, 84.0), (46.0, 94.0), (38.0, 101.0)],
        0xc84a34,
    );
    a.line((38.0, 101.0), (52.0, 100.0), 1.0, 0xe8d8b0);
    a.oval(136.0, 96.0, 7.0, 4.0, 0x7a5a34);
    a.oval(136.0, 94.0, 5.0, 2.0, 0x1a1214);
    a
}

/// The King and the Well, on the ghats: and who is playing the Well.
fn play() -> Art {
    let mut a = Art::new(0x241a44, 0xc86a48);
    a.stars(50, 40.0, 311);
    a.rect(0.0, 58.0, 176.0, 14.0, 0x7a4a5c);
    for k in 0..50 {
        a.rect(
            hash(k, 1, 312) * 176.0,
            58.0 + hash(k, 2, 312) * 13.0,
            5.0,
            1.0,
            [0xe09a68, 0x5a3a58][k as usize % 2],
        );
    }
    // a cloth hung between poles, lamps on it
    a.rect(32.0, 16.0, 112.0, 56.0, 0x8a2c34);
    for k in 0..14 {
        a.rect(32.0 + k as f32 * 8.0, 16.0, 3.0, 56.0, 0xa83c3c);
    }
    a.rect(32.0, 16.0, 112.0, 5.0, 0xe0a83c);
    for k in 0..15 {
        a.poly(
            &[
                (32.0 + k as f32 * 7.5, 21.0),
                (39.0 + k as f32 * 7.5, 21.0),
                (35.5 + k as f32 * 7.5, 27.0),
            ],
            [0xe0a83c, 0x3a7a6a][k % 2],
        );
    }
    a.rect(28.0, 10.0, 4.0, 66.0, 0x5a3820);
    a.rect(144.0, 10.0, 4.0, 66.0, 0x5a3820);
    a.rect(18.0, 72.0, 140.0, 8.0, 0x9a6a40);
    a.rect(18.0, 72.0, 140.0, 1.0, 0xe0b070);
    // the well, painted on boards, and the Well
    a.head(104.0, 46.0, 15.0, 1.0);
    a.poly(
        &[(82.0, 72.0), (80.0, 58.0), (128.0, 58.0), (126.0, 72.0)],
        0xb8a890,
    );
    for k in 0..6 {
        a.rect(
            82.0 + k as f32 * 8.0,
            59.0 + (k % 2) as f32 * 6.0,
            6.0,
            5.0,
            0x988870,
        );
    }
    // the King, who has waited thirty years for such a Well
    a.one(58.0, 72.0, 38.0, 0.1, 0x3a5a9c, 0x7a98d0, 0xe0dcd0, 1.0);
    a.poly(
        &[(54.0, 38.0), (56.0, 31.0), (66.0, 31.0), (68.0, 38.0)],
        0xe8b840,
    );
    a.line((63.0, 50.0), (74.0, 44.0), 3.0, 0x7a98d0);
    for x in [24.0f32, 152.0] {
        a.line((x, 72.0), (x, 56.0), 2.0, 0x5a3820);
        a.glow(x, 50.0, 40.0, 0xffa040, 1.0);
        a.poly(&[(x - 3.0, 55.0), (x, 44.0), (x + 3.0, 55.0)], 0xffd060);
    }
    for k in 0..26 {
        let (x, y) = (
            4.0 + (k % 13) as f32 * 14.0 + (k / 13) as f32 * 7.0,
            84.0 + (k / 13) as f32 * 9.0,
        );
        a.back(
            x,
            y + hash(k, 3, 313) * 3.0,
            7.0,
            CROWD[k as usize % 7],
            if k % 5 == 0 { 0xd8d0c0 } else { 0x1a1214 },
        );
        if k % 4 == 1 {
            // (somebody cannot bear it, and calls out)
            a.line((x + 4.0, y + 6.0), (x + 7.0, y - 7.0), 2.4, 0xa8704c);
        }
    }
    a
}

/// The sun goes out, and nobody was told: every pot in Kanakpur.
fn drums() -> Art {
    let mut a = Art::new(0x140e2c, 0x6a3a58);
    a.stars(90, 58.0, 321);
    for k in 0..34 {
        let t = k as f32 / 34.0 * TAU;
        let r = 20.0 + hash(k, 1, 322) * 15.0;
        a.line(
            (122.0 + t.cos() * 13.0, 26.0 + t.sin() * 13.0),
            (122.0 + t.cos() * r, 26.0 + t.sin() * r),
            1.0,
            0x8a5a78,
        );
    }
    a.glow(122.0, 26.0, 50.0, 0xffc080, 0.8);
    // it has it nearly all in: one edge shows
    a.oval(122.0, 26.0, 13.0, 13.0, 0xfff0b0);
    a.head(118.0, 25.0, 13.0, 0.4);
    // towers of the temple, the steps, the water
    for (x, w, h) in [
        (20.0f32, 15.0f32, 46.0f32),
        (44.0, 11.0, 30.0),
        (4.0, 9.0, 26.0),
    ] {
        for k in 0..7 {
            let f = k as f32 / 7.0;
            a.rect(
                x - w * (1.0 - f * 0.7),
                70.0 - h * f - h / 7.0,
                w * 2.0 * (1.0 - f * 0.7),
                h / 7.0,
                [0x4a2c48, 0x5c3854][k % 2],
            );
        }
        a.oval(x, 69.0 - h, 3.0, 3.0, 0xe0a83c);
    }
    for k in 0..5 {
        a.rect(
            0.0,
            70.0 + k as f32 * 4.0,
            176.0,
            4.0,
            [0x8a5858, 0x744a50, 0x8a5858, 0x643e4a, 0x744a50][k],
        );
        a.rect(0.0, 70.0 + k as f32 * 4.0, 176.0, 1.0, 0xa87468);
    }
    // everyone, with whatever they had in their hands
    for k in 0..11 {
        let x = 8.0 + k as f32 * 16.0 + hash(k, 2, 323) * 5.0;
        let y = 84.0 + hash(k, 3, 323) * 18.0;
        let h = 21.0 + hash(k, 4, 323) * 7.0;
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let c = CROWD[k as usize % 7];
        a.one(x, y, h, 0.0, c, c, 0x1a1214, s);
        a.line(
            (x + s * 3.0, y - h * 0.68),
            (x + s * 7.0, y - h * 1.08),
            2.0,
            0xa8704c,
        );
        a.line(
            (x + s * 7.0, y - h * 1.08),
            (x + s * 4.0, y - h * 1.3),
            1.0,
            0xe0c898,
        );
        a.oval(
            x + s * 7.0,
            y - h * 0.5,
            4.0,
            3.2,
            [0xc88a3c, 0x9aa0a8, 0xb05838][k as usize % 3],
        );
        a.oval(x + s * 7.0, y - h * 0.5 - 1.0, 2.6, 1.6, 0x2a1a18);
    }
    a
}

// ------------------------------------------------------------- a chessboard

/// The pieces of the first part of a FEN, by squares from a8 on.
fn men_of(fen: &str) -> Option<[char; 64]> {
    let mut v = [' '; 64];
    let rows: Vec<&str> = fen.split('/').collect();
    if rows.len() != 8 {
        return None;
    }
    for (y, row) in rows.iter().enumerate() {
        let mut x = 0;
        for c in row.chars() {
            match c {
                '1'..='8' => x += c as usize - '0' as usize,
                _ if "kqrbnpKQRBNP".contains(c) && x < 8 => {
                    v[y * 8 + x] = c;
                    x += 1;
                }
                _ => return None,
            }
        }
        if x != 8 {
            return None;
        }
    }
    Some(v)
}
/// The men, eleven wide: `#` the body, `+` its lit side, `o` a gold touch.
const MEN: [(char, [&str; 11]); 6] = [
    (
        'p',
        [
            "", "", "", "    ##", "   +###", "   +###", "    ##", "   +###", "   +###", "  +#####",
            "",
        ],
    ),
    (
        'r',
        [
            "",
            "  ## # ##",
            "  +######",
            "  +######",
            "   +####",
            "   +####",
            "   +####",
            "   +####",
            "  +######",
            " +########",
            "",
        ],
    ),
    (
        'n',
        [
            "",
            "    # #",
            "   +####",
            "  +#####",
            " +#######",
            " +### ###",
            "     +###",
            "    +####",
            "   +#####",
            "  +######",
            "",
        ],
    ),
    (
        'b',
        [
            "     o",
            "    ##",
            "   +###",
            "  +#####",
            "  +## ##",
            "  +#####",
            "   +###",
            "    ##",
            "   +###",
            "  +######",
            "",
        ],
    ),
    (
        'q',
        [
            "o   o   o",
            "#   #   #",
            "##  #  ##",
            " ## # ##",
            "  +####",
            "   +##",
            "   ooo",
            "   +##",
            "  +####",
            " +######",
            "",
        ],
    ),
    (
        'k',
        [
            "    o", "   ooo", "    o", "  +####", " +######", " +######", "  +####", "   ooo",
            "  +####", " +######", "",
        ],
    ),
];
/// a to h, and 1 to 8, three wide and five high, a row in each octal digit
const SIGNS: [u32; 16] = [
    0o25755, 0o65656, 0o34443, 0o65556, 0o74647, 0o74644, 0o34553, 0o55755, 0o26227, 0o61247,
    0o61216, 0o55711, 0o74616, 0o34657, 0o71122, 0o75757,
];

fn board(men: &[char; 64]) -> Art {
    let mut a = Art::new(0x24382e, 0x14201c);
    // leaves about it
    for k in 0..90 {
        let s = if k % 2 == 0 { 0.0 } else { 140.0 };
        let (x, y) = (s + hash(k, 1, 401) * 36.0, hash(k, 2, 401) * 104.0);
        let c = [0x2c4a38, 0x3a5f44, 0x1e3428, 0x4c7450][k as usize % 4];
        a.poly(&[(x, y - 4.0), (x + 3.0, y), (x, y + 4.0), (x - 3.0, y)], c);
    }
    for x in [16.0f32, 160.0] {
        a.line((x, 0.0), (x, 24.0), 1.0, 0x8a7040);
        a.lamp(x, 30.0, 30.0);
    }
    a.rect(29.0, 0.0, 109.0, 104.0, 0x6a4a2c);
    a.rect(30.0, 0.0, 107.0, 104.0, 0x8a6440);
    a.rect(38.0, 0.0, 98.0, 98.0, 0x3a2818);
    let sign = |a: &mut Art, n: usize, x: f32, y: f32| {
        for r in 0..5 {
            let bits = SIGNS[n] >> ((4 - r) * 3) & 7;
            for c in 0..3 {
                if bits >> (2 - c) & 1 == 1 {
                    a.dot(x + c as f32, y + r as f32, 0xf0dca8);
                }
            }
        }
    };
    for y in 0..8usize {
        sign(&mut a, 15 - y, 32.0, y as f32 * 12.0 + 4.0);
        sign(&mut a, y, y as f32 * 12.0 + 44.0, 99.0);
        for x in 0..8usize {
            let (sx, sy) = (39.0 + x as f32 * 12.0, 1.0 + y as f32 * 12.0);
            let c = if (x + y) % 2 == 0 { 0xe0dcc4 } else { 0x6a947c };
            a.rect(sx, sy, 12.0, 12.0, c);
            for k in 0..5 {
                let g = (x * 8 + y) as i32;
                let c = if (x + y) % 2 == 0 { 0xd0cab0 } else { 0x5e866f };
                a.dot(sx + hash(g, k, 402) * 11.0, sy + hash(g, k, 403) * 11.0, c);
            }
            let man = men[y * 8 + x];
            let Some(m) = MEN.iter().find(|m| m.0 == man.to_ascii_lowercase()) else {
                continue;
            };
            let (body, lit, edge) = if man.is_uppercase() {
                (0xf4ead0, 0xffffff, 0x4a3420)
            } else {
                (0x1e4a40, 0x4a8874, 0x081410)
            };
            let on = |r: i32, c: i32| {
                (r >= 0 && c >= 0)
                    .then(|| m.1.get(r as usize)?.as_bytes().get(c as usize).copied())
                    .flatten()
                    .filter(|b| *b != b' ')
            };
            for r in -1..12 {
                for c in -1..12 {
                    let (px, py) = (sx + 1.0 + c as f32, sy + 1.0 + r as f32);
                    match on(r, c) {
                        Some(b'o') => a.dot(px, py, 0xe0a830),
                        Some(b'+') => a.dot(px, py, lit),
                        Some(_) => a.dot(px, py, body),
                        None if [(0, 1), (0, -1), (1, 0), (-1, 0)]
                            .iter()
                            .any(|d| on(r + d.0, c + d.1).is_some()) =>
                        {
                            a.dot(px, py, edge)
                        }
                        None => {}
                    }
                }
            }
        }
    }
    a
}

/// By the lake, by lamplight: who is playing, and who used to.
fn twelfth() -> Art {
    let mut a = Art::new(0x0e1838, 0x4a5c88);
    a.stars(110, 52.0, 411);
    a.moon(34.0, 18.0, 8.0, true, 0);
    a.hills(52.0, 18.0, 60.0, 412, 0x2c3c58, 0x223048);
    a.rect(0.0, 52.0, 176.0, 22.0, 0x2a4060);
    for k in 0..60 {
        let (x, y) = (hash(k, 1, 413) * 176.0, 53.0 + hash(k, 2, 413) * 20.0);
        a.rect(
            x,
            y,
            3.0 + hash(k, 3, 413) * 7.0,
            1.0,
            [0x3c5878, 0x6a88a8, 0x203450][k as usize % 3],
        );
    }
    for k in 0..9 {
        a.rect(
            30.0 - (k % 3) as f32 * 2.0,
            54.0 + k as f32 * 2.0,
            8.0 + (k % 2) as f32 * 4.0,
            1.0,
            0xd8dcc8,
        );
    }
    // swans, that have views on it
    for (x, s) in [(62.0f32, 1.0f32), (134.0, -1.0)] {
        a.oval(x, 62.0, 6.0, 2.6, 0xe8ecf0);
        a.line((x + s * 5.0, 61.0), (x + s * 7.0, 55.0), 1.6, 0xe8ecf0);
        a.dot(x + s * 9.0, 55.0, 0xe08030);
    }
    a.hills(80.0, 5.0, 40.0, 414, 0x34543c, 0x1a2c20);
    // the onlookers, at the edge of the light
    for k in 0..15 {
        let x = 4.0 + k as f32 * 12.0;
        if (50.0..126.0).contains(&x) {
            continue;
        }
        let c = [0x44587c, 0x3c6a5c, 0x6a5a80][k as usize % 3];
        a.one(
            x,
            84.0 + (k % 3) as f32 * 2.0,
            20.0,
            0.0,
            c,
            0x98a8c4,
            [0xd8d4e4, 0xc8a860][k as usize % 2],
            if x < 88.0 { 1.0 } else { -1.0 },
        );
    }
    // the board, seen from the side, and the men on it
    a.poly(
        &[(56.0, 92.0), (120.0, 92.0), (130.0, 101.0), (46.0, 101.0)],
        0xc8ccb8,
    );
    for r in 0..3 {
        for c in 0..8 {
            if (r + c) % 2 == 0 {
                let (y0, y1) = (92.0 + r as f32 * 3.0, 95.0 + r as f32 * 3.0);
                let at = |c: f32, y: f32| (88.0 + (c - 4.0) * (8.0 + (y - 92.0) * 0.28), y);
                let c = c as f32;
                a.poly(
                    &[at(c, y0), at(c + 1.0, y0), at(c + 1.0, y1), at(c, y1)],
                    0x5a8470,
                );
            }
        }
    }
    for (x, h, c) in [
        (62.0f32, 12.0f32, 0x2a6454),
        (69.0, 7.0, 0x2a6454),
        (82.0, 9.0, 0x2a6454),
        (98.0, 13.0, 0xf0e4c4),
        (108.0, 7.0, 0xf0ead8),
        (113.0, 12.0, 0xf0ead8),
        (118.0, 7.0, 0xf0ead8),
    ] {
        a.poly(
            &[
                (x - 2.6, 97.0),
                (x - 1.0, 97.0 - h * 0.7),
                (x + 1.0, 97.0 - h * 0.7),
                (x + 2.6, 97.0),
            ],
            c,
        );
        a.oval(x, 97.0 - h * 0.8, 1.8, 1.8, c);
    }
    a.one(42.0, 102.0, 42.0, 0.06, 0x8c9cc0, 0xd0dcf0, 0xe8e4f0, 1.0);
    a.poly(
        &[(38.0, 66.0), (38.0, 86.0), (43.0, 84.0), (44.0, 66.0)],
        0xe8e4f0,
    );
    a.one(
        134.0, 102.0, 40.0, -0.06, 0x6a4a34, 0xa87a50, 0x5a3c28, -1.0,
    );
    // and behind the chair somebody with a crown, a hand on its back
    let (gx, gy) = (150.0, 100.0);
    a.glow(gx, gy - 22.0, 30.0, 0x90b8ff, 0.7);
    a.one(gx, gy, 38.0, -0.03, 0x7890c0, 0xb0c8f0, 0xc8d4f0, -1.0);
    a.crown(gx - 1.0, gy - 43.0, 5.0);
    a.line((gx - 5.0, gy - 24.0), (gx - 13.0, gy - 22.0), 2.0, 0xb0c8f0);
    a.line((20.0, 0.0), (20.0, 30.0), 1.0, 0x8a7040);
    for (x, y) in [(20.0f32, 34.0f32), (88.0, 20.0), (156.0, 30.0)] {
        a.line((x, 0.0), (x, y - 4.0), 1.0, 0x8a7040);
        a.lamp(x, y, 34.0);
    }
    a
}

/// Afterwards: apples, and everyone setting them up again.
fn apples() -> Art {
    let mut a = Art::new(0x1c2448, 0xd89868);
    a.stars(40, 34.0, 421);
    a.hills(60.0, 14.0, 60.0, 422, 0x5a5c78, 0x3c4a54);
    a.hills(76.0, 6.0, 44.0, 423, 0x4a7048, 0x24402c);
    a.tree(30.0, 84.0, 82.0, 0x5a6a30, 0x8a9a40, 0xd0c868, 424);
    a.tree(150.0, 82.0, 76.0, 0x5a6a30, 0x8a9a40, 0xd0c868, 425);
    for k in 0..44 {
        let s = if k % 2 == 0 { 30.0 } else { 150.0 };
        let (x, y) = (
            s + (hash(k, 1, 426) - 0.5) * 62.0,
            16.0 + hash(k, 2, 426) * 30.0,
        );
        a.oval(x, y, 1.8, 1.8, 0xd83c30);
        a.dot(x - 1.0, y - 1.0, 0xffa080);
    }
    // a string of lamps from one to the other
    for k in 0..=30 {
        let t = k as f32 / 30.0;
        let (x, y) = (34.0 + t * 112.0, 28.0 + (t * PI).sin() * 14.0);
        a.dot(x, y, 0x8a7040);
        if k % 5 == 0 && k > 0 && k < 30 {
            a.glow(x, y + 3.0, 20.0, 0xffc070, 0.8);
            a.rect(x - 1.0, y + 1.0, 3.0, 4.0, 0xfff0b0);
        }
    }
    a.poly(
        &[(52.0, 84.0), (124.0, 84.0), (136.0, 97.0), (40.0, 97.0)],
        0xc8ccb8,
    );
    for r in 0..4 {
        for c in 0..8 {
            if (r + c) % 2 == 0 {
                let (y0, y1) = (84.0 + r as f32 * 3.25, 87.25 + r as f32 * 3.25);
                let at = |c: f32, y: f32| (88.0 + (c - 4.0) * (9.0 + (y - 84.0) * 0.23), y);
                let c = c as f32;
                a.poly(
                    &[at(c, y0), at(c + 1.0, y0), at(c + 1.0, y1), at(c, y1)],
                    0x5a8470,
                );
            }
        }
    }
    for k in 0..8 {
        for (y, c) in [(86.5f32, 0x2a6454), (95.5, 0xf4ead0)] {
            let x = 88.0 + (k as f32 - 3.5) * (9.0 + (y - 84.0) * 0.23);
            a.poly(
                &[
                    (x - 2.0, y),
                    (x - 0.8, y - 5.0),
                    (x + 0.8, y - 5.0),
                    (x + 2.0, y),
                ],
                c,
            );
            a.oval(x, y - 6.0, 1.6, 1.6, c);
        }
    }
    let folk: [(f32, f32, f32, f32, u32, u32, u32); 7] = [
        (22.0, 98.0, 32.0, 1.0, 0x44587c, 0x98a8c4, 0xd8d4e4),
        (40.0, 92.0, 30.0, 1.0, 0x8c9cc0, 0xd0dcf0, 0xe8e4f0),
        (72.0, 82.0, 18.0, 1.0, 0x5a9468, 0x9cc8a4, 0xe8c468),
        (100.0, 82.0, 26.0, -1.0, 0x3a5a4c, 0x6a9480, 0x5a4030),
        (136.0, 91.0, 30.0, -1.0, 0x6a4a34, 0xa87a50, 0x5a3c28),
        (154.0, 97.0, 32.0, -1.0, 0x6a5a80, 0xa898c0, 0xc8a860),
        (168.0, 101.0, 31.0, -1.0, 0x3c6a5c, 0x7ab09c, 0xd8d4e4),
    ];
    for (x, y, h, s, g, l, hair) in folk {
        a.one(x, y, h, 0.0, g, l, hair, s);
        a.line(
            (x + s * h * 0.12, y - h * 0.66),
            (x + s * h * 0.32, y - h * 0.6),
            2.0,
            l,
        );
        a.oval(x + s * h * 0.36, y - h * 0.62, 2.0, 2.0, 0xd83c30);
    }
    // and one that signed
    a.oval(112.0, 101.0, 8.0, 3.4, 0xf0f0ec);
    a.line((106.0, 100.0), (103.0, 92.0), 2.2, 0xf0f0ec);
    a.dot(100.0, 92.0, 0xe08030);
    a.dot(101.0, 92.0, 0xe08030);
    a
}

impl Art {
    /// A cart-horse in its collar, hauling toward `dir`, feet at (x, y).
    fn horse(&mut self, x: f32, y: f32, s: f32, dir: f32, coat: u32, dark: u32) {
        let at = |u: f32, v: f32| (x + u * s * dir, y - v * s);
        // (leaning into it: the hind legs driven back, the fore folded under)
        for (u0, u1, u2, c) in [
            (-0.4f32, -0.66f32, -0.78f32, dark),
            (0.3, 0.16, 0.0, dark),
            (-0.34, -0.5, -0.66, coat),
            (0.38, 0.46, 0.3, coat),
        ] {
            self.line(at(u0, 0.48), at(u1, 0.24), s * 0.13, c);
            self.line(at(u1, 0.24), at(u2, 0.03), s * 0.09, c);
            self.oval(at(u2, 0.03).0, at(u2, 0.03).1, s * 0.08, s * 0.05, 0xe8dcc8);
        }
        self.poly(
            &[
                at(-0.56, 0.5),
                at(-0.6, 0.72),
                at(-0.4, 0.86),
                at(-0.05, 0.76),
                at(0.32, 0.8),
                at(0.5, 0.6),
                at(0.4, 0.42),
                at(-0.1, 0.38),
            ],
            coat,
        );
        self.poly(
            &[
                at(-0.5, 0.78),
                at(-0.4, 0.85),
                at(-0.05, 0.76),
                at(0.3, 0.79),
                at(0.1, 0.7),
                at(-0.3, 0.74),
            ],
            mixed(coat, 0xffffff, 0.2),
        );
        // neck down, head out and low
        self.poly(
            &[
                at(0.22, 0.8),
                at(0.5, 0.94),
                at(0.76, 0.86),
                at(0.72, 0.7),
                at(0.46, 0.54),
            ],
            coat,
        );
        self.poly(
            &[
                at(0.66, 0.9),
                at(0.8, 0.88),
                at(1.02, 0.62),
                at(0.94, 0.52),
                at(0.7, 0.68),
            ],
            coat,
        );
        self.poly(&[at(0.68, 0.88), at(0.68, 1.02), at(0.78, 0.9)], dark);
        self.poly(
            &[
                at(0.16, 0.84),
                at(0.5, 1.0),
                at(0.7, 0.94),
                at(0.5, 0.86),
                at(0.24, 0.7),
            ],
            dark,
        );
        self.dot(at(0.82, 0.76).0, at(0.82, 0.76).1, 0x140c0a);
        self.line(at(-0.58, 0.72), at(-0.84, 0.46), s * 0.1, dark);
        // the collar, the trace
        self.line(at(0.32, 0.86), at(0.46, 0.46), s * 0.1, 0xa83c2c);
        self.line(at(0.4, 0.6), at(-0.9, 0.56), 1.0, 0x2a2018);
    }
    /// The two bowls, shut, `r` round, on nothing (a trestle goes under).
    fn shut_bowls(&mut self, x: f32, y: f32, r: f32) {
        self.oval(x, y, r, r, 0x7a3c20);
        self.oval(x - r * 0.05, y - r * 0.06, r * 0.93, r * 0.92, 0xb8683a);
        self.oval(x - r * 0.18, y - r * 0.24, r * 0.62, r * 0.55, 0xd88a50);
        self.oval(x - r * 0.32, y - r * 0.42, r * 0.24, r * 0.16, 0xffd8a8);
        self.rect(x - r * 0.09, y - r * 1.04, r * 0.18, r * 2.08, 0x8a7440);
        self.rect(x - r * 0.05, y - r * 1.04, r * 0.05, r * 2.08, 0xd8b868);
        for s in [-1.0f32, 1.0] {
            self.oval(x + s * r * 1.12, y, r * 0.17, r * 0.2, 0x3a3a42);
            self.oval(x + s * r * 1.12, y, r * 0.09, r * 0.11, 0x8a8478);
        }
    }
}
fn mixed(a: u32, b: u32, t: f32) -> u32 {
    let c = mix(rgb(a), rgb(b), t);
    (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32
}

/// By candle: the flame bows, where the air goes in.
fn bowls() -> Art {
    let mut a = Art::new(0x3a2c28, 0x201612);
    for k in 0..12 {
        a.rect(0.0, k as f32 * 8.0, 176.0, 1.0, 0x2c201c);
    }
    // a window on the river, tools on the wall, papers
    a.rect(12.0, 10.0, 34.0, 36.0, 0x5a3c28);
    a.rect(14.0, 12.0, 30.0, 32.0, 0x7ab0c8);
    a.rect(14.0, 34.0, 30.0, 10.0, 0x3a6a88);
    a.rect(28.0, 12.0, 2.0, 32.0, 0x5a3c28);
    a.poly(&[(18.0, 34.0), (26.0, 34.0), (22.0, 22.0)], 0xe8e0d0);
    for (k, x) in [116.0f32, 126.0, 136.0, 148.0, 160.0]
        .into_iter()
        .enumerate()
    {
        a.line((x, 10.0), (x, 28.0 + (k % 3) as f32 * 4.0), 2.0, 0x7a5434);
        a.oval(x, 30.0 + (k % 3) as f32 * 4.0, 4.0, 3.0, 0x9098a0);
    }
    a.rect(0.0, 90.0, 176.0, 14.0, 0x4a3424);
    a.poly(
        &[(56.0, 92.0), (68.0, 76.0), (74.0, 76.0), (66.0, 92.0)],
        0x6a4628,
    );
    a.poly(
        &[(116.0, 92.0), (104.0, 76.0), (98.0, 76.0), (106.0, 92.0)],
        0x6a4628,
    );
    a.rect(60.0, 74.0, 52.0, 4.0, 0x8a5c34);
    a.shut_bowls(86.0, 49.0, 26.0);
    // the tap, the pipe, the pump
    a.rect(83.0, 18.0, 6.0, 7.0, 0xd8b050);
    a.rect(79.0, 17.0, 14.0, 2.0, 0xe8c868);
    a.line((87.0, 18.0), (108.0, 12.0), 3.0, 0x6a4830);
    a.line((108.0, 12.0), (134.0, 40.0), 3.0, 0x6a4830);
    a.line((134.0, 40.0), (140.0, 62.0), 3.0, 0x6a4830);
    a.rect(132.0, 60.0, 16.0, 32.0, 0xb08444);
    a.rect(134.0, 60.0, 4.0, 32.0, 0xe0b868);
    a.rect(130.0, 58.0, 20.0, 3.0, 0xe0b868);
    a.rect(139.0, 44.0, 2.0, 15.0, 0x80868e);
    a.line((120.0, 50.0), (160.0, 40.0), 3.0, 0x9a7040);
    a.one(166.0, 98.0, 48.0, -0.1, 0x5a4a38, 0x8a7050, 0x5a3c28, -1.0);
    a.line((161.0, 66.0), (156.0, 42.0), 3.0, 0x8a7050);
    // Gereke, with the candle at the joint; and it bows
    a.one(40.0, 98.0, 56.0, 0.14, 0x24242c, 0x4c4c58, 0xc8c0b0, 1.0);
    a.poly(
        &[(43.0, 58.0), (54.0, 58.0), (52.0, 63.0), (44.0, 63.0)],
        0xf0ece0,
    );
    a.line((50.0, 66.0), (72.0, 34.0), 4.0, 0x4c4c58);
    a.oval(73.0, 32.0, 2.6, 2.4, 0xd8ac88);
    a.rect(73.0, 20.0, 3.0, 11.0, 0xf4ecd8);
    a.glow(76.0, 17.0, 44.0, 0xffb050, 1.1);
    a.poly(
        &[(73.0, 20.0), (77.0, 20.0), (82.0, 15.0), (77.0, 14.0)],
        0xfff0a0,
    );
    // and somebody of about seven, who has seen it
    a.one(18.0, 99.0, 27.0, 0.0, 0x9c3424, 0xd85038, 0xe8c468, 1.0);
    a.line((21.0, 82.0), (29.0, 74.0), 2.0, 0xd8ac88);
    a
}

/// Four on this side and four on that.
fn horses() -> Art {
    let mut a = Art::new(0x5a98c8, 0xe8d8b0);
    for k in 0..12 {
        a.oval(
            hash(k, 1, 501) * 176.0,
            8.0 + hash(k, 2, 501) * 24.0,
            15.0,
            3.6,
            0xf0ece4,
        );
    }
    // the cathedral over the roofs
    a.rect(24.0, 34.0, 46.0, 30.0, 0xb0a48c);
    a.poly(
        &[(20.0, 36.0), (30.0, 22.0), (70.0, 22.0), (72.0, 36.0)],
        0x4c5a6c,
    );
    for x in [70.0f32, 90.0] {
        a.rect(x, 18.0, 15.0, 46.0, 0xc4b89c);
        a.rect(x + 10.0, 18.0, 5.0, 46.0, 0x9a8e78);
        a.poly(
            &[(x - 1.0, 18.0), (x + 7.5, -4.0), (x + 16.0, 18.0)],
            0xb0a48c,
        );
        for r in 0..4 {
            a.rect(x + 3.0, 22.0 + r as f32 * 10.0, 2.0, 6.0, 0x34404c);
            a.rect(x + 7.0, 22.0 + r as f32 * 10.0, 2.0, 6.0, 0x34404c);
        }
    }
    for (x, w, c) in [
        (0.0f32, 30.0f32, 0x9a4630),
        (108.0, 34.0, 0xa85034),
        (140.0, 40.0, 0x8c3e2c),
    ] {
        a.rect(x, 48.0, w, 20.0, 0xe0d0b0);
        a.poly(
            &[
                (x - 3.0, 50.0),
                (x + 6.0, 36.0),
                (x + w - 6.0, 36.0),
                (x + w + 3.0, 50.0),
            ],
            c,
        );
        for k in 0..(w / 9.0) as i32 {
            a.rect(x + 4.0 + k as f32 * 9.0, 53.0, 3.0, 5.0, 0x3a3028);
            a.line(
                (x + k as f32 * 9.0, 50.0),
                (x + 9.0 + k as f32 * 9.0, 66.0),
                1.0,
                0x6a4a30,
            );
        }
        // (some of them up on the ridge)
        for k in 0..3 {
            let px = x + 8.0 + k as f32 * 8.0;
            a.one(
                px,
                37.0,
                8.0,
                0.0,
                CROWD[(k as usize + x as usize) % 7],
                0xd8c8a8,
                0x3a2a20,
                1.0,
            );
        }
    }
    a.rect(0.0, 66.0, 176.0, 38.0, 0x9a8c78);
    for k in 0..130 {
        let (x, y) = (hash(k, 3, 502) * 176.0, 72.0 + hash(k, 4, 502) * 32.0);
        a.rect(x, y, 4.0, 1.0, [0x847662, 0xb0a28c][k as usize % 2]);
    }
    for k in 0..30 {
        let x = 3.0 + k as f32 * 6.0;
        let y = 72.0 + (k % 3) as f32 * 1.5;
        let c = CROWD[k as usize * 3 % 7];
        a.one(
            x,
            y,
            14.0,
            0.0,
            c,
            mixed(c, 0xffffff, 0.3),
            [0x3a2a20, 0x8a6a40, 0xc8c0b0][k as usize % 3],
            if x < 88.0 { 1.0 } else { -1.0 },
        );
    }
    // the bowls, and the chains as straight as rulers
    a.line((4.0, 83.0), (172.0, 83.0), 1.0, 0x2a2420);
    a.line((4.0, 84.0), (172.0, 84.0), 1.0, 0x5a544c);
    let coats = [
        (0x7a4a2c, 0x3a2418),
        (0xb88a5c, 0xe8d8b8),
        (0x4a3428, 0x1c1410),
        (0x8a8480, 0x4c4844),
    ];
    for (k, x) in [13.0f32, 32.0, 50.0, 67.0].into_iter().enumerate() {
        let (c, d) = coats[k];
        a.horse(x, 99.0 - (k % 2) as f32 * 2.0, 21.0, -1.0, c, d);
        let (c, d) = coats[(k + 2) % 4];
        a.horse(176.0 - x, 97.0 + (k % 2) as f32 * 2.0, 21.0, 1.0, c, d);
    }
    a.shut_bowls(88.0, 84.0, 7.0);
    for k in 0..16 {
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        a.dot(
            88.0 + s * (18.0 + hash(k, 5, 503) * 66.0),
            98.0 + hash(k, 6, 503) * 5.0,
            0xffd860,
        );
    }
    a.one(84.0, 104.0, 15.0, 0.0, 0x24242c, 0x5c5c68, 0xc8c0b0, 1.0);
    a
}

/// One finger; and it breathes in.
fn tap() -> Art {
    let mut a = Art::new(0x6aa4cc, 0xf0dcb4);
    for k in 0..26 {
        let (x, c) = (k as f32 * 7.0, CROWD[k as usize * 2 % 7]);
        a.one(
            x,
            74.0 + (k % 2) as f32 * 3.0,
            34.0 + (k % 3) as f32 * 2.0,
            0.0,
            mixed(c, 0xc8c0b0, 0.35),
            mixed(c, 0xf0e8d8, 0.55),
            [0x5a4a3c, 0xa08860, 0xc8c0b0][k as usize % 3],
            if x < 88.0 { 1.0 } else { -1.0 },
        );
    }
    a.rect(0.0, 76.0, 176.0, 28.0, 0x9a8c78);
    for k in 0..70 {
        let (x, y) = (hash(k, 1, 511) * 176.0, 78.0 + hash(k, 2, 511) * 25.0);
        a.rect(x, y, 5.0, 1.0, [0x847662, 0xb0a28c][k as usize % 2]);
    }
    a.poly(
        &[(72.0, 100.0), (84.0, 84.0), (90.0, 84.0), (82.0, 100.0)],
        0x6a4628,
    );
    a.poly(
        &[(138.0, 100.0), (126.0, 84.0), (120.0, 84.0), (128.0, 100.0)],
        0x6a4628,
    );
    a.rect(76.0, 82.0, 58.0, 4.0, 0x8a5c34);
    // everything near is being breathed in: hats, a leaf, somebody's paper
    for k in 0..34 {
        let t = hash(k, 3, 512) * TAU;
        let r = 14.0 + hash(k, 4, 512) * 52.0;
        let (x, y) = (105.0 + t.cos() * r, 24.0 + t.sin() * r * 0.7);
        let (dx, dy) = (t.cos() * 7.0, t.sin() * 5.0);
        if y < 74.0 {
            a.line((x, y), (x + dx, y + dy), 1.0, 0xf4f4f0);
        }
    }
    a.shut_bowls(105.0, 56.0, 27.0);
    // (and there is light in the join)
    a.rect(103.0, 28.0, 4.0, 56.0, 0xfff4c0);
    a.glow(105.0, 54.0, 40.0, 0xffe0a0, 0.5);
    a.rect(102.0, 22.0, 6.0, 8.0, 0xd8b050);
    a.rect(96.0, 20.0, 18.0, 3.0, 0xf0d070);
    // Anna, on her box
    a.rect(52.0, 80.0, 26.0, 20.0, 0x8a6440);
    a.rect(56.0, 62.0, 20.0, 18.0, 0x9c7448);
    a.rect(52.0, 80.0, 26.0, 2.0, 0xb08858);
    a.rect(56.0, 62.0, 20.0, 2.0, 0xc09868);
    a.line((52.0, 82.0), (78.0, 99.0), 1.0, 0x6a4a2c);
    a.line((76.0, 64.0), (56.0, 79.0), 1.0, 0x6a4a2c);
    a.one(66.0, 62.0, 34.0, 0.08, 0xa83424, 0xe05c40, 0xe8c468, 1.0);
    a.line((64.0, 32.0), (59.0, 42.0), 2.6, 0xe8c468);
    a.line((72.0, 39.0), (94.0, 24.0), 3.0, 0xe05c40);
    a.line((93.0, 25.0), (98.0, 21.0), 2.0, 0xe0b490);
    // Gereke, sitting down
    a.one(156.0, 101.0, 44.0, 0.0, 0x24242c, 0x5c5c68, 0xc8c0b0, -1.0);
    a.line((150.0, 72.0), (152.0, 60.0), 3.0, 0x5c5c68);
    a
}

// ------------------------------------------------------ a room of mirrors

/// Which row the light comes in by, and what stands in the room.
fn room_of(s: &str) -> Option<(usize, Vec<Vec<char>>)> {
    let (from, grid) = s.split_once(':')?;
    let rows: Vec<Vec<char>> = grid.split('/').map(|r| r.chars().collect()).collect();
    let w = rows[0].len();
    let good = |c: &char| matches!(c, '.' | '#' | '*' | 'a'..='h' | 'A'..='H');
    let from = from.parse().ok().filter(|f| *f < rows.len())?;
    let whole = (2..=11).contains(&w) && rows.len() <= 7;
    (whole && rows.iter().all(|r| r.len() == w && r.iter().all(good))).then_some((from, rows))
}

fn mirrors(from: usize, rows: &[Vec<char>]) -> Art {
    const S: f32 = 14.0;
    let (w, h) = (rows[0].len(), rows.len());
    let mut a = Art::new(0, 0);
    a.rock(601, 0x3c3a54, 0x12101c, 88.0, 52.0, 110.0);
    let (x0, y0) = (
        ((W as f32 - w as f32 * S) / 2.0).floor(),
        ((H as f32 - h as f32 * S) / 2.0).floor(),
    );
    a.rect(
        x0 - 3.0,
        y0 - 3.0,
        w as f32 * S + 6.0,
        h as f32 * S + 6.0,
        0x0c0a14,
    );
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x0 + x as f32 * S, y0 + y as f32 * S);
            a.rect(
                px,
                py,
                S,
                S,
                if (x + y) % 2 == 0 { 0x2c3048 } else { 0x262a40 },
            );
            a.rect(px, py, S, 1.0, 0x363a56);
            a.rect(px, py, 1.0, S, 0x363a56);
            if rows[y][x] == '#' {
                a.rect(px, py, S, S, 0x5a5468);
                a.rect(px, py, S, 2.0, 0x8a8498);
                for k in 0..3 {
                    a.rect(px + 1.0, py + 5.0 + k as f32 * 4.0, S - 2.0, 1.0, 0x443e52);
                    a.rect(
                        px + 4.0 + (k % 2) as f32 * 5.0,
                        py + 2.0 + k as f32 * 4.0,
                        1.0,
                        3.0,
                        0x443e52,
                    );
                }
            }
        }
    }
    let mid = |x: i32, y: i32| (x0 + x as f32 * S + S / 2.0, y0 + y as f32 * S + S / 2.0);
    // ---- the light, from glass to glass
    let mut way = vec![(mid(-1, from as i32).0 - 40.0, mid(-1, from as i32).1)];
    let (mut x, mut y, mut dx, mut dy) = (-1i32, from as i32, 1i32, 0i32);
    let mut home = false;
    for _ in 0..200 {
        (x, y) = (x + dx, y + dy);
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
            let m = mid(x - dx, y - dy);
            way.push((m.0 + dx as f32 * S / 2.0, m.1 + dy as f32 * S / 2.0));
            break;
        }
        match rows[y as usize][x as usize] {
            '#' => {
                let m = mid(x - dx, y - dy);
                way.push((m.0 + dx as f32 * S / 2.0, m.1 + dy as f32 * S / 2.0));
                break;
            }
            '*' => {
                way.push(mid(x, y));
                home = true;
                break;
            }
            '.' => {}
            c => {
                way.push(mid(x, y));
                (dx, dy) = if c.is_lowercase() {
                    (-dy, -dx)
                } else {
                    (dy, dx)
                };
            }
        }
    }
    for (width, c) in [(5.0f32, 0x46587c), (3.0, 0x8aa8d8), (1.0, 0xf4faff)] {
        for p in way.windows(2) {
            a.line(p[0], p[1], width, c);
        }
    }
    if let Some(&(ex, ey)) = way.last() {
        a.glow(
            ex,
            ey,
            if home { 34.0 } else { 12.0 },
            if home { 0xffe0a0 } else { 0xa8c8ff },
            0.9,
        );
    }
    // ---- the mirrors in their stands, each with its letter, and the lock
    let mut names = vec![];
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = mid(x as i32, y as i32);
            match rows[y][x] {
                '*' => {
                    a.oval(cx, cy, 6.0, 6.0, 0x6a4a1c);
                    a.oval(cx, cy, 5.0, 5.0, if home { 0xfff0b0 } else { 0x2a1c10 });
                    for k in 0..5 {
                        let t = k as f32 / 5.0 * TAU - PI / 2.0;
                        a.line(
                            (cx, cy),
                            (cx + t.cos() * 4.5, cy + t.sin() * 4.5),
                            2.0,
                            0xf0c040,
                        );
                    }
                }
                '.' | '#' => {}
                c => {
                    let s = if c.is_lowercase() { 1.0 } else { -1.0 };
                    let (p, q) = ((cx - 5.0, cy + 5.0 * s), (cx + 5.0, cy - 5.0 * s));
                    a.line((p.0, p.1 + 1.0), (q.0, q.1 + 1.0), 4.0, 0x6a4a20);
                    a.line(p, q, 3.0, 0xc89840);
                    a.line(p, q, 1.0, 0xe8f8ff);
                    names.push((c, cx, cy, s));
                }
            }
        }
    }
    for (c, cx, cy, s) in names {
        // (in the corner that the glass leaves free)
        let n = c.to_ascii_lowercase() as usize - 'a' as usize;
        let (tx, ty) = (cx - 6.0, if s > 0.0 { cy - 6.0 } else { cy + 1.0 });
        for r in 0..5 {
            let bits = SIGNS[n] >> ((4 - r) * 3) & 7;
            for k in 0..3 {
                if bits >> (2 - k) & 1 == 1 {
                    a.dot(tx + k as f32 + 1.0, ty + r as f32 + 1.0, 0x0c0a14);
                    a.dot(tx + k as f32, ty + r as f32, 0xffe080);
                }
            }
        }
    }
    // the moon, that it comes from
    let my = mid(0, from as i32).1;
    a.oval(8.0, my, 7.0, 7.0, 0xc8d4ec);
    a.oval(7.0, my - 1.0, 5.6, 5.6, 0xf4f4e8);
    a
}

/// Shelves and shelves of what people threw away.
fn cellar() -> Art {
    let mut a = Art::new(0x1c1626, 0x0e0a14);
    a.poly(
        &[
            (66.0, 88.0),
            (66.0, 34.0),
            (88.0, 22.0),
            (110.0, 34.0),
            (110.0, 88.0),
        ],
        0x2c2438,
    );
    const DAY: [u32; 7] = [
        0xffd870, 0xf09a50, 0x8ab8f0, 0xb890e0, 0xf0a8a0, 0x90e0c0, 0xf4f0d8,
    ];
    // the two walls of it, going away
    for side in [-1.0f32, 1.0] {
        for r in 0..6 {
            let far = |t: f32, up: f32| {
                let x = 88.0 + side * (88.0 - 66.0 * t);
                let (top, low) = (2.0 + 30.0 * t, 102.0 - 14.0 * t);
                (x, low + (top - low) * up)
            };
            let up = r as f32 / 6.0;
            a.line(far(0.0, up), far(1.0, up), 2.0, 0x5a4030);
            for k in 0..17 {
                let t = 1.0 - (k as f32 / 17.0).powf(0.6);
                let t = 1.0 - t;
                let t = 1.0 - (1.0 - t) * 0.98;
                let (x, y) = far(1.0 - t, up);
                let s = 0.35 + t * 0.9;
                let c = DAY[(k * 5 + r * 3 + (side > 0.0) as usize) % 7];
                if (x - 88.0).abs() < 23.0 {
                    continue;
                }
                a.rect(
                    x - 2.0 * s,
                    y - 9.0 * s,
                    4.0 * s,
                    8.0 * s,
                    mixed(c, 0x201828, 0.25),
                );
                a.rect(
                    x - 1.0 * s,
                    y - 7.0 * s,
                    1.6 * s,
                    4.0 * s,
                    mixed(c, 0xffffff, 0.5),
                );
                a.rect(x - 0.8 * s, y - 12.0 * s, 1.6 * s, 3.0 * s, 0x9a7448);
                if (k + r) % 4 == 0 {
                    a.glow(x, y - 5.0 * s, 13.0 * s, c, 0.5);
                }
            }
        }
    }
    a.poly(
        &[(20.0, 104.0), (66.0, 88.0), (110.0, 88.0), (156.0, 104.0)],
        0x3a2e40,
    );
    a.glow(88.0, 44.0, 40.0, 0xa8c0ff, 0.8);
    a.rect(82.0, 40.0, 12.0, 48.0, 0x8aa0d0);
    // Quando, his hat in his hands
    a.one(74.0, 98.0, 44.0, 0.0, 0x3a2c4c, 0x6a5488, 0x8c8c94, 1.0);
    a.oval(82.0, 76.0, 5.0, 2.0, 0x1a1420);
    a.rect(79.0, 70.0, 7.0, 6.0, 0x1a1420);
    // the last one in: fifty years
    a.oval(118.0, 95.0, 10.0, 8.0, 0xb87030);
    a.oval(116.0, 93.0, 7.0, 5.5, 0xffc060);
    a.rect(115.0, 80.0, 6.0, 9.0, 0xc88848);
    a.rect(115.0, 77.0, 6.0, 4.0, 0x9a7448);
    a.glow(118.0, 93.0, 34.0, 0xffa850, 1.0);
    a.rect(121.0, 96.0, 14.0, 7.0, 0xf0e4c8);
    a.rect(123.0, 98.0, 9.0, 1.0, 0x5a4a50);
    a.rect(123.0, 100.0, 7.0, 1.0, 0x5a4a50);
    a
}

/// One sits on the edge of the quay. One takes off one's shoes.
fn spare() -> Art {
    let mut a = Art::new(0x5a6cac, 0xffc890);
    for k in 0..13 {
        let (x, y) = (hash(k, 1, 621) * 176.0, 8.0 + hash(k, 2, 621) * 30.0);
        a.oval(x, y, 18.0, 2.6, [0xf0a890, 0xe8c0b8][k as usize % 2]);
    }
    a.glow(120.0, 56.0, 78.0, 0xffb060, 0.7);
    a.oval(120.0, 56.0, 12.0, 12.0, 0xfff0b8);
    a.rect(0.0, 56.0, 176.0, 48.0, 0x3a6488);
    for k in 0..130 {
        let (x, y) = (hash(k, 3, 622) * 176.0, 57.0 + hash(k, 4, 622) * 46.0);
        let near = 1.0 - ((x - 120.0).abs() / (10.0 + (y - 56.0) * 0.8)).min(1.0);
        let c = if near > 0.2 {
            0xffe0a0
        } else {
            [0x5a88a8, 0x2c5074, 0x80a0b4][k as usize % 3]
        };
        a.rect(x, y, 3.0 + hash(k, 5, 622) * 8.0, 1.0, c);
    }
    for (x, s) in [(148.0f32, 1.0f32), (26.0, 0.7)] {
        a.poly(
            &[
                (x - 9.0 * s, 58.0),
                (x + 9.0 * s, 58.0),
                (x + 6.0 * s, 62.0),
                (x - 6.0 * s, 62.0),
            ],
            0x3a2a34,
        );
        a.poly(
            &[(x, 57.0), (x, 57.0 - 20.0 * s), (x + 9.0 * s, 57.0)],
            0xd89a78,
        );
    }
    // the quay, a lamp, the cart with every clock going
    a.poly(
        &[
            (0.0, 78.0),
            (96.0, 78.0),
            (102.0, 84.0),
            (102.0, 104.0),
            (0.0, 104.0),
        ],
        0x6a5c60,
    );
    a.rect(0.0, 78.0, 98.0, 3.0, 0xc8a898);
    for k in 0..7 {
        a.rect(
            4.0 + k as f32 * 14.0,
            88.0 + (k % 2) as f32 * 7.0,
            12.0,
            1.0,
            0x524648,
        );
    }
    a.rect(8.0, 58.0, 30.0, 14.0, 0x5a3a6c);
    a.rect(6.0, 56.0, 34.0, 3.0, 0x9a7448);
    a.oval(14.0, 75.0, 5.0, 5.0, 0x3a2418);
    a.oval(32.0, 75.0, 5.0, 5.0, 0x3a2418);
    for k in 0..6 {
        a.rect(
            5.0 + k as f32 * 6.0,
            30.0,
            6.0,
            5.0,
            [0x5a3a6c, 0xe8dcc0][k % 2],
        );
    }
    a.rect(7.0, 34.0, 2.0, 24.0, 0x4a3020);
    a.rect(37.0, 34.0, 2.0, 24.0, 0x4a3020);
    for (k, (x, y, r)) in [
        (14.0f32, 50.0f32, 5.0f32),
        (25.0, 51.0, 4.0),
        (33.0, 49.0, 3.4),
        (18.0, 40.0, 3.0),
        (29.0, 41.0, 3.4),
    ]
    .into_iter()
    .enumerate()
    {
        a.oval(x, y, r, r, 0xc89840);
        a.oval(x, y, r - 1.2, r - 1.2, 0xf8f0dc);
        let t = k as f32 * 1.9;
        a.line(
            (x, y),
            (x + t.cos() * r * 0.6, y + t.sin() * r * 0.6),
            1.0,
            0x2a1c18,
        );
    }
    // two, sitting, their feet over; a loaf; two pairs of shoes
    let mut sit = |x: f32, gown: u32, lit: u32, hair: u32| {
        a.one(x, 80.0, 28.0, 0.0, gown, lit, hair, 1.0);
        a.poly(
            &[
                (x - 5.0, 80.0),
                (x - 2.0, 72.0),
                (x + 12.0, 74.0),
                (x + 13.0, 80.0),
            ],
            lit,
        );
        a.line((x + 11.0, 78.0), (x + 12.0, 92.0), 2.6, 0xd8ac88);
        a.line((x + 7.0, 79.0), (x + 7.0, 91.0), 2.6, 0xc89a78);
    };
    sit(90.0, 0x3a2c4c, 0x7a6498, 0x8c8c94);
    sit(66.0, 0x6a4a34, 0xb08058, 0x5a3c28);
    a.oval(97.0, 65.0, 4.0, 1.6, 0x1a1420);
    a.rect(94.0, 60.0, 6.0, 5.0, 0x1a1420);
    a.oval(80.0, 78.0, 4.0, 2.4, 0xc88a48);
    a.oval(80.0, 77.0, 3.0, 1.2, 0xe8b870);
    for x in [48.0f32, 53.0] {
        a.rect(x, 75.0, 4.0, 3.0, 0x2a1c18);
    }
    for k in 0..4 {
        let (x, y) = (60.0 + k as f32 * 17.0, 18.0 + (k % 2) as f32 * 7.0);
        a.line((x - 4.0, y - 2.0), (x, y), 1.0, 0x3a3040);
        a.line((x, y), (x + 4.0, y - 2.0), 1.0, 0x3a3040);
    }
    a
}

// ------------------------------------------------------ the shadow-player

/// A lady on the cloth: her hair (0 up with pins, 1 down, 2 in a kerchief),
/// how she is (0 standing, 1 sitting on the step, 2 bending) and what is in
/// her hand (0 nothing: it is held up, 1 a fan, 2 a kitten, 3 a sock).
fn lady_of(s: &str) -> Option<[Option<u8>; 3]> {
    let b = s.as_bytes();
    if b.len() != 3 {
        return None;
    }
    let mut l = [None; 3];
    for (k, most) in [3u8, 3, 4].into_iter().enumerate() {
        l[k] = match b[k] {
            b'-' => None,
            c if (b'0'..b'0' + most).contains(&c) => Some(c - b'0'),
            _ => return None,
        };
    }
    Some(l)
}

const INK: u32 = 0x2a1420;
const ROSE: u32 = 0x8c2838;
const JADE: u32 = 0x2c6458;

/// The lit cloth in its frame, a gate and a step upon it.
fn cloth() -> Art {
    let mut a = Art::new(0x24141c, 0x140a10);
    a.rect(14.0, 8.0, 148.0, 84.0, 0xe8b058);
    a.glow(88.0, 46.0, 92.0, 0xffe0a0, 0.6);
    a.glow(92.0, 40.0, 40.0, 0xfff4d0, 0.4);
    for k in 0..46 {
        let (x, y) = (14.0 + hash(k, 1, 701) * 148.0, 8.0 + hash(k, 2, 701) * 78.0);
        a.rect(x, y, 5.0, 1.0, 0xf4d08c);
    }
    // the gate: two posts, a beam, a tiled roof with its ends turned up
    for x in [100.0f32, 142.0] {
        a.rect(x, 34.0, 5.0, 50.0, INK);
        a.rect(x + 2.0, 38.0, 1.0, 42.0, ROSE);
    }
    a.rect(94.0, 34.0, 59.0, 4.0, INK);
    a.rect(98.0, 41.0, 51.0, 2.0, INK);
    a.poly(
        &[
            (88.0, 28.0),
            (96.0, 29.0),
            (106.0, 20.0),
            (141.0, 20.0),
            (151.0, 29.0),
            (159.0, 28.0),
            (153.0, 34.0),
            (94.0, 34.0),
        ],
        INK,
    );
    for k in 0..9 {
        a.rect(103.0 + k as f32 * 5.0, 24.0, 1.0, 8.0, JADE);
    }
    for x in [111.0f32, 126.0] {
        for y in 0..4 {
            a.rect(x, 48.0 + y as f32 * 8.0, 9.0, 1.0, 0x9a6438);
        }
    }
    // the step, and the street
    a.rect(56.0, 78.0, 98.0, 7.0, INK);
    a.rect(58.0, 80.0, 94.0, 1.0, 0x9a6438);
    a.rect(14.0, 85.0, 148.0, 7.0, INK);
    // a branch with some blossom
    a.line((14.0, 24.0), (34.0, 18.0), 2.6, INK);
    a.line((30.0, 19.0), (46.0, 25.0), 1.6, INK);
    a.line((24.0, 21.0), (32.0, 11.0), 1.4, INK);
    for (x, y) in [
        (46.0f32, 25.0f32),
        (39.0, 21.0),
        (32.0, 11.0),
        (28.0, 17.0),
        (20.0, 24.0),
        (36.0, 26.0),
    ] {
        a.oval(x, y, 2.6, 2.4, 0xb84050);
        a.dot(x, y, 0xffe0a0);
    }
    // the frame
    for (x, y, w, h) in [
        (8.0, 2.0, 160.0, 6.0),
        (8.0, 92.0, 160.0, 8.0),
        (8.0, 2.0, 6.0, 98.0),
        (162.0, 2.0, 6.0, 98.0),
    ] {
        a.rect(x, y, w, h, 0x8c2420);
    }
    a.rect(8.0, 2.0, 160.0, 1.0, 0xc84a38);
    a.rect(13.0, 91.0, 150.0, 1.0, 0xe0b050);
    a.rect(13.0, 7.0, 150.0, 1.0, 0xe0b050);
    for k in 0..11 {
        a.rect(18.0 + k as f32 * 13.5, 95.0, 6.0, 2.0, 0xd8a040);
    }
    a
}

impl Art {
    /// The lady, her feet or her seat at `x`; `laugh` throws her head back.
    fn lady(&mut self, [hair, how, hand]: [Option<u8>; 3], x: f32, laugh: f32) {
        if hair.is_none() {
            return;
        }
        // (nothing but her head, till it is known how she is)
        let (hx, hy, sx, sy) = match how {
            Some(1) => (x - 1.0, 41.0, x, 51.0),
            Some(2) => (x - 19.0, 46.0, x - 12.0, 52.0),
            _ => (x, 27.0, x, 37.0),
        };
        match how {
            Some(0) => {
                self.poly(
                    &[
                        (x - 4.0, 35.0),
                        (x + 4.0, 35.0),
                        (x + 6.0, 52.0),
                        (x + 10.0, 79.0),
                        (x - 10.0, 79.0),
                        (x - 6.0, 52.0),
                    ],
                    INK,
                );
                self.rect(x - 5.0, 51.0, 11.0, 3.0, ROSE);
                self.line((x, 55.0), (x - 1.0, 77.0), 1.0, ROSE);
                self.line((x + 4.0, 56.0), (x + 6.0, 77.0), 1.0, JADE);
                self.line((x - 4.0, 56.0), (x - 7.0, 77.0), 1.0, JADE);
            }
            Some(1) => {
                self.poly(
                    &[
                        (x - 4.0, 49.0),
                        (x + 4.0, 49.0),
                        (x + 8.0, 78.0),
                        (x - 6.0, 78.0),
                        (x - 5.0, 62.0),
                    ],
                    INK,
                );
                self.poly(
                    &[
                        (x - 4.0, 63.0),
                        (x - 19.0, 66.0),
                        (x - 22.0, 70.0),
                        (x - 22.0, 86.0),
                        (x - 13.0, 86.0),
                        (x - 12.0, 78.0),
                        (x + 4.0, 78.0),
                    ],
                    INK,
                );
                self.line((x - 4.0, 66.0), (x - 18.0, 69.0), 1.0, JADE);
                self.line((x - 19.0, 70.0), (x - 19.0, 83.0), 1.0, ROSE);
                self.rect(x - 4.0, 62.0, 9.0, 3.0, ROSE);
            }
            Some(_) => {
                self.poly(
                    &[
                        (x - 13.0, 49.0),
                        (x - 8.0, 47.0),
                        (x + 6.0, 54.0),
                        (x + 10.0, 79.0),
                        (x - 8.0, 79.0),
                        (x - 5.0, 62.0),
                    ],
                    INK,
                );
                self.line((x + 2.0, 58.0), (x + 5.0, 77.0), 1.0, JADE);
                self.line((x - 4.0, 60.0), (x + 4.0, 56.0), 2.0, ROSE);
            }
            None => {}
        }
        // ---- her head, looking to the left, down the street
        let (hx, hy) = (hx + laugh * 2.0, hy);
        self.oval(hx, hy, 5.2, 6.0, INK);
        self.poly(
            &[
                (hx - 4.0, hy - 2.0),
                (hx - 7.0, hy + 1.0 - laugh * 2.0),
                (hx - 4.0, hy + 3.0),
            ],
            INK,
        );
        self.line((hx, hy + 4.0), (sx, sy), 3.0, INK);
        match hair {
            Some(0) => {
                self.oval(hx + 1.0, hy - 6.0, 4.6, 4.0, INK);
                self.oval(hx + 3.0, hy - 10.0, 3.0, 2.8, INK);
                for (dx, dy) in [(9.0f32, -15.0f32), (12.0, -9.0), (10.0, -4.0)] {
                    self.line((hx + 2.0, hy - 7.0), (hx + dx, hy + dy), 1.0, 0x9a5a10);
                    self.dot(hx + dx, hy + dy, 0xb8302c);
                }
            }
            Some(1) => {
                self.oval(hx + 2.0, hy - 2.0, 5.0, 5.6, INK);
                self.poly(
                    &[
                        (hx + 1.0, hy - 6.0),
                        (hx + 7.0, hy - 2.0),
                        (hx + 9.0, hy + 14.0),
                        (hx + 12.0, hy + 30.0),
                        (hx + 6.0, hy + 28.0),
                        (hx + 3.0, hy + 10.0),
                    ],
                    INK,
                );
                self.line((hx + 6.0, hy + 4.0), (hx + 8.0, hy + 24.0), 1.0, 0x6a3a4c);
            }
            _ => {
                self.oval(hx + 1.0, hy - 2.0, 6.0, 5.6, JADE);
                self.poly(
                    &[
                        (hx + 5.0, hy - 1.0),
                        (hx + 12.0, hy + 2.0),
                        (hx + 6.0, hy + 4.0),
                    ],
                    JADE,
                );
            }
        }
        self.rect(hx - 4.0, hy - 1.0 - laugh, 2.0, 1.0, 0xffe0a0);
        // ---- her arm, and what is in her hand
        let Some(what) = hand else {
            return;
        };
        let lap = how == Some(1);
        let (ex, ey, wx, wy) = match (what, lap) {
            (0, _) => (sx - 9.0, sy + 3.0, sx - 11.0, sy - 12.0),
            (_, true) => (sx - 6.0, sy + 11.0, sx - 14.0, sy + 6.0),
            _ => (sx - 7.0, sy + 11.0, sx - 14.0, sy + 6.0),
        };
        self.line((sx, sy + 1.0), (ex, ey), 4.0, INK);
        self.line((ex, ey), (wx, wy), 3.0, INK);
        self.poly(
            &[
                (ex - 1.0, ey),
                (ex + 4.0, ey + 1.0),
                (ex + 3.0, ey + 9.0),
                (ex - 3.0, ey + 7.0),
            ],
            ROSE,
        );
        match what {
            0 => {
                for k in 0..4 {
                    self.line((wx, wy), (wx - 3.0 + k as f32 * 1.8, wy - 6.0), 1.0, INK);
                }
                self.oval(wx, wy, 2.4, 2.4, INK);
            }
            1 => {
                self.line((wx, wy), (wx - 3.0, wy - 5.0), 1.0, INK);
                self.oval(wx - 5.0, wy - 10.0, 6.0, 6.0, INK);
                self.oval(wx - 5.0, wy - 10.0, 4.6, 4.6, 0xb84050);
                self.line((wx - 8.0, wy - 7.0), (wx - 2.0, wy - 13.0), 1.0, 0xffd890);
            }
            2 => {
                self.oval(wx - 3.0, wy - 2.0, 5.6, 3.4, 0x5c5460);
                self.oval(wx - 8.0, wy - 5.0, 3.0, 2.8, 0x5c5460);
                self.line((wx - 10.0, wy - 7.0), (wx - 10.0, wy - 9.0), 1.6, 0x5c5460);
                self.line((wx - 7.0, wy - 7.0), (wx - 6.0, wy - 9.0), 1.6, 0x5c5460);
                self.line((wx + 2.0, wy - 2.0), (wx + 1.0, wy + 6.0), 1.6, 0x5c5460);
                self.dot(wx - 9.0, wy - 5.0, 0xffe0a0);
            }
            _ => {
                // (held up by the top, its toe hanging)
                self.poly(
                    &[
                        (wx - 3.0, wy - 4.0),
                        (wx + 2.0, wy - 4.0),
                        (wx + 2.0, wy + 6.0),
                        (wx - 3.0, wy + 10.0),
                        (wx - 9.0, wy + 10.0),
                        (wx - 9.0, wy + 6.0),
                        (wx - 3.0, wy + 4.0),
                    ],
                    0x5c5460,
                );
                self.rect(wx - 3.0, wy - 4.0, 5.0, 2.0, 0x8c8490);
                self.rect(wx - 8.0, wy + 7.0, 2.0, 2.0, 0xffe0a0);
            }
        }
    }
}

/// She laughs; her hand is flat upon the cloth, and so is his.
fn hand() -> Art {
    let mut a = cloth();
    a.lady([Some(1), Some(1), Some(3)], 82.0, 1.0);
    a.glow(64.0, 48.0, 26.0, 0xfff4d0, 0.8);
    // his back, dark, and close to; his hand upon the cloth
    let c = 0x181c28;
    a.poly(
        &[
            (4.0, 104.0),
            (8.0, 76.0),
            (18.0, 66.0),
            (36.0, 66.0),
            (46.0, 78.0),
            (48.0, 104.0),
        ],
        c,
    );
    a.line((42.0, 76.0), (52.0, 58.0), 7.0, c);
    a.line((52.0, 60.0), (55.0, 47.0), 5.0, 0x8a6048);
    for k in 0..4 {
        let t = -0.5 + k as f32 * 0.3;
        a.line(
            (55.0, 45.0),
            (55.0 + t * 10.0, 36.0 - (k % 3) as f32),
            1.8,
            0x9a7050,
        );
    }
    a.oval(55.0, 45.0, 4.0, 4.0, 0x9a7050);
    a.oval(27.0, 55.0, 9.0, 11.0, 0x8c8c94);
    a.oval(27.0, 45.0, 4.0, 3.4, 0x9c9ca4);
    a.rect(22.0, 63.0, 10.0, 5.0, 0x7a5640);
    a.line((34.0, 48.0), (36.0, 60.0), 1.0, 0xffd890);
    a.line((38.0, 68.0), (46.0, 80.0), 1.0, 0xd89850);
    // hers, on the other side
    a.line((68.0, 62.0), (62.0, 46.0), 3.0, INK);
    for k in 0..4 {
        a.line((62.0, 44.0), (58.0 + k as f32 * 2.4, 36.0), 1.2, INK);
    }
    a.oval(62.0, 44.0, 2.8, 2.8, INK);
    a
}

/// In a hollow step, in a box, in order.
fn socks() -> Art {
    let mut a = Art::new(0x7a7c84, 0x54545c);
    for k in 0..4 {
        let y = k as f32 * 27.0;
        a.rect(0.0, y, 176.0, 1.0, 0x3c3c44);
        a.rect(0.0, y + 1.0, 176.0, 1.0, 0x9a9ca4);
        for j in 0..5 {
            a.rect(
                18.0 + j as f32 * 40.0 + (k % 2) as f32 * 20.0,
                y,
                1.0,
                27.0,
                0x3c3c44,
            );
        }
    }
    a.glow(150.0, 6.0, 90.0, 0xffd8a0, 0.7);
    // the box, its lid beside it
    a.rect(16.0, 16.0, 146.0, 80.0, 0x241814);
    a.rect(14.0, 12.0, 146.0, 80.0, 0x8c2c24);
    a.rect(14.0, 12.0, 146.0, 2.0, 0xc85038);
    a.rect(18.0, 16.0, 138.0, 72.0, 0x3a1c18);
    a.rect(19.0, 17.0, 136.0, 70.0, 0xd8c498);
    for k in 0..11usize {
        let (cx, cy) = if k < 6 {
            (25.0 + k as f32 * 22.0, 20.0)
        } else {
            (36.0 + (k - 6) as f32 * 22.0, 54.0)
        };
        let c = [0x787c88, 0x6c707c, 0x848890, 0x747480][k % 4];
        a.poly(
            &[
                (cx, cy),
                (cx + 9.0, cy),
                (cx + 9.0, cy + 15.0),
                (cx + 16.0, cy + 19.0),
                (cx + 16.0, cy + 25.0),
                (cx + 3.0, cy + 25.0),
                (cx, cy + 20.0),
            ],
            0x4a4440,
        );
        a.poly(
            &[
                (cx, cy),
                (cx + 8.0, cy),
                (cx + 8.0, cy + 15.0),
                (cx + 15.0, cy + 19.0),
                (cx + 15.0, cy + 24.0),
                (cx + 3.0, cy + 24.0),
                (cx, cy + 19.0),
            ],
            c,
        );
        for j in 0..3 {
            a.rect(cx, cy + j as f32 * 2.0, 8.0, 1.0, 0xa0a4ac);
        }
        // the darn, in whatever wool there was; one has been done twice
        let w = [0xc84838, 0x3c7a98, 0xd8a040, 0x4a8c5c, 0x9a5a9c][k % 5];
        for y in 0..5 {
            for x in 0..5 {
                if (x + y) % 2 == 0 {
                    a.dot(cx + 10.0 + x as f32, cy + 19.0 + y as f32, w);
                }
            }
        }
        if k == 7 {
            for y in 0..5 {
                a.rect(cx + 1.0, cy + 15.0 + y as f32 * 2.0, 5.0, 1.0, 0xc84838);
            }
        }
        a.rect(cx + 1.0, cy + 26.0, 11.0, 5.0, 0xf8f0dc);
        a.rect(
            cx + 3.0,
            cy + 28.0,
            3.0 + (k % 3) as f32 * 2.0,
            1.0,
            0x5a3a34,
        );
    }
    // a big hand, come to the edge of it
    a.line((176.0, 78.0), (160.0, 72.0), 12.0, 0x24343c);
    a.line((160.0, 72.0), (150.0, 68.0), 8.0, 0xc89a78);
    for k in 0..4 {
        a.line(
            (151.0, 66.0 + k as f32 * 2.4),
            (142.0, 63.0 + k as f32 * 3.4),
            2.4,
            [0xd8ac88, 0xb88860][k % 2],
        );
    }
    a
}

/// The Eleventh Sock: he turns round, always the wrong way.
fn eleventh() -> Art {
    let mut a = cloth();
    a.lady([Some(1), Some(1), None], 96.0, 1.0);
    // (the sock is behind her back)
    a.line((97.0, 53.0), (110.0, 60.0), 3.0, INK);
    a.poly(
        &[
            (108.0, 58.0),
            (113.0, 58.0),
            (113.0, 67.0),
            (119.0, 70.0),
            (119.0, 74.0),
            (110.0, 74.0),
            (108.0, 70.0),
        ],
        0x5c5460,
    );
    a.rect(116.0, 71.0, 2.0, 2.0, 0xffe0a0);
    // a soldier with a big nose, looking into his boot
    let x = 44.0;
    a.poly(
        &[
            (x - 8.0, 50.0),
            (x + 8.0, 50.0),
            (x + 10.0, 70.0),
            (x - 10.0, 70.0),
        ],
        INK,
    );
    for k in 0..3 {
        a.rect(x - 7.0, 54.0 + k as f32 * 5.0, 14.0, 1.0, JADE);
    }
    a.line((x - 5.0, 69.0), (x - 7.0, 85.0), 5.0, INK);
    a.line((x + 5.0, 69.0), (x + 12.0, 76.0), 5.0, INK);
    a.line((x + 12.0, 76.0), (x + 8.0, 84.0), 3.0, INK);
    a.oval(x - 2.0, 42.0, 7.0, 7.4, INK);
    a.oval(x - 11.0, 43.0, 4.6, 3.2, ROSE);
    a.rect(x - 7.0, 39.0, 2.0, 2.0, 0xffe0a0);
    a.poly(
        &[
            (x - 11.0, 37.0),
            (x + 7.0, 37.0),
            (x + 2.0, 29.0),
            (x - 6.0, 29.0),
        ],
        ROSE,
    );
    a.line((x - 2.0, 29.0), (x + 4.0, 20.0), 1.6, INK);
    a.oval(x + 5.0, 19.0, 3.0, 2.0, 0xb84050);
    a.line((x - 6.0, 54.0), (x - 18.0, 50.0), 4.0, INK);
    a.poly(
        &[
            (x - 22.0, 42.0),
            (x - 14.0, 42.0),
            (x - 14.0, 54.0),
            (x - 27.0, 56.0),
            (x - 27.0, 51.0),
            (x - 21.0, 50.0),
        ],
        INK,
    );
    // the children on the bench, from behind, pointing
    for k in 0..8 {
        let (x, h) = (12.0 + k as f32 * 22.0, 8.0 + hash(k, 1, 731) * 8.0);
        let c = [0x3a2430, 0x24303c, 0x40302a][k as usize % 3];
        a.poly(
            &[
                (x - 8.0, 104.0),
                (x - 6.0, 104.0 - h),
                (x + 6.0, 104.0 - h),
                (x + 8.0, 104.0),
            ],
            c,
        );
        a.oval(x, 100.0 - h, 5.4, 5.6, 0x1c1218);
        a.oval(x - 5.0, 95.0 - h, 2.4, 2.4, 0x1c1218);
        a.oval(x + 5.0, 95.0 - h, 2.4, 2.4, 0x1c1218);
        a.line((x - 3.0, 94.6 - h), (x + 3.0, 94.6 - h), 1.0, 0x8a5a30);
        if k % 3 != 1 {
            a.line((x + 5.0, 103.0 - h), (x + 9.0, 90.0 - h), 2.4, c);
            a.oval(x + 9.0, 89.0 - h, 1.8, 1.8, 0xb88860);
        }
    }
    a
}

// ------------------------------------------------------ the dancers' signs

/// Three hands on dark silk, each in a frame of flowers: `signs` by letter,
/// or `-` for a place with nobody's hand in it yet.
fn hands(signs: &[u8]) -> Art {
    let mut a = Art::new(0x5c1c34, 0x34102a);
    for k in 0..90 {
        let (x, y) = (hash(k, 1, 811) * 176.0, hash(k, 2, 811) * 104.0);
        a.dot(x, y, 0x7c3048);
    }
    for (n, &sign) in signs.iter().enumerate() {
        let x0 = 5.0 + n as f32 * 57.0;
        a.rect(x0, 6.0, 52.0, 92.0, 0xd8a040);
        a.rect(x0 + 1.0, 7.0, 50.0, 90.0, 0x7a4c18);
        a.rect(x0 + 2.0, 8.0, 48.0, 88.0, 0xd8a040);
        a.rect(x0 + 4.0, 10.0, 44.0, 84.0, 0x143c54);
        a.glow(x0 + 26.0, 46.0, 30.0, 0x3c84a0, 0.8);
        for (x, y) in [(9.0f32, 15.0f32), (43.0, 15.0), (9.0, 89.0), (43.0, 89.0)] {
            for k in 0..5 {
                let t = k as f32 / 5.0 * TAU;
                a.oval(
                    x0 + x + t.cos() * 2.6,
                    y + t.sin() * 2.6,
                    1.7,
                    1.7,
                    0xf0a030,
                );
            }
            a.oval(x0 + x, y, 1.4, 1.4, 0xc83828);
        }
        if sign == b'-' {
            continue;
        }
        a.sign(sign, x0 + 26.0);
    }
    a
}

impl Art {
    /// One hand, its wrist at the foot of the frame: the thumb, then the
    /// four fingers, each through its joints, from the middle of the palm.
    fn sign(&mut self, sign: u8, cx: f32) {
        const EDGE: u32 = 0x4c2818;
        const SKIN: u32 = 0xb87850;
        const LIT: u32 = 0xd89a6c;
        const DYE: u32 = 0xc82c2c;
        type F = [(f32, f32); 3];
        // (across, and up, from the palm)
        let (turn, f): (f32, [F; 5]) = match sign {
            // the lotus: every finger opened and laid back, one after another
            b'a' => (
                0.0,
                [
                    [(-8.0, 2.0), (-15.0, 6.0), (-20.0, 13.0)],
                    [(-6.0, 9.0), (-11.0, 19.0), (-15.0, 28.0)],
                    [(-2.0, 11.0), (-3.0, 23.0), (-3.0, 33.0)],
                    [(3.0, 10.0), (7.0, 20.0), (11.0, 28.0)],
                    [(7.0, 6.0), (15.0, 11.0), (20.0, 15.0)],
                ],
            ),
            // the deer: the thumb and the least finger up; the rest, a nose
            b'b' => (
                0.0,
                [
                    [(-8.0, 3.0), (-13.0, 14.0), (-13.0, 27.0)],
                    [(-5.0, 9.0), (-6.0, 13.0), (-5.0, 5.0)],
                    [(-1.0, 10.0), (-1.0, 14.0), (0.0, 5.0)],
                    [(3.0, 9.0), (4.0, 13.0), (5.0, 5.0)],
                    [(7.0, 7.0), (12.0, 18.0), (13.0, 30.0)],
                ],
            ),
            // half a moon: flat, the thumb right out
            b'c' => (
                0.0,
                [
                    [(-8.0, 2.0), (-15.0, 5.0), (-21.0, 5.0)],
                    [(-5.0, 9.0), (-5.5, 20.0), (-5.0, 30.0)],
                    [(-1.5, 10.0), (-1.5, 22.0), (-1.0, 33.0)],
                    [(2.0, 10.0), (2.5, 21.0), (3.0, 31.0)],
                    [(5.5, 8.0), (6.5, 17.0), (7.0, 25.0)],
                ],
            ),
            // the bee: the first finger curled, the next one to the thumb
            b'd' => (
                0.0,
                [
                    [(-7.0, 4.0), (-9.0, 11.0), (-5.0, 17.0)],
                    [(-6.0, 10.0), (-12.0, 16.0), (-8.0, 9.0)],
                    [(-1.0, 11.0), (-1.0, 20.0), (-5.0, 18.0)],
                    [(3.0, 10.0), (6.0, 21.0), (8.0, 31.0)],
                    [(7.0, 7.0), (12.0, 16.0), (16.0, 24.0)],
                ],
            ),
            // the flag: flat, the thumb folded in; a door, or a wall
            b'e' => (
                0.0,
                [
                    [(-7.0, 2.0), (-6.0, 8.0), (0.0, 7.0)],
                    [(-5.0, 9.0), (-5.5, 20.0), (-5.5, 30.0)],
                    [(-1.5, 10.0), (-1.7, 22.0), (-1.7, 33.0)],
                    [(2.0, 10.0), (2.2, 21.0), (2.2, 31.0)],
                    [(5.5, 8.0), (6.0, 17.0), (6.0, 25.0)],
                ],
            ),
            // the river: the hand laid over, the fingers going
            _ => (
                -1.15,
                [
                    [(-7.0, 2.0), (-10.0, 9.0), (-9.0, 16.0)],
                    [(-6.0, 9.0), (-10.0, 19.0), (-6.0, 29.0)],
                    [(-2.0, 10.0), (-5.0, 21.0), (0.0, 32.0)],
                    [(2.0, 10.0), (0.0, 20.0), (6.0, 30.0)],
                    [(6.0, 7.0), (6.0, 16.0), (12.0, 23.0)],
                ],
            ),
        };
        let (cx, cy) = (cx + turn * 2.0, 62.0 + turn * 6.0);
        let at = |(x, y): (f32, f32)| {
            (
                cx + x * turn.cos() - y * turn.sin(),
                cy - y * turn.cos() - x * turn.sin(),
            )
        };
        let wrist = (at((0.0, -6.0)), (at((0.0, -14.0)).0, 90.0));
        for (grow, skin) in [(1.4f32, true), (0.0, false)] {
            let c = |c: u32| if skin { EDGE } else { c };
            self.line(wrist.0, wrist.1, 13.0 + grow * 2.0, c(SKIN));
            let palm = [
                (-8.0, -6.0),
                (-9.0, 3.0),
                (-6.0, 11.0),
                (4.0, 12.0),
                (9.0, 7.0),
                (8.0, -5.0),
            ];
            for k in 0..6 {
                self.line(
                    at(palm[k]),
                    at(palm[(k + 1) % 6]),
                    3.0 + grow * 2.0,
                    c(SKIN),
                );
            }
            self.poly(&palm.map(at), c(SKIN));
            for (n, j) in f.iter().enumerate() {
                let w = if n == 0 { 5.4 } else { 4.8 };
                let v = j.map(at);
                self.line(v[0], v[1], w + grow * 2.0, c(LIT));
                self.line(v[1], v[2], w - 0.8 + grow * 2.0, c(LIT));
                if !skin {
                    let t = (v[2].0 * 0.75 + v[1].0 * 0.25, v[2].1 * 0.75 + v[1].1 * 0.25);
                    self.line(t, v[2], w - 0.8, DYE);
                    self.line(v[0], v[1], 1.0, SKIN);
                }
            }
        }
        let m = at((0.0, 1.0));
        if !matches!(sign, b'b' | b'd') {
            self.oval(m.0, m.1, 4.4, 4.4, DYE);
            self.oval(m.0, m.1, 2.0, 2.0, 0xe87850);
        }
        for k in 0..3 {
            let y = 78.0 + k as f32 * 4.0;
            self.rect(
                wrist.1 .0 - 8.0,
                y,
                16.0,
                2.0,
                [0xf8d060, 0xc83828, 0xf8d060][k],
            );
        }
    }
}

/// The Manager, on his hatbox, in the limelight.
fn manager() -> Art {
    let mut a = Art::new(0x1c0c18, 0x2c1018);
    for k in 0..22 {
        let x = k as f32 * 8.0;
        a.rect(x, 0.0, 8.0, 78.0, [0x7c1428, 0x9c2034][k % 2]);
        a.rect(x + 6.0, 0.0, 2.0, 78.0, 0x5c0c1c);
    }
    for k in 0..8 {
        a.oval(k as f32 * 25.0, 0.0, 15.0, 13.0, 0x6c1020);
        a.oval(k as f32 * 25.0, 11.0, 13.0, 1.6, 0xe0b048);
    }
    a.glow(88.0, 46.0, 62.0, 0xffe0a0, 0.9);
    a.poly(
        &[(0.0, 78.0), (176.0, 78.0), (176.0, 104.0), (0.0, 104.0)],
        0x8a5c34,
    );
    a.oval(88.0, 86.0, 58.0, 9.0, 0xe8c080);
    for k in 0..9 {
        a.line(
            (k as f32 * 22.0, 78.0),
            (k as f32 * 30.0 - 32.0, 104.0),
            1.0,
            0x5c3a20,
        );
    }
    // nine of them behind, looking round
    for k in 0..9 {
        let x = 9.0 + k as f32 * 19.7;
        if (3..6).contains(&k) {
            continue;
        }
        let c = [0xd02848, 0x1c8c98, 0xf0b820][k % 3];
        let skin = [0xb87a50, 0x80502e, 0xd8a078][(k / 2) % 3];
        a.one(
            x,
            84.0,
            38.0,
            0.0,
            c,
            c,
            0x241410,
            if k < 4 { 1.0 } else { -1.0 },
        );
        a.oval(x, 48.5, 4.0, 4.6, skin);
        a.oval(x, 46.0, 4.6, 3.6, 0x241410);
        a.dot(x - 2.0 + (k < 4) as i32 as f32, 49.0, 0x140808);
        a.dot(x + 1.0 + (k < 4) as i32 as f32, 49.0, 0x140808);
        for j in 0..5 {
            let t = (j as f32 - 2.0) * 0.4;
            if k % 3 == 0 {
                a.line(
                    (x, 44.0),
                    (x + t.sin() * 13.0, 44.0 - t.cos() * 13.0),
                    2.4,
                    if j % 2 == 0 { 0xf87888 } else { c },
                );
            }
        }
    }
    // the hatbox: round, striped, with a ribbon
    for k in 0..12 {
        a.rect(
            64.0 + k as f32 * 4.0,
            72.0,
            4.0,
            20.0,
            [0xf0e0c8, 0x58a0b0][k % 2],
        );
    }
    a.oval(88.0, 92.0, 24.0, 5.0, 0xd8c8b0);
    a.oval(88.0, 72.0, 25.0, 6.0, 0x3c7c8c);
    a.oval(88.0, 71.0, 24.0, 5.0, 0x78c0cc);
    a.rect(86.0, 72.0, 4.0, 24.0, 0xc83050);
    a.line((88.0, 76.0), (80.0, 72.0), 3.0, 0xe85070);
    a.line((88.0, 76.0), (96.0, 72.0), 3.0, 0xe85070);
    // himself, in the middle of a word
    a.line((82.0, 60.0), (70.0, 84.0), 5.0, 0x2858b8);
    a.line((84.0, 60.0), (74.0, 82.0), 3.0, 0xc02438);
    a.poly(
        &[
            (80.0, 40.0),
            (92.0, 34.0),
            (98.0, 46.0),
            (94.0, 62.0),
            (85.0, 67.0),
            (79.0, 58.0),
        ],
        0xc02438,
    );
    a.poly(
        &[
            (79.0, 44.0),
            (87.0, 42.0),
            (88.0, 56.0),
            (80.0, 68.0),
            (75.0, 60.0),
        ],
        0x901830,
    );
    a.line((78.0, 57.0), (86.0, 54.0), 2.4, 0xf0c048);
    a.line((77.0, 61.0), (84.0, 59.0), 2.4, 0x2858b8);
    a.oval(94.0, 33.0, 9.0, 8.6, 0xd83048);
    a.oval(98.0, 33.0, 5.0, 5.0, 0xf8f0e4);
    a.oval(98.0, 31.4, 1.6, 1.6, 0x140c10);
    a.poly(
        &[
            (101.0, 28.0),
            (109.0, 30.0),
            (111.0, 36.0),
            (107.0, 34.0),
            (101.0, 34.0),
        ],
        0xf4e8c0,
    );
    a.poly(
        &[(101.0, 37.0), (107.0, 41.0), (103.0, 43.0), (99.0, 40.0)],
        0x3a2c28,
    );
    for x in [86.0f32, 91.0] {
        a.line((x, 64.0), (x + 1.0, 70.0), 2.0, 0x5a4a44);
    }
    for (x, y, l) in [
        (118.0f32, 30.0f32, 10.0f32),
        (119.0, 37.0, 13.0),
        (116.0, 44.0, 9.0),
    ] {
        a.line((x, y), (x + l, y + (y - 37.0) * 0.5), 1.0, 0xffe8a0);
    }
    for k in 0..12 {
        a.oval(8.0 + k as f32 * 14.6, 101.0, 4.0, 2.6, 0xffe8a0);
    }
    a
}

/// A small dance, for a very small person; and one who beats the time.
fn doe() -> Art {
    let mut a = Art::new(0x101c44, 0x4c5a90);
    for k in 0..60 {
        a.dot(hash(k, 1, 841) * 176.0, hash(k, 2, 841) * 60.0, 0xc8d4f8);
    }
    a.glow(112.0, 34.0, 52.0, 0xc8d4ff, 0.8);
    a.oval(112.0, 34.0, 23.0, 23.0, 0xf4f0dc);
    for (x, y, r) in [
        (104.0f32, 28.0f32, 4.0f32),
        (119.0, 40.0, 5.0),
        (116.0, 24.0, 2.4),
    ] {
        a.oval(x, y, r, r, 0xe0dcc8);
    }
    // the temple's tower, step over step
    for k in 0..8 {
        let w = 27.0 - k as f32 * 2.7;
        let y = 74.0 - k as f32 * 8.0;
        a.rect(
            30.0 - w,
            y,
            w * 2.0,
            8.0,
            if k % 2 == 0 { 0x3c3050 } else { 0x44385c },
        );
        a.rect(30.0 - w - 1.0, y, w * 2.0 + 2.0, 1.0, 0x8c80a8);
        for j in 0..(w / 4.0) as i32 {
            a.rect(32.0 - w + j as f32 * 8.0, y + 3.0, 3.0, 4.0, 0x241c38);
        }
    }
    a.oval(30.0, 10.0, 5.0, 4.0, 0x8c80a8);
    a.rect(22.0, 62.0, 16.0, 20.0, 0xf0a848);
    a.glow(30.0, 74.0, 24.0, 0xffb050, 0.8);
    // the river, and the stone
    a.rect(58.0, 70.0, 118.0, 12.0, 0x28447c);
    for k in 0..40 {
        let (x, y) = (
            58.0 + hash(k, 3, 842) * 118.0,
            71.0 + hash(k, 4, 842) * 10.0,
        );
        let c = if (x - 112.0).abs() < 22.0 {
            0xe8ecff
        } else {
            0x4868a4
        };
        a.rect(x, y, 3.0 + hash(k, 5, 842) * 6.0, 1.0, c);
    }
    a.poly(
        &[(0.0, 82.0), (176.0, 80.0), (176.0, 104.0), (0.0, 104.0)],
        0x8c8098,
    );
    a.poly(
        &[(52.0, 86.0), (168.0, 84.0), (176.0, 98.0), (44.0, 100.0)],
        0xb8acc0,
    );
    for k in 0..19 {
        a.oval(
            46.0 + k as f32 * 7.0,
            100.0 + (k % 2) as f32,
            3.0,
            2.4,
            [0xf09828, 0xf8c840][k % 2],
        );
    }
    // Kamala, on the sides of her feet, a deer over her head
    let (x, dark, lit) = (112.0f32, 0x10483c, 0x2c8c70);
    a.line((x + 3.0, 66.0), (x + 17.0, 76.0), 7.0, dark);
    a.line((x + 17.0, 76.0), (x + 9.0, 90.0), 5.0, dark);
    a.line((x - 3.0, 66.0), (x - 13.0, 77.0), 7.0, lit);
    a.line((x - 13.0, 77.0), (x - 7.0, 93.0), 5.0, lit);
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let e = (x - 11.0 + t * 25.0, 79.0 + (t * PI).sin() * 5.0);
        a.line((x, 63.0), e, 3.0, if k % 2 == 0 { lit } else { dark });
        a.oval(e.0, e.1, 2.0, 1.4, 0xf0c048);
    }
    a.poly(
        &[
            (x - 6.0, 48.0),
            (x + 6.0, 48.0),
            (x + 5.0, 64.0),
            (x - 5.0, 64.0),
        ],
        dark,
    );
    a.line((x - 5.0, 62.0), (x + 5.0, 50.0), 3.0, lit);
    a.rect(x - 6.0, 62.0, 12.0, 2.0, 0xf0c048);
    for (p, q, r) in [
        ((x + 5.0, 49.0), (x + 16.0, 42.0), (x + 10.0, 28.0)),
        ((x - 5.0, 49.0), (x - 16.0, 50.0), (x - 26.0, 45.0)),
    ] {
        a.line(p, q, 3.0, 0x8c5838);
        a.line(q, r, 2.6, 0x9c6844);
        a.oval(r.0, r.1, 1.8, 1.8, 0xc83028);
    }
    a.line((x + 10.0, 27.0), (x + 7.0, 22.0), 1.4, 0xc83028);
    a.line((x + 10.0, 27.0), (x + 13.0, 22.0), 1.4, 0xc83028);
    a.oval(x, 41.0, 5.0, 6.0, 0x9c6844);
    a.oval(x, 38.0, 5.6, 4.4, 0x140c0c);
    a.line((x - 5.0, 37.0), (x + 5.0, 37.0), 1.4, 0xf8f4e4);
    a.line((x - 4.0, 40.0), (x - 12.0, 60.0), 2.4, 0x140c0c);
    for k in 0..3 {
        a.rect(x - 9.5, 86.0 + k as f32 * 2.0, 5.0, 1.0, 0xf8d860);
        a.rect(x + 7.5, 83.0 + k as f32 * 2.0, 5.0, 1.0, 0xf8d860);
    }
    // the old lady, as straight as a post, beating the time
    let x = 66.0f32;
    a.poly(
        &[
            (x - 12.0, 96.0),
            (x - 8.0, 66.0),
            (x + 5.0, 66.0),
            (x + 9.0, 84.0),
            (x + 20.0, 88.0),
            (x + 21.0, 97.0),
        ],
        0x6c2030,
    );
    a.poly(
        &[
            (x + 3.0, 67.0),
            (x + 9.0, 84.0),
            (x + 20.0, 88.0),
            (x + 5.0, 90.0),
        ],
        0xb04458,
    );
    a.oval(x - 1.0, 58.0, 5.6, 6.6, 0x9c6844);
    a.oval(x - 3.0, 55.0, 5.8, 5.0, 0xd8d8e0);
    a.oval(x - 8.0, 57.0, 3.4, 3.4, 0xc8c8d4);
    a.line((x + 2.0, 70.0), (x + 9.0, 78.0), 3.4, 0xb04458);
    a.line((x + 9.0, 78.0), (x + 17.0, 83.0), 2.6, 0x9c6844);
    for k in 0..3 {
        let r = 5.0 + k as f32 * 3.0;
        a.line(
            (x + 20.0 + r * 0.6, 82.0 - r),
            (x + 22.0 + r, 84.0 - r * 0.6),
            1.0,
            0xf8e8b0,
        );
    }
    a
}

// ------------------------------------------ the stone dancer who stepped down

/// The stone, from its shadow to its light.
const SOAP: [u32; 5] = [0x3c2c20, 0x6c543c, 0x9c7c58, 0xc4a478, 0xe8d0a0];

/// A niche in a carved wall, by lamplight.
fn niche() -> Art {
    let mut a = Art::new(0x4c3826, 0x34241a);
    for j in 0..7 {
        for i in 0..23 {
            let x = i as f32 * 8.0 + (j % 2) as f32 * 4.0;
            let y = j as f32 * 16.0 + 2.0;
            a.oval(x, y + 1.0, 3.2, 5.4, 0x2c1e14);
            a.oval(x, y, 2.4, 4.4, [0x6c543c, 0x5c4630][(i + j) % 2]);
            a.dot(x - 1.0, y - 2.0, 0x9c7c58);
        }
    }
    a.oval(88.0, 50.0, 68.0, 56.0, 0x9c7c58);
    a.oval(88.0, 51.0, 65.0, 54.0, 0x3c2c20);
    a.oval(88.0, 53.0, 62.0, 53.0, 0x1c1210);
    a.rect(20.0, 52.0, 136.0, 52.0, 0x9c7c58);
    a.rect(23.0, 52.0, 130.0, 52.0, 0x3c2c20);
    a.rect(26.0, 52.0, 124.0, 52.0, 0x1c1210);
    for k in 0..21 {
        let t = PI + k as f32 / 20.0 * PI;
        let (x, y) = (88.0 + t.cos() * 66.0, 50.0 + t.sin() * 52.0);
        a.oval(x, y, 2.6, 2.6, 0xc4a478);
        a.dot(x - 1.0, y - 1.0, 0xe8d0a0);
    }
    a.glow(88.0, 60.0, 62.0, 0x8c5428, 0.5);
    a
}

/// Her face as it is cut: `f` the eyes, the mouth and what she holds, by
/// letter, or `-` where it is still rough.
fn face(f: &[u8]) -> Art {
    let mut a = niche();
    let [dark, low, mid, lit, high] = SOAP;
    // (looking round, she turns a little that way)
    let turn = if f[0] == b'c' { -4.0 } else { 0.0 };
    let (x, y) = (80.0f32, 44.0f32);
    // hair flying out behind her, a rope of flowers in it
    a.poly(
        &[
            (x + 6.0, y - 24.0),
            (x + 26.0, y - 8.0),
            (x + 34.0, y + 20.0),
            (x + 47.0, y + 38.0),
            (x + 30.0, y + 42.0),
            (x + 14.0, y + 16.0),
        ],
        low,
    );
    for k in 0..4 {
        let k = k as f32 * 4.0;
        a.line(
            (x + 14.0 + k, y - 12.0),
            (x + 27.0 + k, y + 38.0),
            1.0,
            dark,
        );
    }
    a.oval(x + 3.0, y - 4.0, 23.0, 25.0, dark);
    a.oval(x + 3.0, y - 5.0, 22.0, 24.0, low);
    // neck, shoulders, a short bodice
    a.poly(
        &[
            (x - 7.0, y + 14.0),
            (x + 9.0, y + 14.0),
            (x + 11.0, y + 34.0),
            (x - 9.0, y + 34.0),
        ],
        mid,
    );
    a.poly(
        &[
            (x + 3.0, y + 14.0),
            (x + 9.0, y + 14.0),
            (x + 11.0, y + 34.0),
            (x + 4.0, y + 34.0),
        ],
        low,
    );
    a.poly(
        &[
            (x - 9.0, y + 29.0),
            (x + 11.0, y + 29.0),
            (x + 34.0, y + 37.0),
            (x + 36.0, 104.0),
            (x - 32.0, 104.0),
            (x - 32.0, y + 38.0),
        ],
        lit,
    );
    a.poly(
        &[
            (x + 14.0, y + 31.0),
            (x + 34.0, y + 37.0),
            (x + 36.0, 104.0),
            (x + 22.0, 104.0),
        ],
        mid,
    );
    a.poly(
        &[
            (x - 31.0, y + 45.0),
            (x - 20.0, y + 37.0),
            (x - 8.0, y + 47.0),
            (x + 1.0, y + 50.0),
            (x + 11.0, y + 47.0),
            (x + 22.0, y + 37.0),
            (x + 35.0, y + 45.0),
            (x + 36.0, 104.0),
            (x - 32.0, 104.0),
        ],
        low,
    );
    for k in 0..15 {
        let u = k as f32 - 7.0;
        a.oval(
            x + 1.0 + u * 4.2,
            y + 53.0 - u.abs() * 0.7,
            1.8,
            1.8,
            [high, mid][k % 2],
        );
    }
    // necklaces
    for (r, d) in [(12.0f32, 6.0f32), (17.0, 13.0)] {
        for k in 0..13 {
            let u = k as f32 / 6.0 - 1.0;
            a.oval(x + 1.0 + u * r, y + 26.0 + d - u * u * d, 1.5, 1.6, high);
        }
    }
    a.oval(x + 1.0, y + 42.0, 3.0, 3.4, high);
    a.oval(x + 1.0, y + 42.0, 1.6, 2.0, low);
    // the face
    let fx = x + turn * 0.6;
    a.oval(fx + 1.0, y + 1.0, 17.0, 21.0, low);
    a.oval(fx, y, 16.4, 20.6, mid);
    a.oval(fx - 1.6, y - 0.6, 14.4, 19.4, lit);
    // hair parted over it, a jewel on the brow
    a.poly(
        &[
            (fx, y - 23.0),
            (fx - 14.0, y - 17.0),
            (fx - 18.0, y - 2.0),
            (fx - 13.0, y - 9.0),
            (fx, y - 16.0),
            (fx + 13.0, y - 9.0),
            (fx + 18.0, y - 2.0),
            (fx + 15.0, y - 17.0),
        ],
        low,
    );
    for k in 0..9 {
        let u = k as f32 / 4.0 - 1.0;
        a.oval(fx + u * 15.0, y - 18.0 + u * u * 11.0, 1.3, 1.3, high);
    }
    a.line((fx, y - 24.0), (fx, y - 14.0), 1.0, high);
    a.oval(fx, y - 12.0, 2.2, 2.6, high);
    for s in [-1.0f32, 1.0] {
        a.oval(fx + s * 17.4, y + 8.0, 3.8, 4.2, high);
        a.oval(fx + s * 17.4, y + 8.0, 2.0, 2.4, low);
        a.line(
            (fx + s * 17.4, y + 12.0),
            (fx + s * 17.4, y + 17.0),
            1.6,
            lit,
        );
    }
    let ex = fx + turn * 0.5;
    if f[0] == b'-' {
        // the stone as the chisel left it
        for j in 0..7 {
            for i in 0..8 {
                let u = fx - 12.0 + i as f32 * 3.4 + (j % 2) as f32;
                let v = y - 7.0 + j as f32 * 3.4;
                a.line((u, v), (u + 1.6, v + 2.0), 1.0, [mid, low][(i + j) % 2]);
            }
        }
    } else {
        for s in [-1.0f32, 1.0] {
            let u = ex + s * 7.0;
            // brows up, for one who is holding it in
            let up = if f[1] == b'b' || f[1] == b'c' {
                1.6
            } else {
                0.0
            };
            a.line((u - 4.6, y - 6.4 - up), (u, y - 8.4 - up), 1.4, dark);
            a.line((u, y - 8.4 - up), (u + 4.6, y - 6.4 - up), 1.4, dark);
            if f[0] == b'a' {
                a.oval(u, y - 1.6, 4.8, 2.8, mid);
                a.line((u - 4.8, y - 0.6), (u, y + 1.2), 1.4, dark);
                a.line((u, y + 1.2), (u + 4.8, y - 0.6), 1.4, dark);
            } else {
                a.oval(u, y - 1.4, 5.0, 3.0, dark);
                a.oval(u, y - 1.0, 4.4, 2.2, 0xf4e4c0);
                let p = if f[0] == b'c' { -2.4 } else { 0.0 };
                a.oval(u + p, y - 1.2, 1.9, 2.2, dark);
                a.dot(u + p - 0.6, y - 2.0, 0xf4e4c0);
                a.line((u + 4.0, y - 2.0), (u + 6.4, y - 3.6), 1.2, dark);
            }
        }
        a.line((ex + 1.0, y - 3.0), (ex + 1.6, y + 5.0), 1.0, mid);
        a.oval(ex, y + 6.0, 2.6, 1.4, mid);
        a.dot(ex - 1.6, y + 6.4, low);
        a.dot(ex + 1.6, y + 6.4, low);
        a.oval(ex - 3.0, y + 5.0, 1.3, 1.3, high);
    }
    match f[1] {
        b'-' => {
            if f[0] != b'-' {
                for i in 0..5 {
                    let u = fx - 7.0 + i as f32 * 3.4;
                    a.line((u, y + 10.0), (u + 1.6, y + 13.0), 1.0, [mid, low][i % 2]);
                }
            }
        }
        b'a' => {
            a.oval(ex, y + 11.4, 4.4, 1.6, mid);
            a.line((ex - 4.6, y + 11.2), (ex + 4.6, y + 11.2), 1.2, dark);
        }
        b'b' => {
            // the lips shut tight, and one corner that has got away
            a.oval(ex, y + 11.6, 4.0, 1.8, mid);
            a.line((ex - 7.4, y + 8.4), (ex - 4.0, y + 11.4), 1.4, dark);
            a.line((ex - 4.0, y + 11.4), (ex + 3.4, y + 11.6), 1.4, dark);
            a.line((ex + 3.4, y + 11.6), (ex + 5.6, y + 10.4), 1.4, dark);
            a.line((ex - 9.0, y + 6.4), (ex - 9.0, y + 9.4), 1.0, low);
            a.oval(ex - 9.6, y + 4.0, 2.6, 1.8, high);
            a.oval(ex + 8.0, y + 4.6, 2.2, 1.6, high);
        }
        _ => {
            a.poly(
                &[
                    (ex - 7.0, y + 8.6),
                    (ex + 7.0, y + 8.6),
                    (ex + 4.6, y + 14.4),
                    (ex - 4.6, y + 14.4),
                ],
                dark,
            );
            a.rect(ex - 5.4, y + 9.0, 11.0, 2.0, 0xf4e4c0);
            for s in [-1.0f32, 1.0] {
                a.oval(ex + s * 9.4, y + 5.0, 2.6, 2.0, high);
            }
        }
    }
    // the arm put out, and what is on the palm
    let (hx, hy) = (134.0f32, 66.0f32);
    a.line((x + 30.0, y + 42.0), (122.0, 96.0), 12.0, low);
    a.line((x + 29.0, y + 41.0), (121.0, 95.0), 9.0, mid);
    a.line((121.0, 95.0), (hx, hy + 8.0), 9.0, low);
    a.line((120.0, 94.0), (hx - 1.0, hy + 8.0), 7.0, lit);
    for k in 0..3 {
        let v = 88.0 - k as f32 * 3.6;
        let u = 123.6 + k as f32 * 2.0;
        a.line((u - 4.0, v - 2.0), (u + 4.0, v + 2.0), 1.6, high);
    }
    a.oval(hx, hy + 5.0, 7.0, 3.6, lit);
    for k in 0..4 {
        let u = k as f32 * 3.0;
        a.line(
            (hx - 1.0 + u, hy + 5.0),
            (hx + 5.0 + u, hy + 1.0 + u * 0.4),
            2.2,
            lit,
        );
    }
    match f[2] {
        b'a' => {
            a.line((hx, hy + 4.0), (hx + 1.0, hy - 8.0), 3.0, mid);
            a.oval(hx + 1.0, hy - 21.0, 13.0, 14.0, high);
            a.oval(hx + 1.0, hy - 21.0, 10.6, 11.6, 0x4c6470);
            a.line((hx - 5.0, hy - 16.0), (hx + 5.0, hy - 27.0), 2.0, 0xa8c8d0);
            a.line((hx - 1.0, hy - 13.0), (hx + 8.0, hy - 23.0), 1.0, 0xa8c8d0);
        }
        b'b' => {
            a.glow(hx, hy - 14.0, 46.0, 0xf0a040, 0.75);
            a.glow(hx, hy - 14.0, 16.0, 0xffe8a0, 0.6);
            a.oval(hx, hy + 0.6, 10.0, 4.0, mid);
            a.oval(hx, hy - 1.4, 10.0, 2.4, high);
            a.oval(hx, hy - 1.2, 8.0, 1.4, 0x5c3414);
            a.poly(
                &[
                    (hx - 4.0, hy - 5.0),
                    (hx + 0.6, hy - 21.0),
                    (hx + 4.0, hy - 5.0),
                ],
                0xf09030,
            );
            a.oval(hx, hy - 5.0, 4.0, 4.2, 0xf09030);
            a.oval(hx, hy - 5.0, 2.2, 5.0, 0xfff0b0);
        }
        b'c' => {
            for (u, v) in [
                (-11.0f32, -6.0f32),
                (11.0, -6.0),
                (-7.0, -12.0),
                (7.0, -12.0),
                (0.0, -15.0),
            ] {
                a.poly(
                    &[(hx - 4.0, hy), (hx + u, hy + v), (hx + 4.0, hy)],
                    if u == 0.0 { high } else { lit },
                );
                a.line((hx, hy), (hx + u, hy + v), 1.0, low);
            }
        }
        _ => {
            a.poly(
                &[
                    (hx - 9.0, hy + 2.0),
                    (hx - 10.0, hy - 11.0),
                    (hx - 2.0, hy - 15.0),
                    (hx + 9.0, hy - 11.0),
                    (hx + 10.0, hy + 1.0),
                ],
                mid,
            );
            for k in 0..12 {
                let (u, v) = (hash(k, 1, 903) * 15.0 - 8.0, hash(k, 2, 903) * 12.0 - 12.0);
                a.line(
                    (hx + u, hy + v),
                    (hx + u + 2.0, hy + v + 2.0),
                    1.0,
                    [low, lit][k as usize % 2],
                );
            }
        }
    }
    a
}

/// Down the steps to the river at dawn: one bare wet foot after another, and
/// every one of them a left.
fn left_foot() -> Art {
    let mut a = Art::new(0xd88c5c, 0x7c4c50);
    a.glow(120.0, 12.0, 60.0, 0xffd890, 0.7);
    a.rect(0.0, 14.0, 176.0, 18.0, 0x4c6470);
    for k in 0..34 {
        let (x, y) = (hash(k, 1, 911) * 176.0, 15.0 + hash(k, 2, 911) * 16.0);
        a.rect(x, y, 7.0, 1.0, [0xe8a868, 0x34505c][k as usize % 2]);
    }
    for j in 0..4 {
        let y = 32.0 + j as f32 * 18.0;
        a.rect(0.0, y, 176.0, 18.0, [0xa8785c, 0x9c6c54][j % 2]);
        a.rect(0.0, y, 176.0, 1.6, 0xd8a47c);
        a.rect(0.0, y + 14.0, 176.0, 4.0, 0x5c3c34);
        for k in 0..6 {
            let x = k as f32 * 34.0 + (j % 2) as f32 * 15.0;
            a.rect(x, y + 1.0, 1.0, 13.0, 0x7c5444);
        }
    }
    // a left foot, small where it is far off, heel towards us
    for (x, y, s) in [
        (112.0f32, 94.0f32, 1.1f32),
        (84.0, 77.0, 0.92),
        (62.0, 60.0, 0.76),
        (48.0, 43.0, 0.62),
        (38.0, 34.0, 0.48),
    ] {
        for (c, o) in [(0x4c3430u32, 0.0f32), (0x6c5c5c, -0.7)] {
            a.oval(x + 1.0 * s, y + 4.0 * s + o, 3.8 * s, 3.2 * s, c);
            a.oval(x - 1.4 * s, y + o, 2.6 * s, 4.4 * s, c);
            a.oval(x, y - 4.6 * s + o, 5.2 * s, 3.4 * s, c);
            // the great toe is on the right of it
            a.oval(x + 4.4 * s, y - 9.6 * s + o, 2.0 * s, 2.0 * s, c);
            for i in 0..4 {
                let i = i as f32;
                a.oval(
                    x + (1.6 - i * 2.4) * s,
                    y - (9.4 - i * 0.9) * s + o,
                    1.3 * s,
                    1.4 * s,
                    c,
                );
            }
        }
        a.dot(x - 1.0, y - 5.0 * s, 0xf0c8a0);
    }
    // the corner of the stone that she stood on
    a.poly(
        &[(132.0, 104.0), (138.0, 78.0), (176.0, 72.0), (176.0, 104.0)],
        0x9c7c58,
    );
    a.poly(
        &[(138.0, 78.0), (176.0, 72.0), (176.0, 77.0), (137.0, 83.0)],
        0xe8d0a0,
    );
    a.oval(160.0, 78.0, 4.0, 1.4, 0x2c1e14);
    for k in 0..4 {
        a.oval(
            146.0 + k as f32 * 9.0,
            94.0 - k as f32 * 1.4,
            3.0,
            3.4,
            0xc4a478,
        );
        a.oval(
            146.0 + k as f32 * 9.0,
            94.0 - k as f32 * 1.4,
            1.2,
            1.4,
            0x6c543c,
        );
    }
    a
}

/// A boat before dawn, low in the water: a boatman, an old man, and his aunt.
fn aunt() -> Art {
    let mut a = Art::new(0x141c3c, 0x3c3c5c);
    a.stars(40, 40.0, 921);
    a.moon(140.0, 18.0, 8.0, true, 0x141c3c);
    // the ghats, and the towers over them
    for (x, w, h) in [
        (6.0f32, 22.0f32, 26.0f32),
        (34.0, 14.0, 16.0),
        (54.0, 26.0, 34.0),
        (92.0, 16.0, 18.0),
    ] {
        a.poly(
            &[
                (x, 52.0),
                (x + w * 0.12, 52.0 - h * 0.6),
                (x + w * 0.5, 52.0 - h),
                (x + w * 0.88, 52.0 - h * 0.6),
                (x + w, 52.0),
            ],
            0x20203c,
        );
        a.rect(x + w * 0.5 - 1.0, 44.0, 2.0, 4.0, 0xe8a048);
    }
    a.rect(0.0, 50.0, 176.0, 6.0, 0x18182c);
    a.rect(0.0, 56.0, 176.0, 48.0, 0x1c2c4c);
    for k in 0..60 {
        let (x, y) = (hash(k, 1, 922) * 176.0, 57.0 + hash(k, 2, 922) * 46.0);
        a.rect(
            x,
            y,
            4.0 + (y - 56.0) * 0.16,
            1.0,
            [0x34486c, 0x142038][k as usize % 2],
        );
    }
    for k in 0..9 {
        let y = 58.0 + k as f32 * 4.6;
        a.rect(133.0 + hash(k, 3, 922) * 6.0, y, 10.0, 1.0, 0xe0e0c8);
    }
    a.glow(66.0, 60.0, 34.0, 0xc87830, 0.45);
    // the boatman, leaning on his oar
    a.line((126.0, 38.0), (150.0, 92.0), 1.8, 0x5c4028);
    a.poly(
        &[(116.0, 50.0), (126.0, 50.0), (129.0, 74.0), (114.0, 74.0)],
        0x8c8474,
    );
    a.oval(120.0, 45.0, 4.0, 4.6, 0x7c5038);
    a.oval(120.0, 42.0, 5.0, 3.0, 0xc8bca0);
    a.line((118.0, 53.0), (130.0, 48.0), 3.0, 0x7c5038);
    // his aunt, very upright, under everything
    a.poly(
        &[
            (84.0, 36.0),
            (91.0, 36.0),
            (96.0, 47.0),
            (106.0, 44.0),
            (107.0, 49.0),
            (99.0, 56.0),
            (102.0, 76.0),
            (74.0, 76.0),
            (78.0, 48.0),
        ],
        0x5c3c6c,
    );
    a.oval(87.6, 34.0, 6.6, 7.6, 0x5c3c6c);
    a.poly(
        &[(78.0, 48.0), (84.0, 40.0), (82.0, 76.0), (74.0, 76.0)],
        0x7c5890,
    );
    for (x, y) in [
        (88.0f32, 52.0f32),
        (84.0, 61.0),
        (93.0, 64.0),
        (88.0, 71.0),
        (98.0, 71.0),
        (87.0, 31.0),
    ] {
        a.oval(x, y, 1.4, 1.4, 0xe8a848);
    }
    // and the old man, who has her by the hand
    a.poly(
        &[(56.0, 50.0), (65.0, 51.0), (70.0, 76.0), (50.0, 76.0)],
        0xc8b890,
    );
    a.poly(
        &[(56.0, 50.0), (59.0, 50.0), (56.0, 76.0), (50.0, 76.0)],
        0x8c7450,
    );
    a.oval(62.0, 45.0, 4.4, 5.0, 0x9c6844);
    a.poly(
        &[(60.0, 47.0), (66.0, 47.0), (65.0, 55.0), (62.0, 56.0)],
        0xe8e0d0,
    );
    a.oval(60.0, 41.0, 5.0, 3.0, 0xe8e0d0);
    a.dot(65.0, 45.0, 0xf4f0e8);
    a.line((62.0, 55.0), (77.0, 62.0), 3.4, 0xc8b890);
    a.oval(78.0, 62.0, 2.0, 2.0, 0x9c6844);
    // a lamp at the bow; the boat; the river at the very edge of it
    a.poly(
        &[
            (26.0, 66.0),
            (34.0, 76.0),
            (138.0, 76.0),
            (152.0, 64.0),
            (140.0, 86.0),
            (42.0, 86.0),
        ],
        0x6c4024,
    );
    a.line((28.0, 68.0), (36.0, 77.0), 1.6, 0xc87c3c);
    a.line((36.0, 77.0), (138.0, 77.0), 1.6, 0xc87c3c);
    a.line((138.0, 77.0), (151.0, 66.0), 1.6, 0xc87c3c);
    a.line((32.0, 70.0), (32.0, 56.0), 1.4, 0x5c4028);
    a.glow(32.0, 58.0, 14.0, 0xffb048, 0.8);
    a.oval(32.0, 58.0, 2.4, 3.2, 0xffe8a0);
    a.rect(36.0, 80.0, 108.0, 8.0, 0x1c2c4c);
    a.rect(30.0, 79.6, 120.0, 1.0, 0x9cb4c8);
    a.rect(44.0, 84.0, 70.0, 1.0, 0x34486c);
    a
}

/// Sixty-one, and sitting down.
fn sitting() -> Art {
    let mut a = niche();
    let [dark, low, mid, lit, high] = SOAP;
    a.rect(26.0, 90.0, 124.0, 14.0, mid);
    a.rect(26.0, 90.0, 124.0, 1.6, high);
    for k in 0..12 {
        a.oval(32.0 + k as f32 * 10.4, 98.0, 3.6, 3.4, lit);
        a.oval(32.0 + k as f32 * 10.4, 98.0, 1.4, 1.4, low);
    }
    // the cushion, which is a real one
    a.poly(
        &[
            (42.0, 84.0),
            (52.0, 79.0),
            (126.0, 79.0),
            (136.0, 84.0),
            (130.0, 91.0),
            (48.0, 91.0),
        ],
        0xa83848,
    );
    a.line((46.0, 84.0), (132.0, 84.0), 1.2, 0xe07060);
    for x in [42.0f32, 136.0] {
        a.oval(x, 85.0, 3.0, 3.0, 0xe8b048);
    }
    // skirts; one foot tucked under, the other knee up
    a.poly(
        &[
            (70.0, 58.0),
            (96.0, 58.0),
            (116.0, 74.0),
            (120.0, 85.0),
            (54.0, 85.0),
            (58.0, 72.0),
        ],
        mid,
    );
    a.poly(
        &[
            (88.0, 66.0),
            (106.0, 50.0),
            (114.0, 54.0),
            (118.0, 84.0),
            (102.0, 84.0),
            (100.0, 70.0),
        ],
        lit,
    );
    a.poly(
        &[(110.0, 54.0), (114.0, 54.0), (118.0, 84.0), (112.0, 84.0)],
        mid,
    );
    for k in 0..6 {
        let x = 62.0 + k as f32 * 6.4;
        a.line((x + 10.0, 64.0), (x, 84.0), 1.0, low);
    }
    a.oval(116.0, 85.0, 7.0, 2.6, high);
    a.oval(64.0, 84.0, 8.0, 3.0, high);
    for k in 0..5 {
        a.oval(56.0 + k as f32 * 15.0, 86.4, 1.2, 1.2, high);
    }
    // body, leaning back; the scarf across
    a.poly(
        &[(68.0, 34.0), (92.0, 34.0), (97.0, 60.0), (70.0, 60.0)],
        lit,
    );
    a.poly(
        &[(86.0, 34.0), (92.0, 34.0), (97.0, 60.0), (88.0, 60.0)],
        mid,
    );
    a.line((70.0, 36.0), (96.0, 58.0), 7.0, low);
    a.line((70.0, 34.6), (97.0, 56.0), 1.2, high);
    // one hand to her side, one flat upon the knee
    a.line((69.0, 38.0), (54.0, 52.0), 7.0, mid);
    a.line((54.0, 52.0), (72.0, 58.0), 6.0, lit);
    a.line((92.0, 38.0), (104.0, 44.0), 6.6, lit);
    a.line((104.0, 44.0), (110.0, 50.0), 5.4, lit);
    a.oval(111.0, 51.0, 4.6, 2.6, high);
    a.line((57.0, 50.0), (57.0, 56.0), 1.8, high);
    // her head thrown back, and all of her teeth
    a.line((79.0, 36.0), (77.0, 26.0), 8.0, mid);
    a.oval(68.0, 17.0, 8.0, 7.0, low);
    a.oval(76.0, 17.0, 11.0, 12.0, low);
    a.oval(79.0, 18.0, 9.6, 11.4, lit);
    a.oval(77.6, 17.0, 8.0, 9.6, high);
    a.poly(
        &[
            (68.0, 14.0),
            (74.0, 6.0),
            (86.0, 8.0),
            (80.0, 10.0),
            (72.0, 16.0),
        ],
        low,
    );
    for x in [75.0f32, 84.0] {
        a.line((x - 2.8, 16.0), (x, 14.2), 1.3, dark);
        a.line((x, 14.2), (x + 2.8, 16.0), 1.3, dark);
        a.line((x - 3.4, 18.4), (x - 1.0, 19.4), 0.8, mid);
        a.line((x - 2.6, 10.8), (x + 2.6, 10.6), 1.0, low);
    }
    a.oval(80.4, 18.6, 1.6, 1.6, mid);
    a.poly(
        &[(74.0, 21.6), (86.6, 21.0), (83.6, 27.4), (77.4, 27.6)],
        dark,
    );
    a.rect(75.6, 21.8, 9.6, 1.6, 0xfff4d8);
    a.oval(68.6, 22.0, 2.6, 3.0, 0xe8b048);
    for k in 0..7 {
        let u = k as f32 - 3.0;
        a.oval(80.0 + u * 3.0, 39.0 - u * u * 0.4, 1.3, 1.3, high);
    }
    // a lamp by her, lit
    a.glow(136.0, 68.0, 40.0, 0xf0a040, 0.7);
    a.oval(136.0, 77.0, 7.0, 3.0, 0xc88c30);
    a.oval(136.0, 75.6, 7.0, 1.6, 0xf0c868);
    a.poly(&[(133.0, 74.0), (136.4, 60.0), (139.0, 74.0)], 0xf09030);
    a.oval(136.0, 72.0, 1.7, 4.0, 0xfff0b0);
    a
}

/// Two dancers of stone, and between them a glass, with Chhotu in it.
fn tenth() -> Art {
    let mut a = Art::new(0x4c3826, 0x34241a);
    let [dark, low, mid, lit, high] = SOAP;
    for j in 0..5 {
        for i in 0..18 {
            let (x, y) = (i as f32 * 10.4 + (j % 2) as f32 * 5.0, 4.0 + j as f32 * 5.0);
            a.oval(x, y, 3.8, 2.0, [low, 0x5c4630][(i + j) % 2]);
        }
    }
    a.rect(0.0, 88.0, 176.0, 16.0, mid);
    a.rect(0.0, 88.0, 176.0, 1.6, high);
    for k in 0..15 {
        a.oval(6.0 + k as f32 * 12.0, 97.0, 4.0, 3.6, lit);
        a.oval(6.0 + k as f32 * 12.0, 97.0, 1.6, 1.6, low);
    }
    for (x, s) in [(30.0f32, 1.0f32), (146.0, -1.0)] {
        a.oval(x, 40.0, 24.0, 22.0, mid);
        a.rect(x - 24.0, 40.0, 48.0, 48.0, mid);
        a.oval(x, 42.0, 21.0, 20.0, 0x1c1210);
        a.rect(x - 21.0, 42.0, 42.0, 46.0, 0x1c1210);
        // the skirt out in the turn, a bare waist, her arms up
        a.poly(
            &[
                (x - 5.0, 60.0),
                (x + 5.0, 60.0),
                (x + 18.0, 80.0),
                (x - 18.0, 80.0),
            ],
            lit,
        );
        for k in 0..6 {
            let u = k as f32 - 2.5;
            a.line((x + u * 1.6, 61.0), (x + u * 6.4, 79.0), 1.0, low);
        }
        a.line((x - 3.0, 80.0), (x - 4.0, 87.0), 3.0, mid);
        a.line((x + 3.0, 80.0), (x + 7.0 * s, 86.0), 3.0, mid);
        a.poly(
            &[
                (x - 4.0, 61.0),
                (x + 4.0, 61.0),
                (x + 3.0, 54.0),
                (x - 3.0, 54.0),
            ],
            lit,
        );
        a.poly(
            &[
                (x - 6.0, 46.0),
                (x + 6.0, 46.0),
                (x + 4.0, 55.0),
                (x - 4.0, 55.0),
            ],
            high,
        );
        a.line((x + s * 5.0, 47.0), (x + s * 14.0, 40.0), 2.8, lit);
        a.line((x + s * 14.0, 40.0), (x + s * 8.0, 30.0), 2.6, lit);
        a.line((x - s * 5.0, 47.0), (x - s * 14.0, 52.0), 2.8, lit);
        a.line((x - s * 14.0, 52.0), (x - s * 18.0, 46.0), 2.6, lit);
        a.line((x, 46.0), (x + s, 42.0), 3.0, lit);
        a.oval(x + s, 38.0, 4.6, 5.2, high);
        a.oval(x + s, 34.6, 5.4, 3.6, low);
        a.oval(x + s, 30.6, 2.8, 2.6, low);
        a.dot(x + s - 1.8, 38.0, dark);
        a.dot(x + s + 1.8, 38.0, dark);
        a.line((x + s - 1.6, 40.6), (x + s + 1.6, 40.6), 1.0, dark);
    }
    // the glass, its frame of flowers
    a.oval(88.0, 34.0, 29.0, 26.0, 0x8c5c20);
    a.rect(59.0, 34.0, 58.0, 54.0, 0x8c5c20);
    a.oval(88.0, 35.0, 23.0, 21.0, 0x7ca4b4);
    a.rect(65.0, 35.0, 46.0, 51.0, 0x7ca4b4);
    a.glow(88.0, 46.0, 30.0, 0xd0e4e4, 0.6);
    for k in 0..17 {
        let t = PI + k as f32 / 16.0 * PI;
        a.oval(
            88.0 + t.cos() * 26.0,
            34.0 + t.sin() * 23.4,
            2.6,
            2.6,
            0xf0c050,
        );
    }
    for k in 0..8 {
        for x in [62.0f32, 114.0] {
            a.oval(x, 40.0 + k as f32 * 6.4, 2.4, 2.6, 0xf0c050);
        }
    }
    a.oval(88.0, 9.0, 5.0, 4.0, 0xc83848);
    a.dot(86.6, 7.6, 0xffb0a0);
    // him: his thumbs in his ears
    a.poly(
        &[(77.0, 64.0), (99.0, 64.0), (103.0, 86.0), (73.0, 86.0)],
        0xe08828,
    );
    a.rect(86.0, 64.0, 3.0, 22.0, 0xb06018);
    a.rect(84.0, 58.0, 8.0, 8.0, 0x8c5838);
    a.oval(88.0, 49.0, 10.6, 11.6, 0xa86c44);
    a.oval(88.0, 41.0, 11.4, 6.4, 0x1c1210);
    a.poly(
        &[(77.0, 42.0), (99.0, 42.0), (96.0, 45.0), (81.0, 45.0)],
        0x1c1210,
    );
    for s in [-1.0f32, 1.0] {
        a.oval(88.0 + s * 11.0, 50.0, 2.4, 3.2, 0xa86c44);
        a.oval(88.0 + s * 4.4, 48.6, 2.4, 2.2, 0xf4f0e8);
        a.oval(88.0 + s * 3.6, 48.8, 1.2, 1.4, 0x1c1210);
        a.line(
            (88.0 + s * 11.0, 68.0),
            (88.0 + s * 19.0, 60.0),
            4.4,
            0xe08828,
        );
        a.line(
            (88.0 + s * 19.0, 60.0),
            (88.0 + s * 14.0, 50.0),
            3.4,
            0xa86c44,
        );
        for k in 0..4 {
            let k = k as f32;
            a.line(
                (88.0 + s * 14.0, 50.0),
                (88.0 + s * (17.0 + k * 1.3), 41.0 + k * 3.2),
                1.8,
                0xa86c44,
            );
        }
    }
    a.oval(88.0, 55.0, 4.6, 1.8, 0x5c1c1c);
    a.poly(
        &[(85.6, 55.4), (90.4, 55.4), (90.0, 60.4), (86.0, 60.4)],
        0xe06070,
    );
    a.line((88.0, 55.6), (88.0, 59.0), 0.8, 0xb03c50);
    a.line((70.0, 80.0), (82.0, 66.0), 1.2, 0xe4f4f8);
    a.line((68.0, 44.0), (77.0, 32.0), 1.6, 0xe4f4f8);
    a
}
