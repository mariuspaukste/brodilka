//! Climbing, as the Avatar climbs in Pagan: up or down a ledge with no slope
//! to it, and onto and about the lower slopes of the mountains
//! (`world::CLIMB_MAX` deep into a range; above them it is sheer). Only on
//! foot, only one step at a time, straight at it, and slowly, hand over
//! hand. A climb can fail: the climber loses their grip, slides back down
//! where they started and is hurt by the fall. **Climbing** is a skill
//! like any other, learnt by doing it: the better it is, the surer the
//! hold, and the higher slopes are harder than a ledge.

use super::*;

impl Game {
    /// Start a climb from where the player stands, one tile by (dx, dy), if
    /// there is one to make that way.
    pub(super) fn try_climb(&mut self, dx: i32, dy: i32) {
        // a diagonal heading climbs the nearer of its two straight steps
        let (tx, ty) = self.ents[0].tile();
        let steps = if dx != 0 && dy != 0 {
            vec![(dx, 0), (0, dy)]
        } else {
            vec![(dx, dy)]
        };
        let mut w = self.walker(0);
        w.climb = true;
        let Some(&(cx, cy)) = steps.iter().find(|&&(cx, cy)| {
            self.map.can_step_as(tx, ty, cx, cy, w) && self.map.is_climb(tx, ty, tx + cx, ty + cy)
        }) else {
            return;
        };
        if self.ents[0].fl > 0 {
            return;
        }
        if self.pl.riding {
            if self.pl.climb_told <= 0.0 {
                let w = self.steed_word();
                self.msg(&format!("Thou must get down from thy {w} to climb."), C_SYS);
                self.pl.climb_told = 3.0;
            }
            return;
        }
        let to = (tx + cx, ty + cy);
        let up = self.map.surface(to.0, to.1) > self.map.surface(tx, ty);
        self.pl.climb = Some(((tx, ty), to, up));
        self.pl.action = Action::None;
        self.pm().path.push(to);
    }

    /// The chance a climb holds, from the Climbing skill: a ledge is easier
    /// than the rock, going up harder than coming down, and a ghost never
    /// falls.
    pub fn climb_chance(&self, to: (i32, i32), up: bool) -> f32 {
        if self.pl.ghost {
            return 1.0;
        }
        let sk = self.pl.sk(CLIMBING) / 100.0;
        let rock = self.map.rock_depth(to.0, to.1) as f32;
        let hard = 0.1 * rock + if up { 0.08 } else { 0.0 };
        (0.72 + sk * 0.3 - hard).clamp(0.35, 0.98)
    }

