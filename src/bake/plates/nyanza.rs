//! What is held up in Nyanza's tales (`web/studio/plan.txt`): the birds of
//! soapstone and what each looks at, the tower without a door, and the court
//! that sits by night. The beasts are the game's own (`bake/wilds.rs`).
use super::super::wilds::{alone, row_of, LYING, POSES, VG_ACACIA, VG_TOWER, V_BIRD};
use super::*;

/// Lay one of the wilds' own pictures down, its feet at (x, y); `dim` as of
/// night, toward the colour given.
struct Stamp {
    great: bool,
    k: usize,
}
fn beast(kind: &str, pose: usize) -> Stamp {
    Stamp {
        great: false,
        k: row_of(kind).unwrap_or(0) * POSES + pose,
    }
}
impl Art {
    #[allow(clippy::too_many_arguments)]
    fn stamp(&mut self, s: &Stamp, x: f32, y: f32, size: f32, flip: bool, dim: (u32, f32)) {
        let (a, (ax, ay)) = alone(s.great, s.k);
        let (w, h) = (a.fw as f32 * size, a.fh as f32 * size);
        let shade = rgb(dim.0);
        for py in 0..h as i32 {
            for px in 0..w as i32 {
                // as much of the picture as falls on this pixel
                let n = (1.0 / size).ceil().max(1.0) as i32;
                let (mut c, mut got) = ([0.0f32; 3], 0);
                for q in 0..n * n {
                    let u = (px as f32 + ((q % n) as f32 + 0.5) / n as f32) / size;
                    let v = (py as f32 + ((q / n) as f32 + 0.5) / n as f32) / size;
                    let (u, v) = (u as usize, v as usize);
                    if u >= a.fw || v >= a.fh {
                        continue;
                    }
                    let j = (v * a.w + u) * 4;
                    if a.rgba[j + 3] > 100 {
                        got += 1;
                        for (c, p) in c.iter_mut().zip(&a.rgba[j..j + 3]) {
                            *c += *p as f32;
                        }
                    }
                }
                if got * 2 < n * n {
                    continue;
                }
                let c = mix(c.map(|v| v / got as f32), shade, dim.1);
                let dx = px as f32 - ax * size;
                let dx = if flip { -dx } else { dx };
                if let Some(p) = self.at((x + dx) as i32, (y - ay * size) as i32 + py) {
                    *p = c;
                }
            }
        }
    }
    fn grass(&mut self, y0: f32, n: i32, seed: u32, cols: [u32; 3]) {
        for k in 0..n {
            let x = hash(k, 1, seed) * W as f32;
            let y = y0 + hash(k, 2, seed) * (H as f32 - y0);
            let h = 2.0 + (y - y0) * 0.09;
            self.line(
                (x, y),
                (x + hash(k, 3, seed) * 2.0 - 1.0, y - h),
                1.0,
                cols[k as usize % 3],
            );
        }
    }
}

