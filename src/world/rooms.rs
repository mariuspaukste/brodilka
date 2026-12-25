//! Rooms: the homes, the flats upstairs and the inns' rooms are furnished
//! each its own way, once the walls are thinned (`thin_walls_from`), from
//! what their kind of storey wants and the land they stand in.
//!
//! A storey may be split by an inner wall (`O_PARTWALL`, a low cut-away
//! wall through the middle of its tiles, drawn in `render/rooms.rs`) with
//! an open doorway in it (`O_ARCH`): a kitchen behind the hall, a bedroom
//! off the sitting room, two guest rooms side by side. Each room is then
//! furnished from its own kit, along its back wall and its left (the walls
//! the eye sees from the room), with a table and its chairs, or a bed, set
//! out in it; a skin or a pelt on the floor in the North. Every free tile is
//! still reached from the door (or, upstairs, from the rest of the storey),
//! or the house is tried again another way.
//!
//! A storey is marked to be furnished so by its furniture list being a
//! `room_kind` marker (`ROOM_FLAT` and the rest) instead of a list of
//! things, and a ground floor by `compose_ground`.
use super::*;

/// what a storey is for
pub const R_HOME: u8 = 1;
pub const R_FLAT: u8 = 2;
pub const R_LODGE: u8 = 3;
pub const R_STORE: u8 = 4;

/// Rooms given over to one thing, for the build studio (`THEMES`).
pub const R_TAVERN: u8 = 5;
pub const R_SMITHY: u8 = 6;
pub const R_CHAPEL: u8 = 7;
pub const R_LIBRARY: u8 = 8;
pub const R_CRYPT: u8 = 9;
pub const R_BARRACKS: u8 = 10;
pub const R_GREATHALL: u8 = 11;
pub const R_ALCHEMIST: u8 = 12;
pub const R_BATHS: u8 = 13;
/// the last kind of storey there is
pub const R_LAST: u8 = R_BATHS;

/// What makes a themed room: what must stand along its walls, what may
/// besides, what is set out in it and how many times over (as there is
/// room), and whether a rug or a skin lies on its floor.
struct Theme {
    walls: &'static [u8],
    extra: &'static [u8],
    group: &'static [u8],
    sets: i32,
    rug: f32,
}
fn theme(kind: u8) -> Theme {
    let (walls, extra, group, sets, rug): (&[u8], &[u8], &[u8], i32, f32) = match kind {
        R_TAVERN => (
            &[O_FIREPLACE, O_BARREL, O_CUPBOARD, O_BARREL],
            &[O_JARS, O_CANDLES, O_ANTLERS, O_TIGERHEAD, O_CRATE, O_BENCH],
            &[O_TABLE, O_STOOL, O_STOOL],
            4,
            0.1,
        ),
        R_SMITHY => (
            &[O_FORGE, O_WORKTABLE, O_RACK],
            &[O_BARREL, O_CRATE, O_ARMOUR, O_CHEST, O_RACK],
            &[O_ANVIL],
            1,
            0.0,
        ),
        R_CHAPEL => (
            &[O_ANKH, O_CANDLES, O_CANDLES],
            &[O_TAPESTRY, O_CANDLES, O_PLANT, O_SHELF],
            &[O_BENCH],
            8,
            0.8,
        ),
        R_LIBRARY => (
            &[O_SHELF, O_SHELF, O_SHELF, O_DESK, O_SHELF, O_SHELF],
            &[O_ORRERY, O_CANDLES, O_SHELF, O_PAINT_FACE, O_CLOCK],
            &[O_TABLE, O_CHAIR, O_CHAIR],
            2,
            0.9,
        ),
        R_CRYPT => (
            &[O_COFFIN, O_CANDLES, O_COFFIN, O_SKULLS],
            &[O_BONES, O_SKULLS, O_COFFIN, O_CANDLES],
            &[O_COFFIN],
            3,
            0.0,
        ),
        R_BARRACKS => (
            &[O_BED, O_RACK, O_BED, O_CHEST, O_BED],
            &[O_ARMOUR, O_BED, O_CHEST, O_RACK, O_BARREL],
            &[O_TABLE, O_STOOL, O_STOOL],
            1,
            0.2,
        ),
        R_GREATHALL => (
            &[O_THRONE, O_ARMOUR, O_FIREPLACE, O_TAPESTRY],
            &[O_CANDLES, O_ARMOUR, O_TAPESTRY, O_ANTLERS, O_PAINT_FACE],
            &[O_TABLE, O_CHAIR, O_CHAIR],
            2,
            1.0,
        ),
        R_ALCHEMIST => (
            &[O_CAULDRON, O_JARS, O_SHELF, O_HERBS],
            &[O_JARS, O_ORRERY, O_SKULLS, O_CANDLES, O_SHELF, O_CHEST],
            &[O_WORKTABLE, O_STOOL],
            1,
            0.2,
        ),
        _ => (
            &[O_TUB, O_WASHSTAND, O_TUB, O_SCREEN],
            &[O_PLANT, O_TUB, O_JARS, O_CANDLES, O_STOOL],
            &[O_TUB],
            2,
            0.3,
        ),
    };
    Theme {
        walls,
        extra,
        group,
        sets,
        rug,
    }
}

