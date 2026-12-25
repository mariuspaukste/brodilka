//! The circle of transparency, as in Ultima Online: whatever stands between
//! the player and the eye (trees, walls, roofs, towers, the rock of the
//! ranges) turns see-through only inside a circle about the player, and is
//! drawn whole outside it. Nothing fades by a rule of its own.
//!
//! The circle opens only while something in front covers the player (as
//! the last frame found), growing out from them over a moment and closing
//! again when they come out from behind it, so walking past a roof or a
//! tree beside you cuts no hole in it.
//!
//! Its size and strength are the player's to set (the See-through button in
//! the help window, or `seethrough` in the console); the host keeps them.
//! The host copies what is under the circle before what is in front is
//! drawn, and lays it back over that afterwards (op 24..25 in
//! `web/main.js`). Things in front one after another share one copy, with
//! whatever is drawn between them that keeps clear of the circle.

use super::*;
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

/// How far open the circle is, 0..1, the frame's time when last eased,
/// whether something in front covers the player this frame, and whether
/// something did last frame.
#[derive(Clone, Copy, Default)]
struct Open {
    k: f32,
    t: f32,
    hid: bool,
    was: bool,
}
thread_local! {
    static OPEN: Cell<Open> = Cell::new(Open::default());
}
/// Seconds the circle takes to open or close.
const OPEN_S: f32 = 0.2;

/// The circle's radius in tiles across (half a tile's width each); 0 is off.
static SEE_R: AtomicU32 = AtomicU32::new(0x4019_999a); // 2.4
/// How much of what is in front shows inside the circle, 0..1.
static SEE_A: AtomicU32 = AtomicU32::new(0x3e99_999a); // 0.3

/// The radii the setting steps through: off, small, medium, large.
pub const SEE_SIZES: [f32; 4] = [0.0, 1.6, 2.4, 3.4];

/// Set the circle: radius in tiles (0 for off) and the strength of what is
/// in front inside it.
pub fn set_see(r: f32, a: f32) {
    SEE_R.store(r.clamp(0.0, 8.0).to_bits(), Ordering::Relaxed);
    SEE_A.store(a.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
}
pub fn see() -> (f32, f32) {
    (
        f32::from_bits(SEE_R.load(Ordering::Relaxed)),
        f32::from_bits(SEE_A.load(Ordering::Relaxed)),
    )
}

/// Where a thing put down whole from a cache lies on screen: its box, and
/// its outline (a roof's: the hull of its faces).
pub struct Seen {
    pub bx: (f32, f32, f32, f32),
    pub hull: Vec<(f32, f32)>,
}

/// The convex hull of every filled shape's corners in a run of commands
/// (a roof's outline), corners in order round it.
pub fn hull(u: &[u32]) -> Vec<(f32, f32)> {
    let g = |k: usize| f32::from_bits(u[k]);
    let mut pts = vec![];
    let mut i = 0;
    while i < u.len() {
        let op = u[i];
        let a = i + 1;
        let n = op_len(op, u.get(a).copied().unwrap_or(0));
        if a + n > u.len() {
            break;
        }
        if op == 3 {
            for j in 0..u[a] as usize {
                pts.push((g(a + 1 + j * 2), g(a + 2 + j * 2)));
            }
        }
        i = a + n;
    }
    // what lies well inside is no corner: only the rest are put in order
    if pts.len() > 24 {
        let far = |f: fn(&(f32, f32)) -> f32| {
            let top = |a: &(f32, f32), b: &(f32, f32)| f(a).total_cmp(&f(b));
            pts.iter().copied().max_by(top).unwrap_or_default()
        };
        let q = [far(|p| p.0), far(|p| p.1), far(|p| -p.0), far(|p| -p.1)];
        pts.retain(|p| {
            !(0..4).all(|k| {
                let (a, b) = (q[k], q[(k + 1) % 4]);
                (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) > 0.01
            })
        });
    }
    pts.sort_by(|p, q| p.partial_cmp(q).unwrap_or(std::cmp::Ordering::Equal));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let cross = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut h: Vec<(f32, f32)> = vec![];
    for pass in 0..2 {
        let start = h.len();
        let it: Box<dyn Iterator<Item = &(f32, f32)>> = if pass == 0 {
            Box::new(pts.iter())
        } else {
            Box::new(pts.iter().rev())
        };
        for &p in it {
            while h.len() >= start + 2 && cross(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
                h.pop();
            }
            h.push(p);
        }
        h.pop();
    }
    h
}

fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut r = false;
    let n = poly.len();
    for k in 0..n {
        let (ax, ay) = poly[k];
        let (bx, by) = poly[(k + 1) % n];
        if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
            r = !r;
        }
    }
    r
}

