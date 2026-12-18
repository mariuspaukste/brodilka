//! The train between Rome and China (`world/railway.rs` lays the line): a
//! steam locomotive at each end and two carriages between, running to a
//! timetable kept by the clock, so it needs nothing saved. It stands at
//! Roma's station a while, whistles, and runs east and north up the valley
//! into the Alps; it comes out of China's western mountains and runs on to
//! Chang'an, stands there a while, and goes back.
//!
//! Tap the train while it stands at a station to board it (the fare is ten
//! gold); you ride in a carriage, and at the other end you are set down on
//! the platform. A tap while it stands lets you step down again. No horse
//! boards a train.
use super::*;
use crate::world::railway::TUNNEL;

/// how far apart the cars run, in tiles, and how many there are (a
/// locomotive at either end)
pub const SPACING: f32 = 1.75;
pub const CARS: usize = 4;
/// seconds the train stands at each station
pub const DWELL: f32 = 24.0;
/// tiles a second, on the average over a run
pub const SPEED: f32 = 4.5;
/// the fare, in gold
pub const FARE: i64 = 10;

/// One car of the train where it is: its middle, the way it faces (a unit
/// vector along the line), and whether it is a locomotive; None while it
/// is in the tunnel.
#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub x: f32,
    pub y: f32,
    pub hx: f32,
    pub hy: f32,
    pub loco: bool,
    /// the locomotive at the head, working: smoke from its chimney
    pub leading: bool,
}

/// Where the train is in its round: standing at a station (0 Roma, 1
/// Chang'an), or running (east or west), and where its west end is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub at: Option<u8>,
    pub east: bool,
    /// the distance along the line of its west end
    pub a: f32,
    /// which leg of the round it is on (0 at Roma, 1 east, 2 at Chang'an,
    /// 3 west)
    pub leg: u8,
}

impl Game {
    /// The line's length, its end to end (the tunnel counted in).
    fn line_len(&self) -> f32 {
        self.map.rail_s.last().copied().unwrap_or(0.0)
    }

    /// Where the train is now.
    pub fn train_run(&self) -> Option<Run> {
        let l = self.line_len();
        if l <= 0.0 {
            return None;
        }
        let d = (l - SPACING * (CARS - 1) as f32).max(1.0);
        let t_run = d / SPEED;
        let cycle = 2.0 * (DWELL + t_run);
        let p = (self.time + self.night_wait).rem_euclid(cycle);
        // gathering speed and slowing again: an easing over the run
        let ease = |u: f32| u * u * (3.0 - 2.0 * u);
        Some(if p < DWELL {
            Run {
                at: Some(0),
                east: true,
                a: 0.0,
                leg: 0,
            }
        } else if p < DWELL + t_run {
            Run {
                at: None,
                east: true,
                a: d * ease((p - DWELL) / t_run),
                leg: 1,
            }
        } else if p < 2.0 * DWELL + t_run {
            Run {
                at: Some(1),
                east: false,
                a: d,
                leg: 2,
            }
        } else {
            Run {
                at: None,
                east: false,
                a: d * (1.0 - ease((p - 2.0 * DWELL - t_run) / t_run)),
                leg: 3,
            }
        })
    }

    /// The point `s` along the line, and the tile it lies on; None in the
    /// tunnel (or off the line's ends).
    pub fn line_point(&self, s: f32) -> Option<(f32, f32)> {
        let rs = &self.map.rail_s;
        let line = &self.map.railway;
        if line.len() < 2 || s < 0.0 || s > *rs.last()? {
            return None;
        }
        let k = rs.partition_point(|&v| v <= s).clamp(1, line.len() - 1);
        // between the two portals: under the mountains
        if k == self.map.rail_split {
            return None;
        }
        let (a, b) = (line[k - 1], line[k]);
        let f = ((s - rs[k - 1]) / (rs[k] - rs[k - 1]).max(1e-3)).clamp(0.0, 1.0);
        Some((
            a.0 as f32 + (b.0 - a.0) as f32 * f,
            a.1 as f32 + (b.1 - a.1) as f32 * f,
        ))
    }

