//! What is held up in *The First Thing He Stole* (`web/studio/plan.txt`): a
//! mender of spoons, a hard winter, a line in a book, and a corridor by night.
use super::*;

const INK: u32 = 0x1a1410;
const PAPER: u32 = 0xe4d4ac;

/// The few letters that are written in the Roll, five rows of three.
fn letter(c: char) -> [u8; 5] {
    match c {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'R' => [6, 5, 6, 6, 5],
        'S' => [3, 4, 2, 1, 6],
        'W' => [5, 5, 7, 7, 5],
        'Y' => [5, 5, 2, 2, 2],
        _ => [0; 5],
    }
}

impl Art {
    fn write(&mut self, x: f32, y: f32, s: f32, words: &str, c: u32) {
        for (k, l) in words.chars().enumerate() {
            for (row, bits) in letter(l).into_iter().enumerate() {
                for col in 0..3 {
                    if bits >> (2 - col) & 1 == 1 {
                        self.rect(
                            x + (k as f32 * 4.0 + col as f32) * s,
                            y + row as f32 * s,
                            s,
                            s,
                            c,
                        );
                    }
                }
            }
        }
    }
    /// Somebody in a hood and a long dark coat.
    fn hooded(&mut self, x: f32, y: f32, h: f32, lean: f32, side: f32, cloth: u32, lit: u32) {
        self.one(x, y, h, lean, cloth, lit, cloth, side);
        let (hx, hy) = (x + lean * h * 0.92, y - h * 0.92);
        self.oval(
            hx - side * h * 0.02,
            hy - h * 0.01,
            h * 0.12,
            h * 0.135,
            cloth,
        );
        self.oval(
            hx + side * h * 0.04,
            hy + h * 0.015,
            h * 0.065,
            h * 0.085,
            0xc8a084,
        );
        self.oval(
            hx + side * h * 0.03,
            hy + h * 0.07,
            h * 0.05,
            h * 0.035,
            0xb8b4ac,
        );
        self.dot(hx + side * h * 0.06, hy - h * 0.005, INK);
        self.poly(
            &[
                (hx - h * 0.1, hy + h * 0.06),
                (hx - side * h * 0.04, hy - h * 0.17),
                (hx + side * h * 0.09, hy - h * 0.06),
                (hx - side * h * 0.02, hy - h * 0.05),
            ],
            cloth,
        );
    }
    /// The captain: a steel cap, a watchman's cloak, and a belt with keys.
    fn captain(&mut self, x: f32, y: f32, h: f32, side: f32) {
        self.one(x, y, h, 0.0, 0x34466c, 0x54709c, 0x9c5c30, side);
        self.line(
            (x - h * 0.13, y - h * 0.46),
            (x + h * 0.13, y - h * 0.46),
            h * 0.05,
            0x6c4a28,
        );
        for k in 0..3 {
            let u = x - side * h * (0.02 + 0.035 * k as f32);
            self.line((u, y - h * 0.45), (u, y - h * 0.36), 1.0, 0xd8c070);
        }
        let hy = y - h * 0.92;
        self.oval(x, hy - h * 0.055, h * 0.105, h * 0.08, 0x8c98a8);
        self.rect(x - h * 0.13, hy - h * 0.045, h * 0.26, h * 0.03, 0xb8c4d0);
        self.dot(x + side * h * 0.055, hy + h * 0.01, INK);
        // the hair, in a rope down her back
        self.line(
            (x - side * h * 0.08, hy + h * 0.05),
            (x - side * h * 0.12, hy + h * 0.32),
            h * 0.05,
            0x9c5c30,
        );
    }
    /// A spoon hung up by its end.
    fn spoon(&mut self, x: f32, y: f32, l: f32, c: u32) {
        self.line((x, y), (x, y + l * 0.62), 1.0, c);
        self.oval(x, y + l * 0.8, l * 0.14, l * 0.21, c);
        self.oval(x - l * 0.03, y + l * 0.76, l * 0.05, l * 0.1, 0xf4f8fc);
    }
    /// Stone in courses, between two heights.
    fn wall(&mut self, y0: f32, y1: f32, dark: u32, lit: u32, seed: u32) {
        let mut y = y0;
        let mut row = 0;
        while y < y1 {
            let mut x = -8.0 - (row % 2) as f32 * 9.0;
            let mut k = 0;
            while x < W as f32 {
                let w = 14.0 + hash(k, row, seed) * 9.0;
                let q = hash(k, row, seed ^ 5);
                let m = mix(rgb(dark), rgb(lit), q);
                let m = (m[0] as u32) << 16 | (m[1] as u32) << 8 | m[2] as u32;
                self.rect(x, y, w - 1.0, (y1 - y).min(7.0) - 1.0, m);
                x += w;
                k += 1;
            }
            y += 7.0;
            row += 1;
        }
    }
}

