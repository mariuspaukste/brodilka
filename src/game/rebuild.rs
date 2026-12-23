//! The town mends: what fire, a tornado, an earthquake or a blast has
//! wrecked is put back. A wrecked house stands open a while, then
//! scaffolding of poles and planks goes up about it; within the day after,
//! it has its roof again and its rooms furnished, the char is scrubbed off
//! its floor, the felled trees stand again, the stalls and fences are
//! mended. It is done out of sight: nothing is put back while the player is
//! close by.
use super::*;

/// when, after the damage, the scaffolding goes up and the work is done
pub const SCAFFOLD_AT: f32 = crate::sim::DAY * 0.3;
pub const DONE_AT: f32 = crate::sim::DAY;
/// nothing is put back nearer the player than this
const OUT_OF_SIGHT: f32 = 26.0;

/// What has been wrecked, and what it was.
#[derive(Default)]
pub struct Scars {
    /// each tile changed: what stood on it (object, style, res), and when
    pub tiles: std::collections::HashMap<usize, (u8, u8, u8, f32)>,
    /// each house opened to the sky, and when
    pub houses: Vec<(usize, f32)>,
    check: f32,
}

impl Game {
    /// Tile `i` is about to be wrecked: remember what was there.
    pub fn scar(&mut self, i: usize) {
        let t = self.time;
        let (o, s, r) = (self.map.o[i], self.map.style[i], self.map.res[i]);
        self.scars.tiles.entry(i).or_insert((o, s, r, t));
    }

    /// Open house `h` to the sky, remembering it for mending.
    pub fn open_house(&mut self, h: usize) {
        let h = self.map.house_of(h);
        if !self.scars.houses.iter().any(|&(k, _)| k == h) {
            self.scars.houses.push((h, self.time));
        }
        self.map.open_up(h);
    }

    /// Is house `b` (of its house) under scaffolding now?
    pub fn scaffolded(&self, b: usize) -> bool {
        let h = self.map.house_of(b);
        self.scars
            .houses
            .iter()
            .any(|&(k, t)| k == h && self.time - t >= SCAFFOLD_AT)
    }

    pub(super) fn rebuild_tick(&mut self, dt: f32) {
        self.scars.check -= dt;
        if self.scars.check > 0.0 {
            return;
        }
        self.scars.check = 3.0;
        if self.scars.tiles.is_empty() && self.scars.houses.is_empty() {
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let (ptx, pty) = self.ents[0].tile();
        let realm = self.map.realm(ptx, pty);
        let now = self.time;
        let away = |x: f32, y: f32, m: &Map| {
            m.realm(x as i32, y as i32) != realm || (x - px).hypot(y - py) > OUT_OF_SIGHT
        };
        // the houses, roof and all, and the tiles inside them
        let mut done = vec![];
        for &(h, t) in &self.scars.houses {
            let b = &self.map.buildings[h];
            let (cx, cy) = (b.x as f32 + b.w as f32 / 2.0, b.y as f32 + b.h as f32 / 2.0);
            if now - t >= DONE_AT && away(cx, cy, &self.map) {
                done.push(h);
            }
        }
        for h in done {
            self.scars.houses.retain(|&(k, _)| k != h);
            for k in 0..self.map.buildings.len() {
                if self.map.house_of(k) != h {
                    continue;
                }
                if k < self.map.open.len() {
                    self.map.open[k] = false;
                }
                if k < self.blaze.gutted.len() {
                    self.blaze.gutted[k] = false;
                }
                if k < self.twisters.torn.len() {
                    self.twisters.torn[k] = false;
                }
                if k < self.twisters.wear_len() {
                    self.twisters.unwear(k);
                }
                let b = &self.map.buildings[k];
                let (bx, by, bw, bh) = (b.x, b.y, b.w, b.h);
                for y in by..by + bh {
                    for x in bx..bx + bw {
                        self.mend(idx(x, y), true);
                    }
                }
            }
            self.mini_ver += 1;
        }
        // the rest, a tile at a time, out of sight
        let ripe: Vec<usize> = self
            .scars
            .tiles
            .iter()
            .filter(|(&i, &(_, _, _, t))| {
                let (x, y) = ((i % W as usize) as f32, (i / W as usize) as f32);
                now - t >= DONE_AT
                    && away(x, y, &self.map)
                    && self
                        .map
                        .building_at(x as i32, y as i32)
                        .is_none_or(|b| !self.map.opened(b))
                    && self.blaze.burning.iter().all(|f| idx(f.x, f.y) != i)
            })
            .map(|(&i, _)| i)
            .take(400)
            .collect();
        for i in ripe {
            self.mend(i, false);
        }
    }

    /// Put tile `i` back as it was (inside a house mended with it, or on its
    /// own).
    fn mend(&mut self, i: usize, house: bool) {
        if let Some((o, s, r, _)) = self.scars.tiles.remove(&i) {
            self.map.o[i] = o;
            self.map.style[i] = s;
            self.map.res[i] = r;
        }
        if !self.blaze.char.is_empty() {
            self.blaze.char[i] = 0;
        }
        let _ = house;
    }

    /// What is ripe for mending is mended now.
    #[cfg(test)]
    pub(super) fn scars_now(&mut self) {
        self.scars.check = 0.0;
        self.rebuild_tick(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burnt_house_is_scaffolded_then_rebuilt_once_out_of_sight() {
        let mut g = Game::new(1997);
        g.create("Mason", false, 0, "warrior", [0, 0, 0]);
        g.force_weather = Some(sky::Weather::Clear);
        g.update(1.0 / 60.0);
        let (sx, sy) = g.map.start;
        let (h, x, y) = g
            .map
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| b.part_of.is_none() && b.w >= 6 && b.style < WALL_CASTLE)
            .min_by_key(|(_, b)| (b.x - sx).abs() + (b.y - sy).abs())
            .map(|(k, b)| (k, b.x + b.w / 2, b.y + b.h / 2))
            .unwrap();
        let furniture = |g: &Game| {
            let b = &g.map.buildings[h];
            (b.y..b.y + b.h)
                .flat_map(|yy| (b.x..b.x + b.w).map(move |xx| (xx, yy)))
                .filter(|&(xx, yy)| {
                    !matches!(g.map.obj(xx, yy), O_NONE | O_RUBBLE | O_WALL | O_DOOR)
                })
                .count()
        };
        let before = furniture(&g);
        g.blaze.brigade_t = f32::MAX;
        g.ignite(x, y, false);
        for _ in 0..(240 * 10) {
            g.update(1.0 / 10.0);
            if g.map.opened(h) && g.blaze.burning.is_empty() {
                break;
            }
        }
        assert!(g.map.opened(h), "burnt out");
        // a while on: scaffolding
        g.time += SCAFFOLD_AT;
        assert!(g.scaffolded(h));
        // the player stands by: nothing is done in front of them
        g.time += DONE_AT;
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32 + 8.0;
        for _ in 0..40 {
            g.update(0.1);
        }
        assert!(g.map.opened(h), "not in front of the player");
        // and away
        g.ents[0].x = (x + 60) as f32;
        for _ in 0..40 {
            g.update(0.1);
        }
        assert!(!g.map.opened(h), "rebuilt");
        assert!(g.blaze.charred(idx(x, y)) == 0.0);
        assert_eq!(furniture(&g), before, "furnished again");
    }
}
