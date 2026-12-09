//! The railway between the empires: a line of steel laid from Roma's
//! station east and north up the valley to the Alps, where it goes into the
//! mountain through a portal of dressed stone; it comes out again through
//! China's western mountains and runs east to Chang'an's station. Under
//! the mountains the line crosses the seam between the realms, the one way
//! through it that is not a moongate (`game/train.rs` runs the trains).
//!
//! Along the line the land is cut level with the rails, the trees cleared
//! back from it; it crosses the Tiber on a bridge and passes under one of
//! the aqueduct's arches. Each station is a platform of flagstones beside
//! the line, lamps and the porters' crates on it.
use super::empires::EMP_Y0;
use super::*;

/// the distance, in tiles, the train runs in the dark under the mountains
/// between Rome's portal and China's
pub const TUNNEL: f32 = 14.0;
/// how many of the line's tiles at each end lie along its platform
pub const PLATFORM: usize = 8;
/// Roma's station, where the line begins, and its way east to the valley
const ROME_LINE: [(i32, i32); 3] = [(90, 670), (97, 670), (103, 664)];
/// Chang'an's station, where the line ends, coming from the west
const CHINA_END: (i32, i32) = (152, 682);
/// where the line may go into the mountains: north of this row in Rome
/// (the Alps), west of this column in China (its western range)
const ALPS: i32 = 618;
const WEST_RANGE: i32 = 138;

/// the tiles from a to b, one step at a time (diagonal steps allowed)
fn raster(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
    (0..=n)
        .map(|k| {
            (
                a.0 + ((b.0 - a.0) as f32 * k as f32 / n as f32).round() as i32,
                a.1 + ((b.1 - a.1) as f32 * k as f32 / n as f32).round() as i32,
            )
        })
        .collect()
}

impl Map {
    /// Is there rail on this tile?
    pub fn rail_at(&self, x: i32, y: i32) -> bool {
        inb(x, y) && self.rail[idx(x, y)] != 0
    }

    /// Lay the line, before the empires' land is terraced: the land under
    /// it and beside it is brought down level (`elev`). Returns the tiles
    /// that must lie at the line's level: its own, and the platforms.
    pub(super) fn railway(&mut self, elev: &mut [f32]) -> Vec<(i32, i32)> {
        // Rome: east from the station, then north up the valley until the
        // Alps stand in the way
        let mut rome: Vec<(i32, i32)> = vec![];
        for w in ROME_LINE.windows(2) {
            for p in raster(w[0], w[1]) {
                if rome.last() != Some(&p) {
                    rome.push(p);
                }
            }
        }
        // (through any hill on the way, cut through: the portal is where
        // the Alps themselves begin)
        let (x, mut y) = *rome.last().unwrap();
        loop {
            y -= 1;
            if y <= EMP_Y0 + 1 || (y <= ALPS && self.t[idx(x, y)] == T_MOUNT) {
                break;
            }
            rome.push((x, y));
        }
        let rome_portal = (x, y);
        // China: from its western mountains east to the station
        let (mut x, y) = CHINA_END;
        let mut china = vec![];
        loop {
            china.push((x, y));
            x -= 1;
            if x <= empires::EMP_SPLIT + 4 || (x <= WEST_RANGE && self.t[idx(x, y)] == T_MOUNT) {
                break;
            }
        }
        let china_portal = (x, y);
        china.reverse();
        let mut level = vec![];
        for &p in rome.iter().chain(china.iter()) {
            self.lay(elev, p, &mut level);
        }
        self.portal(elev, rome_portal, rome[rome.len() - 1]);
        self.portal(elev, china_portal, china[0]);
        // the rails' ways, from each tile to the next
        for line in [&rome, &china] {
            for w in line.windows(2) {
                let (a, b) = (w[0], w[1]);
                let d = (b.0 - a.0, b.1 - a.1);
                if let Some(k) = DIRS.iter().position(|&q| q == d) {
                    self.rail[idx(a.0, a.1)] |= 1 << k;
                    self.rail[idx(b.0, b.1)] |= 1 << ((k + 4) % 8);
                }
            }
        }
        // into the portals
        for (end, portal) in [
            (rome[rome.len() - 1], rome_portal),
            (china[0], china_portal),
        ] {
            let d = (portal.0 - end.0, portal.1 - end.1);
            if let Some(k) = DIRS.iter().position(|&q| q == d) {
                self.rail[idx(end.0, end.1)] |= 1 << k;
            }
        }
        // the platforms: south of the line at each station, flagged,
        // lamps and crates along their back edge
        let rome_platform: Vec<(i32, i32)> = rome[..PLATFORM].to_vec();
        let china_platform: Vec<(i32, i32)> = china[china.len() - PLATFORM..].to_vec();
        for (k, &(x, y)) in rome_platform
            .iter()
            .chain(china_platform.iter())
            .enumerate()
        {
            for dy in 1..=2 {
                let i = idx(x, y + dy);
                self.t[i] = T_COBBLE;
                self.o[i] = O_NONE;
                self.road[i] = false;
                elev[i] = 0.42;
                level.push((x, y + dy));
            }
            let i = idx(x, y + 3);
            if !matches!(self.t[i], T_WATER | T_MOUNT | T_VOID) && self.o[i] != O_WALL {
                self.o[i] = match k % PLATFORM {
                    1 | 6 => O_LAMP,
                    3 => O_CRATE,
                    4 => O_BARREL,
                    _ => self.o[i],
                };
            }
        }
        // the line in order, and the distance along it to each tile
        self.rail_split = rome.len();
        self.railway = rome.iter().chain(china.iter()).copied().collect();
        let mut s = 0.0;
        self.rail_s = vec![];
        for (k, &(x, y)) in self.railway.iter().enumerate() {
            if k == self.rail_split {
                s += TUNNEL;
            } else if k > 0 {
                let (px, py) = self.railway[k - 1];
                s += (((x - px).pow(2) + (y - py).pow(2)) as f32).sqrt();
            }
            self.rail_s.push(s);
        }
        let (rx, ry) = rome[3];
        let (cx, cy) = china[china.len() - 4];
        self.pois.push(("Roma station", rx, ry + 1));
        self.pois.push(("Chang'an station", cx, cy + 1));
        self.pois
            .push(("Railway tunnel", rome_portal.0, rome_portal.1 + 1));
        self.pois
            .push(("Railway tunnel", china_portal.0 + 1, china_portal.1));
        level
    }

