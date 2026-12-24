//! What is held up in the Burning Sea's tales (`web/studio/plan.txt`): the
//! scales in the King's House, and what comes to a window in Zafaran.
use super::*;

const BONE: u32 = 0xe8dcc0;

/// A wall of the king's house: courses, and little people along it.
fn within() -> Art {
    let mut a = Art::new(0x5c3c24, 0x7c5430);
    for r in 0..7 {
        let y = r as f32 * 13.0;
        a.rect(0.0, y, 176.0, 1.0, 0x3c2418);
        for j in 0..8 {
            a.rect(
                j as f32 * 25.0 + (r % 2) as f32 * 12.0,
                y,
                1.0,
                13.0,
                0x442c1c,
            );
        }
    }
    a.rect(0.0, 18.0, 176.0, 26.0, 0xb08850);
    a.rect(0.0, 17.0, 176.0, 1.6, 0x2c5c70);
    a.rect(0.0, 43.0, 176.0, 1.6, 0x9c3428);
    for j in 0..13 {
        // all one way, one arm out: some with jars, some with ducks
        let x = 7.0 + j as f32 * 13.6;
        let c = [0x7c2c20, 0x3c2418, 0x24485c][j % 3];
        a.poly(
            &[
                (x - 2.0, 29.0),
                (x + 2.4, 29.0),
                (x + 1.4, 35.0),
                (x + 3.0, 42.0),
                (x - 3.0, 42.0),
                (x - 1.0, 35.0),
            ],
            c,
        );
        a.oval(x + 0.6, 26.0, 2.0, 2.2, c);
        a.line(
            (x + 1.0, 30.0),
            (x + 6.0, 28.0 + (j % 2) as f32 * 3.0),
            1.4,
            c,
        );
        a.oval(
            x + 7.0,
            26.0 + (j % 2) as f32 * 3.0,
            1.6,
            2.0,
            [0x9c3428, 0x2c5c70][j % 2],
        );
        a.dot(x + 1.6, 25.6, 0xe8d8a8);
    }
    a.rect(0.0, 88.0, 176.0, 16.0, 0x4c3020);
    a.rect(0.0, 88.0, 176.0, 1.0, 0x8c6438);
    a
}
fn brazier(a: &mut Art, x: f32, y: f32) {
    a.line((x - 4.0, y), (x, y - 12.0), 1.4, 0x34343c);
    a.line((x + 4.0, y), (x, y - 12.0), 1.4, 0x34343c);
    a.oval(x, y - 14.0, 6.0, 3.0, 0x44444c);
    a.oval(x, y - 19.0, 4.0, 6.0, 0xf08828);
    a.oval(x, y - 18.0, 2.2, 4.0, 0xffe080);
    a.glow(x, y - 18.0, 34.0, 0xf09030, 0.9);
}
/// One who has been dead for some time: feet at (x, y), looking to `side`.
fn bones(a: &mut Art, x: f32, y: f32, h: f32, side: f32) {
    let u = h / 40.0;
    a.oval(x, y - h * 0.86, 5.4 * u, 5.8 * u, BONE);
    a.rect(x - 2.6 * u + side * u, y - h * 0.78, 5.2 * u, 3.4 * u, BONE);
    for d in [-1.6f32, 2.0] {
        a.oval(
            x + (side * 1.6 + d) * u,
            y - h * 0.86,
            1.3 * u,
            1.6 * u,
            0x20120c,
        );
    }
    a.line((x, y - h * 0.72), (x, y - h * 0.4), 2.0 * u, BONE);
    for j in 0..4 {
        let v = y - h * (0.66 - j as f32 * 0.065);
        a.line((x - 4.4 * u, v), (x + 4.4 * u, v), 1.3 * u, BONE);
    }
    for d in [-1.0f32, 1.0] {
        a.line(
            (x, y - h * 0.4),
            (x + d * 3.4 * u, y - h * 0.2),
            1.8 * u,
            BONE,
        );
        a.line(
            (x + d * 3.4 * u, y - h * 0.2),
            (x + d * 3.0 * u, y),
            1.6 * u,
            BONE,
        );
    }
}