/// Markers to hand `add_floors` in place of a storey's furniture list: the
/// storey is furnished when the house is finished, each its own way.
pub const ROOM_FLAT: &[(i32, i32, bool, u8)] = &[(-1, R_FLAT as i32, false, 0)];
pub const ROOM_LODGE: &[(i32, i32, bool, u8)] = &[(-1, R_LODGE as i32, false, 0)];
pub const ROOM_STORE: &[(i32, i32, bool, u8)] = &[(-1, R_STORE as i32, false, 0)];

/// The kind of storey a furniture list marks, if it is a marker.
pub fn room_kind(list: &[(i32, i32, bool, u8)]) -> Option<u8> {
    match list {
        [(-1, k, _, _)] => Some(*k as u8),
        _ => None,
    }
}

/// an inner wall's style: it runs along x (else along y)
pub const PART_X: u8 = 1;

/// The ways of the lands, for what goes in a room.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Land {
    North,
    Rome,
    China,
    Desert,
    Vela,
}

fn land_of(style: u8) -> Land {
    match style & 0x7f {
        WALL_ROMAN | WALL_MARBLE => Land::Rome,
        WALL_CHINA | WALL_CHPALACE | WALL_PAGODA | WALL_JIANGNAN | WALL_MINNAN => Land::China,
        WALL_TOWERHOUSE | WALL_HAVELI | WALL_MUDWALL | WALL_BEEHIVE | WALL_SALT | WALL_REDROCK => {
            Land::Desert
        }
        WALL_VILLA | WALL_SHOP | WALL_VTOWER | WALL_VPALACE => Land::Vela,
        _ => Land::North,
    }
}

/// what one room is
#[derive(Clone, Copy, PartialEq, Debug)]
enum Use {
    Bed,
    Sitting,
    Kitchen,
    Store,
    Guest,
    Study,
    Work,
    Nursery,
    Hall,
    /// one of the themed rooms, by its kind
    Themed(u8),
}

/// A room to furnish, in local tiles: what may be set along its walls and
/// in it (x0..=x1, y0..=y1), and whether its back and left are the house's
/// own walls (where pictures hang).
#[derive(Clone, Copy, Debug)]
struct Room {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    back_wall: bool,
    left_wall: bool,
    use_: Use,
}

