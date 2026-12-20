//! **The Powder Yard**: Velaquara's proving ground for black powder, on
//! the block between the Sunken Ward's canal and the avenue, where the
//! arsenal's powder-master tries his kegs and flasks against walls, bottles
//! and barrels (`game/blast.rs` makes them fly; `render/blast.rs` draws
//! them).
//!
//! A berm of sandbags rings the beaten earth, open to the avenue at a gate
//! between two red flags. Along its north side stand three test walls, one
//! of brick, one a palisade of logs and one of dressed stone, each with a
//! powder keg set before it; along the south, trestles and crates set out
//! with bottles, a ring of ale kegs about another powder keg, and a stack
//! of kegs lying on their sides. The powder-master keeps well back, behind
//! the berm by the gate.
//!
//! The kegs, bottles and the rubble are not part of the map: the map keeps
//! only where they are set out (`Map::yard`), and the yard is set out again
//! from that whenever the powder-master is asked, or the player has been
//! away a while.
use super::*;

/// the yard's block: x0, y0, x1, y1 (one past the last); its outer ring is
/// the city's walk
pub const YARD: (i32, i32, i32, i32) = (47, 863, 68, 875);

/// a test wall's material (the style of its tiles)
pub const MAT_BRICK: u8 = 0;
pub const MAT_TIMBER: u8 = 1;
pub const MAT_STONE: u8 = 2;

/// what is set out in the yard, by kind (`game/blast.rs` turns these into
/// bodies)
pub const P_BOTTLE: u8 = 0;
pub const P_KEG: u8 = 1;
pub const P_POWDER: u8 = 2;
/// a keg lying on its side, along y
pub const P_KEG_LYING: u8 = 3;

/// A test wall's hit points when whole, by material, and its height in
/// ground levels.
pub fn wall_hp(mat: u8) -> u8 {
    match mat {
        MAT_TIMBER => 80,
        MAT_STONE => 200,
        _ => 110,
    }
}
pub fn wall_height(mat: u8) -> f32 {
    match mat {
        MAT_TIMBER => 2.0,
        MAT_STONE => 1.4,
        _ => 1.6,
    }
}

/// How the yard is set out.
#[derive(Clone, Default, Debug)]
pub struct YardPlan {
    /// the yard's inside, within the berm: x0, y0, x1, y1 (exclusive); all
    /// zero when the world has no yard
    pub inner: (i32, i32, i32, i32),
    /// the test walls' tiles and material
    pub walls: Vec<(i32, i32, u8)>,
    /// what stands about: kind, x, y, and its height above the ground it
    /// stands on (a bottle on a trestle)
    pub props: Vec<(u8, f32, f32, f32)>,
    /// where the powder-master keeps
    pub master: (i32, i32),
}