pub(super) fn pans(w: &str) -> bool {
    matches!(w, "l" | "r" | "e")
}
/// The scales, and which of the pans has gone down.
pub(super) fn scales(w: &str) -> Art {
    let mut a = within();
    let t = match w {
        "l" => 9.0f32,
        "r" => -9.0,
        _ => 0.0,
    };
    brazier(&mut a, 12.0, 92.0);
    brazier(&mut a, 164.0, 92.0);
    let gold = 0xd8a83c;
    a.poly(
        &[(72.0, 98.0), (78.0, 90.0), (98.0, 90.0), (104.0, 98.0)],
        0x8c6428,
    );
    a.rect(85.0, 14.0, 6.0, 78.0, gold);
    a.rect(85.0, 14.0, 2.0, 78.0, 0xf0d070);
    a.oval(88.0, 12.0, 5.0, 5.0, 0xf0d070);
    a.oval(88.0, 12.0, 2.4, 2.4, 0x9c3428);
    let (l, r) = ((34.0, 22.0 + t), (142.0, 22.0 - t));
    a.line(l, (88.0, 19.0), 3.4, gold);
    a.line((88.0, 19.0), r, 3.4, gold);
    // the pin
    a.line((88.0, 19.0), (88.0 + t * 0.9, 34.0), 1.4, 0x9c3428);
    for (p, side) in [(l, -1.0f32), (r, 1.0)] {
        let low = p.1 + 44.0;
        for d in [-20.0f32, 0.0, 20.0] {
            a.line(p, (p.0 + d, low), 1.0, 0xe8c868);
        }
        // little sitting hippopotami
        for j in 0..2 {
            let x = p.0 - 8.0 + j as f32 * 15.0;
            a.oval(x, low - 6.0, 6.6, 6.0, 0x7c5c34);
            a.oval(x - 1.0, low - 7.0, 4.6, 4.0, 0xa88450);
            a.oval(x + 5.0, low - 9.0, 4.4, 3.6, 0x8c6c3c);
            a.oval(x + 3.0, low - 12.6, 1.4, 1.6, 0x7c5c34);
            a.dot(x + 5.0, low - 10.6, 0x20120c);
            a.line((x + 6.0, low - 7.0), (x + 9.0, low - 7.6), 1.0, 0x3c2418);
        }
        a.poly(
            &[
                (p.0 - 23.0, low),
                (p.0 + 23.0, low),
                (p.0 + 15.0, low + 8.0),
                (p.0 - 15.0, low + 8.0),
            ],
            gold,
        );
        a.line((p.0 - 22.0, low), (p.0 + 22.0, low), 1.6, 0xf8e090);
        let _ = side;
    }
    a
}

/// A small king, in a very tall hat; and all the others, thin enough to see
/// the wall through.
pub(super) fn queue() -> Art {
    let mut a = within();
    for j in 0..15 {
        let x = 172.0 - j as f32 * 8.6;
        if x < 62.0 {
            break;
        }
        let y = 92.0 + (j % 3) as f32 * 3.0;
        let h = 33.0 + (j * 7 % 5) as f32 * 2.0;
        let g = [0xa89468u32, 0x9c8c74, 0xb09c78, 0x94886c][j % 4];
        a.one(
            x,
            y,
            h,
            0.0,
            g,
            mixed(g, 0xffffff, 0.25),
            [0x5c4c3c, 0x4c4034][j % 2],
            -1.0,
        );
        a.rect(x - 7.0, y - h * 0.55, 3.6, 3.0, 0xc87850);
    }
    // the wall, coming through them
    for x in 62..W as i32 {
        for y in 46..100 {
            let under = if y % 13 == 0 { 0x3c2418 } else { 0x6c4828 };
            if let Some(p) = a.at(x, y) {
                *p = mix(*p, rgb(under), 0.36);
            }
        }
    }
    bones(&mut a, 36.0, 96.0, 44.0, 1.0);
    // the wrappings, the collar, the hat
    a.poly(
        &[(27.0, 66.0), (45.0, 66.0), (48.0, 93.0), (24.0, 93.0)],
        0xd8c8a0,
    );
    for j in 0..6 {
        a.line(
            (25.0, 69.0 + j as f32 * 4.0),
            (47.0, 71.0 + j as f32 * 4.0),
            1.0,
            0xa8946c,
        );
    }
    a.poly(
        &[(25.0, 63.0), (47.0, 63.0), (43.0, 72.0), (29.0, 72.0)],
        0x2c6078,
    );
    a.line((27.0, 66.0), (45.0, 66.0), 1.4, 0xe0b040);
    a.line((28.0, 69.0), (44.0, 69.0), 1.4, 0xb83c28);
    a.poly(
        &[
            (29.0, 54.0),
            (43.0, 54.0),
            (45.0, 30.0),
            (40.0, 12.0),
            (34.0, 9.0),
            (28.0, 20.0),
        ],
        0xf0e8d0,
    );
    a.poly(
        &[(29.0, 54.0), (43.0, 54.0), (45.0, 42.0), (28.0, 42.0)],
        0xb83c28,
    );
    a.oval(35.0, 9.0, 3.4, 3.4, 0xf0e8d0);
    // he looks at his feet
    a.line((47.0, 76.0), (54.0, 84.0), 2.0, BONE);
    a.oval(56.0, 86.0, 3.0, 2.4, 0x6c3c28);
    brazier(&mut a, 10.0, 96.0);
    a
}