/// By day: a wall, a rack of spoons, and somebody of no importance.
pub(super) fn mender() -> Art {
    let mut a = Art::new(0x7c9cb8, 0xd0c8b0);
    a.rect(0.0, 14.0, 176.0, 66.0, 0x4c4238);
    a.wall(14.0, 78.0, 0x6c6052, 0x8c7e6a, 3);
    a.hills(78.0, 1.5, 40.0, 4, 0x9c8c70, 0x6c5c48);
    for k in 0..26 {
        a.oval(
            hash(k, 1, 8) * 176.0,
            80.0 + hash(k, 2, 8) * 22.0,
            4.0,
            1.4,
            0x7c6c54,
        );
    }
    // the rack
    a.line((26.0, 88.0), (30.0, 26.0), 3.0, 0x4c3420);
    a.line((100.0, 88.0), (96.0, 26.0), 3.0, 0x4c3420);
    for (y, n) in [(29.0f32, 9), (54.0, 8)] {
        a.line((26.0, y), (100.0, y), 2.4, 0x7c5834);
        for k in 0..n {
            let x = 33.0 + k as f32 * 60.0 / (n - 1) as f32;
            let c = [0xc8d0dc, 0xd8b458, 0xb0b8c4, 0xb88450][(k + n) % 4];
            a.spoon(x, y + 1.0, 19.0 + hash(k as i32, 3, 9) * 3.0, c);
        }
    }
    a.glow(66.0, 44.0, 44.0, 0xfff0c0, 0.25);
    // him, on a box, with a small hammer; he does not look up
    a.rect(122.0, 82.0, 24.0, 13.0, 0x5c4028);
    a.rect(122.0, 82.0, 24.0, 3.0, 0x8c6840);
    a.hooded(134.0, 94.0, 56.0, -0.09, -1.0, 0x4c4658, 0x6c6478);
    a.line((126.0, 68.0), (114.0, 74.0), 4.0, 0x6c6478);
    a.oval(113.0, 74.0, 2.4, 2.2, 0xc8a084);
    a.line((113.0, 73.0), (106.0, 64.0), 1.6, 0x7c5834);
    a.rect(102.0, 61.0, 7.0, 4.0, 0x7c848c);
    a.oval(108.0, 82.0, 5.0, 2.6, 0xd0d8e0);
    a.line((112.0, 82.0), (122.0, 80.0), 1.4, 0xb0b8c4);
    a
}