impl Map {
    /// In the Powder Yard, within its berm.
    pub fn in_yard(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, y1) = self.yard.inner;
        x >= x0 && y >= y0 && x < x1 && y < y1
    }

    /// Put up a test wall's tile, whole (or again, after a blast).
    pub fn raise_test_wall(&mut self, x: i32, y: i32, mat: u8) {
        let i = idx(x, y);
        self.o[i] = O_TESTWALL;
        self.style[i] = mat;
        self.res[i] = wall_hp(mat);
    }

    /// Make the Powder Yard.
    pub(super) fn powder_yard(&mut self) {
        let (x0, y0, x1, y1) = YARD;
        // the earth inside the walk, beaten flat and scorched
        for y in y0 + 1..y1 - 1 {
            for x in x0 + 1..x1 - 1 {
                let i = idx(x, y);
                self.t[i] = T_DIRT;
                self.o[i] = O_NONE;
                self.road[i] = false;
                self.style[i] = 0;
            }
        }
        // the berm of sandbags round it, open to the avenue at the gate
        let (bx0, by0, bx1, by1) = (x0 + 1, y0 + 1, x1 - 2, y1 - 2);
        let gate = [(bx1, y0 + 5), (bx1, y0 + 6)];
        for x in bx0..=bx1 {
            for y in [by0, by1] {
                self.set_o(x, y, O_SANDBAG);
            }
        }
        for y in by0..=by1 {
            for x in [bx0, bx1] {
                if !gate.contains(&(x, y)) {
                    self.set_o(x, y, O_SANDBAG);
                }
            }
        }
        // the red flags either side of the gate, and at the far corner
        self.set_o(bx1, y0 + 4, O_FLAGPOLE);
        self.set_o(bx1, y0 + 7, O_FLAGPOLE);
        self.set_o(bx0, by0, O_FLAGPOLE);
        self.yard.inner = (bx0 + 1, by0 + 1, bx1, by1);
        // the three test walls along the north side, a powder keg before
        // each; a row of bottles along the top of the stone one
        let mut walls = vec![];
        for x in 50..55 {
            walls.push((x, y0 + 3, MAT_BRICK));
        }
        for x in 57..62 {
            walls.push((x, y0 + 3, MAT_TIMBER));
        }
        for x in 63..66 {
            walls.push((x, y0 + 3, MAT_STONE));
        }
        for &(x, y, m) in &walls {
            self.raise_test_wall(x, y, m);
        }
        let fy = (y0 + 5) as f32 + 0.3;
        let mut props = vec![
            (P_POWDER, 52.0, fy, 0.0),
            (P_POWDER, 59.0, fy, 0.0),
            (P_POWDER, 64.0, fy, 0.0),
        ];
        let top = wall_height(MAT_STONE);
        for k in 0..4 {
            props.push((P_BOTTLE, 63.0 + k as f32 * 0.66, (y0 + 3) as f32, top));
        }
        // the bottle range along the south: two trestles and two crates
        // set out with bottles, bottles stood on the ground between
        let ty = (y0 + 8) as f32;
        for x in [50, 51] {
            self.set_o(x, ty as i32, O_TABLE);
            for k in 0..3 {
                props.push((P_BOTTLE, x as f32 - 0.3 + k as f32 * 0.3, ty, TRESTLE));
            }
        }
        for x in [57, 58] {
            self.set_o(x, ty as i32, O_CRATE);
            for k in 0..2 {
                props.push((P_BOTTLE, x as f32 - 0.18 + k as f32 * 0.36, ty, CRATE_TOP));
            }
        }
        for (dx, dy) in [(0.0, 0.0), (0.4, 0.3), (-0.2, 0.5)] {
            props.push((P_BOTTLE, 52.6 + dx, ty + 0.9 + dy, 0.0));
        }
        // a powder keg in a ring of ale kegs
        let (cx, cy) = (54.6, ty + 0.1);
        props.push((P_POWDER, cx, cy, 0.0));
        for k in 0..6 {
            let a = k as f32 / 6.0 * std::f32::consts::TAU + 0.3;
            props.push((P_KEG, cx + a.cos() * 0.95, cy + a.sin() * 0.95, 0.0));
        }
        // kegs stacked on their sides by the timber wall's keg-run, three
        // below and two above
        for k in 0..3 {
            props.push((P_KEG_LYING, 60.0 + k as f32 * 0.6, ty + 0.4, 0.0));
        }
        for k in 0..2 {
            props.push((P_KEG_LYING, 60.3 + k as f32 * 0.6, ty + 0.4, 0.52));
        }
        // the powder-master's post, behind the berm by the gate, his bench
        // of fuses and flasks beside him
        let (mx, my) = (x1 - 1, y0 + 8);
        self.set_o(mx, my + 1, O_WORKTABLE);
        self.set_o(mx, y0 + 3, O_BARREL);
        self.set_o(mx, y0 + 2, O_CRATE);
        self.yard.walls = walls;
        self.yard.props = props;
        self.yard.master = (mx, my);
        self.npcs.push((V_POWDER, mx, my));
        self.pois.push(("The Powder Yard", 57, y0 + 6));
    }
}

/// how high a trestle's top and a crate's lid stand above the ground
pub const TRESTLE: f32 = 0.78;
pub const CRATE_TOP: f32 = 0.7;
