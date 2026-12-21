//! **Velaquara**, the city of a thousand canals: a realm of its own over
//! the southern sea, one great city and nothing else, standing in the
//! tropic sun from shore to shore. Nothing joins it to the rest but the
//! moongates: one from the North, and one from the crossroads in the Void
//! (which opens, on the city's side, only at night, in the drowned streets
//! of the Sunken Ward).
//!
//! The city is laid out on a grid of **canals** and **avenues**. The canals
//! run between stone quays, the avenues cross them on stone bridges, and
//! footbridges cross them between the avenues. The **Grand Canal** runs
//! east and west through the middle of it, from sea to sea.
//!
//! - **Orchid Hill**, in the north-west: villas of pastel stucco under red
//!   tiles, two storeys, shuttered and balconied, each in a garden of palms
//!   and bougainvillea with a pool of its own.
//! - **The Governor's Palace**, at the head of the city: white and gold
//!   under a great dome, in formal gardens of royal palms and fountains.
//! - **Moonrise Square**, where the gate from the North comes down, and the
//!   **Temple of the Tides** beside it.
//! - **Spice Row** and **Lantern Quay**: shophouses painted every colour,
//!   striped awnings over their doors, the trades of the city, taverns and
//!   cafés along the Grand Canal.
//! - **The Saltmarket**, stalls round a fountain.
//! - **The Garden of a Thousand Birds**, the great park in the middle of
//!   the city: lawns and palm groves, flame trees, ponds, a canal through it;
//!   parrots, monkeys and capybaras.
//! - **The Hives**: tower on tower of tenements, five and six storeys, where
//!   most of the city's people live, their roofs green with gardens.
//! - **Palm Strand**: the seafront promenade and the beach below it.
//! - **The Harbour**, on the east shore: piers, warehouses and ships.
//! - **The Sunken Ward**, in the south-west: an old quarter the sea took
//!   back. Its houses stand roofless in the water; nobody keeps the peace
//!   there, and what lives in it comes out at night.
//!
//! All of it is made after the rest of the world from its own stream of
//! chance, in rows nothing else used, so a seed's world is otherwise
//! unchanged.
use super::*;

/// the band of rows the city's realm lies in, first and one past the last
/// (the two rows above the first are the gulf between it and the empires)
pub const VELA_Y0: i32 = 764;
pub const VELA_Y1: i32 = 904;
/// the Sunken Ward: x0, y0, x1, y1 (one past the last)
pub const SUNKEN: (i32, i32, i32, i32) = (6, 848, 47, 890);
/// the drowned sea-chapel in the Ward, where its bell was rung
/// (`game/quests.rs`)
pub const BELFRY: (i32, i32) = (29, 853);
/// the Temple of the Tides' block: x0, y0, x1, y1
pub const TIDE_TEMPLE: (i32, i32, i32, i32) = (143, 789, 164, 800);
/// a tree's style in Velaquara: 0 a coconut palm; these are planted: a
/// royal palm along an avenue or in the palace gardens, a traveller's palm,
/// a flame tree
pub const ROYAL: u8 = 6;
pub const FAN: u8 = 7;
pub const FLAME: u8 = 8;
/// the style a stretch of paving bears where it is a bridge over the water,
/// so its arches are drawn under it
pub const VBRIDGE: u8 = 0x40;

/// the avenues running north and south (each 3 tiles wide from here)
const VAV: [i32; 5] = [20, 68, 116, 164, 212];
/// the canals running north and south (3 wide)
const VCN: [i32; 4] = [44, 92, 140, 188];
/// the avenues running east and west
const HAV: [i32; 4] = [786, 813, 845, 875];
/// the canals running east and west
const HCN: [i32; 2] = [800, 860];
/// the Grand Canal's first row, and its width
const GRAND: (i32, i32) = (826, 5);
/// the blocks between them: columns and rows, first and one past the last
const COLS: [(i32, i32); 10] = [
    (9, 20),
    (23, 44),
    (47, 68),
    (71, 92),
    (95, 116),
    (119, 140),
    (143, 164),
    (167, 188),
    (191, 212),
    (215, 226),
];
const ROWS: [(i32, i32); 8] = [
    (773, 786),
    (789, 800),
    (803, 813),
    (816, 826),
    (831, 845),
    (848, 860),
    (863, 875),
    (878, 886),
];
/// the land: x0, y0, x1, y1 (the city's quays round its edge)
const LAND: (i32, i32, i32, i32) = (6, 770, 230, 890);
/// the beach below the seafront: its first row, and one past its last
pub const BEACH_Y0: i32 = 890;
const BEACH_Y1: i32 = 897;
/// the palace grounds and the great park: blocks run together, no avenue
/// through them
const PALACE: (i32, i32, i32, i32) = (95, 773, 140, 800);
const PARK: (i32, i32, i32, i32) = (95, 831, 140, 875);

/// A district: what a block of the city is given to.
#[derive(Clone, Copy, PartialEq, Debug)]
enum D {
    Villas,
    Shops,
    Quay,
    Hives,
    Garden,
    Square,
    Market,
    Temple,
    Strand,
    Docks,
    Sunken,
    /// part of a larger place built whole (the palace, the park)
    Taken,
    /// the Powder Yard, built after the rest (`world/yard.rs`)
    Yard,
}

/// The district of block (column, row).
fn district(c: usize, r: usize) -> D {
    use D::*;
    // the palace and the park take whole blocks together
    if (4..=5).contains(&c) && r <= 1 {
        return Taken;
    }
    if (4..=5).contains(&c) && (4..=6).contains(&r) {
        return Taken;
    }
    if c <= 1 && r >= 5 {
        return Sunken;
    }
    // the block by the Sunken Ward's canal is the Powder Yard; the two east
    // of it, either side of the canal, are the Proving Ground (built after
    // the rest, as the yard is: `world/course.rs`)
    if matches!((c, r), (2, 6) | (3, 5) | (3, 6)) {
        return Yard;
    }
    if c == 9 {
        return Docks;
    }
    match (c, r) {
        (6, 0) => Square,
        (6, 1) => Temple,
        (6, 2) => Market,
        (2, 5) | (7, 5) => Garden,
        (3, 2) => Garden,
        (_, 7) => Strand,
        (0..=3, 0..=2) => Villas,
        (7..=8, 0..=1) => Shops,
        (_, 3) => Quay,
        (_, 4) => Quay,
        (8, 2) | (4..=5, 2) => Shops,
        (7, 2) => Villas,
        _ => Hives,
    }
}

/// a home's ground floor (8×6): a stove, a cupboard, the table
const HOME8: &[(i32, i32, bool, u8)] = &[
    (2, 1, true, O_CUPBOARD),
    (4, 1, true, O_CHEST),
    (5, 1, true, O_JARS),
    (1, 3, false, O_STOVE),
    (5, 3, false, O_TABLE),
    (5, 4, true, O_CHAIR),
    (1, 4, false, O_PLANT),
];
/// a flat upstairs (8×6)
const FLAT8: &[(i32, i32, bool, u8)] = &[
    (2, 1, true, O_WARDROBE),
    (3, 1, true, O_DRESSER),
    (4, 1, true, O_WASHSTAND),
    (1, 3, false, O_BED),
    (1, 4, false, O_BED),
    (5, 3, false, O_TABLE),
    (5, 4, true, O_CHAIR),
    (6, 4, false, O_PLANT),
];
/// a villa's ground floor (10×7): the salon
const VILLA_DOWN: &[(i32, i32, bool, u8)] = &[
    (2, 1, true, O_SHELF),
    (3, 1, true, O_DRESSER),
    (5, 1, true, O_CUPBOARD),
    (6, 1, true, O_JARS),
    (1, 3, false, O_ARMCHAIR),
    (1, 5, false, O_PLANT),
    (4, 3, false, O_TABLE),
    (4, 4, true, O_CHAIR),
    (5, 3, true, O_CHAIR),
    (8, 4, false, O_ARMCHAIR),
    (8, 5, false, O_PLANT),
];
/// and upstairs, the bedrooms
const VILLA_UP: &[(i32, i32, bool, u8)] = &[
    (2, 1, true, O_WARDROBE),
    (4, 1, true, O_BIGBED),
    (6, 1, true, O_WASHSTAND),
    (7, 1, true, O_DRESSER),
    (1, 4, false, O_PLANT),
    (8, 4, false, O_ARMCHAIR),
    (4, 4, false, O_TABLE),
    (6, 4, false, O_BED),
];

