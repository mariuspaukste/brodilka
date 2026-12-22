//! Stairs: where a building's flights go, and what they are built as.
//!
//! A building raised by storeys (`Map::add_floors`) gets its flights once
//! its walls are thinned and its furniture set back against them
//! (`thin_walls_from`), so they can be fitted to the room as it will stand.
//! Every house finds its own: a flight runs along the back wall or the left,
//! climbs from the room to a wall, or turns about its newel in a corner; a
//! ladder leans on the wall up to a loft. Each flight leaves its room whole
//! (every free tile still reached from the door, or from the stairs coming
//! up) and its foot clear to step onto.
//!
//! The style of a stairs tile (`O_STAIRS`) says which way it leads from the
//! floor it stands on (`STAIR_UP`, `STAIR_DOWN`), which way the flight
//! climbs (`STAIR_WEST`, else north), whether it runs on over the tile
//! behind (`STAIR_LONG`, the head being an `O_FLIGHT`), and what it is built
//! as (`stair_kind`).
//!
//! What it is built as follows the house:
//!
//! - **timber**, the North's: a flight of planks with a handrail;
//! - **stone**, dressed blocks: Rome, the villas, the dwarves, the desert's
//!   tower houses (each in its own stone, `render/stairs.rs`);
//! - **a stone spiral**, winding about its newel: the mage's tower, the
//!   dwarves' halls, the gothic and the castles;
//! - **a timber spiral**: the elves';
//! - **an iron spiral**, wrought and painted: Velaquara's shops and towers;
//! - **a ladder**, up to a loft or the top of a tower: the pagodas, the
//!   tower houses' roofs, now and then an attic;
//! - **a lacquered stair**, steep and red-railed: China's houses.
use super::*;

/// the flight climbs toward -x (west) rather than -y (north)
pub const STAIR_WEST: u8 = 4;
/// the foot of a flight two tiles long: its head is the `O_FLIGHT` tile
/// behind it (north, or west)
pub const STAIR_LONG: u8 = 8;
/// the bits of a stairs tile's style that say what it is built as
pub const STAIR_KIND: u8 = 0x70;
pub const SK_TIMBER: u8 = 0;
pub const SK_STONE: u8 = 1;
pub const SK_SPIRAL: u8 = 2;
pub const SK_LADDER: u8 = 3;
pub const SK_IRON: u8 = 4;
pub const SK_RED: u8 = 5;
pub const SK_WSPIRAL: u8 = 6;

/// What a stairs (or flight head) tile is built as.
pub fn stair_kind(style: u8) -> u8 {
    (style & STAIR_KIND) >> 4
}
/// Does this kind wind about a newel (one tile, any way in)?
pub fn winds(kind: u8) -> bool {
    matches!(kind, SK_SPIRAL | SK_IRON | SK_WSPIRAL)
}

/// A flight as laid out: its foot (where it is stepped onto, on both
/// storeys), its head behind it if it is long, which way it climbs, what
/// it is built of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub foot: (i32, i32),
    pub head: Option<(i32, i32)>,
    pub west: bool,
    pub kind: u8,
}

impl Flight {
    fn tiles(&self) -> impl Iterator<Item = (i32, i32)> {
        std::iter::once(self.foot).chain(self.head)
    }
    /// The tile it is climbed from on the storey below: before its foot,
    /// against the way it climbs (any side, for a spiral).
    fn approach(&self) -> Option<(i32, i32)> {
        if winds(self.kind) {
            return None;
        }
        let (x, y) = self.foot;
        Some(if self.west { (x + 1, y) } else { (x, y + 1) })
    }
    fn style(&self, dir: u8) -> u8 {
        dir | if self.west { STAIR_WEST } else { 0 }
            | if self.head.is_some() { STAIR_LONG } else { 0 }
            | (self.kind << 4)
    }
}

/// A small hash of a building's place, for its own choices.
fn h(bx: i32, by: i32, k: u32) -> u32 {
    let mut v = (bx as u32).wrapping_mul(0x9e37_79b1)
        ^ (by as u32).wrapping_mul(0x85eb_ca77)
        ^ k.wrapping_mul(0xc2b2_ae3d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2c1b_3c6d);
    v ^= v >> 12;
    v
}