/// What goes along a room's walls (most wanted first), and the piece set
/// out in it.
fn kit(u: Use, land: Land) -> (Vec<u8>, Vec<u8>) {
    use Land::*;
    if let Use::Themed(k) = u {
        let t = theme(k);
        return (t.walls.to_vec(), t.extra.to_vec());
    }
    let (mut walls, mut extra): (Vec<u8>, Vec<u8>) = match u {
        Use::Bed => (
            vec![O_BED, O_WARDROBE, O_CHEST],
            vec![O_WASHSTAND, O_DRESSER, O_CANDLES, O_PLANT, O_BED],
        ),
        Use::Sitting => (
            vec![O_SHELF, O_ARMCHAIR],
            vec![
                O_CUPBOARD, O_PLANT, O_CANDLES, O_DRESSER, O_ARMCHAIR, O_DESK,
            ],
        ),
        Use::Kitchen => (
            vec![O_STOVE, O_CUPBOARD, O_JARS],
            vec![O_BARREL, O_SACKS, O_HERBS, O_DRESSER, O_JARS],
        ),
        Use::Store => (
            vec![O_SACKS, O_CRATE, O_BARREL],
            vec![O_JARS, O_CHEST, O_SACKS, O_CRATE, O_SHELF],
        ),
        Use::Guest => (
            vec![O_BED, O_CHEST],
            vec![O_STOOL, O_CANDLES, O_BED, O_WARDROBE],
        ),
        Use::Study => (
            vec![O_DESK, O_SHELF, O_SHELF],
            vec![O_CANDLES, O_CHEST, O_ORRERY, O_PLANT, O_SHELF],
        ),
        Use::Work => (
            vec![O_LOOM, O_SPINWHEEL, O_WORKTABLE],
            vec![O_CHEST, O_JARS, O_SACKS, O_STOOL, O_SHELF],
        ),
        Use::Nursery => (
            vec![O_CRADLE, O_BED, O_CHEST],
            vec![O_PLANT, O_CANDLES, O_WARDROBE, O_STOOL, O_CRADLE],
        ),
        Use::Hall => (
            vec![O_CUPBOARD, O_SHELF],
            vec![O_PLANT, O_CHEST, O_BARREL, O_CANDLES, O_ARMCHAIR],
        ),
        Use::Themed(_) => unreachable!(),
    };
    // each land its own
    let swap = |v: &mut Vec<u8>, a: u8, b: u8| {
        for o in v.iter_mut() {
            if *o == a {
                *o = b;
            }
        }
    };
    match land {
        North => {
            if u == Use::Sitting || u == Use::Hall {
                walls.insert(0, O_HEARTH);
            }
            if u == Use::Kitchen {
                swap(&mut walls, O_STOVE, O_HEARTH);
            }
            extra.push(O_PAINT_LAND);
            if matches!(u, Use::Sitting | Use::Hall | Use::Bed | Use::Guest) {
                walls.push(O_TAPESTRY);
            }
        }
        Rome => {
            // no armchairs: couches and stools, jars of oil and wine, an urn
            swap(&mut walls, O_ARMCHAIR, O_BED);
            swap(&mut extra, O_ARMCHAIR, O_STOOL);
            swap(&mut walls, O_STOVE, O_HEARTH);
            swap(&mut extra, O_DRESSER, O_JARS);
            extra.push(O_URN);
            if u == Use::Bed {
                extra.insert(0, O_TUB);
            }
            swap(&mut walls, O_LOOM, O_SPINWHEEL);
        }
        China => {
            swap(&mut walls, O_ARMCHAIR, O_STOOL);
            swap(&mut extra, O_ARMCHAIR, O_STOOL);
            swap(&mut walls, O_STOVE, O_HEARTH);
            swap(&mut extra, O_DRESSER, O_JARS);
            extra.push(O_PLANT);
            if matches!(u, Use::Bed | Use::Sitting | Use::Guest) {
                extra.insert(0, O_SCREEN);
            }
        }
        Desert => {
            // low seats about the walls, store jars, no cupboards
            swap(&mut walls, O_ARMCHAIR, O_STOOL);
            swap(&mut extra, O_ARMCHAIR, O_STOOL);
            swap(&mut walls, O_STOVE, O_HEARTH);
            swap(&mut walls, O_CUPBOARD, O_JARS);
            swap(&mut extra, O_CUPBOARD, O_JARS);
            swap(&mut extra, O_DRESSER, O_SACKS);
            swap(&mut extra, O_WASHSTAND, O_JARS);
        }
        Vela => {
            if u == Use::Bed {
                swap(&mut walls, O_BED, O_BIGBED);
            }
            extra.push(O_URN);
            extra.push(O_PAINT_SHIP);
            match u {
                Use::Sitting | Use::Hall => extra.insert(0, O_CLOCK),
                Use::Bed => extra.insert(1, O_TUB),
                _ => {}
            }
            swap(&mut walls, O_LOOM, O_SPINWHEEL);
        }
    }
    (walls, extra)
}

/// what is set out in a room: a table with its chairs, a worktable, or
/// nothing but floor
fn set_out(u: Use, land: Land) -> &'static [u8] {
    if let Use::Themed(k) = u {
        return theme(k).group;
    }
    let seat = if matches!(land, Land::North | Land::Vela) {
        O_CHAIR
    } else {
        O_STOOL
    };
    match (u, seat) {
        (Use::Sitting | Use::Hall, O_CHAIR) => &[O_TABLE, O_CHAIR, O_CHAIR],
        (Use::Sitting | Use::Hall, _) => &[O_TABLE, O_STOOL, O_STOOL],
        (Use::Kitchen, _) => &[O_WORKTABLE, O_STOOL],
        (Use::Study, O_CHAIR) => &[O_TABLE, O_CHAIR],
        (Use::Study, _) => &[O_TABLE, O_STOOL],
        (Use::Guest, _) => &[O_TABLE, O_STOOL],
        (Use::Bed, _) | (Use::Nursery, _) => &[],
        _ => &[],
    }
}

impl Map {
    /// Has the back wall of the house on tile (x, y) a window, on its north
    /// side (`north`) or its west: one looking out (not into another house,
    /// nor the rock), every third tile or so, away from the corners. Tall
    /// things are not set before one.
    pub fn wall_window(&self, x: i32, y: i32, north: bool) -> bool {
        let Some(bi) = self.building_at(x, y) else {
            return false;
        };
        let b = &self.buildings[bi];
        if !b.thin()
            || matches!(
                b.style & 0x7f,
                WALL_DWARF
                    | WALL_BURROW
                    | WALL_GOTHIC
                    | WALL_TEMPLE
                    | WALL_MANDAPA
                    | WALL_MOONHALL
                    | WALL_LONGHOUSE
                    | WALL_RORBU
                    | WALL_HOWE
                    | WALL_CROOK
                    | 4
            )
        {
            return false;
        }
        let (ox, oy, k, len) = if north {
            if y != b.y {
                return false;
            }
            (x, y - 1, x - b.x, b.w)
        } else {
            if x != b.x {
                return false;
            }
            (x - 1, y, y - b.y, b.h)
        };
        if k < 1 || k > len - 2 || !inb(ox, oy) || self.building_at(ox, oy).is_some() {
            return false;
        }
        if self.tile(ox, oy) == T_MOUNT {
            return false;
        }
        (k + b.x * 3 + b.y) % 3 == 1
    }

