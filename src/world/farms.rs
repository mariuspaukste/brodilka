//! Farms: the fields and the steadings that feed the towns.
//!
//! Each farm is a clearing of flat ground with the farmhouse and its barn,
//! a fenced paddock of cattle or sheep, a pigsty, a yard of hens behind a
//! fence with a coop in it, a well, a cart and a stack of fodder, and its
//! fields: furrowed plots of crops (`O_CROP`, the kind in the tile's style)
//! with tracks between them. What the fields look like goes with the year
//! (`render/farms.rs`): ploughed and bare in winter, shoots in spring,
//! green then golden over the summer, stooks on the stubble at harvest.
//!
//! The farmers are townsfolk at home, the beasts the domestic kind
//! (`game/critters.rs`): they keep to their paddocks, whose gates are
//! doors a beast can't open. No guards keep a farm: a warband marching on
//! the town may pass it by.
//!
//! The farms are placed after everything else in the north and the tropics
//! is laid out, each on the clearest ground near where it is wanted, and
//! draw on their own stream of chance.

use super::*;

/// what grows in a field (a crop tile's style)
pub const CROP_WHEAT: u8 = 0;
pub const CROP_BARLEY: u8 = 1;
pub const CROP_CABBAGE: u8 = 2;
pub const CROP_FLAX: u8 = 3;
pub const CROP_MAIZE: u8 = 4;
pub const CROP_CANE: u8 = 5;
pub const CROP_RICE: u8 = 6;

/// A farm to place: its name, where it is wanted, the beasts in its paddock,
/// and the crops of its fields
struct FarmPlan {
    name: &'static str,
    want: (i32, i32),
    paddock: &'static str,
    crops: [u8; 4],
}

/// the farms, north to south
const FARMS: [FarmPlan; 4] = [
    FarmPlan {
        name: "Eastfield Farm",
        want: (118, 70),
        paddock: "cow",
        crops: [CROP_WHEAT, CROP_CABBAGE, CROP_BARLEY, CROP_FLAX],
    },
    FarmPlan {
        name: "Mill Farm",
        want: (26, 104),
        paddock: "sheep",
        crops: [CROP_BARLEY, CROP_WHEAT, CROP_FLAX, CROP_CABBAGE],
    },
    FarmPlan {
        name: "Southfold",
        want: (70, 114),
        paddock: "cow",
        crops: [CROP_WHEAT, CROP_WHEAT, CROP_CABBAGE, CROP_BARLEY],
    },
    FarmPlan {
        name: "Ganna Farm",
        want: (94, 302),
        paddock: "cow",
        crops: [CROP_CANE, CROP_RICE, CROP_MAIZE, CROP_RICE],
    },
];

/// a farm's size: fields to the west, the steading to the east
const FW: i32 = 33;
const FH: i32 = 20;

impl Map {
    /// Where the beasts of the streets and the farms are at home: guarded
    /// ground and the farms.
    pub fn homely(&self, x: i32, y: i32) -> bool {
        self.guarded(x, y) || self.in_farm(x, y)
    }

    /// On a farm (with a margin). No guards keep a farm, but its beasts are
    /// at home there (`Map::homely`).
    pub fn in_farm(&self, x: i32, y: i32) -> bool {
        self.farms
            .iter()
            .any(|&(x0, y0, x1, y1)| x >= x0 - 2 && y >= y0 - 2 && x < x1 + 2 && y < y1 + 2)
    }

