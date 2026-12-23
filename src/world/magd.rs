//! Maidenburg: a fortress city in little on the empty east coast, between
//! the Vale and the haven, after Magdeburg on the Elbe.
//!
//! - **The fortress**: a curtain wall with round towers under red tile, a
//!   gatehouse on the south, and round it earth bastions thrown out in
//!   points and a wet moat that runs to the sea. The road from the Vale
//!   down to the haven goes through it, in by the north gate and out by the
//!   south, over a bridge at each.
//! - **The cathedral**: a long nave of pale stone under slate with its two
//!   great towers side by side at the front of it (`render/dom.rs`), to be
//!   seen from far out at sea.
//! - **The old market** before it: the Golden Rider under his canopy, a
//!   well, stalls; and the smithy, the cellar tavern, the store and the
//!   bank, each under red tiles.
//!
//! It is guarded ground. Everything here draws on its own stream of chance,
//! so the rest of a seed's world comes out as it always has.

use super::*;

/// the fortress's corner and size, its walls included
pub const MAGD: (i32, i32, i32, i32) = (198, 106, 32, 26);
/// the cathedral's nave, from there: corner and size
const NAVE: (i32, i32, i32, i32) = (6, 2, 14, 9);
/// how far a bastion's point stands out from the wall's corner
const POINT: i32 = 5;

/// How far (x, y) is outside the fortress's earthworks: 0 within them.
fn beyond(x: i32, y: i32) -> i32 {
    let (x0, y0, w, h) = MAGD;
    let (x1, y1) = (x0 + w - 1, y0 + h - 1);
    let wall = (x0 - x).max(x - x1).max(y0 - y).max(y - y1) - 1;
    let point = |cx: i32, cy: i32| (x - cx).abs() + (y - cy).abs() - POINT;
    (wall.min(point(x0, y0)).min(point(x1, y0)))
        .min(point(x0, y1))
        .min(point(x1, y1))
        .max(0)
}

impl Map {
    /// In Maidenburg, its walls and its earthworks.
    pub fn in_magd(&self, x: i32, y: i32) -> bool {
        let (x0, y0, w, h) = MAGD;
        !self.spires.is_empty()
            && (x0 - 9..x0 + w + 9).contains(&x)
            && (y0 - 9..y0 + h + 9).contains(&y)
            && beyond(x, y) == 0
    }

    pub(super) fn maidenburg(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x3a6d_e8b6);
        let (x0, y0, w, h) = MAGD;
        let (x1, y1) = (x0 + w - 1, y0 + h - 1);
        // (not where the travellers' roads already run: another seed's land)
        let mut tiles = self.roads.iter().flat_map(|r| r.tiles.iter());
        if tiles.any(|&(x, y)| beyond(x, y) <= 4) {
            return;
        }
        // nor is anyone left standing in the moat
        self.npcs.retain(|n| beyond(n.1, n.2) > 4);
        self.posts.retain(|p| beyond(p.0, p.1) > 6);
        self.npcs.retain(|n| n.0 != V_GUARD || beyond(n.1, n.2) > 9);
        // the gate's columns on the south wall
        let gx = x0 + 14;
        // and those of the north gate, west of the cathedral
        let ngx = x0 + 3;

        // ---- the ground: level within, grass on the earthworks, the moat
        // round their points, the land cleared raggedly beyond
        for y in y0 - 13..=y1 + 13 {
            for x in x0 - 13..=x1 + 13 {
                if !inb(x, y) || self.in_elf(x, y) {
                    continue;
                }
                let i = idx(x, y);
                let d = beyond(x, y);
                if d <= 4 && !(d >= 3 && self.t[i] == T_WATER) {
                    let inside = x > x0 && x < x1 && y > y0 && y < y1;
                    let moat = (1..=2).contains(&d);
                    self.t[i] = if moat {
                        T_WATER
                    } else if inside && rng.f() < 0.8 {
                        T_COBBLE
                    } else {
                        T_GRASS
                    };
                    self.o[i] = O_NONE;
                    self.style[i] = 0;
                    self.res[i] = 0;
                    self.road[i] = false;
                    self.ramp[i] = false;
                    elev[i] = if moat { 0.2 } else { 0.42 };
                } else if d <= 9
                    && matches!(self.o[i], O_TREE | O_BUSH | O_BOULDER)
                    && rng.f() < 1.1 - d as f32 * 0.1
                {
                    self.o[i] = O_NONE;
                }
            }
        }
        // the moat's mouth, where the river lets it out to the sea
        for y in y0 + 11..y0 + 14 {
            for x in x1 + 2..W {
                let i = idx(x, y);
                if self.t[i] == T_WATER && beyond(x, y) > 2 {
                    break;
                }
                self.t[i] = T_WATER;
                self.o[i] = O_NONE;
                self.road[i] = false;
                elev[i] = 0.2;
            }
        }