    /// Furnish the ground floor of the house at (bx, by) each its own way
    /// when it is finished (what was set out there goes).
    pub(super) fn compose_ground(&mut self, bx: i32, by: i32, kind: u8) {
        if let Some(b) = self.buildings.iter().position(|b| b.x == bx && b.y == by) {
            self.compose.push((b, 0, kind));
        }
    }

    /// Set a shop's ground floor out its own way: the trade's things along
    /// its walls moved about among the places there, the corners and the
    /// windows minded, and a thing or two of the land's added (a plant, a
    /// candle-stand, a picture, a barrel), so no two smiths' or two inns'
    /// rooms are alike. The keeper's place and the doorway stay as they
    /// were, and the room stays whole, or it is left as it stood.
    pub(super) fn vary_shop(&mut self, b: usize) {
        let (bx, by, style, vendor, part) = {
            let bd = &self.buildings[b];
            (bd.x, bd.y, bd.style, bd.vendor, bd.part_of)
        };
        if part.is_some()
            || !self.buildings[b].thin()
            || !matches!(
                vendor,
                V_SMITH
                    | V_MAGE
                    | V_PROV
                    | V_HEALER
                    | V_BANKER
                    | V_BARKEEP
                    | V_LIBRARIAN
                    | V_STABLE
            )
            || self.compose.iter().any(|&(cb, f, _)| cb == b && f == 0)
        {
            return;
        }
        let (lo, xhi, yhi) = self.st_span(b);
        let keep = self.keep_clear(b, 0);
        // the places along the back wall and the left
        let mut slots: Vec<(i32, i32, bool)> = (lo..xhi).map(|x| (x, lo, true)).collect();
        slots.extend((lo + 1..yhi - 1).map(|y| (lo, y, false)));
        slots.retain(|&(x, y, _)| !keep.contains(&(x, y)));
        let small = |o: u8| movable(o) && size(o).0 == 1 && !matches!(o, O_GAMEBOARD | O_EASEL);
        let things: Vec<(i32, i32, u8, u8)> = slots
            .iter()
            .filter_map(|&(x, y, _)| {
                let (o, st) = self.st_get(b, 0, x, y);
                small(o).then_some((x, y, o, st))
            })
            .collect();
        let movable_slots: Vec<(i32, i32, bool)> = slots
            .iter()
            .copied()
            .filter(|&(x, y, _)| {
                let o = self.st_get(b, 0, x, y).0;
                o == O_NONE || small(o)
            })
            .collect();
        if things.len() < 2 {
            return;
        }
        let land = land_of(style);
        for attempt in 0..6u64 {
            let mut rng =
                crate::rng::Rng::new((bx as u64) << 36 ^ (by as u64) << 12 ^ attempt ^ 0x5409_ab1e);
            let mut order: Vec<usize> = (0..movable_slots.len()).collect();
            for i in (1..order.len()).rev() {
                let j = rng.range(0, i as i32) as usize;
                order.swap(i, j);
            }
            let mut put: Vec<(i32, i32, u8, u8)> = vec![];
            // take them all up
            for &(x, y, _, _) in &things {
                put.push((x, y, O_NONE, style));
            }
            // and set them down again, nothing tall before a window
            let mut free: Vec<(i32, i32, bool)> = order.iter().map(|&i| movable_slots[i]).collect();
            let mut ok = true;
            for &(_, _, o, st) in &things {
                let tall = size(o).1 >= 1.3 || on_wall(o);
                let Some(k) = free
                    .iter()
                    .position(|&(x, y, back)| !(tall && self.wall_window(bx + x, by + y, back)))
                else {
                    ok = false;
                    break;
                };
                let (x, y, back) = free.remove(k);
                let s = if back {
                    (st & !FACE_S) | FACE_S
                } else {
                    st & !FACE_S
                };
                put.push((x, y, o, s));
            }
            if !ok {
                continue;
            }
            // a thing or two of the land's own
            let (_, extra) = kit(
                match vendor {
                    V_BARKEEP => Use::Hall,
                    V_PROV | V_STABLE => Use::Store,
                    V_LIBRARIAN | V_MAGE => Use::Study,
                    _ => Use::Sitting,
                },
                land,
            );
            let mut adds = rng.range(1, 2);
            for &o in extra.iter() {
                if adds == 0 || free.is_empty() {
                    break;
                }
                if !matches!(
                    o,
                    O_PLANT
                        | O_CANDLES
                        | O_JARS
                        | O_BARREL
                        | O_URN
                        | O_PAINT_LAND
                        | O_PAINT_SHIP
                        | O_TAPESTRY
                        | O_CHEST
                ) {
                    continue;
                }
                if rng.chance(0.4) {
                    continue;
                }
                let k = rng.range(0, free.len() as i32 - 1) as usize;
                let (x, y, back) = free[k];
                if (on_wall(o) || size(o).1 >= 1.3) && self.wall_window(bx + x, by + y, back) {
                    continue;
                }
                free.remove(k);
                put.push((
                    x,
                    y,
                    o,
                    if back {
                        style | FACE_S
                    } else {
                        style & !FACE_S
                    },
                ));
                adds -= 1;
            }
            if self.composed_whole(b, 0, &put) {
                for (x, y, o, st) in put {
                    self.st_set(b, 0, x, y, o, st);
                }
                return;
            }
        }
    }