    /// Lay out the farms.
    pub(super) fn farms(&mut self, elev: &mut [f32], seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x00fa_2a5e);
        for plan in FARMS.iter() {
            if let Some((x0, y0)) = self.farm_site(plan.want) {
                self.farm(elev, &mut rng, plan, x0, y0);
            }
        }
    }

    /// The best corner for a farm near `want`: the ground it would take
    /// clear of water, rock, roads, buildings, walls and the guarded places.
    fn farm_site(&self, want: (i32, i32)) -> Option<(i32, i32)> {
        let mut best: Option<((i32, i32), i32)> = None;
        let wr = self.realm(want.0, want.1);
        for oy in -40..=40 {
            for ox in -40..=40 {
                let (x0, y0) = (want.0 + ox - FW / 2, want.1 + oy - FH / 2);
                if x0 < 4 || y0 < 4 || x0 + FW > W - 4 || y0 + FH > LAND_H - 4 {
                    continue;
                }
                let mut cost = (ox.abs() + oy.abs()) * 2;
                // well away from the lairs of the wild
                let (cx, cy) = (x0 + FW / 2, y0 + FH / 2);
                let lair = self.pois.iter().any(|&(n, px, py)| {
                    matches!(
                        n,
                        "Orc Camp"
                            | "Graveyard"
                            | "Troll Hills"
                            | "Dragon Lair"
                            | "Saltgrave"
                            | "Hollowmere"
                            | "Gloamhold"
                    ) && (px - cx).abs().max((py - cy).abs()) < 20
                });
                if lair {
                    continue;
                }
                'scan: for y in y0 - 2..y0 + FH + 2 {
                    for x in x0 - 2..x0 + FW + 2 {
                        let i = idx(x, y);
                        // a stream may run through the fields, not under the
                        // steading
                        let steading = x >= x0 + 15;
                        // a road may run through the fields (it is kept),
                        // not through the steading
                        let paved = matches!(self.t[i], T_COBBLE | T_FLOOR | T_BRIDGE);
                        let hard = (paved && (steading || !self.road[i]))
                            || (steading
                                && (matches!(self.t[i], T_WATER | T_MOUNT) || self.road[i]))
                            || self.building_at(x, y).is_some()
                            || matches!(self.o[i], O_WALL | O_DOOR | O_ANKH)
                            || (self.o[i] == O_FENCE && self.style[i] == HEDGE)
                            || self.in_town(x, y)
                            || self.in_village(x, y)
                            || self.in_raj(x, y)
                            || self.in_elf(x, y)
                            || self.in_desert(x, y)
                            // all in one realm, clear of the seam between
                            || DIRS
                                .iter()
                                .chain([(0, 0)].iter())
                                .any(|&(dx, dy)| self.realm(x + dx, y + dy) != wr);
                        if hard {
                            cost += 1000;
                            break 'scan;
                        }
                        cost += match self.t[i] {
                            T_WATER => 30,
                            T_MOUNT => 40,
                            _ => 0,
                        };
                        if self.road[i] {
                            cost += 6;
                        }
                        // old rail fences across the ground are taken down
                        if self.o[i] == O_FENCE {
                            cost += 4;
                        }
                    }
                }
                if best.is_none_or(|b| cost < b.1) {
                    best = Some(((x0, y0), cost));
                }
            }
        }
        best.filter(|b| b.1 < 1000).map(|b| b.0)
    }

    /// A run of fence from a to b (inclusive), along x or y.
    fn fence_run(&mut self, a: (i32, i32), b: (i32, i32)) {
        for y in a.1.min(b.1)..=a.1.max(b.1) {
            for x in a.0.min(b.0)..=a.0.max(b.0) {
                if inb(x, y) {
                    let i = idx(x, y);
                    self.o[i] = O_FENCE;
                    self.style[i] = 0;
                }
            }
        }
    }

    /// A fenced pen, its gate on the south side at `gate`.
    fn pen(&mut self, x0: i32, y0: i32, w: i32, h: i32, gate: i32) {
        let (x1, y1) = (x0 + w - 1, y0 + h - 1);
        self.fence_run((x0, y0), (x1, y0));
        self.fence_run((x0, y0), (x0, y1));
        self.fence_run((x1, y0), (x1, y1));
        self.fence_run((x0, y1), (x1, y1));
        // the gate: a door that people open and beasts can't
        self.o[idx(x0 + gate, y1)] = O_NONE;
        self.set_door(x0 + gate, y1);
    }

    /// One farm, its corner at (x0, y0).
    fn farm(&mut self, elev: &mut [f32], rng: &mut Rng, plan: &FarmPlan, x0: i32, y0: i32) {
        // keep any stream or road that runs through the fields
        let keep: Vec<Option<(u8, bool)>> = (y0..y0 + FH)
            .flat_map(|y| (x0..x0 + FW).map(move |x| (x, y)))
            .map(|(x, y)| {
                let i = idx(x, y);
                (self.t[i] == T_WATER || self.road[i]).then_some((self.t[i], self.road[i]))
            })
            .collect();
        self.level_out(elev, x0, y0, FW, FH, 0);
        let tropic = self.tropic(x0, y0);
        let kept = |x: i32, y: i32| keep[((y - y0) * FW + (x - x0)) as usize];
        for y in y0..y0 + FH {
            for x in x0..x0 + FW {
                let i = idx(x, y);
                self.o[i] = O_NONE;
                match kept(x, y) {
                    Some((t, road)) => {
                        self.t[i] = t;
                        self.road[i] = road;
                        if t == T_WATER {
                            elev[i] = 0.3;
                        }
                    }
                    None => {
                        self.t[i] = T_GRASS;
                        self.road[i] = false;
                    }
                }
            }
        }
        // the fields: four plots in the west half, a track between them
        let plots = [
            (x0 + 1, y0 + 1, 7, 8),
            (x0 + 9, y0 + 1, 6, 8),
            (x0 + 1, y0 + 11, 7, 8),
            (x0 + 9, y0 + 11, 6, 8),
        ];
        for (k, &(px, py, pw, ph)) in plots.iter().enumerate() {
            for y in py..py + ph {
                for x in px..px + pw {
                    let i = idx(x, y);
                    if self.t[i] == T_WATER || self.road[i] {
                        continue;
                    }
                    self.t[i] = T_DIRT;
                    self.o[i] = O_CROP;
                    self.style[i] = plan.crops[k];
                }
            }
        }
        // the tracks between the plots, and out to the steading
        for y in y0..y0 + FH {
            if self.t[idx(x0 + 8, y)] == T_GRASS {
                self.t[idx(x0 + 8, y)] = T_DIRT;
            }
        }
        for x in x0..x0 + 16 {
            for y in [y0 + 9, y0 + 10] {
                if self.t[idx(x, y)] == T_GRASS {
                    self.t[idx(x, y)] = T_DIRT;
                }
            }
        }
        // the steading to the east: the farmhouse and the barn along the
        // north, the paddock and the sty below, the hens' yard by the house
        let sx = x0 + 16;
        self.building(sx, y0 + 1, if tropic { WALL_HAVELI } else { 3 }, V_FOLK);
        self.barn(sx + 9, y0 + 1, if tropic { WALL_HAVELI } else { 2 });
        // the yard in front of them, beaten earth
        for y in y0 + 7..y0 + 10 {
            for x in sx..x0 + FW {
                self.t[idx(x, y)] = T_DIRT;
            }
        }
        self.set_o(sx + 7, y0 + 8, O_WELL);
        self.place(sx + 12, y0 + 9, O_CART, true);
        self.set_o(sx + 13, y0 + 8, O_SACKS);
        // the paddock
        let (pw, ph) = (8, 8);
        self.pen(sx, y0 + 11, pw, ph, 3);
        // the sty, and the hens' yard with its coop
        self.pen(sx + 9, y0 + 11, 5, 4, 2);
        self.pen(sx + 9, y0 + 15, 5, 4, 2);
        self.set_o(sx + 12, y0 + 16, O_CRATE);
        // the beasts: at home in their pens, not to wander far
        let (pcx, pcy) = (sx + pw / 2, y0 + 11 + ph / 2);
        let herd = if plan.paddock == "sheep" { 5 } else { 3 };
        self.spawns.push((plan.paddock, pcx, pcy, 2, herd));
        self.spawns.push(("pig", sx + 11, y0 + 12, 1, 2));
        self.spawns.push(("hen", sx + 11, y0 + 16, 1, 4));
        // and a few let out to scratch about the yard
        self.spawns.push(("hen", sx + 3, y0 + 8, 2, 3));
        // the farmer's hands about the yard
        self.npcs.push((V_FOLK, sx + 5, y0 + 8));
        let _ = rng.f();
        self.farms.push((x0, y0, x0 + FW, y0 + FH));
        self.pois.push((plan.name, x0 + FW / 2, y0 + FH / 2));
    }

    /// A barn: a wooden shed of hay, feed and tools, its doors to the yard,
    /// no one at home.
    fn barn(&mut self, bx: i32, by: i32, style: u8) {
        for y in by..by + 6 {
            for x in bx..bx + 7 {
                let edge = x == bx || x == bx + 6 || y == by || y == by + 5;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = style;
            }
        }
        self.set_door(bx + 3, by + 5);
        for (x, y, o) in [
            (bx + 1, by + 1, O_SACKS),
            (bx + 2, by + 1, O_SACKS),
            (bx + 4, by + 1, O_SACKS),
            (bx + 5, by + 1, O_BARREL),
            (bx + 1, by + 3, O_SACKS),
            (bx + 5, by + 3, O_CRATE),
            (bx + 5, by + 4, O_RACK),
        ] {
            self.o[idx(x, y)] = o;
        }
        self.buildings.push(Building {
            x: bx,
            y: by,
            w: 7,
            h: 6,
            vendor: V_FOLK,
            style,
            floors: vec![],
            part_of: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn farms_have_fields_pens_and_beasts() {
        let m = generate(1997);
        assert!(m.farms.len() >= 3, "{}", m.farms.len());
        for &(x0, y0, x1, y1) in &m.farms {
            let crops = (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .filter(|&(x, y)| m.obj(x, y) == O_CROP)
                .count();
            assert!(crops > 150, "{crops}");
            assert!(m.homely(x0 + 3, y0 + 3) && !m.guarded(x0 + 3, y0 + 3));
            // the fields can be walked through, the pens can be got into
            assert!(m.passable(x0 + 3, y0 + 3));
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
            assert!(
                m.reach[idx(x0 + 3, y0 + 3)] || m.reach[idx(cx, cy)],
                "farm at {x0},{y0} cut off"
            );
        }
        for id in ["sheep", "hen", "pig", "cow"] {
            assert!(
                m.spawns.iter().any(|s| s.0 == id && m.in_farm(s.1, s.2)),
                "no {id} on a farm"
            );
        }
    }
}