impl Map {
    /// What the flight from storey `k` of building `b` is built as.
    fn stair_kind_for(&self, b: usize, k: usize) -> u8 {
        let bd = &self.buildings[b];
        let r = h(bd.x, bd.y, k as u32 + 11) % 100;
        let top = k + 1 == bd.floors.len();
        let many = bd.floors.len() >= 2;
        match bd.style & 0x7f {
            // the pagoda's shrine storeys, one over another: ladders, and
            // now and then a lacquered stair
            WALL_PAGODA => {
                if r < 70 {
                    SK_LADDER
                } else {
                    SK_RED
                }
            }
            WALL_CHINA | WALL_CHPALACE | WALL_JIANGNAN | WALL_MINNAN => {
                if top && many && r < 50 {
                    SK_LADDER
                } else if r < 85 {
                    SK_RED
                } else {
                    SK_TIMBER
                }
            }
            WALL_ROMAN | WALL_MARBLE => {
                if r < 70 {
                    SK_STONE
                } else if top && many {
                    SK_LADDER
                } else {
                    SK_TIMBER
                }
            }
            WALL_DWARF => {
                if r < 55 {
                    SK_STONE
                } else {
                    SK_SPIRAL
                }
            }
            // the desert's tower houses: mud-plastered flights, and a
            // ladder up to the room on the roof
            WALL_TOWERHOUSE => {
                if top && many && r < 60 {
                    SK_LADDER
                } else {
                    SK_STONE
                }
            }
            WALL_VILLA | WALL_VPALACE => {
                if r < 65 {
                    SK_STONE
                } else {
                    SK_IRON
                }
            }
            WALL_VTOWER => {
                if r < 70 {
                    SK_IRON
                } else {
                    SK_TIMBER
                }
            }
            WALL_SHOP => match r {
                0..=44 => SK_TIMBER,
                45..=79 => SK_IRON,
                80..=89 => SK_STONE,
                _ => SK_LADDER,
            },
            WALL_ELVEN => SK_WSPIRAL,
            WALL_GOTHIC | WALL_ABBEY | WALL_CASTLE | WALL_TOWER | WALL_TEMPLE | WALL_PALACE => {
                SK_SPIRAL
            }
            WALL_HAVELI => {
                if r < 75 {
                    SK_STONE
                } else {
                    SK_SPIRAL
                }
            }
            // the North's timber houses
            _ => match bd.vendor {
                V_MAGE => SK_SPIRAL,
                V_LIBRARIAN => {
                    if r < 50 {
                        SK_LADDER
                    } else {
                        SK_TIMBER
                    }
                }
                _ if top && many && r < 40 => SK_LADDER,
                _ if r < 12 => SK_WSPIRAL,
                _ => SK_TIMBER,
            },
        }
    }

    /// The object and style at local (x, y) of building `b` on storey `f`.
    fn st_at(&self, b: usize, f: usize, x: i32, y: i32) -> (u8, u8) {
        let bd = &self.buildings[b];
        if f == 0 {
            let i = idx(bd.x + x, bd.y + y);
            (self.o[i], self.style[i])
        } else {
            let k = (y * bd.w + x) as usize;
            let fl = &bd.floors[f - 1];
            (fl.o[k], fl.style[k])
        }
    }
    fn st_put(&mut self, b: usize, f: usize, x: i32, y: i32, o: u8, style: u8) {
        let (bx, by, w) = {
            let bd = &self.buildings[b];
            (bd.x, bd.y, bd.w)
        };
        if f == 0 {
            let i = idx(bx + x, by + y);
            self.o[i] = o;
            self.style[i] = style;
        } else {
            let k = (y * w + x) as usize;
            let fl = &mut self.buildings[b].floors[f - 1];
            fl.o[k] = o;
            fl.style[k] = style;
        }
    }

    /// The room's tiles in local coordinates: lo..=xhi, lo..=yhi.
    fn room_span(&self, b: usize) -> (i32, i32, i32) {
        let bd = &self.buildings[b];
        let lo = if bd.thin() { 0 } else { 1 };
        (lo, bd.w - 1 - lo, bd.h - 1 - lo)
    }