    /// Furnish every storey marked for it, of every house.
    pub(super) fn compose_rooms(&mut self) {
        let todo = std::mem::take(&mut self.compose);
        for (b, f, kind) in todo {
            self.compose_storey(b, f as usize, kind);
        }
    }

    fn compose_storey(&mut self, b: usize, f: usize, kind: u8) {
        let (bx, by, w, h, style) = {
            let bd = &self.buildings[b];
            (bd.x, bd.y, bd.w, bd.h, bd.style)
        };
        // what stood there before goes (a ground floor's old furniture)
        let (lo, _, _) = self.st_span(b);
        let clear: Vec<(i32, i32)> = (lo..h - lo)
            .flat_map(|y| (lo..w - lo).map(move |x| (x, y)))
            .collect();
        for &(x, y) in &clear {
            let (o, _) = self.st_get(b, f, x, y);
            if movable(o) || matches!(o, O_HEARTH | O_LONGTABLE | O_PART) {
                self.st_set(b, f, x, y, O_NONE, style);
            }
        }
        let land = land_of(style);
        for attempt in 0..12u64 {
            let mut rng = crate::rng::Rng::new(
                (bx as u64) << 40 ^ (by as u64) << 20 ^ (f as u64) << 8 ^ attempt ^ 0x5eed_0f_b0,
            );
            // a few tries with a wall, then without, then barer
            let split = attempt < 8;
            let sparse = attempt >= 10;
            let mut put: Vec<(i32, i32, u8, u8)> = vec![];
            let rooms = self.plan(b, f, kind, land, split, &mut rng, &mut put);
            for r in &rooms {
                self.furnish(b, f, r, land, sparse, &mut rng, &mut put);
            }
            if self.composed_whole(b, f, &put) {
                for (x, y, o, s) in put {
                    self.st_set(b, f, x, y, o, s);
                }
                // a rug in the rooms people sit and sleep in, under what
                // stands there
                for r in &rooms {
                    let want = match r.use_ {
                        Use::Sitting | Use::Hall | Use::Bed | Use::Guest | Use::Study => 0.75,
                        Use::Nursery => 0.6,
                        Use::Themed(k) => theme(k).rug,
                        _ => 0.15,
                    };
                    let (x0, y0, x1, y1) = (r.x0 + 1, r.y0 + 1, r.x1, r.y1);
                    if x1 - x0 < 1 || y1 - y0 < 1 || !rng.chance(want) {
                        continue;
                    }
                    // a little short of the walls now and then
                    let (x0, x1) = if x1 - x0 >= 3 && rng.chance(0.5) {
                        (x0 + 1, x1)
                    } else {
                        (x0, x1)
                    };
                    let (y0, y1) = if y1 - y0 >= 3 && rng.chance(0.5) {
                        (y0, y1 - 1)
                    } else {
                        (y0, y1)
                    };
                    let pal = land as u8 * 3 + rng.range(0, 2) as u8;
                    self.rugs.push(Rug {
                        b,
                        fl: f as u8,
                        x0: bx + x0,
                        y0: by + y0,
                        x1: bx + x1,
                        y1: by + y1,
                        pal,
                    });
                }
                return;
            }
        }
    }

    /// The room's span on storey `f` of building `b`, as stairs keep it.
    fn st_span(&self, b: usize) -> (i32, i32, i32) {
        let bd = &self.buildings[b];
        let lo = if bd.thin() { 0 } else { 1 };
        (lo, bd.w - 1 - lo, bd.h - 1 - lo)
    }
    fn st_get(&self, b: usize, f: usize, x: i32, y: i32) -> (u8, u8) {
        let bd = &self.buildings[b];
        if f == 0 {
            let i = idx(bd.x + x, bd.y + y);
            (self.o[i], self.style[i])
        } else {
            let k = (y * bd.w + x) as usize;
            (bd.floors[f - 1].o[k], bd.floors[f - 1].style[k])
        }
    }
    fn st_set(&mut self, b: usize, f: usize, x: i32, y: i32, o: u8, s: u8) {
        let (bx, by, w) = {
            let bd = &self.buildings[b];
            (bd.x, bd.y, bd.w)
        };
        if f == 0 {
            let i = idx(bx + x, by + y);
            self.o[i] = o;
            self.style[i] = s;
        } else {
            let k = (y * w + x) as usize;
            let fl = &mut self.buildings[b].floors[f - 1];
            fl.o[k] = o;
            fl.style[k] = s;
        }
    }