/// It is what he had always wanted.
pub(super) fn broom() -> Art {
    let mut a = Art::new(0xf0b868, 0xf8dc98);
    a.oval(140.0, 34.0, 12.0, 12.0, 0xfff4c8);
    a.glow(140.0, 34.0, 60.0, 0xffe090, 0.6);
    a.hills(62.0, 9.0, 50.0, 121, 0xd8a058, 0xb87c3c);
    a.hills(80.0, 5.0, 34.0, 122, 0xe8bc74, 0xc89450);
    // the doorway, in its great leaning wall
    a.poly(
        &[
            (0.0, 104.0),
            (0.0, 0.0),
            (58.0, 0.0),
            (86.0, 90.0),
            (90.0, 104.0),
        ],
        0xc09050,
    );
    for r in 0..8 {
        let y = r as f32 * 13.0;
        a.line((0.0, y), (58.0 + y * 0.31, y), 1.0, 0x8c6030);
        for j in 0..5 {
            let x = j as f32 * 20.0 + (r % 2) as f32 * 10.0;
            if x < 55.0 + y * 0.3 {
                a.line((x, y), (x + 1.0, y + 13.0), 1.0, 0x9c7038);
            }
        }
    }
    a.poly(
        &[(22.0, 92.0), (24.0, 42.0), (54.0, 42.0), (58.0, 92.0)],
        0x1c100c,
    );
    a.rect(18.0, 91.0, 46.0, 5.0, 0xa87c44);
    // he, with his sleeves rolled up
    bones(&mut a, 84.0, 98.0, 48.0, 1.0);
    a.poly(
        &[(76.0, 66.0), (92.0, 66.0), (94.0, 84.0), (74.0, 84.0)],
        0xd8c8a0,
    );
    for j in 0..4 {
        a.line(
            (75.0, 69.0 + j as f32 * 4.0),
            (93.0, 70.0 + j as f32 * 4.0),
            1.0,
            0xa8946c,
        );
    }
    a.line((79.0, 68.0), (98.0, 74.0), 2.2, BONE);
    a.line((90.0, 68.0), (102.0, 66.0), 2.2, BONE);
    a.line((104.0, 54.0), (92.0, 90.0), 2.0, 0x6c4424);
    a.poly(
        &[(93.0, 88.0), (89.0, 87.0), (83.0, 100.0), (98.0, 101.0)],
        0xd8a848,
    );
    for j in 0..6 {
        a.line(
            (90.0 + j as f32 * 0.6, 89.0),
            (84.0 + j as f32 * 2.6, 101.0),
            1.0,
            0x8c6028,
        );
    }
    for k in 0..26 {
        let (x, y) = (
            100.0 + hash(k, 1, 123) * 22.0,
            100.0 - hash(k, 2, 123) * 16.0,
        );
        a.dot(x, y, 0xfff0c0);
    }
    a.oval(118.0, 101.0, 16.0, 5.0, 0xe8bc74);
    // the hat, upon a hippopotamus
    a.oval(142.0, 94.0, 11.0, 8.0, 0x7c5c34);
    a.oval(151.0, 90.0, 6.6, 5.0, 0x8c6c3c);
    a.poly(
        &[
            (145.0, 86.0),
            (155.0, 85.0),
            (154.0, 70.0),
            (149.0, 58.0),
            (144.0, 66.0),
        ],
        0xf0e8d0,
    );
    a.poly(
        &[(145.0, 86.0), (155.0, 85.0), (154.6, 79.0), (144.6, 80.0)],
        0xb83c28,
    );
    a.dot(152.0, 89.0, 0x20120c);
    a
}

