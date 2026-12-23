//! The towns founded in the studio live by their trade: the economy says
//! how many families each has drawn (`economy::Growth`), and here they are
//! given houses, one at a time, on open ground by the streets. A new house
//! stands a while in scaffolding, as one being mended does (`rebuild.rs`).
//! When times are bad the last to come are the first to go, and their houses
//! stand empty until others come.
//!
//! It costs next to nothing: every few seconds the count is looked at, and
//! only when a house is wanted is a place for it sought. What was built is
//! kept with the character, not in the studio's plan.
use super::rebuild::{DONE_AT, SCAFFOLD_AT};
use super::*;
use crate::economy::{self, FOUNDED, GROWN_MOST, TOWNS};

/// nothing goes up nearer the player than this, as a rule; after so many
/// looks in vain it need only not be on top of them
const OUT_OF_SIGHT: f32 = 26.0;
const PATIENCE: u32 = 80;
/// how far outside a town's bounds its houses may stand
const SKIRTS: i32 = 14;
/// how far a door may be from the street
const STEPS: i32 = 12;

/// A house a town has built for itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lot {
    pub town: usize,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub style: u8,
    pub up: u8,
    /// who lives there now (an entity's id, or 0)
    pub folk: u32,
}
#[derive(Default)]
pub struct Growth {
    pub lots: Vec<Lot>,
    check: f32,
    waited: u32,
}

impl Game {
    pub(super) fn growth_tick(&mut self, dt: f32) {
        self.growth.check -= dt;
        if self.growth.check > 0.0 {
            return;
        }
        self.growth.check = 3.0;
        if self.growth.lots.is_empty() && !(FOUNDED..TOWNS).any(economy::there) {
            return;
        }
        // (a town given up, or a house pulled down in the studio)
        let mut lots = std::mem::take(&mut self.growth.lots);
        lots.retain(|l| self.lot_stands(l));
        self.growth.lots = lots;
        for t in (FOUNDED..TOWNS).filter(|&t| economy::there(t)) {
            let want = self.sim.economy.growth[t - FOUNDED].size as usize;
            let mine: Vec<usize> = (0..self.growth.lots.len())
                .filter(|&k| self.growth.lots[k].town == t)
                .collect();
            for (n, &k) in mine.iter().enumerate() {
                self.settle(k, n < want);
            }
            if want > mine.len() {
                self.build_for(t);
                // (one thing at a time)
                return;
            }
        }
    }

    fn lot_stands(&self, l: &Lot) -> bool {
        economy::there(l.town)
            && self.map.city_away(l.town, l.x, l.y) <= SKIRTS + 8
            && (self.map.building_at(l.x, l.y)).is_some_and(|b| {
                let b = &self.map.buildings[b];
                (b.x, b.y, b.w, b.h) == (l.x, l.y, l.w, l.h)
            })
    }
    fn far_from(&self, x: i32, y: i32, d: f32) -> bool {
        let p = &self.ents[0];
        let (px, py) = p.tile();
        self.map.realm(x, y) != self.map.realm(px, py) || (x as f32 - p.x).hypot(y as f32 - p.y) > d
    }

    /// Somebody lives in house `k`, or nobody any more; they come and go
    /// unseen.
    fn settle(&mut self, k: usize, lived_in: bool) {
        let l = self.growth.lots[k];
        let who = (l.folk != 0).then(|| self.find(l.folk)).flatten();
        let (x, y) = (l.x + l.w / 2, l.y + l.h);
        match who {
            Some(i) if !lived_in => {
                let (ex, ey) = self.ents[i].tile();
                if self.far_from(ex, ey, OUT_OF_SIGHT) {
                    self.ents[i].dead = true;
                    self.growth.lots[k].folk = 0;
                }
            }
            None if lived_in && self.far_from(x, y, 14.0) => {
                let Some((x, y)) = self.map.nearest_open(x, y, 4) else {
                    return;
                };
                let id = self.nid();
                let name = self.name_folk(V_FOLK, x, y);
                let mut e = Ent::new(id, EK::Npc(V_FOLK), name, x, y, 500);
                e.look = self.rng.next_u32();
                e.ai_t = self.rng.f() * 5.0;
                e.anim.vz = self.map.surface(x, y);
                self.ents.push(e);
                self.growth.lots[k].folk = id;
            }
            _ => {}
        }
    }

