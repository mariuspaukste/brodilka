//! What the build studio (`game/studio.rs`) draws: the things it sets down
//! that are its own (`O_PROP`, `O_ART`), the marks it lays over the view to
//! show what will be done and where, and the catalogue's pictures.
use super::*;
use crate::game::studio::{Act, Drag, Tool, Way};
use crate::world::plan::ART_FLAT;

/// what is about to be done can be, and cannot
const YES: u32 = 0xffe9a0ff;
const NO: u32 = 0xff5a40ff;

/// Does a baked picture bend in the wind?
fn grows(k: usize) -> bool {
    matches!(k,
        bake::P_OAK..=14
        | bake::P_BIRCH..=103
        | bake::P_PALM..=121
        | bake::P_SPRING..=170
        | bake::P_ROYALPALM..=203
        | bake::P_MOONFLOWER..=216
        | bake::P_FERN)
}

impl Game {
    /// One of China's pictures (`bake/china.rs`), from its small sheet or its
    /// great.
    #[allow(clippy::too_many_arguments)]
    fn china_prop(
        &self,
        c: &mut Canvas,
        mut k: usize,
        sheet: u8,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        flip: u32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        use bake::china::*;
        let Some((small, great)) = self.sprites.china else {
            self.ask_sheet(0);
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
        if sheet == crate::world::china::SHEET_GREAT {
            let bob = if matches!(k, G_JUNK | G_CARRACK) {
                (t * 0.9 + own).sin() * 1.5 * z
            } else {
                0.0
            };
            match k {
                G_KILN => {
                    let f = 0.85 + 0.15 * (t * 7.0 + own).sin();
                    shine(c, 60.0, -18.0, 170.0 * f, 0xff8030ff);
                    self.smoke_from(x, y, sx - 62.0 * dir * z, sy - 74.0 * z, 1.2, SMOKE_FORGE);
                }
                G_CARRACK if lit => shine(c, -78.0, 30.0, 120.0, 0xffc060ff),
                G_JUNK if lit => shine(c, -78.0, 20.0, 110.0, 0xff8040ff),
                G_PAIFANG if lit => shine(c, 0.0, 50.0, 60.0, 0x80482aff),
                G_PAVILION if lit => shine(c, 0.0, 30.0, 130.0, 0xffb060ff),
                _ => {}
            }
            let (ax, ay) = CHINA_GREAT_ANCHOR;
            c.sprite(
                great,
                k,
                bake::GREAT_FW,
                bake::GREAT_FH,
                ax,
                ay,
                sx,
                sy + bob,
                z,
                flip,
            );
            return;
        }
        let mut lean = 0.0;
        let mut bob = 0.0;
        match k {
            C_WHEEL => k += (t * 5.0 + own) as usize % 8,
            C_WILLOW..=C_MAPLE | C_BANNER | C_SILK..=13 => {
                let gust = 0.6 * (t * 1.4 + own).sin() + 0.4 * (t * 2.6 + own * 1.7).sin();
                lean = (self.wind() + 0.02) * (0.35 + 0.65 * (gust * 0.5 + 0.5))
                    + self.spring(x, y, t);
            }
            C_SAMPAN | C_LOTUS => bob = (t * 1.2 + own).sin() * z,
            C_DING => self.smoke_from(x, y, sx, sy - 34.0 * z, 0.3, SMOKE_FIRE),
            _ => {}
        }
        if lit {
            match k {
                C_SAMPAN => shine(c, 26.0, 8.0, 80.0, 0xff7a40ff),
                C_LANTERNS => shine(c, 0.0, 38.0, 150.0, 0xff6a38ff),
                C_STONELAMP => shine(c, 0.0, 26.0, 130.0, 0xffc070ff),
                _ => {}
            }
        }
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        if f32::abs(lean) > 0.002 {
            c.sprite_lean(small, k, fw, fh, ax, ay, sx, sy, z, flip, lean);
        } else {
            c.sprite(small, k, fw, fh, ax, ay, sx, sy + bob, z, flip);
        }
    }

    /// A picture of the wagon sheet (`bake/road.rs`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wagon(
        &self,
        c: &mut Canvas,
        id: u32,
        k: usize,
        sx: f32,
        sy: f32,
        z: f32,
        flip: u32,
    ) {
        let (ax, ay) = bake::road::ROAD_ANCHOR;
        c.sprite(
            id,
            k,
            bake::GREAT_FW,
            bake::GREAT_FH,
            ax,
            ay,
            sx,
            sy,
            z,
            flip,
        );
    }

