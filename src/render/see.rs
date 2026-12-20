//! The circle of transparency, as in Ultima Online: whatever stands between
//! the player and the eye (trees, walls, roofs, towers) turns see-through
//! only inside a circle about the player, and is drawn whole outside it.
//! What is in front is cut by the circle, not faded whole by its own rule.
//!
//! Its size and strength are the player's to set (the See-through button in
//! the help window, or `seethrough` in the console); the host keeps them.
//! The circle itself is cut by the host (op 24..25 in `web/main.js`).

use super::*;
use std::sync::atomic::{AtomicU32, Ordering};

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

/// The box a run of draw commands covers, sprites included; None if it
/// draws nothing or draws into a chunk (which can't be cut afterwards).
fn span_bounds(u: &[u32]) -> Option<(f32, f32, f32, f32)> {
    let g = |k: usize| f32::from_bits(u[k]);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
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
            16..=19 | 24 | 25 => return None,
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
    (x0 <= x1).then_some((x0, y0, x1, y1))
}

impl Game {
    /// The circle about the player this frame: its middle (at their chest)
    /// and radius on screen, and the strength inside it.
    pub(super) fn see_circle(&self, z: f32) -> Option<(f32, f32, f32, f32)> {
        let (r, a) = see();
        if r <= 0.0 || a >= 1.0 {
            return None;
        }
        let p = &self.ents[0];
        let (x, y) = self.scr_h(p.x, p.y, p.anim.vz);
        let up = if self.pl.riding { 40.0 } else { 26.0 };
        Some((x, y - up * z, r * 32.0 * z, a))
    }

    /// Does the box (x0, y0, x1, y1) on screen reach into the circle?
    pub(super) fn reaches_circle(&self, (x0, y0, x1, y1): (f32, f32, f32, f32), z: f32) -> bool {
        let Some((x, y, r, _)) = self.see_circle(z) else {
            return false;
        };
        let (nx, ny) = (x.clamp(x0, x1), y.clamp(y0, y1));
        (nx - x).hypot(ny - y) < r
    }

    /// Make what `c` drew from command `from` on see-through inside the
    /// circle, when it stands in front of the player (`front`) and reaches
    /// into the circle.
    pub(super) fn veil(&self, c: &mut Canvas, from: usize, front: bool, z: f32) {
        if !front || from >= c.cmd.len() {
            return;
        }
        let Some((x, y, r, a)) = self.see_circle(z) else {
            return;
        };
        let Some(span) = span_bounds(&c.cmd[from..]) else {
            return;
        };
        if !self.reaches_circle(span, z) {
            return;
        }
        let head = [24, x.to_bits(), y.to_bits(), r.to_bits(), a.to_bits()];
        c.cmd.splice(from..from, head);
        c.lens_end();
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
        let b = span_bounds(&c.cmd).unwrap();
        assert_eq!(b, (10.0, 20.0, 15.0, 25.0));
        c.chunk_draw(3, 0.0, 0.0);
        assert!(span_bounds(&c.cmd).is_none());
    }

    #[test]
    fn default_circle_is_medium() {
        let (r, a) = see();
        assert!((r - SEE_SIZES[2]).abs() < 1e-6 && (a - 0.3).abs() < 1e-6);
    }
}
