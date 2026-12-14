//! A house of the player's own, raised from a deed on open ground
//! (`game/house.rs` says where and when; this puts it up).
//!
//! The ground is cleared for it (trees felled, rocks rolled off). It is a
//! comfortable timber house of three rooms with a garden before it:
//!
//! - the hall, at the front, entered by a double door from the garden: a
//!   great stone fireplace on the back wall with a tiger's head mounted
//!   beside it, a bear-skin rug before the fire between two wing chairs,
//!   pictures on the walls (a ship, the mountains, a stern ancestor), a
//!   stag's head, a bookcase, a suit of armour and a table for supper;
//! - the kitchen, behind on the left: an iron range with a pot on it, a
//!   dresser of plates, herbs drying, a scrubbed worktable, jars and a
//!   barrel, and a still life over the table;
//! - the bedroom, behind on the right: a great bed under a canopy, a
//!   washstand, a wardrobe and a writing desk, a wolf pelt by the bed, a
//!   portrait, and the strongbox (which opens on the owner's bank box);
//! - the garden, fenced, down the path to the gate: roses and flowers, a
//!   beehive, a woodpile against the wall, vegetable beds, a bench and a
//!   well.
//!
//! The corner `(bx, by)` is the plot's top-left: the back rooms' corner.
use super::*;

/// the plot's width, house and garden alike
pub const HOUSE_W: i32 = 10;
/// the back rooms' depth (kitchen and bedroom)
pub const BACK_H: i32 = 5;
/// the hall's depth
pub const HALL_H: i32 = 7;
/// the house's depth, back rooms and hall
pub const HOUSE_H: i32 = BACK_H + HALL_H;
/// the garden's depth, before the house
pub const GARDEN_H: i32 = 5;
/// the whole plot's depth
pub const PLOT_H: i32 = HOUSE_H + GARDEN_H;
/// the house's timber style (one of the land's thin-walled houses)
const STYLE: u8 = 1;
/// the column of the door from the hall into the kitchen, and into the
/// bedroom (from the plot's corner)
pub const KITCHEN_DOOR: i32 = 2;
pub const BEDROOM_DOOR: i32 = 7;

impl Map {
    /// Could a house stand with its plot's corner at (bx, by), with a step
    /// of clear ground before its garden gate? Open, unbuilt, unguarded
    /// land, no more than a step above or below the ground before the gate
    /// (the plot is levelled to it).
    pub fn house_fits(&self, bx: i32, by: i32) -> bool {
        if !inb(bx + 4, by + PLOT_H) {
            return false;
        }
        let lv = self.level(bx + 4, by + PLOT_H) as i32;
        for y in by..by + PLOT_H + 1 {
            for x in bx..bx + HOUSE_W {
                if !inb(x, y) {
                    return false;
                }
                let i = idx(x, y);
                if !matches!(self.t[i], T_GRASS | T_DIRT | T_SAND)
                    || !matches!(
                        self.o[i],
                        O_NONE | O_BUSH | O_FLOWERS | O_MUSHROOM | O_TREE | O_BOULDER
                    )
                    || self.road[i]
                    || self.in_farm(x, y)
                    || (self.level(x, y) as i32 - lv).abs() > 1
                    || self.guarded(x, y)
                    || self.building_at(x, y).is_some()
                    || self.in_void(x, y)
                {
                    return false;
                }
            }
        }
        // the ground before the gate is in reach (what stands about it is
        // cleared, so the rest will be)
        self.reach[idx(bx + 4, by + PLOT_H)] || self.reach[idx(bx + 5, by + PLOT_H)]
    }

    /// Is (x, y) inside the house itself (not the garden)?
    pub fn in_house(&self, (bx, by): (i32, i32), x: i32, y: i32) -> bool {
        x >= bx && y >= by && x < bx + HOUSE_W && y < by + HOUSE_H
    }