    /// Where storey `f` is to be split, if it is, and its rooms: the inner
    /// wall and its doorway go into `put`.
    #[allow(clippy::too_many_arguments)]
    fn plan(
        &self,
        b: usize,
        f: usize,
        kind: u8,
        land: Land,
        split: bool,
        rng: &mut crate::rng::Rng,
        put: &mut Vec<(i32, i32, u8, u8)>,
    ) -> Vec<Room> {
        let (lo, xhi, yhi) = self.st_span(b);
        // things are set no further east than a step in from the east wall
        // (which hides what stands against it), nor in the front row
        let (fx, fy) = (xhi - 1, yhi - 1);
        let whole = |u: Use| Room {
            x0: lo,
            y0: lo,
            x1: fx,
            y1: fy,
            back_wall: true,
            left_wall: true,
            use_: u,
        };
        let w = xhi - lo + 1;
        let hgt = yhi - lo + 1;
        let one: Use = match kind {
            R_HOME => *rng.pick(&[Use::Hall, Use::Sitting]),
            R_FLAT => Use::Bed,
            R_LODGE => Use::Guest,
            R_TAVERN..=R_LAST => Use::Themed(kind),
            _ => Use::Store,
        };
        if matches!(one, Use::Themed(_)) || !split || rng.chance(0.22) {
            return vec![whole(one)];
        }
        // across (a room behind and one before), or down (side by side;
        // never on a ground floor, where the doors are in the front wall's
        // middle)
        let can_across = hgt >= 6;
        let can_down = f > 0 && w >= 7;
        let across = match (can_across, can_down) {
            (true, true) => rng.chance(0.5),
            (true, false) => true,
            (false, true) => false,
            _ => return vec![whole(one)],
        };
        let (back_use, front_use) = match kind {
            R_HOME => (
                *rng.pick(&[Use::Kitchen, Use::Kitchen, Use::Bed, Use::Work, Use::Store]),
                *rng.pick(&[Use::Hall, Use::Sitting]),
            ),
            R_FLAT => {
                let other = match land {
                    Land::Vela | Land::Rome => {
                        *rng.pick(&[Use::Sitting, Use::Bed, Use::Study, Use::Nursery])
                    }
                    _ => *rng.pick(&[Use::Sitting, Use::Bed, Use::Nursery, Use::Work]),
                };
                if rng.chance(0.5) {
                    (Use::Bed, other)
                } else {
                    (other, Use::Bed)
                }
            }
            R_LODGE => (
                Use::Guest,
                *rng.pick(&[Use::Guest, Use::Guest, Use::Sitting]),
            ),
            _ => (Use::Store, *rng.pick(&[Use::Work, Use::Store])),
        };
        if across {
            // the wall along row r: a room of rows lo..r-1 behind
            let r = lo + 2 + (rng.range(0, (hgt - 6).max(0)));
            let door = rng.range(lo + 1, xhi - 2);
            for x in lo..=xhi {
                let o = if x == door { O_ARCH } else { O_PARTWALL };
                put.push((x, r, o, PART_X));
            }
            vec![
                Room {
                    x0: lo,
                    y0: lo,
                    x1: fx,
                    y1: r - 1,
                    back_wall: true,
                    left_wall: true,
                    use_: back_use,
                },
                Room {
                    x0: lo,
                    y0: r + 1,
                    x1: fx,
                    y1: fy,
                    back_wall: false,
                    left_wall: true,
                    use_: front_use,
                },
            ]
        } else {
            // the wall down column c
            let c = lo + 3 + rng.range(0, (w - 7).max(0));
            let door = rng.range(lo + 1, yhi - 2);
            for y in lo..=yhi {
                let o = if y == door { O_ARCH } else { O_PARTWALL };
                put.push((c, y, o, 0));
            }
            vec![
                Room {
                    x0: lo,
                    y0: lo,
                    x1: c - 1,
                    y1: fy,
                    back_wall: true,
                    left_wall: true,
                    use_: back_use,
                },
                Room {
                    x0: c + 1,
                    y0: lo,
                    x1: fx,
                    y1: fy,
                    back_wall: true,
                    left_wall: false,
                    use_: front_use,
                },
            ]
        }
    }

