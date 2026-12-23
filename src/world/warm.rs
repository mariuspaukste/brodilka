//! What stands about in Rome, the tropics and the desert besides their
//! houses (`bake/warm.rs`): markets, washing, altars, cows in the way.
//! Set down after everything else, and on its own: none of it takes from
//! the streams of chance the lands are made by.
use super::*;
use crate::bake::warm as art;

/// the style bits of an `O_PROP` whose picture is on the warm lands' sheets
pub const SHEET_WARM: u8 = 3;

impl Map {
    /// Picture `k` of the warm lands' small sheet, on (x, y) or as near to
    /// it as there is room, clear of doors.
    pub(super) fn w_put(&mut self, x: i32, y: i32, k: usize, turn: bool) {
        let at = |m: &Map, x: i32, y: i32| {
            inb(x, y)
                && m.o[idx(x, y)] == O_NONE
                && !matches!(
                    m.t[idx(x, y)],
                    T_WATER | T_MOUNT | T_VOID | T_FLOOR | T_BRIDGE
                )
                && !m.npcs.iter().any(|n| (n.1, n.2) == (x, y))
                && ![(0, -1), (0, 1), (1, 0), (-1, 0), (0, -2)]
                    .iter()
                    .any(|d| m.obj(x + d.0, y + d.1) == O_DOOR)
                && !m.stalls.contains(&(x, y))
        };
        let near = (0..3i32).flat_map(|r| {
            (-r..=r)
                .flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy, dx.abs().max(dy.abs()) == r)))
        });
        for (dx, dy, edge) in near {
            if edge && at(self, x + dx, y + dy) {
                let i = idx(x + dx, y + dy);
                self.o[i] = O_PROP;
                self.style[i] = SHEET_WARM | if turn { FACE_S } else { 0 };
                self.res[i] = k as u8;
                return;
            }
        }
    }
    /// One of the great ones, whatever stood there; `part` is the ground it
    /// shuts, in tiles from it (with none of its own, one walks under it).
    pub(super) fn w_great(&mut self, x: i32, y: i32, k: usize, turn: bool, part: &[(i32, i32)]) {
        for &(dx, dy) in part {
            let (dx, dy) = if turn { (dy, dx) } else { (dx, dy) };
            if inb(x + dx, y + dy) {
                let j = idx(x + dx, y + dy);
                self.o[j] = O_PART;
                self.style[j] = 0;
            }
        }
        let i = idx(x, y);
        self.o[i] = if part.contains(&(0, 0)) {
            O_PROP
        } else {
            O_PROP_SOFT
        };
        self.style[i] = SHEET_WARM | if turn { FACE_S } else { 0 };
        self.res[i] = k as u8;
    }
    /// A market of its own: stalls of two tiles, each with its keeper at the
    /// end of the counter, and the ground its shoppers keep to.
    fn bazaar(&mut self, rect: (i32, i32, i32, i32), stalls: &[(i32, i32, u8)]) {
        self.bazaars.push(rect);
        for &(x, y, kind) in stalls {
            let free = |m: &Map, x: i32, y: i32| m.obj(x, y) == O_NONE && m.tile(x, y) != T_WATER;
            if !(-1..=1).all(|dx| free(self, x + dx, y)) || !free(self, x + 1, y + 1) {
                continue;
            }
            for sx in [x, x + 1] {
                let i = idx(sx, y);
                self.o[i] = O_STALL;
                self.style[i] = kind;
                self.road[i] = false;
                self.stalls.push((sx, y + 1));
            }
            self.npcs.push((V_STALL, x - 1, y));
        }
        let (x0, y0, x1, y1) = rect;
        // the shoppers
        let mut n = 0;
        for y in (y0 + 1..y1 - 1).step_by(2) {
            for x in (x0 + 2..x1 - 2).step_by(5) {
                if n < 12
                    && self.obj(x, y) == O_NONE
                    && !matches!(self.tile(x, y), T_WATER | T_FLOOR)
                {
                    self.npcs.push((V_FOLK, x, y));
                    n += 1;
                }
            }
        }
    }

    pub(super) fn dress_rome(&mut self) {
        let (x0, y0, _, _) = super::empires::ROMA;
        // the Forum's market, and what a Forum has
        self.bazaar(
            (x0 + 15, y0 + 24, x0 + 37, y0 + 30),
            &[(52, 680, 1), (56, 680, 4), (63, 680, 0), (67, 680, 3)],
        );
        self.w_great(64, 672, art::WG_OBELISK, false, &[(0, 0)]);
        self.w_great(74, 676, art::WG_ARCH, false, &[(0, -1), (0, 2)]);
        for (x, y, k, turn) in [
            (57, 668, art::W_EAGLE, false),
            (62, 668, art::W_EAGLE, false),
            (53, 669, art::W_ALTAR, false),
            (67, 673, art::W_SUNDIAL, false),
            (50, 674, art::W_HERM, false),
            (69, 670, art::W_HERM, true),
            (50, 670, art::W_HERM, false),
            // the shops along the two streets
            (57, 686, art::W_THERMO, false),
            (57, 693, art::W_ROMSTALL, false),
            (57, 662, art::W_ROMSTALL + 1, false),
            (46, 675, art::W_ROMSTALL, true),
            (43, 675, art::W_MODIUS, true),
            (45, 671, art::W_AMPHORAE, false),
            (47, 664, art::W_AMPHORAE, true),
            (77, 674, art::W_LITTER, true),
            (82, 674, art::W_HERM, true),
            (75, 681, art::W_RUIN, false),
            (82, 682, art::W_RUIN, true),
            (74, 658, art::W_HERM, false),
            (70, 685, art::W_ROMSTALL, false),
            (66, 684, art::W_EAGLE, false),
            (63, 696, art::W_RUIN, false),
            // the legion's camp, and the villa at the vintage
            (96, 708, art::W_EAGLE, false),
            (99, 708, art::W_EAGLE, false),
            (79, 729, art::W_PRESS, false),
            (76, 727, art::W_TREADING, false),
            (90, 727, art::W_PRESS, true),
            (79, 719, art::W_AMPHORAE, false),
            (88, 730, art::W_SUNDIAL, false),
        ] {
            self.w_put(x, y, k, turn);
        }
        for (x, y) in [(71, 687), (77, 688), (74, 694), (70, 692)] {
            self.npcs.push((V_FOLK, x, y));
        }
    }

    pub(super) fn dress_south(&mut self) {
        // Suryagarh's square
        self.bazaar(
            (40, 260, 72, 266),
            &[(47, 262, 0), (50, 262, 3), (58, 262, 5), (68, 262, 1)],
        );
        self.w_great(43, 251, art::WG_BANYAN, false, &[(0, 0)]);
        // Kanakpur's bazaar along the cross street, and its ghats
        self.bazaar(
            (117, 277, 158, 284),
            &[(122, 278, 0), (127, 278, 3), (143, 278, 5), (149, 278, 1)],
        );
        self.w_great(130, 273, art::WG_BANYAN, false, &[(0, 0)]);
        for (x, y, k, turn) in [
            (34, 260, art::W_SPICES, true),
            (42, 260, art::W_GARLANDS, true),
            (63, 259, art::W_BRASS, true),
            (66, 259, art::W_DYED, true),
            (70, 259, art::W_DYED, true),
            (63, 257, art::W_LAMPTREE, false),
            (68, 257, art::W_LAMPTREE, false),
            (47, 257, art::W_LAMPTREE, false),
            (56, 257, art::W_LAMPTREE, false),
            (50, 267, art::W_COBRA, false),
            (55, 267, art::W_SPICES, false),
            (40, 263, art::W_ZEBU, false),
            (54, 272, art::W_ZEBU, true),
            (44, 249, art::W_PARASOL, false),
            (35, 266, art::W_BRASS, true),
            // Kanakpur
            (133, 277, art::W_GARLANDS, true),
            (141, 277, art::W_GARLANDS, true),
            (119, 283, art::W_SPICES, false),
            (133, 283, art::W_BRASS, false),
            (142, 283, art::W_SPICES, false),
            (145, 281, art::W_ZEBU, false),
            (128, 293, art::W_ZEBU, true),
            (143, 293, art::W_DYED, true),
            (147, 293, art::W_DYED, true),
            (151, 293, art::W_DYED, true),
            (119, 293, art::W_BRASS, true),
            (131, 294, art::W_COBRA, false),
            (134, 294, art::W_LAMPTREE, false),
            (140, 294, art::W_LAMPTREE, false),
            (122, 298, art::W_PARASOL, false),
            (130, 298, art::W_PARASOL, true),
            (146, 298, art::W_PARASOL, false),
            (153, 298, art::W_PARASOL, true),
        ] {
            self.w_put(x, y, k, turn);
        }
        for (x, y) in [(124, 302), (128, 304), (150, 303), (156, 305)] {
            if self.tile(x, y) == T_WATER && self.obj(x, y) == O_NONE {
                let i = idx(x, y);
                self.o[i] = O_PROP;
                self.style[i] = SHEET_WARM | if x % 4 == 0 { FACE_S } else { 0 };
                self.res[i] = art::W_RIVERBOAT as u8;
            }
        }
        for (x, y) in [(124, 299), (133, 299), (149, 299), (143, 298)] {
            self.npcs.push((V_FOLK, x, y));
        }
    }

    pub(super) fn dress_desert(&mut self, seed: u32) {
        for (x, y, k, turn) in [
            // Shabwa: the souq and its yards
            (58, 362, art::W_RUGS, true),
            (61, 361, art::W_RUGS, true),
            (88, 361, art::W_RUGS, true),
            (59, 366, art::W_DATES, false),
            (76, 361, art::W_DATES, true),
            (69, 376, art::W_CENSER, false),
            (76, 376, art::W_CENSER, false),
            (69, 361, art::W_CENSER, false),
            (74, 361, art::W_CENSER, false),
            (56, 365, art::W_COFFEE, false),
            (89, 367, art::W_COFFEE, false),
            (62, 377, art::W_FALCON, false),
            (91, 369, art::W_SADDLE, false),
            (92, 366, art::W_SADDLE, true),
            (57, 376, art::W_SADDLE, false),
            (60, 354, art::W_WATERJARS, false),
            (84, 353, art::W_WATERJARS, true),
            (63, 371, art::W_WATERJARS, false),
            (69, 353, art::W_WATERJARS, false),
        ] {
            self.w_put(x, y, k, turn);
        }
        for (x, y, turn) in [(70, 356, true), (70, 351, true)] {
            self.w_great(x, y, art::WG_AWNING, turn, &[]);
        }
        // the camp of the tent-dwellers by the oasis
        let (cx, cy) = super::desert::OASIS;
        for (dx, dy, turn) in [
            (-15, -6, false),
            (-13, 9, false),
            (17, 5, true),
            (5, -10, true),
        ] {
            let (x, y) = (cx + dx, cy + dy);
            if (-1..=1)
                .all(|v| (-1..=1).all(|u| matches!(self.tile(x + u, y + v), T_SAND | T_DIRT)))
            {
                for v in -2..=2 {
                    for u in -2..=2 {
                        self.set(x + u, y + v, T_SAND, O_NONE);
                    }
                }
                self.w_great(
                    x,
                    y,
                    art::WG_TENT,
                    turn,
                    &[(0, 0), (-1, 0), (-1, -1), (-1, 1), (0, -1), (0, 1)],
                );
                self.w_put(x + 2, y + 2, art::W_COFFEE, false);
                self.w_put(x - 2, y + 3, art::W_SADDLE, turn);
                self.w_put(x + 3, y - 1, art::W_WATERJARS, turn);
                self.npcs.push((V_FOLK, x + 2, y));
                self.npcs.push((V_FOLK, x + 1, y + 3));
                self.spawns.push(("camel", x, y + 4, 3, 2));
            }
        }
        self.w_put(cx - 10, cy + 6, art::W_FALCON, false);
        self.spawns.extend([
            ("sheep", cx - 11, cy - 3, 4, 4),
            ("dog", cx - 12, cy + 7, 4, 1),
        ]);
        // frankincense on the stony ground
        for y in super::south::SURYA.1 + 80..LAND_H - 4 {
            for x in 4..W - 4 {
                let i = idx(x, y);
                if self.in_desert(x, y)
                    && self.t[i] == T_DIRT
                    && self.o[i] == O_NONE
                    && !self.road[i]
                    && !self.in_shabwa(x, y)
                    && hash(x, y, seed ^ 0x0f4a)
                        < 0.012
                            + 0.03
                                * (fbm(x as f32 / 14.0, y as f32 / 14.0, seed ^ 0x0f4b) > 0.6)
                                    as i32 as f32
                {
                    self.o[i] = O_PROP;
                    self.style[i] = SHEET_WARM | if x % 2 == 0 { FACE_S } else { 0 };
                    self.res[i] = art::W_OLIBANUM as u8;
                }
            }
        }
    }
}