/// Forty years ago: the gatehouse step, in snow.
pub(super) fn winter() -> Art {
    let mut a = Art::new(0x141c34, 0x3c4c6c);
    a.rect(20.0, 0.0, 136.0, 82.0, 0x20242e);
    a.wall(0.0, 82.0, 0x2c3444, 0x3e4a5e, 12);
    // the gate, shut; and a line of people a long way off on the other side
    a.oval(64.0, 38.0, 25.0, 24.0, 0x12141c);
    a.rect(39.0, 38.0, 50.0, 44.0, 0x12141c);
    for k in 0..6 {
        a.line(
            (43.0 + k as f32 * 8.4, 18.0),
            (43.0 + k as f32 * 8.4, 82.0),
            2.0,
            0x3c3428,
        );
    }
    for k in 0..4 {
        a.line(
            (39.0, 30.0 + k as f32 * 14.0),
            (89.0, 30.0 + k as f32 * 14.0),
            2.0,
            0x4c4030,
        );
    }
    // a lit window: the clerk, and his list
    a.glow(130.0, 34.0, 30.0, 0xffb050, 1.0);
    a.rect(121.0, 24.0, 18.0, 20.0, 0xe8a848);
    a.rect(129.0, 24.0, 1.6, 20.0, 0x20242e);
    a.rect(121.0, 33.0, 18.0, 1.6, 0x20242e);
    a.oval(126.0, 35.0, 2.6, 3.0, 0x5c3a20);
    a.poly(
        &[(122.0, 44.0), (124.0, 37.0), (129.0, 37.0), (130.0, 44.0)],
        0x5c3a20,
    );
    // snow on all of it
    a.hills(80.0, 2.5, 30.0, 5, 0xc8d8ec, 0x8c9cbc);
    a.rect(88.0, 76.0, 50.0, 6.0, 0xd8e4f4);
    a.rect(92.0, 70.0, 40.0, 6.0, 0xc0d0e8);
    // the basket: it has spoons in it; and somebody
    a.oval(112.0, 68.0, 13.0, 7.0, 0x6c4a28);
    a.oval(112.0, 64.0, 13.0, 4.4, 0x9c7440);
    a.oval(112.0, 63.6, 10.6, 3.2, 0xd8d0c0);
    a.oval(106.0, 61.6, 3.8, 3.8, 0xe0ac8c);
    a.dot(105.0, 61.0, INK);
    a.dot(108.0, 61.0, INK);
    a.oval(106.0, 58.8, 3.4, 1.8, 0x9c5c30);
    for k in 0..4 {
        a.line(
            (116.0 + k as f32 * 2.0, 63.0),
            (118.0 + k as f32 * 3.0, 54.0),
            1.0,
            0xb8c4d0,
        );
        a.oval(118.4 + k as f32 * 3.0, 53.0, 1.4, 2.0, 0xd0dce8);
    }
    // a boy of eleven, who has stopped
    a.one(152.0, 96.0, 36.0, -0.06, 0x5c4c38, 0x7c6848, 0x4c3420, -1.0);
    a.lamp(141.0, 82.0, 13.0);
    a.line((148.0, 78.0), (141.0, 78.0), 2.0, 0x7c6848);
    for k in 0..7 {
        a.oval(
            160.0 + k as f32 * 3.0,
            97.0 + (k % 2) as f32 * 3.0,
            1.6,
            0.8,
            0x7c8cac,
        );
    }
    a.snow(130, 4);
    a
}

/// A page of the Roll. `p`: with a patch on it; `2`: two names on one line;
/// `b`: whole; `n`: and somebody new, at the foot.
pub(super) fn roll(kind: u8) -> Art {
    let mut a = Art::new(0x2c2018, 0x4c3624);
    a.glow(150.0, 20.0, 90.0, 0xffb050, 0.7);
    a.poly(
        &[(12.0, 8.0), (164.0, 6.0), (168.0, 104.0), (8.0, 104.0)],
        0x5c3420,
    );
    a.poly(
        &[(16.0, 10.0), (160.0, 8.0), (164.0, 104.0), (12.0, 104.0)],
        PAPER,
    );
    a.poly(
        &[(16.0, 10.0), (24.0, 10.0), (20.0, 104.0), (12.0, 104.0)],
        0xc4ac7c,
    );
    for k in 0..40 {
        a.dot(
            24.0 + hash(k, 1, 3) * 134.0,
            12.0 + hash(k, 2, 3) * 90.0,
            0xccb888,
        );
    }
    // a red letter at the head of it
    a.rect(26.0, 13.0, 15.0, 15.0, 0xa83028);
    a.write(29.0, 15.5, 2.0, "A", 0xf0c858);
    // everybody else
    let line = |a: &mut Art, y: f32, from: f32, seed: i32, c: u32| {
        let mut x = from;
        let mut k = 0;
        while x < 146.0 {
            let w = 3.0 + hash(k, seed, 4) * 9.0;
            let mut u = 0.0;
            while u < w {
                let h = 1.0 + hash((x + u) as i32, seed, 6) * 2.4;
                a.rect(x + u, y - h * 0.5, 1.0, h, c);
                u += 1.6;
            }
            x += w + 3.0;
            k += 1;
        }
    };
    line(&mut a, 17.0, 46.0, 1, 0x4c3828);
    line(&mut a, 25.0, 46.0, 2, 0x4c3828);
    line(&mut a, 35.0, 26.0, 3, 0x5c4834);
    for (k, y) in [73.0f32, 82.0].into_iter().enumerate() {
        line(&mut a, y, 26.0, 8 + k as i32, 0x5c4834);
    }
    let name = "ROBIN ASHLAR";
    match kind {
        b'2' => {
            // the one on the line; and a strip, sewn in under it
            a.write(28.0, 43.0, 2.0, name, 0x2c3c6c);
            a.rect(26.0, 55.0, 102.0, 13.0, 0xf0e4c4);
            a.write(28.0, 57.0, 2.0, name, 0x5c3420);
            for k in 0..17 {
                a.line(
                    (27.0 + k as f32 * 6.0, 54.0),
                    (29.0 + k as f32 * 6.0, 57.0),
                    1.0,
                    0xa83028,
                );
            }
        }
        b'p' => {
            a.rect(23.0, 43.0, 110.0, 19.0, 0xb89c68);
            a.poly(
                &[(24.0, 42.0), (131.0, 43.0), (130.0, 60.0), (25.0, 59.0)],
                0xf4ead0,
            );
            // (what has pressed through, a little to the left)
            a.write(31.0, 48.6, 2.0, name, 0xdccca8);
            a.write(33.0, 46.6, 2.0, name, 0x2c3c6c);
            // one corner has come up
            a.poly(&[(131.0, 43.0), (122.0, 43.0), (130.0, 51.0)], 0xc8b080);
        }
        _ => {
            a.write(30.0, 45.0, 2.0, name, 0x2c3c6c);
            line(&mut a, 64.0, 26.0, 7, 0x5c4834);
            // gone over again, with a good pen
            if kind == b'b' {
                a.line((28.0, 58.0), (128.0, 57.0), 1.0, 0x2c3c6c);
                a.oval(144.0, 52.0, 6.4, 6.4, 0x8c1c1c);
                a.oval(143.4, 51.4, 4.4, 4.4, 0xc03c30);
            }
        }
    }
    if kind == b'n' {
        a.write(30.0, 88.0, 2.4, "NOBODY", 0x141414);
        a.dot(92.0, 99.0, 0x141414);
        // the pen, still wet
        a.poly(
            &[(98.0, 98.0), (128.0, 78.0), (142.0, 72.0), (132.0, 84.0)],
            0xe8ecf0,
        );
        a.line((94.0, 100.0), (138.0, 76.0), 1.0, 0x8c98a4);
    } else {
        line(&mut a, 92.0, 26.0, 11, 0x5c4834);
        line(&mut a, 100.0, 26.0, 12, 0x5c4834);
    }
    a
}

