//! The townsfolk in their beds (`game/rounds.rs`).
use super::*;

impl Game {
    /// One asleep, in a bed or on a mat, breathing. False if there is no
    /// picture of it yet.
    pub(super) fn asleep(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32, t: f32) -> bool {
        let Some(pid) = self.sprites.props else {
            return false;
        };
        let hair = self.look_for_ent(e).map_or(0, |l| l.hair);
        let light = ((hair >> 24) + ((hair >> 16) & 255) + ((hair >> 8) & 255)) / 3;
        let red = (hair >> 24) as i32 - ((hair >> 8) & 255) as i32;
        let k = match light {
            0..=48 => 0,
            _ if light > 100 && red < 40 => 3,
            0..=115 => 1,
            _ => 2,
        };
        let bed = self.bed_of(e.id);
        let k = bake::P_ABED + k + if bed.is_some() { 0 } else { 4 };
        let flip = bed.unwrap_or(e.id % 2 == 0);
        let (ax, ay) = bake::PROP_ANCHOR;
        c.outline(0, 0.0);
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
        // and what comes of it
        let high = if bed.is_some() { 34.0 } else { 18.0 };
        let side = if flip { -1.0 } else { 1.0 };
        for n in 0..3 {
            let q = (t * 0.22 + e.id as f32 * 0.31 + n as f32 * 0.17).fract();
            if q > 0.6 {
                continue;
            }
            let q = q / 0.6;
            let s = (2.0 + 2.6 * q) * z;
            let (x, y) = (
                sx + side * (16.0 + 7.0 * q + (q * 7.0).sin() * 2.0) * z,
                sy - (high + 24.0 * q) * z,
            );
            c.stroke(with_a(0xe8ecffff, 0.8 * (1.0 - q)), self.pix.max(z));
            c.line(x, y, x + s, y);
            c.line(x + s, y, x, y + s);
            c.line(x, y + s, x + s, y + s);
        }
        true
    }
}
