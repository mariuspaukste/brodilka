//! Drawing Grumholm (`game/hill.rs`, its pictures `bake/hill.rs`): its shadow,
//! the step it is at, mist about it as it comes out of the sea and goes back,
//! and its eyes after dark.
use super::*;
use crate::bake::hill::{BEHIND, HILL_ANCHOR, HILL_FH, HILL_FW, SITS, STEPS};
use crate::game::hill::{Way, STRIDE};

impl Game {
    pub(super) fn hill_row(
        &self,
        c: &mut Canvas,
        s: i32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let Some(w) = &self.hill.on else { return };
        if (w.x + w.y).round() as i32 != s {
            return;
        }
        let Some(id) = self.sprites.hill else { return };
        let ground = self.map.surface(w.x.round() as i32, w.y.round() as i32);
        let (sx, sy) = self.scr_h(w.x, w.y, ground);
        let wide = HILL_FW as f32 * z;
        if sx < -wide || sx > self.w + wide || sy < -60.0 * z || sy > self.h + HILL_FH as f32 * z {
            return;
        }
        let up = w.up();
        c.outline(0, 0.0);
        c.fill(with_a(0x000000ff, 0.3 * up));
        c.ell(sx, sy, 128.0 * z, 64.0 * z);
        let pose = match w.way {
            Way::Walk => ((w.gone / STRIDE).fract() * STEPS as f32) as usize % STEPS,
            _ => SITS,
        };
        // (seen from before when it comes down the screen)
        let (k, flip) = match w.to {
            (1, _) => (pose, 0),
            (_, 1) => (pose, 1),
            (-1, _) => (pose + BEHIND, 0),
            _ => (pose + BEHIND, 1),
        };
        c.alpha(up);
        let (ax, ay) = HILL_ANCHOR;
        // (it comes up as well as out)
        let low = (1.0 - up) * 46.0 * z;
        // (seven to a row of its sheet)
        let (u, v) = (k % BEHIND * HILL_FW, k / BEHIND * HILL_FH);
        let (fw, fh) = (HILL_FW, HILL_FH);
        c.sprite_src(
            id,
            u as u32,
            v as u32,
            fw,
            fh,
            ax,
            ay,
            sx,
            sy + low,
            z,
            flip,
        );
        c.alpha(1.0);
        if up < 1.0 {
            for j in 0..9 {
                let a = j as f32 * 0.7 + t * 0.3;
                let (x, y) = (sx + a.cos() * 130.0 * z, sy + a.sin() * 60.0 * z + 10.0 * z);
                c.haze(
                    x,
                    y,
                    70.0 * z,
                    34.0 * z,
                    with_a(0xc8d8dcff, 0.5 * (1.0 - up)),
                );
            }
        }
        if k < BEHIND && self.lamps_lit() && up > 0.6 {
            let dir = if flip == 1 { -1.0 } else { 1.0 };
            let x = sx + dir * 92.0 * z;
            lights.push((x, sy + 4.0 * z, 150.0, 0x90ffd0ff));
        }
    }
}
