//! The great portraits: those who move the world, painted in code. Each is
//! laid on large, as in oils (shapes, soft lights and darks, strokes of a
//! brush), and then taken down to pixels: a small palette of its own, the
//! steps between broken with an ordered dither.
//!
//! Shown at the head of a window (`WinJ::plate`, id `portrait:<name>`).
use std::f32::consts::{PI, TAU};

/// a portrait's size; and how much larger it is laid on
pub const PW: usize = 150;
pub const PH: usize = 186;
const S: usize = 3;
const BW: usize = PW * S;
const BH: usize = PH * S;

type C = [f32; 3];
type V = (f32, f32);
fn c(h: u32) -> C {
    [
        (h >> 16 & 255) as f32,
        (h >> 8 & 255) as f32,
        (h & 255) as f32,
    ]
}
fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn noise(x: f32, y: f32) -> f32 {
    let q = (x * 12.9898 + y * 78.233).sin() * 43758.547;
    q - q.floor()
}
/// A line drawn through the points, round at the corners.
fn curve(v: &[V], closed: bool) -> Vec<V> {
    let n = v.len() as i32;
    let at = |k: i32| {
        if closed {
            v[k.rem_euclid(n) as usize]
        } else {
            v[k.clamp(0, n - 1) as usize]
        }
    };
    let mut out = vec![];
    for k in 0..if closed { n } else { n - 1 } {
        let (a, b, d, e) = (at(k - 1), at(k), at(k + 1), at(k + 2));
        for j in 0..10 {
            let t = j as f32 / 10.0;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, d.0, e.0), f(a.1, b.1, d.1, e.1)));
        }
    }
    if !closed {
        out.push(v[v.len() - 1]);
    }
    out
}
/// The place that points take up, and so much about it.
fn about(v: &[V], by: f32) -> (f32, f32, f32, f32) {
    v.iter()
        .fold((1e9, 1e9, -1e9, -1e9), |a: (f32, f32, f32, f32), p| {
            (
                a.0.min(p.0 - by),
                a.1.min(p.1 - by),
                a.2.max(p.0 + by),
                a.3.max(p.1 + by),
            )
        })
}
/// The other side of a face: about x = 0, back from the last point.
fn whole(half: &[V]) -> Vec<V> {
    let mut v = half.to_vec();
    v.extend(
        half.iter()
            .rev()
            .filter(|p| p.0.abs() > 0.01)
            .map(|p| (-p.0, p.1)),
    );
    v
}