        // ---- the walls and the towers
        self.castle_wall((x0, y0), (ngx - 1, y0));
        self.castle_wall((ngx + 2, y0), (x1, y0));
        self.castle_wall((x0, y0), (x0, y1));
        self.castle_wall((x1, y0), (x1, y1));
        self.castle_wall((x0, y1), (gx - 1, y1));
        self.castle_wall((gx + 2, y1), (x1, y1));
        for (tx, ty) in [(x0, y0), (x1 - 2, y0), (x0, y1 - 2), (x1 - 2, y1 - 2)] {
            self.tower(tx, ty, 3);
        }
        for (tx, ty) in [
            (ngx + 2, y0),
            (gx - 2, y1 - 1),
            (gx + 2, y1 - 1),
            (x0, y0 + 12),
            (x1 - 1, y0 + 12),
            (gx + 9, y1 - 1),
        ] {
            self.tower(tx, ty, 2);
        }
        for x in gx..gx + 2 {
            self.t[idx(x, y1)] = T_COBBLE;
        }
        for y in y0..y0 + 13 {
            for x in ngx..ngx + 2 {
                self.t[idx(x, y)] = T_COBBLE;
            }
        }

        // ---- the cathedral, its towers at the east end of the nave
        let (nx, ny, nw, nh) = NAVE;
        let (nx, ny) = (x0 + nx, y0 + ny);
        self.nave(nx, ny, nw, nh);
        for ty in [ny, ny + nh - 3] {
            let tx = nx + nw;
            self.spires.push((tx, ty, 3));
            for y in ty..ty + 3 {
                for x in tx..tx + 3 {
                    let i = idx(x, y);
                    self.t[i] = T_COBBLE;
                    self.o[i] = O_WALL;
                    self.style[i] = WALL_TOWER;
                }
            }
        }

        // ---- the houses about the old market
        for (bx, by, vendor) in [
            (x0 + 3, y0 + 14, V_SMITH),
            (x0 + 20, y0 + 14, V_BANKER),
            (x0 + 23, y0 + 5, V_BARKEEP),
        ] {
            self.building(bx, by, 3, vendor);
        }
        // the Golden Rider before the church door, and what a market has
        self.w_great(gx, y0 + 14, crate::bake::towns::T_RIDER, false, &[(0, 0)]);
        let things: [(i32, i32, u8); 16] = [
            (gx - 2, y0 + 17, O_WELL),
            (gx - 2, y0 + 13, O_LAMP),
            (gx + 4, y0 + 13, O_LAMP),
            (gx - 1, y1 - 3, O_LAMP),
            (gx + 2, y1 - 3, O_LAMP),
            (x0 + 2, y0 + 5, O_TREE),
            (x0 + 2, y0 + 8, O_TREE),
            (x0 + 2, y0 + 11, O_FLOWERS),
            (x0 + 1, y0 + 11, O_FLOWERS),
            (x0 + 1, y1 - 4, O_BARREL),
            (x0 + 1, y1 - 5, O_BARREL),
            (x1 - 1, y1 - 5, O_CRATE),
            (x1 - 1, y1 - 6, O_SACKS),
            (gx - 1, y1 + 1, O_LAMP),
            (gx + 2, y1 + 1, O_LAMP),
            (x1 - 2, y0 + 3, O_FLOWERS),
        ];
        for (x, y, o) in things {
            if self.obj(x, y) == O_NONE {
                self.set_o(x, y, o);
            }
        }
        for (x, y) in [
            (gx - 2, y1 - 3),
            (gx + 3, y1 - 3),
            (nx + 5, ny + nh + 1),
            (nx + 9, ny + nh + 1),
        ] {
            self.npcs.push((V_GUARD, x, y));
        }
        for (x, y) in [
            (gx + 2, y0 + 15),
            (gx - 1, y0 + 18),
            (gx + 3, y0 + 20),
            (x0 + 4, y0 + 22),
            (x0 + 24, y0 + 22),
            (x0 + 21, y0 + 12),
        ] {
            if self.obj(x, y) == O_NONE {
                self.npcs.push((V_FOLK, x, y));
            }
        }