/// Does a run of draw commands paint over the point x, y? By its filled
/// shapes, and the body of its sprites (a frame's middle, not the empty
/// air at its edges).
fn covers(u: &[u32], x: f32, y: f32) -> bool {
    let g = |k: usize| f32::from_bits(u[k]);
    let mut i = 0;
    while i < u.len() {
        let op = u[i];
        let a = i + 1;
        let n = op_len(op, u.get(a).copied().unwrap_or(0));
        if a + n > u.len() {
            break;
        }
        let hit = match op {
            3 => {
                let k = u[a] as usize;
                let pts: Vec<(f32, f32)> = (0..k)
                    .map(|j| (g(a + 1 + j * 2), g(a + 2 + j * 2)))
                    .collect();
                inside(&pts, x, y)
            }
            5 => {
                let (dx, dy) = (
                    (x - g(a)) / g(a + 2).max(0.1),
                    (y - g(a + 1)) / g(a + 3).max(0.1),
                );
                dx * dx + dy * dy <= 1.0
            }
            6 => x >= g(a) && x <= g(a) + g(a + 2) && y >= g(a + 1) && y <= g(a + 1) + g(a + 3),
            15 | 22 => {
                let (fw, fh) = (u[a + 2] as f32, u[a + 3] as f32);
                let (ay, sx, sy, sc) = (g(a + 5), g(a + 6), g(a + 7), g(a + 8));
                let top = sy - ay * sc;
                let bottom = top + fh * sc;
                (x - sx).abs() < fw * sc * 0.3 && y > top + fh * sc * 0.1 && y < bottom
            }
            _ => false,
        };
        if hit {
            return true;
        }
        i = a + n;
    }
    false
}

#[cfg(test)]
pub(super) fn span_bounds_pub(u: &[u32]) -> Option<(f32, f32, f32, f32)> {
    span_bounds(u).0
}

/// The box a run of draw commands covers, sprites included, and whether it
/// puts down a chunk (whose size is the host's: the caller must know it).
fn span_bounds(u: &[u32]) -> (Option<(f32, f32, f32, f32)>, bool) {
    let g = |k: usize| f32::from_bits(u[k]);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    let mut chunk = false;
    let mut add = |x: f32, y: f32, r: f32, s: f32| {
        x0 = x0.min(x - r);
        x1 = x1.max(x + r);
        y0 = y0.min(y - s);
        y1 = y1.max(y + s);
    };
    let mut i = 0;
    while i < u.len() {
        let op = u[i];
        let a = i + 1;
        let n = op_len(op, u.get(a).copied().unwrap_or(0));
        if a + n > u.len() {
            break;
        }
        match op {
            16..=19 | 24 | 25 => chunk = true,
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
            // a sprite: frame fw x fh anchored at ax, ay, scaled, either way round
            15 | 22 => {
                let (fw, fh) = (u[a + 2] as f32, u[a + 3] as f32);
                let (ax, ay, x, y, sc) = (g(a + 4), g(a + 5), g(a + 6), g(a + 7), g(a + 8));
                let side = ax.max(fw - ax) * sc;
                // a leaning frame's top may swing out a little way
                let lean = if op == 22 {
                    (g(a + 10).abs() * ay * sc).min(64.0)
                } else {
                    0.0
                };
                add(x, y - ay * sc, side + lean, 0.0);
                add(x, y + (fh - ay) * sc, side, 0.0);
            }
            _ => {}
        }
        i = a + n;
    }
    ((x0 <= x1).then_some((x0, y0, x1, y1)), chunk)
}

impl Game {
    /// At the start of a frame's things: ease the circle open while the
    /// last frame found the player covered, shut while it didn't.
    pub(super) fn see_frame(&self, t: f32) {
        OPEN.with(|o| {
            let mut s = o.get();
            s.was = s.hid;
            s.hid = false;
            let dt = (t - s.t).clamp(0.0, 0.1);
            s.t = t;
            let goal = if s.was { 1.0 } else { 0.0 };
            let step = dt / OPEN_S;
            s.k = if s.k < goal {
                (s.k + step).min(goal)
            } else {
                (s.k - step).max(goal)
            };
            o.set(s);
        });
    }