/// `watch:`, where the watchman has got to (1 to 5), which way he looks (`l`
/// or `r`), and behind which pillar one stands oneself (1 to 4).
pub(super) fn watch_of(s: &str) -> Option<(f32, f32, f32)> {
    let [at, way, me] = s.as_bytes() else {
        return None;
    };
    let n = |b: &u8, most: u8| (b'1'..=most).contains(b).then(|| (b - b'0') as f32);
    let way = match way {
        b'l' => -1.0,
        b'r' => 1.0,
        _ => return None,
    };
    Some((n(at, b'5')?, way, n(me, b'4')?))
}
pub(super) fn watch((at, way, me): (f32, f32, f32)) -> Art {
    let mut a = Art::new(0x0c0e16, 0x181a24);
    a.wall(4.0, 82.0, 0x1a1e2a, 0x242a38, 21);
    a.rect(0.0, 80.0, 176.0, 24.0, 0x2a2628);
    for k in 0..12 {
        a.line(
            (k as f32 * 17.0 - 6.0, 81.0),
            (k as f32 * 21.0 - 28.0, 104.0),
            1.0,
            0x1c181c,
        );
    }
    // the door to it, at the far end; there is a candle in there
    a.rect(156.0, 34.0, 18.0, 48.0, 0x5c3c20);
    a.rect(158.0, 37.0, 14.0, 45.0, 0x3c2614);
    a.rect(157.0, 80.0, 16.0, 2.0, 0xe8a848);
    a.glow(165.0, 82.0, 12.0, 0xffb050, 0.7);
    // what he can see
    let x = 8.0 + (at - 1.0) * 34.0;
    let lamp = (x + way * 11.0, 60.0);
    for y in 26..104 {
        for q in 0..W as i32 {
            let far = (q as f32 - lamp.0) * way;
            if far < 0.0 {
                continue;
            }
            let open = ((y as f32 - lamp.1).abs() - 5.0) / (far + 3.0);
            let k = (1.0 - open * 1.8).clamp(0.0, 1.0) * (1.0 - far / 96.0).clamp(0.0, 1.0);
            if let Some(p) = a.at(q, y) {
                *p = mix(*p, rgb(0xe8a040), k * 0.62);
            }
        }
    }
    a.lamp(lamp.0, lamp.1, 24.0);
    // the pillars, and thou
    let pillar = |k: f32| 25.0 + (k - 1.0) * 34.0;
    for k in 1..=4 {
        let p = pillar(k as f32);
        let lit = (p - lamp.0) * way > 0.0 && (p - lamp.0).abs() < 80.0;
        a.rect(p - 6.0, 4.0, 12.0, 82.0, 0x303848);
        let (side, c) = if way > 0.0 {
            (-6.0, 0x9c7448)
        } else {
            (3.0, 0x9c7448)
        };
        a.rect(p + side, 4.0, 3.0, 82.0, if lit { c } else { 0x3c4658 });
        a.rect(p - 8.0, 82.0, 16.0, 5.0, 0x3c4658);
    }
    let p = pillar(me);
    // (flat against the side that is away from him)
    let s = if x < p { 1.0 } else { -1.0 };
    a.one(
        p + s * 8.0,
        90.0,
        41.0,
        0.0,
        0x343c5c,
        0x4c5880,
        0x1c1814,
        s,
    );
    // him: stout, with a halberd, and feet that hurt
    a.one(x, 92.0, 50.0, 0.0, 0x5c3030, 0x8c4c40, 0x8c8478, way);
    a.oval(x, 45.0, 6.0, 4.0, 0x8c98a8);
    a.oval(x, 70.0, 9.0, 11.0, 0x6c3a34);
    a.line((x - way * 9.0, 96.0), (x - way * 7.0, 30.0), 1.6, 0x7c5834);
    a.poly(
        &[
            (x - way * 7.0, 26.0),
            (x - way * 15.0, 33.0),
            (x - way * 7.0, 40.0),
        ],
        0xa8b4c0,
    );
    a.line((x + way * 4.0, 60.0), lamp, 3.0, 0x8c4c40);
    a
}

