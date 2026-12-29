//! The year's celebrations (`game/fetes.rs`): the things of them that stand
//! or are carried, what is in the air, and the lanterns in the sky.
use super::*;
use crate::bake::{P_FEAST, P_FETE, P_REVEL};
use crate::game::fetes::{CARNIVAL, HARVEST, MAYPOLE};

impl Game {
    /// One of their props, and its light.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fair_prop(
        &self,
        c: &mut Canvas,
        k: usize,
        e: &Ent,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let Some(id) = self.sprites.props else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        let (mut frame, mut sy) = (k, sy);
        c.outline(0, 0.0);
        let n = k.wrapping_sub(P_FETE);
        match n {
            1 => frame = k + (t * 9.0) as usize % 4,
            // (up and down, each a little after the one before)
            12 | 13 | 17 => sy += (t * 5.0 - e.x * 0.9 - e.y * 0.9).sin() * 2.6 * z,
            _ => {}
        }
        if n == 1 {
            c.alpha(0.35);
            c.glow(sx, sy - 40.0 * z, 80.0 * z, 0xff8030ff);
            c.alpha(1.0);
        }
        c.sprite(
            id,
            frame,
            fw,
            fh,
            ax,
            ay,
            sx,
            sy,
            z,
            (e.anim.face < 0.0) as u32,
        );
        let light = match k {
            _ if k == P_FEAST + 2 => Some((18.0, 70.0, 0xffb058ff)),
            _ if k == bake::P_HALLS + 5 => Some((30.0, 110.0 + (t * 9.0).sin() * 8.0, 0xff9040ff)),
            _ if k == bake::P_HALLS + 7 => Some((44.0, 80.0, 0xffc060ff)),
            _ if k == P_REVEL => Some((34.0, 100.0, 0xffc070ff)),
            _ if k == P_REVEL + 3 => Some((60.0, 120.0, 0xffa048ff)),
            _ if k == P_FEAST + 3 => Some((34.0, 85.0, 0xffb058ff)),
            _ => match n {
                1 => Some((34.0, 250.0 + (t * 11.0).sin() * 14.0, 0xff9040ff)),
                6 | 10 | 14 => Some((20.0, 60.0, 0xffc890ff)),
                8 => Some((46.0, 175.0, 0xffc878ff)),
                11 => Some((46.0, 130.0, 0xff8848ff)),
                12 | 17 => Some((30.0, 80.0, 0xffa060ff)),
                _ => None,
            },
        };
        if let Some((up, r, col)) = light {
            lights.push((sx, sy - up * z, r, col));
        }
        if k == bake::P_HALLS + 5 {
            // a fire of herbs: more smoke than flame, going off with the wind
            c.outline(0, 0.0);
            for j in 0..7 {
                let f = (t * 0.22 + j as f32 / 7.0 + e.x * 0.37).fract();
                let (dx, up) = (f * 13.0 + (f * 7.0 + j as f32).sin() * 2.5, 34.0 + f * 58.0);
                let r = (2.5 + f * 8.0) * z;
                c.fill(0xa8a898ff & !0xff | (0x70 as f32 * (1.0 - f) * (f * 8.0).min(1.0)) as u32);
                c.ell(sx + dx * z, sy - up * z, r, r * 0.8);
            }
        }
        if n == 8 {
            // (its candles light the ground all round it)
            for (dx, dy) in [(-34.0, 0.0), (34.0, 0.0), (0.0, 18.0)] {
                lights.push((sx + dx * z, sy + dy * z, 125.0, 0xffb860ff));
            }
        }
        if n == 0 {
            self.ribbons(c, sx, sy, z);
        }
    }

    /// A ribbon from the head of the maypole to each who dances round it.
    fn ribbons(&self, c: &mut Canvas, sx: f32, sy: f32, z: f32) {
        const HUES: [u32; 8] = [
            0xe04050ff, 0xf4ecdcff, 0x4888d8ff, 0xf0c848ff, 0x58a850ff, 0xf4ecdcff, 0xb868c8ff,
            0xf08838ff,
        ];
        let Some(f) = &self.fair else {
            return;
        };
        for (n, id) in f.ring().enumerate() {
            let Some(e) = self.ents.iter().find(|e| e.id == id) else {
                continue;
            };
            let (x, y) = self.scr_h(e.x, e.y, e.anim.vz);
            let (x0, y0, x1, y1) = (sx, sy - 80.0 * z, x, y - 24.0 * z);
            // (it hangs a little)
            c.stroke(HUES[n % 8], (1.5 * z).max(self.pix));
            let mut was = (x0, y0);
            for j in 1..=6 {
                let u = j as f32 / 6.0;
                let sag = u * (1.0 - u) * 22.0 * z;
                let to = (x0 + (x1 - x0) * u, y0 + (y1 - y0) * u + sag);
                c.line(was.0, was.1, to.0, to.1);
                was = to;
            }
        }
    }

    /// Petals, confetti, or leaves, coming down over it.
    pub(super) fn fair_air(&self, c: &mut Canvas, z: f32) {
        let Some(f) = &self.fair else {
            return;
        };
        let (n, hues): (i32, [u32; 5]) = match f.k {
            MAYPOLE => (
                34,
                [0xf8c8d8ff, 0xffffffff, 0xf0a0b8ff, 0xf8e8f0ff, 0xf8c8d8ff],
            ),
            CARNIVAL => (
                80,
                [0xe83858ff, 0xf8d048ff, 0x48a8e8ff, 0x58c868ff, 0xf080d0ff],
            ),
            HARVEST => (
                26,
                [0xd88028ff, 0xc85020ff, 0xe0b038ff, 0xa86828ff, 0xd88028ff],
            ),
            _ => return,
        };
        c.outline(0, 0.0);
        let clock = self.clock;
        for j in 0..n {
            let h = |s: i32| h2(j, s, 83);
            let u = (clock / (5.0 + h(1) * 4.0) + h(2)).fract();
            let (x, y) = (
                f.at.0 as f32 + h(3) * 11.0 - 5.5,
                f.at.1 as f32 + h(4) * 11.0 - 5.5,
            );
            let at = self.map.surface(x.round() as i32, y.round() as i32);
            let (sx, sy) = self.scr_h(x, y, at);
            let turn = clock * (2.0 + h(5) * 3.0) + h(6) * 6.0;
            let sx = sx + (turn * 0.7).sin() * 9.0 * z * (1.0 - u);
            let sy = sy - 130.0 * z * (1.0 - u * 1.12).max(0.0);
            // (it lies a moment, and is gone)
            let a = ((1.0 - u) * 8.0).min(1.0) * (u * 10.0).min(1.0);
            let w = if u > 0.89 {
                1.0
            } else {
                turn.sin().abs().max(0.25)
            };
            let size = if f.k == CARNIVAL { 1.7 } else { 2.1 } * z;
            c.fill(with_a(hues[j as usize % 5], a));
            c.ell(sx, sy, size * w, size * 0.7);
        }
    }

    /// Paper lanterns going up, bright on the dark.
    pub(super) fn sky_lanterns(&self, c: &mut Canvas, z: f32) {
        let up = self.lanterns_up();
        let (px, py) = self.ents[0].tile();
        let Some(id) = self.sprites.props.filter(|_| !up.is_empty()) else {
            return;
        };
        if self.map.building_at(px, py).is_some() {
            return;
        }
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        c.outline(0, 0.0);
        for (x, y, u, n) in up {
            let at = self.map.surface(x.round() as i32, y.round() as i32);
            let (sx, sy) = self.scr_h(x, y, at);
            let high = u * u * 160.0 + u * 330.0 + 16.0;
            let sway = (self.clock * 0.6 + n as f32 * 1.7).sin() * 5.0 + u * 34.0;
            let (sx, sy) = (sx + sway * z, sy - high * z);
            if sx < -40.0 || sx > self.w + 40.0 || sy < -40.0 || sy > self.h + 40.0 {
                continue;
            }
            // (smaller, the higher)
            let s = z * (1.0 - u * 0.5);
            let k = ((1.0 - u) * 5.0).min(1.0) * (u * 20.0).min(1.0);
            c.alpha(0.5 * k);
            c.glow(sx, sy - 9.0 * s, 26.0 * s, 0xff9038ff);
            c.alpha(k);
            c.sprite(id, P_FETE + 15, fw, fh, ax, ay, sx, sy, s, 0);
        }
        c.alpha(1.0);
    }
}
