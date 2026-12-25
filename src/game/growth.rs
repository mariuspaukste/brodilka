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
use super::petitions::folk_of;
use super::rebuild::{DONE_AT, SCAFFOLD_AT};
use super::*;
use crate::economy::{self, FOUNDED, GROWN_MOST, TOWNS};

/// nothing goes up nearer the player than this, as a rule; after so many
/// looks in vain it need only not be on top of them
const OUT_OF_SIGHT: f32 = 26.0;
const PATIENCE: u32 = 80;
/// how far outside a town's bounds its houses may stand
const SKIRTS: i32 = 18;
/// how far a door may be from the street
const STEPS: i32 = 16;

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
/// What a town builds itself as a whole: at five families a market place, at
/// ten a landmark, each as its land has them (`bake/towns.rs`). By its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Work {
    pub town: usize,
    /// 0 the market place, 1 the landmark
    pub what: usize,
    pub x: i32,
    pub y: i32,
    /// how wide the square about it is (`SQUARES`)
    pub wide: i32,
    /// those who keep it (as `Lot::folk`)
    pub folk: [u32; 2],
}
/// How many families bring each; and who comes with it.
pub const WORK_AT: [u8; 2] = [5, GROWN_MOST];
const KEEPERS: [[usize; 2]; 2] = [[V_BANKER, V_FOLK], [V_GUARD, V_HEALER]];
/// a square of so many tiles, the thing itself in the middle three; or, in
/// a cramped town, only as much as it stands on
const SQUARES: [i32; 2] = [5, 3];