fn camel_head(a: &mut Art, x: f32, y: f32, s: f32, dir: f32) {
    let p = |u: f32, v: f32| (x + u * s * dir, y + v * s);
    let (coat, lit, dark) = (0xb88850, 0xd8ac70, 0x8c6034);
    a.poly(
        &[
            p(-22.0, 60.0),
            p(-30.0, 34.0),
            p(-22.0, 8.0),
            p(-10.0, -6.0),
            p(2.0, 4.0),
            p(-6.0, 22.0),
            p(-4.0, 44.0),
            p(4.0, 60.0),
        ],
        coat,
    );
    a.poly(
        &[
            p(-22.0, 8.0),
            p(-10.0, -6.0),
            p(-4.0, 0.0),
            p(-14.0, 20.0),
            p(-18.0, 44.0),
            p(-26.0, 36.0),
        ],
        lit,
    );
    a.poly(
        &[
            p(-12.0, -8.0),
            p(2.0, -13.0),
            p(16.0, -8.0),
            p(27.0, -3.0),
            p(30.0, 4.0),
            p(24.0, 9.0),
            p(6.0, 8.0),
            p(-6.0, 6.0),
        ],
        coat,
    );
    a.poly(
        &[
            p(-10.0, -8.0),
            p(2.0, -12.0),
            p(16.0, -7.0),
            p(26.0, -2.0),
            p(12.0, -2.0),
            p(-4.0, -2.0),
        ],
        lit,
    );
    let e = p(-10.0, -11.0);
    a.oval(e.0, e.1, 3.0 * s, 4.4 * s, dark);
    // the eye, and the lashes; she has a great many
    let e = p(6.0, -6.0);
    a.oval(e.0, e.1, 3.2 * s, 2.6 * s, 0x24140c);
    a.oval(e.0 + s * dir, e.1 - 0.6 * s, 0.9 * s, 0.9 * s, 0xf8f0d8);
    a.line(p(2.0, -8.6), p(10.0, -8.4), 1.6 * s, dark);
    for j in 0..4 {
        a.line(
            p(4.0 + j as f32 * 2.0, -8.6),
            p(5.0 + j as f32 * 2.6, -11.4),
            1.0,
            0x3c2414,
        );
    }
    let n = p(26.0, -1.0);
    a.oval(n.0, n.1, 1.6 * s, 1.0 * s, 0x4c2c18);
    a.line(p(16.0, 4.6), p(29.0, 4.0), 1.0, 0x5c3820);
}