    /// The cars as they stand now, west end first (in the tunnel, none of
    /// those in it).
    pub fn train_cars(&self) -> Vec<(usize, Car)> {
        let Some(run) = self.train_run() else {
            return vec![];
        };
        let moving = run.at.is_none();
        (0..CARS)
            .filter_map(|k| {
                let s = run.a + k as f32 * SPACING;
                // the line runs in steps, so smooth it over a car's length
                let pts: Vec<(f32, f32)> = [-0.5f32, 0.0, 0.5]
                    .iter()
                    .filter_map(|&o| self.line_point(s + o))
                    .collect();
                let (x, y) = self.line_point(s)?;
                let (mx, my) = (
                    pts.iter().map(|p| p.0).sum::<f32>() / pts.len() as f32,
                    pts.iter().map(|p| p.1).sum::<f32>() / pts.len() as f32,
                );
                let (ax, ay) = self.line_point(s - 0.8).unwrap_or((x, y));
                let (bx, by) = self.line_point(s + 0.8).unwrap_or((x, y));
                let (dx, dy) = (bx - ax, by - ay);
                let l = (dx * dx + dy * dy).sqrt().max(1e-3);
                let loco = k == 0 || k == CARS - 1;
                Some((
                    k,
                    Car {
                        x: mx,
                        y: my,
                        hx: dx / l,
                        hy: dy / l,
                        loco,
                        leading: moving && ((run.east && k == CARS - 1) || (!run.east && k == 0)),
                    },
                ))
            })
            .collect()
    }

    /// A tap at (wx, wy): on the train at a station, to board it; aboard
    /// and standing, to step down. True when it was taken that way.
    pub(crate) fn tap_train(&mut self, wx: f32, wy: f32) -> bool {
        let run = self.train_run();
        if let Some(car) = self.pl.aboard {
            match run.and_then(|r| r.at) {
                Some(_) => self.alight(car),
                None => self.msg("The train is running. Sit tight until it stands.", C_SYS),
            }
            return true;
        }
        let cars = self.train_cars();
        let p = &self.ents[0];
        let Some(&(k, car)) = cars.iter().find(|(_, c)| {
            (c.x - wx).abs() < 1.0
                && (c.y - wy).abs() < 1.0
                && self.seen(c.x.round() as i32, c.y.round() as i32)
        }) else {
            return false;
        };
        if p.dist(car.x, car.y) > 3.5 {
            // walk up to it first
            return false;
        }
        if run.and_then(|r| r.at).is_none() {
            self.msg("The train is running. Wait for it at a station.", C_WARN);
            return true;
        }
        if self.pl.riding {
            self.msg(
                if self.on_elephant() {
                    "No elephant boards the train. Get down, and it will wait for thee here."
                } else {
                    "No horse boards the train. Get down, and it will wait for thee here."
                },
                C_WARN,
            );
            return true;
        }
        if self.pl.ghost {
            self.msg("The guard looks straight through thee.", C_SYS);
            return true;
        }
        if self.pl.gold < FARE {
            self.msg(
                &format!("The fare is {FARE} gold, and thou hast not got it."),
                C_WARN,
            );
            return true;
        }
        self.pl.gold -= FARE;
        self.sfx_me(sfx::S_COIN);
        // a seat in the nearer carriage
        let seat = if k <= 1 { 1 } else { 2 };
        self.pl.aboard = Some(seat);
        self.cancel_activity();
        self.ents[0].path.clear();
        self.dest = None;
        let to = match run.and_then(|r| r.at) {
            Some(0) => "Chang'an",
            _ => "Roma",
        };
        self.msg(
            &format!("You pay {FARE} gold and take a seat in the carriage. The train leaves for {to} shortly."),
            C_SYS,
        );
        self.touch_ui();
        true
    }

