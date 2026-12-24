//! What stands about in Rome, the tropics and the desert, drawn: its smoke,
//! its lamps at dusk, cloth in the wind, a snake that never tires of the
//! tune. (The pictures: `bake/warm.rs`; where they stand:
//! `world/warm.rs`.)
use super::light::{SMOKE_FIRE, SMOKE_TORCH};
use super::*;
use bake::warm::*;

impl Game {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn warm_prop(
        &self,
        c: &mut Canvas,
        mut k: usize,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        flip: u32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if k >= bake::towns::T_TOWNS {
            let k = k - bake::towns::T_TOWNS;
            return self.town_work(c, k, x, y, sx, sy, flip, z, t, lights);
        }
        let Some((small, great)) = self.sprites.warm else {
            self.ask_sheet(1);
            return;
        };
        let lit = self.lamps_lit();
        let own = (x * 7 + y * 13) as f32 * 0.37;
        let dir = if flip == 1 { -1.0 } else { 1.0 };
        let mut shine = |c: &mut Canvas, dx: f32, up: f32, reach: f32, col: u32| {
            let (gx, gy) = (sx + dx * dir * z, sy - up * z);
            c.outline(0, 0.0);
            c.alpha(0.45);
            c.glow(gx, gy, reach * 0.14 * z, col);
            c.alpha(1.0);
            c.outline(INK, self.pix.max(z));
            lights.push((gx, gy, reach, col));
        };
        let flick = 0.88 + 0.12 * (t * 8.0 + own).sin() * (t * 5.3 + own).cos();
        if k >= W_GREAT {
            let mut bob = 0.0;
            match k {
                WG_CORBITA => {
                    bob = (t * 0.9 + own).sin() * 1.5 * z;
                    if lit {
                        shine(c, -70.0, 44.0, 120.0, 0xffc060ff);
                    }
                }
                WG_PHAROS => {
                    // burning day and night; at night it is seen from Rome
                    let r = if lit { 420.0 } else { 90.0 };
                    shine(c, 0.0, 150.0, r * flick, 0xffa040ff);
                    self.smoke_from(x, y, sx, sy - 168.0 * z, 0.9, SMOKE_FIRE);
                }
                WG_TENT if lit => shine(c, 10.0, 20.0, 170.0 * flick, 0xffa850ff),
                _ => {}
            }
            let (ax, ay) = bake::china::CHINA_GREAT_ANCHOR;
            let (fw, fh) = (bake::GREAT_FW, bake::GREAT_FH);
            let lean = if k == WG_BANYAN {
                self.breeze(x, y, t, own) * 0.3
            } else {
                0.0
            };
            if lean.abs() > 0.002 {
                c.sprite_lean(great, k - W_GREAT, fw, fh, ax, ay, sx, sy, z, flip, lean);
            } else {
                c.sprite(great, k - W_GREAT, fw, fh, ax, ay, sx, sy + bob, z, flip);
            }
            return;
        }
        let (mut lean, mut bob) = (0.0, 0.0);
        match k {
            W_COBRA => {
                let s = (t * 1.9 + own).sin();
                k += if s < -0.4 {
                    0
                } else if s > 0.4 {
                    2
                } else {
                    1
                };
            }
            W_DYED | W_EAGLE | W_GARLANDS => lean = self.breeze(x, y, t, own) * 0.8,
            W_OLIBANUM => lean = self.breeze(x, y, t, own) * 0.5,
            W_RIVERBOAT => bob = (t * 1.2 + own).sin() * z,
            W_ALTAR => {
                self.smoke_from(x, y, sx, sy - 42.0 * z, 0.6, SMOKE_FIRE);
                shine(c, 0.0, 38.0, 90.0 * flick, 0xff9040ff);
            }
            W_CENSER => {
                self.smoke_from(x, y, sx, sy - 36.0 * z, 0.5, SMOKE_FIRE);
                if lit {
                    shine(c, 0.0, 34.0, 80.0 * flick, 0xffa050ff);
                }
            }
            W_THERMO => self.smoke_from(x, y, sx + 2.0 * dir * z, sy - 28.0 * z, 0.35, SMOKE_TORCH),
            W_COFFEE => {
                self.smoke_from(x, y, sx, sy - 22.0 * z, 0.25, SMOKE_TORCH);
                shine(c, 0.0, 4.0, 70.0 * flick, 0xff8030ff);
            }
            _ => {}
        }
        if lit {
            match k {
                W_LAMPTREE => shine(c, 0.0, 44.0, 230.0 * flick, 0xffb050ff),
                W_RIVERBOAT => shine(c, 10.0, 12.0, 70.0, 0xffb050ff),
                W_ROMSTALL | 3 | W_THERMO | W_SPICES | W_GARLANDS | W_RUGS => {
                    shine(c, 6.0, 34.0, 90.0, 0xffb860ff)
                }
                _ => {}
            }
        }
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        if lean.abs() > 0.002 {
            c.sprite_lean(small, k, fw, fh, ax, ay, sx, sy, z, flip, lean);
        } else {
            c.sprite(small, k, fw, fh, ax, ay, sx, sy + bob, z, flip);
        }
    }