/// the top of the neck
const NAPE: f32 = 34.0;
/// A head's own measure: how long it is below the eyes, how wide, how wide
/// at the jaw; and how far it is turned.
#[derive(Clone, Copy)]
struct Bones {
    long: f32,
    wide: f32,
    jaw: f32,
    turn: f32,
}
impl Bones {
    const R: f32 = 27.0;
    fn across(&self, y: f32) -> f32 {
        self.wide * (1.0 + (self.jaw - 1.0) * ease(6.0, 32.0, y))
    }
    fn put(&self, (x, y): V) -> V {
        let t = self.turn / (Self::R * Self::R);
        let u = if x.abs() < Self::R {
            x + self.turn - t * x * x
        } else {
            x
        };
        (
            u * self.across(y),
            if y > 2.0 {
                2.0 + (y - 2.0) * self.long
            } else {
                y
            },
        )
    }
    fn take(&self, (x, y): V) -> V {
        let y = if y > 2.0 {
            2.0 + (y - 2.0) / self.long
        } else {
            y
        };
        let u = x / self.across(y);
        let t = self.turn / (Self::R * Self::R);
        if t.abs() < 1e-6 || u.abs() >= Self::R {
            return (u, y);
        }
        let q = (1.0 - 4.0 * t * (u - self.turn)).max(0.0);
        ((1.0 - q.sqrt()) / (2.0 * t), y)
    }
}
struct Paint {
    px: Vec<C>,
    /// what may be painted on just now
    mask: Option<Vec<bool>>,
    /// where the middle of the face is, and how the head is held: turned by
    /// so much about the top of the neck
    at: V,
    tilt: f32,
    /// how near one stands
    zoom: f32,
    /// the bones of the head, while it is the head that is painted
    bones: Option<Bones>,
}
impl Paint {
    fn new(back: impl Fn(f32, f32) -> C) -> Paint {
        let mut px = Vec::with_capacity(BW * BH);
        for y in 0..BH {
            for x in 0..BW {
                px.push(back(x as f32 / S as f32, y as f32 / S as f32));
            }
        }
        Paint {
            px,
            mask: None,
            at: (0.0, 0.0),
            tilt: 0.0,
            zoom: 1.0,
            bones: None,
        }
    }
    /// From the head's own places to the picture's, and back.
    fn out(&self, q: V) -> V {
        let (x, y) = self.bones.map_or(q, |b| b.put(q));
        let (s, c) = self.tilt.sin_cos();
        let y = y - NAPE;
        (
            (x * c - y * s) * self.zoom + self.at.0,
            (x * s + y * c + NAPE) * self.zoom + self.at.1,
        )
    }
    fn back(&self, (x, y): V) -> V {
        let (s, c) = self.tilt.sin_cos();
        let (x, y) = (
            (x - self.at.0) / self.zoom,
            (y - self.at.1) / self.zoom - NAPE,
        );
        let q = (x * c + y * s, y * c - x * s + NAPE);
        self.bones.map_or(q, |b| b.take(q))
    }
    /// The pixels that a place takes in: from, and up to.
    fn span(&self, (x0, y0, x1, y1): (f32, f32, f32, f32)) -> (usize, usize, usize, usize) {
        let s = S as f32;
        let q = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|q| self.out(q));
        let (mut a, mut b) = (q[0], q[0]);
        for p in q {
            a = (a.0.min(p.0), a.1.min(p.1));
            b = (b.0.max(p.0), b.1.max(p.1));
        }
        let lo = |v: f32, m: usize| ((v * s).floor().max(0.0) as usize).min(m);
        (
            lo(a.0, BW),
            lo(a.1, BH),
            lo(b.0 + 1.0, BW),
            lo(b.1 + 1.0, BH),
        )
    }
    fn at_px(&self, x: usize, y: usize) -> V {
        self.back(((x as f32 + 0.5) / S as f32, (y as f32 + 0.5) / S as f32))
    }
    fn each(&mut self, r: (f32, f32, f32, f32), f: impl Fn(f32, f32, C) -> C) {
        let (x0, y0, x1, y1) = self.span(r);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * BW + x;
                if self.mask.as_ref().is_some_and(|m| !m[i]) {
                    continue;
                }
                let p = self.at_px(x, y);
                self.px[i] = f(p.0, p.1, self.px[i]);
            }
        }
    }
    fn inside(&self, v: &[V]) -> Vec<bool> {
        let mut m = vec![false; BW * BH];
        let v: Vec<V> = v.iter().map(|&q| self.out(q)).collect();
        let s = S as f32;
        let (top, low) = v
            .iter()
            .fold((1e9f32, -1e9f32), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let row = |y: f32| ((y * s).max(0.0) as usize).min(BH);
        for y in row(top)..row(low + 1.0) {
            let yy = (y as f32 + 0.5) / s;
            let mut cut: Vec<f32> = vec![];
            for k in 0..v.len() {
                let (a, b) = (v[k], v[(k + 1) % v.len()]);
                if (a.1 > yy) != (b.1 > yy) {
                    cut.push(a.0 + (yy - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            cut.sort_by(f32::total_cmp);
            for w in cut.chunks(2) {
                if let [a, b] = *w {
                    let lo = ((a * s).round().max(0.0) as usize).min(BW);
                    let hi = ((b * s).round().max(0.0) as usize).min(BW);
                    m[y * BW + lo..y * BW + hi].fill(true);
                }
            }
        }
        m
    }
    /// A shape of one stuff, its colour by the place.
    fn fill(&mut self, v: &[V], col: impl Fn(f32, f32) -> C) {
        let m = self.inside(v);
        let was = self.mask.clone();
        self.mask = Some(match &was {
            Some(w) => m.iter().zip(w).map(|(a, b)| *a && *b).collect(),
            None => m,
        });
        self.each(about(v, 1.0), |x, y, _| col(x, y));
        self.mask = was;
    }
    /// And with more painted on it, that does not go over its edge.
    fn on(&mut self, v: &[V], col: impl Fn(f32, f32) -> C, f: impl FnOnce(&mut Paint)) {
        self.fill(v, col);
        self.within(v, f);
    }
    fn within(&mut self, v: &[V], f: impl FnOnce(&mut Paint)) {
        let m = self.inside(v);
        let was = self.mask.take();
        self.mask = Some(match &was {
            Some(w) => m.iter().zip(w).map(|(a, b)| *a && *b).collect(),
            None => m,
        });
        f(self);
        self.mask = was;
    }
    /// A soft touch: an oval that fades out to its edge.
    fn soft(&mut self, x: f32, y: f32, rx: f32, ry: f32, turn: f32, col: u32, k: f32) {
        let col = c(col);
        let (sn, cs) = turn.sin_cos();
        let r = rx.max(ry);
        self.each((x - r, y - r, x + r, y + r), |px, py, was| {
            let (dx, dy) = (px - x, py - y);
            let d = ((dx * cs + dy * sn) / rx).hypot((dy * cs - dx * sn) / ry);
            if d >= 1.0 {
                return was;
            }
            let f = 1.0 - d * d;
            mix(was, col, f * f * k)
        });
    }
    /// A line drawn with the side of a thumb.
    fn smudge(&mut self, v: &[V], r: impl Fn(f32) -> f32, col: u32, k: f32) {
        let v = curve(v, false);
        for (j, q) in v.iter().enumerate().step_by(3) {
            let r = r(j as f32 / v.len() as f32).max(0.3);
            self.soft(q.0, q.1, r, r, 0.0, col, k);
        }
    }
    /// Pushed about while the paint is wet: each (x, y, how far it reaches,
    /// moved by, and made wider and taller by).
    fn push(&mut self, v: &[(f32, f32, f32, f32, f32, f32, f32)]) {
        for &(x, y, r, dx, dy, kx, ky) in v {
            let was = self.px.clone();
            let (cx, cy) = (x * 1.16 - 12.5, y * 1.16 - 9.0);
            let r = r * 1.16;
            let lim = |v: f32, m: usize| ((v * S as f32).max(0.0) as usize).min(m);
            for py in lim(cy - r, BH)..lim(cy + r + 1.0, BH) {
                for px in lim(cx - r, BW)..lim(cx + r + 1.0, BW) {
                    let (u, w) = ((px as f32 + 0.5) / S as f32, (py as f32 + 0.5) / S as f32);
                    let d = ((u - cx).hypot(w - cy) / r).min(1.0);
                    if d >= 1.0 {
                        continue;
                    }
                    let f = (1.0 - d * d).powi(2);
                    let sx = cx + (u - cx) / (1.0 + (kx - 1.0) * f) - dx * 1.16 * f;
                    let sy = cy + (w - cy) / (1.0 + (ky - 1.0) * f) - dy * 1.16 * f;
                    let (gx, gy) = (
                        (sx * S as f32 - 0.5).clamp(0.0, BW as f32 - 1.01),
                        (sy * S as f32 - 0.5).clamp(0.0, BH as f32 - 1.01),
                    );
                    let (ix, iy) = (gx as usize, gy as usize);
                    let (fx, fy) = (gx.fract(), gy.fract());
                    let g = |a: usize, b: usize| was[(iy + b) * BW + ix + a];
                    self.px[py * BW + px] =
                        mix(mix(g(0, 0), g(1, 0), fx), mix(g(0, 1), g(1, 1), fx), fy);
                }
            }
        }
    }
    /// Larger or smaller by `k`, about (x, y).
    fn about(&mut self, (x, y): V, k: f32) {
        let z = self.zoom * k;
        self.at = (
            self.at.0 + x * (self.zoom - z),
            self.at.1 + y * (self.zoom - z),
        );
        self.zoom = z;
    }
    /// Light laid over what is there.
    fn glow(&mut self, x: f32, y: f32, r: f32, col: u32, k: f32) {
        let col = c(col);
        self.each((x - r, y - r, x + r, y + r), |px, py, was| {
            let d = (px - x).hypot(py - y) / r;
            let f = (1.0 - d).max(0.0).powi(2) * k;
            [
                (was[0] + col[0] * f).min(255.0),
                (was[1] + col[1] * f).min(255.0),
                (was[2] + col[2] * f).min(255.0),
            ]
        });
    }
    /// A stroke along a line, thick by how far along it is.
    fn stroke(&mut self, v: &[V], wide: impl Fn(f32) -> f32, col: u32, k: f32) {
        let v = curve(v, false);
        let n = v.len() - 1;
        let most = (0..=n)
            .map(|j| wide(j as f32 / n as f32))
            .fold(0.0, f32::max)
            + 0.5;
        // (piece by piece, each only where it is: a hair is long, and thin)
        let all = self.span(about(&v, most));
        let wd = all.2 - all.0;
        let mut cover = vec![0.0f32; wd * (all.3 - all.1)];
        for j in 0..n {
            let (a, b) = (v[j], v[j + 1]);
            let d = (b.0 - a.0, b.1 - a.1);
            let l = (d.0 * d.0 + d.1 * d.1).max(1e-6);
            let (x0, y0, x1, y1) = self.span(about(&[a, b], most));
            for py in y0..y1 {
                for px in x0..x1 {
                    let (x, y) = self.at_px(px, py);
                    let u = (((x - a.0) * d.0 + (y - a.1) * d.1) / l).clamp(0.0, 1.0);
                    let far = (x - a.0 - d.0 * u).hypot(y - a.1 - d.1 * u);
                    let w = wide((j as f32 + u) / n as f32) * 0.5;
                    let q = &mut cover[(py - all.1) * wd + px - all.0];
                    *q = q.max(((w - far) * 3.0 + 0.5).clamp(0.0, 1.0));
                }
            }
        }
        let col = c(col);
        for y in all.1..all.3 {
            for x in all.0..all.2 {
                let i = y * BW + x;
                let q = cover[(y - all.1) * wd + x - all.0];
                if q > 0.0 && self.mask.as_ref().is_none_or(|m| m[i]) {
                    self.px[i] = mix(self.px[i], col, q * k);
                }
            }
        }
    }
    /// A round thing of metal or stone, lit from the upper left.
    fn bead(&mut self, x: f32, y: f32, r: f32, dark: u32, mid: u32, lit: u32) {
        let (d, m, l) = (c(dark), c(mid), c(lit));
        self.each((x - r, y - r, x + r, y + r), |px, py, was| {
            let (dx, dy) = ((px - x) / r, (py - y) / r);
            let q = dx * dx + dy * dy;
            if q >= 1.0 {
                return was;
            }
            let z = (1.0 - q).sqrt();
            let n = -0.5 * dx - 0.6 * dy + 0.62 * z;
            let col = if n < 0.35 {
                mix(d, m, ease(-0.4, 0.35, n))
            } else {
                mix(m, l, ease(0.45, 0.95, n))
            };
            mix(was, col, ((1.0 - q.sqrt()) * r * 4.0).clamp(0.0, 1.0))
        });
    }
    fn gold(&mut self, x: f32, y: f32, r: f32) {
        self.bead(x, y, r, 0x6a3c10, 0xd09030, 0xfff0b0);
    }
    fn pearl(&mut self, x: f32, y: f32, r: f32) {
        self.bead(x, y, r, 0x8a7a80, 0xe8dcd4, 0xffffff);
    }
    fn chain(&mut self, v: &[V], step: f32, f: impl Fn(&mut Paint, V, usize)) {
        let v = curve(v, false);
        let (mut gone, mut n) = (0.0, 0);
        for w in v.windows(2) {
            gone += (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
            if gone >= step {
                gone -= step;
                f(self, w[1], n);
                n += 1;
            }
        }
    }

    /// Down to pixels, in `n` colours of its own.
    fn done(self, n: usize) -> Vec<u8> {
        self.finish(n, 9.0, 1)
    }
    fn finish(self, n: usize, grain: f32, block: usize) -> Vec<u8> {
        let mut small: Vec<C> = Vec::with_capacity(PW * PH);
        for y in 0..PH {
            for x in 0..PW {
                let mut s = [0.0f32; 3];
                for j in 0..S {
                    for i in 0..S {
                        let p = self.px[(y * S + j) * BW + x * S + i];
                        for k in 0..3 {
                            s[k] += p[k];
                        }
                    }
                }
                small.push(s.map(|v| v / (S * S) as f32));
            }
        }
        // (a little sharper: the edges of small things matter most)
        let was = small.clone();
        for y in 1..PH - 1 {
            for x in 1..PW - 1 {
                let i = y * PW + x;
                for k in 0..3 {
                    let m = (was[i - 1][k] + was[i + 1][k] + was[i - PW][k] + was[i + PW][k]) / 4.0;
                    small[i][k] = (was[i][k] + 0.55 * (was[i][k] - m)).clamp(0.0, 255.0);
                }
            }
        }
        let pal = palette(&small, n);
        const BAYER: [f32; 16] = [
            0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
        ];
        let mut out = Vec::with_capacity(PW * PH * 4);
        for (i, p) in small.iter().enumerate() {
            let (x, y) = (i % PW / block, i / PW / block);
            let d =
                (BAYER[(y % 4) * 4 + x % 4] / 15.0 - 0.5) * if block > 1 { 15.0 } else { grain };
            let q = p.map(|v| v + d);
            let near = pal
                .iter()
                .min_by(|a, b| far(&q, a).total_cmp(&far(&q, b)))
                .unwrap();
            out.extend(near.map(|v| v.round().clamp(0.0, 255.0) as u8));
            out.push(255);
        }
        out
    }
}
fn far(a: &C, b: &C) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    0.3 * d[0] * d[0] + 0.5 * d[1] * d[1] + 0.2 * d[2] * d[2]
}
/// The colours that serve a picture best: boxes split at the middle, and
/// then settled a few times.
fn palette(px: &[C], n: usize) -> Vec<C> {
    let mut boxes = vec![px.iter().step_by(3).copied().collect::<Vec<C>>()];
    while boxes.len() < n {
        let wide = |b: &Vec<C>| {
            (0..3)
                .map(|k| {
                    let (lo, hi) = b
                        .iter()
                        .fold((255.0f32, 0.0f32), |a, p| (a.0.min(p[k]), a.1.max(p[k])));
                    ((hi - lo) * [0.55, 0.7, 0.45][k], k)
                })
                .fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a })
        };
        let (i, (_, k)) = (boxes.iter().enumerate())
            .map(|(i, b)| (i, wide(b)))
            .max_by(|a, b| {
                let v = |x: &(usize, (f32, usize))| x.1 .0 * (boxes[x.0].len() as f32).powf(0.3);
                v(a).total_cmp(&v(b))
            })
            .unwrap();
        let mut b = boxes.swap_remove(i);
        b.sort_by(|p, q| p[k].total_cmp(&q[k]));
        let half = b.split_off(b.len() / 2);
        if b.is_empty() {
            boxes.push(half);
            break;
        }
        boxes.extend([b, half]);
    }
    let mean = |b: &[C]| {
        let mut s = [0.0; 3];
        for p in b {
            for k in 0..3 {
                s[k] += p[k];
            }
        }
        s.map(|v| v / b.len().max(1) as f32)
    };
    let mut pal: Vec<C> = boxes.iter().map(|b| mean(b)).collect();
    for _ in 0..3 {
        let mut in_: Vec<Vec<C>> = vec![vec![]; pal.len()];
        for p in px.iter().step_by(5) {
            let k = (0..pal.len())
                .min_by(|&a, &b| far(p, &pal[a]).total_cmp(&far(p, &pal[b])))
                .unwrap();
            in_[k].push(*p);
        }
        for (k, v) in in_.iter().enumerate() {
            if !v.is_empty() {
                pal[k] = mean(v);
            }
        }
    }
    pal
}

pub const PORTRAITS: [&str; 53] = [
    "sujavani",
    "kamakshi",
    "vanth",
    "fathom",
    "moss",
    "profile",
    "throne",
    "poster",
    "elephant",
    "quiteria",
    "quiteria-b",
    "quiteria-c",
    "ines",
    "ines-b",
    "ines-c",
    "couto",
    "couto-b",
    "couto-c",
    "beatriz",
    "caio",
    "luz",
    "tito",
    "nilza",
    "nimlothiel",
    "istiriel",
    "telemmar",
    "ailinel",
    "silme",
    "aelindra",
    "liriel",
    "faelar",
    "mirewen",
    "ithwen",
    "caelion",
    "savitri",
    "kamala",
    "phulmati",
    "nandu",
    "revati",
    "govind",
    "mohan",
    "mallappa",
    "noor",
    "shen",
    "violante",
    "marrable",
    "quill",
    "zubaida",
    "pomponia",
    "jabir",
    "nyokabi",
    "amabel",
    "tobit",
];
pub fn portrait(name: &str) -> Option<Vec<u8>> {
    Some(match name {
        "sujavani" => sitting(&SUJAVANI),
        "kamakshi" => sitting(&KAMAKSHI),
        "quiteria" => of_velaquara(&QUITERIA[0]),
        "quiteria-b" => of_velaquara(&QUITERIA[1]),
        "quiteria-c" => of_velaquara(&QUITERIA[2]),
        "ines" => of_velaquara(&INES[0]),
        "ines-b" => of_velaquara(&INES[1]),
        "ines-c" => of_velaquara(&INES[2]),
        "couto" => of_velaquara(&COUTO[0]),
        "couto-b" => of_velaquara(&COUTO[1]),
        "couto-c" => of_velaquara(&COUTO[2]),
        "beatriz" => of_velaquara(&BEATRIZ),
        "caio" => of_velaquara(&CAIO),
        "luz" => of_velaquara(&LUZ),
        "tito" => of_velaquara(&TITO),
        "nilza" => of_velaquara(&NILZA),
        "nimlothiel" => of_velaquara(&elves::NIMLOTHIEL),
        "istiriel" => of_velaquara(&elves::ISTIRIEL),
        "telemmar" => of_velaquara(&elves::TELEMMAR),
        "ailinel" => of_velaquara(&elves::AILINEL),
        "silme" => of_velaquara(&elves::SILME),
        "aelindra" => of_velaquara(&elves::AELINDRA),
        "liriel" => of_velaquara(&elves::LIRIEL),
        "faelar" => of_velaquara(&elves::FAELAR),
        "mirewen" => of_velaquara(&elves::MIREWEN),
        "ithwen" => of_velaquara(&elves::ITHWEN),
        "caelion" => of_velaquara(&elves::CAELION),
        "savitri" => of_velaquara(&kanakpur::SAVITRI),
        "kamala" => of_velaquara(&kanakpur::KAMALA),
        "phulmati" => of_velaquara(&kanakpur::PHULMATI),
        "nandu" => of_velaquara(&kanakpur::NANDU),
        "revati" => of_velaquara(&kanakpur::REVATI),
        "govind" => of_velaquara(&kanakpur::GOVIND),
        "mohan" => of_velaquara(&kanakpur::MOHAN),
        "mallappa" => of_velaquara(&kanakpur::MALLAPPA),
        "noor" => of_velaquara(&kanakpur::NOOR),
        "shen" => of_velaquara(&alchemy::SHEN),
        "violante" => of_velaquara(&alchemy::VIOLANTE),
        "marrable" => of_velaquara(&alchemy::MARRABLE),
        "quill" => of_velaquara(&alchemy::QUILL),
        "zubaida" => of_velaquara(&alchemy::ZUBAIDA),
        "pomponia" => of_velaquara(&alchemy::POMPONIA),
        "jabir" => of_velaquara(&alchemy::JABIR),
        "nyokabi" => of_velaquara(&alchemy::NYOKABI),
        "amabel" => of_velaquara(&alchemy::AMABEL),
        "tobit" => of_velaquara(&alchemy::TOBIT),
        "vanth" => vanth(),
        "fathom" => fathom(),
        "moss" => moss(),
        // the Empress as others have had her: in an old book, on her lotus, on
        // a wall, and a long way off
        "profile" => in_profile(),
        "throne" => enthroned(),
        "poster" => poster(),
        "elephant" => on_elephant(),
        _ => return None,
    })
}

/// Skin, from its deepest shadow to its light.
#[derive(Clone, Copy)]
struct Skin {
    deep: u32,
    dark: u32,
    mid: u32,
    lit: u32,
    high: u32,
    blush: u32,
}

/// A face of flesh, lit from the upper left, its bones as `bony` as may be.
fn flesh(p: &mut Paint, shape: &[V], skin: &Skin, bony: f32, more: impl FnOnce(&mut Paint)) {
    for s in [-1.0f32, 1.0] {
        let e = curve(
            &[
                (s * 22.6, -4.0),
                (s * 27.4, -6.5),
                (s * 29.0, 0.0),
                (s * 27.0, 10.0),
                (s * 23.4, 15.0),
                (s * 21.6, 8.0),
            ],
            true,
        );
        p.fill(&e, |x, y| {
            mix(c(skin.dark), c(skin.mid), 0.5 - x * 0.012 - y * 0.02)
        });
        p.stroke(
            &[(s * 24.4, -2.0), (s * 27.0, 0.0), (s * 25.0, 8.0)],
            |_| 1.0,
            skin.deep,
            0.7,
        );
    }
    p.on(
        &curve(&whole(shape), true),
        |x, y| {
            let n = (x / 27.0, (y - 4.0) / 42.0);
            let z = (1.0 - n.0 * n.0 - n.1 * n.1).max(0.0).sqrt();
            let l = -0.42 * n.0 - 0.34 * n.1 + 0.8 * z;
            if l < 0.5 {
                mix(c(skin.dark), c(skin.mid), ease(-0.1, 0.5, l))
            } else {
                mix(c(skin.mid), c(skin.lit), ease(0.5, 0.88, l))
            }
        },
        |p| {
            p.soft(-6.0, -18.0, 14.0, 9.0, -0.1, skin.high, 0.45);
            p.soft(-14.5, 8.0, 8.0, 5.5, -0.5, skin.high, 0.6);
            p.soft(13.5, 8.0, 6.5, 4.6, 0.5, skin.lit, 0.65);
            p.soft(-1.0, 33.0, 6.0, 4.0, 0.0, skin.high, 0.35);
            for s in [-1.0f32, 1.0] {
                // hollow under the bone
                p.soft(
                    s * 15.5,
                    18.5,
                    6.5,
                    10.0,
                    s * 0.5,
                    skin.deep,
                    0.2 + 0.55 * bony,
                );
                p.soft(s * 23.0, 20.0, 7.5, 14.0, s * 0.5, skin.deep, 0.42);
                p.soft(
                    s * 10.8,
                    -4.4,
                    9.6,
                    5.8,
                    s * 0.1,
                    skin.dark,
                    0.6 + 0.3 * bony,
                );
                p.soft(s * 4.6, -3.0, 2.8, 5.4, 0.0, skin.deep, 0.3 + 0.25 * bony);
                p.soft(s * 24.0, -14.0, 6.0, 18.0, 0.0, skin.dark, 0.5);
            }
            // the nose
            p.stroke(
                &[(-1.0, -7.0), (-1.3, 2.0), (-1.0, 11.0)],
                |t| 2.8 + 1.2 * t,
                skin.high,
                0.5,
            );
            p.soft(4.0, 5.0, 2.6, 11.0, -0.12, skin.deep, 0.42);
            p.soft(-1.0, 13.0, 4.0, 3.3, 0.0, skin.high, 0.55);
            p.soft(5.2, 14.0, 2.6, 2.8, 0.0, skin.dark, 0.7);
            p.soft(-5.2, 14.0, 2.2, 2.5, 0.0, skin.dark, 0.45);
            p.stroke(
                &[
                    (-6.0, 13.6),
                    (-5.0, 16.4),
                    (-1.9, 16.4),
                    (0.0, 17.5),
                    (1.9, 16.4),
                    (5.0, 16.4),
                    (6.0, 13.6),
                ],
                |_| 0.9,
                skin.deep,
                0.75,
            );
            for s in [-1.0f32, 1.0] {
                p.soft(s * 2.9, 16.4, 1.7, 1.0, s * -0.2, 0x2c1010, 0.95);
            }
            more(p);
        },
    );
}
/// An eye of theirs: how far open, and what colour; with what is under it.
fn eye(p: &mut Paint, skin: &Skin, s: f32, open: f32, iris: (u32, u32, u32), look: f32, bags: f32) {
    let x = |v: f32| s * v;
    let (hi, lo) = (-2.9 * open, 2.7 * (0.6 + 0.4 * open));
    let lid = curve(
        &[
            (x(4.8), 1.2),
            (x(7.6), hi * 0.5),
            (x(11.0), hi),
            (x(14.6), hi * 0.75),
            (x(18.0), 0.7),
            (x(14.4), lo * 0.85),
            (x(10.8), lo),
            (x(7.2), lo * 0.8),
        ],
        true,
    );
    p.on(
        &lid,
        |_, y| mix(c(0x9c8c88), c(0xf0e8dc), ease(hi, hi + 2.6, y)),
        |p| {
            let ix = x(11.2) + look;
            p.bead(ix, 0.0, 3.4, iris.0, iris.1, iris.2);
            p.soft(ix, 0.0, 1.7, 1.7, 0.0, 0x040204, 1.0);
            p.soft(ix, 0.0, 1.4, 1.4, 0.0, 0x040204, 1.0);
            p.soft(ix - 1.2, -1.2, 1.2, 1.1, 0.0, 0xffffff, 1.0);
            p.stroke(
                &[(x(4.8), 0.6), (x(11.0), hi + 0.6), (x(18.0), 0.4)],
                |_| 1.5,
                0x2c1818,
                0.5,
            );
        },
    );
    p.stroke(
        &[
            (x(4.2), 1.6),
            (x(7.4), hi * 0.6),
            (x(11.0), hi - 0.2),
            (x(14.8), hi * 0.8),
            (x(18.8), 0.9),
        ],
        |t| 0.7 + 0.9 * (t * PI).sin(),
        0x1c0e0c,
        0.95,
    );
    p.stroke(
        &[(x(6.4), lo * 0.9), (x(11.0), lo + 0.3), (x(16.0), lo * 0.7)],
        |_| 0.6,
        skin.deep,
        0.7,
    );
    p.stroke(
        &[
            (x(5.2), hi - 1.0),
            (x(10.8), hi - 2.8),
            (x(16.0), hi - 1.8),
            (x(19.6), 0.4),
        ],
        |t| 1.2 * (t * PI).sin(),
        skin.deep,
        0.8,
    );
    for k in 0..3 {
        let d = k as f32;
        p.stroke(
            &[
                (x(5.6), 4.0 + d * 1.6),
                (x(10.6), 5.6 + d * 1.7),
                (x(16.6 - d), 4.0 + d * 1.3),
            ],
            |t| 0.9 * (t * PI).sin(),
            skin.deep,
            bags * (0.75 - 0.2 * d),
        );
        // crows' feet
        p.stroke(
            &[
                (x(19.6), 0.6 + (d - 1.0) * 1.6),
                (x(21.6), 0.8 + (d - 1.0) * 2.6),
                (x(23.4), 1.0 + (d - 1.0) * 4.2),
            ],
            |t| 0.9 * (1.0 - t),
            skin.deep,
            bags * 0.75,
        );
    }
}
fn bust(p: &mut Paint, skin: &Skin, thin: f32) {
    let v = curve(
        &whole(&[
            (0.0, 28.0),
            (11.5 * thin, 28.0),
            (11.0 * thin, 44.0),
            (14.0, 53.0),
            (28.0, 59.0),
            (48.0, 67.0),
            (58.0, 80.0),
            (60.0, 106.0),
            (0.0, 106.0),
        ]),
        true,
    );
    p.on(
        &v,
        |x, y| {
            mix(
                c(skin.dark),
                c(skin.lit),
                0.6 - x * 0.012 - (y - 50.0).max(0.0) * 0.004,
            )
        },
        |p| {
            p.soft(3.0, 38.0, 19.0, 12.0, 0.0, skin.deep, 0.95);
            p.soft(9.0, 48.0, 6.0, 16.0, -0.2, skin.deep, 0.5);
            for s in [-1.0f32, 1.0] {
                p.stroke(
                    &[(s * 8.0, 38.0), (s * 5.6, 48.0), (s * 2.8, 57.0)],
                    |_| 1.4,
                    skin.deep,
                    0.4,
                );
            }
        },
    );
}

/// Ozmar Vanth, Emperor of the Counted, who has never raised his voice. He
/// has thy name here somewhere; if thou wilt give him a moment.
fn vanth() -> Vec<u8> {
    let skin = Skin {
        deep: 0x3c3444,
        dark: 0x746a74,
        mid: 0xaca098,
        lit: 0xccc2b4,
        high: 0xeae4d6,
        blush: 0x9c7c84,
    };
    // his books, up into the dark, by one cold window
    let mut p = Paint::new(|x, y| {
        let row = (y / 23.0).floor();
        let (u, v) = (x + row * 7.0, y - row * 23.0);
        let n = (u / 5.2).floor();
        let tall = 15.0 + noise(n, row) * 5.0;
        let col = [0x2c3438, 0x3c2c34, 0x34382c, 0x283040, 0x40342c]
            [(noise(n, row + 9.0) * 4.99) as usize];
        let edge = (u / 5.2 - n) * 5.2;
        let mut q = if v > 20.8 {
            c(0x1c1818)
        } else if v < 20.8 - tall {
            c(0x0a0c10)
        } else {
            mix(
                c(col),
                c(0x0c0c10),
                if edge < 0.8 { 0.7 } else { edge * 0.09 },
            )
        };
        if v > 20.8 - tall + 3.0 && v < 20.8 - tall + 4.6 && noise(n, 4.0) > 0.4 {
            q = c(0x7c7454);
        }
        let light = (1.15 - (x - 8.0).hypot(y - 30.0) / 150.0).max(0.25);
        mix(
            [q[0] * light, q[1] * light, q[2] * light],
            c(0x90b0a8),
            (0.32 - x * 0.004).max(0.0),
        )
    });
    p.at = (75.0, 80.0);
    bust(&mut p, &skin, 0.86);
    // the robe: black, and stiff, and buttoned to the top with coins
    let robe = curve(
        &whole(&[
            (0.0, 62.0),
            (12.0, 52.0),
            (28.0, 58.0),
            (50.0, 66.0),
            (61.0, 80.0),
            (64.0, 108.0),
            (0.0, 108.0),
        ]),
        true,
    );
    p.on(
        &robe,
        |x, y| {
            mix(
                c(0x0c0e14),
                c(0x343a48),
                0.5 - x * 0.012 + 0.2 * ((x * 0.5 + y * 0.12).sin()),
            )
        },
        |p| {
            for s in [-1.0f32, 1.0] {
                p.stroke(
                    &[(s * 14.0, 58.0), (s * 22.0, 80.0), (s * 24.0, 108.0)],
                    |_| 1.4,
                    0x08080c,
                    0.9,
                );
                p.stroke(
                    &[(s * 15.4, 58.0), (s * 23.4, 80.0), (s * 25.4, 108.0)],
                    |_| 0.8,
                    0x8c98a8,
                    0.7,
                );
            }
        },
    );
    for s in [-1.0f32, 1.0] {
        let wing = curve(
            &[
                (s * 9.0, 58.0),
                (s * 13.0, 36.0),
                (s * 27.0, 24.0),
                (s * 38.0, 20.0),
                (s * 35.0, 40.0),
                (s * 28.0, 58.0),
                (s * 14.0, 66.0),
            ],
            true,
        );
        p.on(
            &wing,
            |x, y| {
                mix(
                    c(0x10121a),
                    c(0x4c5464),
                    0.55 - x * 0.012 - (y - 20.0) * 0.008,
                )
            },
            |p| {
                for j in 0..5 {
                    let t = j as f32 / 4.0;
                    p.stroke(
                        &[
                            (s * (10.0 + 8.0 * t), 62.0 - 2.0 * t),
                            (s * (14.0 + 22.0 * t), 34.0 - 12.0 * t),
                        ],
                        |_| 0.7,
                        0x08080c,
                        0.6,
                    );
                }
            },
        );
        let rim = [
            (s * 9.0, 58.0),
            (s * 13.0, 36.0),
            (s * 27.0, 24.0),
            (s * 38.0, 20.0),
        ];
        p.stroke(&rim, |_| 2.2, 0x3c4450, 1.0);
        p.chain(&rim, 4.6, |p, q, _| {
            p.bead(q.0, q.1, 2.0, 0x3c4048, 0xa8acb0, 0xffffff)
        });
    }
    for j in 0..6 {
        p.bead(
            0.0,
            66.0 + j as f32 * 7.0,
            2.4,
            0x3c3828,
            0xa89c74,
            0xf8f0d0,
        );
    }
    // a chain, with a key to it, and a seal, and somebody's ring
    let ch = [
        (-34.0, 62.0),
        (-24.0, 78.0),
        (-8.0, 87.0),
        (12.0, 85.0),
        (28.0, 74.0),
        (35.0, 62.0),
    ];
    p.chain(&ch, 2.6, |p, q, _| {
        p.bead(q.0, q.1, 1.5, 0x282c34, 0x8c949c, 0xe8f0f4)
    });
    p.stroke(&[(-10.0, 88.0), (-10.0, 99.0)], |_| 1.8, 0xa8b0b4, 1.0);
    p.bead(-10.0, 88.0, 3.4, 0x282c34, 0x9ca4ac, 0xf4f8fc);
    p.soft(-10.0, 88.0, 1.8, 1.8, 0.0, 0x10121a, 1.0);
    p.stroke(&[(-10.0, 95.0), (-6.6, 95.0)], |_| 1.4, 0xa8b0b4, 1.0);
    p.stroke(&[(-10.0, 98.4), (-6.0, 98.4)], |_| 1.4, 0xa8b0b4, 1.0);
    p.bead(9.0, 90.0, 4.4, 0x3c0c14, 0x8c1c28, 0xe07870);
    p.stroke(
        &[
            (7.0, 90.0),
            (9.0, 88.4),
            (11.0, 90.0),
            (9.0, 91.8),
            (7.0, 90.0),
        ],
        |_| 0.7,
        0x4c0c14,
        0.9,
    );

    p.tilt = 0.03;
    flesh(
        &mut p,
        &[
            (0.0, -42.0),
            (13.0, -40.0),
            (22.0, -30.0),
            (24.0, -14.0),
            (23.4, 0.0),
            (21.0, 12.0),
            (15.6, 26.0),
            (8.6, 36.6),
            (4.6, 40.6),
            (0.0, 41.4),
        ],
        &skin,
        1.0,
        |p| {
            p.soft(-7.0, -28.0, 12.0, 9.0, -0.2, 0xf4f0e4, 0.4);
            for (k, y) in [-20.0f32, -16.4, -25.0].into_iter().enumerate() {
                p.stroke(
                    &[(-14.0, y + 1.0), (-5.0, y - 0.6), (4.0, y), (13.0, y + 1.4)],
                    |t| 0.9 * (t * PI).sin(),
                    skin.dark,
                    0.55 - 0.1 * k as f32,
                );
            }
            for s in [-1.0f32, 1.0] {
                p.stroke(
                    &[(s * 6.6, 14.0), (s * 11.4, 20.0), (s * 11.8, 29.0)],
                    |t| 1.8 * (t * PI).sin(),
                    skin.deep,
                    0.62,
                );
                p.stroke(
                    &[(s * 1.6, -5.0), (s * 1.9, -10.0)],
                    |t| 1.0 * (1.0 - t),
                    skin.deep,
                    0.7,
                );
                p.soft(s * 20.0, -14.0, 4.0, 7.0, 0.0, skin.deep, 0.35);
            }
            // a vein at the temple
            p.stroke(
                &[
                    (-20.0, -20.0),
                    (-18.4, -16.0),
                    (-20.0, -12.0),
                    (-18.0, -8.0),
                ],
                |_| 0.8,
                0x7c8490,
                0.55,
            );
        },
    );
    for s in [-1.0f32, 1.0] {
        eye(
            &mut p,
            &skin,
            s,
            0.62,
            (0x30404c, 0x8cb0b4, 0xe0fcf8),
            0.0,
            0.95,
        );
        p.stroke(
            &[
                (s * 4.6, -6.4),
                (s * 10.0, -8.4),
                (s * 16.0, -9.8),
                (s * 22.0, -8.0),
            ],
            |t| 0.5 + 1.8 * (1.0 - t),
            0x54505c,
            0.85,
        );
        // eyelids that have seen it all, and written it down
        p.soft(s * 11.0, -3.0, 7.4, 2.0, 0.0, skin.dark, 0.5);
    }
    // a mouth like a line ruled under a sum
    p.stroke(
        &[
            (-9.6, 25.4),
            (-4.0, 24.8),
            (0.0, 25.2),
            (4.0, 24.8),
            (9.8, 24.6),
        ],
        |t| 0.8 + 0.5 * (t * PI).sin(),
        0x382830,
        1.0,
    );
    p.stroke(
        &[(-6.4, 27.2), (0.0, 28.2), (6.4, 26.8)],
        |t| 1.8 * (t * PI).sin(),
        0xa88484,
        0.7,
    );
    p.stroke(
        &[(-6.4, 23.6), (0.0, 23.0), (6.4, 23.2)],
        |t| 1.2 * (t * PI).sin(),
        0x8c6c74,
        0.6,
    );
    p.soft(10.4, 24.0, 1.6, 1.6, 0.0, skin.deep, 0.7);
    p.soft(0.0, 31.4, 6.0, 1.6, 0.0, skin.deep, 0.4);
    // what hair there is, combed back, each one accounted for
    for s in [-1.0f32, 1.0] {
        let h = curve(
            &[
                (s * 17.0, -36.0),
                (s * 24.0, -30.0),
                (s * 28.6, -14.0),
                (s * 28.0, -3.0),
                (s * 24.6, -5.0),
                (s * 23.0, -16.0),
                (s * 20.6, -26.0),
            ],
            true,
        );
        p.on(
            &h,
            |x, _| mix(c(0x5c606c), c(0xa4a8b0), 0.5 - x * 0.012),
            |p| {
                for j in 0..7 {
                    let t = j as f32 / 6.0;
                    p.stroke(
                        &[
                            (s * (16.0 + 2.0 * t), -36.0),
                            (s * (21.0 + 6.0 * t), -26.0 + t),
                            (s * (23.6 + 4.6 * t), -6.0),
                        ],
                        |_| 0.7,
                        [0xe0e4e8, 0x484c58][j % 2],
                        0.7,
                    );
                }
            },
        );
    }
    // the crown: a hoop of iron, with a slot in it
    let band = curve(
        &[
            (-26.0, -25.0),
            (-17.0, -32.0),
            (0.0, -35.0),
            (17.0, -32.0),
            (26.0, -25.0),
            (26.4, -35.0),
            (18.0, -43.0),
            (0.0, -46.4),
            (-18.0, -43.0),
            (-26.4, -35.0),
        ],
        true,
    );
    p.on(
        &band,
        |x, y| {
            mix(
                c(0x1c2028),
                c(0x9ca8b0),
                0.62 - x * 0.016 + 0.04 * (y + 38.0),
            )
        },
        |p| {
            p.stroke(
                &[
                    (-26.0, -34.0),
                    (-17.0, -42.0),
                    (0.0, -45.4),
                    (17.0, -42.0),
                    (26.0, -34.0),
                ],
                |_| 1.0,
                0xe4f0f4,
                0.8,
            );
            p.stroke(
                &[
                    (-26.0, -26.0),
                    (-17.0, -33.0),
                    (0.0, -36.0),
                    (17.0, -33.0),
                    (26.0, -26.0),
                ],
                |_| 1.2,
                0x0c0e14,
                0.8,
            );
            for (x, y) in [(-20.0, -34.6), (-12.6, -38.0), (12.6, -38.0), (20.0, -34.6)] {
                p.bead(x, y, 1.6, 0x14181c, 0x545c64, 0xd0d8dc);
            }
        },
    );
    p.stroke(&[(-4.6, -40.8), (4.6, -40.8)], |_| 2.6, 0xb8c4c8, 1.0);
    p.stroke(&[(-4.0, -40.8), (4.0, -40.8)], |_| 1.4, 0x040406, 1.0);
    // a pen, behind the ear, wet
    p.stroke(
        &[(23.0, -4.0), (32.0, -20.0), (42.0, -40.0)],
        |t| 1.0 + 0.4 * t,
        0xd8d4c8,
        1.0,
    );
    let quill = curve(
        &[
            (29.0, -15.0),
            (30.0, -28.0),
            (37.0, -42.0),
            (46.0, -52.0),
            (45.0, -38.0),
            (38.0, -24.0),
        ],
        true,
    );
    p.on(
        &quill,
        |x, y| {
            mix(
                c(0x5c6470),
                c(0xdce4e8),
                0.5 - (x - 37.0) * 0.05 - (y + 34.0) * 0.012,
            )
        },
        |p| {
            for j in 0..8 {
                let t = j as f32 / 7.0;
                let q = (30.0 + 13.0 * t, -17.0 - 29.0 * t);
                p.stroke(&[q, (q.0 + 5.0, q.1 - 1.0)], |_| 0.5, 0x3c4450, 0.6);
                p.stroke(&[q, (q.0 - 2.0, q.1 - 6.0)], |_| 0.5, 0x3c4450, 0.6);
            }
            p.stroke(
                &[(28.0, -12.0), (37.0, -31.0), (46.0, -52.0)],
                |_| 0.9,
                0xf8fcfc,
                0.9,
            );
        },
    );
    p.tilt = 0.0;
    p.glow(-60.0, -40.0, 90.0, 0x80b8b0, 0.16);
    p.done(44)
}

/// Bettany Fathom, captain of the *Unpaid Debt*; who is delighted to see
/// thee, and has already seen thy purse.
fn fathom() -> Vec<u8> {
    let skin = Skin {
        deep: 0x5c2818,
        dark: 0x9c5434,
        mid: 0xd08c60,
        lit: 0xeab488,
        high: 0xffdcb4,
        blush: 0xd05840,
    };
    let mut p = Paint::new(|x, y| {
        // an evening sea, and what came over it
        let sky = mix(c(0x20405c), c(0xf0a050), ease(10.0, 112.0, y));
        let sky = mix(
            sky,
            c(0xffe0a0),
            (1.0 - (x - 118.0).hypot(y - 96.0) / 46.0).max(0.0),
        );
        let cloud =
            ((y * 0.34 + (x * 0.05).sin() * 3.0).sin() * 0.5 + 0.5).powi(6) * ease(100.0, 30.0, y);
        let sky = mix(sky, c(0xd86850), cloud * 0.7);
        if y < 112.0 {
            return sky;
        }
        let w = ((x * 0.3 + (y * 1.7).sin() * 4.0) + y * 0.9).sin();
        let q = mix(c(0x2c6470), c(0x0c2838), ease(112.0, 180.0, y));
        mix(
            q,
            c(0xf8b060),
            if w > 0.72 && (x - 118.0).abs() < 26.0 {
                0.8
            } else if w > 0.85 {
                0.25
            } else {
                0.0
            },
        )
    });
    // rigging, close by
    p.stroke(&[(14.0, 0.0), (17.0, 186.0)], |_| 7.0, 0x3c2418, 1.0);
    p.stroke(&[(12.6, 0.0), (15.4, 186.0)], |_| 1.6, 0x94603c, 0.8);
    for k in 0..6 {
        let t = k as f32;
        p.stroke(
            &[(14.0, 6.0 + t * 4.0), (0.0 - t * 2.0, 90.0 + t * 20.0)],
            |_| 0.8,
            0x2c1a14,
            0.9,
        );
        p.stroke(
            &[(14.0, 10.0), (38.0 + t * 11.0, 118.0)],
            |_| 0.7,
            0x2c1a14,
            if t < 3.0 { 0.8 } else { 0.0 },
        );
    }
    p.at = (77.0, 84.0);
    // hair behind: red, and the wind has it
    for (j, q) in [
        ((-20.0, -6.0), (-36.0, 20.0), (-30.0, 48.0), (-40.0, 74.0)),
        ((-22.0, 0.0), (-30.0, 24.0), (-36.0, 52.0), (-28.0, 80.0)),
        ((22.0, 0.0), (34.0, 18.0), (30.0, 44.0), (44.0, 62.0)),
        ((22.0, -4.0), (30.0, 26.0), (38.0, 50.0), (32.0, 78.0)),
        ((-18.0, 10.0), (-24.0, 34.0), (-22.0, 58.0), (-30.0, 84.0)),
        ((18.0, 10.0), (25.0, 34.0), (22.0, 56.0), (30.0, 80.0)),
        ((24.0, 2.0), (42.0, 10.0), (50.0, 28.0), (62.0, 30.0)),
        ((24.0, 8.0), (38.0, 24.0), (46.0, 42.0), (60.0, 48.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let v = [q.0, q.1, q.2, q.3];
        p.stroke(&v, |t| 13.0 * (1.0 - t * 0.8), 0x5c1c10, 1.0);
        for k in 0..5 {
            let o = k as f32 * 2.0 - 4.0;
            let v = v.map(|a| (a.0 + o, a.1 + o * 0.3));
            p.stroke(
                &v,
                |t| 1.6 * (1.0 - t * 0.7),
                [0xb84420, 0x8c2c18, 0xe07434, 0x7c2414, 0xc85428][(k + j) % 5],
                0.9,
            );
        }
    }
    bust(&mut p, &skin, 1.0);
    // a shirt that was somebody's, a coat that was an admiral's
    let shirt = curve(
        &whole(&[
            (0.0, 74.0),
            (9.0, 62.0),
            (18.0, 56.0),
            (32.0, 62.0),
            (34.0, 108.0),
            (0.0, 108.0),
        ]),
        true,
    );
    p.on(
        &shirt,
        |x, y| {
            mix(
                c(0xa89c90),
                c(0xfcf4e4),
                0.55 - x * 0.014 + 0.3 * (x * 0.8 + y * 0.2).sin(),
            )
        },
        |_| {},
    );
    for s in [-1.0f32, 1.0] {
        let coat = curve(
            &[
                (s * 15.0, 54.0),
                (s * 30.0, 57.0),
                (s * 52.0, 66.0),
                (s * 64.0, 82.0),
                (s * 66.0, 110.0),
                (s * 14.0, 110.0),
                (s * 22.0, 84.0),
            ],
            true,
        );
        p.on(
            &coat,
            |x, y| {
                mix(
                    c(0x101c34),
                    c(0x3c5c84),
                    0.5 - x * 0.007 + 0.2 * (x * 0.3 + y * 0.1).sin(),
                )
            },
            |_| {},
        );
        let lapel = curve(
            &[
                (s * 14.0, 52.0),
                (s * 26.0, 53.0),
                (s * 35.0, 74.0),
                (s * 27.0, 96.0),
                (s * 16.0, 110.0),
                (s * 12.0, 110.0),
                (s * 21.0, 84.0),
            ],
            true,
        );
        p.on(
            &lapel,
            |x, _| mix(c(0x6c1c1c), c(0xc84434), 0.55 - x * 0.012),
            |_| {},
        );
        let edge = [
            (s * 26.0, 53.0),
            (s * 35.0, 74.0),
            (s * 27.0, 96.0),
            (s * 16.0, 110.0),
        ];
        p.stroke(&edge, |_| 2.0, 0xe0a840, 1.0);
        p.stroke(&edge, |_| 0.8, 0xfff0b0, 0.8);
        for j in 0..3 {
            p.gold(s * (41.0 - j as f32 * 2.0), 80.0 + j as f32 * 10.0, 2.4);
        }
        // the epaulette: one of them she has lost at cards
        if s < 0.0 {
            p.fill(
                &curve(
                    &[
                        (-38.0, 60.0),
                        (-52.0, 63.0),
                        (-62.0, 73.0),
                        (-56.0, 78.0),
                        (-40.0, 69.0),
                    ],
                    true,
                ),
                |x, y| mix(c(0x8c5418), c(0xffe08c), 0.6 + 0.3 * (x * 1.4 + y).sin()),
            );
            for j in 0..8 {
                let x = -61.0 + j as f32 * 2.8;
                p.stroke(
                    &[(x, 75.0 - j as f32 * 0.8), (x - 1.0, 85.0 - j as f32 * 0.9)],
                    |_| 1.4,
                    0xd89c38,
                    1.0,
                );
            }
        }
    }
    // a key, on a string, to she forgets what
    p.stroke(
        &[
            (-13.0, 55.0),
            (-4.0, 70.0),
            (2.0, 78.0),
            (8.0, 70.0),
            (13.0, 55.0),
        ],
        |_| 0.8,
        0x3c2418,
        1.0,
    );
    p.gold(2.0, 80.0, 2.8);
    p.soft(2.0, 80.0, 1.4, 1.4, 0.0, 0x5c3418, 1.0);
    p.stroke(&[(2.0, 82.0), (2.0, 91.0)], |_| 1.5, 0xe0a840, 1.0);
    p.stroke(&[(2.0, 88.0), (5.0, 88.0)], |_| 1.2, 0xe0a840, 1.0);
    p.stroke(&[(2.0, 90.6), (5.4, 90.6)], |_| 1.2, 0xe0a840, 1.0);

    p.tilt = 0.1;
    flesh(
        &mut p,
        &[
            (0.0, -30.0),
            (12.0, -29.0),
            (21.0, -20.0),
            (24.0, -8.0),
            (24.2, 4.0),
            (22.4, 15.0),
            (18.6, 26.0),
            (11.6, 34.6),
            (5.4, 38.6),
            (0.0, 39.2),
        ],
        &skin,
        0.25,
        |p| {
            p.soft(-15.0, 11.0, 10.0, 7.0, -0.4, skin.blush, 0.4);
            p.soft(15.0, 11.0, 10.0, 7.0, 0.4, skin.blush, 0.4);
            p.soft(0.0, 11.0, 6.0, 4.0, 0.0, skin.blush, 0.3);
            // freckles, as many as there have been summers
            for j in 0..46 {
                let (x, y) = (
                    noise(j as f32, 3.0) * 40.0 - 20.0,
                    noise(j as f32, 5.0) * 17.0 - 1.0,
                );
                p.soft(x, y + 4.0, 0.9, 0.9, 0.0, 0x9c4c2c, 0.7);
            }
            p.soft(0.0, -30.0, 26.0, 13.0, 0.0, skin.deep, 0.75);
            for s in [-1.0f32, 1.0] {
                p.stroke(
                    &[(s * 6.8, 14.0), (s * 11.6, 18.6), (s * 13.0, 24.6)],
                    |t| 1.6 * (t * PI).sin(),
                    skin.dark,
                    0.7,
                );
            }
            // a blade went by there once
            p.stroke(
                &[(14.4, -15.0), (15.6, -7.0), (16.8, 6.0), (15.4, 13.0)],
                |t| 1.5 * (t * PI).sin(),
                0xf8c8a8,
                0.8,
            );
            p.stroke(
                &[(15.3, -15.0), (16.6, -7.0), (17.8, 6.0), (16.4, 13.0)],
                |t| 0.8 * (t * PI).sin(),
                skin.deep,
                0.6,
            );
        },
    );
    for s in [-1.0f32, 1.0] {
        eye(
            &mut p,
            &skin,
            s,
            if s > 0.0 { 0.78 } else { 1.0 },
            (0x0c3c34, 0x3c9c74, 0xb8f4b8),
            -1.0,
            0.4,
        );
        let up = if s < 0.0 { 2.4 } else { 0.0 };
        p.stroke(
            &[
                (s * 4.4, -7.0 - up * 0.3),
                (s * 9.6, -9.6 - up),
                (s * 15.4, -10.4 - up),
                (s * 21.4, -6.4 - up * 0.4),
            ],
            |t| 0.6 + 2.2 * ((1.0 - t) * 0.8 + 0.1),
            0x7c2c14,
            0.95,
        );
    }
    p.stroke(&[(14.8, -12.6), (15.4, -7.6)], |_| 1.6, 0xe8a880, 1.0);
    // half a smile, and a tooth of gold in it
    let gap = curve(
        &[
            (-7.0, 24.8),
            (0.0, 25.0),
            (6.0, 23.4),
            (11.0, 20.4),
            (8.0, 25.6),
            (2.0, 27.4),
            (-4.0, 26.2),
        ],
        true,
    );
    p.on(
        &gap,
        |_, _| c(0x3c1010),
        |p| {
            let teeth = curve(
                &[
                    (-6.0, 24.4),
                    (0.0, 24.8),
                    (6.0, 23.2),
                    (10.0, 20.8),
                    (8.0, 24.4),
                    (2.0, 26.2),
                    (-4.0, 25.6),
                ],
                true,
            );
            p.fill(&teeth, |_, _| c(0xf4ecdc));
            p.fill(
                &[(5.0, 22.0), (7.2, 21.0), (7.2, 27.0), (5.0, 27.0)],
                |_, _| c(0xf0b838),
            );
        },
    );
    p.fill(
        &curve(
            &[
                (-8.0, 24.6),
                (-3.6, 22.6),
                (-0.6, 22.0),
                (1.0, 22.6),
                (4.0, 21.2),
                (11.6, 19.6),
                (6.0, 23.6),
                (0.0, 25.0),
                (-5.0, 25.0),
            ],
            true,
        ),
        |x, _| mix(c(0xb04438), c(0x7c2420), 0.4 + x * 0.03),
    );
    p.fill(
        &curve(
            &[
                (-6.0, 25.4),
                (-3.0, 26.0),
                (2.0, 27.0),
                (8.0, 25.0),
                (10.6, 21.8),
                (8.6, 27.4),
                (2.6, 30.6),
                (-3.0, 28.8),
            ],
            true,
        ),
        |x, y| mix(c(0xe07060), c(0x9c3428), ease(26.0, 31.0, y) + x * 0.02),
    );
    p.soft(12.4, 19.4, 1.8, 1.8, 0.0, skin.deep, 0.8);
    // kerchief, and over it the hat
    let k = curve(
        &[
            (-26.6, -12.0),
            (-23.0, -20.0),
            (-12.0, -25.4),
            (0.0, -27.0),
            (12.0, -25.4),
            (23.0, -20.0),
            (26.6, -12.0),
            (29.0, -24.0),
            (22.0, -38.0),
            (0.0, -44.0),
            (-22.0, -38.0),
            (-29.0, -24.0),
        ],
        true,
    );
    p.on(
        &k,
        |x, y| {
            mix(
                c(0x0c4c4c),
                c(0x3ca898),
                0.55 - x * 0.013 + 0.16 * (x * 0.5 + y * 0.7).sin(),
            )
        },
        |p| {
            for j in 0..18 {
                p.soft(
                    noise(j as f32, 7.0) * 54.0 - 27.0,
                    noise(j as f32, 8.0) * 24.0 - 38.0,
                    1.3,
                    1.3,
                    0.0,
                    0xf4ecd0,
                    0.95,
                );
            }
        },
    );
    // what of her hair would not go under it
    for (n, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        for j in 0..7 {
            let o = j as f32 * 1.1;
            let v = [
                (s * (17.0 + o), -23.0 + o * 0.7),
                (s * (22.6 + o * 0.7), -12.0),
                (s * (24.4 + o * 0.6), 2.0),
                (s * (22.0 + o), 16.0 + o),
            ];
            p.stroke(
                &v,
                |t| 2.6 * (1.0 - t * 0.75),
                [0x7c2414, 0xc85428, 0xa03820, 0xe07434][(j + n) % 4],
                1.0,
            );
        }
    }
    for (v, w) in [
        ([(-27.0, -14.0), (-36.0, -4.0), (-38.0, 12.0)], 5.0f32),
        ([(-27.0, -13.0), (-32.0, 2.0), (-29.0, 18.0)], 4.4),
    ] {
        p.stroke(&v, |t| w * (0.5 + 0.6 * t), 0x1c6c64, 1.0);
        p.stroke(&v, |t| w * 0.3 * (0.5 + 0.6 * t), 0x54c0ac, 0.8);
    }
    let hat = curve(
        &[
            (-45.0, -26.0),
            (-30.0, -31.0),
            (-14.0, -30.0),
            (0.0, -27.6),
            (14.0, -30.0),
            (30.0, -31.0),
            (45.0, -26.0),
            (39.0, -42.0),
            (24.0, -50.0),
            (10.0, -60.0),
            (-8.0, -61.0),
            (-24.0, -51.0),
            (-39.0, -42.0),
        ],
        true,
    );
    p.on(
        &hat,
        |x, y| {
            mix(
                c(0x140c0c),
                c(0x5c4030),
                0.55 - x * 0.009 - (y + 44.0) * 0.012,
            )
        },
        |p| {
            p.soft(-16.0, -46.0, 18.0, 8.0, -0.3, 0x8c6448, 0.6);
            p.soft(10.0, -30.0, 40.0, 6.0, 0.0, 0x0a0606, 0.8);
        },
    );
    let rim = [
        (-45.0, -26.0),
        (-39.0, -41.6),
        (-24.0, -47.0),
        (0.0, -46.0),
        (24.0, -47.0),
        (39.0, -41.6),
        (45.0, -26.0),
    ];
    p.stroke(&rim, |_| 2.8, 0x8c5418, 1.0);
    p.stroke(&rim, |_| 1.4, 0xf0c060, 1.0);
    // a feather, red
    let f = curve(
        &[
            (20.0, -46.0),
            (30.0, -58.0),
            (46.0, -66.0),
            (62.0, -62.0),
            (70.0, -50.0),
            (58.0, -52.0),
            (44.0, -48.0),
            (30.0, -42.0),
        ],
        true,
    );
    p.on(
        &f,
        |x, y| {
            mix(
                c(0x7c1420),
                c(0xf06048),
                0.6 - (y + 54.0) * 0.05 + 0.2 * (x * 1.3 + y * 1.6).sin(),
            )
        },
        |p| {
            p.stroke(
                &[(20.0, -44.0), (40.0, -56.0), (58.0, -58.0), (70.0, -50.0)],
                |_| 1.0,
                0xffd0a8,
                0.9,
            );
        },
    );
    p.gold(21.0, -44.0, 3.0);
    p.bead(21.0, -44.0, 1.6, 0x0c4434, 0x1c9c6c, 0xc0ffd8);
    // a hoop
    p.stroke(
        &[
            (26.6, 12.0),
            (29.6, 15.6),
            (28.0, 20.0),
            (24.6, 19.4),
            (24.0, 15.0),
            (26.0, 12.0),
        ],
        |_| 1.5,
        0xe8b040,
        1.0,
    );
    p.tilt = 0.0;
    p.glow(50.0, 10.0, 70.0, 0xff9040, 0.15);
    p.done(48)
}

/// Bellwether Moss, who is only passing through. There is a teaspoon in her
/// hair; she knows about it. The heron is called Mister Pennyfeather.
fn moss() -> Vec<u8> {
    let skin = Skin {
        deep: 0x2c1814,
        dark: 0x5c3624,
        mid: 0x8c5a3c,
        lit: 0xb07c54,
        high: 0xdcac7c,
        blush: 0xa04c38,
    };
    let mut p = Paint::new(|x, y| {
        // a green hill at evening, with a round door in it, and a light
        let sky = mix(c(0x34406c), c(0xf0b888), ease(0.0, 96.0, y));
        let hill = 74.0 + 16.0 * ((x - 104.0) / 46.0).powi(2) * 0.6 + 2.0 * (x * 0.15).sin();
        if y < hill {
            return sky;
        }
        let g = mix(c(0x74984c), c(0x24402c), ease(0.0, 60.0, y - hill));
        mix(
            g,
            c(0x9cbc5c),
            if noise((x * 1.4).floor(), (y * 0.8).floor()) > 0.88 {
                0.6
            } else {
                0.0
            },
        )
    });
    // (a low house of two rooms, built into it, with a red door)
    p.fill(
        &[(106.0, 88.0), (150.0, 86.0), (150.0, 118.0), (106.0, 120.0)],
        |x, y| {
            if ((y / 5.0).floor() * 3.0 + x) % 9.0 < 0.9 || y % 5.0 < 0.8 {
                c(0x6c5c50)
            } else {
                c(0xa8947c)
            }
        },
    );
    p.fill(
        &[(100.0, 90.0), (112.0, 76.0), (152.0, 73.0), (152.0, 88.0)],
        |x, y| {
            mix(
                c(0xc89c54),
                c(0x7c5428),
                0.4 + 0.5 * (x * 1.6 + y * 0.6).sin(),
            )
        },
    );
    p.fill(
        &[(126.0, 96.0), (138.0, 95.4), (138.0, 118.6), (126.0, 119.2)],
        |x, _| {
            if (x - 126.0) % 4.0 < 0.8 {
                c(0x5c1c18)
            } else {
                c(0xa83c2c)
            }
        },
    );
    p.gold(135.4, 108.0, 1.1);
    p.stroke(&[(115.0, 101.0), (115.0, 101.2)], |_| 9.0, 0x4c3018, 1.0);
    p.stroke(&[(115.0, 101.0), (115.0, 101.2)], |_| 7.0, 0xffd880, 1.0);
    p.glow(115.0, 101.0, 24.0, 0xffb050, 0.5);
    p.at = (66.0, 88.0);
    // the hair: a cloud, with things in it
    for j in 0..150 {
        let a = noise(j as f32, 1.0) * TAU;
        let r = 20.0 + 19.0 * noise(j as f32, 2.0).sqrt();
        let (x, y) = (a.cos() * r * 1.06, a.sin() * r * 0.98 - 15.0);
        if y > 24.0 {
            continue;
        }
        let l = (0.62 - x * 0.012 - y * 0.012 - 0.18 * noise(j as f32, 3.0)).clamp(0.0, 1.0);
        let m = mix(c(0x7c7c94), c(0xfcf8f4), l);
        let h = (m[0] as u32) << 16 | (m[1] as u32) << 8 | m[2] as u32;
        let d = mix(m, c(0x54546c), 0.6);
        let d = (d[0] as u32) << 16 | (d[1] as u32) << 8 | d[2] as u32;
        p.bead(x, y, 5.6 + 2.0 * noise(j as f32, 4.0), d, h, 0xffffff);
    }
    bust(&mut p, &skin, 0.95);
    // the coat: all pockets, and no two of one cloth
    let coat = curve(
        &[
            (-62.0, 100.0),
            (-58.0, 78.0),
            (-46.0, 65.0),
            (-28.0, 58.0),
            (-14.0, 54.0),
            (0.0, 70.0),
            (14.0, 54.0),
            (28.0, 58.0),
            (46.0, 65.0),
            (58.0, 78.0),
            (62.0, 100.0),
        ],
        true,
    );
    const CLOTH: [u32; 9] = [
        0x9c4438, 0x44708c, 0xc89840, 0x5c7c44, 0x7c4c7c, 0xb87048, 0x3c8c80, 0xc4b48c, 0x8c3454,
    ];
    p.on(
        &coat,
        |x, y| {
            let (u, v) = (x * 0.9 + y * 0.3 + 200.0, y - x * 0.18 + 100.0);
            let (a, b) = ((u / 13.0).floor(), (v / 12.0).floor());
            let col = CLOTH[(noise(a * 3.0, b * 5.0) * 8.99) as usize];
            let (fx, fy) = (u / 13.0 - a, v / 12.0 - b);
            let kind = (noise(a, b) * 4.0) as i32;
            let mut q = c(col);
            let on = match kind {
                0 => (fx * 5.0).fract() < 0.3,
                1 => (fx * 3.0).fract().hypot((fy * 3.0).fract() - 0.5) < 0.3,
                2 => (fx * 4.0).fract() < 0.25 || (fy * 4.0).fract() < 0.25,
                _ => false,
            };
            if on {
                q = mix(q, c(0xf0e4c4), 0.5);
            }
            if fx < 0.07 || fy < 0.07 {
                q = c(0x2c1c1c);
            }
            let l = (0.85 - x * 0.007 - (y - 60.0) * 0.004).clamp(0.3, 1.15);
            [q[0] * l, q[1] * l, q[2] * l]
        },
        |p| {
            p.soft(44.0, 90.0, 24.0, 30.0, 0.0, 0x20141c, 0.45);
        },
    );
    for (x, y) in [(-30.0, 82.0), (24.0, 86.0)] {
        let v = curve(
            &[
                (x - 9.0, y - 4.0),
                (x + 9.0, y - 5.0),
                (x + 8.0, y + 10.0),
                (x - 8.0, y + 11.0),
            ],
            true,
        );
        p.on(
            &v,
            |px, _| mix(c(0x5c3c28), c(0xa87848), 0.5 - (px - x) * 0.04),
            |_| {},
        );
        p.stroke(
            &[(x - 9.0, y - 4.0), (x + 9.0, y - 5.0)],
            |_| 1.6,
            0x2c1c1c,
            1.0,
        );
    }
    // what is in them: a trowel, a letter, a leek
    p.stroke(&[(-33.0, 79.0), (-35.0, 66.0)], |_| 2.4, 0xc08850, 1.0);
    p.fill(
        &[(-29.0, 78.0), (-22.0, 77.0), (-23.0, 68.0), (-30.0, 69.0)],
        |_, _| c(0xf4ecd4),
    );
    p.bead(-26.0, 73.0, 1.4, 0x6c1014, 0xb82828, 0xf08070);
    p.stroke(
        &[(22.0, 82.0), (21.0, 72.0), (16.0, 63.0)],
        |t| 3.4 - t,
        0x8cb45c,
        1.0,
    );
    p.stroke(
        &[(24.0, 82.0), (25.0, 72.0), (30.0, 64.0)],
        |t| 3.0 - t,
        0x5c8c44,
        1.0,
    );
    // a scarf, long, that she is still knitting
    let scarf = curve(
        &[
            (-19.0, 46.0),
            (-8.0, 54.0),
            (0.0, 56.0),
            (8.0, 54.0),
            (19.0, 46.0),
            (23.0, 55.0),
            (12.0, 65.0),
            (0.0, 68.0),
            (-12.0, 65.0),
            (-23.0, 55.0),
        ],
        true,
    );
    p.on(
        &scarf,
        |x, y| {
            let q =
                [0xd8a038, 0xb84430, 0xe8dcc0, 0x3c7c74][((x + y * 0.4 + 60.0) / 5.0) as usize % 4];
            let l = (0.95 - x * 0.012 + 0.14 * (y * 2.6).sin()).clamp(0.4, 1.15);
            let q = c(q);
            [q[0] * l, q[1] * l, q[2] * l]
        },
        |_| {},
    );

    p.tilt = -0.09;
    flesh(
        &mut p,
        &[
            (0.0, -29.0),
            (12.0, -28.0),
            (21.0, -20.0),
            (24.6, -8.0),
            (25.4, 5.0),
            (23.6, 17.0),
            (18.4, 28.0),
            (10.4, 35.0),
            (4.8, 37.6),
            (0.0, 38.0),
        ],
        &skin,
        0.35,
        |p| {
            p.soft(-15.0, 10.0, 8.4, 6.6, -0.3, 0xe8b080, 0.6);
            p.soft(15.0, 10.5, 7.4, 6.0, 0.3, skin.high, 0.5);
            p.soft(-15.0, 13.0, 9.0, 6.0, -0.3, skin.blush, 0.32);
            p.soft(15.0, 13.0, 9.0, 6.0, 0.3, skin.blush, 0.32);
            for (k, y) in [-16.0f32, -19.6, -23.0].into_iter().enumerate() {
                p.stroke(
                    &[
                        (-14.0, y + 2.0),
                        (-5.0, y - 0.8),
                        (4.0, y - 0.8),
                        (14.0, y + 2.0),
                    ],
                    |t| 1.1 * (t * PI).sin(),
                    skin.deep,
                    0.6 - 0.12 * k as f32,
                );
            }
            for s in [-1.0f32, 1.0] {
                p.stroke(
                    &[(s * 7.0, 13.4), (s * 13.0, 18.0), (s * 14.8, 27.0)],
                    |t| 1.9 * (t * PI).sin(),
                    skin.deep,
                    0.75,
                );
                p.stroke(
                    &[(s * 17.4, 14.0), (s * 19.4, 20.0), (s * 17.4, 26.0)],
                    |t| 1.0 * (t * PI).sin(),
                    skin.deep,
                    0.5,
                );
            }
            p.stroke(
                &[(-5.0, 33.6), (0.0, 32.6), (5.0, 33.6)],
                |t| 1.0 * (t * PI).sin(),
                skin.deep,
                0.5,
            );
        },
    );
    for s in [-1.0f32, 1.0] {
        eye(
            &mut p,
            &skin,
            s,
            0.72,
            (0x1c1008, 0x7c4c1c, 0xe8a848),
            1.0,
            0.9,
        );
        // the cheek comes up to meet it: she is laughing
        p.stroke(
            &[(s * 5.4, 3.6), (s * 11.0, 2.4), (s * 17.6, 2.6)],
            |t| 1.3 * (t * PI).sin(),
            skin.mid,
            0.9,
        );
        for j in 0..9 {
            let t = j as f32 / 8.0;
            let x = s * (4.6 + 16.6 * t);
            let y = -8.4 - 3.4 * (t * PI).sin();
            p.stroke(
                &[(x, y + 1.6), (x + s * 1.6, y - 1.6)],
                |_| 1.5,
                [0xf4f0ec, 0xc4c0cc][j % 2],
                0.95,
            );
        }
    }
    let gap = curve(
        &[
            (-11.0, 21.4),
            (-5.0, 23.8),
            (0.0, 24.4),
            (5.0, 23.8),
            (11.0, 21.4),
            (7.4, 27.4),
            (0.0, 30.0),
            (-7.4, 27.4),
        ],
        true,
    );
    p.on(
        &gap,
        |_, _| c(0x2c0c0c),
        |p| {
            p.fill(
                &curve(
                    &[
                        (-10.0, 21.6),
                        (0.0, 24.2),
                        (10.0, 21.6),
                        (7.0, 25.8),
                        (0.0, 27.0),
                        (-7.0, 25.8),
                    ],
                    true,
                ),
                |_, _| c(0xf0e4cc),
            );
            p.stroke(&[(-1.6, 23.0), (-1.6, 28.0)], |_| 1.3, 0x2c0c0c, 0.9);
            p.soft(0.0, 30.0, 5.0, 2.4, 0.0, 0xb8504c, 0.8);
        },
    );
    p.stroke(
        &[
            (-11.8, 20.8),
            (-5.0, 23.2),
            (0.0, 23.6),
            (5.0, 23.2),
            (11.8, 20.8),
        ],
        |t| 0.8 + 1.4 * (t * PI).sin(),
        0x7c3830,
        1.0,
    );
    p.stroke(
        &[(-8.0, 27.6), (0.0, 30.6), (8.0, 27.6)],
        |t| 0.8 + 1.6 * (t * PI).sin(),
        0x9c4c40,
        1.0,
    );
    // curls over the brow; a leaf, a snail, and the teaspoon
    for j in 0..26 {
        let t = j as f32 / 25.0;
        let a = PI * (1.04 + 0.92 * t);
        let (x, y) = (
            a.cos() * (24.6 + 2.0 * noise(j as f32, 9.0)),
            a.sin() * 24.0 - 6.0,
        );
        p.bead(
            x,
            y,
            4.0 + 1.6 * noise(j as f32, 6.0),
            0x8c8ca4,
            0xe4e0e4,
            0xffffff,
        );
    }
    p.stroke(&[(20.0, -30.0), (33.0, -50.0)], |_| 1.6, 0xb8c0c8, 1.0);
    p.stroke(&[(34.0, -51.0), (36.0, -54.0)], |_| 6.0, 0x7c848c, 1.0);
    p.stroke(&[(34.0, -51.4), (35.6, -53.8)], |_| 4.0, 0xf0f4f8, 1.0);
    p.fill(
        &curve(
            &[
                (-24.0, -38.0),
                (-32.0, -46.0),
                (-41.0, -47.0),
                (-37.0, -38.0),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(0x3c6c2c),
                c(0xa8cc54),
                0.5 - (x + 32.0) * 0.03 - (y + 42.0) * 0.06,
            )
        },
    );
    p.stroke(&[(-24.0, -38.0), (-40.0, -46.6)], |_| 0.7, 0x2c4c1c, 0.9);
    p.bead(-6.0, -51.0, 4.0, 0x6c3c1c, 0xc88c4c, 0xffe0a0);
    p.stroke(
        &[
            (-6.0, -51.0),
            (-4.6, -52.4),
            (-7.6, -53.0),
            (-8.0, -50.0),
            (-4.4, -49.4),
        ],
        |_| 0.7,
        0x5c3010,
        0.9,
    );
    p.stroke(
        &[(-9.6, -48.4), (0.0, -47.8), (1.6, -51.0)],
        |_| 1.8,
        0xc8a878,
        1.0,
    );
    p.tilt = 0.0;
    // Mister Pennyfeather, who does not care for being painted
    let (hx, hy) = (50.0, 26.0);
    let neck = [
        (hx - 6.0, 100.0),
        (hx + 6.0, 78.0),
        (hx - 4.0, 56.0),
        (hx + 4.0, 38.0),
        (hx, hy),
    ];
    p.stroke(&neck, |t| 15.0 - 7.0 * t, 0x5c6878, 1.0);
    p.stroke(
        &neck.map(|a| (a.0 - 1.6, a.1)),
        |t| 9.0 - 4.4 * t,
        0xc4ccd8,
        1.0,
    );
    p.stroke(
        &neck.map(|a| (a.0 - 3.0, a.1)),
        |t| 3.0 - 1.2 * t,
        0xf8f8f8,
        0.9,
    );
    for j in 0..5 {
        p.stroke(
            &[
                (hx - 3.0 + (j % 2) as f32 * 3.0, 50.0 + j as f32 * 8.0),
                (hx - 2.0 + (j % 2) as f32 * 3.0, 54.0 + j as f32 * 8.0),
            ],
            |_| 1.4,
            0x2c3444,
            0.9,
        );
    }
    p.fill(
        &curve(
            &[
                (hx + 8.0, hy - 1.0),
                (hx + 2.0, hy - 7.0),
                (hx - 7.0, hy - 6.0),
                (hx - 11.0, hy),
                (hx - 6.0, hy + 5.0),
                (hx + 4.0, hy + 5.0),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(0x8c98a8),
                c(0xf4f8f8),
                0.6 - (x - 50.0) * 0.03 - (y - 26.0) * 0.05,
            )
        },
    );
    p.fill(
        &curve(
            &[
                (hx - 9.0, hy - 2.0),
                (hx - 30.0, hy + 4.0),
                (hx - 9.0, hy + 4.0),
            ],
            false,
        ),
        |_, y| mix(c(0xf0c050), c(0xa86828), ease(25.0, 30.0, y)),
    );
    p.stroke(
        &[(hx - 9.0, hy + 1.2), (hx - 29.0, hy + 4.0)],
        |_| 0.7,
        0x5c3010,
        0.9,
    );
    p.stroke(
        &[
            (hx - 6.0, hy - 5.0),
            (hx + 4.0, hy - 6.6),
            (hx + 14.0, hy - 3.0),
            (hx + 24.0, hy + 5.0),
        ],
        |t| 3.4 * (1.0 - t) + 0.6,
        0x1c2434,
        1.0,
    );
    p.bead(hx - 4.0, hy - 1.4, 2.1, 0x7c5010, 0xf0c040, 0xfff4a0);
    p.soft(hx - 4.2, hy - 1.4, 1.1, 1.1, 0.0, 0x040404, 1.0);
    p.soft(hx - 4.2, hy - 1.4, 0.9, 0.9, 0.0, 0x040404, 1.0);
    p.stroke(
        &[(hx - 7.0, hy - 3.8), (hx - 1.0, hy - 3.0)],
        |_| 1.0,
        0x1c2434,
        0.9,
    );
    p.glow(40.0, 6.0, 60.0, 0xffa860, 0.12);
    p.done(56)
}

/// From the side, as her great-grandmother was painted: flat, on green, with
/// a rose.
fn in_profile() -> Vec<u8> {
    let mut p = Paint::new(|x, y| {
        // a cusped arch, and a garden's worth of sky in it
        let r = ((x - 75.0) / 60.0).abs();
        let top = 14.0 + 34.0 * r.powf(2.6) + 2.4 * (r * 13.0).cos().abs();
        if r < 1.0 && y > top && y < 172.0 {
            let q = mix(c(0x2c7c64), c(0x8cc49c), ease(20.0, 170.0, y));
            let (u, w) = (
                (x + if (y / 15.0) as i32 % 2 == 0 { 7.5 } else { 0.0 }) % 15.0 - 7.5,
                y % 15.0 - 7.5,
            );
            let a = w.atan2(u);
            if u.hypot(w) < 1.8 + 0.9 * (a * 5.0).cos() {
                mix(q, c(0xf8d8a0), 0.4)
            } else {
                q
            }
        } else {
            let (u, w) = (x % 10.0 - 5.0, y % 10.0 - 5.0);
            if u.abs() + w.abs() < 2.4 {
                c(0xe0b050)
            } else {
                c(0x8c2434)
            }
        }
    });
    // her hair, long down her back
    let hair = curve(
        &[
            (58.0, 42.0),
            (74.0, 30.0),
            (94.0, 34.0),
            (106.0, 52.0),
            (108.0, 80.0),
            (112.0, 112.0),
            (122.0, 150.0),
            (122.0, 190.0),
            (80.0, 190.0),
            (82.0, 130.0),
            (78.0, 96.0),
        ],
        true,
    );
    p.on(
        &hair,
        |_, _| c(0x1c1014),
        |p| {
            for j in 0..12 {
                let k = j as f32 * 3.4;
                p.stroke(
                    &[
                        (64.0 + k * 0.5, 40.0),
                        (74.0 + k, 60.0),
                        (78.0 + k, 100.0),
                        (84.0 + k * 1.1, 186.0),
                    ],
                    |_| 0.8,
                    0x54383c,
                    0.8,
                );
            }
        },
    );
    // neck, shoulder, and the arm that holds the rose
    p.fill(
        &curve(
            &[
                (62.0, 100.0),
                (82.0, 92.0),
                (84.0, 118.0),
                (104.0, 132.0),
                (114.0, 160.0),
                (114.0, 190.0),
                (36.0, 190.0),
                (42.0, 150.0),
                (60.0, 128.0),
                (64.0, 116.0),
            ],
            true,
        ),
        |x, _| mix(c(0xdca878), c(0xb47848), ease(60.0, 112.0, x)),
    );
    let sari = curve(
        &[
            (40.0, 148.0),
            (58.0, 141.0),
            (76.0, 140.0),
            (92.0, 124.0),
            (108.0, 130.0),
            (120.0, 160.0),
            (122.0, 192.0),
            (28.0, 192.0),
            (34.0, 162.0),
        ],
        true,
    );
    p.on(
        &sari,
        |x, y| {
            mix(
                c(0xb83c1c),
                c(0xf0883c),
                0.5 + 0.5 * ((x * 0.7 + y) * 0.3).sin(),
            )
        },
        |p| {
            for j in 0..70 {
                let (x, y) = (
                    (j % 10) as f32 * 9.6 + 28.0 + (j / 10 % 2) as f32 * 4.8,
                    126.0 + (j / 10) as f32 * 9.0,
                );
                p.gold(x, y, 1.1);
            }
        },
    );
    p.stroke(
        &[
            (34.0, 160.0),
            (40.0, 148.0),
            (58.0, 141.0),
            (76.0, 140.0),
            (92.0, 124.0),
            (108.0, 130.0),
        ],
        |_| 3.0,
        0xf0c050,
        1.0,
    );
    // the face, all in one line
    let face = [
        (66.0f32, 38.0f32),
        (54.0, 45.0),
        (49.0, 56.0),
        (48.6, 63.0),
        (49.6, 67.0),
        (45.0, 74.0),
        (39.4, 81.6),
        (40.4, 84.6),
        (45.8, 86.0),
        (45.0, 89.0),
        (42.0, 92.0),
        (45.4, 94.6),
        (43.0, 98.0),
        (46.4, 101.4),
        (45.8, 106.0),
        (50.0, 112.0),
        (60.0, 112.0),
        (74.0, 103.0),
        (84.0, 88.0),
        (88.0, 60.0),
        (80.0, 42.0),
    ];
    let line = curve(&face, true);
    p.on(
        &line,
        |x, y| {
            mix(
                c(0xf0c498),
                c(0xc8885c),
                ease(50.0, 92.0, x + (y - 80.0) * 0.12),
            )
        },
        |p| {
            p.soft(58.0, 88.0, 11.0, 9.0, 0.2, 0xdc6c54, 0.5);
            p.soft(62.0, 110.0, 16.0, 5.0, -0.4, 0x9c5c3c, 0.6);
        },
    );
    p.stroke(&face[..17], |_| 0.9, 0x5c2820, 1.0);
    // one eye, long as a fish
    let eye = curve(
        &[
            (51.4, 69.0),
            (56.0, 65.0),
            (63.0, 64.6),
            (71.0, 68.6),
            (63.0, 71.6),
            (55.0, 71.8),
        ],
        true,
    );
    p.on(
        &eye,
        |_, _| c(0xfcf4e8),
        |p| p.bead(58.0, 68.0, 3.7, 0x140806, 0x3c1c10, 0x7c4c24),
    );
    p.stroke(
        &[
            (50.6, 69.4),
            (56.0, 64.8),
            (63.0, 64.4),
            (71.0, 68.4),
            (77.0, 67.0),
        ],
        |t| 2.0 - 1.2 * t,
        0x180a08,
        1.0,
    );
    p.stroke(
        &[(52.0, 70.4), (56.0, 72.0), (63.0, 71.8), (71.0, 68.8)],
        |_| 0.9,
        0x180a08,
        1.0,
    );
    p.stroke(
        &[(50.6, 59.4), (57.0, 55.2), (67.0, 55.6), (76.0, 60.0)],
        |t| 2.2 * (1.0 - t * 0.8),
        0x1c0e0c,
        1.0,
    );
    p.fill(
        &curve(
            &[
                (45.0, 89.0),
                (41.8, 92.2),
                (46.0, 94.0),
                (53.0, 93.4),
                (48.0, 90.6),
            ],
            true,
        ),
        |_, _| c(0xb83038),
    );
    p.fill(
        &curve(
            &[(45.6, 94.6), (43.0, 98.0), (47.4, 99.0), (52.8, 94.2)],
            true,
        ),
        |_, _| c(0xd85050),
    );
    p.stroke(
        &[(46.6, 84.0), (48.6, 82.0), (47.8, 79.4)],
        |_| 0.8,
        0x7c3c2c,
        1.0,
    );
    p.bead(50.4, 53.0, 1.5, 0x8c1020, 0xd42c38, 0xff9080);
    // hair before the ear, and a clear veil
    p.on(
        &curve(
            &[
                (56.0, 43.0),
                (68.0, 32.0),
                (90.0, 36.0),
                (102.0, 60.0),
                (104.0, 96.0),
                (90.0, 96.0),
                (81.0, 84.0),
                (81.0, 66.0),
                (73.0, 51.0),
            ],
            true,
        ),
        |_, _| c(0x201216),
        |p| {
            for j in 0..12 {
                let k = j as f32 * 2.0;
                p.stroke(
                    &[
                        (57.0 + k * 0.4, 42.0 - k * 0.3),
                        (76.0 + k * 0.6, 48.0 - k * 0.4),
                        (84.0 + k, 70.0 - k * 0.2),
                        (88.0 + k * 0.8, 98.0),
                    ],
                    |_| 0.7,
                    0x5c3c3c,
                    0.9,
                );
            }
        },
    );
    let veil = curve(
        &[
            (62.0, 34.0),
            (80.0, 24.0),
            (102.0, 32.0),
            (116.0, 58.0),
            (120.0, 100.0),
            (134.0, 150.0),
            (136.0, 192.0),
            (104.0, 192.0),
            (106.0, 130.0),
            (100.0, 80.0),
            (86.0, 44.0),
        ],
        true,
    );
    p.within(&veil, |p| {
        p.each((0.0, 0.0, 150.0, 190.0), |x, y, was| {
            mix(was, c(0xfcd878), 0.42 + 0.12 * (x * 0.9 + y * 0.2).sin())
        })
    });
    p.stroke(
        &[
            (62.0, 34.0),
            (86.0, 44.0),
            (100.0, 80.0),
            (106.0, 130.0),
            (104.0, 190.0),
        ],
        |_| 2.2,
        0xf0c050,
        1.0,
    );
    // pearls: in the hair, at the ear, four rows at the throat
    p.chain(
        &[(53.0, 47.0), (66.0, 42.0), (84.0, 48.0), (94.0, 62.0)],
        3.0,
        |p, q, _| p.pearl(q.0, q.1, 1.4),
    );
    p.bead(53.0, 48.6, 2.6, 0x0c4434, 0x1c9c6c, 0xc0ffd8);
    p.gold(83.0, 84.0, 3.4);
    p.bead(83.0, 84.0, 1.9, 0x6c0c24, 0xd02c48, 0xffb0a8);
    for j in 0..3 {
        p.pearl(83.0, 90.0 + j as f32 * 4.0, 1.9);
    }
    for j in 0..4 {
        let d = j as f32 * 6.0;
        p.chain(
            &[
                (63.0 - d * 0.5, 117.0 + d),
                (72.0, 124.0 + d * 1.3),
                (86.0 + d * 0.7, 118.0 + d * 0.7),
            ],
            2.8,
            |p, q, k| {
                if k % 5 == 4 {
                    p.bead(q.0, q.1, 1.6, 0x6c0c24, 0xd02c48, 0xffb0a8)
                } else {
                    p.pearl(q.0, q.1, 1.3)
                }
            },
        );
    }
    // her hand, and what is in it
    let hand = curve(
        &[
            (40.0, 186.0),
            (32.0, 160.0),
            (27.0, 146.0),
            (25.0, 138.0),
            (29.0, 135.0),
            (33.0, 139.0),
            (36.0, 134.0),
            (40.0, 137.0),
            (40.0, 148.0),
            (47.0, 164.0),
            (56.0, 188.0),
        ],
        true,
    );
    p.fill(&hand, |x, _| {
        mix(c(0xf0c498), c(0xc0804c), ease(26.0, 54.0, x))
    });
    p.stroke(&[(33.0, 140.0), (34.0, 148.0)], |_| 0.8, 0x7c4030, 0.9);
    p.stroke(
        &[(25.0, 138.0), (27.0, 146.0), (32.0, 160.0), (40.0, 186.0)],
        |_| 0.8,
        0x5c2820,
        1.0,
    );
    for j in 0..3 {
        p.stroke(
            &[
                (34.0 + j as f32 * 1.6, 164.0 + j as f32 * 4.0),
                (48.0 + j as f32 * 1.6, 160.0 + j as f32 * 4.0),
            ],
            |_| 2.0,
            [0xf0c050, 0xb02c38, 0xf0c050][j],
            1.0,
        );
    }
    p.stroke(
        &[(31.0, 146.0), (30.0, 130.0), (27.0, 118.0)],
        |_| 1.4,
        0x1c5434,
        1.0,
    );
    p.fill(
        &curve(
            &[(29.6, 130.0), (37.0, 124.0), (40.0, 126.0), (35.0, 131.0)],
            true,
        ),
        |_, _| c(0x3c8c4c),
    );
    for (r, col) in [(7.4f32, 0xc83058u32), (5.2, 0xe86080), (3.0, 0xfca8b0)] {
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU + r;
            p.bead(
                27.0 + a.cos() * r * 0.55,
                113.0 + a.sin() * r * 0.55,
                r * 0.55,
                0x8c1838,
                col,
                0xffd8d8,
            );
        }
    }
    p.finish(44, 0.0, 1)
}

/// The whole of her, small, on the great lotus.
fn enthroned() -> Vec<u8> {
    let mut p = Paint::new(|x, y| {
        let q = mix(c(0x24483c), c(0x0c1c20), (x - 75.0).hypot(y - 70.0) / 120.0);
        let r = (x - 75.0).hypot(y - 66.0);
        let a = (y - 66.0).atan2(x - 75.0);
        let q = if r < 46.0 + 3.0 * (a * 18.0).cos() {
            mix(c(0xfce8a8), c(0xd8923c), r / 48.0)
        } else {
            mix(q, c(0xf0b050), (1.0 - (r - 46.0) / 50.0).max(0.0) * 0.4)
        };
        if y > 150.0 {
            let k = ((x - 75.0) / (y - 118.0) * 5.0).floor() + ((900.0 / (y - 128.0)).floor());
            mix(
                c(if k as i32 % 2 == 0 {
                    0xc8b494
                } else {
                    0x5c5c5c
                }),
                c(0x141c20),
                (x - 75.0).abs() / 110.0,
            )
        } else {
            q
        }
    });
    // two pillars, and curtains tied back to them
    for s in [-1.0f32, 1.0] {
        let x = |q: f32| 75.0 + s * q;
        p.fill(
            &[
                (x(56.0), 0.0),
                (x(68.0), 0.0),
                (x(68.0), 160.0),
                (x(56.0), 160.0),
            ],
            |px, _| {
                mix(
                    c(0x8c5c3c),
                    c(0xf0d4a8),
                    0.5 + 0.5 * ((px - x(62.0)) * 0.5 + 0.4).cos(),
                )
            },
        );
        for y in [8.0f32, 144.0] {
            p.fill(
                &[
                    (x(53.0), y),
                    (x(71.0), y),
                    (x(68.0), y + 9.0),
                    (x(56.0), y + 9.0),
                ],
                |_, _| c(0xe0b058),
            );
        }
        p.on(
            &curve(
                &[
                    (x(76.0), -4.0),
                    (x(20.0), -4.0),
                    (x(34.0), 18.0),
                    (x(52.0), 44.0),
                    (x(66.0), 78.0),
                    (x(76.0), 80.0),
                ],
                true,
            ),
            |px, y| {
                mix(
                    c(0x6c1430),
                    c(0xd84058),
                    0.5 + 0.5 * ((px - 75.0) * 0.4 * s + y * 0.24).sin(),
                )
            },
            |_| {},
        );
        p.stroke(
            &[
                (x(20.0), -4.0),
                (x(34.0), 18.0),
                (x(52.0), 44.0),
                (x(66.0), 78.0),
            ],
            |_| 2.4,
            0xf0c050,
            1.0,
        );
    }
    // the lotus
    for ring in 0..3 {
        let y = 146.0 + ring as f32 * 7.0;
        for k in -4..=4i32 {
            let (x, w) = (75.0 + k as f32 * 11.4 + (ring % 2) as f32 * 5.7, 8.4);
            p.fill(
                &curve(&[(x, y - 15.0), (x + w, y), (x, y + 9.0), (x - w, y)], true),
                |px, py| {
                    mix(
                        c([0xc05478, 0xd8708c, 0xe890a4][ring]),
                        c(0xffe8e4),
                        ease(y + 5.0, y - 14.0, py) * 0.8 - (px - x).abs() * 0.03,
                    )
                },
            );
        }
    }
    // hair to the seat, then she herself: knees out, one hand up
    p.fill(
        &curve(
            &[
                (75.0, 38.0),
                (90.0, 44.0),
                (96.0, 70.0),
                (99.0, 112.0),
                (51.0, 112.0),
                (54.0, 70.0),
                (60.0, 44.0),
            ],
            true,
        ),
        |x, _| mix(c(0x100a10), c(0x3c2830), 0.5 + 0.5 * (x * 1.3).sin()),
    );
    let skin = |x: f32, y: f32| {
        mix(
            c(0xe8b888),
            c(0xa8683c),
            ease(56.0, 104.0, x + (y - 80.0) * 0.1),
        )
    };
    let legs = curve(
        &[
            (75.0, 116.0),
            (92.0, 116.0),
            (114.0, 128.0),
            (120.0, 140.0),
            (106.0, 149.0),
            (75.0, 152.0),
            (44.0, 149.0),
            (30.0, 140.0),
            (36.0, 128.0),
            (58.0, 116.0),
        ],
        true,
    );
    p.on(
        &legs,
        |x, y| {
            mix(
                c(0x9c2c54),
                c(0xf890a0),
                0.5 + 0.45 * ((x - 75.0).abs() * 0.34 + y * 0.5).sin() - (x - 75.0) * 0.004,
            )
        },
        |p| {
            for d in [0.0f32, 4.0] {
                p.stroke(
                    &[
                        (32.0, 136.0 + d),
                        (56.0, 145.0 + d),
                        (75.0, 147.0 + d),
                        (94.0, 145.0 + d),
                        (118.0, 136.0 + d),
                    ],
                    |_| 1.8,
                    0xf0c050,
                    1.0,
                );
            }
        },
    );
    p.fill(
        &curve(
            &[
                (69.0, 74.0),
                (81.0, 74.0),
                (82.0, 84.0),
                (95.0, 89.0),
                (96.0, 100.0),
                (88.0, 104.0),
                (87.0, 122.0),
                (63.0, 122.0),
                (62.0, 104.0),
                (54.0, 100.0),
                (55.0, 89.0),
                (68.0, 84.0),
            ],
            true,
        ),
        skin,
    );
    p.on(
        &curve(
            &[
                (60.0, 91.0),
                (68.0, 96.0),
                (82.0, 96.0),
                (90.0, 91.0),
                (92.0, 108.0),
                (87.0, 122.0),
                (63.0, 122.0),
                (58.0, 106.0),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(0x9c2c54),
                c(0xf890a0),
                0.5 + 0.4 * (x * 0.4 - y * 0.6).sin(),
            )
        },
        |_| {},
    );
    p.fill(
        &curve(
            &[
                (84.0, 86.0),
                (96.0, 90.0),
                (92.0, 106.0),
                (74.0, 122.0),
                (56.0, 124.0),
                (66.0, 110.0),
            ],
            true,
        ),
        |x, y| mix(c(0xc87c2c), c(0xffe08c), 0.5 + 0.45 * ((x + y) * 0.6).sin()),
    );
    // arms: one on her knee, one held up
    for (v, w) in [
        (
            vec![(94.0, 92.0), (102.0, 108.0), (106.0, 122.0), (111.0, 131.0)],
            6.4,
        ),
        (
            vec![(56.0, 92.0), (46.0, 106.0), (40.0, 101.0), (39.0, 86.0)],
            6.4,
        ),
    ] {
        p.stroke(&v, |t| w - 2.0 * t, 0xc88c5c, 1.0);
        p.stroke(
            &v.iter().map(|q| (q.0 - 1.0, q.1 - 0.6)).collect::<Vec<_>>(),
            |t| (w - 2.0 * t) * 0.45,
            0xecc094,
            0.8,
        );
    }
    p.fill(
        &curve(
            &[
                (35.6, 87.0),
                (35.0, 78.0),
                (37.0, 74.0),
                (40.6, 74.0),
                (42.6, 79.0),
                (42.4, 87.0),
            ],
            true,
        ),
        skin,
    );
    p.stroke(&[(42.0, 85.0), (45.0, 80.0)], |_| 2.0, 0xdca474, 1.0);
    for (x, y) in [(39.0, 91.0), (39.4, 95.0), (107.4, 124.0), (105.6, 120.0)] {
        p.stroke(&[(x - 3.4, y), (x + 3.4, y + 0.4)], |_| 1.7, 0xf0c050, 1.0);
    }
    // the head
    p.fill(
        &curve(
            &whole(&[
                (0.0, 43.0),
                (8.6, 46.0),
                (11.0, 56.0),
                (9.4, 67.0),
                (4.0, 75.0),
                (0.0, 76.4),
            ])
            .iter()
            .map(|q| (75.0 + q.0, q.1))
            .collect::<Vec<_>>(),
            true,
        ),
        |x, y| {
            mix(
                c(0xf4cc9c),
                c(0xb87c4c),
                ease(64.0, 90.0, x + (y - 60.0) * 0.1),
            )
        },
    );
    for s in [-1.0f32, 1.0] {
        let x = |q: f32| 75.0 + s * q;
        p.stroke(
            &[(x(1.8), 59.4), (x(4.6), 58.0), (x(8.6), 59.0)],
            |_| 1.4,
            0x1c0c0a,
            1.0,
        );
        p.soft(x(4.8), 60.4, 2.2, 1.7, 0.0, 0x200c08, 1.0);
        p.stroke(
            &[(x(1.8), 55.4), (x(5.0), 54.0), (x(9.0), 55.8)],
            |_| 1.0,
            0x2c1410,
            0.9,
        );
        p.soft(x(6.0), 66.0, 3.4, 2.4, 0.0, 0xd8604c, 0.35);
        p.fill(
            &curve(
                &[
                    (75.0, 41.0),
                    (x(9.0), 43.0),
                    (x(13.4), 54.0),
                    (x(13.0), 70.0),
                    (x(10.4), 60.0),
                    (x(7.6), 50.0),
                    (75.0, 47.0),
                ],
                true,
            ),
            |_, _| c(0x1c1016),
        );
        p.gold(x(12.2), 69.0, 1.8);
        p.pearl(x(12.2), 72.6, 1.3);
    }
    p.stroke(
        &[(74.6, 59.0), (74.0, 65.0), (75.6, 65.6)],
        |_| 0.8,
        0x9c5c38,
        0.9,
    );
    p.stroke(
        &[(71.4, 69.4), (75.0, 70.6), (78.6, 69.4)],
        |t| 0.8 + 1.4 * (t * PI).sin(),
        0xb83444,
        1.0,
    );
    p.bead(75.0, 53.0, 1.0, 0x8c1020, 0xd42c38, 0xff9080);
    // the crown: as tall as she could be talked into
    p.on(
        &curve(
            &[
                (63.0, 45.0),
                (75.0, 41.0),
                (87.0, 45.0),
                (84.0, 34.0),
                (78.0, 24.0),
                (75.0, 15.0),
                (72.0, 24.0),
                (66.0, 34.0),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(0x9c5414),
                c(0xffe08c),
                0.6 - (x - 75.0) * 0.05 + 0.2 * (y * 1.2).sin(),
            )
        },
        |_| {},
    );
    p.bead(75.0, 37.0, 2.4, 0x6c0c24, 0xd02c48, 0xffb0a8);
    p.pearl(75.0, 15.0, 1.7);
    for r in 0..3 {
        let d = r as f32 * 4.0;
        p.chain(
            &[
                (68.0 - d, 84.0 + d * 0.5),
                (75.0, 90.0 + d * 1.5),
                (82.0 + d, 84.0 + d * 0.5),
            ],
            2.0,
            |p, q, _| {
                if r == 1 {
                    p.pearl(q.0, q.1, 0.9)
                } else {
                    p.gold(q.0, q.1, 1.0)
                }
            },
        );
    }
    // lamps on the floor, and what they do to it
    for (x, y) in [(20.0, 172.0), (130.0, 172.0), (44.0, 179.0), (106.0, 179.0)] {
        p.glow(x, y - 4.0, 22.0, 0xffa040, 0.6);
        p.soft(x, y - 5.0, 2.0, 5.0, 0.0, 0xffffd0, 1.0);
        p.fill(
            &curve(
                &[
                    (x - 5.0, y),
                    (x + 5.0, y),
                    (x + 2.6, y + 3.4),
                    (x - 2.6, y + 3.4),
                ],
                true,
            ),
            |_, _| c(0xa85c28),
        );
    }
    p.finish(56, 7.0, 1)
}

/// As she is pasted up on walls: seven inks, eyes shut, and the sun behind.
fn poster() -> Vec<u8> {
    const INK: u32 = 0x141c34;
    let mut p = Paint::new(|x, y| {
        let a = (y - 96.0).atan2(x - 75.0);
        let r = (x - 75.0).hypot(y - 96.0);
        if r < 62.0 {
            c(0xf4603c)
        } else if ((a / TAU * 36.0).floor() as i32).rem_euclid(2) == 0 {
            c(0xf8c84c)
        } else {
            c(0xfcecc8)
        }
    });
    // hair: two great wings, cut straight
    let hair = curve(
        &whole(&[
            (0.0, 24.0),
            (22.0, 27.0),
            (38.0, 44.0),
            (43.0, 74.0),
            (41.0, 112.0),
            (0.0, 116.0),
        ])
        .iter()
        .map(|q| (75.0 + q.0, q.1))
        .collect::<Vec<_>>(),
        true,
    );
    p.fill(&hair, |_, _| c(INK));
    for s in [-1.0f32, 1.0] {
        for j in 0..4 {
            let k = j as f32 * 4.4;
            p.stroke(
                &[
                    (75.0 + s * (6.0 + k * 0.6), 28.0 + k * 0.4),
                    (75.0 + s * (24.0 + k), 44.0),
                    (75.0 + s * (27.0 + k), 76.0),
                    (75.0 + s * (25.0 + k), 110.0),
                ],
                |_| 0.9,
                0x2c7c94,
                1.0,
            );
        }
    }
    // each side of her its own colour: one in the sun, one in the shade
    let lit = |x: f32| if x < 75.0 { c(0xf8c89c) } else { c(0xc46c50) };
    p.fill(
        &[(66.0, 104.0), (84.0, 104.0), (84.0, 138.0), (66.0, 138.0)],
        |x, _| if x < 78.0 { c(0xc46c50) } else { c(0x8c3c44) },
    );
    p.fill(
        &curve(
            &whole(&[
                (0.0, 132.0),
                (10.0, 132.0),
                (34.0, 142.0),
                (56.0, 152.0),
                (64.0, 192.0),
                (0.0, 194.0),
            ])
            .iter()
            .map(|q| (75.0 + q.0, q.1))
            .collect::<Vec<_>>(),
            true,
        ),
        |x, _| if x < 75.0 { c(0xf0ac7c) } else { c(0xb05c48) },
    );
    // the sari: bands, and only bands
    p.fill(
        &[
            (10.0, 190.0),
            (14.0, 172.0),
            (75.0, 166.0),
            (104.0, 141.0),
            (136.0, 158.0),
            (146.0, 190.0),
        ],
        |x, y| {
            let k = ((x * 0.55 + y - 180.0) / 6.0).floor() as i32;
            match k.rem_euclid(4) {
                0 => c(0xf8c84c),
                2 => c(INK),
                _ => c(0x1c8c94),
            }
        },
    );
    let face = curve(
        &whole(&[
            (0.0, 46.0),
            (15.0, 48.0),
            (24.0, 60.0),
            (25.0, 82.0),
            (20.0, 100.0),
            (9.0, 114.0),
            (0.0, 118.0),
        ])
        .iter()
        .map(|q| (75.0 + q.0, q.1))
        .collect::<Vec<_>>(),
        true,
    );
    p.on(
        &face,
        |x, _| lit(x),
        |p| {
            p.fill(
                &curve(
                    &[(75.0, 70.0), (70.0, 92.0), (75.0, 95.0), (80.0, 92.0)],
                    true,
                ),
                |x, _| if x < 75.0 { c(0xf8c89c) } else { c(0x8c3c44) },
            );
            p.fill(
                &curve(
                    &[(48.0, 86.0), (62.0, 92.0), (54.0, 112.0), (48.0, 112.0)],
                    true,
                ),
                |_, _| c(0xf49c78),
            );
        },
    );
    for s in [-1.0f32, 1.0] {
        let x = |q: f32| 75.0 + s * q;
        // eyes shut, and quite content about it
        p.stroke(
            &[
                (x(5.4), 78.0),
                (x(10.0), 82.4),
                (x(16.0), 82.0),
                (x(22.0), 76.0),
            ],
            |t| 1.2 + 1.8 * (t * PI).sin(),
            INK,
            1.0,
        );
        for j in 0..4 {
            let q = 9.6 + j as f32 * 3.8;
            p.stroke(
                &[
                    (x(q), 81.6 - j as f32 * 0.8),
                    (x(q + 1.6 + j as f32 * 0.6), 86.0 - j as f32 * 1.4),
                ],
                |_| 1.0,
                INK,
                1.0,
            );
        }
        p.fill(
            &curve(
                &[
                    (x(5.6), 73.6),
                    (x(12.0), 70.4),
                    (x(21.0), 73.6),
                    (x(12.0), 78.0),
                ],
                true,
            ),
            |_, _| c(0x1c8c94),
        );
        p.stroke(
            &[(x(4.0), 68.0), (x(11.0), 62.8), (x(22.0), 67.0)],
            |t| 2.4 - 1.6 * t,
            INK,
            1.0,
        );
        // discs at her ears, one in another
        for (r, col) in [(8.0, 0xf8c84c), (5.6, INK), (3.6, 0xf4603c)] {
            p.fill(
                &(0..32)
                    .map(|k| (k as f32 / 32.0 * TAU).sin_cos())
                    .map(|(a, b)| (x(30.0) + a * r, 104.0 + b * r))
                    .collect::<Vec<_>>(),
                |_, _| c(col),
            );
        }
    }
    p.fill(
        &curve(
            &[
                (66.0, 103.0),
                (72.4, 100.0),
                (75.0, 101.4),
                (77.6, 100.0),
                (84.0, 103.0),
                (75.0, 104.6),
            ],
            true,
        ),
        |_, _| c(0xb01c38),
    );
    p.fill(
        &curve(
            &[(67.0, 104.0), (75.0, 105.4), (83.0, 104.0), (75.0, 109.6)],
            true,
        ),
        |_, _| c(0xe83c4c),
    );
    p.fill(
        &(0..24)
            .map(|k| (k as f32 / 24.0 * TAU).sin_cos())
            .map(|(a, b)| (75.0 + a * 2.4, 60.0 + b * 2.4))
            .collect::<Vec<_>>(),
        |_, _| c(0xb01c38),
    );
    // the crown is a lotus, ruled with a ruler
    for k in [-3i32, 3, -2, 2, -1, 1, 0] {
        let a = k as f32 * 0.27;
        let at = |u: f32, w: f32| {
            (
                75.0 + a.sin() * (w + 22.0) + a.cos() * u,
                62.0 - a.cos() * (w + 22.0) + a.sin() * u,
            )
        };
        let h = 26.0 - 2.0 * k.abs() as f32;
        p.fill(
            &curve(
                &[
                    at(0.0, 0.0),
                    at(7.0, h * 0.5),
                    at(0.0, h),
                    at(-7.0, h * 0.5),
                ],
                true,
            ),
            |_, _| c(if k % 2 == 0 { 0xfcecc8 } else { 0xf4849c }),
        );
        p.stroke(
            &[at(0.0, 0.0), at(7.0, h * 0.5), at(0.0, h)],
            |_| 1.0,
            INK,
            1.0,
        );
        p.stroke(
            &[at(0.0, 0.0), at(-7.0, h * 0.5), at(0.0, h)],
            |_| 1.0,
            INK,
            1.0,
        );
    }
    for (r, col) in [(27.0f32, 0xf8c84c), (30.6, INK)] {
        p.stroke(
            &(-6..=6)
                .map(|k| k as f32 * 0.16)
                .map(|a| (75.0 + a.sin() * r, 73.0 - a.cos() * r))
                .collect::<Vec<_>>(),
            |_| 2.4,
            col,
            1.0,
        );
    }
    for (r, w, col) in [
        (17.0f32, 3.4, 0xf8c84cu32),
        (21.6, 3.0, 0xe83c4c),
        (26.0, 3.4, 0xf8c84c),
    ] {
        p.stroke(
            &(-6..=6)
                .map(|k| k as f32 * 0.19)
                .map(|a| (75.0 + a.sin() * r, 126.0 + a.cos() * r))
                .collect::<Vec<_>>(),
            |_| w,
            col,
            1.0,
        );
    }
    p.finish(16, 0.0, 1)
}

/// A long way off, at sunrise, on the one she always takes.
fn on_elephant() -> Vec<u8> {
    let mut p = Paint::new(|x, y| {
        let q = if y < 60.0 {
            mix(c(0x5c5c94), c(0xe88c80), y / 60.0)
        } else {
            mix(c(0xe88c80), c(0xfce0a0), (y - 60.0) / 60.0)
        };
        let d = (x - 104.0).hypot(y - 76.0);
        let q = if d < 25.0 {
            c(0xfff4d0)
        } else {
            mix(q, c(0xffe8a8), (1.0 - (d - 25.0) / 60.0).max(0.0) * 0.6)
        };
        let hill = |k: f32, h: f32, a: f32| {
            h + a * (x * 0.045 + k).sin() + a * 0.4 * (x * 0.13 + k * 2.0).sin()
        };
        // far hills, a palace on one, and the river
        let dome = [(24.0, 92.0, 7.0), (38.0, 96.0, 5.0), (12.0, 97.0, 4.0)]
            .iter()
            .any(|t: &(f32, f32, f32)| {
                (x - t.0).hypot(y - t.1) < t.2
                    || ((x - t.0).abs() < t.2 * 0.84 && y > t.1)
                    || ((x - t.0).abs() < 0.6 && y > t.1 - t.2 * 1.8 && y < t.1)
            });
        if y > 152.0 {
            let g = noise((x * 0.7).floor(), (y * 0.7).floor());
            mix(
                mix(c(0x7c5030), c(0x3c2828), (y - 152.0) / 34.0),
                c(0xe8a860),
                if g > 0.86 { 0.5 } else { 0.0 },
            )
        } else if y > 134.0 {
            mix(
                c(0xf4c088),
                c(0xb8707c),
                0.5 + 0.5 * (y * 2.1 + (x * 0.2).sin()).sin(),
            )
        } else if y > hill(2.0, 124.0, 5.0) {
            c(0x8c5470)
        } else if dome && y < 126.0 {
            c(0xb06c80)
        } else if y > hill(0.3, 108.0, 7.0) {
            c(0xc47c84)
        } else {
            q
        }
    });
    // the elephant, walking to the left
    let hide = |x: f32, y: f32| {
        mix(
            c(0x8c7c88),
            c(0x3c3044),
            ease(76.0, 150.0, y) * 0.8
                + (30.0 - x) * 0.002
                + 0.08 * (x * 0.7).sin() * (y * 0.5).sin(),
        )
    };
    for (v, far) in [
        (
            vec![(62.0, 124.0), (74.0, 124.0), (74.0, 164.0), (60.0, 164.0)],
            true,
        ),
        (
            vec![
                (100.0, 124.0),
                (116.0, 124.0),
                (110.0, 165.0),
                (97.0, 165.0),
            ],
            true,
        ),
        (
            vec![(48.0, 122.0), (64.0, 124.0), (58.0, 170.0), (43.0, 170.0)],
            false,
        ),
        (
            vec![
                (110.0, 118.0),
                (126.0, 116.0),
                (128.0, 170.0),
                (113.0, 170.0),
            ],
            false,
        ),
    ] {
        p.fill(&v, |x, y| if far { c(0x3c2c40) } else { hide(x, y) });
        if !far {
            for k in 0..3 {
                p.soft(
                    v[3].0 + 3.0 + k as f32 * 4.6,
                    169.0,
                    1.9,
                    1.6,
                    0.0,
                    0xe0c8b0,
                    0.9,
                );
            }
        }
    }
    p.fill(
        &curve(
            &[
                (44.0, 100.0),
                (54.0, 84.0),
                (82.0, 78.0),
                (112.0, 82.0),
                (127.0, 98.0),
                (128.0, 124.0),
                (112.0, 136.0),
                (74.0, 138.0),
                (50.0, 130.0),
            ],
            true,
        ),
        hide,
    );
    p.stroke(
        &[(126.0, 100.0), (132.0, 116.0), (130.0, 134.0)],
        |t| 2.6 - 1.4 * t,
        0x4c3c50,
        1.0,
    );
    p.fill(
        &curve(
            &[
                (22.0, 96.0),
                (28.0, 80.0),
                (42.0, 76.0),
                (56.0, 84.0),
                (60.0, 104.0),
                (50.0, 120.0),
                (34.0, 120.0),
                (24.0, 110.0),
            ],
            true,
        ),
        hide,
    );
    p.stroke(
        &[
            (27.0, 104.0),
            (21.0, 122.0),
            (18.0, 142.0),
            (12.0, 154.0),
            (6.0, 150.0),
        ],
        |t| 12.0 - 8.0 * t,
        0x6c5c6c,
        1.0,
    );
    p.stroke(
        &[(25.0, 104.0), (18.8, 122.0), (16.0, 142.0), (11.0, 152.0)],
        |t| 3.0 - 2.0 * t,
        0x9c8c94,
        0.8,
    );
    p.stroke(
        &[(31.0, 116.0), (25.0, 127.0), (13.0, 128.0)],
        |t| 4.4 - 3.0 * t,
        0xf8ecd0,
        1.0,
    );
    p.fill(
        &curve(
            &[
                (46.0, 86.0),
                (62.0, 84.0),
                (70.0, 98.0),
                (64.0, 118.0),
                (54.0, 122.0),
                (46.0, 104.0),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(0x7c6878),
                c(0xb08c90),
                ease(110.0, 86.0, y) - (x - 56.0) * 0.02,
            )
        },
    );
    p.stroke(
        &[(28.0, 97.0), (31.0, 95.4), (34.0, 97.0)],
        |_| 1.4,
        0x140c14,
        1.0,
    );
    // paint on its brow, and what it has on
    p.fill(
        &curve(
            &[
                (25.0, 86.0),
                (34.0, 77.0),
                (46.0, 77.0),
                (42.0, 88.0),
                (31.0, 102.0),
            ],
            true,
        ),
        |x, y| mix(c(0xb8283c), c(0xf0785c), 0.5 + 0.5 * ((x + y) * 0.9).sin()),
    );
    p.chain(
        &[(25.0, 88.0), (31.0, 102.0), (42.0, 89.0), (46.0, 78.0)],
        3.0,
        |p, q, _| p.gold(q.0, q.1, 1.3),
    );
    let cloth = curve(
        &[
            (66.0, 80.0),
            (84.0, 76.0),
            (108.0, 79.0),
            (112.0, 104.0),
            (111.0, 128.0),
            (88.0, 132.0),
            (68.0, 128.0),
            (65.0, 104.0),
        ],
        true,
    );
    p.on(
        &cloth,
        |x, y| {
            mix(
                c(0x8c1c40),
                c(0xe0484c),
                0.55 - (x - 88.0) * 0.01 + 0.1 * (y * 0.5).sin(),
            )
        },
        |p| {
            for j in 0..24 {
                let (x, y) = (70.0 + (j % 6) as f32 * 7.6, 90.0 + (j / 6) as f32 * 8.0);
                p.gold(x, y, 1.4);
            }
            for d in [0.0f32, 5.0] {
                p.stroke(
                    &[(64.0, 121.0 + d), (88.0, 126.0 + d), (113.0, 121.0 + d)],
                    |_| 2.0,
                    0xf4c850,
                    1.0,
                );
            }
        },
    );
    // the seat, and its roof on four sticks
    for x in [70.0f32, 106.0] {
        p.stroke(&[(x, 82.0), (x, 34.0)], |_| 2.2, 0xe0a83c, 1.0);
    }
    p.fill(
        &curve(
            &[(64.0, 82.0), (66.0, 70.0), (110.0, 70.0), (112.0, 82.0)],
            true,
        ),
        |_, y| mix(c(0xfcd878), c(0x9c5c1c), (y - 68.0) / 15.0),
    );
    // she: upright, in white, looking where they are going
    p.fill(
        &curve(
            &[
                (90.0, 38.0),
                (99.0, 42.0),
                (102.0, 58.0),
                (104.0, 72.0),
                (88.0, 72.0),
                (88.0, 52.0),
            ],
            true,
        ),
        |_, _| c(0x1c1016),
    );
    p.fill(
        &curve(
            &[
                (80.0, 72.0),
                (79.0, 62.0),
                (84.0, 55.0),
                (94.0, 55.0),
                (101.0, 62.0),
                (102.0, 72.0),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(0xfff4e8),
                c(0xc88c9c),
                0.5 + 0.4 * ((x + y) * 0.7).sin() + (x - 90.0) * 0.02,
            )
        },
    );
    p.fill(
        &[(87.0, 50.0), (93.0, 50.0), (93.0, 57.0), (87.0, 57.0)],
        |_, _| c(0xa8683c),
    );
    p.fill(
        &curve(
            &[
                (88.0, 38.0),
                (84.0, 41.0),
                (83.0, 44.4),
                (81.0, 47.0),
                (83.0, 48.2),
                (83.2, 51.0),
                (86.0, 53.0),
                (93.0, 50.0),
                (94.0, 42.0),
            ],
            true,
        ),
        |x, _| mix(c(0xf4c494), c(0xb07448), ease(82.0, 94.0, x)),
    );
    p.stroke(&[(84.0, 44.6), (87.4, 44.8)], |_| 1.2, 0x140808, 1.0);
    p.stroke(&[(82.8, 50.0), (85.4, 49.8)], |_| 1.0, 0xb83040, 1.0);
    p.fill(
        &curve(
            &[
                (84.0, 40.0),
                (90.0, 35.0),
                (98.0, 39.0),
                (97.0, 52.0),
                (92.0, 51.0),
                (90.0, 43.0),
            ],
            true,
        ),
        |_, _| c(0x201218),
    );
    p.stroke(
        &[(84.0, 39.6), (90.0, 36.0), (97.0, 38.4)],
        |_| 2.6,
        0xf4c850,
        1.0,
    );
    p.pearl(92.6, 50.0, 1.2);
    p.stroke(
        &[(82.0, 61.0), (76.0, 66.0), (71.0, 62.0)],
        |_| 2.8,
        0xd09c6c,
        1.0,
    );
    let roof = curve(
        &[
            (60.0, 38.0),
            (64.0, 29.0),
            (76.0, 20.0),
            (88.0, 11.0),
            (100.0, 20.0),
            (112.0, 29.0),
            (116.0, 38.0),
        ],
        false,
    );
    p.on(
        &roof,
        |x, y| {
            mix(
                c(0xfce08c),
                c(0xa8541c),
                ease(70.0, 116.0, x) * 0.7 + 0.14 * (y * 1.4).sin(),
            )
        },
        |_| {},
    );
    p.gold(88.0, 9.0, 2.4);
    p.chain(
        &[(61.0, 39.0), (88.0, 40.0), (115.0, 39.0)],
        4.0,
        |p, q, _| p.bead(q.0, q.1 + 1.0, 1.7, 0x6c0c24, 0xd02c48, 0xffb0a8),
    );
    // birds, that were asleep
    for (x, y) in [
        (28.0, 34.0),
        (38.0, 28.0),
        (20.0, 24.0),
        (134.0, 40.0),
        (48.0, 40.0),
    ] {
        p.stroke(
            &[(x - 4.0, y - 1.6), (x, y), (x + 4.0, y - 2.0)],
            |t| 0.6 + 0.9 * (t * PI).sin(),
            0x3c2c4c,
            1.0,
        );
    }
    p.finish(48, 6.0, 1)
}

/// Somebody, seated: turned a little to one side, and in no hurry.

/// Somebody who sits for her portrait, and has never been: how to make
/// another is in `docs/portraits.md`.
#[derive(Clone, Copy)]
struct Made {
    /// 25 by the wall, 26 before the gold, 27 by night
    back: usize,
    skin: [u32; 6],
    iris: u32,
    lips: [u32; 3],
    /// the brows: which, and how thick
    brow: u8,
    thick: f32,
    teeth: bool,
    veil: Option<[u32; 3]>,
    sari: [u32; 4],
    /// 0 nothing, 1 jasmine, 2 marigolds, 3 a crown
    head: u8,
    ring: bool,
    grey: bool,
    flip: bool,
    push: &'static [(f32, f32, f32, f32, f32, f32, f32)],
}
#[allow(dead_code)]
const FAIR: [u32; 6] = [0x6c3c26, 0xa46a46, 0xce9468, 0xe8b68c, 0xfcdcb8, 0xe08468];
#[allow(dead_code)]
const WARM: [u32; 6] = [0x643018, 0x985a32, 0xc0804c, 0xdca26c, 0xf6cc98, 0xd87050];
#[allow(dead_code)]
const DEEP: [u32; 6] = [0x40200f, 0x744426, 0x9c643c, 0xbc8456, 0xe4b080, 0xb85c40];
#[allow(dead_code)]
const ROSE: [u32; 3] = [0xc87468, 0xa0564c, 0xac5c50];
#[allow(dead_code)]
const PLUM: [u32; 3] = [0xac5c58, 0x7c3c40, 0x884444];
#[allow(dead_code)]
const GOLDEN: [u32; 6] = [0x5c2e18, 0x925832, 0xba7c4c, 0xd89e6c, 0xf4ca98, 0xd06c4c];
#[allow(dead_code)]
const LIGHT: [u32; 6] = [0x6c3c26, 0xa86e4a, 0xd09870, 0xeaba94, 0xfce0c0, 0xe08c70];
/// Sujavani Lilavati, Empress of the Lotus Throne, under her mango tree.
const SUJAVANI: Made = Made {
    back: 25,
    skin: LIGHT,
    iris: 0x5c3418,
    lips: ROSE,
    brow: 1,
    thick: 1.05,
    teeth: true,
    veil: None,
    sari: [0x0c4c50, 0x3cac98, 0xf0b850, 0xd0905c],
    head: 2,
    ring: true,
    grey: false,
    flip: true,
    push: &[
        (65.0, 106.0, 18.0, 0.0, 0.0, 1.1, 1.04),
        (64.0, 90.0, 15.0, 0.0, -0.8, 1.0, 0.86),
        (66.0, 116.0, 30.0, 0.0, -1.0, 0.97, 0.98),
        (52.0, 71.0, 13.0, 0.0, 0.0, 1.12, 1.24),
        (84.0, 76.6, 15.0, 0.0, 0.0, 1.1, 1.24),
        (90.0, 96.0, 22.0, 1.8, -1.0, 1.0, 1.0),
    ],
};
/// Kamakshi, who was her nurse, and still is.
const KAMAKSHI: Made = Made {
    back: 26,
    skin: FAIR,
    iris: 0x5c3c24,
    lips: PLUM,
    brow: 0,
    thick: 1.0,
    teeth: false,
    veil: Some([0x0c3c30, 0x3c9c74, 0xf0c050]),
    sari: [0x0c3c30, 0x3c9c74, 0xf0c050, 0x8c5c20],
    head: 0,
    ring: false,
    grey: true,
    flip: false,
    push: &[
        (68.0, 112.0, 38.0, 0.0, 1.4, 1.06, 1.0),
        (50.0, 108.0, 18.0, -1.8, 1.4, 1.0, 1.0),
        (88.0, 110.0, 18.0, 1.8, 1.4, 1.0, 1.0),
        (64.0, 86.0, 18.0, 0.0, 0.8, 0.9, 1.06),
        (65.0, 106.0, 14.0, 0.0, 0.0, 1.04, 0.86),
        (84.0, 76.0, 13.0, 0.0, 0.4, 1.0, 0.92),
    ],
};

fn sitting(m: &Made) -> Vec<u8> {
    let (n, teeth, veil) = (m.back, m.teeth, m.veil.is_some());
    let mut p = Paint::new(|x, y| match n {
        25 => {
            // a white wall in the sun, and the shadow of leaves on it
            let q = mix(c(0xf4f0e4), c(0xc8ccc8), ease(20.0, 180.0, y + x * 0.3));
            let s = (x * 0.16 + (y * 0.1).sin()).sin() * (y * 0.13 + (x * 0.07).cos() * 2.0).sin();
            mix(q, c(0x98a8b0), ease(0.25, 0.5, s) * 0.45)
        }
        26 => {
            let r = (x - 75.0).hypot(y - 66.0);
            let a = (y - 66.0).atan2(x - 75.0);
            let q = mix(c(0x7c2438), c(0x2c1020), (x - 75.0).hypot(y - 70.0) / 120.0);
            match r {
                ..67.0 => mix(
                    c(0xf0b858),
                    c(0xa85c2c),
                    (r - 30.0) / 40.0 + 0.12 * (a * 40.0).sin(),
                ),
                ..69.0 => c(0xfce8a0),
                _ if r < 78.0 + 3.0 * (a * 24.0).cos() => c(0xc8803c),
                _ => q,
            }
        }
        _ => {
            let mut q = mix(c(0x181c44), c(0x4c2c54), ease(0.0, 186.0, y));
            for j in 0..15 {
                let (lx, ly, lr) = (
                    noise(j as f32, 41.0) * 150.0,
                    noise(j as f32, 42.0) * 150.0,
                    3.0 + 5.0 * noise(j as f32, 43.0),
                );
                let d = (x - lx).hypot(y - ly) / lr;
                q = mix(q, c(0xffa048), (1.0 - d / 4.0).max(0.0).powi(2) * 0.8);
                q = mix(q, c(0xffdc90), ease(1.05, 0.8, d) * 0.7);
            }
            q
        }
    });
    let leaf = |p: &mut Paint, x: f32, y: f32, a: f32, l: f32, lit: f32| {
        let at = |u: f32, w: f32| (x + a.cos() * u - a.sin() * w, y + a.sin() * u + a.cos() * w);
        p.on(
            &curve(
                &[
                    at(0.0, 0.0),
                    at(l * 0.35, l * 0.15),
                    at(l * 0.75, l * 0.11),
                    at(l, 0.0),
                    at(l * 0.7, -l * 0.12),
                    at(l * 0.3, -l * 0.14),
                ],
                true,
            ),
            |px, py| {
                mix(
                    c(0x24502c),
                    c(0x9ccc4c),
                    lit + 0.12 * ((px - x) * 0.9 - (py - y) * 0.6).sin(),
                )
            },
            |p| p.stroke(&[at(0.0, 0.0), at(l, 0.0)], |_| 0.7, 0xd4e88c, 0.7),
        );
    };
    if n == 25 {
        p.stroke(
            &[
                (154.0, 34.0),
                (120.0, 20.0),
                (84.0, 8.0),
                (40.0, 10.0),
                (-4.0, 26.0),
            ],
            |t| 8.0 - 5.0 * t,
            0x5c4438,
            1.0,
        );
        p.stroke(
            &[(154.0, 32.0), (120.0, 18.0), (84.0, 6.6), (40.0, 9.0)],
            |t| 2.4 - 1.6 * t,
            0x9c8068,
            0.8,
        );
        for j in 0..34 {
            let r = |k: f32| noise(j as f32, k);
            let x = r(51.0) * 160.0 - 6.0;
            leaf(
                &mut p,
                x,
                r(52.0) * 24.0
                    + if (30.0..120.0).contains(&x) {
                        -8.0
                    } else {
                        6.0
                    },
                0.7 + r(53.0) * 1.8,
                18.0 + 10.0 * r(54.0),
                0.2 + 0.7 * r(55.0),
            );
        }
        for (x, y) in [(16.0, 52.0), (134.0, 58.0)] {
            p.stroke(&[(x, y - 22.0), (x, y)], |_| 0.9, 0x4c6c34, 1.0);
            p.fill(
                &curve(
                    &[
                        (x, y - 2.0),
                        (x + 6.0, y + 3.0),
                        (x + 5.0, y + 12.0),
                        (x - 1.0, y + 16.0),
                        (x - 6.0, y + 9.0),
                        (x - 5.0, y + 1.0),
                    ],
                    true,
                ),
                |px, py| {
                    mix(
                        c(0x5c9438),
                        c(0xe0dc70),
                        0.5 - (px - x) * 0.07 - (py - y - 7.0) * 0.03,
                    )
                },
            );
        }
    }
    let [deep, dark, mid, lit, high, blush] = m.skin;
    let skin = Skin {
        deep,
        dark,
        mid,
        lit,
        high,
        blush,
    };
    // (one stands a little nearer than for the others)
    (p.zoom, p.at) = (1.16, (-12.5, -9.0));
    // ---- hair, behind: to the shoulder, one end of it flicked out
    let hair = curve(
        &[
            (84.0, 15.5),
            (70.0, 19.0),
            (54.0, 26.0),
            (44.0, 40.0),
            (40.0, 54.0),
            (38.0, 76.0),
            (36.0, 98.0),
            (30.0, 118.0),
            (22.0, 136.0),
            (8.0, 146.0),
            (20.0, 151.0),
            (40.0, 152.0),
            (60.0, 146.0),
            (96.0, 148.0),
            (104.0, 162.0),
            (124.0, 168.0),
            (142.0, 162.0),
            (148.0, 146.0),
            (145.0, 126.0),
            (139.0, 102.0),
            (133.0, 78.0),
            (126.0, 54.0),
            (116.0, 34.0),
            (101.0, 20.0),
        ],
        true,
    );
    p.on(
        &hair,
        |x, _| mix(c(0x100c12), c(0x1c161c), x / 150.0),
        |p| {
            for j in 0..9 {
                let k = j as f32 * 2.2;
                p.stroke(
                    &[
                        (46.0 + k * 0.5, 60.0),
                        (41.0 + k, 100.0),
                        (32.0 + k * 1.5, 126.0),
                        (12.0 + k * 3.0, 146.0 + (k * 0.2).sin()),
                    ],
                    |_| 0.8,
                    [0x4c3c44, 0x2c2028, 0x0c080c][j % 3],
                    0.8,
                );
            }
        },
    );
    // ---- neck and shoulders
    p.on(
        &curve(
            &[
                (56.0, 112.0),
                (93.0, 112.0),
                (92.0, 138.0),
                (104.0, 148.0),
                (134.0, 158.0),
                (146.0, 178.0),
                (148.0, 192.0),
                (6.0, 192.0),
                (9.0, 174.0),
                (22.0, 158.0),
                (50.0, 149.0),
                (60.0, 138.0),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(skin.dark),
                c(skin.lit),
                0.72 - (x - 70.0).abs() * 0.004
                    - (x - 60.0).max(0.0) * 0.006
                    - (y - 160.0).max(0.0) * 0.004,
            )
        },
        |p| {
            p.soft(76.0, 122.0, 26.0, 15.0, 0.1, skin.deep, 0.95);
            p.soft(88.0, 136.0, 8.0, 18.0, -0.2, skin.deep, 0.6);
            p.soft(68.0, 142.0, 4.0, 12.0, 0.2, skin.high, 0.35);
            for s in [-1.0f32, 1.0] {
                p.stroke(
                    &[
                        (76.0 + s * 5.0, 156.0),
                        (76.0 + s * 20.0, 155.0),
                        (76.0 + s * 38.0, 158.0),
                    ],
                    |t| 2.6 * (1.0 - t),
                    skin.dark,
                    0.6,
                );
                p.stroke(
                    &[
                        (76.0 + s * 6.0, 154.4),
                        (76.0 + s * 20.0, 153.2),
                        (76.0 + s * 34.0, 156.0),
                    ],
                    |t| 1.8 * (1.0 - t),
                    skin.high,
                    0.5,
                );
            }
            p.soft(24.0, 164.0, 12.0, 8.0, 0.4, skin.high, 0.45);
        },
    );
    // ---- a sari over one shoulder
    let [dark, lit, hem, under] = m.sari;
    let blouse = curve(
        &[
            (4.0, 194.0),
            (10.0, 176.0),
            (24.0, 163.0),
            (38.0, 164.0),
            (56.0, 178.0),
            (76.0, 182.0),
            (98.0, 176.0),
            (120.0, 160.0),
            (148.0, 194.0),
        ],
        true,
    );
    p.on(
        &blouse,
        |x, y| {
            mix(
                mix(c(under), c(0x3c2018), 0.4),
                c(under),
                0.7 - x * 0.004 + 0.1 * (y * 1.1).sin(),
            )
        },
        |_| {},
    );
    p.stroke(
        &[
            (24.0, 163.0),
            (38.0, 164.0),
            (56.0, 178.0),
            (76.0, 182.0),
            (98.0, 176.0),
        ],
        |_| 1.8,
        hem,
        1.0,
    );
    let sari = curve(
        &[
            (97.0, 149.0),
            (116.0, 150.0),
            (134.0, 157.0),
            (147.0, 176.0),
            (150.0, 196.0),
            (22.0, 196.0),
            (48.0, 186.0),
            (76.0, 175.0),
            (90.0, 164.0),
        ],
        true,
    );
    p.on(
        &sari,
        |x, y| {
            mix(
                c(dark),
                c(lit),
                0.42 + 0.34 * (((x - 90.0) * 0.8 + (y - 150.0) * 0.6) * 0.42).sin()
                    - (x - 118.0).max(0.0) * 0.008,
            )
        },
        |p| {
            for j in 0..40 {
                let (x, y) = (
                    30.0 + (j % 10) as f32 * 12.0 + (j / 10 % 2) as f32 * 6.0,
                    154.0 + (j / 10) as f32 * 10.0,
                );
                p.stroke(
                    &[(x - 2.0, y + 1.0), (x, y - 1.6), (x + 2.0, y + 1.0)],
                    |_| 1.1,
                    hem,
                    0.95,
                );
                p.soft(x, y + 1.6, 1.3, 1.3, 0.0, 0xfff0c0, 0.9);
            }
        },
    );
    let e = [
        (97.0, 149.0),
        (90.0, 164.0),
        (76.0, 175.0),
        (48.0, 186.0),
        (22.0, 196.0),
    ];
    p.stroke(&e, |_| 3.8, hem, 1.0);
    p.stroke(&e, |_| 1.0, 0xfff4d0, 0.8);
    // ---- the ear, and what is in it
    p.on(
        &curve(
            &[
                (98.0, 90.0),
                (105.0, 88.0),
                (108.0, 97.0),
                (106.0, 107.0),
                (102.0, 108.6),
                (98.0, 104.0),
            ],
            true,
        ),
        |x, _| mix(c(skin.mid), c(skin.dark), (x - 98.0) / 9.0),
        |p| p.soft(101.0, 96.0, 3.0, 6.0, 0.0, skin.deep, 0.7),
    );
    // ---- the face, turned a little to the left, and held a little to the side
    let face = curve(
        &[
            (66.0, 30.0),
            (54.0, 38.0),
            (46.0, 48.0),
            (42.0, 60.0),
            (39.8, 74.0),
            (39.2, 88.0),
            (42.0, 102.0),
            (48.0, 113.6),
            (56.0, 122.0),
            (64.6, 127.0),
            (73.0, 126.4),
            (83.0, 121.0),
            (92.0, 112.0),
            (98.0, 101.0),
            (101.4, 88.0),
            (101.0, 72.0),
            (96.0, 52.0),
            (86.0, 36.0),
        ],
        true,
    );
    p.on(
        &face,
        |x, y| {
            let q = ((x - 69.0) / 37.0, (y - 78.0) / 52.0);
            let z = (1.0 - q.0 * q.0 - q.1 * q.1).max(0.0).sqrt();
            let l = -0.34 * q.0 - 0.26 * q.1 + 0.86 * z;
            if l < 0.55 {
                mix(c(skin.dark), c(skin.mid), ease(-0.1, 0.55, l))
            } else {
                mix(c(skin.mid), c(skin.lit), ease(0.55, 0.88, l))
            }
        },
        |p| {
            // forehead, cheeks, chin: full, and in the light
            p.soft(64.0, 48.0, 19.0, 12.0, 0.2, skin.high, 0.5);
            p.soft(47.0, 86.0, 9.6, 10.0, 0.0, skin.high, 0.45);
            p.soft(87.0, 90.0, 12.0, 9.6, 0.1, skin.high, 0.6);
            p.soft(45.0, 90.0, 11.0, 9.0, 0.0, skin.blush, 0.5);
            p.soft(89.0, 93.0, 14.0, 10.0, 0.1, skin.blush, 0.5);
            p.soft(65.0, 117.4, 9.0, 5.4, 0.05, skin.high, 0.5);
            p.soft(100.0, 106.0, 14.0, 22.0, 0.5, skin.deep, 0.5);
            p.soft(76.0, 127.0, 30.0, 8.0, -0.1, skin.dark, 0.6);
            p.soft(40.0, 110.0, 8.0, 16.0, -0.5, skin.dark, 0.5);
            p.soft(96.0, 58.0, 12.0, 24.0, -0.3, skin.deep, 0.42);
            p.soft(46.0, 50.0, 6.0, 16.0, 0.4, skin.dark, 0.5);
            // the hollows of the eyes, and what is under them
            p.soft(52.0, 66.4, 10.0, 5.4, 0.1, skin.dark, 0.65);
            p.soft(84.0, 71.8, 11.6, 5.8, 0.12, skin.dark, 0.65);
            p.soft(60.0, 68.0, 3.6, 6.0, 0.0, skin.dark, 0.6);
            p.soft(73.0, 71.0, 3.8, 6.0, 0.0, skin.dark, 0.5);
            p.soft(52.6, 75.8, 8.0, 2.8, 0.12, skin.dark, 0.65);
            p.soft(84.0, 81.8, 9.4, 3.0, 0.08, 0x9c5c48, 0.6);
            p.soft(51.6, 79.6, 8.0, 3.0, 0.1, skin.high, 0.35);
            p.soft(85.0, 85.6, 9.0, 3.2, 0.08, skin.high, 0.4);
            p.about((64.6, 87.0), 0.89);
            // the nose: its bridge in the light, one side of it in the shade
            p.smudge(
                &[(61.0, 66.0), (60.0, 74.0), (58.4, 82.0), (55.6, 87.0)],
                |t| 2.4 + 1.2 * t,
                skin.dark,
                0.16,
            );
            p.smudge(
                &[(69.6, 68.0), (69.4, 76.0), (71.0, 84.0), (74.4, 88.0)],
                |t| 2.6 + 1.8 * t,
                skin.dark,
                0.2,
            );
            p.smudge(
                &[(66.0, 64.0), (65.2, 72.0), (64.2, 80.0), (63.0, 86.0)],
                |t| 1.8 + 0.8 * t,
                skin.high,
                0.3,
            );
            // its end, round; and the wings of it
            p.soft(63.0, 90.6, 6.6, 5.6, 0.0, skin.lit, 0.7);
            p.soft(62.0, 89.0, 3.4, 3.0, 0.0, skin.high, 0.9);
            p.soft(55.8, 91.4, 2.6, 3.0, 0.1, skin.lit, 0.5);
            p.soft(72.0, 91.2, 3.0, 3.2, -0.1, skin.lit, 0.6);
            p.smudge(
                &[(55.0, 87.6), (53.0, 90.6), (54.0, 94.0)],
                |_| 1.3,
                skin.deep,
                0.16,
            );
            p.smudge(
                &[(74.0, 87.2), (76.0, 90.8), (74.6, 94.6)],
                |_| 1.4,
                skin.deep,
                0.2,
            );
            p.smudge(
                &[
                    (54.4, 94.0),
                    (58.0, 95.6),
                    (62.6, 97.0),
                    (67.0, 95.8),
                    (71.0, 96.2),
                    (74.4, 94.2),
                ],
                |t| 0.7 + 1.1 * (t * PI).sin(),
                skin.deep,
                0.24,
            );
            p.soft(67.6, 95.2, 2.7, 1.25, 0.1, 0x3c1810, 0.95);
            p.soft(57.8, 94.9, 1.9, 0.95, 0.24, 0x3c1810, 0.75);
            p.soft(62.6, 98.4, 7.6, 2.4, 0.02, skin.dark, 0.7);
            p.about((64.6, 87.0), 1.0 / 0.89);
            // where the smile goes to
            p.soft(80.0, 97.4, 2.4, 6.6, -0.55, skin.dark, 0.46);
            p.soft(49.6, 96.0, 2.0, 5.0, 0.5, skin.dark, 0.38);
            p.soft(84.4, 104.4, 3.0, 4.0, 0.0, skin.dark, 0.4);
            p.soft(45.8, 101.0, 2.4, 3.6, 0.0, skin.dark, 0.35);
            // the hollow over the lip; the shade beneath the other
            p.soft(63.4, 99.8, 1.3, 2.0, 0.0, skin.dark, 0.5);
            p.soft(66.4, 99.6, 1.2, 2.0, 0.0, skin.high, 0.3);
            p.soft(63.0, 113.4, 9.6, 2.6, 0.04, skin.dark, 0.75);
        },
    );
    // ---- the eyes: dark, and amused
    p.about((67.0, 74.0), 1.05);
    let eyes: [(&[V], &[V], V, f32); 2] = [
        (
            &[
                (44.6, 70.2),
                (47.4, 69.0),
                (51.0, 68.6),
                (54.6, 69.8),
                (57.2, 71.8),
                (58.8, 74.0),
            ],
            &[
                (58.8, 74.0),
                (55.6, 74.0),
                (51.6, 73.0),
                (47.6, 71.6),
                (44.6, 70.2),
            ],
            (52.4, 71.0),
            3.3,
        ),
        (
            &[
                (74.6, 77.4),
                (77.0, 75.6),
                (80.6, 74.1),
                (84.6, 73.8),
                (88.6, 75.4),
                (92.6, 78.8),
            ],
            &[
                (92.6, 78.8),
                (88.2, 79.7),
                (83.4, 79.6),
                (78.6, 78.7),
                (74.6, 77.4),
            ],
            (83.6, 76.7),
            3.75,
        ),
    ];
    for (k, (top, low, at, r)) in eyes.into_iter().enumerate() {
        let mut v = curve(top, false);
        v.extend(curve(low, false));
        // (the lid over it, that catches the light)
        let over: Vec<V> = top.iter().map(|q| (q.0, q.1 - 1.7)).collect();
        p.smudge(&over, |_| 1.9, 0x5c342c, 0.3);
        p.on(
            &v,
            |x, y| {
                let round = ((x - at.0) / 9.0).powi(2);
                mix(
                    c(0xf0d8c0),
                    c(0x9c705c),
                    ease(at.1 + 1.6, at.1 - 3.4, y) * 0.8 + round * 0.5,
                )
            },
            |p| {
                // the iris: dark at its rim, warm where the light comes through
                p.soft(at.0, at.1, r + 0.7, r + 0.7, 0.0, 0x140a08, 1.0);
                for _ in 0..3 {
                    p.soft(at.0, at.1, r + 0.2, r + 0.2, 0.0, 0x24120c, 1.0);
                }
                p.soft(at.0 + 0.7, at.1 + 1.3, r * 0.72, r * 0.6, 0.0, m.iris, 0.75);
                for _ in 0..2 {
                    p.soft(at.0, at.1, r * 0.5, r * 0.5, 0.0, 0x040202, 1.0);
                }
                p.smudge(top, |_| 2.2, 0x2c1410, 0.36);
                // the corner by the nose
                let q = if k == 0 { (57.6, 73.4) } else { (75.8, 77.3) };
                p.soft(q.0, q.1, 1.4, 1.0, 0.0, 0xc87c70, 0.9);
            },
        );
        for _ in 0..2 {
            p.soft(at.0 - 1.0, at.1 - 1.2, 1.15, 1.0, 0.0, 0xffffff, 1.0);
        }
        p.soft(at.0 + 1.3, at.1 + 1.2, 0.8, 0.7, 0.0, 0xf8dcc0, 0.6);
        // the line on the lid: thin at the nose, and lifted at the far end
        let mut l = top.to_vec();
        if k == 0 {
            l.insert(0, (42.4, 69.2))
        } else {
            l.push((94.8, 79.0))
        }
        let far = |t: f32| if k == 0 { 1.0 - t } else { t };
        p.stroke(
            &l,
            |t| 0.5 + 1.7 * (far(t) * 0.86 * PI).sin().max(0.0),
            0x180c0c,
            1.0,
        );
        p.smudge(low, |_| 0.8, 0x5c2c24, 0.3);
        let rim: Vec<V> = low.iter().map(|q| (q.0, q.1 + 1.0)).collect();
        p.smudge(&rim[1..4], |_| 0.8, 0xf0b898, 0.3);
        let fold: Vec<V> = top.iter().map(|q| (q.0, q.1 - 3.1)).collect();
        p.smudge(&fold, |t| 0.4 + 0.8 * (t * PI).sin(), skin.deep, 0.36);
    }
    for (a, b) in [
        ((45.4, 69.6), (42.4, 67.2)),
        ((47.2, 68.6), (45.2, 65.6)),
        ((49.4, 68.0), (48.4, 65.4)),
        ((86.6, 73.8), (88.4, 71.4)),
        ((89.2, 75.4), (91.8, 73.2)),
        ((91.4, 77.4), (94.8, 75.8)),
    ] {
        p.stroke(
            &[a, ((a.0 + b.0) / 2.0 - 0.1, (a.1 + b.1) / 2.0 + 0.5), b],
            |t| 0.9 * (1.0 - t),
            0x180c0c,
            0.9,
        );
    }
    p.about((67.0, 74.0), 1.0 / 1.05);
    // ---- brows: thick, and nearly straight
    let k = m.thick;
    let (a, b): ([V; 5], [V; 5]) = match m.brow {
        0 => (
            [
                (43.4, 62.0),
                (47.0, 59.4),
                (51.6, 58.8),
                (56.4, 60.2),
                (60.4, 62.4),
            ],
            [
                (74.0, 63.8),
                (78.0, 63.6),
                (82.8, 64.2),
                (87.4, 65.8),
                (92.0, 68.8),
            ],
        ),
        1 => (
            [
                (43.6, 61.0),
                (47.4, 57.4),
                (52.0, 56.4),
                (56.6, 58.0),
                (60.2, 60.8),
            ],
            [
                (74.4, 62.6),
                (78.6, 61.4),
                (83.4, 61.6),
                (88.2, 63.8),
                (92.6, 67.8),
            ],
        ),
        _ => (
            [
                (43.0, 59.6),
                (46.4, 57.0),
                (50.8, 57.0),
                (55.6, 59.6),
                (60.0, 62.8),
            ],
            [
                (74.0, 64.2),
                (78.6, 62.4),
                (84.0, 61.2),
                (89.0, 62.2),
                (93.4, 65.6),
            ],
        ),
    };
    p.stroke(
        &a,
        |t| k * (1.0 + 2.2 * ease(0.0, 0.5, t) - 0.7 * ease(0.8, 1.0, t)),
        0x2a1a16,
        0.84,
    );
    p.stroke(&b, |t| k * (3.1 - 2.3 * ease(0.35, 1.0, t)), 0x2a1a16, 0.84);
    for (x, y) in [(60.4, 62.0), (59.0, 61.0), (73.4, 63.6), (75.0, 63.0)] {
        p.stroke(
            &[
                (x, y + 1.4),
                (x + if x < 65.0 { 0.8 } else { 0.4 }, y - 1.6),
            ],
            |_| 0.7,
            0x2c1c18,
            0.7,
        );
    }
    // ---- the mouth: shut, and up at both ends
    p.about((65.0, 105.0), 0.95);
    let line = [
        (48.8, 100.2),
        (51.8, 102.2),
        (56.4, 104.0),
        (61.0, 104.9),
        (64.0, 105.3),
        (68.0, 105.4),
        (73.4, 105.2),
        (78.0, 104.2),
        (81.6, 102.6),
    ];
    let lc = m.lips;
    let deep_lip = m.lips == PLUM;
    if teeth {
        p.soft(63.6, 116.4, 9.6, 2.8, 0.04, skin.dark, 0.7);
        p.soft(63.0, 112.0, 13.0, 5.0, 0.04, skin.mid, 0.8);
    }
    let drop = if teeth { 4.2 } else { 0.0 };
    let mut low = curve(&line[1..8], false);
    low.extend(curve(
        &[
            (78.0, 104.2),
            (74.6, 107.4 + drop * 0.6),
            (69.6, 109.8 + drop),
            (63.6, 110.6 + drop),
            (57.6, 109.0 + drop),
            (53.8, 105.6 + drop * 0.6),
            (51.8, 102.2),
        ],
        false,
    ));
    p.on(
        &low,
        |x, y| {
            mix(
                c(lc[0]),
                c(lc[1]),
                ease(107.0 + drop, 111.4 + drop, y) * 0.8 + ease(68.0, 80.0, x) * 0.5,
            )
        },
        |p| {
            // (full in the middle, and the light on it)
            p.soft(63.0, 107.0 + drop, 9.0, 2.8, 0.05, lc[0], 0.8);
            p.soft(
                61.0,
                106.9 + drop * 1.1,
                4.6,
                1.2,
                0.05,
                if deep_lip { 0xb8686a } else { 0xdc8c80 },
                0.8,
            );
            if teeth {
                let mut m = curve(&line[1..8], false);
                m.extend(curve(
                    &[
                        (78.0, 104.2),
                        (74.6, 107.2),
                        (69.6, 109.2),
                        (63.4, 109.8),
                        (57.4, 108.0),
                        (53.6, 105.0),
                        (51.8, 102.2),
                    ],
                    false,
                ));
                p.on(
                    &m,
                    |_, _| c(0x4c1a1a),
                    |p| {
                        let mut t = curve(&line[1..8], false);
                        t.extend(curve(
                            &[
                                (78.0, 104.2),
                                (74.0, 106.4),
                                (69.0, 108.0),
                                (63.4, 108.5),
                                (57.8, 107.0),
                                (54.0, 104.6),
                                (51.8, 102.2),
                            ],
                            false,
                        ));
                        p.on(
                            &t,
                            |x, y| {
                                mix(
                                    c(0xfaf2e8),
                                    c(0xc8b0a4),
                                    ((x - 64.0).abs() - 6.0).max(0.0) * 0.1
                                        + ease(105.6, 104.4, y) * 0.5,
                                )
                            },
                            |p| {
                                for j in -4..=4 {
                                    let x = 64.0 + j as f32 * 3.0;
                                    p.stroke(&[(x, 104.0), (x, 108.6)], |_| 0.35, 0xb89c90, 0.55);
                                }
                            },
                        );
                    },
                );
            }
            p.smudge(&line[1..8], |_| 1.2, 0x7c3430, 0.2);
        },
    );
    let mut top = curve(&line, false);
    top.extend(curve(
        &[
            (81.6, 102.6),
            (76.0, 102.9),
            (71.0, 102.3),
            (67.4, 101.5),
            (64.6, 102.0),
            (61.6, 101.2),
            (57.0, 101.2),
            (52.6, 101.0),
            (48.8, 100.2),
        ],
        false,
    ));
    p.on(
        &top,
        |x, y| {
            mix(
                c(lc[2]),
                c(lc[1]),
                ease(101.4, 105.0, y) * 0.6 + ease(66.0, 80.0, x) * 0.5,
            )
        },
        |p| {
            p.soft(60.4, 102.6, 4.6, 1.0, 0.1, lc[0], 0.6);
        },
    );
    p.smudge(
        &[
            (57.0, 100.2),
            (61.6, 100.2),
            (64.6, 101.0),
            (67.4, 100.5),
            (72.0, 101.4),
        ],
        |_| 0.8,
        skin.high,
        0.26,
    );
    p.stroke(&line, |t| 0.4 + 0.6 * (t * PI).sin(), 0x541e1c, 0.88);
    p.soft(48.9, 100.5, 1.5, 1.5, 0.0, skin.deep, 0.8);
    p.soft(81.6, 103.1, 1.7, 1.6, 0.0, skin.deep, 0.8);
    p.about((65.0, 105.0), 1.0 / 0.95);
    p.bead(66.6, 56.6, 1.5, 0x8c1020, 0xd42c38, 0xff9080);
    // ---- hair, in front: parted on the one side, and swept over to the other
    p.on(
        &curve(
            &[
                (72.0, 18.0),
                (58.0, 24.0),
                (47.0, 36.0),
                (41.0, 50.0),
                (38.6, 70.0),
                (36.8, 86.0),
                (34.0, 96.0),
                (39.4, 74.0),
                (43.6, 58.0),
                (50.0, 45.0),
                (60.0, 35.0),
                (70.0, 31.0),
            ],
            true,
        ),
        |_, _| c(0x181218),
        |p| {
            for j in 0..7 {
                let k = j as f32;
                p.stroke(
                    &[
                        (70.0 - k * 0.2, 19.0 + k * 1.9),
                        (56.0 + k * 0.7, 26.0 + k * 1.7),
                        (45.0 + k, 42.0 + k * 0.8),
                        (40.0 + k * 0.5, 60.0),
                        (36.6 + k * 0.2, 88.0),
                    ],
                    |_| 0.7,
                    [0x443840, 0x2c222a][j % 2],
                    0.8,
                );
            }
        },
    );
    p.on(
        &curve(
            &[
                (68.0, 19.0),
                (84.0, 15.0),
                (101.0, 19.6),
                (116.0, 34.0),
                (126.0, 54.0),
                (133.0, 78.0),
                (140.0, 104.0),
                (147.0, 128.0),
                (148.0, 148.0),
                (140.0, 163.0),
                (122.0, 168.0),
                (106.0, 162.0),
                (101.0, 148.0),
                (105.0, 128.0),
                (108.0, 108.0),
                (106.0, 90.0),
                (100.0, 74.0),
                (92.0, 60.0),
                (83.0, 46.0),
                (76.0, 36.0),
                (68.0, 30.0),
            ],
            true,
        ),
        |_, _| c(0x181218),
        |p| {
            for j in 0..22 {
                let t = j as f32 / 21.0;
                let f = |a: V, b: V| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let v = [
                    f((69.0, 29.0), (74.0, 17.0)),
                    f((80.0, 41.0), (101.0, 20.0)),
                    f((94.0, 63.0), (125.0, 52.0)),
                    f((106.0, 88.0), (135.0, 86.0)),
                    f((108.0, 112.0), (144.0, 118.0)),
                    f((103.0, 146.0), (147.0, 146.0)),
                    f((112.0, 164.0), (138.0, 163.0)),
                ];
                p.stroke(
                    &v,
                    |_| 0.8,
                    [0x443840, 0x281f27, 0x0e0a0e, 0x352b33][j % 4],
                    0.75,
                );
            }
            // (the light goes round it once)
            p.soft(106.0, 44.0, 24.0, 7.0, 0.95, 0x786c7c, 0.5);
            p.soft(128.0, 118.0, 13.0, 5.0, 0.2, 0x6c606c, 0.4);
        },
    );
    // a few that do as they like
    for v in [
        [(74.0, 32.0), (70.0, 40.0), (62.0, 46.0)],
        [(38.0, 92.0), (33.0, 114.0), (20.0, 132.0)],
        [(62.0, 21.0), (56.0, 20.0), (50.0, 24.0)],
    ] {
        p.stroke(&v, |t| 0.6 * (1.0 - t), 0x241a20, 0.45);
    }
    // ---- what the day asks for
    p.gold(106.0, 109.0, 1.7);
    p.pearl(106.0, 113.0, 1.7);
    p.pearl(106.0, 105.0, if n == 25 { 1.4 } else { 2.0 });
    if n != 25 && !veil {
        for (j, r) in [1.4, 1.9, 2.5].into_iter().enumerate() {
            p.gold(106.0, 109.0 + j as f32 * 4.0, r);
        }
        p.pearl(106.0, 122.4, 1.7);
        p.chain(
            &[(72.0, 20.0), (69.6, 32.0), (67.4, 46.0)],
            2.0,
            |p, q, _| p.gold(q.0, q.1, 0.9),
        );
        p.gold(67.2, 48.6, 2.5);
        p.bead(67.2, 48.6, 1.3, 0x0c4434, 0x1c9c6c, 0xc0ffd8);
        p.pearl(67.0, 52.0, 1.1);
    }
    let throat = [
        (56.0, 146.0),
        (64.0, 156.0),
        (76.0, 160.0),
        (88.0, 154.0),
        (95.0, 146.0),
    ];
    if n == 25 {
        p.stroke(&throat, |_| 0.8, 0xf0c868, 1.0);
        p.gold(76.0, 161.4, 1.7);
    } else {
        for d in 0..3 {
            let v: Vec<V> = throat
                .iter()
                .map(|q| {
                    (
                        75.6 + (q.0 - 75.6) * (1.0 + d as f32 * 0.13),
                        q.1 - 3.0 + d as f32 * 5.0,
                    )
                })
                .collect();
            p.chain(&v, 2.6, |p, q, k| {
                if d == 1 {
                    p.pearl(q.0, q.1, 1.1)
                } else if k % 4 == 2 {
                    p.bead(q.0, q.1, 1.5, 0x6c0c24, 0xd02c48, 0xffb0a8)
                } else {
                    p.gold(q.0, q.1, 1.3)
                }
            });
        }
    }
    if m.grey {
        for j in 0..5 {
            let o = [0.0f32, 0.9, 3.4, 7.0, 7.8][j];
            p.stroke(
                &[
                    (71.0 + o * 0.3, 29.0 - o),
                    (82.0 + o, 42.0 - o),
                    (96.0 + o, 64.0 - o),
                    (106.4 + o, 90.0),
                    (108.4 + o, 114.0),
                    (104.0 + o, 146.0),
                ],
                |_| 0.55,
                [0xb8b0b4, 0x8c848c][j % 2],
                0.7,
            );
        }
    }
    if m.head == 3 {
        // a crown of five petals, that sits as she holds her head
        p.tilt = -0.0;
        for k in [-2i32, 2, -1, 1, 0] {
            let a = 0.1 + k as f32 * 0.24;
            let (rx, ry) = (
                82.0 + k as f32 * 9.6,
                21.0 + (k * k) as f32 * 2.0 + if k > 0 { k as f32 * 0.8 } else { 0.0 },
            );
            let h = 17.0 - 2.4 * k.abs() as f32;
            let at = |u: f32, w: f32| {
                (
                    rx + a.cos() * u + a.sin() * w,
                    ry + a.sin() * u - a.cos() * w,
                )
            };
            let m = [
                at(-4.6, 0.0),
                at(-5.0, h * 0.45),
                at(0.0, h),
                at(5.0, h * 0.45),
                at(4.6, 0.0),
            ];
            p.on(
                &curve(&m, true),
                |x, y| {
                    mix(
                        c(0x9c5414),
                        c(0xffe08c),
                        0.55 - (x - rx) * 0.07 - (y - ry + h * 0.5) * 0.03,
                    )
                },
                |_| {},
            );
            p.stroke(&m, |_| 0.8, 0x5c2c0c, 0.9);
            let g = at(0.0, h * 0.4);
            p.bead(g.0, g.1, 1.9, 0x6c0c24, 0xd02c48, 0xffb0a8);
        }
        p.chain(
            &[
                (56.0, 30.0),
                (68.0, 23.0),
                (82.0, 21.0),
                (96.0, 23.0),
                (111.0, 32.0),
            ],
            2.6,
            |p, q, _| p.gold(q.0, q.1, 1.7),
        );
    }
    if let Some([dk, lt, hm]) = m.veil {
        let inner: [&[V]; 2] = [
            &[
                (80.0, 23.0),
                (66.0, 26.0),
                (53.0, 34.0),
                (42.6, 50.0),
                (37.4, 72.0),
                (34.8, 94.0),
                (34.6, 116.0),
                (40.0, 138.0),
                (46.0, 160.0),
                (56.0, 200.0),
            ],
            &[
                (80.0, 23.0),
                (94.0, 27.0),
                (106.0, 40.0),
                (114.0, 58.0),
                (118.0, 82.0),
                (118.6, 108.0),
                (115.0, 134.0),
                (108.0, 158.0),
                (100.0, 200.0),
            ],
        ];
        let outer: [&[V]; 2] = [
            &[
                (24.0, 200.0),
                (2.0, 176.0),
                (5.0, 146.0),
                (15.0, 118.0),
                (24.0, 90.0),
                (28.0, 62.0),
                (36.6, 38.0),
                (54.0, 19.0),
                (70.0, 11.0),
                (80.0, 9.6),
            ],
            &[
                (150.0, 200.0),
                (152.0, 160.0),
                (146.0, 122.0),
                (139.0, 86.0),
                (130.0, 54.0),
                (117.0, 29.0),
                (99.0, 13.6),
                (80.0, 9.6),
            ],
        ];
        for k in 0..2 {
            let mut v = curve(inner[k], false);
            v.extend(curve(outer[k], false));
            let sd = [-1.0f32, 1.0][k];
            p.on(
                &v,
                |x, y| {
                    let a = (y - 60.0).atan2((x - 78.0) * sd);
                    let r = (x - 78.0).hypot(y - 60.0);
                    let f = 0.5 + 0.5 * (r * 0.55 + a * 3.0 + (y * 0.05).sin()).sin();
                    mix(
                        c(dk),
                        c(lt),
                        0.14 + 0.62 * f - if k == 1 { 0.12 } else { -0.06 },
                    )
                },
                |p| {
                    for j in 0..90 {
                        let (x, y) = (
                            (j % 15) as f32 * 11.0 + (j / 15 % 2) as f32 * 5.5,
                            14.0 + (j / 15) as f32 * 30.0,
                        );
                        p.stroke(
                            &[(x - 1.6, y + 1.0), (x, y - 1.4), (x + 1.6, y + 1.0)],
                            |_| 1.0,
                            hm,
                            0.9,
                        );
                    }
                },
            );
            // (and the shade that it throws on her hair)
            let shade: Vec<V> = inner[k]
                .iter()
                .map(|q| (q.0 - sd * 2.4, q.1 + 1.0))
                .collect();
            if k == 1 {
                p.smudge(&shade, |_| 2.6, 0x080408, 0.2);
            }
            p.stroke(inner[k], |_| 3.0, hm, 1.0);
            p.stroke(inner[k], |_| 0.8, 0xfff0c8, 0.8);
        }
        p.chain(
            &[(74.0, 24.0), (70.0, 35.0), (67.4, 47.0)],
            2.0,
            |p, q, _| p.gold(q.0, q.1, 0.9),
        );
        p.gold(67.0, 49.4, 2.2);
        p.pearl(66.8, 52.8, 1.0);
    }
    if m.head == 2 {
        for (x, y) in [(110.0f32, 82.0f32), (115.6, 91.0), (110.6, 100.0)] {
            for (r, n) in [(5.0f32, 11), (2.8, 7)] {
                for k in 0..n {
                    let a = k as f32 / n as f32 * TAU + r;
                    p.bead(
                        x + a.cos() * r,
                        y + a.sin() * r,
                        2.0,
                        0xb04c08,
                        0xf49820,
                        0xffd860,
                    );
                }
            }
            p.bead(x, y, 1.8, 0xb04c08, 0xf49820, 0xffd860);
        }
    }
    if m.head == 1 {
        // jasmine, where she has tucked it behind her ear
        for (x, y) in [
            (110.0f32, 84.0f32),
            (114.0, 91.0),
            (108.0, 77.0),
            (116.0, 82.0),
            (111.0, 97.0),
        ] {
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU + x;
                p.bead(
                    x + a.cos() * 2.5,
                    y + a.sin() * 2.5,
                    2.2,
                    0xb8b0a0,
                    0xfaf6ee,
                    0xffffff,
                );
            }
            p.bead(x, y, 1.1, 0xa88428, 0xf0d060, 0xfff8c0);
        }
    }
    if m.ring {
        p.gold(74.4, 92.6, 1.3);
    }
    if m.grey {
        // (what laughing has done, and one or two other things)
        for v in [
            [(77.6, 93.4), (82.4, 98.6), (84.4, 105.0)],
            [(51.8, 92.6), (47.6, 96.6), (46.0, 102.6)],
            [(76.0, 83.6), (83.0, 86.0), (90.0, 84.4)],
            [(94.0, 80.6), (96.6, 81.0), (98.6, 82.6)],
            [(94.0, 78.4), (96.8, 77.4), (99.0, 77.6)],
        ] {
            p.smudge(&v, |t| 0.6 + 0.9 * (t * PI).sin(), skin.deep, 0.1);
        }
    }
    p.push(m.push);
    if m.flip {
        // she looks the other way
        for y in 0..BH {
            p.px[y * BW..(y + 1) * BW].reverse();
        }
    }
    p.finish(120, 4.0, 1)
}

// ---------------------------------------------- those of Velaquara, and theirs

#[path = "portraits_alchemy.rs"]
mod alchemy;
#[path = "portraits_elves.rs"]
mod elves;
#[path = "portraits_kanakpur.rs"]
mod kanakpur;

/// What somebody does: it decides their clothes, and what is behind them.
#[derive(Clone, Copy, PartialEq)]
enum Trade {
    /// a cap and a blue coat
    Watch,
    /// lace, and ribbon by the yard
    Ribbon,
    /// a cravat, and violets
    Mutual,
    /// black lace, and a house that is too quiet
    Widow,
    /// a leather apron, and the furnace
    Glass,
    /// a good coat, books, and spectacles
    Physic,
    /// a feather in his hat, and the feast behind him
    Lute,
    /// oilcloth, straw, and the harbour
    Ferry,
    // ---- and elves: under the golden tree; the stars; a white ship; the well
    // that has no moon in it; the moon; the twelfth game; swans; the watch
    Leaves,
    Stars,
    Yard,
    Well,
    Moon,
    Board,
    Swans,
    Guard,
    // (and those of the Hall of the Evening Star: its door, its needle, its painter)
    Hall,
    Needle,
    Brush,
    // ---- in Kanakpur: the temple steps, the dancers' door, a stall, the river
    Steps,
    Dance,
    Garland,
    River,
    // (and the great sundial, a drummer's, a stage, a yard, the Hall of Mirrors)
    Dial,
    Drums,
    Stage,
    Stone,
    Mirrors,
    // ---- the alchemists: eight hundred drawers; one eyebrow; a pot without a
    // bottom; a new roof; pepper; sixty-four things; a still; leaves
    Drawers,
    Tongue,
    Pot,
    Roof,
    Spice,
    Phials,
    Still,
    Herbs,
    // (and two whom they are all talking about: a blue cart, and a pail)
    Cart,
    Pail,
}
impl Trade {
    fn elven(self) -> bool {
        (Trade::Leaves as u8..=Trade::Brush as u8).contains(&(self as u8))
    }
    fn kanakpur(self) -> bool {
        (Trade::Steps as u8..=Trade::Mirrors as u8).contains(&(self as u8))
    }
    fn boils(self) -> bool {
        self as u8 >= Trade::Drawers as u8
    }
    /// (whose light is laid on softly)
    fn soft(self) -> bool {
        self.elven() || self.kanakpur() || self.boils()
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Hair {
    /// short, and it curls
    Curls,
    /// drawn back, into a knot
    Knot,
    /// up, and coming down
    Up,
    /// oiled, and parted
    Oiled,
    /// what there is of it
    Bald,
    /// all over the place
    Mop,
    /// down to the shoulder
    Long,
}
/// A face, from its bones out. Its places are its own: (0, 0) is between the
/// eyes, y goes down, and it is lit from the upper left. No two of these come
/// from one another: change the bones first, and the paint last.
#[derive(Clone, Copy)]
struct Look {
    trade: Trade,
    skin: Skin,
    /// one side of it, from the brow down to the chin
    shape: [V; 9],
    turn: f32,
    tilt: f32,
    /// the eyes: how far apart, half as wide, how open, how much lower at the
    /// far end, how much of the lid is seen, their colour, lashes
    eye: (f32, f32, f32, f32, f32),
    iris: (u32, u32),
    lash: f32,
    /// the brows: how high, how arched, lower or higher at the end, how thick
    brow: (f32, f32, f32, f32),
    brow_col: u32,
    /// the nose: how long, its bridge, its wings, its end, how it is hooked
    nose: (f32, f32, f32, f32, f32),
    /// the mouth: how low, half as wide, up at the ends, upper and lower lip,
    /// and up at the one end only
    mouth: (f32, f32, f32, f32, f32, f32),
    lips: [u32; 3],
    /// years; weariness; freckles
    age: f32,
    worn: f32,
    freckles: bool,
    /// the hair, dark, middle and lit; the beard: 0 none, 1 a moustache waxed,
    /// 2 a full one, 3 a thin one
    hair: Hair,
    hue: [u32; 3],
    beard: u8,
}

const QUITERIA: [Look; 3] = [
    // long and bony, a nose like a paper-knife, grey curls; nothing surprises her
    Look {
        trade: Trade::Watch,
        skin: Skin {
            deep: 0x2c140c,
            dark: 0x5c341e,
            mid: 0x865034,
            lit: 0xa8704a,
            high: 0xd49c70,
            blush: 0xa04c3c,
        },
        shape: [
            (0.0, -35.0),
            (14.0, -33.0),
            (22.4, -22.0),
            (24.6, -6.0),
            (25.0, 6.0),
            (21.4, 20.0),
            (16.0, 33.0),
            (8.4, 43.0),
            (0.0, 45.4),
        ],
        turn: -5.0,
        tilt: 0.05,
        eye: (11.6, 6.6, 2.5, 0.8, 3.6),
        iris: (0x2c160c, 0x7c4c24),
        lash: 0.0,
        brow: (-9.4, 2.4, 1.6, 2.6),
        brow_col: 0x4c4244,
        nose: (19.6, 2.8, 6.2, 3.4, 1.0),
        mouth: (28.4, 11.4, 0.6, 1.5, 2.6, 2.2),
        lips: [0x9c5448, 0x6c3430, 0x743c34],
        age: 0.95,
        worn: 0.9,
        freckles: false,
        hair: Hair::Curls,
        hue: [0x3c383c, 0x88848a, 0xdcd8d8],
        beard: 0,
    },
    // square, broad in the cheek, a broken nose; she has laughed, and it shows
    Look {
        trade: Trade::Watch,
        skin: Skin {
            deep: 0x5c2c1c,
            dark: 0x945a3c,
            mid: 0xbc8058,
            lit: 0xd8a074,
            high: 0xf4cca0,
            blush: 0xc8604c,
        },
        shape: [
            (0.0, -33.0),
            (16.0, -31.0),
            (25.0, -20.0),
            (28.0, -4.0),
            (28.4, 9.0),
            (24.6, 21.0),
            (17.0, 31.6),
            (8.4, 37.6),
            (0.0, 38.6),
        ],
        turn: 5.0,
        tilt: -0.05,
        eye: (12.4, 6.8, 2.9, -0.4, 2.6),
        iris: (0x24303c, 0x6c8ca0),
        lash: 0.55,
        brow: (-8.4, 2.0, 1.2, 2.3),
        brow_col: 0x3c2c28,
        nose: (15.6, 4.0, 8.0, 5.0, 0.7),
        mouth: (25.0, 10.8, 1.8, 2.4, 3.6, 0.0),
        lips: [0xb87060, 0x8c4c44, 0x945048],
        age: 0.8,
        worn: 0.5,
        freckles: false,
        hair: Hair::Knot,
        hue: [0x2c2022, 0x5c4a4a, 0xb0a4a4],
        beard: 0,
    },
    // younger, very dark, full in the lip, eyes wide open: she has seen it already
    Look {
        trade: Trade::Watch,
        skin: Skin {
            deep: 0x1c0e0c,
            dark: 0x40241a,
            mid: 0x643c2a,
            lit: 0x86563c,
            high: 0xbc8860,
            blush: 0x7c3834,
        },
        shape: [
            (0.0, -36.0),
            (15.0, -34.0),
            (23.6, -23.0),
            (25.8, -7.0),
            (25.8, 7.0),
            (22.0, 20.0),
            (15.0, 31.0),
            (7.0, 38.0),
            (0.0, 39.6),
        ],
        turn: -7.0,
        tilt: -0.04,
        eye: (12.0, 6.8, 3.5, -1.6, 2.6),
        iris: (0x140a08, 0x54301c),
        lash: 0.6,
        brow: (-9.8, 2.8, -0.6, 2.4),
        brow_col: 0x140c0c,
        nose: (15.4, 3.6, 8.2, 4.8, 0.0),
        mouth: (25.0, 10.6, 0.2, 3.8, 4.8, 1.0),
        lips: [0x94484c, 0x54282c, 0x5c2c30],
        age: 0.3,
        worn: 0.45,
        freckles: false,
        hair: Hair::Curls,
        hue: [0x0c080a, 0x241a1c, 0x54444a],
        beard: 0,
    },
];
const INES: [Look; 3] = [
    // round, freckled; eyes that go down at the ends; hair like copper wire
    Look {
        trade: Trade::Ribbon,
        skin: Skin {
            deep: 0x84483c,
            dark: 0xc08870,
            mid: 0xe2b296,
            lit: 0xf4d0b4,
            high: 0xfff0dc,
            blush: 0xe88878,
        },
        shape: [
            (0.0, -34.0),
            (16.0, -32.0),
            (25.6, -20.0),
            (28.2, -3.0),
            (28.4, 10.0),
            (24.6, 22.0),
            (16.0, 32.0),
            (7.0, 36.8),
            (0.0, 37.6),
        ],
        turn: 6.0,
        tilt: 0.09,
        eye: (12.6, 6.8, 3.4, 1.8, 2.2),
        iris: (0x34483c, 0x8cb08c),
        lash: 0.8,
        brow: (-9.6, 1.4, 3.0, 1.7),
        brow_col: 0x8c4c2c,
        nose: (13.0, 2.8, 5.8, 4.0, -0.7),
        mouth: (22.6, 7.6, 0.8, 2.4, 3.4, 0.6),
        lips: [0xdc7c74, 0xac5450, 0xb85c58],
        age: 0.25,
        worn: 0.4,
        freckles: true,
        hair: Hair::Up,
        hue: [0x54200f, 0xa8502a, 0xf09c58],
        beard: 0,
    },
    // long, olive, a high nose with a bend in it, black hair drawn tight
    Look {
        trade: Trade::Ribbon,
        skin: Skin {
            deep: 0x5c3020,
            dark: 0x9c6c48,
            mid: 0xc4946a,
            lit: 0xdeb488,
            high: 0xf8dcb4,
            blush: 0xcc7058,
        },
        shape: [
            (0.0, -35.0),
            (13.0, -33.0),
            (21.4, -22.0),
            (24.0, -6.0),
            (23.4, 8.0),
            (19.6, 22.0),
            (13.0, 35.0),
            (6.0, 42.4),
            (0.0, 43.6),
        ],
        turn: -8.0,
        tilt: -0.07,
        eye: (11.4, 6.6, 3.0, 0.8, 3.4),
        iris: (0x28160c, 0x74481c),
        lash: 0.9,
        brow: (-9.8, 2.6, 1.8, 2.3),
        brow_col: 0x20161a,
        nose: (18.8, 2.6, 5.4, 3.2, 0.8),
        mouth: (27.0, 8.6, -0.2, 2.0, 3.6, 1.2),
        lips: [0xb8605c, 0x843c40, 0x903f44],
        age: 0.5,
        worn: 0.65,
        freckles: false,
        hair: Hair::Knot,
        hue: [0x140e14, 0x342a32, 0x74687c],
        beard: 0,
    },
    // a broad, brown, open face, a gap where she is about to smile; dark curls
    Look {
        trade: Trade::Ribbon,
        skin: Skin {
            deep: 0x44200f,
            dark: 0x804c2c,
            mid: 0xac7046,
            lit: 0xcc925f,
            high: 0xf0c08c,
            blush: 0xbc5844,
        },
        shape: [
            (0.0, -33.0),
            (17.0, -31.0),
            (26.6, -19.0),
            (28.6, -3.0),
            (28.0, 9.0),
            (23.0, 21.0),
            (15.6, 30.4),
            (7.6, 36.0),
            (0.0, 37.0),
        ],
        turn: 7.0,
        tilt: -0.08,
        eye: (13.0, 7.0, 3.3, -0.6, 2.2),
        iris: (0x201008, 0x5c3418),
        lash: 0.7,
        brow: (-9.0, 2.0, 1.2, 2.9),
        brow_col: 0x201412,
        nose: (13.6, 3.4, 7.4, 4.8, -0.2),
        mouth: (23.6, 10.4, 2.2, 3.0, 4.2, 0.0),
        lips: [0xc46c60, 0x8c4440, 0x984c46],
        age: 0.35,
        worn: 0.25,
        freckles: false,
        hair: Hair::Up,
        hue: [0x140c0c, 0x3c2620, 0x845c48],
        beard: 0,
    },
];
const COUTO: [Look; 3] = [
    // stout: jowls, a small wet eye, a nose that has cost a good deal
    Look {
        trade: Trade::Mutual,
        skin: Skin {
            deep: 0x783830,
            dark: 0xb87864,
            mid: 0xdea48c,
            lit: 0xf0c4a8,
            high: 0xffe6d0,
            blush: 0xdc6458,
        },
        shape: [
            (0.0, -37.0),
            (17.0, -34.0),
            (25.6, -22.0),
            (27.6, -5.0),
            (29.6, 10.0),
            (32.0, 24.0),
            (27.0, 36.0),
            (14.0, 43.0),
            (0.0, 44.0),
        ],
        turn: 5.0,
        tilt: 0.04,
        eye: (10.8, 5.0, 2.0, 0.8, 1.6),
        iris: (0x34444c, 0x8ca4ac),
        lash: 0.0,
        brow: (-8.6, 3.6, 1.6, 1.8),
        brow_col: 0x3c2824,
        nose: (15.2, 3.8, 8.0, 6.0, 0.0),
        mouth: (27.0, 8.0, 0.8, 1.6, 3.4, 0.0),
        lips: [0xd07870, 0xa04c4c, 0xa85450],
        age: 0.6,
        worn: 0.55,
        freckles: false,
        hair: Hair::Bald,
        hue: [0x2c1c1c, 0x5c4440, 0xa08c88],
        beard: 1,
    },
    // lean, and hollow, and very well brushed; one eyebrow is always sorry
    Look {
        trade: Trade::Mutual,
        skin: Skin {
            deep: 0x4c2c20,
            dark: 0x8c6048,
            mid: 0xb88a6c,
            lit: 0xd4ac8c,
            high: 0xf0d4b4,
            blush: 0xb06858,
        },
        shape: [
            (0.0, -38.0),
            (13.0, -36.0),
            (21.6, -24.0),
            (23.4, -6.0),
            (22.6, 9.0),
            (18.4, 24.0),
            (12.0, 38.0),
            (5.6, 45.4),
            (0.0, 46.6),
        ],
        turn: -7.0,
        tilt: -0.07,
        eye: (10.4, 6.0, 2.1, 0.8, 3.0),
        iris: (0x201810, 0x5c4c30),
        lash: 0.0,
        brow: (-8.0, 3.0, 2.8, 1.9),
        brow_col: 0x18100e,
        nose: (20.4, 2.4, 5.2, 2.8, 0.9),
        mouth: (30.4, 8.8, -0.6, 1.0, 2.2, 1.8),
        lips: [0xa86458, 0x7c4440, 0x844a42],
        age: 0.7,
        worn: 0.7,
        freckles: false,
        hair: Hair::Oiled,
        hue: [0x0e0a0e, 0x2c242c, 0x8c849c],
        beard: 3,
    },
    // big, handsome, silver, with a beard like a bishop's; one would trust him
    Look {
        trade: Trade::Mutual,
        skin: Skin {
            deep: 0x542c1c,
            dark: 0x94603f,
            mid: 0xc08a62,
            lit: 0xdcac80,
            high: 0xf8d8ac,
            blush: 0xc46850,
        },
        shape: [
            (0.0, -36.0),
            (16.0, -34.0),
            (25.0, -22.0),
            (27.4, -5.0),
            (27.2, 9.0),
            (25.0, 23.0),
            (19.0, 35.0),
            (9.6, 42.0),
            (0.0, 43.4),
        ],
        turn: 6.0,
        tilt: 0.0,
        eye: (12.0, 6.2, 2.6, 1.0, 2.2),
        iris: (0x1c3044, 0x5c8cb0),
        lash: 0.0,
        brow: (-7.8, 1.6, 1.8, 3.6),
        brow_col: 0x74686a,
        nose: (17.0, 3.6, 7.0, 4.4, 0.4),
        mouth: (27.6, 9.4, 1.0, 1.8, 3.0, 0.6),
        lips: [0xb87468, 0x8c5048, 0x94544c],
        age: 0.6,
        worn: 0.3,
        freckles: false,
        hair: Hair::Oiled,
        hue: [0x54505c, 0xa09ca8, 0xf0ecf0],
        beard: 2,
    },
];

// ---- *The Heron's Mask*
/// Dona Beatriz, who had one of her heads, and slept till the bells.
const BEATRIZ: Look = Look {
    trade: Trade::Widow,
    skin: Skin {
        deep: 0x6c3c34,
        dark: 0xac7c68,
        mid: 0xd4a88e,
        lit: 0xeccab0,
        high: 0xfff0e0,
        blush: 0xc87c78,
    },
    shape: [
        (0.0, -35.0),
        (13.0, -33.4),
        (21.6, -23.0),
        (24.4, -7.0),
        (24.6, 5.0),
        (20.0, 19.0),
        (12.6, 31.4),
        (5.8, 38.6),
        (0.0, 39.8),
    ],
    turn: -6.0,
    tilt: 0.07,
    eye: (11.8, 7.0, 2.7, 0.4, 4.0),
    iris: (0x2c2838, 0x6c6c8c),
    lash: 1.0,
    brow: (-10.0, 3.4, 2.4, 1.7),
    brow_col: 0x30201e,
    nose: (17.2, 2.4, 5.2, 3.0, 0.4),
    mouth: (25.4, 7.6, -0.8, 2.4, 3.2, 0.0),
    lips: [0xb0585c, 0x7c3440, 0x883c46],
    age: 0.45,
    worn: 0.8,
    freckles: false,
    hair: Hair::Knot,
    hue: [0x1c1214, 0x44302e, 0x8c706c],
    beard: 0,
};
/// Caio Brandão, who quarrelled with his master; and sang till three.
const CAIO: Look = Look {
    trade: Trade::Glass,
    skin: Skin {
        deep: 0x50280f,
        dark: 0x8c5430,
        mid: 0xb87a4c,
        lit: 0xd89c68,
        high: 0xf8c890,
        blush: 0xd06444,
    },
    shape: [
        (0.0, -34.0),
        (15.0, -32.0),
        (23.4, -21.0),
        (25.4, -6.0),
        (25.2, 7.0),
        (21.6, 20.0),
        (14.4, 31.0),
        (7.4, 38.0),
        (0.0, 39.4),
    ],
    turn: 7.0,
    tilt: 0.1,
    eye: (12.4, 6.9, 3.5, 1.6, 2.2),
    iris: (0x2c1c0c, 0x84602c),
    lash: 0.35,
    brow: (-9.6, 1.0, 3.2, 3.0),
    brow_col: 0x20120e,
    nose: (15.4, 3.0, 6.6, 4.4, 0.0),
    mouth: (25.2, 9.0, -1.0, 2.2, 3.4, 0.0),
    lips: [0xbc6c5c, 0x884840, 0x904e44],
    age: 0.0,
    worn: 0.75,
    freckles: false,
    hair: Hair::Mop,
    hue: [0x180e0c, 0x40281e, 0x90603c],
    beard: 0,
};
/// Doctor Amaro Luz. Thou art pale; it is the damp.
const LUZ: Look = Look {
    trade: Trade::Physic,
    skin: Skin {
        deep: 0x643c34,
        dark: 0xa47864,
        mid: 0xcca288,
        lit: 0xe6c4a8,
        high: 0xfceada,
        blush: 0xc47c70,
    },
    shape: [
        (0.0, -40.0),
        (14.0, -38.0),
        (22.0, -26.0),
        (23.6, -8.0),
        (23.0, 7.0),
        (20.4, 22.0),
        (14.6, 35.0),
        (7.6, 43.6),
        (0.0, 45.4),
    ],
    turn: 6.0,
    tilt: 0.05,
    eye: (11.4, 6.2, 2.4, 1.8, 2.6),
    iris: (0x3c4c50, 0x90a8a4),
    lash: 0.0,
    brow: (-9.6, 2.0, 3.6, 3.0),
    brow_col: 0xa8a09c,
    nose: (19.2, 2.8, 6.0, 3.8, 0.3),
    mouth: (28.6, 9.6, 1.8, 1.2, 2.4, 0.0),
    lips: [0xb87870, 0x8c5450, 0x945a54],
    age: 1.0,
    worn: 0.45,
    freckles: false,
    hair: Hair::Bald,
    hue: [0x7c7678, 0xbcb6b4, 0xfcf8f4],
    beard: 0,
};
/// Tito Reis: one sees everything from up here.
const TITO: Look = Look {
    trade: Trade::Lute,
    skin: Skin {
        deep: 0x28120c,
        dark: 0x583020,
        mid: 0x844c34,
        lit: 0xa86c4a,
        high: 0xd89c70,
        blush: 0x9c4838,
    },
    shape: [
        (0.0, -35.0),
        (14.0, -33.0),
        (22.6, -22.0),
        (26.0, -6.0),
        (25.0, 6.0),
        (20.0, 19.0),
        (13.0, 32.0),
        (6.8, 41.0),
        (0.0, 42.6),
    ],
    turn: -8.0,
    tilt: -0.1,
    eye: (12.2, 6.8, 2.7, -1.6, 2.2),
    iris: (0x241408, 0x8c5c20),
    lash: 0.3,
    brow: (-9.0, 3.4, -0.4, 2.6),
    brow_col: 0x140c0c,
    nose: (17.4, 3.2, 7.4, 4.4, 0.3),
    mouth: (26.4, 11.6, 2.2, 2.2, 3.4, 2.6),
    lips: [0xb0645c, 0x74383a, 0x804240],
    age: 0.25,
    worn: 0.3,
    freckles: false,
    hair: Hair::Long,
    hue: [0x100a0e, 0x30201f, 0x7c5848],
    beard: 3,
};
/// Nilza the ferrywoman: any quay, any hour.
const NILZA: Look = Look {
    trade: Trade::Ferry,
    skin: Skin {
        deep: 0x48200f,
        dark: 0x844c2a,
        mid: 0xac7044,
        lit: 0xcc925c,
        high: 0xf0c088,
        blush: 0xc05c3c,
    },
    shape: [
        (0.0, -32.0),
        (17.0, -30.0),
        (26.4, -18.0),
        (28.8, -2.0),
        (29.8, 11.0),
        (28.6, 23.0),
        (21.0, 33.6),
        (10.4, 38.6),
        (0.0, 39.4),
    ],
    turn: 4.0,
    tilt: -0.05,
    eye: (12.8, 6.0, 1.9, 1.0, 2.0),
    iris: (0x1c2c2c, 0x6c9c94),
    lash: 0.0,
    brow: (-7.6, 0.6, 1.4, 2.6),
    brow_col: 0x5c4c48,
    nose: (15.0, 4.2, 8.4, 5.4, 0.6),
    mouth: (26.0, 11.0, -0.4, 1.4, 2.6, 1.8),
    lips: [0xa86450, 0x78443a, 0x804a3e],
    age: 1.0,
    worn: 0.5,
    freckles: true,
    hair: Hair::Knot,
    hue: [0x54484a, 0x94888a, 0xdcd4d0],
    beard: 0,
};

fn of_velaquara(l: &Look) -> Vec<u8> {
    let trade = l.trade;
    let mut p = Paint::new(|x, y| match trade {
        t if t.elven() => elves::far_off(t, x, y),
        t if t.kanakpur() => kanakpur::far_off(t, x, y),
        t if t.boils() => alchemy::far_off(t, x, y),
        Trade::Watch => c(evening(x, y)),
        Trade::Lute => mix(c(0x141838), c(0x44305c), ease(0.0, 170.0, y)),
        Trade::Ferry => mix(c(0x90b4bc), c(0xf0dcb8), ease(0.0, 96.0, y)),
        Trade::Glass => mix(c(0x1c1418), c(0x4c2820), ease(150.0, 20.0, x + y * 0.2)),
        Trade::Widow => mix(c(0x4c3c50), c(0x302834), ease(0.0, 170.0, y)),
        _ => mix(c(0x3c2c34), c(0x6c4c40), ease(170.0, 10.0, y + x * 0.3)),
    });
    match trade {
        Trade::Watch => behind_the_watch(&mut p),
        Trade::Ribbon => behind_the_counter(&mut p),
        Trade::Mutual => behind_the_desk(&mut p),
        t if t.elven() => elves::behind(&mut p, t),
        t if t.kanakpur() => kanakpur::behind(&mut p, t),
        t if t.boils() => alchemy::behind(&mut p, t),
        t => behind_the_five(&mut p, t),
    }
    let (body, head) = ((1.16, (-12.5, -9.0)), (1.34, (75.0, 82.0)));
    let as_head = |p: &mut Paint| {
        (p.zoom, p.at) = head;
        p.tilt = l.tilt;
    };
    as_head(&mut p);
    if trade.soft() {
        if l.hair != Hair::Bald {
            elves::hair_behind(&mut p, l);
        }
    } else {
        hair_behind(&mut p, l);
    }
    // ---- the neck, the shoulders, and what is on them
    (p.zoom, p.at, p.tilt) = (body.0, body.1, 0.0);
    let skin = l.skin;
    let stout = if l.shape[5].0 > 24.5 && trade == Trade::Mutual {
        4.0
    } else if trade.soft() {
        if l.lash < 0.5 || l.shape[5].0 > 24.5 {
            -0.6
        } else {
            -3.6
        }
    } else {
        0.0
    };
    p.on(
        &curve(
            &[
                (60.0 - stout, 104.0),
                (91.0 + stout, 104.0),
                (90.0 + stout, 138.0),
                (104.0, 148.0),
                (134.0, 158.0),
                (148.0, 192.0),
                (6.0, 192.0),
                (22.0, 158.0),
                (50.0, 149.0),
                (61.0 - stout, 138.0),
            ],
            true,
        ),
        |x, _| {
            mix(
                c(skin.dark),
                c(skin.lit),
                0.74 - (x - 60.0).max(0.0) * 0.011,
            )
        },
        |p| {
            let under = if trade.soft() { skin.dark } else { skin.deep };
            p.soft(76.0, 132.0, 32.0, 17.0, 0.05, under, 0.95);
            p.soft(90.0, 140.0, 9.0, 18.0, -0.1, under, 0.5);
        },
    );
    match trade {
        Trade::Watch | Trade::Ribbon | Trade::Mutual => clothes(&mut p, trade, &skin),
        t if t.elven() => elves::clothes(&mut p, t),
        t if t.kanakpur() => kanakpur::clothes(&mut p, t),
        t if t.boils() => alchemy::clothes(&mut p, t),
        t => clothes_of_the_five(&mut p, t),
    }
    as_head(&mut p);
    p.bones = Some(Bones {
        long: 1.0,
        wide: 1.0,
        jaw: 1.0,
        turn: l.turn,
    });
    if trade.soft() {
        elves::face(&mut p, l);
        p.bones = None;
        if trade.boils() {
            alchemy::worn(&mut p, l);
        } else if trade.elven() {
            elves::worn(&mut p, l);
        } else {
            kanakpur::worn(&mut p, l);
        }
    } else {
        countenance(&mut p, l);
        p.bones = None;
        hair_before(&mut p, l);
    }
    p.finish(120, 4.0, 1)
}

/// The face itself: light and shade, and hardly a line.
fn countenance(p: &mut Paint, l: &Look) {
    let skin = l.skin;
    let chin = l.shape[8].1;
    let (ex, ew, eh, down, lid) = l.eye;
    let (nl, nb, nw, nt, hook) = l.nose;
    let (my, mw, up, lt, lb, wry) = l.mouth;
    // the ears: the one that is turned to us is seen
    for s in [-1.0f32, 1.0] {
        let x = l.shape[4].0 - 1.0;
        let e = curve(
            &[
                (s * (x - 1.0), -5.0),
                (s * (x + 3.6), -7.4),
                (s * (x + 5.8), -1.0),
                (s * (x + 4.0), 8.0),
                (s * (x + 1.0), 13.0),
                (s * (x - 2.0), 10.0),
            ],
            true,
        );
        p.on(
            &e,
            |x, y| mix(c(skin.mid), c(skin.dark), 0.35 + x * 0.014 + y * 0.012),
            |p| p.soft(s * (x + 1.6), 1.0, 2.4, 6.0, 0.0, skin.deep, 0.6),
        );
    }
    let half = curve(&l.shape, false);
    p.on(
        &whole(&half),
        |x, y| {
            let q = (x / 32.0, (y - 4.0) / 47.0);
            let z = (1.0 - q.0 * q.0 - q.1 * q.1).max(0.0).sqrt();
            let n = -0.36 * q.0 - 0.28 * q.1 + 0.85 * z;
            if n < 0.55 {
                mix(c(skin.dark), c(skin.mid), ease(-0.1, 0.55, n))
            } else {
                mix(c(skin.mid), c(skin.lit), ease(0.55, 0.88, n))
            }
        },
        |p| {
            p.soft(-6.0, -19.0, 15.0, 9.0, -0.1, skin.high, 0.5);
            p.soft(10.0, -19.0, 10.0, 7.0, 0.1, skin.lit, 0.4);
            for s in [-1.0f32, 1.0] {
                let k = if s < 0.0 { 1.0 } else { 0.7 };
                p.soft(s * 15.6, 10.6, 9.0, 7.0, s * 0.35, skin.high, 0.55 * k);
                p.soft(s * 17.0, 13.6, 9.6, 7.4, s * 0.3, skin.blush, 0.42);
                // the hollow under the bone, in those who have one
                p.soft(
                    s * 18.0,
                    23.0,
                    6.0,
                    11.0,
                    s * 0.5,
                    skin.deep,
                    0.1 + 0.34 * l.age * ease(27.0, 22.0, l.shape[5].0),
                );
                // the hollows of the eyes
                p.soft(s * ex, -3.4, 10.0, 5.6, s * 0.1, skin.dark, 0.62);
                p.soft(s * 5.4, -2.0, 3.2, 6.0, 0.0, skin.dark, 0.6);
                p.soft(
                    s * (ex - 0.6),
                    eh + 3.0,
                    8.0,
                    2.6,
                    s * 0.12,
                    skin.deep,
                    0.16 + 0.34 * l.worn,
                );
                p.soft(
                    s * ex,
                    eh + 6.6,
                    8.4,
                    2.6,
                    s * 0.12,
                    skin.high,
                    0.28 + 0.2 * l.worn,
                );
                p.soft(s * 24.6, -16.0, 6.0, 18.0, 0.0, skin.dark, 0.5);
            }
            p.soft(27.0, 12.0, 9.0, 30.0, 0.05, skin.deep, 0.5);
            p.soft(4.0, chin + 1.0, 26.0, 7.0, 0.0, skin.dark, 0.7);
            p.soft(-1.0, chin - 6.0, 7.6, 4.6, 0.0, skin.high, 0.5);
            // ---- the nose
            let tip = nl - nt * 0.5;
            p.smudge(
                &[
                    (nb + 0.8, -4.0),
                    (nb + 0.6, tip * 0.4),
                    (nb + 1.4, tip * 0.75),
                    (nw * 0.8, tip),
                ],
                |t| 2.0 + 1.6 * t,
                skin.dark,
                0.3,
            );
            p.smudge(
                &[
                    (nb + 1.4, 0.0),
                    (nb + 1.4, tip * 0.5),
                    (nw * 0.8, tip * 0.92),
                ],
                |t| 1.2 + 1.4 * t,
                skin.deep,
                0.1,
            );
            p.smudge(
                &[(-nb - 0.8, -4.0), (-nb - 0.8, tip * 0.5), (-nw * 0.8, tip)],
                |t| 1.8 + 1.0 * t,
                skin.dark,
                0.15,
            );
            p.smudge(
                &[(-0.6, -6.0), (-0.8, tip * 0.4), (-0.8, tip - 2.0)],
                |t| 1.4 + nb * 0.3 + 0.5 * t,
                skin.high,
                0.3,
            );
            if hook > 0.0 {
                // it has a bend in it
                p.soft(-0.6, tip * 0.4, nb + 0.4, 3.2, 0.0, skin.high, 0.75 * hook);
                p.soft(nb + 1.0, tip * 0.42, 1.8, 3.6, 0.0, skin.deep, 0.42 * hook);
                p.soft(0.0, tip * 0.7, nb + 0.6, 2.2, 0.0, skin.dark, 0.32 * hook);
            }
            p.soft(0.0, tip, nt + 1.6, nt + 0.8, 0.0, skin.lit, 0.65);
            for s in [-1.0f32, 1.0] {
                p.soft(
                    s * nw * 0.82,
                    nl - 1.6,
                    nw * 0.4,
                    2.9,
                    0.0,
                    if s < 0.0 { skin.lit } else { skin.mid },
                    0.75,
                );
                p.smudge(
                    &[
                        (s * nw * 0.92, nl - 4.4),
                        (s * (nw + 0.6), nl - 1.6),
                        (s * nw * 0.9, nl + 0.8),
                    ],
                    |_| 1.2,
                    skin.deep,
                    0.18,
                );
            }
            p.soft(-1.0, tip - 0.8, nt * 0.62, nt * 0.52, 0.0, skin.high, 0.95);
            if l.trade == Trade::Mutual && nt > 5.0 {
                p.soft(0.0, tip + 0.4, nt + 1.0, nt * 0.8, 0.0, skin.blush, 0.55);
                p.soft(-1.6, tip - 1.4, 1.8, 1.5, 0.0, skin.high, 0.9);
            }
            p.smudge(
                &[
                    (-nw * 0.9, nl + 0.6),
                    (-nw * 0.45, nl + 1.4),
                    (0.0, nl + 2.4 + hook),
                    (nw * 0.45, nl + 1.4),
                    (nw * 0.9, nl + 0.6),
                ],
                |t| 0.7 + 0.8 * (t * PI).sin(),
                skin.deep,
                0.3,
            );
            for s in [-1.0f32, 1.0] {
                p.soft(
                    s * nw * 0.46,
                    nl + 0.7,
                    nw * 0.3,
                    1.25,
                    s * -0.25,
                    mixed(skin.deep, 0x100404, 0.5),
                    0.95,
                );
            }
            p.soft(0.6, nl + 3.6, nw, 2.2, 0.0, skin.dark, 0.6);
            p.soft(0.0, (nl + my) * 0.5 + 0.6, 1.2, 2.2, 0.0, skin.dark, 0.5);
            // ---- what years do
            for s in [-1.0f32, 1.0] {
                let lift = if s > 0.0 { wry } else { 0.0 };
                p.smudge(
                    &[
                        (s * (nw + 1.2), nl - 1.6),
                        (s * (mw * 0.86 + 3.4), (nl + my) * 0.5),
                        (s * (mw + 3.6), my - up - lift + 1.0),
                    ],
                    |t| 0.9 + 0.7 * (t * PI).sin(),
                    skin.deep,
                    0.05 + 0.17 * l.age,
                );
                p.smudge(
                    &[(s * (mw * 0.95 + 5.4), nl), (s * (mw + 6.4), my - 3.0)],
                    |_| 1.8,
                    skin.high,
                    0.1 * l.age,
                );
                if l.age > 0.4 {
                    for k in 0..3 {
                        let d = k as f32 - 1.0;
                        p.stroke(
                            &[
                                (s * (ex + ew + 1.6), down + d * 1.2),
                                (s * (ex + ew + 5.2), down + d * 3.2 + 0.4),
                            ],
                            |t| 0.8 * (1.0 - t),
                            skin.deep,
                            0.5 * l.age,
                        );
                    }
                    for k in 0..2 {
                        let y = -20.0 - k as f32 * 5.0;
                        p.stroke(
                            &[(s * 1.0, y), (s * 7.0, y - 1.2), (s * 14.0, y + 0.6)],
                            |t| 0.8 * (1.0 - t * 0.8),
                            skin.deep,
                            0.32 * l.age,
                        );
                    }
                    p.stroke(
                        &[(s * 1.9, -5.0), (s * 2.5, -8.6), (s * 2.1, -11.6)],
                        |t| 0.8 * (t * PI).sin(),
                        skin.deep,
                        0.5 * l.age,
                    );
                }
                if l.shape[5].0 > 30.0 {
                    // jowls
                    p.smudge(
                        &[
                            (s * 15.0, my + 2.0),
                            (s * 19.0, my + 8.0),
                            (s * 15.0, my + 14.0),
                        ],
                        |_| 1.7,
                        skin.deep,
                        0.14,
                    );
                    p.soft(s * 23.0, my + 5.0, 6.6, 7.6, 0.0, skin.lit, 0.45);
                }
            }
            if l.freckles {
                for k in 0..54 {
                    let r = |q: f32| noise(k as f32, q);
                    let (x, y) = (
                        (r(81.0) - 0.5) * 46.0,
                        3.0 + r(82.0) * 16.0 - (r(83.0) * 6.0),
                    );
                    p.soft(x, y, 0.9, 0.8, 0.0, 0xb86c48, 0.35 + 0.45 * r(84.0));
                }
            }
            if l.beard > 0 {
                p.soft(
                    0.0,
                    my + 7.0,
                    20.0,
                    12.0,
                    0.0,
                    mixed(skin.dark, 0x605868, 0.4),
                    if l.beard == 3 { 0.5 } else { 0.3 },
                );
            }
            // ---- the mouth
            let corner = |s: f32| (s * mw, my - up - if s > 0.0 { wry } else { 0.0 });
            let line = [
                corner(-1.0),
                (-mw * 0.5, my - up * 0.1),
                (0.0, my + 0.5),
                (mw * 0.5, my - up * 0.1 - wry * 0.3),
                corner(1.0),
            ];
            p.soft(0.0, my + lb + 2.6, mw * 0.8, 2.6, 0.0, skin.dark, 0.7);
            let mut top = curve(&line, false);
            top.extend(curve(
                &[
                    corner(1.0),
                    (mw * 0.52, my - lt * 0.8 - wry * 0.3),
                    (mw * 0.17, my - lt),
                    (0.0, my - lt * 0.62),
                    (-mw * 0.17, my - lt),
                    (-mw * 0.52, my - lt * 0.8),
                    corner(-1.0),
                ],
                false,
            ));
            p.fill(&top, |x, y| {
                mix(
                    c(l.lips[2]),
                    c(l.lips[1]),
                    ease(my - lt, my + 0.4, y) * 0.6 + ease(0.0, mw, x) * 0.4,
                )
            });
            let mut low = curve(&line, false);
            low.extend(curve(
                &[
                    corner(1.0),
                    (mw * 0.55, my + lb * 0.74 - wry * 0.2),
                    (0.0, my + lb + 0.5),
                    (-mw * 0.55, my + lb * 0.74),
                    corner(-1.0),
                ],
                false,
            ));
            p.on(
                &low,
                |x, y| {
                    mix(
                        c(l.lips[0]),
                        c(l.lips[1]),
                        ease(my + 0.4, my + lb + 0.6, y) * 0.55 + ease(0.0, mw, x) * 0.4,
                    )
                },
                |p| {
                    p.soft(
                        -1.4,
                        my + lb * 0.56,
                        mw * 0.36,
                        lb * 0.26,
                        0.0,
                        mixed(l.lips[0], 0xffe0d8, 0.45),
                        0.75,
                    )
                },
            );
            p.stroke(
                &line,
                |t| 0.5 + 0.6 * (t * PI).sin(),
                mixed(l.lips[1], 0x200808, 0.6),
                0.9,
            );
            for s in [-1.0f32, 1.0] {
                let q = corner(s);
                p.soft(q.0 + s * 0.4, q.1 + 0.2, 1.6, 1.4, 0.0, skin.deep, 0.75);
            }
        },
    );
    // ---- the eyes
    for s in [-1.0f32, 1.0] {
        let at = |x: f32, y: f32| (s * (ex + x * ew), y);
        let top = [
            at(-1.0, 1.2),
            at(-0.5, -eh * 0.74),
            at(0.08, -eh),
            at(0.62, -eh * 0.62 + down * 0.25),
            at(1.0, down),
        ];
        let low = [
            at(1.0, down),
            at(0.5, eh * 0.62 + down * 0.4),
            at(0.0, eh * 0.82),
            at(-0.55, eh * 0.66),
            at(-1.0, 1.2),
        ];
        let mut v = curve(&top, false);
        v.extend(curve(&low, false));
        // the lid
        let mut over = curve(&top, false);
        over.extend(curve(
            &[
                at(1.12, down - 0.6),
                at(0.6, -eh - lid * 0.7),
                at(0.0, -eh - lid),
                at(-0.6, -eh * 0.7 - lid * 0.7),
                at(-1.05, 0.4),
            ],
            false,
        ));
        p.fill(&over, |x, y| {
            mix(
                c(skin.dark),
                c(skin.lit),
                0.62 - (x * s - ex).abs() * 0.05 + (y + eh) * 0.05,
            )
        });
        let (ix, iy, r) = (s * (ex - 0.1) - l.turn * 0.12, -eh * 0.1, ew * 0.5);
        p.on(
            &v,
            |x, y| {
                mix(
                    c(0xf4e6d8),
                    c(0xa48478),
                    ease(0.6, -eh, y) * 0.75 + ((x - s * ex) / ew).powi(2) * 0.45,
                )
            },
            |p| {
                p.bead(ix, iy, r + 0.5, 0x140c0c, l.iris.0, l.iris.0);
                p.soft(ix, iy, r * 0.96, r * 0.96, 0.0, l.iris.0, 1.0);
                p.soft(
                    ix + 0.4,
                    iy + r * 0.36,
                    r * 0.86,
                    r * 0.66,
                    0.0,
                    l.iris.1,
                    0.95,
                );
                for _ in 0..3 {
                    p.soft(ix, iy, r * 0.5, r * 0.5, 0.0, 0x040202, 1.0);
                }
                p.smudge(&top, |_| 1.7, 0x2c1410, 0.3);
                p.soft(at(-0.9, 1.2).0, 1.2, 1.3, 1.0, 0.0, 0xc87c70, 0.9);
            },
        );
        for _ in 0..2 {
            p.soft(ix - 1.1, iy - 1.1, 1.1, 1.0, 0.0, 0xffffff, 1.0);
        }
        p.stroke(
            &top,
            |t| 0.8 + (0.7 + 0.9 * l.lash) * (t * 0.85 * PI).sin().max(0.0),
            0x1c100e,
            0.95,
        );
        p.smudge(&low[..4], |_| 0.7, skin.deep, 0.24);
        let fold = [
            at(-1.0, 0.0),
            at(-0.55, -eh * 0.7 - lid * 0.8),
            at(0.0, -eh - lid),
            at(0.6, -eh * 0.8 - lid * 0.75),
            at(1.2, down - 1.0),
        ];
        p.stroke(&fold, |t| 0.5 + 0.6 * (t * PI).sin(), skin.deep, 0.62);
        if l.worn > 0.3 {
            for k in 0..2 {
                let d = k as f32 * 2.0;
                p.smudge(
                    &[
                        at(-0.9, eh + 1.6),
                        at(-0.1, eh + 3.8 + d),
                        at(0.8, eh + 2.0 + d + down * 0.4),
                    ],
                    |t| 0.4 + 0.6 * (t * PI).sin(),
                    skin.deep,
                    (0.3 - 0.1 * k as f32) * l.worn,
                );
            }
        }
        if l.lash > 0.3 {
            for (a, b) in [
                (
                    (0.72, -eh * 0.46 + down * 0.4),
                    (1.06, -eh * 0.9 + down * 0.4),
                ),
                ((0.9, down * 0.7 - 0.6), (1.34, down * 0.5 - 1.8)),
                ((0.45, -eh * 0.8), (0.68, -eh * 1.3)),
            ] {
                p.stroke(
                    &[at(a.0, a.1), at(b.0, b.1)],
                    |t| 1.0 * (1.0 - t),
                    0x1c100e,
                    0.9 * l.lash,
                );
            }
        }
        // ---- the brow
        let (by, arch, end, thick) = l.brow;
        // (one of them is a little higher: it always is)
        let by = by - if s > 0.0 { 0.9 } else { 0.0 };
        let b = [
            (s * 4.6, by + 1.2),
            (s * 8.4, by - arch * 0.45),
            (s * 13.4, by - arch),
            (s * 18.0, by - arch * 0.4 + end * 0.4),
            (s * 21.8, by + end),
        ];
        p.stroke(
            &b,
            |t| thick * (0.72 + 0.4 * ease(0.0, 0.35, t) - 0.85 * ease(0.4, 1.0, t)),
            l.brow_col,
            0.84,
        );
        for k in 0..9 {
            let t = k as f32 / 9.0;
            let x = 4.8 + t * 14.0;
            let y = by + 1.0 - (t * PI * 0.9).sin() * arch * 0.9 + end * 0.3 * t;
            p.stroke(
                &[(s * x, y + thick * 0.45), (s * (x + 1.5), y - thick * 0.5)],
                |_| 0.5,
                if k % 2 == 0 {
                    mixed(l.brow_col, 0xffffff, 0.22 * l.age)
                } else {
                    0x1c1212
                },
                0.6,
            );
        }
    }
    // ---- and what he will not shave
    beard(p, l);
}
fn mixed(a: u32, b: u32, t: f32) -> u32 {
    let q = mix(c(a), c(b), t);
    (q[0] as u32) << 16 | (q[1] as u32) << 8 | q[2] as u32
}
fn beard(p: &mut Paint, l: &Look) {
    let (my, mw, nl) = (l.mouth.0, l.mouth.1, l.nose.0);
    let [dk, md, lt] = l.hue;
    let top = (nl + my) * 0.5 + 0.8;
    match l.beard {
        1 => {
            for s in [-1.0f32, 1.0] {
                let v = [
                    (s * 0.4, top - 0.6),
                    (s * 7.0, top + 0.2),
                    (s * 14.0, top + 4.0),
                    (s * 20.6, top + 0.2),
                    (s * 21.6, top - 7.0),
                ];
                p.stroke(&v, |t| 6.8 * (1.0 - t).powf(0.7) + 0.7, dk, 1.0);
                for k in 0..5 {
                    let o = k as f32 * 1.1 - 2.4;
                    p.stroke(
                        &v.map(|q| (q.0, q.1 + o * ease(23.0, 8.0, q.0.abs()))),
                        |t| 0.7 * (1.0 - 0.5 * t),
                        [md, lt, dk][k % 3],
                        0.75,
                    );
                }
            }
        }
        2 => {
            // from ear to ear, combed
            let j = l.shape[4].0;
            let v = [
                (j - 1.0, 4.0),
                (j + 0.6, 20.0),
                (j - 2.0, 36.0),
                (15.0, 50.0),
                (0.0, 56.0),
            ];
            let mut half = curve(&v, false);
            half.extend(curve(
                &[
                    (0.0, 56.0),
                    (0.0, my + 5.0),
                    (mw * 0.8, my + 4.4),
                    (mw + 2.6, my),
                    (mw + 3.6, top),
                    (18.0, top + 1.0),
                    (22.6, 12.0),
                    (j - 1.0, 4.0),
                ],
                false,
            ));
            for s in [-1.0f32, 1.0] {
                let w: Vec<V> = half.iter().map(|q| (q.0 * s, q.1)).collect();
                p.on(
                    &w,
                    |x, y| mix(c(md), c(dk), 0.35 + x * 0.014 + (y - 30.0) * 0.008),
                    |p| {
                        for k in 0..16 {
                            let u = k as f32 / 15.0;
                            let x = s * (1.0 + u * (j - 1.0));
                            p.stroke(
                                &[
                                    (x, 8.0 + 24.0 * (1.0 - u)),
                                    (x * 0.96 + (k as f32 * 2.1).sin(), 36.0 - 4.0 * u),
                                    (x * 0.6, 56.0 - 14.0 * u),
                                ],
                                |t| 1.2 - 0.6 * t,
                                [lt, md, dk, lt][k % 4],
                                0.75,
                            );
                        }
                    },
                );
                let m = [
                    (s * 0.4, top - 0.8),
                    (s * 6.0, top),
                    (s * 12.0, top + 4.6),
                    (s * 15.0, top + 10.0),
                ];
                p.stroke(&m, |t| 6.0 * (1.0 - t).powf(0.6) + 0.6, md, 1.0);
                for k in 0..4 {
                    let o = k as f32 * 1.2 - 2.0;
                    p.stroke(
                        &m.map(|q| (q.0, q.1 + o)),
                        |t| 0.8 * (1.0 - 0.6 * t),
                        [lt, dk][k % 2],
                        0.7,
                    );
                }
            }
        }
        3 => {
            for s in [-1.0f32, 1.0] {
                let m = [
                    (s * 1.2, top + 0.4),
                    (s * 6.0, top + 0.6),
                    (s * 11.4, top + 3.6),
                ];
                p.stroke(&m, |t| 2.4 * (1.0 - t) + 0.6, dk, 0.95);
            }
            let y = my + l.mouth.4;
            p.stroke(
                &[(0.0, y + 2.4), (0.2, y + 6.0), (0.0, y + 11.0)],
                |t| 2.0 + 4.0 * (t * PI).sin(),
                dk,
                0.95,
            );
            p.stroke(&[(-0.8, y + 4.0), (-0.8, y + 10.0)], |_| 0.7, lt, 0.7);
        }
        _ => {}
    }
}

/// The hair that is behind the head. (In the head's own places.)
fn hair_behind(p: &mut Paint, l: &Look) {
    let [dk, md, lt] = l.hue;
    let w = l.shape[3].0;
    match l.hair {
        Hair::Curls => curls(
            p,
            l,
            &(0..34)
                .map(|k| {
                    let a = k as f32 / 33.0 * PI * 1.36 - 0.18 * PI;
                    (a.cos() * (w + 4.0), 2.0 - a.sin() * 38.0)
                })
                .collect::<Vec<V>>(),
            5.4,
        ),
        Hair::Knot => {
            let s = l.turn.signum();
            let at = (s * (w + 1.0), -28.0);
            p.on(
                &curve(
                    &(0..12)
                        .map(|k| {
                            let a = k as f32 / 12.0 * TAU;
                            (at.0 + a.cos() * 12.5, at.1 + a.sin() * 11.0)
                        })
                        .collect::<Vec<V>>(),
                    true,
                ),
                |x, y| mix(c(md), c(dk), 0.4 + (x - at.0) * 0.03 + (y - at.1) * 0.04),
                |p| {
                    for k in 0..8 {
                        let r = 1.6 + k as f32 * 1.4;
                        let v: Vec<V> = (0..9)
                            .map(|j| {
                                let a = j as f32 / 8.0 * 4.6 + k as f32;
                                (at.0 + a.cos() * r, at.1 + a.sin() * r * 0.88)
                            })
                            .collect();
                        p.stroke(&v, |_| 0.9, [lt, dk, md][k % 3], 0.7);
                    }
                },
            );
            p.fill(
                &curve(
                    &whole(&[
                        (0.0, -41.0),
                        (15.0, -39.0),
                        (w, -28.0),
                        (w + 3.4, -8.0),
                        (w + 1.0, 10.0),
                        (0.0, 12.0),
                    ]),
                    true,
                ),
                |x, _| mix(c(md), c(dk), 0.6 + x * 0.014),
            );
        }
        Hair::Up => {
            let mut v = vec![];
            for k in 0..46 {
                let r = |q: f32| noise(k as f32, q);
                let a = r(91.0) * TAU;
                v.push((
                    a.cos() * 19.0 * r(92.0).sqrt() + l.turn * 0.9,
                    -41.0 + a.sin() * 12.0 * r(92.0).sqrt(),
                ));
            }
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
            v.reverse();
            curls(p, l, &v, 6.2);
            p.fill(
                &curve(
                    &whole(&[
                        (0.0, -42.0),
                        (16.0, -39.0),
                        (w + 1.0, -28.0),
                        (w + 5.0, -8.0),
                        (w + 2.0, 12.0),
                        (0.0, 12.0),
                    ]),
                    true,
                ),
                |x, _| mix(c(md), c(dk), 0.55 + x * 0.014),
            );
        }
        Hair::Oiled => p.fill(
            &curve(
                &whole(&[
                    (0.0, -43.0),
                    (14.0, -41.0),
                    (w - 0.4, -30.0),
                    (w + 2.6, -10.0),
                    (w + 1.0, 6.0),
                    (0.0, 8.0),
                ]),
                true,
            ),
            |x, _| mix(c(md), c(dk), 0.6 + x * 0.014),
        ),
        Hair::Mop => p.fill(
            &curve(
                &whole(&[
                    (0.0, -42.0),
                    (17.0, -39.0),
                    (w + 1.0, -26.0),
                    (w + 3.0, -8.0),
                    (w, 8.0),
                    (0.0, 8.0),
                ]),
                true,
            ),
            |x, _| mix(c(md), c(dk), 0.7 + x * 0.014),
        ),
        Hair::Long => {
            // waves, to the shoulder
            for s in [-1.0f32, 1.0] {
                for k in 0..13 {
                    let u = k as f32 / 12.0;
                    let x = s * (w * 0.5 + u * (w * 0.62 + 2.0));
                    let v: Vec<V> = (0..8)
                        .map(|j| {
                            let y = -30.0 + j as f32 * 11.0;
                            (
                                x + s * (2.4 * (y * 0.13 + u * 3.0).sin() + (y + 30.0) * 0.03),
                                y,
                            )
                        })
                        .collect();
                    p.stroke(&v, |_| 5.0, mixed(md, dk, 0.45 + s * 0.2), 1.0);
                    p.stroke(&v, |_| 1.0, [lt, dk, md][k % 3], 0.7);
                }
            }
            p.fill(
                &curve(
                    &whole(&[
                        (0.0, -42.0),
                        (16.0, -39.0),
                        (w + 1.0, -28.0),
                        (w + 4.0, -6.0),
                        (0.0, 0.0),
                    ]),
                    true,
                ),
                |x, _| mix(c(md), c(dk), 0.6 + x * 0.014),
            );
        }
        Hair::Bald => p.fill(
            &curve(
                &whole(&[
                    (0.0, -20.0),
                    (w, -20.0),
                    (w + 3.6, -10.0),
                    (w + 3.0, 6.0),
                    (w - 2.0, 14.0),
                    (0.0, 14.0),
                ]),
                true,
            ),
            |x, _| mix(c(md), c(dk), 0.5 + x * 0.014),
        ),
    }
}
/// Ringlets, one over another: each a turn of the brush, lit above.
fn curls(p: &mut Paint, l: &Look, at: &[V], r: f32) {
    let [dk, md, lt] = l.hue;
    for (k, &(x, y)) in at.iter().enumerate() {
        let r = r * (0.8 + 0.45 * noise(k as f32, 95.0));
        let side = ease(-30.0, 30.0, x) * 0.5;
        p.bead(x, y, r, dk, mixed(md, dk, side), mixed(lt, md, side));
        let a0 = noise(k as f32, 96.0) * TAU;
        for (q, col) in [(0.72f32, dk), (0.42, mixed(lt, dk, side))] {
            let v: Vec<V> = (0..7)
                .map(|j| {
                    let a = a0 + j as f32 * 0.72;
                    (x + a.cos() * r * q, y + a.sin() * r * q)
                })
                .collect();
            p.stroke(&v, |t| 0.4 + 1.0 * (t * PI).sin(), col, 0.8);
        }
    }
}
/// And the hair that is before it, with whatever is in it or on it.
fn hair_before(p: &mut Paint, l: &Look) {
    let [dk, md, lt] = l.hue;
    let w = l.shape[3].0;
    let t = l.turn;
    // from a parting, down either side to the ear
    let drawn = |p: &mut Paint, part: f32, low: f32, ear: f32, to: V| {
        for s in [-1.0f32, 1.0] {
            let v = curve(
                &[
                    (part, -42.0),
                    (s * w * 0.62, -40.0),
                    (s * (w + 0.8), -28.0),
                    (s * (w + 3.8), -10.0),
                    (s * (w + 2.4), ear),
                    (s * (w - 0.6), ear - 1.0),
                    (s * (w - 0.8), -10.0),
                    (s * (w - 5.0), low + 5.0),
                    (s * w * 0.42 + part * 0.5, low - 2.0),
                    (part, low - 5.0),
                ],
                true,
            );
            p.on(
                &v,
                |x, _| mix(c(md), c(dk), 0.42 + x * 0.014),
                |p| {
                    for k in 0..15 {
                        let u = k as f32 / 14.0;
                        let a = (
                            part + s * u * (w - part.abs() * 0.4),
                            low - 5.0 + 17.0 * u * u + if u > 0.9 { 6.0 } else { 0.0 },
                        );
                        let m = ((a.0 + to.0 * s) * 0.5 + s * 3.0, (a.1 + to.1) * 0.5 - 5.0);
                        p.stroke(
                            &[a, m, (to.0 * s, to.1)],
                            |_| 0.9,
                            [lt, dk, md, dk][k % 4],
                            if k % 4 == 0 { 0.55 } else { 0.7 },
                        );
                    }
                    p.soft(-w * 0.5, -35.0, 12.0, 4.0, -0.5, lt, 0.5);
                },
            );
        }
    };
    match l.hair {
        Hair::Curls => {
            let v: Vec<V> = (0..12)
                .flat_map(|k| {
                    let y = -22.0 + k as f32 * 2.6;
                    [
                        (-(w + 1.0) - (k % 2) as f32 * 2.4, y),
                        (w + 1.0 + (k % 2) as f32 * 2.4, y),
                    ]
                })
                .collect();
            curls(p, l, &v, 3.8);
        }
        Hair::Mop => {
            let mut v: Vec<V> = (0..64)
                .map(|k| {
                    let r = |q: f32| noise(k as f32, q);
                    let a = PI * (-0.08 + 1.16 * r(101.0));
                    let d = 0.72 + 0.32 * r(102.0);
                    (a.cos() * (w + 3.0) * d, 4.0 - a.sin() * 42.0 * d)
                })
                .filter(|q| q.1 < -21.0 + (q.0 * 0.13).powi(2) * 0.8 || q.0.abs() > w - 1.5)
                .collect();
            v.sort_by(|a, b| a.1.total_cmp(&b.1));
            curls(p, l, &v, 5.0);
            curls(
                p,
                l,
                &[(-9.0, -21.0), (4.0, -19.4), (13.0, -21.6), (-2.0, -23.0)],
                3.8,
            );
        }
        Hair::Long => drawn(p, t * 0.9, -24.0, 12.0, (w + 2.0, 4.0)),
        Hair::Knot => drawn(p, t * 0.5, -24.0, 4.0, (w * 0.9, -34.0)),
        Hair::Up => {
            drawn(p, -t * 0.7, -24.0, 6.0, (w * 0.4, -44.0));
            // what has come down, over the day
            for (x, y, s) in [
                (w + 2.0, 2.0, 1.0f32),
                (-w - 1.6, 0.0, -1.0),
                (w + 0.4, 6.0, 1.0),
            ] {
                let v: Vec<V> = (0..9)
                    .map(|k| {
                        let k = k as f32;
                        (x + s * 1.6 * (k * 1.5 + x).sin(), y + k * 4.0)
                    })
                    .collect();
                p.stroke(&v, |t| 2.6 * (1.0 - 0.7 * t), dk, 1.0);
                p.stroke(&v, |t| 1.2 * (1.0 - 0.6 * t), lt, 0.8);
            }
            curls(
                p,
                l,
                &[
                    (-14.0, -27.0),
                    (-20.0, -21.0),
                    (-6.0, -29.6),
                    (17.0, -25.0),
                    (22.0, -18.0),
                ],
                3.4,
            );
        }
        Hair::Oiled => {
            drawn(p, -t * 1.3, -25.0, 7.0, (w + 1.0, -22.0));
            p.soft(-9.0, -37.0, 13.0, 3.0, -0.2, lt, 0.6);
        }
        Hair::Bald => {
            for s in [-1.0f32, 1.0] {
                p.on(
                    &curve(
                        &[
                            (s * (w - 2.4), -18.0),
                            (s * (w + 2.0), -19.0),
                            (s * (w + 4.4), -8.0),
                            (s * (w + 3.0), 6.0),
                            (s * (w + 0.6), 14.0),
                            (s * (w - 1.4), 6.0),
                            (s * (w - 1.0), -6.0),
                        ],
                        true,
                    ),
                    |x, _| mix(c(md), c(dk), 0.4 + x * 0.014),
                    |p| {
                        for k in 0..8 {
                            let y = -18.0 + k as f32 * 3.6;
                            p.stroke(
                                &[
                                    (s * (w - 2.0), y + 3.0),
                                    (s * (w + 1.4), y),
                                    (s * (w + 5.0), y + 1.6),
                                ],
                                |_| 0.9,
                                [lt, dk][k % 2],
                                0.75,
                            );
                        }
                    },
                );
            }
            // and nine more, that are brought over from the one side
            for k in 0..9 {
                let o = k as f32 * 1.5;
                p.stroke(
                    &[
                        (-w - 0.4 + o * 0.2, -17.0 - o * 0.9),
                        (-13.0 + o * 0.4, -31.0 - o * 0.55),
                        (4.0, -33.6 - o * 0.42),
                        (19.0 - o * 0.3, -27.0 - o * 0.7),
                    ],
                    |t| 1.1 - 0.7 * t,
                    [dk, md][k % 2],
                    0.85,
                );
            }
            p.soft(-7.0, -27.0, 7.0, 4.0, -0.2, 0xffffff, 0.4);
        }
    }
    match l.trade {
        Trade::Watch => cap(p, l, w),
        Trade::Ribbon => {
            let s = if t >= 0.0 { -1.0 } else { 1.0 };
            pencil(p, (s * (w + 13.0), -16.0), (s * (w - 0.6), 5.0), 0xc84838);
            let (x, y) = (-s * 13.0, -35.0);
            let (a, b) = if l.hair == Hair::Up && l.hue[1] == 0xa8502a {
                (0x1c4c8c, 0x78b0ec)
            } else if l.hair == Hair::Knot {
                (0x8c2438, 0xf06c78)
            } else {
                (0x9c6c14, 0xf8d464)
            };
            for v in [
                [
                    (x, y),
                    (x - 11.0, y - 9.0),
                    (x - 17.0, y - 3.0),
                    (x - 13.0, y + 5.0),
                    (x - 5.0, y + 4.0),
                ],
                [
                    (x, y),
                    (x + 9.0, y - 11.0),
                    (x + 17.0, y - 9.0),
                    (x + 16.0, y),
                    (x + 7.0, y + 4.0),
                ],
                [
                    (x, y),
                    (x - 6.0, y + 7.0),
                    (x - 6.0, y + 17.0),
                    (x - 1.0, y + 14.0),
                    (x + 1.0, y + 6.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |px, py| mix(c(a), c(b), 0.5 + 0.42 * ((px + py) * 0.45).sin()),
                    |_| {},
                );
            }
            p.bead(x, y, 4.0, a, mixed(a, b, 0.6), 0xffffff);
            p.pearl(s * (l.shape[4].0 + 1.4), 14.0, 1.9);
        }
        Trade::Mutual => {}
        _ => worn_by_the_five(p, l),
    }
}
/// The cap of the Watch: blue, and it has been rained on; and a lantern on the
/// front of it, in brass.
fn cap(p: &mut Paint, l: &Look, w: f32) {
    let t = l.turn * 0.8;
    let crown = curve(
        &[
            (-w - 3.0, -21.0),
            (-w - 6.0, -34.0),
            (-w - 1.0, -46.0),
            (-10.0, -51.0),
            (12.0, -51.0),
            (w + 2.0, -46.0),
            (w + 6.0, -34.0),
            (w + 3.0, -21.0),
            (14.0, -27.0),
            (0.0, -28.6),
            (-14.0, -27.0),
        ],
        true,
    );
    p.on(
        &crown,
        |x, y| {
            mix(
                c(0x5078b0),
                c(0x18284c),
                0.4 + x * 0.013 + (y + 40.0) * 0.012,
            )
        },
        |p| {
            for k in -2..=2 {
                let x = k as f32 * 11.0 + t;
                p.smudge(
                    &[(x * 1.1, -52.0), (x, -40.0), (x * 0.96, -28.0)],
                    |_| 2.4,
                    0x101c3c,
                    0.13,
                );
            }
            p.soft(-13.0, -45.0, 14.0, 4.6, -0.15, 0x90b4e0, 0.5);
        },
    );
    let band = [
        (-w - 3.4, -19.6),
        (-17.0, -24.6),
        (t * 0.6, -26.8),
        (17.0, -24.6),
        (w + 3.4, -19.6),
    ];
    p.stroke(&band, |_| 7.0, 0x101c38, 1.0);
    p.stroke(&band.map(|q| (q.0, q.1 - 3.4)), |_| 1.4, 0xe0b050, 1.0);
    p.stroke(&band.map(|q| (q.0, q.1 + 3.2)), |_| 0.9, 0xa87828, 1.0);
    p.smudge(
        &[(-19.0 + t, -13.0), (t, -13.6), (19.0 + t, -13.0)],
        |_| 4.4,
        l.skin.deep,
        0.22,
    );
    p.on(
        &curve(
            &[
                (-22.0 + t * 0.5, -21.0),
                (-10.0 + t, -24.0),
                (10.0 + t, -24.0),
                (22.0 + t * 0.5, -21.0),
                (20.0 + t, -15.6),
                (t * 1.4, -12.4),
                (-20.0 + t, -15.6),
            ],
            true,
        ),
        |x, y| {
            mix(
                c(0x3c3c46),
                c(0x08080c),
                ease(-24.0, -13.0, y) + (x - t) * 0.01,
            )
        },
        |p| p.soft(-6.0 + t, -18.6, 11.0, 1.8, 0.08, 0xb4c0d4, 0.6),
    );
    let (x, y) = (t * 1.2, -38.6);
    p.bead(x, y, 7.4, 0x5c3810, 0xd8a03c, 0xfff0b0);
    p.bead(x, y, 5.4, 0x3c240c, 0x8c5c20, 0xc89038);
    p.fill(
        &[
            (x - 2.4, y - 2.4),
            (x + 2.4, y - 2.4),
            (x + 1.8, y + 3.4),
            (x - 1.8, y + 3.4),
        ],
        |_, _| c(0xffe890),
    );
    p.stroke(
        &[(x - 3.0, y - 2.6), (x, y - 4.8), (x + 3.0, y - 2.6)],
        |_| 1.2,
        0xfff4c0,
        1.0,
    );
    // (on the side that is turned to us)
    let s = if l.turn >= 0.0 { -1.0 } else { 1.0 };
    p.gold(s * (l.shape[4].0 + 1.4), 13.6, 1.7);
    pencil(p, (s * (w + 15.0), -12.0), (s * (w + 0.6), 7.0), 0xd8a040);
}

/// The sky over the Basin, when it is nearly dark.
fn evening(x: f32, y: f32) -> u32 {
    let t = ease(0.0, 118.0, y + 5.0 * (x * 0.05).sin());
    let q = if t < 0.55 {
        mix(c(0x24305c), c(0x7c5484), t / 0.55)
    } else {
        mix(c(0x7c5484), c(0xf0a078), (t - 0.55) / 0.45)
    };
    (q[0] as u32) << 16 | (q[1] as u32) << 8 | q[2] as u32
}
fn behind_the_watch(p: &mut Paint) {
    for (x, y) in [
        (14.0, 16.0),
        (38.0, 34.0),
        (136.0, 22.0),
        (118.0, 8.0),
        (8.0, 52.0),
    ] {
        p.soft(x, y, 1.3, 1.3, 0.0, 0xfff0d8, 0.9);
    }
    // the city over the water
    for j in 0..17 {
        let r = |k: f32| noise(j as f32, k);
        let (x, w) = (j as f32 * 9.4 - 5.0, 8.0 + r(61.0) * 5.0);
        let top = 96.0 - r(62.0) * 24.0;
        let v = [(x, 124.0), (x, top), (x + w, top), (x + w, 124.0)];
        let col = [0x4c3860, 0x5c4068, 0x443458, 0x684868][(r(63.0) * 3.99) as usize];
        p.on(
            &v,
            |px, _| mix(c(col), c(0xa86c74), ((px - x) / w - 0.6).max(0.0)),
            |p| {
                for k in 0..10 {
                    let (u, q) = (
                        x + 1.8 + (k % 3) as f32 * 3.0,
                        top + 4.0 + (k / 3) as f32 * 6.0,
                    );
                    if noise(u, q) > 0.5 {
                        p.fill(
                            &[(u, q), (u + 1.6, q), (u + 1.6, q + 3.0), (u, q + 3.0)],
                            |_, _| c(0xffcc78),
                        );
                    }
                }
            },
        );
    }
    // a dome of green copper; and the water
    p.on(
        &curve(
            &[
                (6.0, 92.0),
                (7.0, 78.0),
                (14.0, 67.0),
                (22.0, 62.0),
                (30.0, 67.0),
                (37.0, 78.0),
                (38.0, 92.0),
            ],
            true,
        ),
        |x, _| mix(c(0x2c7078), c(0x8cd8b8), (x - 6.0) / 32.0),
        |p| {
            for k in -2..=2 {
                let u = k as f32;
                p.stroke(
                    &[(22.0, 61.0), (22.0 + u * 5.4, 72.0), (22.0 + u * 7.4, 92.0)],
                    |_| 0.8,
                    0x1c5060,
                    0.7,
                );
            }
        },
    );
    p.stroke(&[(22.0, 62.0), (22.0, 52.0)], |_| 1.2, 0xf0d080, 1.0);
    p.gold(22.0, 52.0, 1.8);
    p.fill(
        &[(0.0, 118.0), (150.0, 118.0), (150.0, 186.0), (0.0, 186.0)],
        |x, y| {
            let w = (y * 1.3 + (x * 0.13 + y * 0.2).sin() * 2.0).sin();
            mix(
                mix(c(0xc07c7c), c(0x2c3060), ease(116.0, 160.0, y)),
                c(0xf8c08c),
                ease(0.62, 0.95, w) * 0.5 * ease(178.0, 118.0, y),
            )
        },
    );
}
/// Rolls of ribbon, shelf over shelf; and a window, and what is in it.
fn behind_the_counter(p: &mut Paint) {
    const REELS: [(u32, u32); 7] = [
        (0x8c2438, 0xec5c6c),
        (0x24508c, 0x70a8e8),
        (0x9c701c, 0xf4d068),
        (0x2c6848, 0x80c88c),
        (0x6c3478, 0xc084d0),
        (0xa89c90, 0xfcf4e4),
        (0xa84c20, 0xf8a060),
    ];
    for row in 0..5 {
        let y = 12.0 + row as f32 * 33.0;
        for k in 0..8 {
            let x = 74.0 + k as f32 * 11.4;
            let (dk, lt) = REELS[(noise(k as f32, row as f32 + 71.0) * 6.99) as usize];
            p.fill(
                &[(x, y), (x + 9.8, y), (x + 9.8, y + 22.0), (x, y + 22.0)],
                |px, py| {
                    let u = (px - x) / 9.8;
                    let turn = 0.12 * ((py - y) * 2.4).sin();
                    mix(c(dk), c(lt), 0.9 - (u - 0.3).abs() * 1.3 + turn)
                },
            );
            for q in [y - 1.0, y + 21.0] {
                p.fill(
                    &[
                        (x - 0.7, q),
                        (x + 10.5, q),
                        (x + 10.5, q + 2.2),
                        (x - 0.7, q + 2.2),
                    ],
                    |_, _| c(0xc89c68),
                );
            }
        }
        p.fill(
            &[
                (70.0, y + 23.0),
                (150.0, y + 23.0),
                (150.0, y + 28.0),
                (70.0, y + 28.0),
            ],
            |_, py| mix(c(0x9c6c48), c(0x3c2420), (py - y - 23.0) / 5.0),
        );
    }
    // it is night outside, and somebody has put up a lamp, over the water
    p.on(
        &[(0.0, 8.0), (58.0, 8.0), (58.0, 134.0), (0.0, 134.0)],
        |x, y| {
            mix(
                c(0x141c40),
                c(0x34406c),
                ease(8.0, 134.0, y) + 0.05 * (x * 0.2).sin(),
            )
        },
        |p| {
            for (x, y, w) in [
                (-2.0f32, 34.0f32, 20.0f32),
                (17.0, 48.0, 17.0),
                (33.0, 28.0, 14.0),
                (46.0, 56.0, 14.0),
            ] {
                p.fill(
                    &[(x, y), (x + w, y), (x + w, 112.0), (x, 112.0)],
                    |px, _| mix(c(0x1c1c38), c(0x2c2848), (px - x) / w),
                );
                p.fill(
                    &[
                        (x - 1.0, y - 2.0),
                        (x + w + 1.0, y - 2.0),
                        (x + w + 1.0, y),
                        (x - 1.0, y),
                    ],
                    |_, _| c(0x443c58),
                );
            }
            for (x, y) in [(5.0f32, 74.0f32), (23.0, 84.0), (50.0, 72.0), (38.0, 92.0)] {
                p.fill(
                    &[(x, y), (x + 3.4, y), (x + 3.4, y + 5.0), (x, y + 5.0)],
                    |_, _| c(0x9c7048),
                );
            }
            p.fill(
                &[(0.0, 112.0), (58.0, 112.0), (58.0, 134.0), (0.0, 134.0)],
                |x, y| {
                    let w = (y * 1.5 + (x * 0.2).sin() * 2.0).sin();
                    let near = ease(9.0, 2.0, (x - 25.0 + (y * 0.9).sin() * 2.0).abs());
                    mix(
                        mix(c(0x141c40), c(0x3c4c7c), 0.5 + 0.4 * w),
                        c(0x58d888),
                        near * 0.7,
                    )
                },
            );
            p.glow(25.0, 60.0, 26.0, 0x40c878, 0.9);
            p.fill(
                &[(22.4, 56.0), (27.6, 56.0), (27.6, 64.0), (22.4, 64.0)],
                |_, _| c(0xb0ffc0),
            );
            p.soft(25.0, 60.4, 3.0, 4.0, 0.0, 0xf4fff0, 1.0);
        },
    );
    for (a, b, w) in [
        ((29.0, 8.0), (29.0, 134.0), 2.4),
        ((0.0, 70.0), (58.0, 70.0), 2.4),
        ((58.0, 6.0), (58.0, 138.0), 5.0),
        ((0.0, 8.0), (60.0, 8.0), 4.0),
        ((0.0, 135.0), (64.0, 135.0), 6.0),
    ] {
        p.stroke(&[a, b], |_| w, 0x7c5440, 1.0);
        p.stroke(
            &[(a.0 - 0.8, a.1 - 0.8), (b.0 - 0.8, b.1 - 0.8)],
            |_| 0.8,
            0xc09070,
            0.8,
        );
    }
}
/// The Mutual: panelling, a ship under glass, and the chest.
fn behind_the_desk(p: &mut Paint) {
    for k in 0..4 {
        let x = k as f32 * 40.0 - 6.0;
        p.fill(
            &[(x, 0.0), (x + 38.0, 0.0), (x + 38.0, 186.0), (x, 186.0)],
            |px, py| {
                mix(
                    c(0x50302c),
                    c(0x7c4c38),
                    0.6 - (px - x) * 0.012 + 0.07 * (px * 1.9 + (py * 0.06).sin() * 3.0).sin(),
                )
            },
        );
        p.stroke(
            &[(x + 38.8, 0.0), (x + 38.8, 186.0)],
            |_| 1.8,
            0x281818,
            1.0,
        );
        p.stroke(&[(x + 1.0, 0.0), (x + 1.0, 186.0)], |_| 0.8, 0xa87050, 0.7);
    }
    // a ship, of the sort that does not come back
    let f = [(4.0, 18.0), (48.0, 18.0), (48.0, 62.0), (4.0, 62.0)];
    p.on(
        &f,
        |x, y| {
            if y > 47.0 {
                mix(
                    c(0x34707c),
                    c(0x7cb0ac),
                    0.5 + 0.5 * (y * 2.0 + (x * 0.5).sin()).sin(),
                )
            } else {
                mix(c(0x8cb0b8), c(0xf0dcb4), ease(18.0, 47.0, y))
            }
        },
        |p| {
            p.fill(
                &[(12.0, 44.0), (41.0, 43.0), (36.0, 51.0), (17.0, 51.0)],
                |_, _| c(0x5c3828),
            );
            for (x, h) in [(19.0f32, 17.0f32), (28.0, 21.0), (36.0, 15.0)] {
                p.stroke(&[(x, 44.0), (x, 43.0 - h)], |_| 0.9, 0x4c3024, 1.0);
                p.fill(
                    &curve(
                        &[
                            (x - 4.0, 42.0),
                            (x - 3.2, 44.0 - h),
                            (x + 3.4, 44.0 - h),
                            (x + 5.6, 42.0 - h * 0.4),
                            (x + 4.4, 42.0),
                        ],
                        true,
                    ),
                    |px, _| mix(c(0xfcf4e0), c(0xb8a894), (px - x + 4.0) / 10.0),
                );
            }
        },
    );
    for k in 0..4 {
        let (a, b) = (f[k], f[(k + 1) % 4]);
        p.stroke(&[a, b], |_| 3.6, 0x8c5c1c, 1.0);
        p.stroke(&[a, b], |_| 1.2, 0xf4d078, 0.9);
    }
    // the lamp on the wall, turned low
    p.stroke(
        &[(138.0, 62.0), (134.0, 70.0), (128.0, 68.0)],
        |_| 1.8,
        0xc89438,
        1.0,
    );
    p.glow(136.0, 50.0, 52.0, 0xe89848, 0.55);
    p.on(
        &curve(
            &[
                (132.0, 62.0),
                (130.0, 50.0),
                (134.0, 40.0),
                (140.0, 40.0),
                (144.0, 50.0),
                (142.0, 62.0),
            ],
            true,
        ),
        |x, y| mix(c(0xfff4c8), c(0xe89c4c), (x - 136.0).hypot(y - 54.0) / 15.0),
        |_| {},
    );
}

fn pencil(p: &mut Paint, a: V, b: V, col: u32) {
    p.stroke(&[a, b], |_| 3.4, 0x281410, 0.8);
    p.stroke(&[a, b], |_| 2.6, col, 1.0);
    p.stroke(
        &[(a.0 + 0.5, a.1 - 0.6), (b.0 + 0.5, b.1 - 0.6)],
        |_| 0.7,
        0xffe8b0,
        0.8,
    );
    let d = ((a.0 - b.0) * 0.12, (a.1 - b.1) * 0.12);
    p.stroke(
        &[a, (a.0 + d.0, a.1 + d.1)],
        |t| 2.6 - 2.0 * t,
        0xf0d0a0,
        1.0,
    );
}

/// What they have on. (The neck is painted; this goes over it.)
fn clothes(p: &mut Paint, trade: Trade, skin: &Skin) {
    let body = |up: f32| {
        curve(
            &[
                (56.0, 146.0 - up),
                (40.0, 151.0 - up * 0.5),
                (20.0, 158.0),
                (7.0, 172.0),
                (2.0, 196.0),
                (152.0, 196.0),
                (148.0, 176.0),
                (134.0, 157.0),
                (112.0, 149.0 - up * 0.5),
                (96.0, 144.0 - up),
                (88.0, 158.0),
                (76.0, 172.0),
                (64.0, 160.0),
            ],
            true,
        )
    };
    match trade {
        Trade::Watch => {
            // a shirt that was clean yesterday
            p.fill(
                &[(52.0, 142.0), (100.0, 140.0), (98.0, 196.0), (54.0, 196.0)],
                |x, y| {
                    mix(
                        c(0xf0e8dc),
                        c(0xa8a0a8),
                        0.2 + (x - 60.0) * 0.012 + 0.1 * (y * 0.6).sin(),
                    )
                },
            );
            p.stroke(
                &[
                    (57.0, 143.0),
                    (66.0, 154.0),
                    (76.0, 158.0),
                    (88.0, 153.0),
                    (96.0, 142.0),
                ],
                |_| 5.0,
                0xe8e0d8,
                1.0,
            );
            p.stroke(
                &[
                    (58.0, 146.0),
                    (66.0, 156.6),
                    (76.0, 160.6),
                    (88.0, 155.6),
                    (96.0, 145.0),
                ],
                |_| 1.0,
                0x887c88,
                0.8,
            );
            // a neckcloth, put on in the dark
            p.fill(
                &curve(
                    &[
                        (68.0, 156.0),
                        (84.0, 155.0),
                        (81.0, 166.0),
                        (86.0, 190.0),
                        (74.0, 194.0),
                        (66.0, 188.0),
                        (72.0, 166.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0xa82c34),
                        c(0x601824),
                        0.3 + (x - 70.0) * 0.03 + 0.2 * (y * 0.4 + x * 0.3).sin(),
                    )
                },
            );
            let coat = body(2.0);
            p.on(
                &coat,
                |x, y| {
                    let fold = 0.12 * ((x * 0.32 + y * 0.1).sin() + (x * 0.13 - y * 0.06).sin());
                    mix(
                        c(0x4c74ac),
                        c(0x141f40),
                        0.2 + (x - 14.0) * 0.0055 + (y - 150.0) * 0.004 + fold,
                    )
                },
                |p| {
                    p.soft(24.0, 162.0, 18.0, 7.0, -0.5, 0x90b4e0, 0.5);
                    // braid on the shoulder
                    for j in 0..8 {
                        let x = 6.0 + j as f32 * 3.4;
                        p.stroke(
                            &[
                                (x + 2.0, 163.0 - j as f32 * 0.9),
                                (x - 1.0, 175.0 - j as f32 * 0.7),
                            ],
                            |_| 2.0,
                            if j % 2 == 0 { 0xe0b050 } else { 0xa87828 },
                            1.0,
                        );
                    }
                    p.chain(
                        &[(5.0, 164.0), (18.0, 158.0), (34.0, 154.0)],
                        2.6,
                        |p, q, _| p.gold(q.0, q.1, 1.6),
                    );
                },
            );
            // its collar, turned up against the weather; and buttons
            for v in [
                [
                    (57.0, 140.0),
                    (46.0, 143.0),
                    (44.0, 152.0),
                    (58.0, 176.0),
                    (68.0, 172.0),
                    (62.0, 156.0),
                ],
                [
                    (96.0, 138.0),
                    (107.0, 141.0),
                    (110.0, 151.0),
                    (96.0, 176.0),
                    (84.0, 173.0),
                    (91.0, 156.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0x34588c),
                            c(0x101a38),
                            0.2 + (x - 50.0) * 0.008 + (y - 140.0) * 0.012,
                        )
                    },
                    |_| {},
                );
                let mut w = v.to_vec();
                w.truncate(5);
                p.stroke(&w[..4], |_| 1.3, 0xe0b050, 0.95);
            }
            for j in 0..3 {
                p.gold(54.0 - j as f32 * 0.8, 180.0 + j as f32 * 9.0 - 4.0, 2.2);
                p.gold(99.0 + j as f32 * 0.8, 180.0 + j as f32 * 9.0 - 4.0, 2.2);
            }
        }
        Trade::Ribbon => {
            // dark blue; a wide collar of lace
            p.on(
                &body(-3.0),
                |x, y| {
                    let fold = 0.16 * (x * 0.3 + (y * 0.09).sin() * 2.0).sin();
                    mix(
                        c(0x5468a0),
                        c(0x1c2448),
                        0.3 + (x - 20.0) * 0.004 + (y - 156.0) * 0.004 + fold,
                    )
                },
                |_| {},
            );
            let lace = curve(
                &[
                    (55.0, 148.0),
                    (36.0, 153.0),
                    (26.0, 164.0),
                    (42.0, 175.0),
                    (62.0, 178.0),
                    (76.0, 188.0),
                    (92.0, 177.0),
                    (112.0, 173.0),
                    (124.0, 161.0),
                    (112.0, 151.0),
                    (97.0, 147.0),
                    (88.0, 159.0),
                    (76.0, 170.0),
                    (64.0, 161.0),
                ],
                true,
            );
            p.on(
                &lace,
                |x, y| {
                    mix(
                        c(0xfcf6ea),
                        c(0xb8acb0),
                        (x - 40.0) * 0.007 + 0.12 * (x * 0.5 + y * 0.3).sin(),
                    )
                },
                |p| {
                    for j in 0..60 {
                        let (x, y) = (
                            24.0 + (j % 15) as f32 * 7.0 + (j / 15 % 2) as f32 * 3.5,
                            152.0 + (j / 15) as f32 * 9.0,
                        );
                        p.soft(x, y, 1.5, 1.5, 0.0, 0x8c8498, 0.75);
                    }
                },
            );
            p.chain(
                &[
                    (26.0, 164.0),
                    (42.0, 175.0),
                    (62.0, 178.0),
                    (76.0, 188.0),
                    (92.0, 177.0),
                    (112.0, 173.0),
                    (124.0, 161.0),
                ],
                4.2,
                |p, q, _| p.bead(q.0, q.1, 2.5, 0xa89ca0, 0xf4eee4, 0xffffff),
            );
            // a brass ring, on a green ribbon, inside it: or it was
            p.stroke(
                &[(57.0, 143.0), (64.0, 150.0), (74.6, 156.6)],
                |_| 1.7,
                0x3c9c64,
                1.0,
            );
            p.stroke(
                &[(95.0, 142.0), (87.0, 150.0), (77.4, 156.6)],
                |_| 1.7,
                0x2c7c50,
                1.0,
            );
            p.soft(77.0, 162.0, 7.0, 6.0, 0.0, skin.deep, 0.5);
            p.gold(76.0, 160.0, 4.8);
            for _ in 0..4 {
                p.soft(76.0, 160.2, 3.3, 3.3, 0.0, skin.mid, 1.0);
            }
            // and a yard of something, over her shoulder, that she has forgotten
            for (v, d, l) in [
                (
                    [
                        (112.0, 150.0),
                        (122.0, 160.0),
                        (124.0, 176.0),
                        (118.0, 198.0),
                    ],
                    0x8c2438,
                    0xe85c70,
                ),
                (
                    [
                        (120.0, 153.0),
                        (131.0, 164.0),
                        (133.0, 180.0),
                        (130.0, 198.0),
                    ],
                    0x9c701c,
                    0xf4d068,
                ),
            ] {
                p.stroke(&v, |_| 7.0, d, 1.0);
                p.stroke(&v.map(|q| (q.0 - 1.4, q.1)), |_| 2.8, l, 1.0);
            }
        }
        _ => {
            // linen, and a cravat with a pin in it
            p.fill(
                &[(52.0, 134.0), (102.0, 132.0), (104.0, 196.0), (52.0, 196.0)],
                |x, _| mix(c(0xfaf4ea), c(0xa8a0a8), (x - 54.0) * 0.014),
            );
            p.stroke(
                &[
                    (56.0, 134.0),
                    (56.0, 143.0),
                    (65.0, 151.0),
                    (78.0, 153.0),
                    (92.0, 148.0),
                    (99.0, 139.0),
                    (100.0, 128.0),
                ],
                |_| 9.0,
                0xf0e8e0,
                1.0,
            );
            p.stroke(
                &[(58.0, 141.0), (67.0, 149.0), (79.0, 151.0), (92.0, 145.0)],
                |_| 0.9,
                0x988c98,
                0.8,
            );
            for (v, k) in [
                (
                    [
                        (74.0, 156.0),
                        (60.0, 160.0),
                        (56.0, 174.0),
                        (66.0, 182.0),
                        (76.0, 166.0),
                    ],
                    0.0,
                ),
                (
                    [
                        (78.0, 156.0),
                        (94.0, 159.0),
                        (99.0, 172.0),
                        (88.0, 181.0),
                        (78.0, 166.0),
                    ],
                    0.25,
                ),
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0xfffaf0),
                            c(0xa89ca8),
                            k + 0.3 + 0.3 * ((x - 76.0) * 0.34 + y * 0.12).sin(),
                        )
                    },
                    |_| {},
                );
            }
            p.on(
                &body(4.0),
                |x, y| {
                    let fold = 0.1 * (x * 0.24 + y * 0.08).sin();
                    mix(
                        c(0x7c4c90),
                        c(0x2c1840),
                        0.22 + (x - 14.0) * 0.005 + (y - 150.0) * 0.004 + fold,
                    )
                },
                |p| p.soft(24.0, 160.0, 20.0, 7.0, -0.45, 0xc498d8, 0.5),
            );
            for v in [
                [
                    (56.0, 136.0),
                    (42.0, 143.0),
                    (36.0, 156.0),
                    (47.0, 176.0),
                    (60.0, 192.0),
                    (58.0, 164.0),
                ],
                [
                    (98.0, 134.0),
                    (112.0, 141.0),
                    (118.0, 155.0),
                    (108.0, 176.0),
                    (94.0, 192.0),
                    (97.0, 162.0),
                ],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0x54306c),
                            c(0x180c28),
                            0.2 + (x - 40.0) * 0.007 + (y - 136.0) * 0.008,
                        )
                    },
                    |_| {},
                );
                p.stroke(&v[..5], |_| 1.0, 0xb888cc, 0.8);
            }
            p.bead(77.0, 164.0, 3.4, 0x3c1860, 0x9458d0, 0xf0d8ff);
            // and in his buttonhole: he would be sorry if thou didst not have one
            for (x, y) in [
                (38.0f32, 160.0f32),
                (44.0, 156.0),
                (45.0, 164.0),
                (39.0, 168.0),
            ] {
                p.soft(x - 4.0, y + 4.0, 5.0, 3.0, 0.7, 0x4c8c44, 0.9);
                for k in 0..5 {
                    let a = k as f32 / 5.0 * TAU + x;
                    p.bead(
                        x + a.cos() * 2.4,
                        y + a.sin() * 2.2,
                        2.3,
                        0x4c2890,
                        0x9060d8,
                        0xd8b8ff,
                    );
                }
                p.bead(x, y, 1.1, 0xa87818, 0xf8d850, 0xfff8c0);
            }
        }
    }
}