    /// Put up the player's house with its plot's corner at (bx, by).
    pub fn raise_house(&mut self, bx: i32, by: i32) {
        for y in by - 1..by + PLOT_H + 2 {
            for x in bx - 1..bx + HOUSE_W + 1 {
                // the ground is cleared: trees felled, rocks rolled off
                if inb(x, y)
                    && matches!(
                        self.o[idx(x, y)],
                        O_BUSH | O_FLOWERS | O_MUSHROOM | O_TREE | O_BOULDER
                    )
                {
                    self.o[idx(x, y)] = O_NONE;
                }
                if inb(x, y) {
                    self.reach[idx(x, y)] = true;
                }
            }
        }
        // the plot levelled to the ground before the gate: dug into a rise,
        // or built up where it falls away
        let lv = self.level(bx + 4, by + PLOT_H);
        for y in by..by + PLOT_H {
            for x in bx..bx + HOUSE_W {
                if inb(x, y) {
                    let i = idx(x, y);
                    self.lv[i] = lv;
                    self.ramp[i] = false;
                }
            }
        }
        let hy = by + BACK_H;
        // the hall: walls round, a double door in its front
        for y in hy..hy + HALL_H {
            for x in bx..bx + HOUSE_W {
                let edge = x == bx || x == bx + HOUSE_W - 1 || y == hy || y == hy + HALL_H - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = STYLE;
                self.road[i] = false;
            }
        }
        for x in [bx + 4, bx + 5] {
            self.set_o(x, hy + HALL_H - 1, O_DOOR);
            let i = idx(x, hy + HALL_H - 1);
            self.door[i] = 0.0;
            self.doors.push(i);
        }
        let first = self.buildings.len();
        self.buildings.push(Building {
            x: bx,
            y: hy,
            w: HOUSE_W,
            h: HALL_H,
            vendor: V_FOLK,
            style: STYLE,
            floors: vec![],
            part_of: None,
        });
        // the kitchen and the bedroom behind, a door from the hall into
        // each and one between them
        self.annex(bx, hy, (bx, by, HOUSE_W, BACK_H), Some(5), &[], &[]);
        for x in [bx + KITCHEN_DOOR, bx + BEDROOM_DOOR] {
            if self.obj(x, hy - 1) != O_DOOR {
                self.set_door(x, hy - 1);
            }
            for y in [hy, hy + 1] {
                self.o[idx(x, y)] = O_NONE;
            }
        }
        // shut, as the house's doors are
        for y in by..hy + HALL_H {
            for x in bx..bx + HOUSE_W {
                let i = idx(x, y);
                if self.o[i] == O_DOOR {
                    self.door[i] = 0.0;
                    if !self.doors.contains(&i) {
                        self.doors.push(i);
                    }
                }
            }
        }

        // ---- furnished. Positions from the plot's corner; `true` turns a
        // thing to face south (its back to the back wall). The wall rows
        // and columns take what hangs or stands against the walls.
        let back = 0; // the back rooms' back wall
        let hb = BACK_H; // the hall's back wall
        let things: &[(i32, i32, u8, bool)] = &[
            // the hall: the fireside along the back wall
            (1, hb, O_SHELF, true),
            (3, hb, O_PAINT_SHIP, true),
            (4, hb, O_FIREPLACE, true),
            (5, hb, O_TIGERHEAD, true),
            (6, hb, O_PAINT_LAND, true),
            (8, hb, O_CANDLES, true),
            // (the chairs keep out from before the fire, so it is seen)
            (3, hb + 1, O_ARMCHAIR, true),
            (5, hb + 2, O_ARMCHAIR, true),
            (4, hb + 2, O_BEARRUG, true),
            // down the left wall
            (0, hb + 1, O_PAINT_FACE, false),
            (0, hb + 2, O_ANTLERS, false),
            (0, hb + 3, O_ARMOUR, false),
            (0, hb + 5, O_PLANT, false),
            // supper by the window
            (7, hb + 4, O_TABLE, false),
            (6, hb + 4, O_CHAIR, false),
            (7, hb + 3, O_CHAIR, true),
            // the kitchen
            (1, back, O_STOVE, true),
            (2, back, O_HERBS, true),
            (3, back, O_CUPBOARD, true),
            (0, 1, O_BARREL, false),
            (0, 2, O_JARS, false),
            (0, 3, O_SACKS, false),
            (2, 2, O_WORKTABLE, false),
            (1, 2, O_STOOL, false),
            // the bedroom
            (5, back, O_PAINT_STILL, true),
            (6, back, O_WASHSTAND, true),
            (7, back, O_BIGBED, true),
            (8, back, O_WARDROBE, true),
            (5, 1, O_DESK, false),
            (5, 3, O_PAINT_FACE, false),
            (7, 2, O_PELT, true),
            (8, 3, O_CHEST, true),
        ];
        for &(dx, dy, o, south) in things {
            let (x, y) = (bx + dx, by + dy);
            let i = idx(x, y);
            self.o[i] = o;
            self.style[i] = if south { STYLE | FACE_S } else { STYLE };
        }

        // ---- the garden: a picket fence round it, a path to the gate,
        // flowers and a hive on the left, vegetables and a bench on the right
        let gy = by + HOUSE_H;
        for y in gy..gy + GARDEN_H {
            for x in bx..bx + HOUSE_W {
                let i = idx(x, y);
                self.t[i] = T_GRASS;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                let fence = (x == bx || x == bx + HOUSE_W - 1 || y == gy + GARDEN_H - 1)
                    && !(y == gy + GARDEN_H - 1 && (x == bx + 4 || x == bx + 5));
                if fence {
                    self.o[i] = O_FENCE;
                    self.style[i] = 0;
                }
                if x == bx + 4 || x == bx + 5 {
                    self.t[i] = T_DIRT;
                }
            }
        }
        for &(dx, dy, o, south) in &[
            (1, 0, O_WOODPILE, true),
            (2, 0, O_ROSES, true),
            (3, 0, O_ROSES, true),
            (1, 1, O_FLOWERS, false),
            (2, 2, O_BEEHIVE, false),
            (1, 3, O_FLOWERS, false),
            (3, 2, O_FLOWERS, false),
            (6, 0, O_ROSES, true),
            (8, 0, O_ROSES, true),
            (8, 3, O_WELL, false),
            (3, 3, O_FLOWERS, false),
            (7, 1, O_CABBAGES, false),
            (8, 1, O_PUMPKINS, false),
            (7, 2, O_PUMPKINS, false),
            (8, 2, O_CABBAGES, false),
            (6, 3, O_BENCH, true),
        ] {
            let i = idx(bx + dx, gy + dy);
            self.o[i] = o;
            self.style[i] = if south { FACE_S } else { 0 };
        }

        self.thin_walls_from(first);
        for y in by..gy + GARDEN_H {
            for x in bx..bx + HOUSE_W {
                let i = idx(x, y);
                self.reach[i] = !blocks(self.o[i]);
            }
        }
    }
}