    /// The line over one tile: ballast (a bridge over water), the trees and
    /// stones cleared from it and from beside it, the ground brought down
    /// level; under the aqueduct, one of its arches stands open.
    fn lay(&mut self, elev: &mut [f32], (x, y): (i32, i32), level: &mut Vec<(i32, i32)>) {
        let i = idx(x, y);
        self.t[i] = match self.t[i] {
            T_WATER | T_BRIDGE => T_BRIDGE,
            _ => T_DIRT,
        };
        self.o[i] = O_NONE;
        self.style[i] = 0;
        self.road[i] = true;
        elev[i] = 0.42;
        level.push((x, y));
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if !inb(nx, ny) {
                continue;
            }
            let j = idx(nx, ny);
            if matches!(self.o[j], O_TREE | O_BUSH | O_BOULDER | O_FLOWERS) {
                self.o[j] = O_NONE;
            }
            if self.t[j] == T_MOUNT {
                self.t[j] = T_DIRT;
            }
            if !matches!(self.t[j], T_WATER | T_BRIDGE | T_VOID) && self.o[j] != O_WALL {
                elev[j] = elev[j].min(0.5);
            }
        }
    }

    /// The tunnel's portal at `at`, the line coming to it from `from`: a
    /// face of dressed stone with the dark arch in it, the mountain round
    /// and behind it.
    fn portal(&mut self, elev: &mut [f32], at: (i32, i32), from: (i32, i32)) {
        let (dx, dy) = (at.0 - from.0, at.1 - from.1);
        let (px, py) = (-dy, dx);
        for (x, y) in [
            (at.0 + px, at.1 + py),
            (at.0 - px, at.1 - py),
            (at.0 + dx, at.1 + dy),
            (at.0 + dx + px, at.1 + dy + py),
            (at.0 + dx - px, at.1 + dy - py),
        ] {
            if inb(x, y) && self.t[idx(x, y)] != T_VOID {
                let i = idx(x, y);
                self.t[i] = T_MOUNT;
                self.o[i] = O_NONE;
                elev[i] = elev[i].max(0.72);
            }
        }
        let i = idx(at.0, at.1);
        self.t[i] = T_COBBLE;
        self.o[i] = O_WALL;
        self.style[i] = WALL_TUNNEL;
        self.road[i] = false;
    }
}