/// `bird:1n`: which of the six, and which way it has been turned.
pub(super) fn bird_of(w: &str) -> Option<(usize, usize)> {
    let b = w.as_bytes();
    let d = b"nesw".iter().position(|c| Some(c) == b.get(1))?;
    (b.len() == 2 && (b'1'..=b'6').contains(&b[0])).then(|| ((b[0] - b'1') as usize, d))
}
/// One of the birds upon its pillar, and what it has before it.
pub(super) fn bird((n, d): (usize, usize)) -> Art {
    let mut a = match d {
        // the sand, that people come over
        0 => {
            let mut a = Art::new(0xe8a868, 0xf8d8a0);
            a.oval(136.0, 26.0, 8.0, 8.0, 0xfff4d0);
            a.glow(136.0, 26.0, 40.0, 0xffe8b0, 0.6);
            a.hills(56.0, 9.0, 40.0, 141, 0xd89c58, 0xb87c40);
            a.hills(74.0, 7.0, 52.0, 142, 0xe8b46c, 0xc88c48);
            for j in 0..5 {
                let x = 92.0 + j as f32 * 15.0;
                a.oval(x + 4.0, 57.0, 4.0, 1.8, 0x7c4c2c);
                a.oval(x + 4.0, 54.6, 1.8, 2.0, 0x7c4c2c);
                a.line((x + 8.0, 57.0), (x + 10.0, 52.0), 1.0, 0x5c3420);
                a.line((x + 10.0, 52.0), (x + 12.0, 52.6), 1.0, 0x5c3420);
                a.line((x + 1.0, 57.0), (x + 1.0, 63.0), 1.0, 0x5c3420);
                a.line((x + 7.0, 57.0), (x + 7.0, 63.0), 1.0, 0x5c3420);
            }
            a
        }
        // the trees, and the moon getting up out of them
        1 => {
            let mut a = Art::new(0x182448, 0x4c5078);
            a.stars(40, 50.0, 143);
            a.oval(126.0, 44.0, 15.0, 15.0, 0xf8e8b8);
            a.glow(126.0, 44.0, 56.0, 0xc8b898, 0.6);
            for (x, y, r) in [(120.0, 40.0, 3.0), (131.0, 47.0, 4.0), (124.0, 51.0, 2.0)] {
                a.oval(x, y, r, r * 0.8, 0xe0cc98);
            }
            for j in 0..26 {
                let x = j as f32 * 7.4 - 4.0;
                let r = 9.0 + hash(j, 1, 144) * 7.0;
                a.oval(x, 68.0 - hash(j, 2, 144) * 6.0, r, r, 0x142c28);
            }
            for j in 0..34 {
                let x = j as f32 * 5.6 - 4.0;
                a.oval(
                    x,
                    82.0 - hash(j, 3, 144) * 7.0,
                    8.0,
                    7.0,
                    [0x1c3c30, 0x24483a][j as usize % 2],
                );
            }
            a.rect(0.0, 82.0, 176.0, 22.0, 0x182c28);
            a
        }
        // the grass, and the rain walking over it
        2 => {
            let mut a = Art::new(0x5c6880, 0xb8b0a0);
            for j in 0..11 {
                a.oval(
                    66.0 + j as f32 * 11.0,
                    18.0 + hash(j, 1, 145) * 10.0,
                    15.0,
                    8.0,
                    [0x3c4458, 0x4c566c, 0x444c62][j as usize % 3],
                );
            }
            for j in 0..56 {
                let x = 72.0 + hash(j, 2, 145) * 84.0;
                a.line((x, 26.0), (x - 9.0, 64.0), 1.0, 0x8c98a8);
            }
            a.hills(62.0, 2.0, 60.0, 146, 0xa89c48, 0x7c8434);
            a.stamp(
                &Stamp {
                    great: true,
                    k: VG_ACACIA,
                },
                148.0,
                74.0,
                0.26,
                false,
                (0x5c6048, 0.3),
            );
            a.grass(64.0, 260, 147, [0xc8b858, 0x9ca044, 0x70802c]);
            a
        }
        // the lake
        _ => {
            let mut a = Art::new(0xf0985c, 0xf8d090);
            a.hills(48.0, 5.0, 60.0, 148, 0x8c6c78, 0x7c5c6c);
            a.rect(0.0, 52.0, 176.0, 52.0, 0x4c7890);
            for j in 0..90 {
                let (x, y) = (hash(j, 1, 149) * 176.0, 53.0 + hash(j, 2, 149) * 50.0);
                a.line(
                    (x, y),
                    (x + 5.0 + y * 0.06, y),
                    1.0,
                    [0xf0b078, 0x6c98a8, 0x3c6480][j as usize % 3],
                );
            }
            a.oval(132.0, 47.0, 9.0, 9.0, 0xfff0c0);
            a.rect(118.0, 52.0, 30.0, 5.0, 0x4c7890);
            for j in 0..16 {
                a.line(
                    (124.0 + (j % 3) as f32, 54.0 + j as f32 * 3.0),
                    (140.0 - (j % 4) as f32, 54.0 + j as f32 * 3.0),
                    1.0,
                    0xf8d8a0,
                );
            }
            a.line((92.0, 66.0), (112.0, 66.0), 2.4, 0x3c2820);
            a.line((101.0, 65.0), (101.0, 58.0), 2.0, 0x3c2820);
            a.line((99.0, 60.0), (106.0, 70.0), 1.0, 0x3c2820);
            a
        }
    };
    match (n, d) {
        // the king's own door
        (4, 3) => {
            a.rect(94.0, 46.0, 62.0, 42.0, 0xb07848);
            a.poly(&[(82.0, 52.0), (125.0, 8.0), (168.0, 52.0)], 0xa08448);
            for j in 0..20 {
                let x = 84.0 + j as f32 * 4.3;
                a.line(
                    (125.0 + (x - 125.0) * 0.1, 11.0),
                    (x, 51.0),
                    1.0,
                    [0x7c6434, 0xc0a060][j % 2],
                );
            }
            a.poly(
                &[
                    (114.0, 88.0),
                    (114.0, 64.0),
                    (125.0, 57.0),
                    (136.0, 64.0),
                    (136.0, 88.0),
                ],
                0x2c1810,
            );
            a.rect(74.0, 88.0, 102.0, 16.0, 0x9c7444);
            a.one(125.0, 90.0, 24.0, 0.0, 0x9c2c28, 0xe0b040, 0x1c1210, -1.0);
        }
        // the tower
        (5, 2) => a.stamp(
            &Stamp {
                great: true,
                k: VG_TOWER,
            },
            122.0,
            98.0,
            0.6,
            false,
            (0x5c6048, 0.12),
        ),
        _ => {}
    }
    // the pillar
    let (dark, mid, lit) = (0x4c5848, 0x74846c, 0xa4b498);
    a.poly(
        &[(27.0, 104.0), (30.0, 70.0), (58.0, 70.0), (61.0, 104.0)],
        mid,
    );
    a.poly(
        &[(27.0, 104.0), (30.0, 70.0), (36.0, 70.0), (34.0, 104.0)],
        dark,
    );
    a.poly(
        &[(52.0, 104.0), (51.0, 70.0), (56.0, 70.0), (58.0, 104.0)],
        lit,
    );
    for j in 0..7 {
        let x = 32.0 + j as f32 * 4.0;
        a.line((x, 84.0), (x + 2.0, 79.0), 1.0, dark);
        a.line((x + 2.0, 79.0), (x + 4.0, 84.0), 1.0, lit);
    }
    a.rect(25.0, 67.0, 38.0, 5.0, mid);
    a.rect(25.0, 67.0, 38.0, 1.4, lit);
    // the bird: a tail, a body, folded wings
    a.poly(
        &[
            (24.0, 60.0),
            (34.0, 42.0),
            (42.0, 48.0),
            (30.0, 78.0),
            (22.0, 80.0),
        ],
        dark,
    );
    a.oval(43.0, 48.0, 13.0, 19.0, mid);
    a.oval(47.0, 45.0, 8.0, 14.0, lit);
    a.poly(
        &[
            (30.0, 36.0),
            (42.0, 34.0),
            (42.0, 56.0),
            (31.0, 70.0),
            (28.0, 56.0),
        ],
        dark,
    );
    for j in 0..4 {
        a.line(
            (32.0 + j as f32 * 2.4, 42.0),
            (30.0 + j as f32 * 2.6, 62.0),
            1.0,
            mid,
        );
    }
    a.rect(41.0, 62.0, 3.0, 6.0, dark);
    a.rect(48.0, 62.0, 3.0, 6.0, dark);
    let (hx, hy) = (48.0, 24.0);
    a.poly(
        &[(40.0, 40.0), (42.0, 22.0), (54.0, 22.0), (55.0, 40.0)],
        mid,
    );
    a.oval(hx, hy, 9.0, 8.4, mid);
    a.oval(hx + 1.6, hy - 1.6, 6.6, 5.6, lit);
    let eye = |a: &mut Art, x: f32, y: f32, r: f32| {
        a.oval(x, y, r, r, dark);
        a.dot(x + 0.4, y - 0.6, 0xf0f4e0);
    };
    match n {
        // a fish-eagle, and the fish
        0 => {
            a.poly(
                &[
                    (55.0, 19.0),
                    (66.0, 22.0),
                    (66.0, 29.0),
                    (62.0, 26.0),
                    (55.0, 28.0),
                ],
                dark,
            );
            eye(&mut a, 52.0, 22.0, 1.8);
            a.oval(50.0, 68.0, 11.0, 3.4, 0x90a48c);
            a.poly(&[(60.0, 68.0), (67.0, 64.0), (67.0, 72.0)], 0x90a48c);
            eye(&mut a, 43.0, 67.4, 1.0);
        }
        // a hornbill
        1 => {
            a.poly(
                &[
                    (54.0, 18.0),
                    (68.0, 18.0),
                    (82.0, 32.0),
                    (68.0, 28.0),
                    (55.0, 29.0),
                ],
                dark,
            );
            a.poly(
                &[
                    (52.0, 17.0),
                    (56.0, 11.0),
                    (68.0, 12.0),
                    (70.0, 18.0),
                    (56.0, 20.0),
                ],
                mid,
            );
            a.line((55.0, 24.0), (74.0, 26.0), 1.0, lit);
            eye(&mut a, 51.0, 22.0, 2.0);
        }
        // an owl: it has turned its face to us, as they do
        2 => {
            a.oval(48.0, 24.0, 12.0, 10.6, mid);
            a.poly(&[(37.0, 20.0), (37.0, 10.0), (44.0, 15.0)], mid);
            a.poly(&[(59.0, 20.0), (59.0, 10.0), (52.0, 15.0)], mid);
            for x in [43.0f32, 53.0] {
                a.oval(x, 23.0, 5.0, 5.0, lit);
                eye(&mut a, x, 23.0, 2.6);
            }
            a.poly(&[(46.4, 26.0), (49.6, 26.0), (48.0, 31.0)], dark);
        }
        // a crane, with its crown
        3 => {
            for j in 0..7 {
                let t = -0.9 + j as f32 * 0.26;
                a.line(
                    (46.0, 18.0),
                    (46.0 + t.sin() * 13.0, 18.0 - t.cos() * 13.0),
                    1.2,
                    [lit, dark][j % 2],
                );
            }
            a.poly(&[(55.0, 20.0), (73.0, 25.0), (55.0, 28.0)], dark);
            eye(&mut a, 51.0, 22.0, 1.8);
        }
        // a hawk who has lost an eye
        4 => {
            a.poly(
                &[
                    (55.0, 18.0),
                    (64.0, 21.0),
                    (65.0, 29.0),
                    (60.0, 26.0),
                    (55.0, 28.0),
                ],
                dark,
            );
            a.line((46.0, 17.0), (56.0, 20.0), 2.0, dark);
            a.line((49.0, 20.0), (54.0, 25.0), 1.2, dark);
            a.line((54.0, 20.0), (49.0, 25.0), 1.2, dark);
        }
        // and the small one, whose face nobody has made yet
        _ => {
            a.poly(&[(55.0, 21.0), (60.0, 24.0), (55.0, 27.0)], mid);
            a.oval(50.0, 23.0, 5.0, 4.6, 0xb4c4a8);
        }
    }
    a
}