    /// A founded town's market place or landmark (`bake/towns.rs`).
    #[allow(clippy::too_many_arguments)]
    fn town_work(
        &self,
        c: &mut Canvas,
        k: usize,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        flip: u32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        if k >= bake::towns::N_TOWNS {
            return;
        }
        let Some(id) = self.sprites.towns else {
            self.sprites.towns_asked.set(true);
            return;
        };
        let (ax, ay) = bake::china::CHINA_GREAT_ANCHOR;
        let (fw, fh) = (bake::GREAT_FW, bake::GREAT_FH);
        c.sprite(id, k, fw, fh, ax, ay, sx, sy, z, flip);
        let own = (x * 7 + y * 13) as f32 * 0.37;
        let flick = 0.88 + 0.12 * (t * 8.0 + own).sin() * (t * 5.3 + own).cos();
        let dir = if flip == 1 { -1.0 } else { 1.0 };
        // where it shines after dark: across, up, how far, what colour
        let shine: &[(f32, f32, f32, u32)] = match k {
            0 => &[
                (-11.0, -4.0, 150.0, 0xff7040ff),
                (11.0, -4.0, 150.0, 0xff7040ff),
            ],
            1 => &[(0.0, 4.0, 130.0, 0xffb060ff)],
            2 => &[
                (-46.0, -2.0, 90.0, 0xffb050ff),
                (46.0, -2.0, 90.0, 0xffb050ff),
            ],
            3 => &[(0.0, 8.0, 120.0, 0xffa850ff)],
            4 => &[(0.0, 8.0, 150.0, 0xffc070ff)],
            5 => &[
                (0.0, 26.0, 190.0, 0xffa050ff),
                (0.0, 60.0, 160.0, 0xffa050ff),
            ],
            // (its fire; the smoke is there by day as well)
            6 => &[(15.0, 55.0, 380.0, 0xffa040ff)],
            7 => &[(33.0, 7.0, 120.0, 0xffb050ff)],
            8 => &[(0.0, 82.0, 420.0, 0xffc860ff)],
            11 => &[(28.0, 72.0, 120.0, 0xffc870ff)],
            // (something at the bottom of it has a little light)
            17 => &[
                (0.0, 40.0, 150.0, 0xffc870ff),
                (30.0, 30.0, 70.0, 0xff7040ff),
            ],
            16 => &[
                (-14.0, 30.0, 120.0, 0xffc870ff),
                (20.0, 34.0, 120.0, 0xb8a0f0ff),
            ],
            15 => &[(-10.0, 0.0, 70.0, 0xffc870ff)],
            14 => &[(0.0, 30.0, 110.0, 0xffc870ff)],
            13 => &[
                (-14.0, 58.0, 130.0, 0xa8d0ffff),
                (-34.0, 70.0, 130.0, 0xa8d0ffff),
                (-52.0, 48.0, 130.0, 0xa8d0ffff),
            ],
            12 => &[(0.0, 4.0, 90.0, 0xffe090ff)],
            10 => &[
                (0.0, 14.0, 130.0, 0x90e0b0ff),
                (38.0, -4.0, 130.0, 0x90e0b0ff),
            ],
            _ => &[(0.0, 10.0, 120.0, 0xffb860ff)],
        };
        if k == 6 {
            self.smoke_from(x, y, sx + 15.0 * dir * z, sy - 60.0 * z, 0.5, SMOKE_FIRE);
        }
        if k == 0 {
            // (the kettle)
            self.smoke_from(x, y, sx + 4.0 * z, sy - 8.0 * z, 0.25, SMOKE_TORCH);
        }
        if !self.lamps_lit() {
            return;
        }
        for &(dx, up, reach, col) in shine {
            let (gx, gy) = (sx + dx * dir * z, sy - up * z);
            c.outline(0, 0.0);
            c.alpha(0.45);
            c.glow(gx, gy, (reach * 0.14).min(34.0) * flick * z, col);
            c.alpha(1.0);
            c.outline(INK, self.pix.max(z));
            lights.push((gx, gy, reach * flick, col));
        }
    }

    /// The wind in something light, this moment.
    pub(super) fn breeze(&self, x: i32, y: i32, t: f32, own: f32) -> f32 {
        let gust = 0.6 * (t * 1.4 + own).sin() + 0.4 * (t * 2.6 + own * 1.7).sin();
        (self.wind() + 0.02) * (0.35 + 0.65 * (gust * 0.5 + 0.5)) + self.spring(x, y, t)
    }
}