    /// Set out room `r` into `put`.
    #[allow(clippy::too_many_arguments)]
    fn furnish(
        &self,
        b: usize,
        f: usize,
        r: &Room,
        land: Land,
        sparse: bool,
        rng: &mut crate::rng::Rng,
        put: &mut Vec<(i32, i32, u8, u8)>,
    ) {
        let style = self.buildings[b].style;
        let (bx0, by0) = (self.buildings[b].x, self.buildings[b].y);
        let keep = self.keep_clear(b, f);
        let taken = |put: &Vec<(i32, i32, u8, u8)>, x: i32, y: i32| {
            put.iter().any(|p| (p.0, p.1) == (x, y)) || self.st_get(b, f, x, y).0 != O_NONE
        };
        // not before a doorway in an inner wall
        let by_arch = |put: &Vec<(i32, i32, u8, u8)>, x: i32, y: i32| {
            put.iter()
                .any(|p| p.2 == O_ARCH && (p.0 - x).abs() + (p.1 - y).abs() <= 1)
        };
        let free = |put: &Vec<(i32, i32, u8, u8)>, x: i32, y: i32| {
            !taken(put, x, y) && !keep.contains(&(x, y)) && !by_arch(put, x, y)
        };
        // the walls: the back row, then the left column
        let mut slots: Vec<(i32, i32, bool)> = (r.x0..=r.x1).map(|x| (x, r.y0, true)).collect();
        slots.extend((r.y0 + 1..=r.y1).map(|y| (r.x0, y, false)));
        // the corners first now and then, else anywhere along
        let mut order: Vec<usize> = (0..slots.len()).collect();
        for i in (1..order.len()).rev() {
            let j = rng.range(0, i as i32) as usize;
            order.swap(i, j);
        }
        let (want, extra) = kit(r.use_, land);
        let mut pieces = want.clone();
        let mut extra = extra;
        for i in (1..extra.len()).rev() {
            let j = rng.range(0, i as i32) as usize;
            extra.swap(i, j);
        }
        pieces.extend(extra.iter().copied());
        // and round again, for a long wall
        extra.reverse();
        pieces.extend(extra);
        let share = if sparse { 0.35 } else { 0.65 + rng.f() * 0.25 };
        let n = ((slots.len() as f32 * share).round() as usize).max(1);
        let mut placed = 0;
        let mut k = 0;
        for &si in &order {
            if placed >= n || k >= pieces.len() {
                break;
            }
            let (x, y, back) = slots[si];
            if !free(put, x, y) {
                continue;
            }
            let mut o = pieces[k];
            // nothing tall before a window: the first low thing instead
            let window = (back && r.back_wall && self.wall_window(bx0 + x, by0 + y, true))
                || (!back && r.left_wall && self.wall_window(bx0 + x, by0 + y, false));
            if window && (size(o).1 >= 1.3 || on_wall(o)) {
                match pieces[k..]
                    .iter()
                    .position(|&p| size(p).1 < 1.3 && !on_wall(p))
                {
                    Some(j) => {
                        o = pieces[k + j];
                        pieces.remove(k + j);
                        pieces.insert(k, o);
                    }
                    None => continue,
                }
            }
            // pictures hang only on the house's own walls
            if on_wall(o) && !(if back { r.back_wall } else { r.left_wall }) {
                k += 1;
                continue;
            }
            let s = if back {
                style | FACE_S
            } else {
                style & !FACE_S
            };
            put.push((x, y, o, s));
            placed += 1;
            k += 1;
        }
        // set out in the room: a table and its seats, a worktable
        let group = set_out(r.use_, land);
        // (a themed room has several, as many as it has room for)
        let sets = match r.use_ {
            Use::Themed(k) => {
                let area = (r.x1 - r.x0 + 1) * (r.y1 - r.y0 + 1);
                theme(k).sets.min(1 + area / 12)
            }
            _ => 1,
        };
        for _ in 0..if group.is_empty() || sparse { 0 } else { sets } {
            let mut spots: Vec<(i32, i32)> = (r.y0 + 1..=r.y1)
                .flat_map(|y| (r.x0 + 1..=r.x1).map(move |x| (x, y)))
                .collect();
            for i in (1..spots.len()).rev() {
                let j = rng.range(0, i as i32) as usize;
                spots.swap(i, j);
            }
            for (x, y) in spots {
                // the table, a seat before it, another beside it
                let seats = [(x, y + 1), (x + 1, y), (x - 1, y)];
                let mut want: Vec<(i32, i32)> = vec![(x, y)];
                for (q, &s) in seats.iter().enumerate().take(group.len() - 1) {
                    let _ = q;
                    want.push(s);
                }
                let fits = want.iter().all(|&(px, py)| {
                    px >= r.x0 && px <= r.x1 && py >= r.y0 && py <= r.y1 + 1 && free(put, px, py)
                });
                // and room to walk round it
                let ring_free = [(x - 1, y - 1), (x + 1, y - 1), (x, y - 1)]
                    .iter()
                    .filter(|&&(px, py)| free(put, px, py))
                    .count()
                    >= 1;
                if fits && ring_free {
                    for (q, &(px, py)) in want.iter().enumerate() {
                        let o = group[q];
                        let s = if q == 0 {
                            style & !FACE_S
                        } else {
                            style | FACE_S
                        };
                        put.push((px, py, o, s));
                    }
                    break;
                }
            }
        }
        // a skin on the floor, in the North
        let bare = matches!(r.use_, Use::Themed(k) if theme(k).rug < 0.15);
        if land == Land::North && !bare && rng.chance(0.45) && !sparse {
            for _ in 0..6 {
                let x = rng.range(r.x0 + 1, r.x1);
                let y = rng.range(r.y0 + 1, r.y1);
                if free(put, x, y) {
                    let o = if rng.chance(0.3) { O_BEARRUG } else { O_PELT };
                    put.push((x, y, o, style | FACE_S));
                    break;
                }
            }
        }
    }

