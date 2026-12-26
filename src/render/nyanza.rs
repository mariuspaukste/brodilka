//! Nyanza (`world/nyanza.rs`): its beasts, drawn from the wilds' sheet; its
//! thatch; its people; and the falls.
use super::*;
use crate::bake::wilds as art;
use crate::world::nyanza::{FALLS, GREAT_WILD};

/// how high the water comes down from, in pixels at zoom 1
const DROP: f32 = 168.0;

impl Game {
    /// One of the beasts, however it stands or goes. False while their sheet
    /// is not baked yet.
    pub(super) fn wild_beast(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32) -> bool {
        let Some(row) = self.wild_row(e) else {
            return false;
        };
        let Some((id, _)) = self.sprites.wilds else {
            self.ask_sheet(2);
            return true;
        };
        let kind = art::KINDS[row];
        let (behind, flip) = match e.anim.vdir {
            1..=3 => (false, 0),
            4 | 5 => (false, 1),
            0 => (true, 1),
            _ => (true, 0),
        };
        let bird = kind == "flamingo";
        let going = !e.path.is_empty();
        let step = (e.anim.walk / std::f32::consts::TAU * 4.0).rem_euclid(4.0) as usize % 4;
        let pose = if bird && e.anim.air > 0.05 {
            art::LYING + ((self.clock * 5.0 + e.id as f32) as usize % 2)
        } else if e.down_t > 0.0 || (!bird && self.wild_lies(e)) {
            art::LYING + behind as usize
        } else if going {
            step + if behind { 4 } else { 0 }
        } else if self.wild_grazes(e)
            && !matches!(
                kind,
                "crocodile" | "hippo" | "lion" | "lioness" | "bonehound"
            )
        {
            art::HEAD_DOWN + behind as usize
        } else if behind {
            4
        } else {
            0
        };
        let size = match kind {
            "giraffe" => 1.7,
            "tembo" => 1.42,
            "rhino" | "hippo" | "buffalo" => 1.25,
            "gorilla" | "marchbear" => 1.3,
            "mammoth" => 1.5,
            "mireape" => 1.45,
            _ => 1.2,
        } * (0.94 + 0.03 * (e.id % 5) as f32);
        let (tx, ty) = e.tile();
        let wet = self.map.tile(tx, ty) == T_WATER;
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        let a = e.anim.air;
        let lift = a * a * (3.0 - 2.0 * a) * 2.6 * LH * z;
        c.outline(0, 0.0);
        if wet && a <= 0.0 {
            // as much of it as is above the water, and the ring about it
            let cut = if kind == "crocodile" { 0.7 } else { 0.62 };
            let bob = (self.clock * 0.9 + e.id as f32).sin() * z;
            c.stroke(0xc8e0e850, self.pix.max(z));
            c.ell_s(sx, sy, 27.0 * size * z, 11.0 * size * z);
            let col = ((art::POSES * row + pose) % 16) as u32 * fw as u32;
            let line = ((art::POSES * row + pose) / 16) as u32 * fh as u32;
            let tall = (ay * cut + if kind == "crocodile" { 26.0 } else { 38.0 }) as usize;
            let down = if kind == "crocodile" { 3.0 } else { 11.0 };
            c.sprite_src(
                id,
                col,
                line,
                fw,
                tall,
                ax,
                ay,
                sx,
                sy + (down * size) * z + bob,
                z * size,
                flip,
            );
            return true;
        }
        c.fill(0x14100848);
        let r = if matches!(kind, "tembo" | "mammoth") {
            30.0
        } else if bird {
            8.0
        } else {
            19.0
        };
        c.ell(sx, sy + 1.0 * z, r * size * z, r * 0.42 * size * z);
        c.sprite(
            id,
            art::POSES * row + pose,
            fw,
            fh,
            ax,
            ay,
            sx,
            sy - lift,
            z * size,
            flip,
        );
        true
    }