/// Somebody is there already, with a candle.
pub(super) fn candle() -> Art {
    let mut a = Art::new(0x100e14, 0x241c1c);
    a.wall(0.0, 78.0, 0x201c22, 0x302a30, 33);
    a.glow(92.0, 48.0, 92.0, 0xffa040, 1.5);
    a.rect(0.0, 80.0, 176.0, 24.0, 0x382818);
    // Piers, who has fallen asleep upon the letter G
    a.rect(8.0, 66.0, 52.0, 4.0, 0x7c5430);
    a.rect(12.0, 70.0, 4.0, 26.0, 0x5c3c20);
    a.rect(52.0, 70.0, 4.0, 26.0, 0x5c3c20);
    a.oval(26.0, 62.0, 15.0, 8.0, 0x4c5c44);
    a.oval(41.0, 61.0, 6.0, 5.4, 0xd8ac88);
    a.oval(40.0, 58.0, 6.4, 4.0, 0x5c3a20);
    a.rect(44.0, 64.0, 14.0, 2.0, PAPER);
    a.poly(&[(56.0, 63.0), (66.0, 50.0), (60.0, 64.0)], 0xe8ecf0);
    for (k, (x, y)) in [(48.0f32, 47.0f32), (54.0, 38.0), (61.0, 28.0)]
        .into_iter()
        .enumerate()
    {
        let s = 3.0 + k as f32;
        a.line((x, y), (x + s, y), 1.0, 0x9ca4b4);
        a.line((x + s, y), (x, y + s), 1.0, 0x9ca4b4);
        a.line((x, y + s), (x + s, y + s), 1.0, 0x9ca4b4);
    }
    // the lectern, and the Roll on it
    a.poly(
        &[(88.0, 96.0), (91.0, 60.0), (97.0, 60.0), (100.0, 96.0)],
        0x5c3c20,
    );
    a.poly(
        &[(74.0, 62.0), (80.0, 50.0), (114.0, 50.0), (112.0, 62.0)],
        0x7c5430,
    );
    a.poly(
        &[(76.0, 59.0), (81.0, 48.0), (96.0, 50.0), (95.0, 60.0)],
        PAPER,
    );
    a.poly(
        &[(95.0, 60.0), (96.0, 50.0), (112.0, 48.0), (111.0, 59.0)],
        0xf4ead0,
    );
    for k in 0..4 {
        let y = 51.0 + k as f32 * 2.2;
        a.line((82.0, y), (93.0, y + 1.0), 1.0, 0x8c7450);
        a.line((98.0, y + 1.0), (109.0, y), 1.0, 0x8c7450);
    }
    a.rect(72.0, 41.0, 4.0, 13.0, 0xf0e8d0);
    a.oval(74.0, 37.0, 2.0, 4.0, 0xffe890);
    a.glow(74.0, 37.0, 22.0, 0xffc060, 1.2);
    a.captain(130.0, 98.0, 74.0, -1.0);
    a.line((121.0, 48.0), (108.0, 54.0), 5.0, 0x54709c);
    a.oval(106.0, 54.6, 3.0, 2.4, 0xd8ac88);
    // she has taken off her glove
    a.oval(140.0, 62.0, 3.4, 2.4, 0x6c4a28);
    a
}

