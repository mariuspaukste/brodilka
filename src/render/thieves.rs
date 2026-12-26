//! Those who go about by night (`game/thieves.rs`): what they wear, what they
//! carry, and the mark they leave at a door.
use super::*;

/// Dark cloth, soft shoes, a hood well down.
pub(super) fn thief_look(of: &Look, nobody: bool) -> Look {
    let mut l = Look::human(of.skin, 0x2a2836ff, 0x201e28ff);
    l.role = 1;
    l.boots = 0x18161cff;
    l.hair = 0x1c1814ff;
    l.hood = if nobody { 0x3a3448ff } else { 0x1e1c26ff };
    l.robe = nobody;
    l.hunch = 2;
    l
}

impl Game {
    /// The sack over a shoulder: behind them, whichever way they face.
    /// Called before the figure is drawn and after; it is drawn at one.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sack_on(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32, after: bool) {
        if e.anim.back != after || !self.has_sack(e.id) {
            return;
        }
        let Some(pid) = self.sprites.props else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        let hop = if e.path.is_empty() {
            0.0
        } else {
            (e.anim.walk * 2.0).sin().abs() * 1.6
        };
        let side = -e.anim.face * 7.0 * z;
        c.outline(0, 0.0);
        c.sprite(
            pid,
            bake::P_NIGHT,
            bake::PROP_FW,
            bake::PROP_FH,
            ax,
            ay,
            sx + side,
            sy - (17.0 + hop) * z,
            z * 0.62,
            (e.anim.face > 0.0) as u32,
        );
    }
    /// Nobody's lantern, set down beside him.
    pub(super) fn by_nobody(&self, c: &mut Canvas, e: &Ent, sx: f32, sy: f32, z: f32) {
        if self.thieves.nobody != Some(e.id) {
            return;
        }
        let Some(pid) = self.sprites.props else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        c.outline(0, 0.0);
        c.sprite(
            pid,
            bake::P_NIGHT + 1,
            bake::PROP_FW,
            bake::PROP_FH,
            ax,
            ay,
            sx + 21.0 * z,
            sy + 5.0 * z,
            z,
            0,
        );
    }
    /// Three strokes of chalk and a ring, on the step of tonight's house.
    pub(super) fn chalk(&self, c: &mut Canvas, z: f32, t: f32) {
        let Some(j) = &self.thieves.job else { return };
        let (x, y) = (j.door.0 as f32, j.door.1 as f32);
        let (tx, ty) = (x.round() as i32, y.round() as i32);
        let (sx, sy) = self.scr_h(x, y, self.map.surface(tx, ty));
        if sx < -60.0 || sx > self.w + 60.0 || sy < -60.0 || sy > self.h + 60.0 {
            return;
        }
        let col = with_a(0xf0f0ffff, 0.72 + 0.18 * (t * 2.2).sin());
        let w = self.pix.max(z * 1.5);
        c.outline(0, 0.0);
        c.stroke(col, w);
        c.ell_s(sx, sy, 13.0 * z, 6.5 * z);
        for k in 0..3 {
            let q = (k as f32 - 1.0) * 5.0 * z;
            c.line(
                sx + q - 2.0 * z,
                sy + 3.0 * z,
                sx + q + 2.0 * z,
                sy - 3.0 * z,
            );
        }
    }
    /// A lamp of the round under way, and the light out of a door left open.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn watch_lamp(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let Some(r) = &self.watch.round else { return };
        if r.ajar == Some((x, y)) {
            lights.push((sx, sy - 6.0 * z, 95.0, 0xffb050ff));
        }
        let Some(k) = r.posts.iter().position(|&p| p == (x, y)) else {
            return;
        };
        let Some(pid) = self.sprites.props else {
            return;
        };
        let lit = k < r.lit;
        let (ax, ay) = bake::PROP_ANCHOR;
        c.outline(0, 0.0);
        c.sprite(
            pid,
            bake::P_POST + lit as usize,
            bake::PROP_FW,
            bake::PROP_FH,
            ax,
            ay,
            sx,
            sy,
            z * 1.2,
            0,
        );
        if lit {
            lights.push((sx - 8.0 * z, sy - 42.0 * z, 150.0, 0xffb050ff));
        } else if k == r.lit {
            // (the next: a glimmer of the last of its oil)
            let q = 0.5 + 0.5 * (self.clock * 3.0).sin();
            lights.push((sx - 8.0 * z, sy - 42.0 * z, 40.0 + 14.0 * q, 0xd0a060ff));
        }
    }
}
