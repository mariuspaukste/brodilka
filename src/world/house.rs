//! A house of the player's own, raised from a deed on open ground
//! (`game/house.rs` says where and when; this puts it up).
//!
//! The ground is cleared for it (trees felled, rocks rolled off). It is a
//! small timber house like the village's, 8 by 6 with a double door
//! on its south side, furnished with a bed, a hearth, a table and stool, a
//! shelf and a strongbox; the strongbox opens on the owner's bank box.
use super::*;

pub const HOUSE_W: i32 = 8;
pub const HOUSE_H: i32 = 6;
/// the house's timber style (one of the land's thin-walled houses)
const STYLE: u8 = 1;

impl Map {
    /// Could a house stand with its corner at (bx, by), with a step of
    /// clear ground before its door? Open, level, unbuilt, unguarded land.
    pub fn house_fits(&self, bx: i32, by: i32) -> bool {
        let lv = self.level(bx, by);
        for y in by..by + HOUSE_H + 1 {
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
                    || self.level(x, y) != lv
                    || self.is_ramp(x, y)
                    || self.guarded(x, y)
                    || self.building_at(x, y).is_some()
                    || self.in_void(x, y)
                {
                    return false;
                }
            }
        }
        // the ground before its door is in reach (what stands about it is
        // cleared, so the rest will be)
        self.reach[idx(bx + 3, by + HOUSE_H)] || self.reach[idx(bx + 4, by + HOUSE_H)]
    }

    /// Put up the player's house with its corner at (bx, by).
    pub fn raise_house(&mut self, bx: i32, by: i32) {
        for y in by - 1..by + HOUSE_H + 2 {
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
        for y in by..by + HOUSE_H {
            for x in bx..bx + HOUSE_W {
                let edge = x == bx || x == bx + HOUSE_W - 1 || y == by || y == by + HOUSE_H - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = STYLE;
                self.reach[i] = !edge;
            }
        }
        for x in [bx + 3, bx + 4] {
            let i = idx(x, by + HOUSE_H - 1);
            self.o[i] = O_DOOR;
            self.door[i] = 0.0;
            self.doors.push(i);
            self.reach[i] = true;
        }
        // furnished: the bed and the strongbox at the back, the hearth on
        // the left, a table and stool, a shelf, a plant by the door
        let back = by + 1;
        for (x, y, o, south) in [
            (bx + 1, back, O_CHEST, true),
            (bx + 2, back, O_SHELF, true),
            (bx + 6, back, O_BED, true),
            (bx + 1, by + 3, O_HEARTH, false),
            (bx + 5, by + 3, O_TABLE, false),
            (bx + 5, by + 4, O_STOOL, true),
            (bx + 6, by + 4, O_PLANT, false),
        ] {
            if size(o).0 > 1 {
                self.place(x, y, o, south);
            } else {
                let i = idx(x, y);
                self.o[i] = o;
                if south {
                    self.style[i] |= FACE_S;
                }
            }
            if blocks(o) {
                self.reach[idx(x, y)] = false;
            }
        }
        let first = self.buildings.len();
        self.buildings.push(Building {
            x: bx,
            y: by,
            w: HOUSE_W,
            h: HOUSE_H,
            vendor: V_FOLK,
            style: STYLE,
            floors: vec![],
            part_of: None,
        });
        self.thin_walls_from(first);
    }
}
