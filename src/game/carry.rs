//! Picking things up and throwing them: a keg, a bottle, a crate, a brick,
//! a length of timber, a lit powder keg (and away with it!). Tap one
//! beside you to lift it over your head, if you are strong enough for its
//! weight; then tap where to throw it, and it flies as far as your strength
//! sends it, breaking what breaks, striking whoever it lands on. Cancel
//! sets it down in front of you. You walk slower under a heavy load.
use super::*;
use blast::BK;

/// The tool target that throws what is carried (`Pl::tool_target`).
pub const HURL: usize = usize::MAX - 9;

impl Game {
    /// The body carried, if any (its index).
    pub fn carried(&self) -> Option<usize> {
        let id = self.pl.carry?;
        self.blast.find(id)
    }

    /// The heaviest thing the player can lift, in the weight's units.
    fn lift_max(&self) -> f32 {
        (self.pl.str_ as f32 * 0.4).max(6.0)
    }

    /// The body under a tap that could be picked up, if any.
    pub fn liftable_at(&self, sx: f32, sy: f32) -> Option<usize> {
        let z = self.zoom;
        let mut best: Option<(usize, f32)> = None;
        for (i, b) in self.blast.bodies.iter().enumerate() {
            if b.gone || b.held {
                continue;
            }
            let (bx, by) = self.scr_h(b.p[0], b.p[1], b.p[2]);
            let r = (10.0 + b.radius() * 26.0) * z;
            let d = ((bx - sx).powi(2) + (by - sy).powi(2)).sqrt();
            if d < r && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    /// A tap on a loose thing: walk up to it and lift it.
    pub fn tap_lift(&mut self, i: usize) {
        let b = &self.blast.bodies[i];
        let (id, x, y) = (b.id, b.p[0], b.p[1]);
        if self.pl.ghost || self.pl.riding {
            return;
        }
        self.cancel_activity();
        if self.ents[0].dist(x, y) <= 1.5 {
            self.ents[0].path.truncate(1);
            self.lift(id);
        } else if self.walk_to(x.round() as i32, y.round() as i32, 1) {
            self.pl.pending = Pending::Lift(id);
        }
    }

    /// Lift body `id` over the head.
    pub fn lift(&mut self, id: u32) {
        if self.pl.carry.is_some() || self.pl.ghost || self.pl.riding {
            return;
        }
        let Some(i) = self.blast.find(id) else {
            return;
        };
        let b = &self.blast.bodies[i];
        if self.ents[0].dist(b.p[0], b.p[1]) > 1.8 {
            return;
        }
        if b.mass > self.lift_max() {
            self.msg("It is too heavy for thee to lift.", C_WARN);
            return;
        }
        let what = match b.k {
            BK::Bottle => "the bottle",
            BK::Keg => "the keg",
            BK::Powder if b.fuse >= 0.0 => "the burning keg",
            BK::Powder => "the powder keg",
            BK::Flask => "the flask",
            BK::Brick => "the brick",
            BK::Block => "the stone",
            BK::Log | BK::Stave => "the timber",
            BK::Crate => "the crate",
        };
        let b = &mut self.blast.bodies[i];
        b.held = true;
        b.asleep = false;
        b.v = [0.0; 3];
        b.w = [0.0; 3];
        if b.yard {
            self.blast.dirty = true;
        }
        self.pl.carry = Some(id);
        self.pl.tool_target = Some(HURL);
        self.pl.targeting = -1;
        self.sfx_me(sfx::S_SWING);
        self.msg(
            &format!("You lift {what}. Where wilt thou throw it?"),
            C_SYS,
        );
        self.touch_ui();
    }

    /// Keep what is carried over the player's head.
    pub(super) fn carry_tick(&mut self) {
        let Some(id) = self.pl.carry else {
            return;
        };
        let Some(i) = self.blast.find(id) else {
            self.pl.carry = None;
            if self.pl.tool_target == Some(HURL) {
                self.pl.tool_target = None;
            }
            return;
        };
        // knocked down, dead, or up in the air: it falls from the hands
        if self.pl.ghost || self.ents[0].down_t > 0.0 {
            self.put_down(false);
            return;
        }
        let e = &self.ents[0];
        let (x, y, z) = (e.x, e.y, e.anim.vz);
        let b = &mut self.blast.bodies[i];
        let up = b.ext()[2];
        b.p = [x, y, z + 1.78 + up];
        b.v = [0.0; 3];
        // carried level, its length across the shoulders
        if b.k.round() && b.rot[0][2].abs() > 0.5 && b.k != BK::Bottle {
            *b = b.clone().lying([1.0, -1.0, 0.0]);
        }
    }

    /// Throw what is carried at the ground at (wx, wy).
    pub fn hurl_at(&mut self, wx: f32, wy: f32) {
        let Some(i) = self.carried() else {
            return;
        };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let m = self.blast.bodies[i].mass;
        // the stronger the thrower, and the lighter the load, the further
        let reach = (self.pl.str_ as f32 * 0.45 / m.sqrt()).clamp(1.5, 11.0);
        let (mut dx, mut dy) = (wx - px, wy - py);
        let d = (dx * dx + dy * dy).sqrt().max(0.3);
        if d > reach {
            dx *= reach / d;
            dy *= reach / d;
        }
        let d = (dx * dx + dy * dy).sqrt().max(0.3);
        let z0 = self.blast.bodies[i].p[2];
        let (tx, ty) = ((px + dx).round() as i32, (py + dy).round() as i32);
        let z1 = if inb(tx, ty) {
            self.map.surface(tx, ty)
        } else {
            z0 - 2.0
        };
        let t = 0.35 + d * 0.06;
        let v = [dx / t, dy / t, (z1 + 0.3 - z0 + 0.5 * 9.8 * t * t) / t];
        let spin = [dy * 2.0, -dx * 2.0, 3.0];
        let b = &mut self.blast.bodies[i];
        b.held = false;
        b.by_player = true;
        b.age = 0.0;
        b.p[0] += dx / d * 0.4;
        b.p[1] += dy / d * 0.4;
        b.knock(v, spin);
        self.pl.carry = None;
        self.ents[0].dir8 = dir8_of(dx, dy);
        self.ents[0].anim.atk = 1.0;
        self.sfx_me(sfx::S_SWING);
        self.touch_ui();
    }

    /// Set down what is carried in front of the player (or, `gently` false,
    /// let it fall where they stand).
    pub fn put_down(&mut self, gently: bool) {
        let Some(i) = self.carried() else {
            self.pl.carry = None;
            return;
        };
        let (dx, dy) = DIRS[self.ents[0].dir8 as usize % 8];
        let b = &mut self.blast.bodies[i];
        b.held = false;
        if gently {
            b.p[0] += dx as f32 * 0.7;
            b.p[1] += dy as f32 * 0.7;
            b.p[2] -= 1.2;
        }
        b.knock([0.0, 0.0, -0.5], [0.0, 0.0, 0.0]);
        self.pl.carry = None;
        if self.pl.tool_target == Some(HURL) {
            self.pl.tool_target = None;
        }
        self.touch_ui();
    }
}

/// An arrow's mark that is a loose body, not a creature: its id with this
/// bit set (`Fx::tgt`).
pub const BODY_TGT: u32 = 0x8000_0000;

impl Game {
    /// Is the player at war with a bow in hand?
    pub fn bow_drawn(&self) -> bool {
        self.pl.war && self.pl.weapon_def().skill == ARCHERY
    }

    /// Loose an arrow at a loose thing: a bottle on a trestle, a keg, a
    /// powder keg from a safe way off.
    pub fn shoot_body(&mut self, bi: usize) {
        let b = &self.blast.bodies[bi];
        let (id, x1, y1) = (b.id, b.p[0], b.p[1]);
        let (x0, y0) = (self.ents[0].x, self.ents[0].y);
        let d = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        if d > BOW_REACH {
            self.msg("That is beyond thy bow's reach.", C_WARN);
            return;
        }
        if self.ents[0].combat.swing > 0.0 {
            return;
        }
        if !self.pl.take(item_idx("arrow"), 1) {
            self.msg("Thou hast no arrows.", C_WARN);
            return;
        }
        self.sfx_me(sfx::S_BOW);
        self.ents[0].combat.swing = self.pl.weapon_def().speed;
        self.ents[0].anim.atk = 1.0;
        self.ents[0].dir8 = dir8_of(x1 - x0, y1 - y0);
        let sk = self.pl.sk(ARCHERY);
        self.gain(ARCHERY, true);
        let hit = self.rng.chance((0.45 + sk / 180.0).min(0.97));
        self.fx.push(Fx {
            kind: FX_SHAFT,
            x0,
            y0,
            x1,
            y1,
            tgt: BODY_TGT | id,
            t: 0.0,
            dur: 0.08 + d * 0.035,
            dmg: if hit { 1 } else { 0 },
            by_player: true,
        });
        if !hit {
            self.float(x1, y1, "miss", 0xc0c0c0ff);
        }
        self.touch_ui();
    }

    /// An arrow strikes body `id`.
    pub(super) fn arrow_hits_body(&mut self, id: u32) {
        let Some(i) = self.blast.find(id) else {
            return;
        };
        let (k, p) = (self.blast.bodies[i].k, self.blast.bodies[i].p);
        let (x0, y0) = (self.ents[0].x, self.ents[0].y);
        let dir = blast::norm([p[0] - x0, p[1] - y0, 0.0]);
        match k {
            BK::Powder | BK::Flask => {
                self.blast.bodies[i].gone = true;
                let pow = if k == BK::Powder {
                    blast::POW_KEG
                } else {
                    blast::POW_FLASK
                };
                self.boom(p, pow, true, true);
            }
            BK::Bottle => {
                let b = &mut self.blast.bodies[i];
                b.knock(blast::mul(dir, 3.0), [0.0, 0.0, 0.0]);
                b.hit = 9.0;
                self.shatter_now(i);
            }
            _ => {
                let m = self.blast.bodies[i].mass;
                let b = &mut self.blast.bodies[i];
                b.knock(
                    blast::mul(dir, 12.0 / m.sqrt()),
                    [dir[1] * 4.0, -dir[0] * 4.0, 2.0],
                );
                self.sfx(sfx::S_THUD, p[0], p[1]);
            }
        }
        if self.blast.bodies.get(i).is_some_and(|b| b.yard) {
            self.blast.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keg_lifted_and_thrown_flies_and_lands_where_aimed() {
        let mut g = Game::new(1997);
        g.create("Porter", false, 0, "warrior", [0, 0, 0]);
        g.pl.str_ = 60;
        let (x0, y0, x1, y1) = g.map.yard.inner;
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        g.ents[0].x = cx as f32;
        g.ents[0].y = cy as f32;
        g.ents[0].path.clear();
        g.update(1.0 / 60.0);
        let mut keg = blast::Body::new(0, BK::Keg, [cx as f32 + 0.8, cy as f32, 0.0]);
        keg.p[2] = g.map.surface(cx + 1, cy) + keg.ext()[2];
        let id = g.blast.add_body(keg);
        g.lift(id);
        assert_eq!(g.pl.carry, Some(id));
        assert_eq!(g.pl.tool_target, Some(HURL));
        for _ in 0..30 {
            g.update(1.0 / 60.0);
        }
        let i = g.blast.find(id).unwrap();
        assert!(
            g.blast.bodies[i].p[2] > g.ents[0].anim.vz + 1.8,
            "over the head"
        );
        let target = (cx as f32 - 4.0, cy as f32);
        g.pl.tool_target = None;
        g.hurl_at(target.0, target.1);
        assert_eq!(g.pl.carry, None);
        // where it first comes down (a keg rolls on after)
        let mut off = f32::MAX;
        for _ in 0..90 {
            g.update(1.0 / 60.0);
            let b = &g.blast.bodies[g.blast.find(id).unwrap()];
            let ground = g.map.surface(b.p[0].round() as i32, b.p[1].round() as i32);
            if b.p[2] - b.ext()[2] < ground + 0.3 && off == f32::MAX {
                off = ((b.p[0] - target.0).powi(2) + (b.p[1] - target.1).powi(2)).sqrt();
            }
        }
        assert!(off < 2.5, "landed {off} tiles from the mark");
    }

    #[test]
    fn a_stone_block_is_too_heavy_for_a_weakling() {
        let mut g = Game::new(1997);
        g.create("Weakling", false, 0, "mage", [0, 0, 0]);
        g.pl.str_ = 10;
        let (px, py) = (g.ents[0].x, g.ents[0].y);
        let mut b = blast::Body::new(0, BK::Block, [px + 0.8, py, 0.0]);
        b.mass = 40.0;
        let id = g.blast.add_body(b);
        g.lift(id);
        assert_eq!(g.pl.carry, None);
    }
}

#[cfg(test)]
mod arrow_tests {
    use super::*;

    #[test]
    fn an_arrow_into_a_powder_keg_sets_it_off() {
        let mut g = Game::new(1997);
        g.create("Archer", false, 0, "ranger", [0, 0, 0]);
        g.pl.skills[ARCHERY] = 1000;
        let (mx, my) = g.map.yard.master;
        g.ents[0].x = 59.0;
        g.ents[0].y = 872.0;
        g.ents[0].path.clear();
        let _ = (mx, my);
        g.update(1.0 / 60.0);
        let bow =
            g.pl.pack
                .iter()
                .position(|it| it.def().skill == ARCHERY && it.def().k == K::Weapon);
        if let Some(k) = bow {
            g.equip(k);
        }
        g.pl.add(Item::new(item_idx("arrow"), 5));
        g.pl.war = true;
        assert!(g.bow_drawn());
        let k = g
            .blast
            .bodies
            .iter()
            .position(|b| b.k == BK::Powder && (b.p[0] - 59.0).abs() < 0.5)
            .unwrap();
        // (the best of archers may still miss a keg: a few arrows at it)
        for _ in 0..5 {
            g.ents[0].combat.swing = 0.0;
            g.shoot_body(k);
            for _ in 0..60 {
                g.update(1.0 / 60.0);
                if !g.blast.flashes.is_empty() {
                    return;
                }
            }
        }
        assert!(!g.blast.flashes.is_empty(), "it went up");
    }
}
