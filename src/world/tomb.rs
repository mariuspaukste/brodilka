//! **The King's House**, inside the greatest of the Three Kings
//! (`world/erg.rs`): the hall of pillars, the two storerooms (and what was
//! left on guard in them), the room with the scales, and the king's own.
//! One goes in by the dark doorway in the pyramid's eastern face, and out by
//! the stair (`game/dolgrim.rs`).
//!
//! It is built the same in every world, in rows of its own.
use super::*;
use crate::bake::{P_ERG, P_NORSE};

/// the band of rows it lies in, first and one past the last
pub const TOMB_Y0: i32 = 1620;
pub const TOMB_END: i32 = 1664;
/// the stair out, and where one comes in beside it
pub const STAIR: (i32, i32) = (98, 1641);
/// the scales, and the king's place
pub const SCALES: (i32, i32) = (148, 1637);
pub const BIER: (i32, i32) = (170, 1639);
/// its rooms and passages: x, y, width, height
const ROOMS: [(i32, i32, i32, i32); 9] = [
    (97, 1637, 8, 9),
    (105, 1640, 8, 3),
    (113, 1632, 19, 19),
    (121, 1628, 3, 4),
    (115, 1622, 15, 6),
    (121, 1651, 3, 4),
    (115, 1655, 15, 6),
    (132, 1640, 8, 3),
    (140, 1633, 17, 17),
];
const LAST: [(i32, i32, i32, i32); 2] = [(157, 1640, 6, 3), (163, 1634, 13, 14)];

impl Map {
    /// Inside the pyramid.
    pub fn in_tomb(&self, x: i32, y: i32) -> bool {
        inb(x, y) && (nyanza::NYA_END..TOMB_END).contains(&y)
    }

    pub(super) fn tomb(&mut self) {
        for i in idx(0, nyanza::NYA_END)..idx(0, TOMB_END - 1) + W as usize {
            self.t[i] = T_VOID;
            self.o[i] = O_NONE;
            self.style[i] = 0;
            self.road[i] = false;
            self.ramp[i] = false;
            self.lv[i] = 0;
            self.res[i] = 12;
            self.reach[i] = false;
        }
        for (x0, y0, w, h) in ROOMS.into_iter().chain(LAST) {
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    let i = idx(x, y);
                    self.t[i] = T_COBBLE;
                    self.shade[i] = (hash(x, y, 0x70b) * 255.0) as u8;
                }
            }
        }
        // its walls, wherever there is a floor and then none
        for y in TOMB_Y0..TOMB_END - 1 {
            for x in 80..190 {
                let i = idx(x, y);
                let by = (-1..=1).any(|dy| {
                    (-1..=1).any(|dx| {
                        let j = idx(x + dx, y + dy);
                        self.t[j] == T_COBBLE && self.o[j] != O_WALL
                    })
                });
                if self.t[i] == T_VOID && by {
                    self.t[i] = T_DIRT;
                }
            }
        }
        for i in idx(0, TOMB_Y0)..idx(0, TOMB_END - 1) + W as usize {
            if self.t[i] == T_DIRT {
                self.t[i] = T_COBBLE;
                self.o[i] = O_WALL;
                self.style[i] = WALL_REDROCK;
            }
        }
        // pillars, two rows of them, and fires between
        for x in [116, 120, 125, 129] {
            for y in [1635, 1647] {
                self.set_o(x, y, O_PILLAR);
                self.set_o(x, y + if y < 1640 { 3 } else { -3 }, O_PILLAR);
            }
        }
        let fire = P_NORSE + 11;
        for (x, y, k, turn) in [
            (99, 1638, fire, false),
            (103, 1644, fire, false),
            (114, 1633, fire, false),
            (131, 1633, fire, false),
            (114, 1649, fire, false),
            (131, 1649, fire, false),
            (122, 1636, P_ERG + 17, false),
            (122, 1646, P_ERG + 17, false),
            (102, 1638, P_ERG + 24, false),
            (116, 1623, fire, false),
            (128, 1659, fire, false),
            (141, 1634, fire, false),
            (155, 1634, fire, false),
            (141, 1648, fire, false),
            (155, 1648, fire, false),
            (144, 1634, P_ERG + 24, false),
            (152, 1634, P_ERG + 24, false),
            (SCALES.0, SCALES.1, P_ERG + 25, true),
            (146, 1635, fire, false),
            (150, 1635, fire, false),
            (144, 1643, fire, false),
            (152, 1643, fire, false),
            (119, 1643, fire, false),
            (126, 1639, fire, false),
            (168, 1637, fire, false),
            (172, 1637, fire, false),
            (164, 1635, fire, false),
            (174, 1635, fire, false),
            (164, 1646, fire, false),
            (174, 1646, fire, false),
            (172, 1643, P_ERG + 23, true),
        ] {
            let i = idx(x, y);
            self.o[i] = O_PROP;
            self.style[i] = PAGE_TWO | if turn { FACE_S } else { 0 };
            self.res[i] = (k - 256) as u8;
        }
        self.set_o(BIER.0, BIER.1, O_COFFIN);
        for (x, y, o) in [
            (117, 1622, O_JARS),
            (119, 1622, O_JARS),
            (126, 1622, O_JARS),
            (117, 1660, O_JARS),
            (126, 1660, O_JARS),
            (166, 1634, O_JARS),
            (168, 1634, O_JARS),
            (142, 1649, O_DESK),
            (128, 1627, O_SKULLS),
            (116, 1656, O_SKULLS),
        ] {
            self.set_o(x, y, o);
        }
        // (behind those that the Undercroft and Dolgrim have: a save knows
        // them by their place in the list)
        for (x, y) in [(122, 1622), (122, 1660), (170, 1634)] {
            self.set_o(x, y, O_CHEST);
            let i = idx(x, y);
            self.style[i] |= FACE_S;
            self.deep_chests.push((x, y));
        }
        self.set_o(STAIR.0, STAIR.1, O_DEEPDOOR);
        for y in TOMB_Y0..TOMB_END {
            for x in 80..190 {
                let i = idx(x, y);
                self.reach[i] =
                    self.t[i] == T_COBBLE && (self.passable(x, y) || self.o[i] == O_DEEPDOOR);
            }
        }
        // in at the eastern face; a stride out from it on the way back
        let (px, py, n) = erg::PYRAMIDS[0];
        self.tomb_door = ((px + n, py + n / 2), (STAIR.0 + 1, STAIR.1));
        self.pois.push(("The King's House", px + n + 1, py + n / 2));
        self.pois.push(("The Stair", STAIR.0, STAIR.1));
        self.spawns.extend([
            ("skeleton", 122, 1625, 4, 3),
            ("skeleton", 122, 1657, 4, 3),
            ("scorpion", 122, 1641, 6, 2),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kings_house_can_be_walked_from_its_stair_to_the_king() {
        let mut m = generate(640);
        let (door, within) = m.tomb_door;
        assert_eq!(m.realm(door.0, door.1), R_ERG);
        assert!(m.passable(door.0, door.1) && m.reach[idx(door.0, door.1)]);
        assert_eq!(m.realm(within.0, within.1), R_TOMB);
        assert!(m.below(within.0, within.1));
        for (x, y) in [
            (BIER.0 - 1, BIER.1),
            (SCALES.0, SCALES.1 + 1),
            (122, 1624),
            (122, 1659),
            (170, 1635),
        ] {
            assert!(
                m.find_path(within.0, within.1, x, y, 0).is_some(),
                "{x},{y}"
            );
        }
    }
}