/// They were hollow. The wind was only waiting until they all stood right.
pub(super) fn sing() -> Art {
    let mut a = Art::new(0x3c3468, 0xf09058);
    a.stars(26, 34.0, 151);
    a.glow(88.0, 84.0, 90.0, 0xf8a860, 0.6);
    for j in 0..34 {
        // the wall, and its stones
        let x = j as f32 * 5.4 - 3.0;
        for r in 0..5 {
            a.rect(
                x + (r % 2) as f32 * 2.6,
                66.0 + r as f32 * 4.6,
                5.0,
                4.2,
                [0x6c6058, 0x5c5048, 0x7c7064][((j * 7 + r * 5) % 3) as usize],
            );
        }
    }
    a.rect(0.0, 88.0, 176.0, 16.0, 0x7c5c3c);
    a.grass(88.0, 90, 152, [0xa88448, 0x8c6c3c, 0xc09c54]);
    a.stamp(
        &Stamp {
            great: true,
            k: VG_TOWER,
        },
        88.0,
        94.0,
        0.56,
        false,
        (0xc87848, 0.16),
    );
    // the place in it, about as high as a heart
    a.oval(89.0, 80.0, 4.6, 3.4, 0x1c1418);
    a.glow(89.0, 80.0, 22.0, 0xffd890, 0.9);
    for (j, (x, y)) in [
        (20.0f32, 98.0f32),
        (40.0, 94.0),
        (58.0, 100.0),
        (120.0, 100.0),
        (138.0, 94.0),
        (158.0, 98.0),
    ]
    .into_iter()
    .enumerate()
    {
        a.stamp(
            &Stamp {
                great: false,
                k: V_BIRD,
            },
            x,
            y,
            0.62,
            x > 88.0,
            (0x5c4068, 0.2),
        );
        // what comes out of them
        for q in 0..3 {
            let r = 6.0 + q as f32 * 5.0;
            let d = if x > 88.0 { -1.0 } else { 1.0 };
            for s in 0..9 {
                let t = -0.8 + s as f32 * 0.2;
                a.dot(
                    x + d * (6.0 + r * t.cos()),
                    y - 56.0 * 0.62 - 4.0 + r * t.sin() - j as f32 * 0.3,
                    [0xfff0c0, 0xf8d090, 0xd8a078][q],
                );
            }
        }
    }
    a
}