/// There is a foot and a half of it.
pub(super) fn tongue() -> Art {
    let mut a = Art::new(0x141c34, 0x1c2440);
    // a wall, and a window in it, seen from inside
    a.rect(0.0, 0.0, 176.0, 104.0, 0x3c3438);
    for k in 0..90 {
        a.rect(
            hash(k, 1, 131) * 176.0,
            hash(k, 2, 131) * 74.0,
            6.0,
            1.0,
            [0x4c4244, 0x342c30][k as usize % 2],
        );
    }
    a.poly(
        &[
            (46.0, 62.0),
            (46.0, 22.0),
            (58.0, 8.0),
            (88.0, 2.0),
            (118.0, 8.0),
            (130.0, 22.0),
            (130.0, 62.0),
        ],
        0x1c2848,
    );
    a.stars_in(50.0, 126.0, 8.0, 50.0);
    a.oval(116.0, 20.0, 7.0, 7.0, 0xf0ecd0);
    a.oval(113.0, 18.0, 6.0, 6.0, 0x1c2848);
    a.glow(116.0, 20.0, 46.0, 0xa8b4d8, 0.8);
    camel_head(&mut a, 72.0, 34.0, 1.15, 1.0);
    for x in [62.0f32, 84.0, 106.0] {
        a.rect(x, 6.0, 2.6, 57.0, 0x24242c);
        a.rect(x, 6.0, 1.0, 57.0, 0x5c5c68);
    }
    a.rect(42.0, 60.0, 92.0, 6.0, 0x6c5c50);
    a.rect(42.0, 60.0, 92.0, 1.4, 0xa89880);
    // the tray, the weights: from the left to the right
    a.rect(0.0, 90.0, 176.0, 14.0, 0x5c3c24);
    a.rect(0.0, 90.0, 176.0, 1.6, 0x8c6038);
    a.rect(30.0, 86.0, 124.0, 5.0, 0xb08838);
    a.rect(30.0, 86.0, 124.0, 1.2, 0xe8c868);
    for (j, h) in [20.0f32, 17.0, 14.0, 11.0, 8.0, 6.0]
        .into_iter()
        .enumerate()
    {
        let x = 40.0 + j as f32 * 20.0;
        // (those that she has seen to are smaller on the one side)
        let worn = if j < 3 { h * 0.3 } else { 0.0 };
        a.poly(
            &[
                (x - h * 0.42, 86.0),
                (x - h * 0.34 + worn * 0.4, 86.0 - h),
                (x + h * 0.34, 86.0 - h + worn),
                (x + h * 0.42, 86.0),
            ],
            0x18181c,
        );
        a.line(
            (x - h * 0.26, 85.0),
            (x - h * 0.22, 86.0 - h * 0.8),
            1.2,
            0x6c7080,
        );
        if j < 3 {
            a.oval(x + h * 0.16, 86.0 - h * 0.56, h * 0.18, h * 0.26, 0xe8ecf0);
        }
    }
    let t: Vec<(f32, f32)> = (0..26)
        .map(|j| {
            let u = j as f32 / 25.0;
            (
                103.0 + (u * 3.4).sin() * 9.0 - u * 6.0 - (u * u) * 8.0,
                41.0 + u * 32.0,
            )
        })
        .collect();
    for (j, p) in t.iter().enumerate() {
        let w = 3.4 - j as f32 * 0.03;
        a.oval(p.0, p.1, w, w, 0xc85860);
    }
    for p in &t {
        a.oval(p.0 - 1.0, p.1, 1.0, 1.4, 0xf09898);
    }
    let e = t[25];
    a.oval(e.0 - 3.0, e.1 + 1.0, 6.0, 3.4, 0xd86870);
    a.oval(e.0 - 4.0, e.1 + 0.4, 3.4, 1.2, 0xf8b0b0);
    a
}
impl Art {
    fn stars_in(&mut self, x0: f32, x1: f32, y0: f32, y1: f32) {
        for k in 0..22 {
            self.dot(
                x0 + hash(k, 1, 132) * (x1 - x0),
                y0 + hash(k, 2, 132) * (y1 - y0),
                0xc8d0e8,
            );
        }
    }
}

