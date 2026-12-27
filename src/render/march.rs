//! The Bonemarch (`world/march.rs`): how its people dress, its fires, and a
//! stone that is held up over somebody's head (`game/fury.rs`).
use super::*;
use crate::bake::wilds as art;
use crate::world::march as m;

/// The hill clans in fur and leather, the men as often as not without a
/// shirt; the red city in loose cloth of the colours of its dust.
pub(super) fn march_look(l: &mut Look, v: usize, o: u32, home: (i32, i32)) {
    let hills = home.0 < 80;
    const PALE: [u32; 4] = [0xe0b490ff, 0xd0a07cff, 0xe8c0a0ff, 0xc89470ff];
    const BROWN: [u32; 5] = [0xb8845cff, 0xa06c48ff, 0xc89870ff, 0x8c5c3cff, 0xd0a888ff];
    const MANE: [u32; 6] = [
        0x2c2420ff, 0x7c4424ff, 0xb87038ff, 0x4c3424ff, 0xc8a868ff, 0x8c8880ff,
    ];
    const HIDE: [u32; 5] = [0x6c4c30ff, 0x54402eff, 0x7c5c3cff, 0x5c5040ff, 0x44342cff];
    const DUST: [u32; 7] = [
        0xa83c28ff, 0xc87838ff, 0xd8c4a0ff, 0x7c2c34ff, 0x9c5c38ff, 0x4c5c6cff, 0xb89848ff,
    ];
    let q = |k: u32| (o.wrapping_mul(0x9e37_79b9).rotate_left(k * 5) >> 8) % 1000;
    let pick = |k: u32, a: &[u32]| a[(q(k) % a.len() as u32) as usize];
    l.female = o % 2 == 0;
    (l.hat, l.helm, l.furs, l.hood, l.shield) = (0, 0, 0, 0, 0);
    (l.turban, l.sash, l.beard) = (0, 0, 0);
    (l.metal_body, l.lantern, l.robe, l.basket) = (false, false, false, false);
    l.weapon = Weapon::None;
    l.hair = pick(3, &MANE);
    if hills {
        l.skin = pick(1, &PALE);
        l.long_hair = true;
        l.beard = if l.female || q(4) % 3 == 0 { 0 } else { l.hair };
        // (his own skin is what he has on, above the belt)
        let bare = !l.female && q(5) % 2 == 0;
        l.body = if bare { l.skin } else { pick(6, &HIDE) };
        l.legs = pick(7, &HIDE);
        l.furs = if bare && q(8) % 2 == 0 {
            0
        } else {
            pick(9, &HIDE)
        };
        l.sash = [0x9c2c20ff, 0x3c2c20ff, 0xb88838ff][q(10) as usize % 3];
        l.boots = 0x4c3828ff;
        l.skirt = true;
        l.bulk = 8 + (q(11) % 10) as u8;
        l.scale = 102 + (q(12) % 8) as u16;
    } else {
        l.skin = pick(1, &BROWN);
        l.long_hair = l.female || q(4) % 4 == 0;
        l.beard = if l.female || q(4) % 2 == 0 { 0 } else { l.hair };
        l.body = DUST[(o / 2) as usize % DUST.len()];
        l.legs = pick(7, &DUST);
        l.sash = pick(9, &DUST);
        l.boots = 0x54382cff;
        l.robe = l.female || q(5) % 3 == 0;
        l.turban = if q(6) % 3 == 0 { pick(8, &DUST) } else { 0 };
        l.bulk = (q(11) % 12) as u8;
        l.scale = 97 + (q(12) % 8) as u16;
        if l.turban != 0 {
            l.long_hair = false;
        }
    }
    match v {
        V_GUARD => {
            l.weapon = if hills { Weapon::Axe } else { Weapon::Halberd };
            l.shield = if hills { 0x8c2c20ff } else { 0 };
            l.robe = false;
            l.turban = 0;
            l.metal_body = !hills;
            l.helm = if hills { 0 } else { 0xa86c3cff };
            l.body = if hills { l.body } else { 0x8c3020ff };
            l.bulk = 16;
        }
        // the three of them who have a post: she of the clan, he with the
        // stone, and Orla
        V_RAJA => {
            (l.robe, l.turban) = (false, 0);
            match home {
                m::PIT_POST => {
                    l.female = true;
                    l.skin = 0xa87050ff;
                    l.hair = 0x2c2420ff;
                    l.long_hair = false;
                    l.beard = 0;
                    l.body = 0x7c2c34ff;
                    l.legs = 0x3c2c28ff;
                    l.sash = 0xd8a838ff;
                    l.metal_body = false;
                    l.bulk = 18;
                    l.scale = 106;
                }
                m::RACE_POST => {
                    l.female = false;
                    l.hair = 0x2c2420ff;
                    l.beard = 0x2c2420ff;
                    l.long_hair = false;
                    l.body = 0xb0843cff;
                    l.legs = 0x5c2c34ff;
                    l.sash = 0x2c6c5cff;
                    l.hat = 0x5c2c34ff;
                    l.furs = 0;
                    l.metal_body = false;
                    l.bulk = 22;
                    l.scale = 96;
                }
                m::MAM_POST => {
                    l.female = true;
                    l.hair = 0xb05c2cff;
                    l.long_hair = true;
                    l.beard = 0;
                    l.body = 0x7c5c38ff;
                    l.legs = 0x4c3828ff;
                    l.furs = 0x8c5830ff;
                    l.sash = 0xc8b488ff;
                    l.metal_body = false;
                    l.bulk = 10;
                    l.scale = 100;
                }
                m::STONE_POST => {
                    l.female = false;
                    l.hair = 0xc8c4bcff;
                    l.beard = l.hair;
                    l.long_hair = true;
                    l.body = l.skin;
                    l.furs = 0;
                    l.bulk = 20;
                    l.scale = 100;
                }
                _ => {
                    l.female = true;
                    l.beard = 0;
                    l.hair = 0xb8b0a8ff;
                    l.body = 0x5c2c24ff;
                    l.legs = l.body;
                    l.robe = true;
                    l.skirt = false;
                    l.furs = 0x9c9088ff;
                    l.weapon = Weapon::Staff;
                    l.bulk = 14;
                    l.scale = 108;
                }
            }
        }
        V_MAGE => {
            l.robe = true;
            l.skirt = false;
            l.body = 0x2c2438ff;
            l.legs = l.body;
            l.sash = 0xd84838ff;
            l.turban = 0;
            l.hood = 0x241c30ff;
            l.long_hair = false;
            l.weapon = Weapon::Staff;
        }
        V_SMITH => l.bulk = 20,
        _ => {}
    }
}