/// Sunday; and soup.
pub(super) fn two() -> Art {
    let mut a = Art::new(0x2c2430, 0x4c3a34);
    a.wall(0.0, 74.0, 0x54463c, 0x6c5a4a, 9);
    a.rect(70.0, 10.0, 38.0, 32.0, 0x4c3420);
    a.rect(73.0, 13.0, 32.0, 26.0, 0x4c6c9c);
    a.stars(0, 1.0, 1);
    for k in 0..9 {
        a.dot(
            74.0 + hash(k, 1, 5) * 30.0,
            14.0 + hash(k, 2, 5) * 20.0,
            0xe8f0ff,
        );
    }
    a.rect(88.0, 13.0, 1.6, 26.0, 0x4c3420);
    a.rect(0.0, 80.0, 176.0, 24.0, 0x4c3626);
    a.glow(88.0, 54.0, 84.0, 0xffb050, 1.0);
    // him, who has nothing over his head for the first time in forty years
    a.one(40.0, 100.0, 70.0, 0.06, 0x4c4658, 0x6c6478, 0xb8b4ac, 1.0);
    a.oval(48.0, 41.0, 4.6, 3.0, 0xb8b4ac);
    a.dot(48.0, 35.0, INK);
    a.captain(136.0, 100.0, 72.0, -1.0);
    // the table
    a.rect(30.0, 74.0, 116.0, 5.0, 0x8c6438);
    a.rect(30.0, 79.0, 116.0, 3.0, 0x5c3c20);
    a.rect(38.0, 82.0, 5.0, 20.0, 0x5c3c20);
    a.rect(133.0, 82.0, 5.0, 20.0, 0x5c3c20);
    for x in [62.0f32, 114.0] {
        a.oval(x, 72.0, 9.0, 4.0, 0x9c5438);
        a.oval(x, 70.0, 8.0, 2.2, 0xd89848);
        for k in 0..3 {
            let u = x + (k as f32 - 1.0) * 4.0;
            a.line((u, 66.0), (u + 2.0, 60.0), 1.0, 0xc8c0b8);
            a.line((u + 2.0, 60.0), (u, 54.0), 1.0, 0xa8a098);
        }
    }
    a.rect(85.0, 60.0, 5.0, 14.0, 0xf0e8d0);
    a.oval(87.5, 56.0, 2.2, 4.4, 0xffe890);
    // each with a spoon; and they are both of the same set
    a.line((48.0, 58.0), (58.0, 62.0), 4.4, 0x6c6478);
    a.line((58.0, 63.0), (64.0, 69.0), 1.6, 0xd8e0ec);
    a.line((127.0, 58.0), (118.0, 62.0), 4.4, 0x54709c);
    a.line((118.0, 63.0), (112.0, 69.0), 1.6, 0xd8e0ec);
    a
}