    /// Arrived at the end of a climb: it held, or the climber slides back.
    pub(super) fn end_climb(&mut self) {
        let Some((from, to, up)) = self.pl.climb.take() else {
            return;
        };
        if self.ents[0].tile() != to {
            return;
        }
        let ok = self.rng.f() < self.climb_chance(to, up);
        self.gain(CLIMBING, true);
        if ok {
            return;
        }
        // lost the hold: back down where it started, hurt by the fall
        {
            let p = self.pm();
            p.x = from.0 as f32;
            p.y = from.1 as f32;
            p.path.clear();
        }
        if !self.pl.ghost {
            let dmg = 1 + self.rng.range(0, 3) + if up { 1 } else { 0 };
            let (x, y) = (self.ents[0].x, self.ents[0].y);
            self.float(x, y, &dmg.to_string(), 0xff5040ff);
            let p = self.pm();
            p.hp -= dmg;
            p.anim.hurt = 1.0;
            self.hud_ver += 1;
            if self.ents[0].hp <= 0 {
                self.msg("Thou hast fallen to thy death.", C_WARN);
                self.kill_player();
                return;
            }
        }
        self.msg("You lose your grip and slide back down.", C_WARN);
        self.knock_down(0, 1.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{CLIMB_MAX, T_MOUNT};

    /// a tile of open ground beside the edge of a range, and the rock tile
    /// beside it (straight along x or y)
    fn foot_of_range(g: &Game) -> ((i32, i32), (i32, i32)) {
        for y in 1..300 {
            for x in 1..239 {
                if g.map.tile(x, y) != T_MOUNT || g.map.rock_depth(x, y) != 1 {
                    continue;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (fx, fy) = (x + dx, y + dy);
                    if g.map.passable(fx, fy)
                        && g.map.reach[idx(fx, fy)]
                        && g.map.obj(x, y) == O_NONE
                    {
                        return ((fx, fy), (x, y));
                    }
                }
            }
        }
        panic!("no foot of a range");
    }

    #[test]
    fn mountains_rise_to_their_hearts_and_only_the_lower_slopes_can_be_climbed() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let deep = (0..crate::world::N)
            .filter(|&i| g.map.t[i] == T_MOUNT)
            .map(|i| g.map.mdep[i])
            .max()
            .unwrap();
        assert!(deep >= 4, "the ranges have hearts ({deep})");
        let (foot, rock) = foot_of_range(&g);
        assert!(g.map.surface(rock.0, rock.1) > g.map.surface(foot.0, foot.1));
        // nobody walks onto the rock, or paths over it
        assert!(!g.map.passable_as(rock.0, rock.1, PERSON));
        let mut w = g.walker(0);
        assert!(!g.map.passable_as(rock.0, rock.1, w));
        w.climb = true;
        assert!(g.map.passable_as(rock.0, rock.1, w));
        // the heart of a range is sheer, even for a climber
        let i = (0..crate::world::N)
            .find(|&i| g.map.t[i] == T_MOUNT && g.map.mdep[i] > CLIMB_MAX)
            .unwrap();
        let (hx, hy) = ((i % 240) as i32, (i / 240) as i32);
        assert!(!g.map.passable_as(hx, hy, w));
    }

    #[test]
    fn the_player_climbs_onto_the_rock_slowly_and_learns_from_it() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let (foot, rock) = foot_of_range(&g);
        g.ents[0].x = foot.0 as f32;
        g.ents[0].y = foot.1 as f32;
        g.snap_camera();
        g.pl.skills[CLIMBING] = 1000;
        let before = g.pl.skills[CLIMBING];
        g.try_climb(rock.0 - foot.0, rock.1 - foot.1);
        assert!(g.pl.climb.is_some(), "a climb starts");
        // slower than a step on flat ground
        for _ in 0..8 {
            g.update(1.0 / 30.0);
        }
        assert_ne!(
            g.ents[0].tile(),
            rock,
            "still climbing after a quarter second"
        );
        for _ in 0..200 {
            g.update(1.0 / 30.0);
            if g.pl.climb.is_none() {
                break;
            }
        }
        assert!(g.pl.climb.is_none());
        let at = g.ents[0].tile();
        assert!(at == rock || at == foot);
        assert!(g.pl.skills[CLIMBING] >= before);
        // and climbs down again
        if at == rock {
            g.try_climb(foot.0 - rock.0, foot.1 - rock.1);
            assert!(g.pl.climb.is_some());
        }
    }

    /// With more of the way to go past the ledge (steering on, or a tap
    /// further off), the climb ends at the top of its one step, and the
    /// rest is walked, not climbed.
    #[test]
    fn a_climb_ends_on_its_tile_not_at_the_end_of_the_way() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let (foot, rock) = foot_of_range(&g);
        g.ents[0].x = foot.0 as f32;
        g.ents[0].y = foot.1 as f32;
        g.snap_camera();
        g.pl.skills[CLIMBING] = 1000;
        g.try_climb(rock.0 - foot.0, rock.1 - foot.1);
        assert!(g.pl.climb.is_some(), "a climb starts");
        // and the way goes on past it: back down, and further
        g.ents[0].path.push(foot);
        g.ents[0].path.push(foot);
        for _ in 0..300 {
            g.update(1.0 / 30.0);
            if g.pl.climb.is_none() {
                break;
            }
        }
        assert!(g.pl.climb.is_none(), "the climb never ended");
        let slipped = g.ents[0].down_t > 0.0;
        assert!(
            slipped || !g.ents[0].path.is_empty(),
            "the climb lasted to the end of the way"
        );
    }

    #[test]
    fn a_slip_puts_the_climber_back_down_hurt() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let (foot, rock) = foot_of_range(&g);
        g.ents[0].x = rock.0 as f32;
        g.ents[0].y = rock.1 as f32;
        g.pl.climb = Some((foot, rock, true));
        // never holds: an impossible climb
        g.pl.skills[CLIMBING] = 0;
        let hp = g.ents[0].hp;
        let mut slipped = false;
        for _ in 0..40 {
            g.ents[0].x = rock.0 as f32;
            g.ents[0].y = rock.1 as f32;
            g.ents[0].hp = hp;
            g.ents[0].down_t = 0.0;
            g.pl.climb = Some((foot, rock, true));
            g.end_climb();
            if g.ents[0].tile() == foot {
                slipped = true;
                assert!(g.ents[0].hp < hp);
                assert!(g.ents[0].down_t > 0.0);
                break;
            }
        }
        assert!(slipped, "an unskilled climber slips now and then");
    }

    #[test]
    fn no_climbing_on_horseback() {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        let (foot, rock) = foot_of_range(&g);
        g.ents[0].x = foot.0 as f32;
        g.ents[0].y = foot.1 as f32;
        g.pl.riding = true;
        g.try_climb(rock.0 - foot.0, rock.1 - foot.1);
        assert!(g.pl.climb.is_none());
    }
}