    fn build_for(&mut self, t: usize) {
        let (x, y) = self.map.city_mid(t);
        self.growth.waited += 1;
        let near = if self.growth.waited < PATIENCE {
            OUT_OF_SIGHT
        } else {
            9.0
        };
        // (seen from its middle: a town is not looked over for nothing)
        if near == OUT_OF_SIGHT && !self.far_from(x, y, OUT_OF_SIGHT) {
            return;
        }
        let lot = self.lot_for(t, near);
        self.growth.waited = 0;
        let Some(l) = lot else {
            // no room for another
            let n = self.growth.lots.iter().filter(|l| l.town == t).count();
            self.sim.economy.growth[t - FOUNDED].room = n as u8;
            return;
        };
        let b = self.lay_lot(&l);
        self.growth.lots.push(l);
        // the walls first, in scaffolding; the roof in some hours
        self.open_house(b);
        if let Some(s) = self.scars.houses.iter_mut().find(|s| s.0 == b) {
            s.1 = self.time - SCAFFOLD_AT;
        }
        debug_assert!(DONE_AT > SCAFFOLD_AT);
        let (px, py) = self.ents[0].tile();
        if self.map.trade_region(px, py) == Some(economy::region_of(t)) {
            let s = format!("Carpenters are at work in {}.", economy::name(t));
            self.msg(&s, C_LORE);
        }
    }

    /// The best open ground for a house: level, by a street, as near the
    /// middle of the town as there is any.
    fn lot_for(&self, t: usize, near: f32) -> Option<Lot> {
        let (mx, my) = self.map.city_mid(t);
        let (x0, y0, w0, h0) = economy::book().found[t - FOUNDED].as_ref()?.rect;
        let n = self.growth.lots.iter().filter(|l| l.town == t).count() as i32;
        let pick = crate::world::hash(mx + n, my, 0x6e0);
        let (w, h) = (5 + (pick * 2.99) as i32, 5 + (pick * 7.0) as i32 % 2);
        let styles = super::studio::walls_of(economy::land_of(t));
        let style = styles[(pick * 97.0) as usize % styles.len()];
        let up = (pick * 31.0) as u8 % 2;
        let mut best: Option<(i32, Lot)> = None;
        for y in y0 - SKIRTS..y0 + h0 + SKIRTS - h {
            for x in x0 - SKIRTS..x0 + w0 + SKIRTS - w {
                let d = (x + w / 2 - mx).pow(2) + (y + h - my).pow(2);
                if best.as_ref().is_some_and(|b| b.0 <= d) {
                    continue;
                }
                if !self.far_from(x + w / 2, y + h / 2, near) || !self.lot_free(x, y, w, h) {
                    continue;
                }
                let l = Lot {
                    town: t,
                    x,
                    y,
                    w,
                    h,
                    style,
                    up,
                    folk: 0,
                };
                best = Some((d, l));
            }
        }
        best.map(|b| b.1)
    }
    /// Open, level ground with a tile to spare all round, and a street no
    /// more than a few steps from the door.
    fn lot_free(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        let m = &self.map;
        if !inb(x - 1, y - 1) || !inb(x + w, y + h + STEPS) {
            return false;
        }
        // (level with its door; a ledge under some of it is dug away)
        let lv = m.level(x + w / 2, y + h - 1);
        let mut even = 0;
        let clear = |x: i32, y: i32| {
            let i = idx(x, y);
            matches!(m.t[i], T_GRASS | T_SAND)
                && matches!(m.o[i], O_NONE | O_TREE | O_BUSH | O_FLOWERS)
                && !m.road[i]
                && !m.ramp[i]
                && m.building_at(x, y).is_none()
        };
        // (the corners first: most places fail there)
        for (a, b) in [
            (x, y),
            (x + w - 1, y),
            (x, y + h - 1),
            (x + w - 1, y + h - 1),
        ] {
            if !clear(a, b) {
                return false;
            }
        }
        for b in y..y + h {
            for a in x..x + w {
                if !clear(a, b) || m.level(a, b).abs_diff(lv) > 1 {
                    return false;
                }
                even += (m.level(a, b) == lv) as i32;
            }
        }
        if even * 3 < w * h * 2 {
            return false;
        }
        for a in x - 1..=x + w {
            if m.building_at(a, y - 1).is_some() || m.building_at(a, y + h).is_some() {
                return false;
            }
        }
        for b in y - 1..=y + h {
            if m.building_at(x - 1, b).is_some() || m.building_at(x + w, b).is_some() {
                return false;
            }
        }
        self.door_path((x, y, w, h)).is_some()
    }
    /// The shortest way over open, level ground from a house's door to a
    /// street: the tiles to be trodden into a path.
    fn door_path(&self, (x, y, w, h): (i32, i32, i32, i32)) -> Option<Vec<usize>> {
        const R: i32 = STEPS;
        const N: usize = (2 * R + 1) as usize;
        let m = &self.map;
        let (sx, sy) = (x + w / 2, y + h);
        let lv = m.level(sx, sy - 1);
        let at = |a: i32, b: i32| (b - sy + R) as usize * N + (a - sx + R) as usize;
        let mut from = [u16::MAX; N * N];
        let mut next = std::collections::VecDeque::from([(sx, sy)]);
        from[at(sx, sy)] = at(sx, sy) as u16;
        while let Some((a, b)) = next.pop_front() {
            let i = idx(a, b);
            let own = a >= x && a < x + w && b >= y && b < y + h;
            if own || m.building_at(a, b).is_some() || m.level(a, b) != lv {
                continue;
            }
            if matches!(m.t[i], T_COBBLE | T_DIRT) && m.reach[i] {
                // (back to the door)
                let (mut k, mut way) = (from[at(a, b)] as usize, vec![]);
                if (a, b) == (sx, sy) {
                    return Some(way);
                }
                loop {
                    let (u, v) = ((k % N) as i32 + sx - R, (k / N) as i32 + sy - R);
                    way.push(idx(u, v));
                    if from[k] as usize == k {
                        return Some(way);
                    }
                    k = from[k] as usize;
                }
            }
            let open = matches!(m.o[i], O_NONE | O_TREE | O_BUSH | O_FLOWERS);
            if !matches!(m.t[i], T_GRASS | T_SAND) || !open {
                continue;
            }
            for d in DIRS.iter().step_by(2) {
                let (u, v) = (a + d.0, b + d.1);
                if (u - sx).abs() > R || (v - sy).abs() > R || !inb(u, v) {
                    continue;
                }
                let k = at(u, v);
                if from[k] == u16::MAX {
                    from[k] = at(a, b) as u16;
                    next.push_back((u, v));
                }
            }
        }
        None
    }