    /// Tiles of building `b` that must stay clear of stairs on storey `f`:
    /// its doorways and the steps just inside them (and the doors into the
    /// rooms built onto it), and where its folk stand.
    pub(super) fn keep_clear(&self, b: usize, f: usize) -> Vec<(i32, i32)> {
        let bd = &self.buildings[b];
        let (bx, by) = (bd.x, bd.y);
        let mut v = vec![];
        if f == 0 {
            for y in -1..=bd.h {
                for x in -1..=bd.w {
                    if self.obj(bx + x, by + y) == O_DOOR {
                        v.push((x, y));
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            v.push((x + dx, y + dy));
                            v.push((x + 2 * dx, y + 2 * dy));
                        }
                    }
                }
            }
            for &(_, nx, ny) in &self.npcs {
                v.push((nx - bx, ny - by));
            }
        }
        for &(_, gx, gy, gf) in &self.guests {
            if gf as usize == f {
                v.push((gx - bx, gy - by));
            }
        }
        v
    }

    /// Is every free tile of storey `f` reached from where one comes onto
    /// it (its doors, or the stairs up to it), stepping along x and y?
    fn storey_whole(&self, b: usize, f: usize) -> bool {
        let (lo, xhi, yhi) = self.room_span(b);
        let bd = &self.buildings[b];
        let open = |x: i32, y: i32| {
            x >= lo && y >= lo && x <= xhi && y <= yhi && {
                let (o, _) = self.st_at(b, f, x, y);
                !blocks(o)
            }
        };
        let mut seeds = vec![];
        for y in lo..=yhi {
            for x in lo..=xhi {
                let (o, s) = self.st_at(b, f, x, y);
                let start = if f == 0 {
                    // on or just inside a door
                    [(0, 0), (0, 1), (0, -1), (1, 0), (-1, 0)]
                        .iter()
                        .any(|&(dx, dy)| self.obj(bd.x + x + dx, bd.y + y + dy) == O_DOOR)
                } else {
                    o == O_STAIRS && s & STAIR_DOWN != 0
                };
                if start && open(x, y) {
                    seeds.push((x, y));
                }
            }
        }
        if seeds.is_empty() {
            return f == 0;
        }
        let mut seen = vec![false; (bd.w * bd.h) as usize];
        for &(x, y) in &seeds {
            seen[(y * bd.w + x) as usize] = true;
        }
        let mut todo = seeds;
        while let Some((x, y)) = todo.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if open(nx, ny) && !seen[(ny * bd.w + nx) as usize] {
                    seen[(ny * bd.w + nx) as usize] = true;
                    todo.push((nx, ny));
                }
            }
        }
        (lo..=yhi).all(|y| (lo..=xhi).all(|x| !open(x, y) || seen[(y * bd.w + x) as usize]))
    }

    /// The flights a building of kind `kind` could take from storey `f` to
    /// the one above, best first for this house.
    fn flight_choices(&self, b: usize, f: usize, kind: u8) -> Vec<Flight> {
        let (lo, xhi, yhi) = self.room_span(b);
        // (the east column stands behind the east wall, which hides
        // whatever is set there: the stairs keep a step in from it)
        let xhi = xhi - 1;
        let bd = &self.buildings[b];
        let mut v: Vec<(u32, Flight)> = vec![];
        let mut add = |score: u32, fl: Flight| {
            let jitter = h(
                bd.x + fl.foot.0,
                bd.y + fl.foot.1,
                f as u32 * 7 + fl.west as u32,
            ) % 110;
            v.push((score + jitter, fl));
        };
        let one = |x, y, west| Flight {
            foot: (x, y),
            head: None,
            west,
            kind,
        };
        // the front row keeps the doors: nothing there
        let ymax = yhi - 1;
        if winds(kind) {
            for y in lo..=ymax {
                for x in lo..=xhi {
                    let corner = (x == lo || x == xhi) && y == lo;
                    let wall = x == lo || x == xhi || y == lo;
                    if corner {
                        add(100, one(x, y, false));
                    } else if wall {
                        add(50, one(x, y, false));
                    }
                }
            }
        } else if kind == SK_LADDER {
            // leaning on the back wall, or the left
            for x in lo..=xhi {
                add(60, one(x, lo, false));
            }
            for y in lo + 1..=ymax {
                add(50, one(lo, y, true));
            }
        } else {
            // a long flight where the room has the length for it
            let long = |x: i32, y: i32, west: bool| Flight {
                foot: (x, y),
                head: Some(if west { (x - 1, y) } else { (x, y - 1) }),
                west,
                kind,
            };
            for x in lo + 1..=xhi {
                // along the back wall, climbing west
                add(100, long(x, lo, true));
            }
            for y in lo + 1..=ymax {
                // along the left wall, climbing north; or the right
                add(100, long(lo, y, false));
                add(90, long(xhi, y, false));
                // out from the left wall, climbing to it
                if y > lo + 1 {
                    add(75, long(lo + 1, y, true));
                }
            }
            for x in lo + 1..=xhi - 1 {
                // out from the back wall, climbing to it
                add(80, long(x, lo + 1, false));
            }
            // and the short flights: against a wall either way
            for x in lo..=xhi {
                add(45, one(x, lo, false));
                if x > lo {
                    add(45, one(x, lo, true));
                }
            }
            for y in lo + 1..=ymax {
                add(35, one(lo, y, true));
                add(35, one(lo, y, false));
                add(25, one(xhi, y, false));
            }
        }
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v.into_iter().map(|(_, f)| f).collect()
    }

    /// How many small things stand where `fl` would go from storey `f` (on
    /// its tiles, on both storeys, and before its foot), if nothing larger
    /// is in the way and it keeps off the doors and the folk.
    fn flight_cost(&self, b: usize, f: usize, fl: Flight) -> Option<u32> {
        let (lo, xhi, yhi) = self.room_span(b);
        let inside = |(x, y): (i32, i32)| x >= lo && y >= lo && x <= xhi && y <= yhi;
        if !fl.tiles().all(inside) {
            return None;
        }
        let clear0 = self.keep_clear(b, f);
        let clear1 = self.keep_clear(b, f + 1);
        if fl
            .tiles()
            .any(|t| clear0.contains(&t) || clear1.contains(&t))
        {
            return None;
        }
        let small = |o: u8| size(o).0 == 1 && movable(o) && o != O_HEARTH;
        let mut n = 0;
        for t in fl.tiles() {
            for g in [f, f + 1] {
                let (o, _) = self.st_at(b, g, t.0, t.1);
                if o != O_NONE {
                    if !small(o) {
                        return None;
                    }
                    n += 1;
                }
            }
        }
        if let Some(a) = fl.approach() {
            if !inside(a) {
                return None;
            }
            let (o, _) = self.st_at(b, f, a.0, a.1);
            if matches!(o, O_STAIRS | O_FLIGHT) {
                return None;
            }
            if o != O_NONE {
                if !small(o) || clear0.contains(&a) {
                    return None;
                }
                n += 1;
            }
        }
        Some(n)
    }

    /// Lay `fl` from storey `f` up to `f + 1`, moving what small things
    /// stand in its way to free places along the walls, if both storeys stay
    /// whole; else leave all as it was.
    fn flight_fits(&mut self, b: usize, f: usize, fl: Flight) -> bool {
        if self.flight_cost(b, f, fl).is_none() {
            return false;
        }
        let (lo, xhi, yhi) = self.room_span(b);
        let mut was: Vec<(usize, i32, i32, (u8, u8))> = vec![];
        let mut set = |m: &mut Map, g: usize, (x, y): (i32, i32), o: u8, s: u8| {
            was.push((g, x, y, m.st_at(b, g, x, y)));
            m.st_put(b, g, x, y, o, s);
        };
        // what is in the way, and where it was
        let mut shoved = vec![];
        let mut spots: Vec<(usize, (i32, i32))> =
            fl.tiles().flat_map(|t| [(f, t), (f + 1, t)]).collect();
        if let Some(a) = fl.approach() {
            spots.push((f, a));
        }
        for &(g, t) in &spots {
            let (o, st) = self.st_at(b, g, t.0, t.1);
            if o != O_NONE {
                shoved.push((g, o, st));
                set(self, g, t, O_NONE, 0);
            }
        }
        set(self, f, fl.foot, O_STAIRS, fl.style(STAIR_UP));
        set(self, f + 1, fl.foot, O_STAIRS, fl.style(STAIR_DOWN));
        if let Some(hd) = fl.head {
            set(self, f, hd, O_FLIGHT, fl.style(STAIR_UP));
            set(self, f + 1, hd, O_FLIGHT, fl.style(STAIR_DOWN));
        }
        // the shoved things, set back against the back wall or the left
        // where there is room, clear of the stairs' foot
        for (g, o, st) in shoved {
            let clear = self.keep_clear(b, g);
            let near_foot = |(x, y): (i32, i32)| {
                (x - fl.foot.0).abs() + (y - fl.foot.1).abs() <= 1
                    || fl
                        .approach()
                        .is_some_and(|a| (x - a.0).abs() + (y - a.1).abs() <= 1)
            };
            let spot = (lo..xhi)
                .map(|x| (x, lo))
                .chain((lo + 1..yhi).map(|y| (lo, y)))
                .find(|&t| {
                    self.st_at(b, g, t.0, t.1).0 == O_NONE && !clear.contains(&t) && !near_foot(t)
                });
            if let Some(t) = spot {
                let face = if t.1 == lo { st | FACE_S } else { st & !FACE_S };
                set(self, g, t, o, face);
            }
        }
        let ok = self.storey_whole(b, f) && self.storey_whole(b, f + 1);
        if !ok {
            for (g, x, y, (o, s)) in was.into_iter().rev() {
                self.st_put(b, g, x, y, o, s);
            }
        }
        let _ = yhi;
        ok
    }

    /// Lay the flights of building `b`, storey by storey, if it has storeys
    /// and none yet.
    pub(super) fn place_stairs(&mut self, b: usize) {
        let n = self.buildings[b].floors.len();
        if n == 0 {
            return;
        }
        let laid = self.buildings[b].floors[0].o.iter().any(|&o| o == O_STAIRS);
        if laid {
            return;
        }
        for f in 0..n {
            let kind = self.stair_kind_for(b, f);
            // what the house would have, best first; failing that anything
            // that fits: a plain flight, a spiral, a ladder. Each place is
            // worth less for every thing that must be moved for it.
            let mut kinds = vec![kind];
            for k in [SK_TIMBER, SK_SPIRAL, SK_LADDER] {
                let k = match (kind, k) {
                    (SK_STONE, SK_TIMBER) => SK_STONE,
                    (SK_IRON | SK_WSPIRAL, SK_SPIRAL) => kind,
                    (SK_RED, SK_TIMBER) => SK_RED,
                    _ => k,
                };
                if !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
            let mut tries: Vec<(i64, Flight)> = vec![];
            for (r, &k) in kinds.iter().enumerate() {
                let choices = self.flight_choices(b, f, k);
                let m = choices.len() as i64;
                for (q, fl) in choices.into_iter().enumerate() {
                    if let Some(cost) = self.flight_cost(b, f, fl) {
                        let score = (m - q as i64) * 4 - cost as i64 * 14 - r as i64 * 10_000;
                        tries.push((score, fl));
                    }
                }
            }
            tries.sort_by(|a, b| b.0.cmp(&a.0));
            let done = tries.into_iter().any(|(_, fl)| self.flight_fits(b, f, fl));
            if !done {
                // as it always was: the back corner, whatever stood there
                let (lo, xhi, _) = self.room_span(b);
                let x = if f % 2 == 0 { xhi - 1 } else { lo + 1 };
                let fl = Flight {
                    foot: (x, lo + 1),
                    head: None,
                    west: false,
                    kind,
                };
                self.st_put(b, f, x, lo + 1, O_STAIRS, fl.style(STAIR_UP));
                self.st_put(b, f + 1, x, lo + 1, O_STAIRS, fl.style(STAIR_DOWN));
            }
        }
    }

    /// The flights of a building's storeys, as laid (for the tests and the
    /// guests): (storey, flight) for each.
    pub fn flights(&self, b: usize) -> Vec<(usize, Flight)> {
        let bd = &self.buildings[b];
        let mut v = vec![];
        for f in 0..bd.floors.len() {
            for y in 0..bd.h {
                for x in 0..bd.w {
                    let (o, s) = self.st_at(b, f, x, y);
                    if o == O_STAIRS && s & STAIR_UP != 0 {
                        let west = s & STAIR_WEST != 0;
                        let head =
                            (s & STAIR_LONG != 0).then(
                                || {
                                    if west {
                                        (x - 1, y)
                                    } else {
                                        (x, y - 1)
                                    }
                                },
                            );
                        v.push((
                            f,
                            Flight {
                                foot: (bd.x + x, bd.y + y),
                                head: head.map(|(hx, hy)| (bd.x + hx, bd.y + hy)),
                                west,
                                kind: stair_kind(s),
                            },
                        ));
                    }
                }
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_storey_has_its_flight_and_they_differ() {
        let m = generate(1997);
        let mut kinds = std::collections::HashSet::new();
        let mut spots = std::collections::HashSet::new();
        let mut long = 0;
        for (b, bd) in m.buildings.iter().enumerate() {
            let fl = m.flights(b);
            assert_eq!(
                fl.len(),
                bd.floors.len(),
                "building at {},{}: a flight to every storey",
                bd.x,
                bd.y
            );
            for (f, flight) in fl {
                kinds.insert(flight.kind);
                spots.insert((flight.foot.0 - bd.x, flight.foot.1 - bd.y, flight.west));
                if let Some((hx, hy)) = flight.head {
                    long += 1;
                    assert_eq!(m.obj_on(hx, hy, f as u8).0, O_FLIGHT);
                    assert_eq!(m.obj_on(hx, hy, f as u8 + 1).0, O_FLIGHT);
                }
                // the way back down is where the way up came
                let (o, s) = m.obj_on(flight.foot.0, flight.foot.1, f as u8 + 1);
                assert!(o == O_STAIRS && s & STAIR_DOWN != 0);
            }
        }
        assert!(kinds.len() >= 6, "kinds of stairs: {kinds:?}");
        assert!(spots.len() >= 12, "places for stairs: {}", spots.len());
        assert!(long >= 20, "long flights: {long}");
    }
}