impl Map {
    /// In Velaquara's realm (sea and all).
    pub fn in_vela(&self, x: i32, y: i32) -> bool {
        inb(x, y) && y >= VELA_Y0 - 2
    }

    /// In the Temple of the Tides' court.
    pub fn in_tide_temple(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, y1) = TIDE_TEMPLE;
        x >= x0 && y >= y0 && x < x1 && y < y1
    }

    /// In the Sunken Ward.
    pub fn in_sunken(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, y1) = SUNKEN;
        x >= x0 && y >= y0 && x < x1 && y < y1
    }

    /// Ground Velaquara's watch keeps: the whole city on its land, but the
    /// Sunken Ward.
    pub fn in_vela_town(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, _) = LAND;
        y >= y0 - 1 && y < BEACH_Y1 && x >= x0 - 1 && x < x1 + 8 && !self.in_sunken(x, y)
    }

    /// Velaquara's paving: a quay beside the water, the setts of an avenue,
    /// or the wave-patterned mosaic of the walks and squares.
    pub fn vela_pave(&self, x: i32, y: i32) -> u8 {
        if (-1..=1).any(|dy| {
            (-1..=1).any(|dx| inb(x + dx, y + dy) && self.t[idx(x + dx, y + dy)] == T_WATER)
        }) {
            1
        } else if self.road[idx(x, y)] {
            2
        } else {
            0
        }
    }

    /// Make Velaquara.
    pub(super) fn velaquara(&mut self, seed: u32) {
        let mut rng = Rng::new(seed as u64 ^ 0x5e1a_c0a7);
        let first = self.buildings.len();
        let doors0 = self.doors.len();
        self.vela_ground(seed);
        self.vela_lines();
        for (c, &(x0, x1)) in COLS.iter().enumerate() {
            for (r, &(y0, y1)) in ROWS.iter().enumerate() {
                let d = district(c, r);
                self.vela_block(d, (x0, y0, x1, y1), c, r, &mut rng);
            }
        }
        self.vela_palace(&mut rng);
        self.vela_park(&mut rng);
        self.mirror_basin();
        self.vela_strand(&mut rng);
        self.vela_harbour(&mut rng);
        self.sunken_ward(&mut rng);
        self.powder_yard();
        self.vela_avenue_life(&mut rng);
        self.proving_ground();
        self.vela_levels();
        self.thin_walls_from(first);
        // what can be walked to: from the square the gate comes down in
        let seeds = self.vela_seeds();
        let shut: Vec<usize> = self.doors[doors0..].to_vec();
        for &i in &shut {
            self.door[i] = 1.0;
        }
        self.join_reach_rows(&seeds, VELA_Y0 - 2, H);
        self.vela_gates();
        let mut seeds = self.vela_seeds();
        let n = self.gates.len();
        seeds.extend(self.gates[n - 4..].iter().copied());
        self.join_reach_rows(&seeds, VELA_Y0 - 2, H);
        for &i in &shut {
            self.door[i] = 0.0;
        }
        self.pois.push(("Velaquara", 120, 790));
        self.pois.push(("Grand Canal", 60, GRAND.0 + 2));
        self.pois.push(("Orchid Hill", 50, 792));
        self.pois.push(("Spice Row", 190, 792));
        self.pois.push(("Lantern Quay", 170, 822));
        self.pois.push(("The Hives", 180, 860));
        self.pois.push(("Palm Strand", 150, 892));
        self.pois.push(("The Sunken Ward", 24, 866));
        self.pois.push(("Harbour", 228, 840));
    }

    /// Where the city is walked from: Moonrise Square's middle, and the
    /// park's.
    fn vela_seeds(&self) -> Vec<(i32, i32)> {
        let (x0, x1) = COLS[6];
        let (_, y1) = ROWS[0];
        vec![((x0 + x1) / 2, y1 - 2), (PARK.0 + 3, PARK.1 + 2)]
    }

    /// The sea, and the city's land standing out of it: everything paved
    /// to begin with, at the quays' height, a beach below the seafront.
    fn vela_ground(&mut self, seed: u32) {
        for y in VELA_Y0 - 2..H {
            for x in 0..W {
                let i = idx(x, y);
                self.shade[i] = (hash(x, y, seed ^ 0x55) * 255.0) as u8;
                self.o[i] = O_NONE;
                self.style[i] = 0;
                self.road[i] = false;
                self.ramp[i] = false;
                self.res[i] = 12;
                self.lv[i] = 0;
                self.t[i] = if y < VELA_Y0 { T_VOID } else { T_WATER };
            }
        }
        let (x0, y0, x1, y1) = LAND;
        for y in y0..y1 {
            for x in x0..x1 {
                self.t[idx(x, y)] = T_COBBLE;
            }
        }
        // the beach, a little ragged at the waterline
        for y in y1..BEACH_Y1 {
            for x in x0 + 2..x1 - 2 {
                if y < BEACH_Y1 - 2 || hash(x, y, seed ^ 0xbeac) < 0.6 {
                    self.t[idx(x, y)] = T_SAND;
                }
            }
        }
    }

    /// The canals and the avenues, and the bridges where they cross.
    fn vela_lines(&mut self) {
        let (lx0, ly0, lx1, ly1) = LAND;
        let water = |m: &mut Map, x0: i32, y0: i32, x1: i32, y1: i32| {
            for y in y0..y1 {
                for x in x0..x1 {
                    if inb(x, y) {
                        let i = idx(x, y);
                        m.t[i] = T_WATER;
                        m.o[i] = O_NONE;
                        m.road[i] = false;
                    }
                }
            }
        };
        // the canals run out to the sea at both ends
        for &x in &VCN {
            water(self, x, ly0 - 1, x + 3, ly1);
        }
        for &y in &HCN {
            water(self, lx0 - 1, y, lx1 + 1, y + 3);
        }
        water(self, lx0 - 1, GRAND.0, lx1 + 1, GRAND.0 + GRAND.1);
        // the avenues (not through the palace grounds, nor the park): their
        // setts carried over the canals on bridges
        let road = |m: &mut Map, x0: i32, y0: i32, x1: i32, y1: i32| {
            for y in y0..y1 {
                for x in x0..x1 {
                    if !inb(x, y) {
                        continue;
                    }
                    let inside =
                        |r: (i32, i32, i32, i32)| x >= r.0 && y >= r.1 && x < r.2 && y < r.3;
                    if inside(PALACE) || inside(PARK) {
                        continue;
                    }
                    let i = idx(x, y);
                    if m.t[i] == T_WATER {
                        m.style[i] = VBRIDGE;
                    }
                    m.t[i] = T_COBBLE;
                    m.road[i] = true;
                }
            }
        };
        for &x in &VAV {
            road(self, x, ly0, x + 3, ly1);
        }
        for &y in &HAV {
            road(self, lx0, y, lx1, y + 3);
        }
        // footbridges, two wide, over the canals halfway between the
        // avenues (the Grand Canal is crossed only by the avenues' bridges
        // and the park's)
        for &x in &VCN {
            for &(y0, y1) in &ROWS {
                let y = (y0 + y1) / 2 - 1;
                for yy in y..y + 2 {
                    for xx in x..x + 3 {
                        self.t[idx(xx, yy)] = T_COBBLE;
                        self.style[idx(xx, yy)] = VBRIDGE;
                    }
                }
            }
        }
        for &y in &HCN {
            for &(x0, x1) in &COLS {
                let x = (x0 + x1) / 2 - 1;
                for yy in y..y + 3 {
                    for xx in x..x + 2 {
                        self.t[idx(xx, yy)] = T_COBBLE;
                        self.style[idx(xx, yy)] = VBRIDGE;
                    }
                }
            }
        }
    }

    /// Everything in the city at the quays' height, the water and the
    /// beach below; steps down to the beach.
    fn vela_levels(&mut self) {
        for y in VELA_Y0..H {
            for x in 0..W {
                let i = idx(x, y);
                // (the garden paths of shell sand are up with the rest:
                // only the beach lies down by the sea)
                self.lv[i] = match self.t[i] {
                    T_WATER | T_VOID => 0,
                    T_SAND if y >= LAND.3 => 0,
                    // the Sunken Ward lies down at the water, awash
                    _ if self.in_sunken(x, y) => 0,
                    _ => 1,
                };
                self.ramp[i] = false;
            }
        }
        // its edges slope up into the city
        let (x0, y0, x1, y1) = SUNKEN;
        for x in x0..x1 {
            let i = idx(x, y0);
            if self.t[i] != T_WATER {
                self.ramp[i] = true;
            }
        }
        for y in y0..y1 {
            let i = idx(x1 - 1, y);
            if self.t[i] != T_WATER {
                self.ramp[i] = true;
            }
        }
        // steps down from the promenade to the sand, every so often
        let (x0, _, x1, y1) = LAND;
        let mut x = x0 + 6;
        while x < x1 - 4 {
            for xx in x..x + 3 {
                if self.t[idx(xx, y1)] == T_SAND {
                    self.ramp[idx(xx, y1)] = true;
                }
            }
            x += 14;
        }
    }

    /// Fill block (x0, y0, x1, y1) with its district.
    fn vela_block(
        &mut self,
        d: D,
        (x0, y0, x1, y1): (i32, i32, i32, i32),
        c: usize,
        r: usize,
        rng: &mut Rng,
    ) {
        match d {
            D::Villas => self.villa_block(x0, y0, x1, y1, rng),
            D::Shops => self.shop_block(x0, y0, x1, y1, c, r, rng),
            D::Quay => self.quay_block(x0, y0, x1, y1, c, r, rng),
            D::Hives => self.hive_block(x0, y0, x1, y1, c, r, rng),
            D::Garden => self.garden(x0 + 1, y0 + 1, x1 - 1, y1 - 1, rng, true),
            D::Square => self.moonrise_square(x0, y0, x1, y1),
            D::Temple => self.tide_temple(x0, y0, x1, y1, rng),
            D::Market => self.saltmarket(x0, y0, x1, y1),
            D::Strand => self.strand_block(x0, y0, x1, y1, c, rng),
            D::Docks => self.dock_block(x0, y0, x1, y1, r, rng),
            // (the towers that stood here drew from the stream of chance:
            // it is drawn from just the same, so the rest of the city comes
            // out as it was)
            D::Yard => {
                let mut x = x0 + 1;
                while x + 8 <= x1 - 1 {
                    rng.range(3, 5);
                    x += 9;
                }
                let _ = (y0, y1);
            }
            D::Sunken | D::Taken => {}
        }
    }

    // ------------------------------------------------------------ builders

    /// Put `o` on bare ground at (x, y) (with `style`), if nothing is there.
    fn v_put(&mut self, x: i32, y: i32, o: u8, style: u8) {
        if !inb(x, y) {
            return;
        }
        let i = idx(x, y);
        if self.o[i] == O_NONE
            && !self.road[i]
            && !matches!(self.t[i], T_WATER | T_MOUNT | T_VOID | T_FLOOR)
            && self.bld[i] == 0
        {
            self.o[i] = o;
            self.style[i] = style;
            self.res[i] = 12;
        }
    }

    /// Lay `t` over a rectangle, clearing what stood there.
    fn v_fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: u8) {
        for y in y0..y1 {
            for x in x0..x1 {
                if inb(x, y) {
                    let i = idx(x, y);
                    self.t[i] = t;
                    self.o[i] = O_NONE;
                    self.road[i] = false;
                }
            }
        }
    }

    /// A house of w×h in `style`: walls round it, a double door in the
    /// middle of its south side, `down` set on its ground floor and `ups`
    /// on the storeys above; one of the household at home.
    #[allow(clippy::too_many_arguments)]
    fn v_house(
        &mut self,
        bx: i32,
        by: i32,
        w: i32,
        h: i32,
        style: u8,
        down: &[(i32, i32, bool, u8)],
        ups: &[&[(i32, i32, bool, u8)]],
        folk: bool,
    ) {
        for y in by..by + h {
            for x in bx..bx + w {
                let edge = x == bx || x == bx + w - 1 || y == by || y == by + h - 1;
                let i = idx(x, y);
                self.t[i] = T_FLOOR;
                self.o[i] = if edge { O_WALL } else { O_NONE };
                self.style[i] = style;
                self.road[i] = false;
            }
        }
        let dx = w / 2 - 1;
        self.set_door(bx + dx, by + h - 1);
        self.set_door(bx + dx + 1, by + h - 1);
        for &(x, y, south, o) in down {
            let i = idx(bx + x, by + y);
            self.o[i] = o;
            if south {
                self.style[i] |= FACE_S;
            }
        }
        self.buildings.push(Building {
            x: bx,
            y: by,
            w,
            h,
            vendor: V_FOLK,
            style,
            floors: vec![],
            part_of: None,
        });
        if folk {
            self.npcs.push((V_FOLK, bx + dx, by + h - 2));
        }
        if !ups.is_empty() {
            self.add_floors(bx, by, ups);
        }
    }

    /// A shop of the trade `vendor` in `style`, with `up` storeys of
    /// lodgings above: only its sign before the door, the walk being
    /// narrow.
    fn v_shop(&mut self, bx: i32, by: i32, style: u8, vendor: usize, up: usize) {
        self.building(bx, by, style, vendor);
        for dx in [1, 2, 6] {
            let i = idx(bx + dx, by + 6);
            if matches!(self.o[i], O_BARREL | O_CRATE | O_SACKS) {
                self.o[i] = O_NONE;
            }
        }
        if up > 0 {
            let rooms = vec![FLAT8; up];
            self.add_floors(bx, by, &rooms);
        }
    }

    /// A tree of `style` (or a palm, 0) on bare ground.
    fn v_tree(&mut self, x: i32, y: i32, style: u8) {
        self.v_put(x, y, O_TREE, style);
    }

    /// A pool in a garden: water within a rim of stone, an urn at each
    /// corner.
    fn v_pool(&mut self, x0: i32, y0: i32, w: i32, h: i32) {
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let edge = x == x0 || y == y0 || x == x0 + w - 1 || y == y0 + h - 1;
                let i = idx(x, y);
                self.t[i] = if edge { T_COBBLE } else { T_WATER };
                self.o[i] = O_NONE;
                self.road[i] = false;
            }
        }
        for (x, y) in [
            (x0, y0),
            (x0 + w - 1, y0),
            (x0, y0 + h - 1),
            (x0 + w - 1, y0 + h - 1),
        ] {
            self.set_o(x, y, O_URN);
        }
    }

    // ------------------------------------------------------------ districts

    /// Orchid Hill: a villa in its garden, or two.
    fn villa_block(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rng: &mut Rng) {
        // the garden first: grass inside the walk round the block
        self.v_fill(x0 + 1, y0 + 1, x1 - 1, y1 - 1, T_GRASS);
        let (w, h) = if x1 - x0 >= 18 { (10, 7) } else { (8, 6) };
        let bx = x0 + 2;
        let by = y1 - 2 - h;
        let styles = [WALL_VILLA, WALL_VILLA];
        let style = styles[rng.range(0, 1) as usize];
        if w == 10 {
            self.v_house(bx, by, w, h, style, VILLA_DOWN, &[VILLA_UP], true);
        } else {
            self.v_house(bx, by, w, h, style, HOME8, &[FLAT8], true);
        }
        // a path of mosaic from the door down to the walk
        let door = bx + w / 2 - 1;
        for y in by + h..y1 - 1 {
            for x in door..door + 2 {
                self.t[idx(x, y)] = T_COBBLE;
            }
        }
        // the rest of the plot: a pool, palms and flowering shrubs, a bench
        let gx = bx + w + 1;
        if x1 - 2 - gx >= 5 {
            let pw = (x1 - 2 - gx).min(6);
            self.v_pool(gx, by + 1, pw, 4);
            self.v_put(gx + 1, by + 6, O_BENCH, FACE_S);
            self.v_tree(x1 - 2, y0 + 2, if rng.chance(0.5) { FAN } else { 0 });
        }
        for _ in 0..10 {
            let (x, y) = (rng.range(x0 + 1, x1 - 2), rng.range(y0 + 1, y1 - 2));
            let near_door = (y - (by + h)).abs() <= 1 && (x - door).abs() <= 2;
            if near_door || self.t[idx(x, y)] != T_GRASS {
                continue;
            }
            let o = match rng.range(0, 9) {
                0..=3 => O_BUSH,
                4..=5 => O_FLOWERS,
                _ => O_TREE,
            };
            let s = match rng.range(0, 5) {
                0 => FLAME,
                1 => FAN,
                _ => 0,
            };
            self.v_put(x, y, o, if o == O_TREE { s } else { 0 });
        }
        // a hedge of bougainvillea along the walk, the gate left open
        for x in x0 + 1..x1 - 1 {
            if (x - door).abs() > 1 && x % 3 != 0 {
                self.v_put(x, y1 - 2, O_BUSH, 1);
            }
        }
        self.npcs.push((V_FOLK, gx.min(x1 - 3), by + 5));
    }

    /// A block of shophouses: the trades along the walk, homes behind.
    #[allow(clippy::too_many_arguments)]
    fn shop_block(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        c: usize,
        r: usize,
        rng: &mut Rng,
    ) {
        let trades: &[usize] = match (c, r) {
            (7, 0) => &[V_SMITH, V_PROV],
            (8, 0) => &[V_BANKER, V_FOLK],
            (7, 1) => &[V_MAGE, V_BARKEEP],
            (8, 1) => &[V_HEALER, V_FOLK],
            (4, 2) => &[V_FOLK, V_PROV],
            (5, 2) => &[V_BARKEEP, V_FOLK],
            _ => &[V_FOLK, V_FOLK],
        };
        self.shophouse_row(x0, y0, x1, y1, trades, rng);
    }

    /// Two shophouses along the south walk of a block (8×6 each), two or
    /// three storeys; a back yard behind them with a tree and the washing.
    fn shophouse_row(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        trades: &[usize],
        rng: &mut Rng,
    ) {
        let by = y1 - 7;
        let mut x = x0 + 1;
        for &v in trades {
            if x + 8 > x1 - 1 {
                break;
            }
            let up = rng.range(1, 2) as usize;
            if v == V_FOLK {
                let ups = vec![FLAT8; up];
                self.v_house(x, by, 8, 6, WALL_SHOP, HOME8, &ups, true);
                // a home's front: flowers in pots, a chair out by the door
                self.v_put(x + 1, by + 6, O_URN, 0);
            } else {
                self.v_shop(x, by, WALL_SHOP, v, up);
                if v == V_LIBRARIAN {
                    // its pictures: one on an easel before the librarian
                    self.set_o(x + 3, by + 3, O_EASEL);
                    self.pois.push(("Library of Velaquara", x + 4, by + 3));
                }
            }
            x += 9;
        }
        // the yards behind
        if by - y0 >= 3 {
            for yy in y0 + 1..by {
                for xx in x0 + 1..x1 - 1 {
                    let i = idx(xx, yy);
                    if self.o[i] == O_NONE {
                        self.t[i] = if hash(xx, yy, 0xa7d) < 0.7 {
                            T_GRASS
                        } else {
                            T_DIRT
                        };
                    }
                }
            }
            self.v_tree(x0 + 2, y0 + 1, if rng.chance(0.5) { 0 } else { FLAME });
            self.v_tree(x1 - 3, y0 + 1, 0);
            self.v_put((x0 + x1) / 2, y0 + 1, O_BARREL, 0);
        }
    }

    /// A block on the Grand Canal (or the row beside it): a quay with
    /// cafés and lamps on the canal side, shophouses and taverns.
    #[allow(clippy::too_many_arguments)]
    fn quay_block(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        c: usize,
        r: usize,
        rng: &mut Rng,
    ) {
        if r == 3 {
            // north of the canal: the shophouses face it across the quay
            let trades: &[usize] = match c {
                2 => &[V_PROV, V_FOLK],
                3 => &[V_BARKEEP, V_FOLK],
                // the mage's, and the Library of Velaquara (`game/library.rs`)
                6 => &[V_MAGE, V_LIBRARIAN],
                7 => &[V_FOLK, V_BARKEEP],
                8 => &[V_SMITH, V_FOLK],
                _ => &[V_FOLK, V_FOLK],
            };
            self.shophouse_row(x0, y0, x1, y1, trades, rng);
            // the quay along the canal: lamps, a bench
            for x in (x0 + 2..x1 - 1).step_by(6) {
                self.v_put(x, y1 - 1, O_LAMP, 0);
            }
        } else {
            // south of the canal: the cafés on the quay, a row of homes
            // behind them facing the avenue
            for x in (x0 + 2..x1 - 2).step_by(4) {
                self.v_put(x, y0 + 1, O_CAFE, rng.range(0, 3) as u8);
            }
            for x in (x0 + 4..x1 - 1).step_by(8) {
                self.v_put(x, y0, O_LAMP, 0);
            }
            let trades: &[usize] = &[V_FOLK, V_FOLK];
            self.shophouse_row(x0, y0 + 3, x1, y1, trades, rng);
            for k in 0..3 {
                self.npcs.push((V_FOLK, x0 + 3 + k * 6, y0 + 2));
            }
            // and boats tied up along it
            for x in (x0 + 3..x1 - 3).step_by(7) {
                if rng.chance(0.7) {
                    let y = GRAND.0 + GRAND.1 - 1;
                    self.o[idx(x, y)] = O_BOAT;
                    self.style[idx(x, y)] = rng.range(0, 3) as u8;
                }
            }
        }
    }

    /// The Hives: tower on tower of tenements, five and six storeys, a
    /// shop or a lobby on the ground floor; washing lines and gardens in
    /// the gaps.
    #[allow(clippy::too_many_arguments)]
    fn hive_block(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        c: usize,
        r: usize,
        rng: &mut Rng,
    ) {
        let by = y1 - 7;
        let mut x = x0 + 1;
        let mut k = 0;
        while x + 8 <= x1 - 1 {
            let up = rng.range(3, 5) as usize;
            let ups = vec![FLAT8; up];
            // a hotel in the middle of the Hives lets rooms
            if c == 6 && r == 5 && k == 0 {
                self.v_shop(x, by, WALL_VTOWER, V_BARKEEP, up);
            } else {
                self.v_house(x, by, 8, 6, WALL_VTOWER, HOME8, &ups, true);
            }
            x += 9;
            k += 1;
        }
        // the gap behind, a court with a tree and a well
        if by - y0 >= 3 {
            for yy in y0 + 1..by {
                for xx in x0 + 1..x1 - 1 {
                    let i = idx(xx, yy);
                    if self.o[i] == O_NONE && hash(xx, yy, 0x41e) < 0.5 {
                        self.t[i] = T_GRASS;
                    }
                }
            }
            self.v_put((x0 + x1) / 2, y0 + 2, O_WELL, 0);
            self.v_tree(x0 + 2, y0 + 2, 0);
            self.v_tree(x1 - 3, y0 + 2, FLAME);
        }
        for k in 0..2 {
            self.npcs.push((V_FOLK, x0 + 4 + k * 9, y1 - 1));
        }
    }

    /// A garden: lawns crossed by paths of crushed shell, palms and flame
    /// trees, flowering shrubs, a fountain in the middle and benches.
    fn garden(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rng: &mut Rng, folk: bool) {
        self.v_fill(x0, y0, x1, y1, T_GRASS);
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        for x in x0..x1 {
            self.t[idx(x, cy)] = T_SAND;
        }
        for y in y0..y1 {
            self.t[idx(cx, y)] = T_SAND;
        }
        for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            self.set(cx + dx, cy + dy, T_COBBLE, O_NONE);
        }
        for (dx, dy) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            self.set_o(cx + dx, cy + dy, O_FOUNTAIN);
        }
        for (dx, dy) in [(-3, -2), (2, -2), (-3, 1), (2, 1)] {
            self.v_put(cx + dx, cy + dy, O_BENCH, if dx < 0 { FACE_S } else { 0 });
        }
        let n = ((x1 - x0) * (y1 - y0)) / 7;
        for _ in 0..n {
            let (x, y) = (rng.range(x0, x1 - 1), rng.range(y0, y1 - 1));
            if self.t[idx(x, y)] != T_GRASS {
                continue;
            }
            let crowded =
                (-1..=1).any(|dy| (-1..=1).any(|dx| matches!(self.obj(x + dx, y + dy), O_TREE)));
            let o = match rng.range(0, 9) {
                0..=3 if !crowded => O_TREE,
                4..=5 => O_BUSH,
                6 => O_FLOWERS,
                _ => O_NONE,
            };
            if o == O_NONE {
                continue;
            }
            let s = if o == O_TREE {
                *rng.pick(&[0, 0, ROYAL, FAN, FLAME, FLAME])
            } else {
                rng.range(0, 1) as u8
            };
            self.v_put(x, y, o, s);
        }
        if folk {
            for (dx, dy) in [(-4, 0), (3, 0), (0, -3), (0, 2)] {
                self.npcs.push((V_FOLK, cx + dx, cy + dy));
            }
            self.spawns.push(("parrot", cx, cy, 5, 4));
        }
    }

    /// Moonrise Square, where the gate from the North comes down: a ring
    /// of royal palms, statues of the city's founders, cafés, the watch.
    fn moonrise_square(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (cx, cy) = ((x0 + x1) / 2, y1 - 4);
        for (x, y) in [
            (x0 + 1, y0 + 1),
            (x1 - 2, y0 + 1),
            (x0 + 1, y1 - 2),
            (x1 - 2, y1 - 2),
        ] {
            self.v_tree(x, y, ROYAL);
        }
        for x in (x0 + 4..x1 - 3).step_by(4) {
            self.v_tree(x, y0 + 1, ROYAL);
        }
        for (x, y) in [(cx - 6, cy - 3), (cx + 6, cy - 3)] {
            self.v_put(x, y, O_STATUE, 0);
        }
        for (x, y) in [
            (cx - 4, cy + 2),
            (cx + 4, cy + 2),
            (cx - 4, cy - 2),
            (cx + 4, cy - 2),
        ] {
            self.v_put(x, y, O_LAMP, 0);
        }
        for (x, y) in [
            (x0 + 2, y0 + 4),
            (x0 + 2, y0 + 7),
            (x1 - 3, y0 + 4),
            (x1 - 3, y0 + 7),
        ] {
            self.v_put(x, y, O_CAFE, ((x + y) % 4) as u8);
        }
        for (x, y) in [(cx - 2, cy + 3), (cx + 3, cy + 3)] {
            self.npcs.push((V_GUARD, x, y));
        }
        for (dx, dy) in [(-5, 0), (5, 1), (-2, -4), (3, -5), (-7, 3)] {
            self.npcs.push((V_FOLK, cx + dx, cy + dy));
        }
        self.spawns.push(("pigeon", cx, cy, 5, 7));
        self.pois.push(("Moonrise Square", cx, cy));
    }

    /// The Temple of the Tides: a white hall with a dome, the healer-priests
    /// within, a court of frangipani before it.
    fn tide_temple(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rng: &mut Rng) {
        self.v_fill(x0 + 1, y0 + 1, x1 - 1, y1 - 1, T_COBBLE);
        let bx = (x0 + x1) / 2 - 4;
        self.building(bx, y0 + 1, WALL_VPALACE, V_HEALER);
        for dx in [1, 6] {
            let i = idx(bx + dx, y0 + 7);
            if matches!(self.o[i], O_BARREL | O_CRATE | O_SACKS) {
                self.o[i] = O_NONE;
            }
        }
        for x in [x0 + 2, x1 - 3] {
            self.v_tree(x, y0 + 2, FAN);
            self.v_tree(x, y0 + 5, 0);
        }
        for x in [bx - 1, bx + 8] {
            self.v_put(x, y0 + 7, O_URN, 0);
        }
        let _ = rng;
        self.npcs.push((V_FOLK, bx - 2, y0 + 8));
        self.pois.push(("Temple of the Tides", bx + 4, y0 + 4));
    }

    /// The Saltmarket: stalls round a fountain, their keepers crying the
    /// wares, and the crowd about them.
    fn saltmarket(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.set_o(cx - 1 + dx, cy - 1 + dy, O_FOUNTAIN);
        }
        for (k, (dx, dy)) in [(-8, -3), (-3, -3), (3, -3), (-8, 3), (-3, 3), (4, 3)]
            .into_iter()
            .enumerate()
        {
            let (sx, sy) = (cx + dx, cy + dy);
            for x in [sx, sx + 1] {
                self.o[idx(x, sy)] = O_STALL;
                self.style[idx(x, sy)] = k as u8;
            }
            self.npcs.push((V_STALL, sx - 1, sy));
        }
        for (dx, dy) in [
            (-6, -1),
            (-1, -2),
            (5, -1),
            (-5, 2),
            (2, 2),
            (7, 1),
            (0, 4),
            (-9, 0),
        ] {
            self.npcs.push((V_FOLK, cx + dx, cy + dy));
        }
        for (x, y) in [
            (x0 + 1, y0 + 1),
            (x1 - 2, y0 + 1),
            (x0 + 1, y1 - 2),
            (x1 - 2, y1 - 2),
        ] {
            self.v_put(x, y, O_LAMP, 0);
        }
        self.v_put(x1 - 3, cy, O_CRATE, 0);
        self.v_put(x0 + 2, cy, O_SACKS, 0);
        self.spawns.push(("pigeon", cx, cy, 5, 6));
        self.spawns.push(("monkey", cx, cy, 6, 2));
        self.pois.push(("Saltmarket", cx, cy));
    }

    /// A block on the seafront: beach bars and kiosks under palms.
    fn strand_block(&mut self, x0: i32, y0: i32, x1: i32, _y1: i32, c: usize, rng: &mut Rng) {
        if c <= 1 {
            return;
        }
        let bx = x0 + 1 + rng.range(0, (x1 - x0 - 10).max(0));
        let v = if c == 4 || c == 7 { V_BARKEEP } else { V_FOLK };
        if v == V_FOLK {
            self.v_house(bx, y0, 8, 6, WALL_SHOP, HOME8, &[], true);
        } else {
            self.v_shop(bx, y0, WALL_SHOP, v, 0);
        }
        for x in [x0 + 1, x1 - 2] {
            self.v_tree(x, y0 + 1, 0);
        }
        self.v_put(bx + 9, y0 + 2, O_CAFE, 2);
    }

    /// The docks behind the harbour: warehouses, crates and sacks, the
    /// fishmonger's.
    fn dock_block(&mut self, x0: i32, y0: i32, _x1: i32, y1: i32, r: usize, rng: &mut Rng) {
        if r == 7 {
            return;
        }
        let by = y1 - 7;
        if by < y0 {
            return;
        }
        if r == 2 {
            self.v_shop(x0 + 1, by, WALL_SHOP, V_PROV, 0);
        } else {
            self.v_house(x0 + 1, by, 8, 6, WALL_SHOP, &[], &[], false);
            // a warehouse: crates and sacks and barrels to the ceiling
            for (dx, dy) in [
                (1, 1),
                (2, 1),
                (5, 1),
                (6, 1),
                (1, 3),
                (6, 3),
                (2, 4),
                (5, 4),
            ] {
                let o = *rng.pick(&[O_CRATE, O_SACKS, O_BARREL]);
                self.o[idx(x0 + 1 + dx, by + dy)] = o;
            }
        }
        for (dx, dy) in [(9, 2), (9, 4)] {
            let o = *rng.pick(&[O_CRATE, O_BARREL, O_SACKS]);
            self.v_put(x0 + dx, by + dy, o, 0);
        }
    }

    /// The Governor's Palace: white and gold under its dome, in formal
    /// gardens of royal palms, fountains and clipped hedges, the Governor
    /// within, the watch at the gate.
    fn vela_palace(&mut self, rng: &mut Rng) {
        let (x0, y0, x1, y1) = PALACE;
        self.v_fill(x0, y0, x1, y1, T_GRASS);
        let (cx, _) = ((x0 + x1) / 2, (y0 + y1) / 2);
        // the walk round the grounds
        for x in x0..x1 {
            for y in [y0, y1 - 1] {
                self.t[idx(x, y)] = T_COBBLE;
            }
        }
        for y in y0..y1 {
            for x in [x0, x1 - 1] {
                self.t[idx(x, y)] = T_COBBLE;
            }
        }
        // the palace: a great hall, the Governor on his throne
        let (kx, ky) = (cx - 6, y0 + 3);
        self.keep_styled(kx, ky, V_RAJA, WALL_VPALACE);
        // the avenue of royal palms down to the canal
        for y in ky + 8..y1 - 1 {
            for x in cx - 1..cx + 1 {
                self.t[idx(x, y)] = T_COBBLE;
                self.road[idx(x, y)] = true;
            }
        }
        for y in (ky + 9..y1 - 1).step_by(3) {
            self.v_tree(cx - 3, y, ROYAL);
            self.v_tree(cx + 2, y, ROYAL);
        }
        // the parterres either side: pools with fountains, hedges and flowers
        for gx in [x0 + 3, x1 - 13] {
            let gy = y0 + 13;
            self.v_pool(gx, gy, 10, 6);
            for (dx, dy) in [(4, 2), (5, 2), (4, 3), (5, 3)] {
                self.set(gx + dx, gy + dy, T_COBBLE, O_FOUNTAIN);
            }
            for x in gx..gx + 10 {
                if x % 2 == 0 {
                    self.v_put(x, gy - 2, O_FLOWERS, 0);
                }
                self.v_put(x, gy + 7, O_BUSH, 1);
            }
        }
        for (x, y) in [
            (x0 + 2, y0 + 2),
            (x1 - 3, y0 + 2),
            (x0 + 2, y0 + 9),
            (x1 - 3, y0 + 9),
        ] {
            self.v_tree(x, y, ROYAL);
        }
        for _ in 0..12 {
            let (x, y) = (rng.range(x0 + 1, x1 - 2), rng.range(y0 + 1, y0 + 11));
            if self.t[idx(x, y)] == T_GRASS {
                self.v_put(x, y, *rng.pick(&[O_BUSH, O_FLOWERS, O_TREE]), FLAME);
            }
        }
        for (x, y) in [
            (cx - 2, y1 - 2),
            (cx + 1, y1 - 2),
            (kx + 3, ky + 9),
            (kx + 8, ky + 9),
        ] {
            self.npcs.push((V_GUARD, x, y));
        }
        for (x, y) in [(cx - 3, y1 - 2), (cx + 2, y1 - 2)] {
            self.v_put(x, y, O_LAMP, 0);
        }
        self.npcs.push((V_FOLK, x0 + 5, y0 + 21));
        self.npcs.push((V_FOLK, x1 - 6, y0 + 21));
        self.spawns.push(("parrot", cx, y0 + 15, 10, 5));
        self.pois.push(("Governor's Palace", cx, ky + 4));
    }

    /// The Garden of a Thousand Birds: lawns and palm groves, flame trees,
    /// two ponds, the canal through it under footbridges; parrots in the
    /// trees, monkeys, capybaras by the water.
    fn vela_park(&mut self, rng: &mut Rng) {
        let (x0, y0, x1, y1) = PARK;
        let (cy, _) = (HCN[1], 0);
        // the two halves, either side of the canal
        self.garden(x0 + 1, y0 + 1, x1 - 1, cy - 1, rng, true);
        self.garden(x0 + 1, cy + 4, x1 - 1, y1 - 1, rng, true);
        // the ponds
        self.v_pool(x0 + 4, y0 + 3, 9, 6);
        self.v_pool(x1 - 13, y0 + 3, 9, 6);
        for (x, y) in [(x0 + 3, y0 + 10), (x1 - 4, y0 + 10)] {
            self.v_put(x, y, O_BENCH, 0);
        }
        // the park's footbridges over the canal
        for x in [x0 + 10, x1 - 12] {
            for y in cy..cy + 3 {
                for xx in x..x + 2 {
                    self.t[idx(xx, y)] = T_COBBLE;
                    self.style[idx(xx, y)] = VBRIDGE;
                }
            }
        }
        for x in [x0 + 9, x1 - 10] {
            self.v_put(x, cy - 1, O_LAMP, 0);
        }
        // and the park's walks along its edges
        for x in x0..x1 {
            for y in [y0, y1 - 1] {
                self.t[idx(x, y)] = T_COBBLE;
                self.o[idx(x, y)] = O_NONE;
            }
        }
        for y in y0..y1 {
            if (cy..cy + 3).contains(&y) {
                continue;
            }
            self.t[idx(x0, y)] = T_COBBLE;
            self.o[idx(x0, y)] = O_NONE;
        }
        // the bandstand on the south lawn, a kiosk by each footbridge
        let (bx, by) = ((x0 + x1) / 2 + 7, cy + 8);
        for y in by - 1..=by + 1 {
            for x in bx - 1..=bx + 1 {
                self.t[idx(x, y)] = T_COBBLE;
                self.o[idx(x, y)] = O_NONE;
            }
        }
        // (the floor about it is part of it: nobody walks through its posts)
        for y in by - 1..=by + 1 {
            for x in bx - 1..=bx + 1 {
                self.o[idx(x, y)] = O_PART;
            }
        }
        self.o[idx(bx, by)] = O_BANDSTAND;
        for (dx, dy) in [(-3, 0), (3, 0), (0, 3)] {
            self.npcs.push((V_FOLK, bx + dx, by + dy));
        }
        self.pois.push(("Bandstand", bx, by));
        for x in [x0 + 13, x1 - 9] {
            self.v_put(x, cy - 2, O_KIOSK, 1);
        }
        self.spawns.extend([
            ("parrot", (x0 + x1) / 2, y0 + 8, 12, 8),
            ("parrot", (x0 + x1) / 2, y1 - 6, 12, 6),
            ("monkey", x0 + 10, y0 + 12, 8, 5),
            ("capybara", x0 + 8, y0 + 6, 6, 4),
            ("capybara", x1 - 9, y0 + 6, 6, 4),
            ("pigeon", (x0 + x1) / 2, y1 - 3, 5, 6),
        ]);
        self.pois
            .push(("Garden of a Thousand Birds", (x0 + x1) / 2, y0 + 8));
    }

    /// The Mirror Basin: the Grand Canal opens out into a round pool on the
    /// palace's axis, between Lantern Quay and the park, the avenue carried
    /// over it on its bridge; lamps round its rim.
    fn mirror_basin(&mut self) {
        let (cx, cy) = (117, GRAND.0 + 2);
        let r = 5.0f32;
        for y in cy - 6..=cy + 6 {
            for x in cx - 6..=cx + 6 {
                let d = (((x - cx) * (x - cx) + (y - cy) * (y - cy)) as f32).sqrt();
                let i = idx(x, y);
                if d < r {
                    if self.road[i] {
                        if self.t[i] != T_COBBLE || self.style[i] != VBRIDGE {
                            self.style[i] = VBRIDGE;
                        }
                        self.t[i] = T_COBBLE;
                        self.o[i] = O_NONE;
                    } else {
                        self.t[i] = T_WATER;
                        self.o[i] = O_NONE;
                    }
                } else if d < r + 1.2 && self.t[i] != T_WATER && self.bld[i] == 0 {
                    // its rim, paved
                    if !matches!(self.t[i], T_FLOOR) {
                        self.t[i] = T_COBBLE;
                        if matches!(self.o[i], O_TREE | O_BUSH | O_FLOWERS | O_BENCH) {
                            self.o[i] = O_NONE;
                        }
                    }
                }
            }
        }
        for (dx, dy) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] {
            let i = idx(cx + dx, cy + dy);
            if self.t[i] == T_COBBLE && self.o[i] == O_NONE && !self.road[i] {
                self.o[i] = O_LAMP;
            }
        }
        self.pois.push(("Mirror Basin", cx, cy));
    }

    /// Palm Strand: the promenade along the sea, palms in the sand, parasols
    /// on the beach, folk taking the air.
    fn vela_strand(&mut self, rng: &mut Rng) {
        let (x0, _, x1, y1) = LAND;
        let lo = SUNKEN.2;
        for x in (lo + 2..x1 - 2).step_by(6) {
            self.v_put(x, y1 - 1, O_LAMP, 0);
        }
        for x in (lo + 4..x1 - 3).step_by(5) {
            let y = y1 + 1 + rng.range(0, 3);
            if rng.chance(0.6) {
                self.v_tree(x, y, 0);
            } else {
                self.v_put(x, y, O_CAFE, 3);
            }
        }
        for x in (lo + 6..x1 - 4).step_by(13) {
            self.npcs.push((V_FOLK, x, y1 - 2));
            self.npcs.push((V_FOLK, x + 5, y1 + 2));
        }
        // kiosks along the promenade, selling coconut water and ices
        for x in (lo + 12..x1 - 6).step_by(26) {
            self.v_put(x, y1 - 3, O_KIOSK, 0);
        }
        // boats drawn up on the beach
        for x in (lo + 9..x1 - 6).step_by(23) {
            self.v_put(x, BEACH_Y1 - 2, O_BOAT, 4);
        }
        let _ = x0;
        self.spawns.push(("crab", 140, BEACH_Y1 - 2, 30, 3));
    }

    /// The Harbour on the east shore: piers out into the sea, ships tied up
    /// at them.
    fn vela_harbour(&mut self, rng: &mut Rng) {
        let (_, y0, x1, y1) = LAND;
        for (k, y) in (y0 + 14..y1 - 10).step_by(20).enumerate() {
            for x in x1..x1 + 7 {
                for yy in y..y + 2 {
                    self.t[idx(x, yy)] = T_COBBLE;
                }
            }
            self.v_put(x1 + 6, y, O_LAMP, 0);
            if k % 2 == 0 {
                self.o[idx(x1 + 4, y + 3)] = O_SHIP;
            } else {
                self.o[idx(x1 + 3, y - 2)] = O_BOAT;
                self.style[idx(x1 + 3, y - 2)] = rng.range(0, 3) as u8;
            }
            self.npcs.push((V_FOLK, x1 + 2, y));
        }
        self.npcs.push((V_GUARD, x1 - 2, 838));
        self.spawns.push(("cat", x1 - 6, 820, 6, 2));
        // the lighthouse, out on a mole at the mouth of the Grand Canal
        let (lx, ly) = (x1 + 7, GRAND.0 - 4);
        for y in ly - 1..=ly + 1 {
            for x in lx - 1..=lx + 1 {
                self.t[idx(x, y)] = T_COBBLE;
                self.o[idx(x, y)] = O_NONE;
            }
        }
        for x in x1..lx - 1 {
            self.t[idx(x, ly)] = T_COBBLE;
            self.o[idx(x, ly)] = O_NONE;
        }
        self.o[idx(lx, ly)] = O_LIGHTHOUSE;
        self.pois.push(("Lighthouse", lx, ly));
    }

    /// The Sunken Ward: the old south-west quarter, which the sea took one
    /// night and never gave back. Its houses stand roofless in the shallows,
    /// the canals and streets one water; rats in the rubble, cutthroats in
    /// the shells of the houses, and slimes in the drowned cellars. Nobody
    /// keeps the peace there.
    fn sunken_ward(&mut self, rng: &mut Rng) {
        let (x0, y0, x1, y1) = SUNKEN;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                self.road[i] = false;
                self.o[i] = O_NONE;
                let n = hash(x / 2, y / 2, 0x5c4a);
                self.t[i] = if n < 0.34 {
                    T_WATER
                } else if n < 0.5 {
                    T_DIRT
                } else if n < 0.62 {
                    T_SAND
                } else {
                    T_COBBLE
                };
            }
        }
        // the old streets still run through, broken
        for x in x0..x1 {
            for y in HAV[3]..HAV[3] + 2 {
                if hash(x, y, 0x5c4b) < 0.8 {
                    self.t[idx(x, y)] = T_COBBLE;
                }
            }
        }
        for y in y0..y1 {
            for x in VAV[0]..VAV[0] + 2 {
                if hash(x, y, 0x5c4c) < 0.8 {
                    self.t[idx(x, y)] = T_COBBLE;
                }
            }
        }
        // the shells of the houses
        let shells = [
            (10, 850, 7, 6),
            (26, 851, 8, 6),
            (35, 864, 7, 6),
            (9, 866, 8, 5),
            (26, 878, 8, 6),
            (10, 879, 6, 6),
        ];
        for (bx, by, bw, bh) in shells {
            let door = bx + bw / 2;
            for y in by..by + bh {
                for x in bx..bx + bw {
                    let i = idx(x, y);
                    let edge = x == bx || y == by || x == bx + bw - 1 || y == by + bh - 1;
                    self.t[i] = if rng.chance(0.25) { T_WATER } else { T_FLOOR };
                    self.o[i] = O_NONE;
                    if !edge {
                        continue;
                    }
                    self.t[i] = T_FLOOR;
                    let r = rng.f();
                    if (x == door && y == by + bh - 1) || r < 0.15 {
                        if r < 0.06 {
                            self.o[i] = O_BOULDER;
                        }
                        continue;
                    }
                    self.o[i] = O_WALL;
                    self.style[i] = if r < 0.45 {
                        WALL_DROWNED_LOW
                    } else {
                        WALL_DROWNED
                    };
                }
            }
            for _ in 0..2 {
                let (fx, fy) = (bx + 1 + rng.range(0, bw - 3), by + 1 + rng.range(0, bh - 3));
                let i = idx(fx, fy);
                if self.o[i] == O_NONE && self.t[i] != T_WATER {
                    self.o[i] = *rng.pick(&[O_BARREL, O_CRATE, O_BONES, O_SKULLS]);
                }
            }
        }
        // the sea-chapel: what is left of its altar, candles the drowned
        // light, skulls, the bell's fallen frame
        let (bx, by) = BELFRY;
        for (dx, dy, o) in [
            (0, -1, O_RUIN),
            (-2, -1, O_CANDLES),
            (2, -1, O_CANDLES),
            (-1, 1, O_SKULLS),
            (2, 1, O_BONES),
        ] {
            let i = idx(bx + dx, by + dy);
            self.t[i] = T_FLOOR;
            self.o[i] = o;
            self.style[i] = if o == O_RUIN { 2 } else { 0 };
        }
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (1, 1)] {
            let i = idx(bx + dx, by + dy);
            self.t[i] = T_FLOOR;
            if self.o[i] != O_SKULLS && self.o[i] != O_BONES {
                self.o[i] = O_NONE;
            }
        }
        self.pois.push(("The Drowned Chapel", bx, by));
        // dead palms, mangrove-tangled; wrecks in the water
        for _ in 0..40 {
            let (x, y) = (rng.range(x0, x1 - 1), rng.range(y0, y1 - 1));
            let i = idx(x, y);
            if self.o[i] != O_NONE {
                continue;
            }
            match self.t[i] {
                T_DIRT | T_SAND => {
                    self.o[i] = O_TREE;
                    self.style[i] = if rng.chance(0.5) { 1 } else { 0 };
                }
                T_WATER if rng.chance(0.15) => {
                    self.o[i] = O_RUIN;
                    self.style[i] = RUIN_WRECK;
                }
                T_COBBLE if rng.chance(0.3) => self.o[i] = O_BONES,
                _ => {}
            }
        }
        // a few of the old lamps still stand, and something lights them
        for (x, y) in [(18, 852), (40, 858), (14, 876), (36, 884)] {
            let i = idx(x, y);
            if self.t[i] == T_WATER {
                self.t[i] = T_COBBLE;
            }
            self.o[i] = O_LAMP;
            self.style[i] = 0;
        }
        self.spawns.extend([
            ("rat", 20, 858, 9, 5),
            ("rat", 34, 880, 8, 4),
            ("brigand", 28, 868, 9, 3),
            ("slime", 14, 872, 7, 2),
        ]);
    }

    /// Life along the avenues: royal palms down them, lamps at the
    /// crossings, folk going about, the watch at the bridges; and the city's
    /// dogs and cats and pigeons.
    fn vela_avenue_life(&mut self, rng: &mut Rng) {
        let (lx0, ly0, lx1, ly1) = LAND;
        let ok = |m: &Map, x: i32, y: i32| !m.in_sunken(x, y) && m.in_vela_town(x, y);
        for &ax in &VAV {
            for y in (ly0 + 3..ly1 - 2).step_by(11) {
                if !ok(self, ax, y) {
                    continue;
                }
                self.npcs.push((V_FOLK, ax + rng.range(0, 2), y));
            }
            for &cy in HCN.iter().chain(std::iter::once(&GRAND.0)) {
                if ok(self, ax, cy) && self.road[idx(ax, cy - 1)] {
                    self.npcs.push((V_GUARD, ax + 1, cy - 1));
                    self.v_put(ax - 1, cy - 1, O_LAMP, 0);
                    self.v_put(ax + 3, cy - 1, O_LAMP, 0);
                }
            }
        }
        for &ay in &HAV {
            for x in (lx0 + 5..lx1 - 4).step_by(13) {
                if ok(self, x, ay) && self.road[idx(x, ay + 1)] {
                    self.npcs.push((V_FOLK, x, ay + 1));
                }
            }
        }
        // lamps at the crossings of the avenues
        for &ax in &VAV {
            for &ay in &HAV {
                for (x, y) in [(ax - 1, ay - 1), (ax + 3, ay + 3)] {
                    if ok(self, x, y) {
                        self.v_put(x, y, O_LAMP, 0);
                    }
                }
            }
        }
        // the quays: a folk or two along each canal, and boats moored
        for &cx in &VCN {
            for &(y0, y1) in &ROWS {
                let y = y0 + 2;
                if ok(self, cx - 1, y) && y + 3 < y1 {
                    self.npcs.push((V_FOLK, cx - 1, y + 2));
                    if rng.chance(0.5) {
                        let i = idx(cx + 1, y1 - 3);
                        if self.t[i] == T_WATER && self.o[i] == O_NONE {
                            self.o[i] = O_BOAT;
                            self.style[i] = 0x10 | rng.range(0, 3) as u8;
                        }
                    }
                }
            }
        }
        // the beasts of the streets
        for &(x, y) in &[
            (56, 788),
            (128, 815),
            (176, 788),
            (200, 847),
            (80, 847),
            (150, 877),
            (200, 815),
            (60, 877),
        ] {
            self.spawns.push(("dog", x, y, 7, 1));
            self.spawns.push(("cat", x + 3, y, 6, 2));
        }
        for &(x, y) in &[(80, 815), (176, 847), (34, 788), (200, 877)] {
            self.spawns.push(("pigeon", x, y, 4, 5));
        }
        for &(x, y) in &[(58, 862), (176, 870), (84, 870)] {
            self.spawns.push(("hen", x, y, 4, 3));
        }
        self.spawns.push(("monkey", 50, 792, 8, 4));
        self.spawns.push(("parrot", 40, 778, 8, 4));
        self.spawns.push(("parrot", 80, 806, 6, 3));
        let _ = (lx1, ly1);
    }

    /// The gates: from the North down into Moonrise Square, and from the
    /// crossroads in the Void into the Sunken Ward (which opens only at
    /// night).
    fn vela_gates(&mut self) {
        let (x0, x1) = COLS[6];
        let (_, y1) = ROWS[0];
        let square = ((x0 + x1) / 2, y1 - 4);
        let north = self.gate_spot((100, 150), R_NORTH);
        self.clear_ring(north);
        self.vela_gate_at(square);
        self.gates.push(north);
        self.gates.push(square);
        // the crossroads: north-west on the Isle of the Gate, paved out to
        // from its middle
        let (hx, hy) = (self.isles[0].x, self.isles[0].y);
        let v = (hx - 4, hy - 5);
        let mut path = vec![];
        for j in 0..=4 {
            path.push((hx - j, hy));
        }
        for j in 0..=5 {
            path.push((hx - 4, hy - j));
        }
        for (x, y) in path {
            for yy in y - 1..=y + 1 {
                for xx in x - 1..=x + 1 {
                    self.ground_void(xx, yy);
                    let i = idx(xx, yy);
                    if !matches!(self.o[i], O_MOONGATE | O_ANKH) {
                        self.o[i] = O_NONE;
                    }
                    self.reach[i] = true;
                }
            }
        }
        self.o[idx(v.0, v.1)] = O_MOONGATE;
        // the Sunken Ward's side: a ring of old paving in the drowned streets
        let sunk = (24, 870);
        for y in sunk.1 - 2..=sunk.1 + 2 {
            for x in sunk.0 - 2..=sunk.0 + 2 {
                let i = idx(x, y);
                self.t[i] = T_COBBLE;
                self.o[i] = O_NONE;
                self.lv[i] = 0;
            }
        }
        // and a way to it from the old street
        for y in sunk.1 + 2..HAV[3] + 1 {
            for x in sunk.0..sunk.0 + 2 {
                let i = idx(x, y);
                self.t[i] = T_COBBLE;
                self.o[i] = O_NONE;
                self.lv[i] = 0;
            }
        }
        self.o[idx(sunk.0, sunk.1)] = O_MOONGATE;
        self.gates.push(v);
        self.gates.push(sunk);
        let n = self.gates.len();
        for k in n - 4..n {
            let (x, y) = self.gates[k];
            self.pois.push((gate_name(self.gate_leads_to(k)), x, y));
        }
    }

    /// A gate set down in a paved square of the city.
    fn vela_gate_at(&mut self, (x, y): (i32, i32)) {
        for yy in y - 1..=y + 1 {
            for xx in x - 1..=x + 1 {
                let i = idx(xx, yy);
                self.o[i] = O_NONE;
                self.t[i] = T_COBBLE;
            }
        }
        self.o[idx(x, y)] = O_MOONGATE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velaquara_is_a_realm_of_one_city_joined_by_its_gates() {
        for seed in [1, 42, 1997] {
            let mut m = generate(seed);
            assert_eq!(m.gates.len(), 26, "seed {seed}");
            let n = m.gates.len();
            let (north, square, hub, sunk) = (
                m.gates[n - 4],
                m.gates[n - 3],
                m.gates[n - 2],
                m.gates[n - 1],
            );
            assert_eq!(m.realm(north.0, north.1), R_NORTH);
            assert_eq!(m.realm(square.0, square.1), R_VELA);
            assert_eq!(m.realm(hub.0, hub.1), R_VOID);
            assert_eq!(m.realm(sunk.0, sunk.1), R_VELA);
            for g in [north, square, hub, sunk] {
                assert_eq!(m.obj(g.0, g.1), O_MOONGATE, "seed {seed}: {g:?}");
                assert!(m.passable(g.0, g.1), "seed {seed}: {g:?}");
            }
            assert_eq!(m.way_in(R_VELA), square);
            // the town's gate is a walk from the town
            let (sx, sy) = m.start;
            assert!(
                m.find_path(sx, sy, north.0, north.1, 0).is_some(),
                "seed {seed}"
            );
            // the hub's gate a walk from the Void's gate home
            let home = m.gates[1];
            assert!(
                m.find_path(home.0, home.1 + 1, hub.0, hub.1, 0).is_some(),
                "seed {seed}: the hub's gate to Velaquara"
            );
            // the city's every quarter a walk from the square, the Sunken
            // Ward's gate too; the town's not
            let (qx, qy) = (square.0, square.1 + 2);
            for (x, y) in [
                (PARK.0 + 3, PARK.1 + 2),
                (60, 790),
                (225, 840),
                (150, 887),
                (sunk.0, sunk.1 + 1),
                (PALACE.0 + 22, PALACE.3 - 2),
            ] {
                assert!(
                    m.find_path_as(qx, qy, x, y, 1, PERSON).is_some(),
                    "seed {seed}: {x},{y}"
                );
            }
            assert!(m.find_path(qx, qy, sx, sy, 0).is_none());
            // every door of the city opens onto ground one can stand on
            for b in m.buildings.iter().filter(|b| b.y >= VELA_Y0) {
                let dy = b.y + b.h;
                let ok = (b.x..b.x + b.w).any(|x| m.passable(x, dy));
                assert!(ok, "seed {seed}: building at {},{}", b.x, b.y);
            }
            // it is full of people and beasts
            let folk = m.npcs.iter().filter(|&&(_, _, y)| y >= VELA_Y0).count();
            assert!(folk >= 150, "seed {seed}: {folk} folk");
            let beasts: usize = m
                .spawns
                .iter()
                .filter(|s| s.2 >= VELA_Y0)
                .map(|s| s.4)
                .sum();
            assert!(beasts >= 100, "seed {seed}: {beasts} beasts");
            // its watch keeps the city, but not the Sunken Ward
            assert!(m.guarded(square.0, square.1 + 2));
            assert!(!m.guarded(sunk.0, sunk.1 + 1));
            // nothing of the empires spilt into it, nor it into them
            assert!(!m.roman(60, 800) && !m.chinese(180, 800));
        }
    }
}