    /// Would storey `f` with `put` laid on it be whole: every free tile
    /// reached from the doors (on the ground) or from any free tile?
    fn composed_whole(&self, b: usize, f: usize, put: &[(i32, i32, u8, u8)]) -> bool {
        let (lo, xhi, yhi) = self.st_span(b);
        let bd = &self.buildings[b];
        let obj = |x: i32, y: i32| {
            put.iter()
                .rev()
                .find(|p| (p.0, p.1) == (x, y))
                .map(|p| p.2)
                .unwrap_or_else(|| self.st_get(b, f, x, y).0)
        };
        let open =
            |x: i32, y: i32| x >= lo && y >= lo && x <= xhi && y <= yhi && !blocks(obj(x, y));
        let mut seeds = vec![];
        for y in lo..=yhi {
            for x in lo..=xhi {
                if !open(x, y) {
                    continue;
                }
                let start = if f == 0 {
                    [(0, 0), (0, 1), (0, -1), (1, 0), (-1, 0)]
                        .iter()
                        .any(|&(dx, dy)| self.obj(bd.x + x + dx, bd.y + y + dy) == O_DOOR)
                } else {
                    seeds.is_empty()
                };
                if start {
                    seeds.push((x, y));
                }
            }
        }
        if seeds.is_empty() {
            return false;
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
        // whole, and with room left for the stairs: a free tile along the
        // back wall or the left with a free one before it
        let whole =
            (lo..=yhi).all(|y| (lo..=xhi).all(|x| !open(x, y) || seen[(y * bd.w + x) as usize]));
        let stair_room = (lo..xhi).any(|x| open(x, lo) && open(x, lo + 1))
            || (lo + 1..yhi).any(|y| open(lo, y) && open(lo + 1, y));
        whole && (stair_room || bd.floors.is_empty() && f == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homes_are_furnished_each_their_own_way() {
        let m = generate(1997);
        let mut layouts = std::collections::HashSet::new();
        let (mut composed, mut split) = (0, 0);
        let mut lands = std::collections::HashSet::new();
        for bd in &m.buildings {
            for f in 0..=bd.floors.len() {
                let grid: Vec<u8> = (0..bd.h)
                    .flat_map(|y| (0..bd.w).map(move |x| (x, y)))
                    .map(|(x, y)| m.obj_on(bd.x + x, bd.y + y, f as u8).0)
                    .collect();
                if grid.contains(&O_PARTWALL) {
                    split += 1;
                    lands.insert(format!("{:?}", land_of(bd.style)));
                    // the doorway in it, and the wall straight through
                    assert!(grid.contains(&O_ARCH));
                }
                if bd.vendor == V_FOLK || f > 0 {
                    composed += 1;
                    layouts.insert(grid);
                }
            }
        }
        assert!(split >= 60, "storeys split into rooms: {split}");
        // rugs laid, each within its house and on a storey it has
        assert!(m.rugs.len() >= 80, "rugs: {}", m.rugs.len());
        for r in &m.rugs {
            let bd = &m.buildings[r.b];
            assert!(r.fl as usize <= bd.floors.len());
            assert!(bd.contains(r.x0, r.y0) && bd.contains(r.x1, r.y1));
        }
        // the new things are about
        for o in [O_CRADLE, O_TUB, O_LOOM, O_SCREEN, O_CLOCK, O_TAPESTRY] {
            let any = m.buildings.iter().any(|bd| {
                (0..=bd.floors.len()).any(|f| {
                    (0..bd.h)
                        .any(|y| (0..bd.w).any(|x| m.obj_on(bd.x + x, bd.y + y, f as u8).0 == o))
                })
            });
            assert!(any, "no {o} in any house");
        }
        assert!(lands.len() >= 4, "split rooms in {lands:?}");
        // hardly two alike
        assert!(
            layouts.len() * 10 >= composed * 9,
            "{} layouts among {composed} storeys",
            layouts.len()
        );
    }
}