    /// Put the house up; which building it is.
    fn lay_lot(&mut self, l: &Lot) -> usize {
        let path = self.door_path((l.x, l.y, l.w, l.h)).unwrap_or_default();
        for &i in &path {
            let c = crate::world::plan::Cell {
                t: T_DIRT,
                o: O_NONE,
                style: 0,
                ..self.map.cell(i)
            };
            self.map.set_cell(i, c);
        }
        let size = (l.x, l.y, l.w, l.h);
        let b = (self.map).plan_house(size, l.style, l.up as usize, crate::world::R_HOME);
        self.ground.stale_roofs();
        let mut at = path;
        for y in l.y - 1..=l.y + l.h {
            at.extend((l.x - 1..=l.x + l.w).map(|x| idx(x, y)));
        }
        self.redraw(&at);
        self.mini_ver += 1;
        // (whoever stood there steps out)
        for i in 1..self.ents.len() {
            let (x, y) = self.ents[i].tile();
            if (l.x..l.x + l.w).contains(&x) && (l.y..l.y + l.h).contains(&y) {
                if let Some((x, y)) = self.map.nearest_open(l.x + l.w / 2, l.y + l.h, 6) {
                    let e = &mut self.ents[i];
                    (e.x, e.y) = (x as f32, y as f32);
                    e.path.clear();
                }
            }
        }
        b
    }

    // --------------------------------------------------------- the save