/// One for everybody who ever came; and room for one.
pub(super) fn gap() -> Art {
    let mut a = Art::new(0x5c5048, 0x7c6c5c);
    for r in 0..8 {
        for j in 0..9 {
            let (k, w) = ((r * 13 + j * 7) % 9, 21.0);
            let x = j as f32 * w - (r % 2) as f32 * 10.0 - 6.0;
            let y = r as f32 * 13.0;
            let c = [
                0x8c8070, 0x6c7468, 0x9c7c5c, 0x74685c, 0xa09480, 0x5c6470, 0x94604c, 0x7c7c78,
                0xb0a48c,
            ][k as usize];
            a.rect(x + 1.0, y + 1.0, w - 1.6, 11.6, c);
            a.line(
                (x + 2.0, y + 1.6),
                (x + w - 2.0, y + 1.6),
                1.0,
                mixed(c, 0xffffff, 0.3),
            );
            a.line(
                (x + 2.0, y + 12.0),
                (x + w - 2.0, y + 12.0),
                1.0,
                mixed(c, 0x000000, 0.35),
            );
            // each has a mark: a hand, a fish, a sun, a wave
            let (u, v) = (x + w * 0.5, y + 7.0);
            let m = mixed(c, 0x000000, 0.42);
            match (r * 5 + j * 3) % 6 {
                0 => {
                    a.oval(u, v, 2.4, 2.0, m);
                    for q in 0..4 {
                        a.line(
                            (u - 2.4 + q as f32 * 1.6, v),
                            (u - 3.0 + q as f32 * 2.0, v - 4.0),
                            1.0,
                            m,
                        );
                    }
                }
                1 => {
                    a.oval(u, v, 4.0, 1.8, m);
                    a.line((u + 3.0, v), (u + 6.0, v - 2.0), 1.0, m);
                    a.line((u + 3.0, v), (u + 6.0, v + 2.0), 1.0, m);
                }
                2 => {
                    a.oval(u, v, 2.0, 2.0, m);
                    for q in 0..6 {
                        let t = q as f32 / 6.0 * TAU;
                        a.line(
                            (u + t.cos() * 3.0, v + t.sin() * 3.0),
                            (u + t.cos() * 4.6, v + t.sin() * 4.6),
                            1.0,
                            m,
                        );
                    }
                }
                3 => {
                    for q in 0..3 {
                        a.line(
                            (u - 5.0 + q as f32 * 3.4, v + 1.0),
                            (u - 3.4 + q as f32 * 3.4, v - 1.6),
                            1.0,
                            m,
                        );
                        a.line(
                            (u - 3.4 + q as f32 * 3.4, v - 1.6),
                            (u - 1.6 + q as f32 * 3.4, v + 1.0),
                            1.0,
                            m,
                        );
                    }
                }
                4 => a.line((u, v - 3.0), (u, v + 3.0), 1.4, m),
                _ => {}
            }
        }
    }
    a.rect(77.0, 52.0, 23.0, 14.0, 0x140e10);
    a.glow(88.0, 58.0, 60.0, 0xffd088, 0.5);
    a.rect(79.0, 54.0, 19.0, 11.0, 0x201418);
    // the hand, and what is in it
    a.poly(
        &[
            (118.0, 104.0),
            (112.0, 84.0),
            (120.0, 76.0),
            (134.0, 78.0),
            (150.0, 104.0),
        ],
        0xa86c44,
    );
    a.poly(
        &[(126.0, 104.0), (120.0, 84.0), (132.0, 80.0), (150.0, 104.0)],
        0xc88c5c,
    );
    a.rect(98.0, 66.0, 20.0, 12.0, 0x9ca8b0);
    a.rect(98.0, 66.0, 20.0, 2.0, 0xd0d8dc);
    a.rect(98.0, 76.0, 20.0, 2.0, 0x68747c);
    for q in 0..4 {
        let y = 69.0 + q as f32 * 3.4;
        a.line((122.0, y + 8.0), (109.0 + q as f32, y), 3.0, 0xb87c50);
        a.oval(109.0 + q as f32, y, 1.4, 1.4, 0xe8b088);
    }
    a.line((116.0, 86.0), (106.0, 79.0), 3.4, 0xb87c50);
    a
}