        // ---- a bridge at each gate, and the road on from it
        for (x, y, dir) in [(ngx, y0, -1), (gx, y1, 1)] {
            for k in 1..=6 {
                for x in x..x + 2 {
                    let i = idx(x, y + dir * k);
                    self.t[i] = if self.t[i] == T_WATER {
                        T_BRIDGE
                    } else {
                        T_COBBLE
                    };
                    self.o[i] = O_NONE;
                    self.road[i] = true;
                    elev[i] = 0.42;
                }
            }
            let out = (x, y + dir * 6);
            let near = (0..H * W)
                .map(|i| (i % W, i / W))
                .filter(|&(a, b)| {
                    (b - y) * dir > 7
                        && (b - y).abs() < 45
                        && self.road[idx(a, b)]
                        && beyond(a, b) > 4
                })
                .min_by_key(|&(a, b)| (a - out.0).pow(2) + (b - out.1).pow(2));
            if let Some(to) = near {
                self.carve_road(out, to, seed ^ 0x3a6);
            }
        }
        self.pois.push(("Maidenburg", x0 + w / 2, y0 + h / 2));
        self.pois.push(("Cathedral", nx + nw / 2, ny + nh + 1));
    }

    /// The nave: gothic stone, the altar at the back between candles, rows of
    /// benches, a tomb, and one who keeps it and can mend the hurt.
    fn nave(&mut self, bx: i32, by: i32, w: i32, h: i32) {
        for y in by..by + h {
            for x in bx..bx + w {
                let edge = x == bx || x == bx + w - 1 || y == by || y == by + h - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = WALL_GOTHIC;
            }
        }
        let door = bx + w / 2;
        self.set_door(door, by + h - 1);
        self.set_door(door + 1, by + h - 1);
        for (x, o) in [
            (7, O_STATUE),
            (6, O_CANDLES),
            (9, O_CANDLES),
            (2, O_SHELF),
            (4, O_STATUE),
            (11, O_STATUE),
        ] {
            self.place(bx + x, by + 1, o, true);
        }
        for y in [3, 4, 5, 6] {
            for x in [2, 3, 4, 5, 9, 10, 11] {
                self.set_o(bx + x, by + y, O_STOOL);
            }
        }
        self.set_o(bx + 1, by + 3, O_CANDLES);
        self.set_o(bx + w - 2, by + 3, O_CANDLES);
        self.buildings.push(Building {
            x: bx,
            y: by,
            w,
            h,
            vendor: V_HEALER,
            style: WALL_GOTHIC,
            floors: vec![],
            part_of: None,
        });
        self.npcs.push((V_HEALER, door + 1, by + 2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fortress stands whole on its coast behind its moat, with two ways
    /// in; and everyone in it can be walked to from the town.
    #[test]
    fn maidenburg_stands_behind_its_moat_and_is_reachable() {
        let mut stood = 0;
        for seed in [1409u32, 7, 99, 1997, 640] {
            let mut m = generate(seed);
            if !m.pois.iter().any(|p| p.0 == "Maidenburg") {
                assert!(!matches!(seed, 640 | 1997));
                assert!(m.spires.is_empty() && !m.in_magd(MAGD.0 + 5, MAGD.1 + 5));
                continue;
            }
            stood += 1;
            let (x0, y0, w, h) = MAGD;
            let (x1, y1) = (x0 + w - 1, y0 + h - 1);
            assert_eq!(m.realm(x0, y1), R_NORTH);
            for y in y0..=y1 {
                assert_eq!(
                    (m.obj(x0, y), m.obj(x1, y)),
                    (O_WALL, O_WALL),
                    "{seed}: {y}"
                );
            }
            for y in [y0, y1] {
                let gaps = (x0..=x1).filter(|&x| m.obj(x, y) != O_WALL).count();
                assert_eq!(gaps, 2, "seed {seed}");
            }
            // water all round, but for the bridges
            let dry: Vec<_> = (y0 - 9..y1 + 9)
                .flat_map(|y| (x0 - 9..x1 + 9).map(move |x| (x, y)))
                .filter(|&(x, y)| inb(x, y) && beyond(x, y) == 1 && m.tile(x, y) != T_WATER)
                .collect();
            assert!(dry.len() <= 4 + 2, "seed {seed}: {dry:?}");
            let (sx, sy) = m.start;
            let folk: Vec<_> = (m.npcs.iter())
                .filter(|n| m.in_magd(n.1, n.2))
                .copied()
                .collect();
            assert!(folk.len() >= 12, "seed {seed}: {}", folk.len());
            for (v, x, y) in folk {
                assert!(
                    m.find_path_as(sx, sy, x, y, 1, PERSON).is_some(),
                    "seed {seed}: {v} at {x},{y} cut off"
                );
            }
            // and the road goes through it, from the Vale to the haven
            let way = m.find_path_as(200, 98, x0 + 15, y1 + 6, 3, PERSON).unwrap();
            assert!(way
                .iter()
                .any(|&(x, y)| (x, y) == (x0 + 3, y0) || (x, y) == (x0 + 4, y0)));
            assert!(m.guarded(x0 + w / 2, y0 + h / 2));
            assert_eq!(m.spires.len(), 2);
        }
        assert!(stood >= 3, "{stood}");
    }
}