    /// The circle about the player this frame: its middle (at their chest)
    /// and radius on screen, and the strength inside it; None while shut.
    pub(super) fn see_circle(&self, z: f32) -> Option<(f32, f32, f32, f32)> {
        let (r, a) = see();
        let k = OPEN.with(|o| o.get().k);
        if r <= 0.0 || a >= 1.0 || k <= 0.02 {
            return None;
        }
        let (x, y, _) = self.figure(z);
        // opening, it grows out from them
        let e = k * k * (3.0 - 2.0 * k);
        Some((x, y, r * 32.0 * z * (0.35 + 0.65 * e), a))
    }

    /// The player's figure on screen: its middle, and its half-height.
    fn figure(&self, z: f32) -> (f32, f32, f32) {
        let p = &self.ents[0];
        let (x, y) = self.scr_h(p.x, p.y, p.anim.vz);
        let up = if self.pl.riding { 40.0 } else { 26.0 };
        (x, y - up * z, up * z)
    }

    /// Does the box (x0, y0, x1, y1) on screen reach into the circle?
    pub(super) fn reaches_circle(&self, (x0, y0, x1, y1): (f32, f32, f32, f32), z: f32) -> bool {
        let Some((x, y, r, _)) = self.see_circle(z) else {
            return false;
        };
        let (nx, ny) = (x.clamp(x0, x1), y.clamp(y0, y1));
        (nx - x).hypot(ny - y) < r
    }

    /// What `c` drew from command `from` on stands in front of the player
    /// (`front`), put down whole from a cache where `seen` tells (a roof):
    /// note whether it covers the player, and make it see-through inside
    /// the circle, if it reaches into it.
    pub(super) fn veil(
        &self,
        c: &mut Canvas,
        from: usize,
        front: bool,
        seen: Option<&Seen>,
        z: f32,
    ) {
        // (in the build studio no one is there to be seen)
        if self.studio.on {
            return;
        }
        if !front || from >= c.cmd.len() {
            return;
        }
        // (what was drawn since the last look, before this)
        self.lens_look(c, from, z);
        let u = &c.cmd[from..];
        let (drawn, chunk) = span_bounds(u);
        let span = match (drawn, seen) {
            (Some(a), Some(s)) => (
                a.0.min(s.bx.0),
                a.1.min(s.bx.1),
                a.2.max(s.bx.2),
                a.3.max(s.bx.3),
            ),
            (None, Some(s)) => s.bx,
            // (a chunk of unknown size: nothing to go by)
            (Some(a), None) if !chunk => a,
            _ => return,
        };
        // does it cover the player's middle? Its shapes, not its box: a
        // roof's box takes in a good deal of sky about it
        let (fx, fy, _) = self.figure(z);
        let (x0, y0, x1, y1) = span;
        if x0 < fx
            && x1 > fx
            && y0 < fy
            && y1 > fy
            && (covers(u, fx, fy) || seen.is_some_and(|s| inside(&s.hull, fx, fy)))
        {
            OPEN.with(|o| {
                let mut s = o.get();
                s.hid = true;
                o.set(s);
            });
        }
        let Some((x, y, r, a)) = self.see_circle(z) else {
            return;
        };
        if !self.reaches_circle(span, z) {
            // (whole roofs among it: its box is known here, and is clear)
            c.lens.seen = c.cmd.len();
            return;
        }
        if let Some(end) = c.lens.end.take() {
            // on with the last one
            c.cmd[end] = 26;
            c.lens_end();
            return;
        }
        let head = [
            24,
            x.to_bits(),
            y.to_bits(),
            r.to_bits(),
            a.to_bits(),
            x0.to_bits(),
            y0.to_bits(),
            x1.to_bits(),
            y1.to_bits(),
        ];
        c.cmd.splice(from..from, head);
        c.lens_end();
    }
}