/// The court sits by night, upon the grass.
pub(super) fn court() -> Art {
    let mut a = Art::new(0x101838, 0x34406c);
    a.stars(70, 56.0, 161);
    a.oval(88.0, 20.0, 12.0, 12.0, 0xf4f0d8);
    a.glow(88.0, 20.0, 70.0, 0x8c9cc8, 0.7);
    a.hills(56.0, 3.0, 70.0, 162, 0x28345c, 0x202c50);
    a.rect(0.0, 60.0, 176.0, 44.0, 0x2c3c48);
    a.stamp(
        &Stamp {
            great: true,
            k: VG_ACACIA,
        },
        16.0,
        72.0,
        0.4,
        false,
        (0x182040, 0.62),
    );
    a.stamp(
        &Stamp {
            great: true,
            k: VG_ACACIA + 1,
        },
        166.0,
        66.0,
        0.3,
        true,
        (0x182040, 0.66),
    );
    a.grass(60.0, 190, 163, [0x4c6068, 0x3c5058, 0x6c7c78]);
    let night = (0x24305c, 0.34);
    a.stamp(&beast("tembo", 0), 88.0, 78.0, 0.78, false, night);
    a.stamp(&beast("giraffe", 0), 44.0, 78.0, 0.74, false, night);
    a.stamp(&beast("gorilla", 0), 124.0, 80.0, 0.5, true, night);
    a.stamp(&beast("zebra", 0), 146.0, 90.0, 0.58, true, night);
    a.stamp(&beast("hippo", 0), 26.0, 96.0, 0.6, false, night);
    a.stamp(
        &beast("lion", LYING),
        90.0,
        98.0,
        0.62,
        false,
        (0x24305c, 0.12),
    );
    for (x, y) in [(142.0, 102.0), (160.0, 103.0)] {
        a.stamp(&beast("impala", 4), x, y, 0.4, x > 150.0, night);
    }
    a
}