impl Game {
    /// Its fires; true if there is nothing more of it to draw.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn march_prop(
        &self,
        c: &mut Canvas,
        k: usize,
        (x, y): (i32, i32),
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) -> bool {
        let (up, reach) = match k {
            m::M_TRIPOD => (40.0, 170.0),
            m::M_SPIT => (8.0, 120.0),
            m::M_STAKES => return self.stakes(c, x, y, sx, sy, z),
            m::M_STONE => return (x, y) == m::STONE && self.fury.aloft > 0.0,
            _ => return false,
        };
        let own = (x * 5 + y * 11) as f32;
        let q = 0.82 + 0.1 * (t * 9.0 + own).sin() + 0.08 * (t * 14.3 + own * 2.0).sin();
        c.outline(0, 0.0);
        c.alpha(0.42 * q);
        c.glow(sx, sy - up * z, 22.0 * z * q, 0xff9038ff);
        c.alpha(1.0);
        c.outline(INK, self.pix.max(z));
        lights.push((sx, sy - up * z, reach * q, 0xff9848ff));
        if k == m::M_TRIPOD {
            self.smoke_from(x, y, sx, sy - 54.0 * z, 0.3, SMOKE_TORCH);
        }
        false
    }
    /// A fence goes on to whatever of it is next, and round a corner too: each
    /// way that it goes on is half a tile of it. False if it is by itself.
    fn stakes(&self, c: &mut Canvas, x: i32, y: i32, sx: f32, sy: f32, z: f32) -> bool {
        let Some(pid) = self.sprites.props else {
            return false;
        };
        let on = |x: i32, y: i32| {
            let i = idx(x, y);
            self.map.o[i] == O_PROP
                && self.map.style[i] & PAGE_TWO != 0
                && self.map.res[i] as usize + 256 == bake::P_MARCH + m::M_STAKES
        };
        let (w, e, n, s) = (on(x - 1, y), on(x + 1, y), on(x, y - 1), on(x, y + 1));
        if !(w || e || n || s) {
            return false;
        }
        let k = bake::P_MARCH + m::M_STAKES;
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        let (x0, y0) = ((k % 16 * fw) as u32, (k / 16 * fh) as u32);
        let half = fw / 2;
        // (the far halves first, and the near ones over them)
        for near in [false, true] {
            for (back, fore, flip) in [(w, e, 1), (n, s, 0)] {
                match (back, fore) {
                    (true, true) if !near => c.sprite(pid, k, fw, fh, ax, ay, sx, sy, z, flip),
                    (true, false) if !near => c.sprite_src(
                        pid,
                        x0 + half as u32,
                        y0,
                        half,
                        fh,
                        0.0,
                        ay,
                        sx,
                        sy,
                        z,
                        flip,
                    ),
                    (false, true) if near => {
                        c.sprite_src(pid, x0, y0, half, fh, ax, ay, sx, sy, z, flip)
                    }
                    _ => {}
                }
            }
        }
        true
    }
    /// What shines in the great ones: lamps in a skull, a fire in the kiln.
    pub(super) fn march_great(
        &self,
        k: usize,
        (x, y): (i32, i32),
        sx: f32,
        sy: f32,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        match k {
            art::VG_JAW => lights.push((sx + 8.0 * z, sy - 34.0 * z, 170.0, 0xffb858ff)),
            art::VG_KILN => {
                let q = 0.9 + 0.1 * (self.clock * 5.0).sin();
                lights.push((sx + 50.0 * z, sy + 12.0 * z, 210.0 * q, 0xff8030ff));
                self.smoke_from(x, y, sx, sy - 148.0 * z, 0.9, SMOKE_TORCH);
            }
            _ => {}
        }
    }
    /// The stone, over the player's head.
    pub(super) fn stone_aloft(&self, c: &mut Canvas, sx: f32, sy: f32, z: f32) {
        if self.fury.aloft <= 0.0 {
            return;
        }
        let Some(pid) = self.sprites.props else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        // (up, held a moment, and down rather faster)
        let up = (crate::game::fury::HOLD - self.fury.aloft).min(self.fury.aloft * 2.0);
        let up = up.clamp(0.0, 1.0);
        c.outline(0, 0.0);
        c.sprite(
            pid,
            bake::P_MARCH + m::M_STONE,
            bake::PROP_FW,
            bake::PROP_FH,
            ax,
            ay,
            sx + (self.clock * 17.0).sin() * 0.7 * z,
            sy - (16.0 + 44.0 * up) * z,
            z * 0.86,
            0,
        );
    }
}