impl Game {
    /// Look over what has been drawn since the last look, up to command
    /// `to`: if any of it is within the circle, or may be, the last cut is
    /// over and the next is a new one.
    fn lens_look(&self, c: &mut Canvas, to: usize, z: f32) {
        if c.lens.end.is_none() || c.lens.seen >= to {
            return;
        }
        let u = &c.cmd[c.lens.seen..to];
        let near = |(x0, y0, x1, y1): (f32, f32, f32, f32)| {
            // (its lines and ink have some width)
            self.reaches_circle((x0 - 4.0, y0 - 4.0, x1 + 4.0, y1 + 4.0), z)
        };
        // one by one: together they may lie all round it
        let (mut i, mut clear) = (0, true);
        while i < u.len() && clear {
            let end = i + 1 + op_len(u[i], u.get(i + 1).copied().unwrap_or(0));
            // (what has no box of its own here may be anywhere)
            clear = !matches!(u[i], 10 | 16..=19 | 21 | 24 | 25)
                && !(u.get(i..end).and_then(|o| span_bounds(o).0)).is_some_and(near);
            i = end;
        }
        if !clear {
            c.lens.end = None;
        }
        c.lens.seen = to;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_takes_in_sprites_and_refuses_chunks() {
        let mut c = Canvas::default();
        c.fill(0xffffffff);
        c.rect(10.0, 20.0, 5.0, 5.0);
        let b = span_bounds(&c.cmd);
        assert_eq!(b, (Some((10.0, 20.0, 15.0, 25.0)), false));
        c.chunk_draw(3, 0.0, 0.0);
        assert!(span_bounds(&c.cmd).1);
    }

    /// how many things the frame cuts with the circle
    fn veils(c: &Canvas) -> usize {
        let (u, mut i, mut n) = (&c.cmd, 0, 0);
        while i < u.len() {
            n += (u[i] == 24) as usize;
            i += 1 + op_len(u[i], u.get(i + 1).copied().unwrap_or(0));
        }
        n
    }

    /// The circle opens behind a house, over a moment, and stays shut
    /// beside one or out in the open.
    #[test]
    fn the_circle_opens_only_where_something_covers_the_player() {
        let mut g = Game::new(1997);
        g.w = 390.0;
        g.h = 650.0;
        g.pix = 4.0 / 3.0;
        g.apply_zoom();
        g.create("R", false, 0, "warrior", [0, 0, 0]);
        let at = |g: &mut Game, x: i32, y: i32| {
            g.ents[0].x = x as f32;
            g.ents[0].y = y as f32;
            g.ents[0].path.clear();
            g.snap_camera();
            let mut first = 0;
            for k in 0..12 {
                g.render();
                if k == 0 {
                    first = veils(&g.cmds);
                }
                g.clock += 0.05;
            }
            (first, veils(&g.cmds))
        };
        // just behind the house south of the start, the roof over them
        let (shut, open) = at(&mut g, 80, 79);
        assert!(open > 0, "nothing cut behind the house");
        // (it doesn't snap open, it grows out)
        assert!(shut <= open);
        // out in the open the circle closes again
        for _ in 0..8 {
            at(&mut g, 80, 74);
        }
        assert_eq!(at(&mut g, 80, 74).1, 0, "a cut out in the open");
    }

    /// Walls and roofs in front of the player one after another are cut in
    /// one go, and each cut begun is ended.
    #[test]
    fn a_house_in_front_is_one_cut_or_few() {
        let mut g = Game::new(1997);
        g.w = 390.0;
        g.h = 650.0;
        g.pix = 4.0 / 3.0;
        g.apply_zoom();
        g.create("R", false, 0, "warrior", [0, 0, 0]);
        // (nobody else about: whoever walks behind it is a cut of their own)
        g.ents.truncate(1);
        (g.ents[0].x, g.ents[0].y) = (80.0, 79.0);
        g.snap_camera();
        for _ in 0..12 {
            g.render();
            g.clock += 0.05;
        }
        let u = &g.cmds.cmd;
        let (mut i, mut open, mut cuts, mut joined) = (0, false, 0, 0);
        while i < u.len() {
            match u[i] {
                24 => {
                    assert!(!open, "one within another");
                    (open, cuts) = (true, cuts + 1);
                }
                25 => {
                    assert!(open, "ended, not begun");
                    open = false;
                }
                26 => {
                    assert!(open, "joined to nothing");
                    joined += 1;
                }
                _ => {}
            }
            i += 1 + op_len(u[i], u.get(i + 1).copied().unwrap_or(0));
        }
        println!("{cuts} cuts, {joined} joined");
        assert!(
            !open && joined > 0 && cuts <= 4,
            "{cuts} cuts, {joined} joined"
        );
    }

    #[test]
    fn default_circle_is_medium() {
        let (r, a) = see();
        assert!((r - SEE_SIZES[2]).abs() < 1e-6 && (a - 0.3).abs() < 1e-6);
    }
}