/// He comes for it when the lamps are out.
pub(super) fn porridge() -> Art {
    let mut a = Art::new(0x141c38, 0x283454);
    a.stars(40, 40.0, 171);
    // the hut, its thatch, and the light at the back door
    a.poly(
        &[(0.0, 104.0), (0.0, 44.0), (92.0, 44.0), (96.0, 104.0)],
        0x8c5c38,
    );
    a.poly(
        &[(0.0, 8.0), (46.0, 2.0), (108.0, 50.0), (0.0, 54.0)],
        0x9c8048,
    );
    for j in 0..26 {
        let x = j as f32 * 4.2;
        a.line((x * 0.44, 6.0), (x, 52.0), 1.0, [0x7c6034, 0xb89858][j % 2]);
    }
    a.poly(
        &[
            (54.0, 98.0),
            (54.0, 62.0),
            (60.0, 56.0),
            (72.0, 56.0),
            (78.0, 62.0),
            (78.0, 98.0),
        ],
        0xf8c868,
    );
    a.glow(66.0, 80.0, 66.0, 0xf0a048, 0.8);
    a.rect(0.0, 96.0, 176.0, 8.0, 0x4c3c2c);
    a.poly(
        &[(54.0, 98.0), (78.0, 98.0), (112.0, 104.0), (50.0, 104.0)],
        0xb8843c,
    );
    a.one(66.0, 98.0, 36.0, 0.0, 0x7c2c58, 0xb84c7c, 0xe8e0d0, 1.0);
    a.stamp(&beast("lion", 0), 124.0, 100.0, 0.86, true, (0x5c3c28, 0.1));
    // the bowl
    a.oval(96.0, 97.0, 10.0, 4.4, 0x3c2418);
    a.oval(96.0, 95.6, 8.6, 3.0, 0xf4ead0);
    for j in 0..3 {
        for q in 0..7 {
            let y = 88.0 - q as f32 * 2.6;
            a.dot(
                92.0 + j as f32 * 4.0 + (q as f32 * 0.9 + j as f32).sin() * 1.6,
                y,
                0xc8b8a0,
            );
        }
    }
    a
}