/// Behind those of *The Heron's Mask*.
fn behind_the_five(p: &mut Paint, trade: Trade) {
    let slab = |p: &mut Paint, x: f32, y: f32, w: f32, h: f32, a: u32, b: u32| {
        p.fill(
            &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)],
            |px, _| mix(c(a), c(b), (px - x) / w),
        );
    };
    match trade {
        Trade::Widow => {
            // paper with a pattern on it; a tall window, shuttered by day; and
            // what he made for her, under a glass, the year that they were married
            for j in 0..60 {
                let (x, y) = (
                    (j % 8) as f32 * 21.0 + (j / 8 % 2) as f32 * 10.0,
                    (j / 8) as f32 * 25.0 + 6.0,
                );
                for k in 0..4 {
                    let a = k as f32 / 4.0 * TAU + 0.78;
                    p.soft(
                        x + a.cos() * 3.4,
                        y + a.sin() * 3.8,
                        3.2,
                        3.2,
                        0.0,
                        0x7c607c,
                        0.6,
                    );
                }
                p.soft(x, y, 1.6, 1.6, 0.0, 0xc0a068, 0.8);
            }
            slab(p, 104.0, 0.0, 46.0, 150.0, 0x5c4438, 0x3c2c2c);
            slab(p, 109.0, 0.0, 41.0, 144.0, 0x2c2430, 0x201c28);
            for k in 0..18 {
                let y = 3.0 + k as f32 * 8.0;
                p.stroke(&[(110.0, y), (150.0, y)], |_| 1.7, 0xf4cc84, 0.85);
                p.stroke(
                    &[(110.0, y + 3.4), (150.0, y + 3.4)],
                    |_| 3.6,
                    0x4c3c3c,
                    1.0,
                );
            }
            p.stroke(&[(129.0, 0.0), (129.0, 146.0)], |_| 3.4, 0x5c4438, 1.0);
            // a glass bird, with the light in it
            slab(p, 0.0, 118.0, 40.0, 5.0, 0x8c6040, 0x5c3c30);
            p.soft(20.0, 98.0, 20.0, 24.0, 0.0, 0xb8d8dc, 0.32);
            p.fill(
                &curve(
                    &[
                        (8.0, 100.0),
                        (15.0, 93.0),
                        (24.0, 95.0),
                        (29.0, 86.0),
                        (34.0, 88.0),
                        (30.0, 100.0),
                        (22.0, 108.0),
                        (13.0, 107.0),
                    ],
                    true,
                ),
                |x, y| mix(c(0x2c9088), c(0xa8fce0), 0.4 + 0.5 * ((x - y) * 0.3).sin()),
            );
            p.stroke(&[(20.0, 107.0), (20.0, 118.0)], |_| 1.4, 0x8ce0d0, 0.9);
            p.soft(17.0, 97.0, 3.0, 2.0, -0.4, 0xffffff, 0.95);
        }
        Trade::Glass => {
            // the mouth of the furnace, and shelves of what came out of it
            p.glow(18.0, 126.0, 90.0, 0xd05c28, 0.5);
            let arch = |w: f32| -> Vec<V> {
                let mut v: Vec<V> = (0..=14)
                    .map(|k| {
                        let a = PI + k as f32 / 14.0 * PI;
                        (18.0 + a.cos() * w, 104.0 + a.sin() * w)
                    })
                    .collect();
                v.extend([(18.0 + w, 142.0), (18.0 - w, 142.0)]);
                v
            };
            p.fill(&arch(28.0), |x, y| {
                mix(
                    c(0x9c5438),
                    c(0x4c2420),
                    0.5 + 0.4 * ((x * 0.7).sin() * (y * 0.8).sin()),
                )
            });
            // (it has gone out: he has not the heart)
            p.fill(&arch(20.0), |x, y| {
                mix(
                    c(0x8c2c1c),
                    c(0x180c10),
                    (x - 18.0).hypot((y - 144.0) * 0.8) / 32.0,
                )
            });
            for k in 0..22 {
                let (x, y) = (
                    1.0 + noise(k as f32, 131.0) * 34.0,
                    133.0 + noise(k as f32, 132.0) * 8.0,
                );
                p.soft(
                    x,
                    y,
                    2.6,
                    1.8,
                    0.0,
                    [0x3c1c1c, 0xc84c1c, 0xffa848, 0x54241c][k % 4],
                    0.95,
                );
            }
            for (y, n) in [(30.0f32, 6), (66.0, 6), (102.0, 5)] {
                for k in 0..n {
                    let x = 146.0 - k as f32 * 13.0;
                    let r = noise(k as f32, y);
                    let col = [
                        (0x1c6c88, 0x88e8f8),
                        (0x8c2c5c, 0xffa0cc),
                        (0x9c6c18, 0xffe08c),
                        (0x2c7848, 0xa4f4b4),
                        (0x5c3c94, 0xccb0ff),
                    ][(r * 4.99) as usize];
                    let h = 13.0 + r * 9.0;
                    p.fill(
                        &curve(
                            &[
                                (x - 4.0, y),
                                (x - 5.0, y - h * 0.4),
                                (x - 1.6, y - h * 0.7),
                                (x - 2.4, y - h),
                                (x + 2.4, y - h),
                                (x + 1.6, y - h * 0.7),
                                (x + 5.0, y - h * 0.4),
                                (x + 4.0, y),
                            ],
                            true,
                        ),
                        |px, py| {
                            mix(
                                c(col.1),
                                c(col.0),
                                0.25 + (px - x + 4.0) * 0.08 + 0.1 * (py * 0.7).sin(),
                            )
                        },
                    );
                    p.stroke(
                        &[(x - 2.6, y - h * 0.5), (x - 2.8, y - 3.0)],
                        |_| 1.0,
                        0xffffff,
                        0.8,
                    );
                }
                slab(p, 84.0, y, 66.0, 3.6, 0x8c5c40, 0x54342c);
            }
        }
        Trade::Physic => {
            // books, jars, and a lamp that he reads by
            for row in 0..5 {
                let y = 6.0 + row as f32 * 34.0;
                let mut x = 0.0;
                let mut k = 0.0;
                while x < 150.0 {
                    let r = noise(k, row as f32 + 111.0);
                    let (w, h) = (4.6 + r * 4.0, 20.0 + 8.0 * noise(k, row as f32 + 112.0));
                    k += 1.0;
                    if row % 2 == 1 && (96.0..146.0).contains(&x) {
                        // (a jar, with something in it that was once well)
                        let (a, b) = [
                            (0x3c5c40, 0xa8cc94),
                            (0x6c5030, 0xe8c888),
                            (0x3c5868, 0xa4d0dc),
                        ][(r * 2.99) as usize];
                        slab(p, x, y + 9.0, 10.0, 19.0, b, a);
                        slab(p, x + 1.0, y + 5.0, 8.0, 4.0, 0xc8a878, 0x745038);
                        p.fill(
                            &[
                                (x + 1.6, y + 15.0),
                                (x + 8.4, y + 15.0),
                                (x + 8.4, y + 22.0),
                                (x + 1.6, y + 22.0),
                            ],
                            |_, _| c(0xf4ecd8),
                        );
                        x += 12.6;
                        continue;
                    }
                    let col = [0x7c3430, 0x34543c, 0x34486c, 0x74542c, 0x54345c, 0x8c6c48]
                        [(noise(k, row as f32 + 113.0) * 5.99) as usize];
                    slab(
                        p,
                        x,
                        y + 28.0 - h,
                        w,
                        h,
                        mixed(col, 0xffffff, 0.18),
                        mixed(col, 0x100808, 0.5),
                    );
                    for q in [0.2f32, 0.75] {
                        p.stroke(
                            &[(x + 0.8, y + 28.0 - h * q), (x + w - 0.8, y + 28.0 - h * q)],
                            |_| 0.9,
                            0xe0b860,
                            0.8,
                        );
                    }
                    x += w + 0.5;
                }
                slab(p, 0.0, y + 28.0, 150.0, 4.0, 0x9c6c48, 0x4c3028);
            }
            p.glow(20.0, 70.0, 74.0, 0xe8a050, 0.6);
        }
        Trade::Lute => {
            // the feast: lanterns, and lanterns, and somebody's fireworks
            for (x, y, r, col) in [
                (24.0f32, 30.0f32, 25.0f32, 0xff9cb8),
                (122.0, 24.0, 29.0, 0xffe08c),
                (138.0, 70.0, 17.0, 0x90e8f0),
            ] {
                for k in 0..18 {
                    let a = k as f32 / 18.0 * TAU;
                    for j in 2..6 {
                        let d = r * j as f32 / 5.0;
                        p.soft(
                            x + a.cos() * d,
                            y + a.sin() * d + d * d * 0.004,
                            1.3,
                            1.3,
                            0.0,
                            col,
                            0.3 + 0.13 * j as f32,
                        );
                    }
                }
                p.glow(x, y, r * 1.3, col, 0.25);
            }
            for (row, y) in [96.0f32, 124.0].into_iter().enumerate() {
                let sag = |x: f32| y + 10.0 * (1.0 - ((x - 75.0) / 78.0).powi(2));
                p.stroke(
                    &[
                        (0.0, sag(0.0)),
                        (40.0, sag(40.0)),
                        (75.0, sag(75.0)),
                        (110.0, sag(110.0)),
                        (150.0, sag(150.0)),
                    ],
                    |_| 0.9,
                    0x2c2034,
                    1.0,
                );
                for k in 0..9 {
                    let x = 6.0 + k as f32 * 17.4 + row as f32 * 7.0;
                    let col = [
                        (0xb82c2c, 0xffb060),
                        (0xb87818, 0xfff0a0),
                        (0x2c7c84, 0xb0fff0),
                    ][(k + row) % 3];
                    p.glow(x, sag(x) + 7.0, 13.0, col.1, 0.3);
                    p.bead(x, sag(x) + 7.0, 5.4, col.0, col.1, 0xffffe8);
                    p.stroke(
                        &[(x - 2.6, sag(x) + 2.0), (x + 2.6, sag(x) + 2.0)],
                        |_| 1.4,
                        0x3c2430,
                        1.0,
                    );
                }
            }
        }
        _ => {
            // the harbour, early: masts, and the light coming
            p.soft(118.0, 74.0, 17.0, 17.0, 0.0, 0xfffbe0, 1.0);
            p.glow(118.0, 74.0, 50.0, 0xffe0a0, 0.4);
            for (x, h, col) in [
                (10.0f32, 74.0f32, 0x6c7c84),
                (27.0, 58.0, 0x84949a),
                (139.0, 82.0, 0x748890),
                (100.0, 46.0, 0x9caaaa),
            ] {
                p.stroke(&[(x, 106.0), (x, 106.0 - h)], |t| 2.2 - t, col, 1.0);
                p.stroke(
                    &[(x - 9.0, 106.0 - h * 0.72), (x + 9.0, 106.0 - h * 0.76)],
                    |_| 1.4,
                    col,
                    1.0,
                );
                p.stroke(&[(x, 106.0 - h), (x + 14.0, 106.0)], |_| 0.6, col, 0.9);
                p.stroke(&[(x, 106.0 - h), (x - 14.0, 106.0)], |_| 0.6, col, 0.9);
                p.fill(
                    &[
                        (x - 15.0, 100.0),
                        (x + 15.0, 100.0),
                        (x + 11.0, 109.0),
                        (x - 12.0, 109.0),
                    ],
                    |_, _| c(col),
                );
            }
            p.fill(
                &[(0.0, 105.0), (150.0, 105.0), (150.0, 186.0), (0.0, 186.0)],
                |x, y| {
                    let w = (y * 1.25 + (x * 0.12 + y * 0.2).sin() * 2.0).sin();
                    let sun = ease(26.0, 3.0, (x - 118.0).abs());
                    mix(
                        mix(c(0x7cb0b0), c(0x285c6c), ease(105.0, 160.0, y)),
                        c(0xfff0c0),
                        ease(0.3, 0.95, w) * (0.16 + 0.6 * sun),
                    )
                },
            );
            for (x, y) in [(44.0f32, 26.0f32), (57.0, 18.0), (92.0, 30.0)] {
                p.stroke(
                    &[
                        (x - 6.0, y - 2.0),
                        (x - 2.6, y - 3.0),
                        (x, y),
                        (x + 2.6, y - 3.0),
                        (x + 6.0, y - 2.0),
                    ],
                    |t| 0.6 + 1.3 * (t * PI).sin(),
                    0xf8f8f0,
                    1.0,
                );
            }
        }
    }
}