/// Dawn; a basket upon a step; and somebody a good way down the road.
pub(super) fn gone() -> Art {
    let mut a = Art::new(0x5c6c9c, 0xf0b880);
    a.glow(112.0, 46.0, 66.0, 0xffe0a0, 1.2);
    a.oval(112.0, 47.0, 8.0, 8.0, 0xfff0c8);
    a.hills(50.0, 6.0, 44.0, 4, 0x8c7c94, 0x6c6074);
    a.hills(60.0, 4.0, 60.0, 8, 0x7c8468, 0x4c5844);
    a.poly(
        &[
            (100.0, 104.0),
            (176.0, 104.0),
            (136.0, 78.0),
            (122.0, 66.0),
            (112.0, 57.0),
            (109.0, 57.0),
            (114.0, 68.0),
            (118.0, 80.0),
        ],
        0xc8a878,
    );
    // he has not got anything with him, for the first time
    a.hooded(116.0, 74.0, 20.0, 0.03, 1.0, 0x342e40, 0x6c5c68);
    a.line((118.0, 75.0), (134.0, 80.0), 2.0, 0x8c7454);
    // the gatehouse
    let sky = |a: &mut Art| -> Vec<C> {
        (0..90)
            .flat_map(|y| (58..W as i32).map(move |x| (x, y)))
            .map(|(x, y)| *a.at(x, y).unwrap())
            .collect()
    };
    let kept = sky(&mut a);
    a.wall(0.0, 88.0, 0x5c5046, 0x7c6c5c, 14);
    let mut k = 0;
    for y in 0..90 {
        for x in 58..W as i32 {
            *a.at(x, y).unwrap() = kept[k];
            k += 1;
        }
    }
    a.rect(8.0, 26.0, 26.0, 58.0, 0x2c1c10);
    a.rect(10.0, 28.0, 22.0, 56.0, 0x6c4a28);
    a.rect(26.0, 54.0, 3.0, 3.0, 0xd8b458);
    a.rect(0.0, 84.0, 66.0, 8.0, 0xa89880);
    a.rect(0.0, 92.0, 78.0, 12.0, 0x8c7c68);
    // the same basket. It has been mended
    a.oval(50.0, 80.0, 17.0, 9.0, 0x7c5430);
    a.oval(50.0, 74.0, 17.0, 5.4, 0xb0884c);
    a.oval(50.0, 73.6, 14.0, 4.0, 0x3c2614);
    for k in 0..15 {
        let u = 38.0 + k as f32 * 1.7;
        let (x, y) = (u + (hash(k, 1, 6) - 0.5) * 9.0, 52.0 + hash(k, 2, 6) * 10.0);
        let c = [0xd8e0ec, 0xe8c468, 0xb8c4d0][k as usize % 3];
        a.line((u, 73.0), (x, y), 1.2, c);
        a.oval(x, y - 2.0, 2.0, 3.0, c);
    }
    a.poly(
        &[(56.0, 76.0), (72.0, 74.0), (73.0, 83.0), (57.0, 85.0)],
        0xf4ead0,
    );
    a.line((59.0, 78.0), (69.0, 77.0), 1.0, INK);
    a.line((59.0, 81.0), (66.0, 80.0), 1.0, INK);
    a
}

/// And so it had always said.
pub(super) fn pass() -> Art {
    let mut a = Art::new(0x18203c, 0x34405c);
    a.stars(30, 30.0, 8);
    a.wall(16.0, 82.0, 0x3c4250, 0x545c6c, 17);
    // the gate, open
    a.oval(118.0, 44.0, 27.0, 26.0, 0x10121a);
    a.rect(91.0, 44.0, 54.0, 40.0, 0x10121a);
    a.glow(118.0, 60.0, 34.0, 0x6c88b8, 0.5);
    a.rect(0.0, 82.0, 176.0, 22.0, 0x4c4840);
    // the board
    a.rect(4.0, 20.0, 80.0, 36.0, 0x3c2614);
    a.rect(6.0, 22.0, 76.0, 32.0, 0xb08c58);
    a.write(10.0, 25.0, 2.0, "NOBODY", INK);
    a.write(10.0, 39.0, 2.0, "MAY PASS", INK);
    // two of the watch, as stiff as pokers; they can both of them read
    for (x, side) in [(86.0f32, 1.0f32), (156.0, -1.0)] {
        a.one(x, 98.0, 58.0, 0.0, 0x5c3030, 0x8c4c40, 0x6c4a28, side);
        a.oval(x, 43.0, 6.4, 4.6, 0x8c98a8);
        a.line(
            (x + side * 9.0, 100.0),
            (x + side * 9.0, 26.0),
            1.8,
            0x7c5834,
        );
        a.poly(
            &[
                (x + side * 9.0, 22.0),
                (x + side * 17.0, 30.0),
                (x + side * 9.0, 37.0),
            ],
            0xc0ccd8,
        );
        a.line((x, 62.0), (x + side * 9.0, 58.0), 3.4, 0x8c4c40);
    }
    // and him, in between, with his hat off to the one and then the other
    a.hooded(120.0, 100.0, 44.0, 0.0, 1.0, 0x5c5470, 0x8c84a0);
    a.lamp(133.0, 82.0, 30.0);
    a.line((126.0, 74.0), (133.0, 78.0), 2.6, 0x8c84a0);
    a
}