fn cow(a: &mut Art, x: f32, y: f32, s: f32, c: u32) {
    let (lit, dark) = (mixed(c, 0xffffff, 0.4), mixed(c, 0x34281c, 0.5));
    let p = |u: f32, v: f32| (x + u * s, y + v * s);
    for (u, o) in [(-9.0, dark), (8.0, dark), (-6.0, c), (5.0, c)] {
        a.line(p(u, -10.0), p(u + 0.6, 0.0), 2.4 * s, o);
    }
    a.poly(
        &[
            p(-12.0, -20.0),
            p(-4.0, -19.0),
            p(3.0, -23.0),
            p(9.0, -21.0),
            p(12.0, -14.0),
            p(8.0, -8.0),
            p(-10.0, -9.0),
            p(-13.0, -14.0),
        ],
        c,
    );
    a.poly(
        &[
            p(-12.0, -20.0),
            p(-4.0, -19.0),
            p(3.0, -23.0),
            p(9.0, -21.0),
            p(8.0, -17.0),
            p(-11.0, -16.0),
        ],
        lit,
    );
    a.line(p(-12.0, -19.0), p(-15.0, -7.0), 1.2 * s, dark);
    a.poly(
        &[
            p(8.0, -20.0),
            p(14.0, -25.0),
            p(21.0, -20.0),
            p(20.0, -17.0),
            p(12.0, -15.0),
        ],
        c,
    );
    // horns like a new moon; and a calf has none yet
    if s > 0.6 {
        for q in 0..14 {
            let t = q as f32 / 13.0;
            for d in [-1.0f32, 1.0] {
                let b = p(
                    14.0 + d * (0.6 + (t * 2.3).sin() * 5.4),
                    -23.6 - (1.0 - (t * 1.7).cos()) * 6.6,
                );
                a.oval(b.0, b.1, 0.9 * s, 0.9 * s, 0x6c5c4c);
            }
        }
    }
    let e = p(16.0, -21.0);
    a.dot(e.0, e.1, 0x1c1410);
}
/// Seven, and seven, by the edge of the lake.
pub(super) fn seven() -> Art {
    let mut a = Art::new(0xf0a880, 0xfce0b0);
    a.oval(146.0, 40.0, 11.0, 11.0, 0xfff8dc);
    a.glow(146.0, 40.0, 60.0, 0xffe8b0, 0.7);
    a.hills(46.0, 5.0, 60.0, 181, 0xb08890, 0x94707c);
    a.rect(0.0, 50.0, 176.0, 30.0, 0x7ca8b0);
    for j in 0..70 {
        let (x, y) = (hash(j, 1, 182) * 176.0, 51.0 + hash(j, 2, 182) * 28.0);
        a.line(
            (x, y),
            (x + 7.0, y),
            1.0,
            [0xfce0b0, 0x5c8c9c, 0xf0b890][j as usize % 3],
        );
    }
    a.hills(78.0, 2.0, 50.0, 183, 0xc8a860, 0xa07c3c);
    a.rect(0.0, 84.0, 176.0, 20.0, 0xb89450);
    a.grass(82.0, 160, 184, [0xd8bc68, 0x9c8c3c, 0xe8d080]);
    for j in 0..7 {
        let x = 12.0 + j as f32 * 23.0;
        let up = (j % 2) as f32 * 3.0;
        cow(&mut a, x, 92.0 + up, 0.86, [0xf0e8dc, 0xe4d8c8][j % 2]);
        cow(
            &mut a,
            x - 7.0,
            98.0 + up * 0.6,
            0.44,
            [0xf8f0e4, 0xd8a878][j % 2],
        );
    }
    a
}