    /// A sampan or a junk under way: bow to where it goes, and its wake.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn goods_boat(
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
        use crate::world::china::{SHEET_CHINA, SHEET_GREAT};
        if k >> 8 == 2 {
            if let Some(id) = self.sprites.road {
                // (four steps of its walk; at a stand, all feet down)
                let step = if e.path.is_empty() {
                    0
                } else {
                    (e.anim.walk * 0.9) as usize % 4
                };
                let step = step + (k & 255);
                self.wagon(c, id, step, sx, sy, z, (e.anim.face < 0.0) as u32);
                if self.lamps_lit() {
                    let dir = if e.anim.face < 0.0 { -1.0 } else { 1.0 };
                    lights.push((sx + 14.0 * dir * z, sy - 30.0 * z, 120.0, 0xffc060ff));
                }
            }
            return;
        }
        // one of the props (`game/feast.rs`): a raft, a garland and its lamps
        if matches!(k >> 8, 5 | 7) {
            let k = if k >> 8 == 7 { 512 } else { 256 } + (k & 255);
            self.fair_prop(c, k, e, sx, sy, z, t, lights);
            return;
        }
        // a dancer, in the figure that the music has come to
        if matches!(k >> 8, 4 | 6) {
            // (nobody, while they change)
            if k & 255 == 255 {
                return;
            }
            if let Some(id) = self.sprites.revue[if k >> 8 == 6 { 2 } else { (k & 255) / 128 }] {
                // the dance of the house; then what the temples' dancers
                // are asked for: slow as a river, quick as a thief, and a
                // peacock, who stops to be looked at (`shows/patron.rs`)
                const DANCE: [(f32, [u8; 16]); 5] = [
                    (3.2, [0, 1, 2, 3, 0, 1, 2, 3, 5, 4, 7, 6, 5, 4, 7, 6]),
                    (2.0, [0, 0, 1, 1, 2, 2, 3, 3, 7, 7, 6, 6, 5, 5, 4, 4]),
                    (4.4, [4, 5, 4, 5, 0, 1, 0, 1, 6, 7, 6, 7, 2, 3, 2, 3]),
                    (2.6, [6, 6, 7, 7, 6, 6, 7, 7, 0, 1, 2, 3, 3, 2, 1, 0]),
                    // the fourth's own: a hand, a turn, under, and up
                    (3.2, [0, 1, 0, 1, 2, 3, 2, 3, 4, 4, 5, 5, 6, 6, 6, 7]),
                ];
                let (fast, steps) = DANCE[(k >> 4 & 7) % DANCE.len()];
                let f = steps[(t * fast) as usize % 16] as usize;
                let (ax, ay) = bake::PROP_ANCHOR;
                let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
                // (the fourth goes up, on the last beat; her grandmother less)
                let beat = (t * fast) % 16.0;
                let up = match k & 15 {
                    n @ (6 | 7) if k >> 8 == 6 && beat > 12.0 => {
                        let high = if n == 6 { 17.0 } else { 5.0 };
                        ((beat - 12.0) / 4.0 * std::f32::consts::PI).sin() * high * z
                    }
                    _ => 0.0,
                };
                let k = (k & 15) * bake::revue::FIGURES + f;
                c.sprite(
                    id,
                    k,
                    fw,
                    fh,
                    ax,
                    ay,
                    sx,
                    sy - up,
                    z,
                    (e.anim.face < 0.0) as u32,
                );
            }
            return;
        }
        let sheet = if k >> 8 == 3 {
            crate::world::warm::SHEET_WARM
        } else if k >> 8 != 0 {
            SHEET_GREAT
        } else {
            SHEET_CHINA
        };
        let flip = (e.anim.face < 0.0) as u32;
        c.outline(0, 0.0);
        if !e.path.is_empty() && (k >> 8 != 3 || k & 255 >= bake::warm::W_GREAT) {
            let long = if sheet == SHEET_CHINA { 34.0 } else { 95.0 };
            c.fill(0xd8e8ff16);
            let f = (t * 0.6 + e.id as f32 * 0.3).fract();
            for g in [f, (f + 0.5).fract()] {
                c.alpha(1.0 - g);
                c.ell(
                    sx,
                    sy + 3.0 * z,
                    long * (0.8 + 0.4 * g) * z,
                    long * (0.3 + 0.2 * g) * z,
                );
            }
            c.alpha(1.0);
        }
        c.outline(INK, self.pix.max(z));
        // (its own bob: of the boat, not of the tile it is over)
        let own = (e.id % 97) as i32;
        if k >> 8 == 3 {
            return self.warm_prop(c, k & 255, own, 0, sx, sy, flip, z, t, lights);
        }
        self.china_prop(c, k & 255, sheet, own, 0, sx, sy, flip, z, t, lights);
    }

    /// Something is to be drawn whose sheet has not been baked: have it done
    /// (China's, the warm lands', Nyanza's).
    pub(super) fn ask_sheet(&self, n: usize) {
        let mut a = self.sprites.sheet_asked.get();
        a[n] = true;
        self.sprites.sheet_asked.set(a);
    }

    /// Baked picture `k`, set down as itself.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn planned_prop(
        &self,
        c: &mut Canvas,
        k: usize,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let Some(pid) = self.sprites.props else {
            return;
        };
        let flip = (style & FACE_S != 0) as u32;
        if style & crate::world::nyanza::SHEET_WILD != 0 {
            if let Some(g) = (k & 255).checked_sub(crate::world::nyanza::GREAT_WILD as usize) {
                self.march_great(g, (x, y), sx, sy, z, lights);
            }
            return self.wild_prop(c, k & 255, x, y, sx, sy, flip, z, t);
        }
        // China's things are on sheets of their own
        if style & 3 == crate::world::warm::SHEET_WARM {
            return self.warm_prop(c, k & 255, x, y, sx, sy, flip, z, t, lights);
        }
        if style & 3 != 0 {
            return self.china_prop(c, k & 255, style & 3, x, y, sx, sy, flip, z, t, lights);
        }
        // the lamps are lit with the rest at dusk
        let lit = self.lamps_lit();
        let mut k = k + if style & PAGE_THREE != 0 {
            512
        } else if style & PAGE_TWO != 0 {
            256
        } else {
            0
        };
        let mut glow = |c: &mut Canvas, gy: f32, col: u32| {
            c.outline(0, 0.0);
            c.alpha(0.5);
            c.glow(sx, sy - gy * z, 20.0 * z, col);
            c.alpha(1.0);
            c.outline(INK, self.pix.max(z));
            lights.push((sx, sy - gy * z, 150.0, col));
        };
        match k {
            bake::P_LANTERN if lit => glow(c, 28.0, 0xff7040ff),
            bake::P_VLAMP if lit => glow(c, 33.0, 0xffb060ff),
            bake::P_LAMP if lit => {
                k += ((t * 9.0) as usize + (x * 3 + y) as usize) % 4;
                glow(c, 31.0, 0xffa050ff);
            }
            _ if k == bake::P_MOON + 7 => glow(c, 60.0, 0xa8c4ffff),
            _ if k == bake::P_MOON + 8 => glow(c, 62.0, 0x90b0e0ff),
            bake::P_JALI if x % 2 == 0 => glow(c, 34.0, 0xffb060ff),
            bake::P_STAGE if x % 2 == 0 => glow(c, 14.0, 0xffb868ff),
            // what shines of itself, by day faintly
            bake::P_ELFLAMP => glow(c, 40.0, if lit { 0x9ce8dcff } else { 0x3a5a56ff }),
            bake::P_MOONARCH if lit => glow(c, 70.0, 0x6484b0ff),
            bake::P_SWANLADY if lit => glow(c, 56.0, 0x3c4c60ff),
            bake::P_STARWHEEL => {
                k += (t * 3.0) as usize % 8;
                glow(c, 46.0, if lit { 0xffc860ff } else { 0x6a5020ff });
            }
            bake::P_LANTERN => k = bake::P_LANTERN_OUT,
            bake::P_VLAMP => k = bake::P_VLAMP_OUT,
            bake::P_LAMP => k = bake::P_LAMP_OUT,
            // Skarvik's: a pot on the boil, the light on the cliff, a whale
            _ if (bake::P_SKAR..bake::P_SKAR + bake::N_SKAR).contains(&k) => {
                if self.skar_prop(c, k - bake::P_SKAR, x, y, sx, sy, flip, z, t, lights) {
                    return;
                }
            }
            // a boat that has not come in
            _ if (bake::P_LOST + 1..bake::P_LOST + bake::N_LOST).contains(&k) => {
                self.lost_boat(c, k, sx, sy, z, t, lights);
                return;
            }
            // the witches': a pot, eyes in a skull (`render/witches.rs`)
            _ if (bake::P_WITCH..bake::P_WITCH + bake::N_WITCH).contains(&k) => {
                self.witch_prop(c, k - bake::P_WITCH, x, y, sx, sy, z, t, lights);
            }
            // the Bonemarch's fires, and its stone (`render/march.rs`)
            _ if (bake::P_MARCH..bake::P_MARCH + bake::N_MARCH).contains(&k) => {
                if self.march_prop(c, k - bake::P_MARCH, (x, y), sx, sy, z, t, lights) {
                    return;
                }
            }
            // Hrimland's: a fire-basket, a long fire, steam (`render/norse.rs`)
            _ if (bake::P_NORSE..bake::P_NORSE + bake::N_NORSE).contains(&k) => {
                if self.norse_prop(c, k - bake::P_NORSE, x, y, sx, sy, z, t, lights) {
                    return;
                }
            }
            _ => {}
        }
        // (one stage, however many tiles of it)
        if matches!(
            k,
            bake::P_STAGE | bake::P_CURTAIN | bake::P_DAIS | bake::P_JALI
        ) || [6, 7, 12].contains(&k.wrapping_sub(bake::P_MOON))
        {
            c.outline(0, 0.0);
        }
        // smaller lights, breathing slowly, each in its own time
        let small = match k {
            _ if k == bake::P_MOONFLOWER || k == bake::P_MOONFLOWER + 1 => {
                Some((12.0, 60.0, 0x5c74b0ff))
            }
            bake::P_LIGHTWHALE => Some((20.0, 240.0, 0x88c8f8ff)),
            _ if k == bake::P_MOON + 10 => Some((6.0, 90.0, 0x90c0ffff)),
            _ if k == bake::P_CLAM + 1 => Some((12.0, 70.0, 0xd8d0f8ff)),
            bake::P_MOONWATER => Some((2.0, 150.0, 0xb8ccf8ff)),
            bake::P_WATERLILY => Some((4.0, 45.0, 0xa8b8f0ff)),
            _ if k == bake::P_SPIRE => Some((26.0, 90.0, 0x48d8c8ff)),
            _ if k == bake::P_SPIRE + 1 => Some((22.0, 80.0, 0xf078a8ff)),
            _ if k == bake::P_SPIRE + 2 => Some((24.0, 85.0, 0xf8b048ff)),
            bake::P_GLASSTREE => Some((44.0, 120.0, 0xb0b0f0ff)),
            _ => None,
        };
        if let (Some((up, reach, col)), true) = (small, lit) {
            let own = (x * 5 + y * 11) as f32;
            let k = 0.75 + 0.25 * (t * 1.1 + own).sin();
            c.outline(0, 0.0);
            c.alpha(0.4 * k);
            c.glow(sx, sy - up * z, reach * 0.3 * z, col);
            c.alpha(1.0);
            c.outline(INK, self.pix.max(z));
            lights.push((sx, sy - up * z, reach, super::shade(col, k)));
        }
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        let lean = if grows(k) {
            let ph = (x * 7 + y * 13) as f32 * 0.37;
            let gust = 0.6 * (t * 1.6 + ph).sin() + 0.4 * (t * 2.9 + ph * 1.7).sin();
            self.wind() * (0.35 + 0.65 * (gust * 0.5 + 0.5)) * if gust < 0.0 { 0.6 } else { 1.0 }
                + self.spring(x, y, t)
        } else {
            0.0
        };
        if lean.abs() > 0.002 {
            c.sprite_lean(pid, k, fw, fh, ax, ay, sx, sy, z, flip, lean);
        } else {
            c.sprite(pid, k, fw, fh, ax, ay, sx, sy, z, flip);
        }
    }

    /// A picture drawn in the studio, moving if it has frames to.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn planned_art(
        &self,
        c: &mut Canvas,
        id: u8,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        style: u8,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let st = &self.studio;
        let (Some(pid), Some(k)) = (st.art_id, st.arts.iter().position(|a| a.id == id)) else {
            return;
        };
        let a = &st.arts[k];
        let flat = a.kind == ART_FLAT;
        // (two flames side by side do not flicker as one; water does)
        let own = if flat { 0 } else { (x * 7 + y * 13) as usize };
        let f = ((t * a.fps as f32) as usize + own) % a.frames;
        let Some(&(ox, oy)) = st.art_at.get(k).and_then(|v| v.get(f)) else {
            return;
        };
        let ay = if flat {
            a.h as f32 / 2.0
        } else {
            (a.h - a.foot) as f32
        };
        if let Some(col) = st.art_glow.get(k).copied().flatten() {
            let up = if flat { 0.0 } else { ay * 0.6 };
            c.outline(0, 0.0);
            c.alpha(0.35);
            c.glow(sx, sy - up * z, a.w.max(16) as f32 * 0.9 * z, col);
            c.alpha(1.0);
            c.outline(INK, self.pix.max(z));
            lights.push((sx, sy - up * z, 130.0, col));
        }
        c.sprite_src(
            pid,
            ox,
            oy,
            a.w,
            a.h,
            a.w as f32 / 2.0,
            ay,
            sx,
            sy,
            z,
            (style & FACE_S != 0) as u32,
        );
    }

    /// The dens set down, shown while the studio is open: whose, how many,
    /// and how far they roam.
    fn den_marks(&self, c: &mut Canvas, z: f32) {
        const DEN: u32 = 0xe07040ff;
        for (f, sp) in self.studio.den_list().zip(self.studio.den_spawners(self)) {
            if !self.seen(f.x, f.y) {
                continue;
            }
            self.outline_tiles(c, (f.x, f.y, f.x, f.y), DEN, 0.35);
            let r = (
                (f.x - sp.r).max(0),
                (f.y - sp.r).max(0),
                (f.x + sp.r).min(W - 1),
                (f.y + sp.r).min(H - 1),
            );
            self.outline_tiles(c, r, with_a(DEN, 0.5), 0.0);
            let (sx, sy) = self.scr_h(f.x as f32, f.y as f32, self.map.surface(f.x, f.y));
            let s = format!("{} x{}", MONS[sp.mon].name, sp.max);
            c.fill(0xffffffff);
            c.text(sx, sy - 14.0 * z, 11.0 * z, 0, &s, 0x000000ff);
        }
    }

    /// The outline of tiles x0..=x1, y0..=y1, along the ground.
    fn outline_tiles(&self, c: &mut Canvas, r: (i32, i32, i32, i32), col: u32, fill: f32) {
        let z = self.zoom;
        let up = |x: i32, y: i32| match self.floor_view() {
            Some((b, f)) if self.map.building_at(x, y) == Some(b) => f as f32 * STOREY,
            _ => 0.0,
        };
        // (each corner at its own tile's height, so it lies on a slope)
        let p = |x: i32, y: i32, cx: f32, cy: f32| {
            self.scr_h(
                x as f32 + cx,
                y as f32 + cy,
                self.map.surface(x, y) + up(x, y),
            )
        };
        let (x0, y0, x1, y1) = r;
        let q = [
            p(x0, y0, -0.5, -0.5),
            p(x1, y0, 0.5, -0.5),
            p(x1, y1, 0.5, 0.5),
            p(x0, y1, -0.5, 0.5),
            p(x0, y0, -0.5, -0.5),
        ];
        c.outline(0, 0.0);
        if fill > 0.0 {
            c.fill(with_a(col, fill));
            c.poly(&q[..4]);
        }
        c.stroke(with_a(0x000000ff, 0.6), 3.0 * self.pix.max(z * 0.7));
        c.poly_s(&q);
        c.stroke(col, 1.4 * self.pix.max(z * 0.7));
        c.poly_s(&q);
    }

    /// What a quest has laid down to be found: a glint in the grass.
    pub(super) fn quest_glints(&self, c: &mut Canvas, z: f32, t: f32) {
        const GOLD: u32 = 0xffe08aff;
        for (x, y) in self.tales.lying() {
            if !self.seen(x, y) {
                continue;
            }
            let (sx, sy) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
            let k = (t * 2.2 + (x * 3 + y) as f32).sin() * 0.5 + 0.5;
            c.outline(0, 0.0);
            c.alpha(0.25 + 0.35 * k);
            c.glow(sx, sy - 3.0 * z, 20.0 * z, GOLD);
            c.alpha(1.0);
            // a star of four points, turning in its light
            let r = (2.5 + 4.0 * k) * z;
            let w = 1.1 * self.pix.max(z);
            let y0 = sy - 4.0 * z;
            c.fill(GOLD);
            c.poly(&[(sx, y0 - r), (sx + w, y0), (sx, y0 + r), (sx - w, y0)]);
            c.poly(&[(sx - r, y0), (sx, y0 - w), (sx + r, y0), (sx, y0 + w)]);
        }
    }

    /// The names of those who have been given one, over their heads.
    fn name_marks(&self, c: &mut Canvas, z: f32) {
        for (n, ..) in self.people() {
            let Some(e) = self.ents.iter().find(|e| e.name == n && !e.dead) else {
                continue;
            };
            let (x, y) = e.tile();
            if self.seen(x, y) {
                let (sx, sy) = self.scr_h(e.x, e.y, e.anim.vz);
                c.fill(0xffe8b0ff);
                c.text(sx, sy - 46.0 * z, 11.0 * z, 0, &n, 0x000000ff);
            }
        }
    }

    /// What the studio lays over the view.
    pub(super) fn studio_overlay(&self, c: &mut Canvas, z: f32, t: f32) {
        self.den_marks(c, z);
        self.name_marks(c, z);
        let st = &self.studio;
        let at = match (st.drag, st.hover) {
            (Some(d), _) => d,
            (None, Some(h)) => Drag {
                from: h,
                at: h,
                ..Drag::default()
            },
            _ => return,
        };
        let r = (
            at.from.0.min(at.at.0),
            at.from.1.min(at.at.1),
            at.from.0.max(at.at.0),
            at.from.1.max(at.at.1),
        );
        let one = (at.at.0, at.at.1, at.at.0, at.at.1);
        let yes = |ok: bool| if ok { YES } else { NO };
        let size = |c: &mut Canvas| {
            let (sx, sy) = self.scr_h(
                (r.0 + r.2) as f32 / 2.0,
                (r.1 + r.3) as f32 / 2.0,
                self.map.surface(r.0, r.1),
            );
            c.fill(0xffffffff);
            let s = format!("{} x {}", r.2 - r.0 + 1, r.3 - r.1 + 1);
            c.text(sx, sy, 12.0 * z, 0, &s, 0x000000ff);
        };
        match st.tool {
            Tool::Look => return,
            Tool::Move => {
                let (a, b) = (at.from, at.at);
                self.outline_tiles(c, (a.0, a.1, a.0, a.1), YES, 0.1);
                if at.moved {
                    let p = |t: (i32, i32)| {
                        self.scr_h(t.0 as f32, t.1 as f32, self.map.surface(t.0, t.1))
                    };
                    let (p, q) = (p(a), p(b));
                    c.stroke(YES, 1.6 * self.pix.max(z * 0.7));
                    c.line(p.0, p.1, q.0, q.1);
                    self.outline_tiles(c, one, YES, 0.25);
                }
                return;
            }
            Tool::Paste => {
                if let (Some((x, y)), Some(cl)) = (self.clip_corner(at.at), &st.clip) {
                    let ok = self.clip_room(at.at).is_ok();
                    self.outline_tiles(c, (x, y, x + cl.w - 1, y + cl.h - 1), yes(ok), 0.15);
                }
                return;
            }
            _ => {}
        }
        match (st.way(), st.act()) {
            (Way::Rect, a) => {
                let house = st.tool == Tool::Item && matches!(a, Some(Act::House(_)));
                let quarter = st.tool == Tool::Item && matches!(a, Some(Act::Quarter(_)));
                let ok = !at.moved
                    || (!house || self.house_room(r).is_ok())
                        && (!quarter || self.quarter_room(r).is_ok());
                self.outline_tiles(c, r, yes(ok), if at.moved { 0.22 } else { 0.0 });
                if at.moved {
                    size(c);
                }
            }
            (Way::Line, _) => {
                for (x, y) in self.line_tiles(at.from, at.at) {
                    self.outline_tiles(c, (x, y, x, y), YES, 0.25);
                }
            }
            (Way::Brush, _) => {
                for (x, y) in st.brush(at.at.0, at.at.1) {
                    self.outline_tiles(c, (x, y, x, y), YES, 0.0);
                }
            }
            (Way::One, Some(Act::Shop(_))) if st.tool == Tool::Item => {
                let (x, y) = at.at;
                let r = (x - 4, y - 5, x + 3, y);
                self.outline_tiles(c, r, yes(self.house_room(r).is_ok()), 0.2);
                self.outline_tiles(c, one, YES, 0.4);
            }
            (Way::One, a) => {
                self.outline_tiles(c, one, YES, 0.15);
                // the thing itself, faintly, where it would stand
                if let (Tool::Item, Some(a @ Act::Thing { .. })) = (st.tool, a) {
                    let (x, y) = at.at;
                    let up = match self.floor_view() {
                        Some((b, f)) if self.map.building_at(x, y) == Some(b) => f,
                        _ => 0,
                    };
                    let h = self.map.surface(x, y) + up as f32 * STOREY;
                    let (sx, sy) = self.scr_h(x as f32, y as f32, h);
                    c.alpha(0.65);
                    self.act_drawn(c, a, x, y, sx, sy, st.turned, z, t);
                    c.alpha(1.0);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn act_drawn(
        &self,
        c: &mut Canvas,
        a: Act,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        turned: bool,
        z: f32,
        t: f32,
    ) {
        let (o, style, res) = match a {
            Act::Thing { o, style, res, .. } => (o, style, res),
            Act::Line { o, style } => (o, style, 0),
            Act::Sign => (O_SIGN, 0, 0),
            _ => return,
        };
        let style = if turned { style | FACE_S } else { style };
        let mut lights = vec![];
        c.outline(INK, self.pix.max(z));
        match o {
            O_PROP | O_PROP_SOFT => {
                self.planned_prop(c, res as usize, x, y, sx, sy, style, z, t, &mut lights)
            }
            O_ART | O_ART_SOFT => self.planned_art(c, res, x, y, sx, sy, style, z, t, &mut lights),
            _ => self.object(c, o, x, y, sx, sy, 0, style, z, t, &mut lights),
        }
        c.outline(0, 0.0);
    }

    /// Item `n` of the catalogue drawn for its picture, its feet at
    /// (80, 140), into `Studio::thumb`.
    pub fn studio_thumb(&mut self, n: usize) {
        let mut c = std::mem::take(&mut self.studio.thumb);
        c.clear();
        c.ink = 1.0;
        let saved = (self.zoom, self.pix, self.camx, self.camy, self.w, self.h);
        // a view with the middle tile's feet there
        let (x, y) = self.ents[0].tile();
        (self.zoom, self.pix, self.w, self.h) = (1.0, 1.0, 0.0, 0.0);
        self.camx = (x - y) as f32 * 32.0 - 80.0;
        self.camy = (x + y) as f32 * 16.0 - self.map.surface(x, y) * LH - 140.0;
        // (as in late summer, when the fields and the vines have most to show)
        let hour = self.time;
        for _ in 0..400 {
            if self.sim.date(crate::sim::Sim::day(self.time)).1 == 8 {
                break;
            }
            self.time += crate::sim::DAY;
        }
        if let Some(t) = crate::game::studio::catalog().get(n) {
            self.picture(&mut c, t.act, x, y);
        }
        self.time = hour;
        (self.zoom, self.pix, self.camx, self.camy, self.w, self.h) = saved;
        self.studio.thumb = c;
    }

    fn picture(&self, c: &mut Canvas, a: Act, x: i32, y: i32) {
        let (sx, sy) = (80.0, 140.0);
        let tile = |dx: f32, dy: f32, h: f32| {
            let (px, py) = (sx + (dx - dy) * 32.0, sy + (dx + dy) * 16.0 - h);
            [
                (px, py - 16.0),
                (px + 32.0, py),
                (px, py + 16.0),
                (px - 32.0, py),
            ]
        };
        match a {
            Act::Ground(t) => {
                for (dx, dy) in [(-1.0, -1.0), (0.0, -1.0), (-1.0, 0.0), (0.0, 0.0)] {
                    self.pat(c, self.ground_tex(x, y, t), 0.0);
                    c.poly(&tile(dx, dy, 0.0));
                }
            }
            Act::Level(_) | Act::Flat | Act::Slope => {
                let h = match a {
                    Act::Level(1) => 20.0,
                    Act::Level(_) => -8.0,
                    _ => 0.0,
                };
                let q = tile(0.0, 0.0, h);
                self.pat(c, TEX_GRASS, 0.0);
                c.poly(&tile(-1.0, 0.0, 0.0));
                c.poly(&tile(0.0, -1.0, 0.0));
                c.fill(0x5a4630ff);
                if h > 0.0 {
                    c.poly(&[q[3], q[2], (q[2].0, q[2].1 + h), (q[3].0, q[3].1 + h)]);
                    c.poly(&[q[2], q[1], (q[1].0, q[1].1 + h), (q[2].0, q[2].1 + h)]);
                }
                c.fill(match a {
                    Act::Flat => 0xb8c878ff,
                    Act::Level(-1) => 0x4a6a30ff,
                    _ => 0x8ab050ff,
                });
                if a == Act::Slope {
                    c.poly(&[(q[0].0, q[0].1 - 20.0), (q[1].0, q[1].1 - 20.0), q[2], q[3]]);
                } else {
                    c.poly(&q);
                }
            }
            Act::House(style) => self.little_house(c, style, 1),
            Act::Storey(up) => self.little_house(c, 3, if up { 2 } else { 1 }),
            Act::Shop(_) => self.little_house(c, self.studio.shop, 1),
            Act::Quarter(k) => {
                // four of its houses about a crossing
                let q = &crate::game::studio::QUARTERS[k];
                for (j, (dx, dy)) in [(0.0, -46.0), (-42.0, -22.0), (42.0, -22.0), (0.0, 0.0)]
                    .into_iter()
                    .enumerate()
                {
                    let mut one = Canvas {
                        ink: c.ink,
                        ..Canvas::default()
                    };
                    self.little_house(&mut one, q.1[j % q.1.len()], 1 + (j == 0) as u8);
                    c.append_shifted(&one, dx, dy);
                }
            }
            Act::Raze => {
                self.little_house(c, 1, 1);
                c.stroke(0xe03020ff, 7.0);
                c.line(48.0, 80.0, 112.0, 150.0);
                c.line(112.0, 80.0, 48.0, 150.0);
            }
            Act::Door => {
                let Some(pid) = self.sprites.props else {
                    return;
                };
                let (ax, ay) = bake::PROP_ANCHOR;
                let (w, h) = (bake::PROP_FW, bake::PROP_FH);
                c.sprite(pid, bake::P_DOOR, w, h, ax, ay, sx, sy, 1.0, 1);
            }
            Act::Furnish(k) => {
                let o = [
                    O_NONE,
                    O_TABLE,
                    O_BED,
                    O_BIGBED,
                    O_BARREL,
                    O_FIREPLACE,
                    O_FORGE,
                    O_ANKH,
                    O_SHELF,
                    O_COFFIN,
                    O_RACK,
                    O_THRONE,
                    O_CAULDRON,
                    O_TUB,
                ][k.min(R_LAST) as usize];
                if o == O_NONE {
                    self.pat(c, TEX_FLOOR, 0.0);
                    c.poly(&tile(0.0, 0.0, 0.0));
                } else {
                    let a = Act::Thing {
                        o,
                        style: 0,
                        res: 0,
                        turn: false,
                        strew: false,
                        water: false,
                    };
                    self.act_drawn(c, a, x, y, sx, sy, false, 1.0, 0.0);
                }
            }
            Act::Rug(pal) => {
                let r = crate::world::Rug {
                    b: 0,
                    fl: 0,
                    x0: x - 1,
                    y0: y - 1,
                    x1: x + 1,
                    y1: y + 1,
                    pal,
                };
                let all = (-1e6, -1e6, 1e6, 1e6);
                self.house_rug(c, &r, all, self.map.surface(x, y) * LH, 1.0);
            }
            Act::Name => {
                c.fill(0xf0e0b0ff);
                c.outline(INK, 2.0);
                c.poly(&[(50.0, 96.0), (110.0, 90.0), (112.0, 130.0), (52.0, 136.0)]);
                c.outline(0, 0.0);
                c.fill(0xb03020ff);
                c.ell(80.0, 108.0, 6.0, 5.0);
                c.poly(&[(75.0, 110.0), (85.0, 110.0), (80.0, 124.0)]);
            }
            Act::Folk(_) | Act::Beast(_) => {}
            _ => self.act_drawn(c, a, x, y, sx, sy, false, 1.0, 0.0),
        }
    }

    /// A house in this style, no bigger than a picture of one.
    fn little_house(&self, c: &mut Canvas, style: u8, storeys: u8) {
        let (cx, cy) = (80.0, 140.0);
        let h = 30.0 * wall_h(style) * storeys as f32;
        let (w, d) = (38.0, 19.0);
        let tex = wall_tex(style);
        let (l, m, r) = ((cx - w, cy - d), (cx, cy), (cx + w, cy - d));
        let up = |p: (f32, f32), h: f32| (p.0, p.1 - h);
        c.outline(INK, 1.0);
        self.face_pat(c, tex, false);
        c.poly(&[l, m, up(m, h), up(l, h)]);
        self.face_pat(c, tex, true);
        c.poly(&[m, r, up(r, h), up(m, h)]);
        c.outline(0, 0.0);
        c.fill(0x00000050);
        c.poly(&[l, m, up(m, h), up(l, h)]);
        // the land's own colour over the stucco and the lacquer
        let (wash, roof) = match style {
            WALL_ELVEN => (0xc8d8e820, 0x6a8098ff),
            WALL_DWARF => (0x20242860, 0x3a3e46ff),
            WALL_GOTHIC => (0x14101860, 0x2a2c38ff),
            WALL_ABBEY => (0x00000020, 0x5a4a38ff),
            WALL_ROMAN => (0xd8a05070, 0xa84a28ff),
            WALL_MARBLE => (0xffffff20, 0xa84a28ff),
            WALL_CHINA => (0xffffff10, 0x4a5458ff),
            WALL_CHPALACE => (0xa8281890, 0xd89a28ff),
            WALL_JIANGNAN => (0xffffff10, 0x33383fff),
            WALL_MINNAN => (0xa8502850, 0xa4492cff),
            WALL_PAGODA => (0xa8401850, 0x3a5a4aff),
            WALL_HAVELI => (0xffffff10, 0xd8ccb0ff),
            WALL_PALACE | WALL_TEMPLE => (0xc0603030, 0xe8dcc8ff),
            WALL_MANDAPA => (0xa0846260, 0xa08462ff),
            WALL_MOONHALL => (0xb4c0e060, 0xb8c8ecff),
            WALL_BEEHIVE => (0xc0904860, 0xc89058ff),
            WALL_THATCH => (0xa8603860, 0xc8a458ff),
            WALL_SALT => (0xffffff30, 0xf0f4f8ff),
            WALL_REDROCK => (0xa8442870, 0xa04c30ff),
            WALL_LONGHOUSE => (0x5a3c2480, 0x5c7a40ff),
            WALL_RORBU => (0xa0382890, 0x5c7a40ff),
            WALL_HOWE => (0x40485060, 0x90a894ff),
            WALL_CROOK => (0x8c7c5470, 0x7c6e3eff),
            WALL_TOWERHOUSE => (0x9a643850, 0xb08a60ff),
            WALL_VILLA => (0xf0a87880, 0xb0502cff),
            WALL_SHOP => (0x58b0a880, 0xb0502cff),
            WALL_VTOWER => (0xe0c89070, 0x9a8a78ff),
            WALL_VPALACE => (0xffffff40, 0xd8a838ff),
            2 => (0x00000000, 0x5a4024ff),
            3 => (0x00000000, 0x7a5a30ff),
            0 => (0x00000050, 0x4a3a38ff),
            _ => (0x00000000, 0x6a3a2aff),
        };
        c.fill(wash);
        c.poly(&[l, m, r, up(r, h), up(m, h), up(l, h)]);
        // a door in its front, a window beside
        c.fill(0x2a180cff);
        let f = |k: f32, e: f32| (cx - w * k, cy - d * k - e);
        c.poly(&[f(0.4, 0.0), f(0.62, 0.0), f(0.62, 19.0), f(0.4, 19.0)]);
        c.fill(0xffd070ff);
        let g = |k: f32, e: f32| (cx + w * k, cy - d * k - e);
        for s in 0..storeys {
            let e = 10.0 + s as f32 * 30.0;
            c.poly(&[g(0.4, e), g(0.6, e), g(0.6, e + 9.0), g(0.4, e + 9.0)]);
        }
        let (bl, bm, br, bb) = (
            up((l.0 - 4.0, l.1), h),
            up((m.0, m.1 + 2.0), h),
            up((r.0 + 4.0, r.1), h),
            up((cx, cy - d * 2.0 - 2.0), h),
        );
        c.outline(INK, 1.0);
        if matches!(style, WALL_HAVELI | WALL_TOWERHOUSE | WALL_VTOWER) {
            c.fill(roof);
            return c.poly(&[bl, bm, br, bb]);
        }
        if matches!(
            style,
            WALL_PALACE | WALL_TEMPLE | WALL_VPALACE | WALL_MANDAPA | WALL_MOONHALL
        ) {
            c.fill(shade(roof, 0.8));
            c.poly(&[bl, bm, br, bb]);
            c.fill(roof);
            let tall = if style == WALL_TEMPLE { 26.0 } else { 15.0 };
            return c.ell(cx, cy - d - h - tall * 0.5, 17.0, tall);
        }
        let top = up(
            (cx, cy - d),
            h + if style == WALL_GOTHIC { 40.0 } else { 24.0 },
        );
        c.fill(shade(roof, 0.75));
        c.poly(&[bl, bm, top]);
        c.fill(roof);
        c.poly(&[bm, br, top]);
        c.outline(0, 0.0);
    }
}