    /// Step down from the train onto the platform beside the carriage.
    fn alight(&mut self, car: usize) {
        self.pl.aboard = None;
        let at = self
            .train_cars()
            .iter()
            .find(|(k, _)| *k == car)
            .map(|(_, c)| (c.x.round() as i32, c.y.round() as i32));
        let (cx, cy) = at.unwrap_or(self.ents[0].tile());
        // the nearest open ground off the rails: the platform
        let mut best = None;
        for r in 1..=3 {
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    if self.map.passable(x, y)
                        && !self.map.rail_at(x, y)
                        && self.map.realm(x, y) == self.map.realm(cx, cy)
                        && best.is_none()
                    {
                        best = Some((x, y));
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        let (x, y) = best.unwrap_or((cx, cy + 1));
        let p = &mut self.ents[0];
        p.x = x as f32;
        p.y = y as f32;
        p.path.clear();
        self.build_minimap();
        self.mini_ver += 1;
        self.touch_ui();
    }

    /// The train's round: whistles as it leaves and comes in, and carries
    /// whoever is aboard, setting them down at the far station.
    pub(super) fn train_tick(&mut self) {
        let Some(run) = self.train_run() else {
            return;
        };
        let was = self.train_leg;
        self.train_leg = run.leg;
        if was != run.leg && was != u8::MAX {
            // the whistle, from the locomotive at the head (or the one in)
            if let Some(&(_, c)) = self
                .train_cars()
                .iter()
                .find(|(k, _)| *k == if run.east { CARS - 1 } else { 0 })
            {
                self.sfx(sfx::S_WHISTLE, c.x, c.y);
            }
            if let Some(car) = self.pl.aboard {
                match run.at {
                    Some(st) => {
                        let name = if st == 0 { "Roma" } else { "Chang'an" };
                        self.msg(
                            &format!("The train pulls into {name}, hissing steam. You step down onto the platform."),
                            C_LORE,
                        );
                        self.alight(car);
                        return;
                    }
                    None => self.msg(
                        "The whistle shrieks, the carriage jolts, and the train pulls out.",
                        C_SYS,
                    ),
                }
            }
        }
        let Some(car) = self.pl.aboard else {
            return;
        };
        // riding: where the carriage is, or in the dark under the mountains
        let at = self
            .train_cars()
            .iter()
            .find(|(k, _)| *k == car)
            .map(|(_, c)| (c.x, c.y));
        let (x, y) = match at {
            Some(p) => p,
            None => {
                // in the tunnel: at the portal it went in by or comes out of,
                // whichever is nearer
                let s = run.a + car as f32 * SPACING;
                let split = self.map.rail_split;
                let mid = self.map.rail_s[split - 1] + TUNNEL / 2.0;
                let (tx, ty) = if s < mid {
                    self.map.railway[split - 1]
                } else {
                    self.map.railway[split]
                };
                let before = self.map.realm(self.ents[0].tile().0, self.ents[0].tile().1);
                if before != self.map.realm(tx, ty) {
                    self.msg(
                        "Dark rock thunders past the windows. Far under the mountains, the train crosses between the empires.",
                        C_LORE,
                    );
                }
                (tx as f32, ty as f32)
            }
        };
        let p = &mut self.ents[0];
        p.x = x;
        p.y = y;
        p.path.clear();
        p.running = false;
        self.dest = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_train_runs_from_roma_to_changan_and_carries_the_player() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g.pl.gold = 100;
        let line = g.map.railway.clone();
        let split = g.map.rail_split;
        assert!(split > 10 && line.len() > split + 10);
        assert_eq!(g.map.realm(line[0].0, line[0].1), R_ROME);
        assert_eq!(
            g.map.realm(line[line.len() - 1].0, line[line.len() - 1].1),
            R_CHINA
        );
        // the platforms can be walked to from the cities
        let (rx, ry, rw, _) = crate::world::empires::ROMA;
        let (px, py) = (line[3].0, line[3].1 + 1);
        assert!(g.map.find_path(rx + rw / 2, ry + 22, px, py, 0).is_some());
        let (cx, cy, cw, _) = crate::world::empires::CHANGAN;
        let q = line[line.len() - 4];
        assert!(g
            .map
            .find_path(cx + cw / 2, cy + 30, q.0, q.1 + 1, 0)
            .is_some());
        // wait at Roma's station for the train to stand there
        let (cycle_guess, mut waited) = (400.0, 0.0);
        g.time = 0.5;
        while g.train_run().unwrap().at != Some(0) && waited < cycle_guess {
            g.time += 0.5;
            waited += 0.5;
        }
        let cars = g.train_cars();
        assert_eq!(cars.len(), CARS);
        g.ents[0].x = px as f32;
        g.ents[0].y = py as f32;
        let (_, c) = cars[1];
        assert!(g.tap_train(c.x, c.y), "boarding");
        assert!(g.pl.aboard.is_some());
        assert_eq!(g.pl.gold, 100 - FARE);
        // ride: the player goes with the train, through the mountains to
        // Chang'an, and is set down on its platform
        g.train_leg = u8::MAX;
        g.train_tick();
        let mut saw_china = false;
        for _ in 0..2000 {
            g.time += 0.1;
            g.train_tick();
            let (x, y) = g.ents[0].tile();
            saw_china |= g.map.realm(x, y) == R_CHINA;
            if g.pl.aboard.is_none() {
                break;
            }
        }
        assert!(saw_china && g.pl.aboard.is_none());
        let (x, y) = g.ents[0].tile();
        assert_eq!(g.map.realm(x, y), R_CHINA);
        assert!(g.map.passable(x, y) && !g.map.rail_at(x, y));
        let end = line[line.len() - 1];
        assert!((x - end.0).abs() < 10 && (y - end.1).abs() < 4, "{x},{y}");
    }
}