#[derive(Default)]
pub struct Growth {
    pub lots: Vec<Lot>,
    pub works: Vec<Work>,
    /// where its tales are told (`petitions.rs`)
    pub sites: Vec<super::petitions::Sites>,
    /// just loaded: everyone is where they live at once, seen or not
    fresh: bool,
    /// while loading: the ground of all that is to be put up again, which no
    /// path may be trodden over meanwhile
    kept: Vec<(i32, i32, i32, i32)>,
    /// and, last: that what stood before stands again, path or no path
    pathless: bool,
    check: f32,
    waited: u32,
    /// the works there was no place for (a bit each), till the studio is
    /// next shut
    pub no_room: u32,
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
        let mut works = std::mem::take(&mut self.growth.works);
        works.retain(|w| self.work_stands(w));
        self.growth.works = works;
        if self.growth.fresh {
            for t in (FOUNDED..TOWNS).filter(|&t| economy::there(t)) {
                let want = self.sim.economy.growth[t - FOUNDED].size as usize;
                let mine: Vec<usize> = (0..self.growth.lots.len())
                    .filter(|&k| self.growth.lots[k].town == t)
                    .collect();
                for (n, &k) in mine.iter().enumerate() {
                    self.settle(k, n, n < want);
                }
                self.keep_works(t);
            }
            self.growth.fresh = false;
        }
        self.petitions_tick();
        for t in (FOUNDED..TOWNS).filter(|&t| economy::there(t)) {
            let how = self.sim.economy.growth[t - FOUNDED];
            let (want, room) = (how.size as usize, how.room as usize);
            let mine: Vec<usize> = (0..self.growth.lots.len())
                .filter(|&k| self.growth.lots[k].town == t)
                .collect();
            for (n, &k) in mine.iter().enumerate() {
                self.settle(k, n, n < want);
            }
            self.keep_works(t);
            // the market place before the sixth house, or the ground is gone
            let due = (0..2).find(|&w| {
                want >= WORK_AT[w] as usize
                    && (mine.len() + 1 >= WORK_AT[w] as usize || mine.len() >= room)
                    && !(self.growth.works.iter()).any(|o| (o.town, o.what) == (t, w))
                    && self.growth.no_room & (1 << (t - FOUNDED) * 2 + w) == 0
            });
            if let Some(w) = due {
                self.work_for(t, w);
                return;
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
    fn settle(&mut self, k: usize, n: usize, lived_in: bool) {
        let l = self.growth.lots[k];
        let at = (l.x + l.w / 2, l.y + l.h);
        self.growth.lots[k].folk = {
            // (the first two are the neighbours of the tales)
            let known = folk_of(l.town);
            let name = [known[1], known[2]].get(n).copied();
            self.come_or_go(l.folk, V_FOLK, name, at, lived_in)
        };
    }
    fn come_or_go(
        &mut self,
        id: u32,
        v: usize,
        name: Option<&str>,
        (x, y): (i32, i32),
        here: bool,
    ) -> u32 {
        match (id != 0).then(|| self.find(id)).flatten() {
            Some(i) if !here => {
                let (ex, ey) = self.ents[i].tile();
                if !self.far_from(ex, ey, OUT_OF_SIGHT) {
                    return id;
                }
                self.ents[i].dead = true;
                0
            }
            Some(_) => id,
            None if here && (self.growth.fresh || self.far_from(x, y, 14.0)) => {
                let Some((x, y)) = self.map.nearest_open(x, y, 4) else {
                    return 0;
                };
                let id = self.nid();
                let named = name.map(String::from);
                let name = named.unwrap_or_else(|| self.name_folk(v, x, y));
                // (the same face each time, for those with a name of their own)
                let look = name
                    .bytes()
                    .fold(7u32, |h, b| h.wrapping_mul(31) ^ b as u32);
                let mut e = Ent::new(id, EK::Npc(v), name, x, y, 500);
                e.look = look;
                e.ai_t = self.rng.f() * 5.0;
                e.anim.vz = self.map.surface(x, y);
                self.ents.push(e);
                id
            }
            None => 0,
        }
    }

    // -------------------------------------------------------- the works

    /// Its number on the sheet (`bake/towns.rs`).
    fn work_pic(&self, w: &Work) -> usize {
        use crate::bake::towns::{LOOKS, T_MARK, T_MARKET, T_TOWNS};
        T_TOWNS + [T_MARKET, T_MARK][w.what] + LOOKS[economy::land_of(w.town)]
    }
    fn work_stands(&self, w: &Work) -> bool {
        economy::there(w.town)
            && self.map.city_away(w.town, w.x, w.y) <= SKIRTS + 8
            && self.map.obj(w.x, w.y) == O_PROP
            && self.map.res[idx(w.x, w.y)] as usize == self.work_pic(w)
    }
    fn keep_works(&mut self, t: usize) {
        let size = self.sim.economy.growth[t - FOUNDED].size;
        for k in 0..self.growth.works.len() {
            let w = self.growth.works[k];
            if w.town != t {
                continue;
            }
            // (kept up until the town is all but empty again)
            let here = size * 2 >= WORK_AT[w.what];
            for (n, v) in KEEPERS[w.what].into_iter().enumerate() {
                let at = (w.x - 1 + 2 * n as i32, w.y + 2);
                self.growth.works[k].folk[n] = {
                    // (one of the market's keepers speaks for the town)
                    let name = ((w.what, n) == (0, 1)).then(|| folk_of(t)[0]);
                    self.come_or_go(w.folk[n], v, name, at, here)
                };
            }
        }
    }
    fn work_for(&mut self, t: usize, what: usize) {
        let Some(near) = self.how_near(t) else {
            return;
        };
        let ground = |q: i32| Some((self.ground_for(t, near, q, q)?, q));
        let Some(((x, y), wide)) = SQUARES.into_iter().find_map(ground) else {
            self.growth.no_room |= 1 << ((t - FOUNDED) * 2 + what);
            return;
        };
        let w = Work {
            town: t,
            what,
            x: x + wide / 2,
            y: y + wide / 2,
            wide,
            folk: [0; 2],
        };
        self.lay_work(&w);
        self.growth.works.push(w);
        let (px, py) = self.ents[0].tile();
        if self.map.trade_region(px, py) == Some(economy::region_of(t)) {
            let name =
                crate::bake::towns::TOWN_NAMES[self.work_pic(&w) - crate::bake::towns::T_TOWNS];
            let name = name.to_lowercase();
            let s = match what {
                0 => format!(
                    "{} has a market place now, and a {name}.",
                    cap(&economy::name(t))
                ),
                _ => format!(
                    "{} has grown into a town of note: a {name} stands over it.",
                    cap(&economy::name(t))
                ),
            };
            self.msg(&s, C_LORE);
        }
    }
    fn lay_work(&mut self, w: &Work) {
        let wide = w.wide;
        let (x, y) = (w.x - wide / 2, w.y - wide / 2);
        let lv = self.map.level(w.x, y + wide - 1);
        let mut at = self.tread((x, y, wide, wide));
        for b in y..y + wide {
            for a in x..x + wide {
                let i = idx(a, b);
                let c = crate::world::plan::Cell {
                    t: T_COBBLE,
                    o: O_NONE,
                    style: 0,
                    res: 0,
                    ramp: false,
                    lv,
                    ..self.map.cell(i)
                };
                self.map.set_cell(i, c);
                at.push(i);
            }
        }
        let pic = self.work_pic(w);
        let part: Vec<(i32, i32)> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
            // (one may cut the corners of a market)
            .filter(|&(dx, dy): &(i32, i32)| w.what == 1 || dx.abs() + dy.abs() < 2)
            .collect();
        self.map.w_great(w.x, w.y, pic, false, &part);
        for (dx, dy) in part {
            self.map.reach[idx(w.x + dx, w.y + dy)] = false;
        }
        self.redraw(&at);
        self.mini_ver += 1;
        self.step_out((x, y, wide, wide));
    }

    /// How near the player town `t` may be built in just now, if at all.
    fn how_near(&mut self, t: usize) -> Option<f32> {
        let (x, y) = self.map.city_mid(t);
        self.growth.waited += 1;
        let patient = self.growth.waited < PATIENCE;
        // (seen from its middle: a town is not looked over for nothing)
        if patient && !self.far_from(x, y, OUT_OF_SIGHT) {
            return None;
        }
        self.growth.waited = 0;
        Some(if patient { OUT_OF_SIGHT } else { 9.0 })
    }

    fn build_for(&mut self, t: usize) {
        let Some(near) = self.how_near(t) else {
            return;
        };
        let lot = self.lot_for(t, near);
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

    /// The next house of town `t`, and where.
    fn lot_for(&self, t: usize, near: f32) -> Option<Lot> {
        let (mx, my) = self.map.city_mid(t);
        let n = self.growth.lots.iter().filter(|l| l.town == t).count() as i32;
        let pick = crate::world::hash(mx + n, my, 0x6e0);
        let (w, h) = (5 + (pick * 2.99) as i32, 5 + (pick * 7.0) as i32 % 2);
        let styles = super::studio::walls_of(economy::land_of(t));
        // (as big as it was to be, or as small as a house is)
        let ((x, y), (w, h)) = [(w, h), (5, 5), (4, 4)]
            .into_iter()
            .find_map(|q| Some((self.ground_for(t, near, q.0, q.1)?, q)))?;
        Some(Lot {
            town: t,
            x,
            y,
            w,
            h,
            style: styles[(pick * 97.0) as usize % styles.len()],
            up: (pick * 31.0) as u8 % 2,
            folk: 0,
        })
    }
    /// The best open ground for something so wide and deep: level, by a
    /// street, as near the middle of the town as there is any.
    fn ground_for(&self, t: usize, near: f32, w: i32, h: i32) -> Option<(i32, i32)> {
        let (mx, my) = self.map.city_mid(t);
        let (x0, y0, w0, h0) = economy::book().found[t - FOUNDED].as_ref()?.rect;
        let mut best: Option<(i32, (i32, i32))> = None;
        for y in y0 - SKIRTS..y0 + h0 + SKIRTS - h {
            for x in x0 - SKIRTS..x0 + w0 + SKIRTS - w {
                let d = (x + w / 2 - mx).pow(2) + (y + h - my).pow(2);
                if best.is_none_or(|b| d < b.0)
                    && self.far_from(x + w / 2, y + h / 2, near)
                    && self.lot_free(x, y, w, h)
                {
                    best = Some((d, (x, y)));
                }
            }
        }
        best.map(|b| b.1)
    }
    /// Open, level ground with a tile to spare all round, and a street no
    /// more than a few steps from the door.
    fn lot_free(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        self.lot_clear(x, y, w, h)
            && (self.growth.pathless || self.door_path((x, y, w, h)).is_some())
    }
    /// The ground alone: open, near enough level, nothing built against it.
    fn lot_clear(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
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
        true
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
            let kept = |r: &(i32, i32, i32, i32)| {
                (r.0..r.0 + r.2).contains(&a) && (r.1..r.1 + r.3).contains(&b)
            };
            if !matches!(m.t[i], T_GRASS | T_SAND) || !open || self.growth.kept.iter().any(kept) {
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

    /// Tread the path from there to the street.
    fn tread(&mut self, r: (i32, i32, i32, i32)) -> Vec<usize> {
        let path = self.door_path(r).unwrap_or_default();
        for &i in &path {
            let c = crate::world::plan::Cell {
                t: T_DIRT,
                o: O_NONE,
                style: 0,
                ..self.map.cell(i)
            };
            self.map.set_cell(i, c);
        }
        path
    }
    /// Whoever stands where something has been built steps out of it.
    fn step_out(&mut self, (x, y, w, h): (i32, i32, i32, i32)) {
        for i in 1..self.ents.len() {
            let (a, b) = self.ents[i].tile();
            if (x..x + w).contains(&a) && (y..y + h).contains(&b) {
                if let Some((a, b)) = self.map.nearest_open(x + w / 2, y + h, 6) {
                    let e = &mut self.ents[i];
                    (e.x, e.y) = (a as f32, b as f32);
                    e.path.clear();
                }
            }
        }
    }

    /// Put the house up; which building it is.
    fn lay_lot(&mut self, l: &Lot) -> usize {
        let path = self.tread((l.x, l.y, l.w, l.h));
        let size = (l.x, l.y, l.w, l.h);
        let b = (self.map).plan_house(size, l.style, l.up as usize, crate::world::R_HOME);
        self.ground.stale_roofs();
        let mut at = path;
        for y in l.y - 1..=l.y + l.h {
            at.extend((l.x - 1..=l.x + l.w).map(|x| idx(x, y)));
        }
        self.redraw(&at);
        self.mini_ver += 1;
        self.step_out(size);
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
                let town = economy::kept_as(*town);
                format!("{town},{x},{y},{w},{h},{style},{up}")
            })
            .chain((self.growth.works.iter()).map(|w| {
                format!(
                    "{},{},{},{},{}",
                    economy::kept_as(w.town),
                    w.what,
                    w.x,
                    w.y,
                    w.wide
                )
            }))
            .chain(self.growth.sites.iter().map(|s| s.line()))
            .collect()
    }
    /// The houses built before, put up again where there is still a town and
    /// still room.
    pub(crate) fn load_growth(&mut self, lines: &[String]) {
        // (a path to one may go by another, and that by a third: whatever
        // finds no way yet is tried again, for as long as any is found)
        self.growth.fresh = true;
        let ground = |s: &String| {
            let v: Vec<i32> = s.split(',').filter_map(|n| n.parse().ok()).collect();
            match v[..] {
                [_, _, x, y, wide] => Some((x - wide / 2, y - wide / 2, wide, wide)),
                [_, x, y, w, h, ..] if v.len() == 7 => Some((x, y, w, h)),
                _ => None,
            }
        };
        self.growth.kept = lines.iter().filter_map(ground).collect();
        // (the market and the landmark first: a house may have been built
        // right against one, but neither right against a house)
        let mut lines = lines.to_vec();
        lines.sort_by_key(|s| s.split(',').count() != 5);
        let mut left = self.lay_lines(&lines);
        loop {
            let more = self.lay_lines(&left);
            if more.is_empty() || more.len() == left.len() {
                break;
            }
            left = more;
        }
        // (paths trodden in another order may have left one without its own)
        self.growth.pathless = true;
        self.lay_lines(&left);
        self.growth.pathless = false;
        self.growth.kept.clear();
    }
    fn lay_lines(&mut self, lines: &[String]) -> Vec<String> {
        let mut left = vec![];
        for s in lines
            .iter()
            .take((TOWNS - FOUNDED) * (GROWN_MOST as usize + 3))
        {
            let v: Vec<i32> = s.split(',').filter_map(|n| n.parse().ok()).collect();
            if v.len() > 7 {
                self.growth.sites.extend(super::petitions::Sites::parse(&v));
                continue;
            }
            let kept = |t: i32| economy::kept_town(t.max(0) as usize) as i32;
            if let [t, what, x, y, wide] = v[..] {
                let t = kept(t);
                let known = (FOUNDED as i32..TOWNS as i32).contains(&t)
                    && economy::there(t as usize)
                    && (0..2).contains(&what)
                    && SQUARES.contains(&wide)
                    && inb(x, y)
                    && self.map.city_away(t as usize, x, y) <= SKIRTS + 8;
                if !known {
                    continue;
                }
                let w = Work {
                    town: t as usize,
                    what: what as usize,
                    x,
                    y,
                    wide,
                    folk: [0; 2],
                };
                let r = wide / 2;
                if self.work_stands(&w) {
                } else if self.lot_free(x - r, y - r, wide, wide) {
                    self.lay_work(&w);
                    self.growth.works.push(w);
                } else {
                    left.push(s.clone());
                }
                continue;
            }
            let [t, x, y, w, h, style, up] = v[..] else {
                continue;
            };
            let l = Lot {
                town: kept(t) as usize,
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
            if !known || self.lot_stands(&l) {
                continue;
            }
            if self.lot_free(x, y, w, h) {
                self.lay_lot(&l);
                self.growth.lots.push(l);
            } else {
                left.push(s.clone());
            }
        }
        left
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

    #[test]
    fn a_grown_town_has_its_market_place_and_its_landmark() {
        for (x, y, what) in [
            (133, 160, "market cross"),
            (43, 1060, "tea pavilion"),
            (142, 241, "garlanded well"),
            (124, 376, "shaded cistern"),
            (34, 628, "round market"),
        ] {
            hand_plan("", true);
            let mut g = Game::new(640);
            g.create("Sim", false, 0, "warrior", [0, 0, 0]);
            g.studio_cmd("enter");
            g.studio_cmd(&format!("look:{x}:{y}"));
            g.studio_cmd(&format!("trade:found:{x}:{y}:Far"));
            assert!(economy::there(FOUNDED), "{what}");
            g.studio_cmd("leave");
            g.sim.economy.growth[0].size = 5;
            beats(&mut g, 14);
            assert_eq!(g.growth.works.len(), 1, "{what}");
            assert_eq!(g.growth.works[0].what, 0);
            g.sim.economy.growth[0].size = GROWN_MOST;
            beats(&mut g, 14);
            println!(
                "{what}: {} houses, {:?}",
                g.growth.lots.len(),
                g.growth.works
            );
            assert_eq!(g.growth.works.len(), 2, "{what}");
            // one can walk up to each, and find its keepers there
            let (mx, my) = g.map.city_mid(FOUNDED);
            let from = g.map.nearest_open(mx, my, 6).unwrap();
            for w in g.growth.works.clone() {
                assert!(w.folk.iter().all(|&f| f != 0), "{what} {w:?}");
                assert!(!g.map.passable(w.x, w.y));
                let p = (g.map).find_path_as(from.0, from.1, w.x, w.y + 2, 0, PERSON);
                assert!(p.is_some(), "{what} {w:?}");
            }
            // kept, and there again
            let (plan, save) = (g.studio_text(false), g.save());
            hand_plan(&plan, true);
            let mut h = Game::new(640);
            assert!(h.load(&save));
            let at = |g: &Game| {
                let mut v: Vec<_> = (g.growth.works.iter())
                    .map(|w| (w.what, w.x, w.y))
                    .collect();
                v.sort();
                (v, g.growth.lots.len())
            };
            assert_eq!(at(&h), at(&g), "{what}");
        }
        hand_plan("", true);
        let _ = Game::new(640);
    }
}