/// She walks up the carpet as if she had been wondering when they would ask.
pub(super) fn trial() -> Art {
    let mut a = Art::new(0x8c4c28, 0xc88848);
    for j in 0..5 {
        let x = -4.0 + j as f32 * 42.0;
        a.poly(
            &[
                (x, 70.0),
                (x, 28.0),
                (x + 7.0, 13.0),
                (x + 17.0, 6.0),
                (x + 27.0, 13.0),
                (x + 34.0, 28.0),
                (x + 34.0, 70.0),
            ],
            0x5c2c1c,
        );
        a.poly(
            &[
                (x + 3.0, 70.0),
                (x + 3.0, 29.0),
                (x + 9.0, 16.0),
                (x + 17.0, 10.0),
                (x + 25.0, 16.0),
                (x + 31.0, 29.0),
                (x + 31.0, 70.0),
            ],
            0xf0c070,
        );
        a.oval(x + 17.0, 30.0, 4.0, 5.0, 0xfff0b0);
        a.line((x + 17.0, 10.0), (x + 17.0, 26.0), 1.0, 0x8c6028);
    }
    a.rect(0.0, 70.0, 176.0, 34.0, 0xa85c34);
    a.poly(
        &[(20.0, 104.0), (44.0, 76.0), (150.0, 76.0), (156.0, 104.0)],
        0x8c2424,
    );
    a.poly(
        &[(24.0, 104.0), (47.0, 78.0), (147.0, 78.0), (152.0, 104.0)],
        0xb83830,
    );
    for j in 0..9 {
        a.oval(52.0 + j as f32 * 11.0, 91.0, 2.4, 1.6, 0xe8b848);
    }
    // the Sultana, behind her fan
    a.poly(
        &[
            (134.0, 76.0),
            (134.0, 30.0),
            (142.0, 20.0),
            (160.0, 20.0),
            (168.0, 30.0),
            (168.0, 76.0),
        ],
        0xd8a030,
    );
    a.poly(
        &[
            (138.0, 74.0),
            (138.0, 32.0),
            (144.0, 25.0),
            (158.0, 25.0),
            (164.0, 32.0),
            (164.0, 74.0),
        ],
        0x7c2030,
    );
    a.one(151.0, 78.0, 48.0, 0.0, 0x1c6c5c, 0x34a088, 0x1c1210, -1.0);
    a.poly(
        &[
            (143.0, 34.0),
            (159.0, 34.0),
            (156.0, 24.0),
            (151.0, 20.0),
            (146.0, 24.0),
        ],
        0xf0e8d0,
    );
    a.oval(151.0, 25.0, 2.2, 2.6, 0xc83040);
    for j in 0..7 {
        let t = -1.35 + j as f32 * 0.4;
        a.line(
            (143.0, 50.0),
            (143.0 + t.sin() * 13.0, 50.0 - t.cos() * 13.0),
            3.0,
            [0xe8c860, 0xc85028][j % 2],
        );
    }
    // the nine dishes
    for j in 0..9 {
        let x = 42.0 + j as f32 * 10.4;
        let y = 97.0 - (j as f32 - 4.0).abs() * 0.6;
        a.oval(x, y, 4.8, 2.4, 0x4c6c8c);
        a.oval(
            x,
            y - 1.4,
            3.4,
            2.0,
            [0xf8f8f4, 0xc8c8c8, 0xf0c0b8, 0xe8e8f0][j % 4],
        );
    }
    // and she
    let (c, l) = (0xb88850, 0xd8ac70);
    a.poly(
        &[
            (30.0, 62.0),
            (36.0, 48.0),
            (46.0, 40.0),
            (54.0, 32.0),
            (62.0, 40.0),
            (72.0, 46.0),
            (78.0, 58.0),
            (72.0, 68.0),
            (36.0, 69.0),
        ],
        c,
    );
    a.poly(
        &[
            (37.0, 50.0),
            (46.0, 42.0),
            (54.0, 34.0),
            (61.0, 42.0),
            (54.0, 52.0),
        ],
        l,
    );
    a.poly(
        &[
            (40.0, 45.0),
            (54.0, 36.0),
            (67.0, 45.0),
            (68.0, 62.0),
            (40.0, 62.0),
        ],
        0x2c5c8c,
    );
    for j in 0..3 {
        a.line(
            (41.0, 49.0 + j as f32 * 5.0),
            (67.0, 49.0 + j as f32 * 5.0),
            1.4,
            [0xe8b848, 0xc83c30, 0xf0e8d0][j],
        );
    }
    for (x, d) in [(37.0f32, 2.0f32), (44.0, -1.0), (68.0, 3.0), (74.0, -1.0)] {
        a.line((x, 64.0), (x + d, 80.0), 3.4, c);
        a.line((x + d, 80.0), (x + d + 1.0, 92.0), 2.4, c);
        a.oval(x + d + 2.0, 93.0, 3.4, 1.8, 0x8c6034);
    }
    camel_head(&mut a, 92.0, 38.0, 0.62, 1.0);
    a.poly(
        &[
            (72.0, 62.0),
            (84.0, 66.0),
            (90.0, 70.0),
            (96.0, 62.0),
            (86.0, 52.0),
            (76.0, 48.0),
        ],
        c,
    );
    a.oval(84.0, 35.0, 2.0, 2.0, 0xe8b848);
    a
}