/// What they have on.
fn clothes_of_the_five(p: &mut Paint, trade: Trade) {
    let coat = |open: f32| {
        curve(
            &[
                (56.0, 144.0),
                (40.0, 150.0),
                (20.0, 158.0),
                (7.0, 172.0),
                (2.0, 196.0),
                (152.0, 196.0),
                (148.0, 176.0),
                (134.0, 157.0),
                (112.0, 148.0),
                (96.0, 142.0),
                (88.0, 154.0),
                (76.0, 158.0 + open),
                (64.0, 156.0),
            ],
            true,
        )
    };
    let cloth = |dk: u32, lt: u32| {
        move |x: f32, y: f32| {
            let fold = 0.12 * ((x * 0.3 + y * 0.1).sin() + (x * 0.14 - y * 0.07).sin());
            mix(
                c(lt),
                c(dk),
                0.2 + (x - 14.0) * 0.0055 + (y - 150.0) * 0.004 + fold,
            )
        }
    };
    // a lapel on either side, down to the middle
    let lapels = |p: &mut Paint, dk: u32, lt: u32, edge: u32| {
        for v in [
            [
                (57.0, 139.0),
                (45.0, 143.0),
                (41.0, 154.0),
                (52.0, 174.0),
                (70.0, 192.0),
                (62.0, 160.0),
            ],
            [
                (96.0, 137.0),
                (108.0, 141.0),
                (112.0, 153.0),
                (100.0, 174.0),
                (82.0, 192.0),
                (91.0, 158.0),
            ],
        ] {
            p.on(
                &curve(&v, true),
                |x, y| mix(c(lt), c(dk), 0.2 + (x - 40.0) * 0.008 + (y - 140.0) * 0.01),
                |_| {},
            );
            p.stroke(&v[..5], |_| 1.1, edge, 0.85);
        }
    };
    let linen = |p: &mut Paint| {
        p.fill(
            &curve(
                &[
                    (50.0, 152.0),
                    (57.0, 141.0),
                    (65.0, 150.0),
                    (76.0, 155.0),
                    (88.0, 149.0),
                    (97.0, 139.0),
                    (104.0, 151.0),
                    (104.0, 198.0),
                    (50.0, 198.0),
                ],
                true,
            ),
            |x, y| {
                mix(
                    c(0xf8f0e4),
                    c(0xa8a0a8),
                    (x - 52.0) * 0.013 + 0.08 * (y * 0.6).sin(),
                )
            },
        );
    };
    match trade {
        Trade::Widow => {
            p.on(&coat(-6.0), cloth(0x08080c, 0x3c3840), |p| {
                for j in 0..70 {
                    let (x, y) = (
                        (j % 14) as f32 * 11.0 + (j / 14 % 2) as f32 * 5.5,
                        148.0 + (j / 14) as f32 * 8.0,
                    );
                    p.soft(x, y, 2.4, 1.6, 0.4, 0x605868, 0.6);
                }
            });
            // a high collar, of jet; and one thing of his
            p.fill(
                &curve(
                    &[
                        (59.0, 134.0),
                        (75.0, 142.0),
                        (92.0, 132.0),
                        (95.0, 144.0),
                        (76.0, 155.0),
                        (57.0, 147.0),
                    ],
                    true,
                ),
                |x, _| mix(c(0x34303c), c(0x08080c), (x - 56.0) / 40.0),
            );
            for (y, r) in [(136.0f32, 1.5f32), (145.6, 1.8)] {
                p.chain(
                    &[
                        (57.0, y),
                        (66.0, y + 6.0),
                        (76.0, y + 8.0),
                        (86.0, y + 5.0),
                        (95.0, y - 1.0),
                    ],
                    3.0,
                    |p, q, _| p.bead(q.0, q.1, r, 0x08080c, 0x2c2c38, 0xc8c8e0),
                );
            }
            p.glow(76.0, 161.0, 9.0, 0x40c0a8, 0.4);
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU - 1.57;
                p.bead(
                    76.0 + a.cos() * 3.7,
                    161.0 + a.sin() * 3.7,
                    2.9,
                    0x147068,
                    0x54d0b8,
                    0xe0fff4,
                );
            }
            p.bead(76.0, 161.0, 1.9, 0xa0a8c0, 0xf4f8ff, 0xffffff);
        }
        Trade::Glass => {
            linen(p);
            p.fill(
                &curve(
                    &[(64.0, 142.0), (75.0, 172.0), (88.0, 141.0), (76.0, 150.0)],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0xc88c5c),
                        c(0x8c5430),
                        (x - 64.0) * 0.03 + (y - 142.0) * 0.004,
                    )
                },
            );
            p.on(&coat(26.0), cloth(0x7c7470, 0xf0e8d8), |_| {});
            // a collar that has given up; and the apron, scorched
            for v in [
                [(58.0, 142.0), (46.0, 148.0), (50.0, 160.0), (66.0, 164.0)],
                [(95.0, 140.0), (107.0, 147.0), (102.0, 160.0), (85.0, 164.0)],
            ] {
                p.on(
                    &curve(&v, true),
                    |x, _| mix(c(0xfff8ea), c(0xa89c98), (x - 46.0) / 70.0),
                    |_| {},
                );
            }
            p.on(
                &curve(
                    &[
                        (36.0, 172.0),
                        (56.0, 169.0),
                        (96.0, 169.0),
                        (118.0, 172.0),
                        (122.0, 198.0),
                        (32.0, 198.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0x9c6438),
                        c(0x4c2c1c),
                        0.2 + (x - 36.0) * 0.007 + 0.1 * (x * 0.4 + y * 0.3).sin(),
                    )
                },
                |p| {
                    p.soft(62.0, 180.0, 8.0, 4.0, 0.3, 0x201410, 0.75);
                    p.soft(98.0, 176.0, 5.0, 3.0, 0.0, 0x201410, 0.6);
                },
            );
            for (a, b) in [
                ((38.0, 174.0), (30.0, 153.0)),
                ((116.0, 174.0), (124.0, 152.0)),
            ] {
                p.stroke(&[a, b], |_| 6.0, 0x6c4024, 1.0);
                p.stroke(
                    &[(a.0 - 1.6, a.1), (b.0 - 1.6, b.1)],
                    |_| 1.0,
                    0xc08850,
                    0.8,
                );
            }
        }
        Trade::Physic => {
            linen(p);
            p.stroke(
                &[
                    (57.0, 138.0),
                    (65.0, 149.0),
                    (76.0, 153.0),
                    (88.0, 148.0),
                    (97.0, 136.0),
                ],
                |_| 8.0,
                0xf4ece0,
                1.0,
            );
            for (v, k) in [
                (
                    [
                        (75.0, 154.0),
                        (62.0, 158.0),
                        (60.0, 170.0),
                        (68.0, 176.0),
                        (76.0, 163.0),
                    ],
                    0.0,
                ),
                (
                    [
                        (77.0, 154.0),
                        (91.0, 157.0),
                        (94.0, 169.0),
                        (85.0, 175.0),
                        (77.0, 163.0),
                    ],
                    0.25,
                ),
            ] {
                p.on(
                    &curve(&v, true),
                    |x, y| {
                        mix(
                            c(0xfff8ec),
                            c(0xa49c9c),
                            k + 0.3 + 0.3 * ((x - 76.0) * 0.34 + y * 0.12).sin(),
                        )
                    },
                    |_| {},
                );
            }
            p.on(&coat(30.0), cloth(0x1c2c28, 0x5c7c68), |p| {
                p.soft(24.0, 160.0, 18.0, 7.0, -0.45, 0xa8c4a8, 0.45)
            });
            lapels(p, 0x14201e, 0x44604f, 0x90b09c);
            // his watch, by its chain
            p.chain(
                &[(56.0, 168.0), (50.0, 176.0), (38.0, 176.0)],
                2.2,
                |p, q, _| p.gold(q.0, q.1, 1.2),
            );
        }
        Trade::Lute => {
            linen(p);
            p.fill(
                &curve(
                    &[(62.0, 142.0), (75.0, 178.0), (90.0, 140.0), (76.0, 151.0)],
                    true,
                ),
                |x, _| mix(c(0x9c6040), c(0x5c3020), (x - 62.0) * 0.035),
            );
            p.on(&coat(34.0), cloth(0x5c1420, 0xe04848), |p| {
                for k in 0..9 {
                    let x = 6.0 + k as f32 * 17.0;
                    p.stroke(
                        &[(x + 6.0, 146.0), (x, 170.0), (x - 3.0, 198.0)],
                        |_| 3.4,
                        0xf0b040,
                        0.9,
                    );
                    p.stroke(
                        &[(x + 5.0, 146.0), (x - 1.0, 170.0), (x - 4.0, 198.0)],
                        |_| 0.9,
                        0xfff0a8,
                        0.8,
                    );
                }
            });
            // ruffles; and the neck of the lute, come up to listen
            p.chain(
                &[(57.0, 141.0), (62.0, 158.0), (74.0, 184.0)],
                4.6,
                |p, q, _| p.bead(q.0, q.1, 4.4, 0xa89ca0, 0xf4ece0, 0xffffff),
            );
            p.chain(
                &[(96.0, 139.0), (90.0, 156.0), (78.0, 184.0)],
                4.6,
                |p, q, _| p.bead(q.0, q.1, 4.4, 0x9c9098, 0xe8dcd4, 0xffffff),
            );
            p.stroke(&[(20.0, 196.0), (34.0, 146.0)], |_| 11.0, 0x2c1410, 1.0);
            p.stroke(&[(19.6, 196.0), (33.6, 146.0)], |_| 8.4, 0xa86c38, 1.0);
            for k in 0..5 {
                let u = k as f32 / 5.0;
                let (x, y) = (22.0 + 12.0 * u, 188.0 - 43.0 * u);
                p.stroke(
                    &[(x - 4.4, y - 1.2), (x + 4.4, y + 1.2)],
                    |_| 1.0,
                    0xf4e4b8,
                    0.9,
                );
            }
            for k in -1..=1 {
                let o = k as f32 * 2.4;
                p.stroke(
                    &[(20.0 + o, 196.0), (34.0 + o, 146.0)],
                    |_| 0.5,
                    0xfff8e0,
                    0.9,
                );
            }
            // (the head of it is bent back, as they are)
            p.fill(
                &[(28.6, 147.0), (39.4, 150.0), (30.0, 132.0), (21.0, 131.0)],
                |x, _| mix(c(0x8c5428), c(0x4c2818), (x - 20.0) / 20.0),
            );
            for k in 0..3 {
                let y = 135.0 + k as f32 * 4.6;
                p.bead(20.6 + k as f32 * 2.6, y, 1.9, 0x5c3810, 0xe8dcc0, 0xffffff);
                p.bead(
                    33.0 + k as f32 * 2.6,
                    y + 1.0,
                    1.9,
                    0x5c3810,
                    0xe8dcc0,
                    0xffffff,
                );
            }
        }
        _ => {
            // a jersey, and oilcloth over it, and a whistle on a string
            p.on(
                &curve(
                    &[
                        (56.0, 136.0),
                        (76.0, 146.0),
                        (96.0, 134.0),
                        (102.0, 152.0),
                        (100.0, 198.0),
                        (52.0, 198.0),
                        (50.0, 152.0),
                    ],
                    true,
                ),
                |x, y| {
                    let band = ((y - (x - 76.0).powi(2) * 0.012) / 6.0).floor() as i32 % 2 == 0;
                    mix(
                        c(if band { 0xf0e8dc } else { 0x34587c }),
                        c(0x181c2c),
                        (x - 50.0) * 0.008,
                    )
                },
                |_| {},
            );
            p.stroke(
                &[
                    (57.0, 138.0),
                    (66.0, 146.4),
                    (76.0, 149.0),
                    (87.0, 145.0),
                    (96.0, 136.0),
                ],
                |_| 5.4,
                0x2c4c6c,
                1.0,
            );
            p.stroke(
                &[
                    (57.0, 136.6),
                    (66.0, 145.0),
                    (76.0, 147.4),
                    (87.0, 143.6),
                    (96.0, 134.6),
                ],
                |_| 1.1,
                0x7ca0c0,
                0.8,
            );
            p.on(&coat(34.0), cloth(0x8c5c14, 0xf8cc50), |p| {
                p.soft(24.0, 160.0, 18.0, 6.0, -0.45, 0xfff4b8, 0.7)
            });
            lapels(p, 0x8c5c14, 0xe8b840, 0xfff0a8);
            p.stroke(
                &[
                    (62.0, 147.0),
                    (68.0, 160.0),
                    (76.0, 168.0),
                    (84.0, 159.0),
                    (91.0, 146.0),
                ],
                |_| 1.0,
                0xe8dcc0,
                1.0,
            );
            p.bead(76.0, 169.6, 3.2, 0x54606c, 0xb8c4cc, 0xffffff);
        }
    }
}