    pub(crate) fn growth_lines(&self) -> Vec<String> {
        (self.growth.lots.iter())
            .map(|l| {
                let Lot {
                    town,
                    x,
                    y,
                    w,
                    h,
                    style,
                    up,
                    ..
                } = l;
                format!("{town},{x},{y},{w},{h},{style},{up}")
            })
            .collect()
    }
    /// The houses built before, put up again where there is still a town and
    /// still room.
    pub(crate) fn load_growth(&mut self, lines: &[String]) {
        for s in lines.iter().take((TOWNS - FOUNDED) * GROWN_MOST as usize) {
            let v: Vec<i32> = s.split(',').filter_map(|n| n.parse().ok()).collect();
            let [t, x, y, w, h, style, up] = v[..] else {
                continue;
            };
            let l = Lot {
                town: t.clamp(0, TOWNS as i32) as usize,
                x,
                y,
                w,
                h,
                style: style as u8,
                up: up.clamp(0, 2) as u8,
                folk: 0,
            };
            let known = (FOUNDED..TOWNS).contains(&l.town)
                && economy::there(l.town)
                && (4..=9).contains(&w)
                && (4..=9).contains(&h)
                && inb(x, y)
                && super::studio::HOUSE_STYLES.iter().any(|s| s.0 == l.style)
                && self.map.city_away(l.town, x, y) <= SKIRTS + 8;
            if known && !self.lot_stands(&l) && self.lot_free(x, y, w, h) {
                self.lay_lot(&l);
                self.growth.lots.push(l);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::studio::hand_plan;

    /// A town in the North's wilds, the player far off.
    fn founded() -> Game {
        hand_plan("", true);
        let mut g = Game::new(640);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.studio_cmd("enter");
        g.studio_cmd("trade:found:133:160:Far");
        assert!(economy::there(FOUNDED));
        g.studio_cmd("leave");
        g
    }
    fn beats(g: &mut Game, n: usize) {
        for _ in 0..n {
            g.growth_tick(3.1);
        }
    }

    #[test]
    fn a_town_that_does_well_grows_and_one_that_does_not_empties() {
        let mut g = founded();
        let (n, folk) = (g.map.buildings.len(), g.ents.len());
        let (mut told, mut k) = (vec![], 0);
        while g.sim.economy.growth[0].size < 4 && k < 200 {
            told.extend(g.sim.economy.ahead(1));
            k += 1;
        }
        println!("{k} days: {told:?}");
        assert!((6..60).contains(&k), "{k}");
        assert!(told.iter().any(|s| s.contains("Far")), "{told:?}");
        beats(&mut g, 12);
        assert_eq!(g.growth.lots.len(), 4, "{:?}", g.growth.lots);
        assert_eq!(g.map.buildings.len(), n + 4);
        assert_eq!(g.ents.len(), folk + 4);
        // in scaffolding, and in a day done
        assert!(g.scaffolded(n));
        g.time += DONE_AT;
        g.scars_now();
        assert!(!g.map.opened(n));
        // each can be walked into from the town
        let (mx, my) = g.map.city_mid(FOUNDED);
        let from = g.map.nearest_open(mx, my, 6).unwrap();
        for l in g.growth.lots.clone() {
            let (x, y) = (l.x + l.w / 2, l.y + l.h - 1);
            let p = g.map.find_path_as(from.0, from.1, x, y, 0, PERSON);
            assert!(p.is_some(), "{l:?}");
        }
        // it is not the plan's; it is the character's
        let plan = g.studio_text(false);
        let save = g.save();
        hand_plan(&plan, true);
        let mut h = Game::new(640);
        assert_eq!(h.map.buildings.len(), n);
        assert!(h.load(&save));
        assert_eq!(h.map.buildings.len(), n + 4);
        let bare = |g: &Game| {
            g.growth
                .lots
                .iter()
                .map(|l| Lot { folk: 0, ..*l })
                .collect::<Vec<_>>()
        };
        assert_eq!(bare(&h), bare(&g));
        beats(&mut h, 2);
        assert!(h.growth.lots.iter().all(|l| l.folk != 0));
        // cut off, they drift away, and the houses stand
        h.sim.economy.shut[FOUNDED] = true;
        h.sim.economy.ahead(100);
        assert_eq!(h.sim.economy.growth[0].size, 0);
        beats(&mut h, 2);
        assert!(h.growth.lots.iter().all(|l| l.folk == 0));
        assert_eq!(h.growth.lots.len(), 4);
        hand_plan("", true);
        let _ = Game::new(640);
    }

    #[test]
    fn it_grows_no_further_than_there_is_room_and_not_under_ones_nose() {
        let mut g = founded();
        g.sim.economy.growth[0].size = GROWN_MOST;
        let (mx, my) = g.map.city_mid(FOUNDED);
        (g.ents[0].x, g.ents[0].y) = (mx as f32, my as f32);
        beats(&mut g, 20);
        assert!(g.growth.lots.is_empty());
        // (but it does not wait for ever)
        beats(&mut g, PATIENCE as usize + 5);
        assert!(!g.growth.lots.is_empty());
        let far = |l: &Lot| (l.x + l.w / 2 - mx).abs().max((l.y + l.h / 2 - my).abs());
        assert!(g.growth.lots.iter().all(|l| far(l) >= 6));
        let l = g.growth.lots[0];
        // a line that makes no sense builds nothing
        let had = g.map.buildings.len();
        g.load_growth(&[
            "nonsense".into(),
            "14,1,1,400,5,1,0".into(),
            "3,100,100,5,5,1,0".into(),
            format!("14,{},{},5,5,1,0", l.x, l.y),
        ]);
        assert_eq!(g.map.buildings.len(), had);
        hand_plan("", true);
        let _ = Game::new(640);
    }
}