    /// One of them that is dead.
    pub(super) fn wild_corpse(
        &self,
        c: &mut Canvas,
        row: usize,
        back: bool,
        sx: f32,
        sy: f32,
        z: f32,
    ) {
        let Some((id, _)) = self.sprites.wilds else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        c.outline(0, 0.0);
        c.fill(0x5c141050);
        c.ell(sx, sy, 20.0 * z, 9.0 * z);
        let k = art::POSES * row
            + if art::KINDS[row] == "flamingo" {
                art::HEAD_DOWN
            } else {
                art::LYING
            };
        c.sprite(
            id,
            k,
            bake::PROP_FW,
            bake::PROP_FH,
            ax,
            ay,
            sx,
            sy + 3.0 * z,
            z * 1.2,
            back as u32,
        );
    }

    /// Something that stands about in Nyanza.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wild_prop(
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
    ) {
        let Some((small, great)) = self.sprites.wilds else {
            self.ask_sheet(2);
            return;
        };
        let own = (x * 7 + y * 13) as f32 * 0.37;
        c.outline(0, 0.0);
        if k >= GREAT_WILD as usize {
            let k = k - GREAT_WILD as usize;
            let (ax, ay) = bake::china::CHINA_GREAT_ANCHOR;
            let (fw, fh) = (bake::GREAT_FW, bake::GREAT_FH);
            if k == art::VG_ACACIA || k == art::VG_ACACIA + 1 {
                let lean = self.breeze(x, y, t, own) * 0.25;
                c.sprite_lean(great, k, fw, fh, ax, ay, sx, sy, z * 0.92, flip, lean);
            } else {
                let big = match k {
                    art::VG_RIB | art::VG_RIB2 | art::VG_SITTER => 1.6,
                    art::VG_JAW | art::VG_KILN => 1.35,
                    _ => 1.12,
                };
                c.sprite(great, k, fw, fh, ax, ay, sx, sy, z * big, flip);
            }
            return;
        }
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        // a wall goes on to whatever of it is next, round a corner too
        if k == art::V_STONES {
            let on = |x: i32, y: i32| {
                let i = idx(x, y);
                self.map.o[i] == O_PROP
                    && self.map.style[i] & crate::world::nyanza::SHEET_WILD != 0
                    && self.map.res[i] as usize == art::V_STONES
            };
            // (one by itself is a stub of it)
            if !(on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1)) {
                c.sprite(small, k, fw, fh, ax, ay, sx, sy, z, flip);
                return;
            }
            // each way it goes on is half a tile of wall; if it goes on both
            // ways along a line, that is the whole of it
            let (x0, y0) = ((k % 16 * fw) as u32, (k / 16 * fh) as u32);
            let half = fw / 2;
            for (back, fore, flip) in [
                (on(x - 1, y), on(x + 1, y), 1),
                (on(x, y - 1), on(x, y + 1), 0),
            ] {
                let far = x0 + half as u32;
                match (back, fore) {
                    (true, true) => c.sprite(small, k, fw, fh, ax, ay, sx, sy, z, flip),
                    (true, _) => c.sprite_src(
                        small,
                        far,
                        y0,
                        half,
                        fh,
                        ax - half as f32,
                        ay,
                        sx,
                        sy,
                        z,
                        flip,
                    ),
                    (_, true) => c.sprite_src(small, x0, y0, half, fh, ax, ay, sx, sy, z, flip),
                    _ => {}
                }
            }
            return;
        }
        let bob = match k {
            art::V_DUGOUT => (t * 1.1 + own).sin() * z,
            _ => 0.0,
        };
        if matches!(k, art::V_REEDS | art::V_PAPYRUS | art::V_TALLGRASS) {
            let lean = self.breeze(x, y, t, own);
            c.sprite_lean(small, k, fw, fh, ax, ay, sx, sy, z, flip, lean);
        } else {
            c.sprite(small, k, fw, fh, ax, ay, sx, sy + bob, z, flip);
        }
    }

    /// A thatched house's roof: straw to a point, over the edge of the wall
    /// all round, tied in rings.
    pub(super) fn thatch_roof(&self, c: &mut Canvas, b: &Building, z: f32) -> bool {
        if b.style & 0x7f != WALL_THATCH {
            return false;
        }
        let ink = self.pix.max(z);
        let eave = STOREY_PX * z * wall_h(b.style) * b.storeys() as f32;
        let floor = self.map.level(b.x + 1, b.y + 1) as f32 * LH * z;
        // the edge of it follows the walls, its corners rounded off
        let (mx, my) = (
            b.x as f32 + (b.w - 1) as f32 / 2.0,
            b.y as f32 + (b.h - 1) as f32 / 2.0,
        );
        let (hw, hh) = (b.w as f32 / 2.0 + 0.5, b.h as f32 / 2.0 + 0.5);
        let tall = (b.w.min(b.h) as f32 * 11.5 + 14.0) * z;
        let at = |a: f32, f: f32| {
            let soft = |v: f32| v.signum() * v.abs().powf(0.46);
            let r = 1.0 - f.powf(0.9);
            let (p, q) = self.to_screen(mx + soft(a.cos()) * hw * r, my + soft(a.sin()) * hh * r);
            (p, q - floor - eave - tall * f + 4.0 * z * (1.0 - f))
        };
        let n = 40;
        let turn = |i: i32| i as f32 / n as f32 * std::f32::consts::TAU;
        let whole: Vec<(f32, f32)> = (0..n).map(|i| at(turn(i), 0.0)).collect();
        c.outline(INK, ink);
        c.fill(0x7c5c30ff);
        c.poly(&whole);
        // the far side first, and then the near
        let mut order: Vec<i32> = (0..n).collect();
        let depth = |i: &i32| (turn(*i) + 0.08).cos() + (turn(*i) + 0.08).sin();
        order.sort_by(|p, q| depth(p).total_cmp(&depth(q)));
        c.outline(0, 0.0);
        for &i in &order {
            let (a, d) = (turn(i), turn(i + 1));
            // (the sun is on the side toward +y)
            let k = 0.82 + 0.2 * (a - std::f32::consts::FRAC_PI_4 * 0.6).sin();
            let k = k * [0.965, 1.02, 1.0][i as usize % 3];
            c.fill(shade(0xc8a458ff, k));
            c.poly(&[at(a, 0.0), at(d, 0.0), at(d, 0.5), at(d, 1.0), at(a, 0.5)]);
        }
        let near = |u: f32| (u * 1.16 - 0.33) * std::f32::consts::PI;
        for i in 0..70 {
            let a = near(h2(b.x + i, b.y, 31));
            let f = h2(b.x + i, b.y, 32) * 0.86;
            let (p, q) = (at(a, f), at(a, f + 0.12));
            c.stroke(if i % 3 == 0 { 0xe8cc84a0 } else { 0x7c5c30a0 }, ink);
            c.line(p.0, p.1, q.0, q.1);
        }
        for (f, col, w) in [
            (0.3f32, 0x7c5c30ff_u32, 1.4f32),
            (0.62, 0x7c5c30ff, 1.4),
            (0.0, 0x5c4424ff, 2.2),
        ] {
            c.stroke(col, w * ink);
            let mut p = at(near(0.0), f);
            for i in 1..=24 {
                let q = at(near(i as f32 / 24.0), f);
                c.line(p.0, p.1, q.0, q.1);
                if f == 0.0 && i % 2 == 0 {
                    c.line(q.0, q.1, q.0, q.1 + 3.0 * z);
                }
                p = q;
            }
        }
        let (cx, cy) = at(0.0, 1.0);
        c.fill(0x7c5c30ff);
        c.ell(cx, cy, 5.0 * z, 4.0 * z);
        c.fill(0xb08c48ff);
        c.ell(cx - z, cy - 2.0 * z, 3.4 * z, 3.6 * z);
        true
    }

    /// The falls, a column of tiles at a time, with row `s`.
    pub(super) fn falls_row(&self, c: &mut Canvas, s: i32, z: f32, t: f32) {
        let (px, py) = self.ents[0].tile();
        let (x0, x1, y) = FALLS;
        if !self.map.in_nyanza(px, py) || s < x0 + y || s > x1 + y {
            return;
        }
        let x = s - y;
        let (ax, ay) = self.to_screen(x as f32 - 0.5, y as f32 - 0.5);
        let (bx, by) = self.to_screen(x as f32 + 0.5, y as f32 - 0.5);
        if bx < -80.0 || ax > self.w + 80.0 || by < -60.0 || ay - DROP * z > self.h {
            return;
        }
        c.outline(0, 0.0);
        let h = DROP * z;
        // (over an edge that is not quite even)
        let lip = |x: i32| (h2(x, 1, 5) * 12.0 - 6.0) * z;
        let (l, r) = (h + lip(x), h + lip(x + 1));
        c.fill(0x6ca4c4ff);
        c.poly(&[(ax, ay), (bx, by), (bx, by - r), (ax, ay - l)]);
        c.fill(0x9cccdcff);
        c.poly(&[
            (ax, ay - l * 0.8),
            (bx, by - r * 0.8),
            (bx, by - r),
            (ax, ay - l),
        ]);
        // the water itself, going down in ropes
        for j in 0..7 {
            let u = (j as f32 + 0.5) / 7.0;
            let fall = (t * (0.9 + 0.3 * h2(x, j, 7)) + h2(x, j, 8)).fract();
            let wide = (2.6 + 3.0 * h2(x, j, 9)) * z;
            let (sx, foot) = (ax + (bx - ax) * u, ay + (by - ay) * u);
            for q in 0..3 {
                let f = (fall + q as f32 / 3.0).fract();
                let top = foot - h * (1.0 - f * f);
                let long = (h * (0.1 + 0.3 * f)).min(foot - top);
                c.fill(with_a(
                    if (j + q) % 3 == 0 {
                        0xffffffff
                    } else {
                        0xd0ecf4ff
                    },
                    0.62,
                ));
                c.rect(sx - wide * 0.5, top, wide, long);
            }
        }
        // rock to either side of it, wet and dark
        if x == x0 || x == x1 {
            let (ex, foot) = if x == x0 { (ax, ay) } else { (bx, by) };
            for j in 0..16 {
                let u = j as f32 / 15.0;
                let r = (7.0 + 8.0 * h2(x, j, 12)) * z;
                c.fill([0x34343cff, 0x44444cff, 0x2c2c34ff][j as usize % 3]);
                c.ell(
                    ex + (h2(x, j, 13) - 0.5) * 9.0 * z,
                    foot - h * u,
                    r,
                    r * 1.3,
                );
            }
        }
        // where it lands
        for j in 0..5 {
            let u = (t * 0.8 + j as f32 / 5.0 + h2(x, j, 4)).fract();
            let sx = ax + (bx - ax) * h2(x, j, 6);
            c.fill(with_a(0xf4fcffff, 0.7 * (1.0 - u)));
            c.ell(
                sx + 6.0 * u * z,
                (ay + by) * 0.5 + (4.0 + 10.0 * u) * z,
                (5.0 + 12.0 * u) * z,
                (3.0 + 5.0 * u) * z,
            );
        }
        if x % 2 == 0 {
            for j in 0..3 {
                let u = (t * 0.1 + j as f32 / 3.0 + h2(x, j, 2)).fract();
                let r = (26.0 + 60.0 * u) * z;
                let sway = ((t * 0.3 + x as f32).sin() * 12.0 + u * 34.0) * z;
                c.haze(
                    ax + sway,
                    ay - (6.0 + u * 150.0) * z,
                    r,
                    r * 0.8,
                    with_a(0xe8f4faff, 0.3 * (1.0 - u) * (u * 5.0).min(1.0)),
                );
            }
        }
        // by day, a bow in the spray
        if x == x1 && self.view_light().0 < 0.1 {
            let (mx, my) = self.to_screen((x0 + x1) as f32 * 0.5 + 3.0, y as f32 + 5.0);
            c.additive(true);
            for (j, col) in [
                0xff4040ff_u32,
                0xff9030ff,
                0xf0e040ff,
                0x40d060ff,
                0x4080ffff,
                0x9050e0ff,
            ]
            .into_iter()
            .enumerate()
            {
                c.stroke(with_a(col, 0.1), 5.0 * z);
                let r = (190.0 - j as f32 * 5.0) * z;
                let mut p = (mx - r, my);
                for i in 1..=20 {
                    let a = i as f32 / 20.0 * std::f32::consts::PI;
                    let q = (mx - a.cos() * r, my - a.sin() * r * 0.72);
                    c.line(p.0, p.1, q.0, q.1);
                    p = q;
                }
            }
            c.additive(false);
        }
    }
}