/// And what is on their heads, or their noses. (In the head's own places.)
fn worn_by_the_five(p: &mut Paint, l: &Look) {
    let (w, t) = (l.shape[3].0, l.turn);
    match l.trade {
        Trade::Widow => {
            // a comb, and black lace from it to the shoulder: one sees through it
            let s = 1.0;
            for k in -3..=3 {
                let x = k as f32 * 5.0 + 1.0;
                let h = 13.0 - (k * k) as f32 * 0.7;
                p.stroke(&[(x, -39.0), (x * 1.2, -41.0 - h)], |_| 3.0, 0x54301c, 1.0);
                p.stroke(
                    &[(x - 0.7, -39.0), (x * 1.2 - 0.7, -41.0 - h)],
                    |_| 0.9,
                    0xc08850,
                    0.9,
                );
                p.bead(x * 1.2, -42.0 - h, 2.1, 0x54301c, 0xb07840, 0xf4d090);
            }
            for d in [-1.0f32, 1.0] {
                let v = curve(
                    &[
                        (0.0, -47.0),
                        (d * 17.0, -45.0),
                        (d * (w + 7.0), -30.0),
                        (d * (w + 13.0), -4.0),
                        (d * (w + 17.0), 28.0),
                        (d * (w + 19.0), 64.0),
                        (d * (w - 3.0), 66.0),
                        (d * (w + 1.0), 32.0),
                        (d * (w - 0.4), 6.0),
                        (d * (w - 1.6), -14.0),
                        (d * (w - 9.0), -29.0),
                        (0.0, -34.0),
                    ],
                    true,
                );
                p.within(&v, |p| {
                    p.each((-60.0, -60.0, 60.0, 80.0), |x, y, was| {
                        // (a net: threads both ways)
                        let n = ((x + y) * 1.5).sin().abs().min(((x - y) * 1.5).sin().abs());
                        mix(was, c(0x0c0a10), 0.62 + 0.3 * ease(0.4, 0.1, n))
                    });
                    for j in 0..46 {
                        let (x, y) = (
                            noise(j as f32, 121.0) * 92.0 - 46.0,
                            noise(j as f32, 122.0) * 110.0 - 46.0,
                        );
                        for k in 0..5 {
                            let a = k as f32 / 5.0 * TAU;
                            p.soft(
                                x + a.cos() * 2.3,
                                y + a.sin() * 2.3,
                                1.8,
                                1.8,
                                0.0,
                                0x5c5464,
                                0.8,
                            );
                        }
                        p.soft(x, y, 1.0, 1.0, 0.0, 0x0c0a10, 1.0);
                    }
                });
                let hem = [
                    (d * 1.0, -34.0),
                    (d * (w - 9.0), -29.0),
                    (d * (w - 1.6), -14.0),
                    (d * (w - 0.4), 6.0),
                    (d * (w + 1.0), 32.0),
                    (d * (w - 3.0), 66.0),
                ];
                p.chain(&hem, 3.4, |p, q, _| {
                    p.bead(q.0, q.1, 2.0, 0x08080c, 0x2c2834, 0x8c8498)
                });
            }
            p.pearl(s * (l.shape[4].0 - 0.6), 15.6, 2.3);
        }
        Trade::Glass => {
            // goggles pushed up; and soot, where he has rubbed his eyes
            p.smudge(
                &[(9.0, 9.0), (15.0, 11.0), (20.0, 9.0)],
                |_| 2.4,
                0x2c1c18,
                0.16,
            );
            p.smudge(&[(-19.0, 12.0), (-14.0, 15.0)], |_| 2.0, 0x2c1c18, 0.16);
            p.soft(8.0, -15.0, 5.0, 2.4, -0.4, 0x2c1c18, 0.4);
            let y = |x: f32| -29.0 + (x * 0.055).powi(2) * 3.0;
            p.stroke(
                &[
                    (-w - 2.6, y(w)),
                    (-14.0, y(14.0)),
                    (t, y(0.0)),
                    (14.0, y(14.0)),
                    (w + 2.6, y(w)),
                ],
                |_| 4.2,
                0x3c2418,
                1.0,
            );
            for d in [-1.0f32, 1.0] {
                let x = d * 9.6 + t * 0.7;
                p.bead(x, y(x), 8.0, 0x5c3810, 0xc08838, 0xffe8a0);
                p.bead(x, y(x), 6.0, 0x0c1c24, 0x2c5464, 0x70b0b8);
                p.soft(x - 2.0, y(x) - 2.0, 2.6, 1.5, -0.6, 0xffffff, 0.85);
                p.soft(x + 2.2, y(x) + 2.4, 2.4, 1.4, -0.6, 0xff9c48, 0.75);
            }
        }
        Trade::Physic => {
            // spectacles: round, and gold; and the lamp in them
            let (ex, y) = (l.eye.0, 1.0);
            for d in [-1.0f32, 1.0] {
                let x = d * (ex + 0.4) + t * 0.55;
                let r = 8.8;
                p.soft(x, y, r, r, 0.0, 0xe8f0e8, 0.16);
                let ring: Vec<V> = (0..=16)
                    .map(|k| {
                        let a = k as f32 / 16.0 * TAU;
                        (x + a.cos() * r, y + a.sin() * r)
                    })
                    .collect();
                p.stroke(&ring, |_| 1.7, 0x5c3c14, 0.9);
                p.stroke(&ring, |_| 0.9, 0xf4d078, 1.0);
                p.stroke(
                    &[(x - 5.4, y - 1.0), (x - 2.4, y - 5.6)],
                    |_| 1.3,
                    0xffffff,
                    0.6,
                );
                p.stroke(
                    &[(x + d * r, y - 1.6), (d * (w + 1.6), y - 3.6)],
                    |_| 1.2,
                    0xd0a048,
                    1.0,
                );
            }
            p.stroke(
                &[
                    (t * 0.55 - 3.4, y - 1.0),
                    (t * 0.55, y - 3.0),
                    (t * 0.55 + 3.4, y - 1.0),
                ],
                |_| 1.5,
                0xe0b458,
                1.0,
            );
        }
        Trade::Lute => {
            // a hat with a great deal of brim, worn at some risk; and a feather
            p.tilt += -0.1;
            p.smudge(
                &[(-18.0, -17.0), (0.0, -19.0), (18.0, -17.0)],
                |_| 4.0,
                l.skin.deep,
                0.18,
            );
            p.on(
                &curve(
                    &[
                        (-20.0, -28.0),
                        (-21.0, -44.0),
                        (-9.0, -52.0),
                        (10.0, -51.0),
                        (21.0, -43.0),
                        (20.0, -28.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0x3c6c60),
                        c(0x10282c),
                        0.45 + x * 0.016 + (y + 40.0) * 0.012,
                    )
                },
                |p| p.soft(-9.0, -45.0, 10.0, 4.0, -0.3, 0x80b8a0, 0.5),
            );
            p.stroke(
                &[(-20.6, -31.0), (0.0, -34.0), (20.6, -31.0)],
                |_| 5.4,
                0xb83038,
                1.0,
            );
            p.stroke(
                &[(-20.6, -32.8), (0.0, -35.8), (20.6, -32.8)],
                |_| 1.0,
                0xf08068,
                0.8,
            );
            p.on(
                &curve(
                    &[
                        (-43.0, -31.0),
                        (-30.0, -31.0),
                        (-14.0, -29.0),
                        (4.0, -29.6),
                        (22.0, -30.0),
                        (40.0, -37.0),
                        (45.0, -35.0),
                        (34.0, -24.0),
                        (15.0, -20.6),
                        (-6.0, -20.6),
                        (-26.0, -22.0),
                        (-40.0, -26.0),
                    ],
                    true,
                ),
                |x, y| {
                    mix(
                        c(0x4c8070),
                        c(0x10242a),
                        0.35 + x * 0.008 + (y + 27.0) * 0.07,
                    )
                },
                |_| {},
            );
            p.stroke(
                &[
                    (-42.0, -28.0),
                    (-24.0, -22.2),
                    (0.0, -20.6),
                    (22.0, -21.6),
                    (43.0, -34.0),
                ],
                |_| 1.1,
                0xe8c060,
                0.9,
            );
            let q = [
                (17.0, -33.0),
                (28.0, -46.0),
                (24.0, -58.0),
                (4.0, -60.0),
                (-13.0, -55.0),
            ];
            for k in 0..26 {
                let v = curve(&q, false);
                let a = v[k * (v.len() - 1) / 26];
                let b = v[(k + 1) * (v.len() - 1) / 26];
                let d = (b.0 - a.0, b.1 - a.1);
                let n = d.0.hypot(d.1).max(0.1);
                let r = 6.8 * (k as f32 / 26.0 * PI).sin().sqrt();
                for z in [-1.0f32, 1.0] {
                    p.stroke(
                        &[
                            a,
                            (
                                a.0 + (d.0 * 0.6 - d.1 * z) / n * r,
                                a.1 + (d.1 * 0.6 + d.0 * z) / n * r,
                            ),
                        ],
                        |t| 2.0 - 1.2 * t,
                        [0xf8f0e0, 0xd8c8c0, 0xffffff][k % 3],
                        0.95,
                    );
                }
            }
            p.stroke(&q, |t| 1.4 - 0.8 * t, 0xa8886c, 1.0);
            p.tilt += 0.1;
            p.gold(l.shape[4].0 + 1.0, 14.0, 2.6);
        }
        _ => {
            // a cloth, tied under; straw over that; and a pipe that is not lit
            for d in [-1.0f32, 1.0] {
                p.on(
                    &curve(
                        &[
                            (0.0, -33.0),
                            (d * 18.0, -31.0),
                            (d * (w + 2.0), -18.0),
                            (d * (w + 5.0), 0.0),
                            (d * (w + 3.6), 16.0),
                            (d * (w - 5.0), 34.0),
                            (d * (w - 4.0), 24.0),
                            (d * (w + 0.4), 10.0),
                            (d * (w - 0.6), -6.0),
                            (d * (w - 6.0), -21.0),
                            (0.0, -26.0),
                        ],
                        true,
                    ),
                    |x, y| {
                        mix(
                            c(0xc84c3c),
                            c(0x5c1c20),
                            0.35 + x * 0.012 + 0.2 * (y * 0.5 + x * 0.3).sin(),
                        )
                    },
                    |p| {
                        for j in 0..40 {
                            let (x, y) = (
                                (j % 8) as f32 * 10.0 - 36.0 + (j / 8 % 2) as f32 * 5.0,
                                (j / 8) as f32 * 13.0 - 32.0,
                            );
                            p.soft(x, y, 1.5, 1.5, 0.0, 0xffe8c0, 0.95);
                        }
                    },
                );
            }
            p.smudge(
                &[(-21.0, -19.0), (0.0, -22.0), (21.0, -19.0)],
                |_| 4.0,
                l.skin.deep,
                0.2,
            );
            let straw = |x: f32, y: f32| {
                mix(
                    c(0xf4d488),
                    c(0x9c6c30),
                    0.3 + x * 0.009
                        + 0.16 * (x * 0.9 + y * 2.2).sin()
                        + 0.12 * (x * 0.9 - y * 2.2).sin(),
                )
            };
            p.fill(
                &curve(
                    &[
                        (-19.0, -30.0),
                        (-18.0, -44.0),
                        (-8.0, -50.0),
                        (9.0, -50.0),
                        (18.0, -44.0),
                        (19.0, -30.0),
                    ],
                    true,
                ),
                straw,
            );
            p.stroke(
                &[(-19.4, -33.0), (0.0, -35.4), (19.4, -33.0)],
                |_| 4.4,
                0x34587c,
                1.0,
            );
            p.on(
                &curve(
                    &[
                        (-45.0, -23.0),
                        (-30.0, -32.0),
                        (0.0, -34.0),
                        (30.0, -32.0),
                        (45.0, -23.0),
                        (28.0, -22.0),
                        (0.0, -24.4),
                        (-28.0, -22.0),
                    ],
                    true,
                ),
                straw,
                |p| {
                    for k in 0..15 {
                        let x = -42.0 + k as f32 * 6.0;
                        p.stroke(&[(x * 0.6, -34.0), (x, -21.0)], |_| 0.7, 0x8c5c28, 0.6);
                    }
                },
            );
            // (it has been sat on)
            for (x, a) in [(-43.0f32, -0.9f32), (-36.0, -0.5), (41.0, 0.7), (34.0, 0.4)] {
                p.stroke(&[(x, -23.0), (x + a * 6.0, -18.6)], |_| 0.8, 0xe0b868, 1.0);
            }
            let (mx, my) = (l.mouth.1 * 0.66, l.mouth.0 - 0.6);
            let stem = [(mx, my), (mx + 9.0, my + 6.0), (mx + 18.0, my + 7.0)];
            p.stroke(&stem, |_| 4.0, 0x1c0e0c, 1.0);
            p.stroke(&stem, |_| 2.4, 0x5c3424, 1.0);
            p.stroke(&stem.map(|q| (q.0, q.1 - 0.7)), |_| 0.8, 0xe0a070, 0.9);
            let bowl = |k: f32| {
                curve(
                    &[
                        (mx + 14.6 - k, my - 3.4 - k),
                        (mx + 24.4 + k, my - 4.4 - k),
                        (mx + 23.8 + k, my + 6.0),
                        (mx + 18.6, my + 9.6 + k),
                        (mx + 14.6 - k, my + 6.0),
                    ],
                    true,
                )
            };
            p.fill(&bowl(1.0), |_, _| c(0x1c0e0c));
            p.fill(&bowl(0.0), |x, _| {
                mix(c(0xe08850), c(0x6c2c1c), (x - mx - 14.0) / 10.0)
            });
            p.stroke(
                &[(mx + 15.0, my - 3.8), (mx + 24.0, my - 4.6)],
                |_| 2.2,
                0x180c0c,
                1.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_studio_offers_every_portrait() {
        let js = include_str!("../../web/studio.js");
        for p in super::PORTRAITS {
            assert!(js.contains(&format!("['{p}', ")), "{p}");
            let px = super::portrait(p).unwrap();
            assert_eq!(px.len(), super::PW * super::PH * 4);
        }
    }
}