/// The people of Nyanza: dark, in cloth of strong colours, beads, and in the
/// city gold.
pub(super) fn nyanza_look(l: &mut Look, v: usize, o: u32) {
    const SKIN: [u32; 5] = [0x4a2e1eff, 0x5a3826ff, 0x3c2418ff, 0x6a4430ff, 0x523222ff];
    const CLOTH: [u32; 8] = [
        0xe0a030ff, 0x2c7c54ff, 0xb83428ff, 0x2c5c9cff, 0xd86c28ff, 0x7c2c6cff, 0xe8dcc0ff,
        0x1c8c8cff,
    ];
    let q = |k: u32| (o.wrapping_mul(0x9e37_79b9).rotate_left(k * 5) >> 8) % 1000;
    let pick = |k: u32, a: &[u32]| a[(q(k) % a.len() as u32) as usize];
    l.female = o % 2 == 0;
    l.skin = pick(1, &SKIN);
    l.hair = 0x14100eff;
    l.long_hair = l.female && q(3) % 3 == 0;
    (l.hat, l.helm, l.furs, l.hood, l.shield, l.turban) = (0, 0, 0, 0, 0, 0);
    (l.metal_body, l.lantern) = (false, false);
    l.weapon = Weapon::None;
    l.beard = 0;
    l.body = CLOTH[(o / 2) as usize % CLOTH.len()];
    l.legs = l.body;
    l.sash = pick(9, &CLOTH);
    l.boots = shade(l.skin, 0.9);
    l.bulk = (q(6) % 12) as u8;
    l.scale = 98 + (q(8) % 8) as u16;
    l.basket = l.female && q(12) % 3 == 0;
    l.robe = l.female || q(5) % 2 == 0;
    l.skirt = !l.robe;
    if l.female && q(10) % 2 == 0 {
        l.turban = pick(11, &CLOTH);
        l.long_hair = false;
    }
    match v {
        V_GUARD => {
            l.female = false;
            (l.robe, l.skirt, l.basket) = (false, true, false);
            l.turban = 0;
            l.body = 0xb83428ff;
            l.legs = 0x7c2418ff;
            l.sash = 0xe0a838ff;
            l.weapon = Weapon::Pole;
            l.shield = 0xe8dcc0ff;
            l.bulk = 12;
        }
        V_RAJA => {
            (l.robe, l.skirt, l.basket) = (true, false, false);
            l.body = 0xe8b838ff;
            l.legs = l.body;
            l.sash = 0x7c1c28ff;
            l.furs = 0xd0a060ff;
            l.turban = 0xe8b838ff;
            l.scale = 107;
        }
        V_MAGE | V_HEALER => {
            l.robe = true;
            l.skirt = false;
            l.furs = 0xe8dcc0ff;
            l.weapon = if v == V_MAGE {
                Weapon::Staff
            } else {
                Weapon::None
            };
        }
        V_SMITH => l.bulk = 18,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_of_nyanzas_is_seen_wherever_it_is_set_down() {
        let mut g = Game::new(640);
        g.create("Tess", false, 0, "warrior", [0, 0, 0]);
        (g.w, g.h, g.pix) = (500.0, 400.0, 1.0);
        g.snap_camera();
        let (x, y) = g.ents[0].tile();
        for _ in 0..20 {
            g.update(0.05);
            g.render();
        }
        assert!(!g.sprites.sheet_asked.get()[2] && g.sprites.wilds.is_none());
        let i = idx(x + 1, y + 1);
        g.map.o[i] = O_PROP;
        g.map.style[i] = crate::world::nyanza::SHEET_WILD;
        g.map.res[i] = art::V_BIRD as u8;
        for _ in 0..400 {
            g.render();
        }
        assert!(g.sprites.wilds.is_some());
    }
}
