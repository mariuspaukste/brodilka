//! The build studio: the world as it is played, held still, with tools to
//! change it. `studio` in the console opens it. The land can be painted and
//! raised, trees and gardens scattered, walls and fences run, houses
//! dragged out, given storeys, furnished and pulled down, streets copied
//! and set down again, and folk and beasts put about them.
//!
//! While it is open the view is moved by itself: the player waits where
//! they left off (`Studio::back`), and their place in `ents[0]` goes with
//! the middle of the view, unseen, so that the realm, the roofs and the
//! storeys show as if they stood there.
//!
//! What is changed is kept as a plan (`world/plan.rs`): the tiles, houses
//! and folk touched, as they should be. It is laid over the world each time
//! that is made (`lay_plans`): first the plan that comes with the game
//! (web/studio/plan.txt), then the player's own, which the host keeps in the
//! browser. Every change can be undone while the studio is open.
//!
//! The host draws the studio's panel (web/studio.js) from `studio_json` and
//! `catalog_json`, and sends back `st:` commands (`studio_cmd`); the pointer
//! comes in through `studio_down`, `studio_move` and `studio_up`. What is
//! laid over the view is in `render/studio.rs`.
use super::*;
use crate::bake;
use crate::ui::esc;
use crate::world::plan::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::OnceLock;

type Rect = (i32, i32, i32, i32);
type Res = Result<(), String>;

/// What a thing in the catalogue does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// the ground made so
    Ground(u8),
    /// a level up or down; all to the level first touched; a slope
    Level(i8),
    Flat,
    Slope,
    /// a thing set down: what, its style and `res`, whether it is turned to
    /// face, strewn with the brush, and stood in water
    Thing {
        o: u8,
        style: u8,
        res: u8,
        turn: bool,
        strew: bool,
        water: bool,
    },
    /// walls and fences, run in a line
    Line {
        o: u8,
        style: u8,
    },
    Door,
    /// a house, dragged out; or a house's walls changed
    House(u8),
    Shop(usize),
    Storey(bool),
    Furnish(u8),
    Raze,
    /// a whole quarter of a town, in the way of a land (`QUARTERS`)
    Quarter(usize),
    Rug(u8),
    Folk(usize),
    Beast(usize),
    Sign,
    Name,
}

pub struct Thing {
    pub cat: &'static str,
    pub name: String,
    pub act: Act,
}

/// the walls a house may have
pub const HOUSE_STYLES: [(u8, &str); 33] = [
    (1, "Brick"),
    (2, "Log and board"),
    (3, "Plaster"),
    (WALL_ELVEN, "Elven hall"),
    (WALL_DWARF, "Dwarf granite"),
    (WALL_GOTHIC, "Gothic stone"),
    (WALL_ABBEY, "Abbey"),
    (WALL_ROMAN, "Roman stucco"),
    (WALL_MARBLE, "Roman marble"),
    (WALL_CHINA, "Chinese house"),
    (WALL_CHPALACE, "Chinese palace"),
    (WALL_JIANGNAN, "Suzhou house"),
    (WALL_MINNAN, "Quanzhou house"),
    (WALL_PAGODA, "Pagoda"),
    (WALL_HAVELI, "Haveli"),
    (WALL_PALACE, "Raja's palace"),
    (WALL_TEMPLE, "Temple"),
    (WALL_MANDAPA, "Carved dance hall"),
    (WALL_MOONHALL, "Hall of the elves' dancers"),
    (WALL_LONGHOUSE, "Turf longhouse"),
    (WALL_RORBU, "Red fishing house"),
    (WALL_HOWE, "Great howe"),
    (WALL_CROOK, "Witch's cottage"),
    (WALL_TOWERHOUSE, "Desert tower house"),
    (WALL_BEEHIVE, "Domed mud house"),
    (WALL_SALT, "Salt house"),
    (WALL_THATCH, "Thatched house"),
    (WALL_REDROCK, "Red rock house"),
    (WALL_VILLA, "Velaquara villa"),
    (WALL_SHOP, "Velaquara shophouse"),
    (WALL_VTOWER, "Velaquara tenement"),
    (WALL_VPALACE, "Velaquara palace"),
    (0, "Dark brick"),
];
const FURNISH: [(u8, &str); 14] = [
    (R_HOME, "home"),
    (R_FLAT, "flat"),
    (R_LODGE, "lodging"),
    (R_STORE, "store"),
    (R_TAVERN, "tavern"),
    (R_SMITHY, "smithy"),
    (R_CHAPEL, "chapel"),
    (R_LIBRARY, "library"),
    (R_CRYPT, "crypt"),
    (R_BARRACKS, "barracks"),
    (R_GREATHALL, "great hall"),
    (R_ALCHEMIST, "alchemist's"),
    (R_BATHS, "baths"),
    (0, "bare"),
];

/// A land's way of building, for a quarter: its name, its houses' walls,
/// its shops', the tree of its gardens.
pub const QUARTERS: [(&str, &[u8], u8, usize); 11] = [
    ("Northern quarter", &[1, 2, 3], 1, bake::P_OAK),
    ("Elven quarter", &[WALL_ELVEN], WALL_ELVEN, bake::P_BIRCH),
    (
        "Roman quarter",
        &[WALL_ROMAN, WALL_ROMAN, WALL_MARBLE],
        WALL_ROMAN,
        bake::P_CYPRESS,
    ),
    (
        "Chinese quarter",
        &[WALL_CHINA, WALL_CHINA, WALL_CHPALACE],
        WALL_CHINA,
        bake::P_CHERRY,
    ),
    (
        "Suzhou quarter",
        &[WALL_JIANGNAN],
        WALL_JIANGNAN,
        bake::P_CHERRY,
    ),
    (
        "Quanzhou quarter",
        &[WALL_MINNAN, WALL_MINNAN, WALL_CHPALACE],
        WALL_MINNAN,
        bake::P_CHERRY,
    ),
    (
        "Desert quarter",
        &[WALL_TOWERHOUSE, WALL_HAVELI],
        WALL_TOWERHOUSE,
        bake::P_PALM,
    ),
    (
        "Velaquara quarter",
        &[WALL_VILLA, WALL_SHOP, WALL_VTOWER],
        WALL_SHOP,
        bake::P_ROYALPALM,
    ),
    (
        "Hrimland quarter",
        &[WALL_LONGHOUSE, WALL_RORBU],
        WALL_LONGHOUSE,
        bake::P_PINE_SNOW,
    ),
    (
        "Burning Sea quarter",
        &[WALL_BEEHIVE, WALL_BEEHIVE, WALL_REDROCK],
        WALL_BEEHIVE,
        bake::P_PALM,
    ),
    ("Nyanza quarter", &[WALL_THATCH], WALL_THATCH, bake::P_PALM),
];
/// the least and the most tiles a side of a quarter
const QUARTER: (i32, i32) = (12, 48);

fn thing(o: u8) -> Act {
    Act::Thing {
        o,
        style: 0,
        res: 0,
        turn: true,
        strew: false,
        water: false,
    }
}
fn styled(o: u8, style: u8) -> Act {
    match thing(o) {
        Act::Thing {
            o,
            res,
            strew,
            water,
            ..
        } => Act::Thing {
            o,
            style,
            res,
            turn: false,
            strew,
            water,
        },
        a => a,
    }
}
fn strewn(o: u8, style: u8, res: u8) -> Act {
    Act::Thing {
        o,
        style,
        res,
        turn: false,
        strew: true,
        water: false,
    }
}
/// a baked tree or plant, whatever would grow there
fn plant(k: usize) -> Act {
    strewn(O_PROP_SOFT, 0, k as u8)
}
/// a baked thing that stands in the way
/// One of China's things: from which sheet, whether it stands in the way,
/// whether it stands in water.
fn china(sheet: u8, k: usize, solid: bool, water: bool) -> Act {
    Act::Thing {
        o: if solid { O_PROP } else { O_PROP_SOFT },
        style: sheet,
        res: k as u8,
        turn: true,
        strew: false,
        water,
    }
}
fn prop(k: usize) -> Act {
    Act::Thing {
        o: O_PROP,
        style: 0,
        res: k as u8,
        turn: true,
        strew: false,
        water: false,
    }
}
/// something of the second page (`PAGE_TWO`) that is in the way
fn stood(k: usize) -> Act {
    Act::Thing {
        o: O_PROP,
        style: if k > 511 { PAGE_THREE } else { PAGE_TWO },
        res: k as u8,
        turn: true,
        strew: false,
        water: false,
    }
}
/// One of Nyanza's things (`bake/wilds.rs`).
fn wild(k: usize, solid: bool, water: bool) -> Act {
    china(crate::world::nyanza::SHEET_WILD, k, solid, water)
}
/// something baked that hangs on a wall: one can stand before it
fn hung(k: usize) -> Act {
    Act::Thing {
        o: O_PROP_SOFT,
        style: if k > 255 { PAGE_TWO } else { 0 },
        res: k as u8,
        turn: true,
        strew: false,
        water: false,
    }
}
fn afloat(o: u8, style: u8) -> Act {
    Act::Thing {
        o,
        style,
        res: 0,
        turn: false,
        strew: false,
        water: true,
    }
}

/// All there is to build with.
pub fn catalog() -> &'static [Thing] {
    static CAT: OnceLock<Vec<Thing>> = OnceLock::new();
    CAT.get_or_init(|| {
        let mut v: Vec<Thing> = vec![];
        let mut add = |cat: &'static str, list: Vec<(&str, Act)>| {
            v.extend(list.into_iter().map(|(n, act)| Thing {
                cat,
                name: n.to_string(),
                act,
            }));
        };
        add(
            "Ground",
            vec![
                ("Grass", Act::Ground(T_GRASS)),
                ("Dirt", Act::Ground(T_DIRT)),
                ("Paving", Act::Ground(T_COBBLE)),
                ("Sand", Act::Ground(T_SAND)),
                ("Water", Act::Ground(T_WATER)),
                ("Bridge", Act::Ground(T_BRIDGE)),
                ("Boards", Act::Ground(T_FLOOR)),
                ("Rock", Act::Ground(T_MOUNT)),
                ("Cave floor", Act::Ground(T_CAVE)),
                ("Star stone", Act::Ground(T_ASTRAL)),
                ("Raise", Act::Level(1)),
                ("Lower", Act::Level(-1)),
                ("Level off", Act::Flat),
                ("Slope", Act::Slope),
            ],
        );
        use bake::*;
        add(
            "Nature",
            vec![
                ("Tree of the land", strewn(O_TREE, 0, 12)),
                ("Oak", plant(P_OAK)),
                ("Oak, broad", plant(P_OAK + 1)),
                ("Pine", plant(P_PINE)),
                ("Pine, narrow", plant(P_PINE + 1)),
                ("Birch", plant(P_BIRCH)),
                ("Golden birch", plant(P_BIRCH_GOLD)),
                ("Autumn tree", plant(P_AUTUMN)),
                ("Autumn tree, bare", plant(P_AUTUMN + 1)),
                ("Spring oak", plant(P_SPRING)),
                ("Snowy oak", plant(P_WINTER)),
                ("Snowy pine", plant(P_PINE_SNOW)),
                ("Cherry in blossom", plant(P_CHERRY)),
                ("Cherry in leaf", plant(P_CHERRY + 2)),
                ("Cypress", plant(P_CYPRESS)),
                ("Olive", plant(P_OLIVE)),
                ("Umbrella pine", plant(P_STONEPINE)),
                ("Palm", plant(P_PALM)),
                ("Leaning palm", plant(P_PALM + 1)),
                ("Royal palm", plant(P_ROYALPALM)),
                ("Fan palm", plant(P_FANPALM)),
                ("Flame tree", plant(P_FLAMETREE)),
                ("Banyan", plant(P_BANYAN)),
                ("Bamboo", plant(P_BAMBOO)),
                ("Dead tree", plant(P_DEAD)),
                ("Dead tree, bent", plant(P_DEAD + 1)),
                ("Stump", plant(P_STUMP)),
                ("Bush", strewn(O_BUSH, 0, 0)),
                ("Bougainvillea", plant(P_BOUGAIN)),
                ("Flowers", strewn(O_FLOWERS, 0, 0)),
                ("Moonflowers", plant(P_MOONFLOWER)),
                ("Moonflowers, tall", plant(P_MOONFLOWER + 1)),
                ("Desert rose", plant(P_DESERTROSE)),
                (
                    "Water lily",
                    Act::Thing {
                        o: O_PROP_SOFT,
                        style: 0,
                        res: P_WATERLILY as u8,
                        turn: false,
                        strew: true,
                        water: true,
                    },
                ),
                (
                    "Moon on the water",
                    Act::Thing {
                        o: O_PROP_SOFT,
                        style: 0,
                        res: P_MOONWATER as u8,
                        turn: false,
                        strew: false,
                        water: true,
                    },
                ),
                ("Red coral", prop(P_CORAL)),
                ("Violet coral", prop(P_CORAL + 1)),
                ("Orange coral", prop(P_CORAL + 2)),
                ("Giant clam", prop(P_CLAM)),
                ("Giant clam, open", prop(P_CLAM + 1)),
                ("Great conch", prop(P_CONCH)),
                // the Scarlet Parrot's (`bake/revue.rs`)
                ("Stage", prop(P_STAGE)),
                ("Stage with a curtain", prop(P_CURTAIN)),
                ("Painting: the red dancer", hung(P_REVUE)),
                ("Painting: the white fan", hung(P_REVUE + 1)),
                ("Painting: three in a row", hung(P_REVUE + 2)),
                ("Painting: the parrot", hung(P_REVUE + 3)),
                ("Painting: the veil", hung(P_REVUE2)),
                ("Painting: the low tide", hung(P_REVUE2 + 1)),
                ("Painting: the fourth bell", hung(P_REVUE2 + 2)),
                ("Painting: the ninth turn", hung(P_REVUE3)),
                ("Painting: the first rain", hung(P_REVUE3 + 1)),
                ("Painting: two friends", hung(P_REVUE3 + 2)),
                ("Dancing-floor", prop(P_DAIS)),
                ("Dancing-floor with a screen", stood(P_JALI)),
                ("Cushions", hung(P_BOLSTER)),
                ("Stone elephant", stood(P_STONE_ELEPHANT)),
                ("Stone dancer", stood(P_APSARA)),
                ("Stone dancer, turning", stood(P_APSARA + 1)),
                ("Turned pillar", stood(P_TURNED)),
                ("Moonstone floor", prop(P_MOON + 6)),
                ("Moonstone floor, the moon behind", stood(P_MOON + 7)),
                ("Moonstone floor, a willow behind", stood(P_MOON + 12)),
                ("White tree with lamps", stood(P_MOON + 8)),
                ("Silver dancer", stood(P_MOON + 9)),
                ("Star pool", stood(P_MOON + 10)),
                ("Swan harp", stood(P_MOON + 11)),
                ("Painting: the falling petals", hung(P_REVUE4)),
                ("Painting: the evening star", hung(P_REVUE4 + 1)),
                ("Painting: three upon the water", hung(P_REVUE4 + 2)),
                ("Painting: Mirewen", hung(P_REVUE4 + 3)),
                ("Painting: four upon the water", hung(P_REVUE4 + 4)),
                ("Empty pedestal", stood(P_EMPTY)),
                ("Stone dancer, with a lamp", stood(P_EMPTY + 1)),
                ("Stone lady, sitting", stood(P_EMPTY + 2)),
                ("Standing mirror", stood(P_EMPTY + 3)),
                ("Half-cut stone", stood(P_EMPTY + 4)),
                ("Somebody under a shawl", stood(P_EMPTY + 5)),
                ("Garland with lamps", stood(P_FEAST + 3)),
                ("Maypole", stood(P_FETE)),
                ("Corn-maiden", stood(P_FETE + 5)),
                ("Harvest table", stood(P_FETE + 6)),
                ("Heap of pumpkins", stood(P_FETE + 7)),
                ("Midwinter tree", stood(P_FETE + 8)),
                ("Snowman", stood(P_FETE + 9)),
                ("Gifts", stood(P_FETE + 10)),
                ("Rack of lanterns", stood(P_FETE + 11)),
                ("Pole of masks", stood(P_FETE + 14)),
                ("Basket of flowers", stood(P_FETE + 16)),
                ("Lamplighter's cart", stood(P_FETE + 18)),
                ("Medicine cart", stood(P_CURE)),
                ("Barrel with a tap", stood(P_CURE + 1)),
                ("Longship: bow", stood(P_NORSE + 0)),
                ("Longship: middle", stood(P_NORSE + 1)),
                ("Longship: mast", stood(P_NORSE + 2)),
                ("Longship: stern", stood(P_NORSE + 3)),
                ("Drying fish", stood(P_NORSE + 4)),
                ("Rune stone", stood(P_NORSE + 5)),
                ("Rune stone, a ship", stood(P_NORSE + 6)),
                ("Dragon post", stood(P_NORSE + 7)),
                ("Log fence, shields", stood(P_NORSE + 8)),
                ("Log fence", stood(P_NORSE + 9)),
                ("Whale's jaws", stood(P_NORSE + 10)),
                ("Fire-basket", stood(P_NORSE + 11)),
                ("Sledge of furs", stood(P_NORSE + 12)),
                ("Ship's ribs", stood(P_NORSE + 13)),
                ("Fishing nets", stood(P_NORSE + 14)),
                ("Snowy pine", stood(P_NORSE + 18)),
                ("Small snowy pine", stood(P_NORSE + 19)),
                ("Bare birch", stood(P_NORSE + 20)),
                ("Reindeer", stood(P_NORSE + 21)),
                ("Reindeer, lying", stood(P_NORSE + 22)),
                ("Walrus", stood(P_NORSE + 23)),
                ("Raven banner", stood(P_NORSE + 28)),
                ("High seat", stood(P_NORSE + 29)),
                ("Long fire", stood(P_NORSE + 30)),
                ("Feast table", stood(P_NORSE + 31)),
                ("Steam", hung(P_NORSE + 24)),
                ("Boiling pot", stood(P_SKAR)),
                ("Casks of oil", stood(P_SKAR + 1)),
                ("Harpoons", stood(P_SKAR + 2)),
                ("Whale: tail", stood(P_SKAR + 3)),
                ("Whale: middle", stood(P_SKAR + 4)),
                ("Whale: head", stood(P_SKAR + 5)),
                ("Small boat, turned over", stood(P_SKAR + 6)),
                ("Small boat", stood(P_SKAR + 7)),
                ("Tipping light", stood(P_SKAR + 8)),
                ("Bird rock", stood(P_SKAR + 9)),
                ("Puffins", hung(P_SKAR + 10)),
                ("Hoist", stood(P_SKAR + 11)),
                ("Sealskin in a frame", stood(P_SKAR + 12)),
                ("Standing stone, tall", stood(P_SKAR + 15)),
                ("Standing stone, small", stood(P_SKAR + 16)),
                ("Little howe", stood(P_SKAR + 17)),
                ("Stone doorway", stood(P_SKAR + 18)),
                ("Raven thorn", stood(P_SKAR + 19)),
                ("Skull on a pole", stood(P_SKAR + 20)),
                ("Light over gold", hung(P_SKAR + 21)),
                ("Ship's bed", stood(P_SKAR + 22)),
                ("Grave goods", stood(P_SKAR + 23)),
                ("Whale at sea", hung(P_SKAR + 24)),
                ("Puffin, by himself", stood(P_LOST)),
                ("Boat with nobody steering", hung(P_LOST + 1)),
                ("The boat that goes ahead", hung(P_LOST + 2)),
                ("Longship, by night", hung(P_LOST + 3)),
                ("Asleep on a mat, dark", stood(P_ABED + 4)),
                ("Asleep on a mat, brown", stood(P_ABED + 5)),
                ("Asleep on a mat, fair", stood(P_ABED + 6)),
                ("Asleep on a mat, grey", stood(P_ABED + 7)),
                ("The Roll, on a lectern", stood(P_ROLL)),
                ("Rack of mended spoons", stood(P_ROLL + 1)),
                ("Watch-lamp, out", stood(P_POST)),
                ("Pole with pennants", stood(P_RACE)),
                ("Table for bets", stood(P_RACE + 1)),
                ("Rack of clay orders", stood(P_CLAYMEN)),
                ("Thorn, dug under", stood(P_CLAYMEN + 1)),
                ("Thorn in flower", stood(P_CLAYMEN + 2)),
                ("Table for two potters", stood(P_CLAYMEN + 3)),
                ("Clay man with a hen", stood(P_CLAYMEN + 4)),
                ("Lotus Throne", stood(P_ISLE + 0)),
                ("The Emperor's desk", stood(P_ISLE + 1)),
                ("Pirates' flag", stood(P_ISLE + 2)),
                ("Lotus flag", stood(P_ISLE + 3)),
                ("Tally flag", stood(P_ISLE + 4)),
                ("Loot", stood(P_ISLE + 5)),
                ("Cannon", stood(P_ISLE + 6)),
                ("Water-clock", stood(P_ISLE + 7)),
                ("Lotuses", stood(P_ISLE + 8)),
                ("Shelf of ledgers", stood(P_ISLE + 9)),
                ("Hammock", stood(P_ISLE + 10)),
                ("Figurehead", stood(P_ISLE + 11)),
                ("Ship: stern", stood(P_ISLE + 12)),
                ("Ship: waist", stood(P_ISLE + 13)),
                ("Ship: bow", stood(P_ISLE + 14)),
                ("Ship: black mast", stood(P_ISLE + 15)),
                ("Ship: white mast", stood(P_ISLE + 16)),
                ("Heron", stood(P_ISLE + 17)),
                ("Giant's rib", stood(P_MARCH + 0)),
                ("Horned skull", stood(P_MARCH + 1)),
                ("Backbone", stood(P_MARCH + 2)),
                ("Clan totem", stood(P_MARCH + 3)),
                ("Axe rack", stood(P_MARCH + 4)),
                ("Hide on a frame", stood(P_MARCH + 5)),
                ("The lifting stone", stood(P_MARCH + 6)),
                ("War drum", stood(P_MARCH + 7)),
                ("Cage", stood(P_MARCH + 8)),
                ("Man of clay", stood(P_MARCH + 9)),
                ("Broken men of clay", stood(P_MARCH + 10)),
                ("Clay hands, drying", stood(P_MARCH + 11)),
                ("Giants' blocks", stood(P_MARCH + 12)),
                ("Sunken stone face", stood(P_MARCH + 13)),
                ("Fire on three legs", stood(P_MARCH + 14)),
                ("Clan banner", stood(P_MARCH + 15)),
                ("Roast on a spit", stood(P_MARCH + 16)),
                ("Wall of stakes", stood(P_MARCH + 17)),
                ("Log bench", stood(P_MARCH + 18)),
                ("Steps for giants", stood(P_MARCH + 19)),
                ("Watch-lamp, lit", stood(P_POST + 1)),
                ("Sack, full", stood(P_NIGHT)),
                ("Dark lantern and rope", stood(P_NIGHT + 1)),
                ("Cauldron", stood(P_WITCH)),
                ("Skull post", stood(P_WITCH + 1)),
                ("Herbs drying", stood(P_WITCH + 2)),
                ("Great toadstools", stood(P_WITCH + 3)),
                ("Fairy ring", hung(P_WITCH + 4)),
                ("Witch's broom", stood(P_WITCH + 5)),
                ("Witch's mortar", stood(P_WITCH + 6)),
                ("Owl on a stump", stood(P_WITCH + 7)),
                ("Shelf of jars", stood(P_WITCH + 8)),
                ("Tree of charms", stood(P_WITCH + 9)),
                ("Great nest", stood(P_WITCH + 10)),
                ("Nest with a lit egg", stood(P_WITCH + 13)),
                ("Eggshell, as big as a barrel", stood(P_WITCH + 14)),
                ("Spice, a little", hung(P_ERG + 6)),
                ("Spice, a bed of it", hung(P_ERG + 7)),
                ("Spices for sale", stood(P_ERG + 8)),
                ("Black tent", stood(P_ERG + 9)),
                ("Blue tent", stood(P_ERG + 10)),
                ("Lightning glass", stood(P_ERG + 11)),
                ("Glass spire", stood(P_ERG + 12)),
                ("Great drum", stood(P_ERG + 13)),
                ("Blocks of salt", stood(P_ERG + 14)),
                ("Pillar of salt", stood(P_ERG + 15)),
                ("Rock-cut hall", stood(P_ERG + 16)),
                ("Stone worm", stood(P_ERG + 17)),
                ("Worm's tooth", stood(P_ERG + 18)),
                ("Rugs on a line", stood(P_ERG + 19)),
                ("Dyed cloth", stood(P_ERG + 20)),
                ("Jars under an awning", stood(P_ERG + 21)),
                ("Spice still", stood(P_ERG + 22)),
                ("Sphinx", stood(P_ERG + 23)),
                ("Obelisk", stood(P_ERG + 24)),
                ("Great scales", stood(P_ERG + 25)),
                ("Money-changer's table", stood(P_ERG + 26)),
                ("Bales and chests", stood(P_ERG + 27)),
                ("Empty stall", stood(P_ERG + 28)),
                ("Mat and bowl", hung(P_ERG + 29)),
                ("Board of debts", stood(P_ERG + 30)),
                ("Elven table", stood(P_ERG + 31)),
                ("Worm, rearing", stood(P_ERG + 2)),
                ("Starfish", plant(P_STARFISH)),
                (
                    "Whale's ribs",
                    Act::Thing {
                        o: O_PROP_SOFT,
                        style: 0,
                        res: P_WHALERIB as u8,
                        turn: true,
                        strew: false,
                        water: false,
                    },
                ),
                (
                    "Whale's ribs, great",
                    Act::Thing {
                        o: O_PROP_SOFT,
                        style: 0,
                        res: (P_WHALERIB + 1) as u8,
                        turn: true,
                        strew: false,
                        water: false,
                    },
                ),
                (
                    "Whale's ribs, broken",
                    Act::Thing {
                        o: O_PROP_SOFT,
                        style: 0,
                        res: (P_WHALERIB + 2) as u8,
                        turn: true,
                        strew: false,
                        water: false,
                    },
                ),
                ("Whale's skull", prop(P_WHALESKULL)),
                ("Whale's tail bones", plant(P_WHALETAIL)),
                (
                    "Whale of light",
                    Act::Thing {
                        o: O_PROP_SOFT,
                        style: 0,
                        res: P_LIGHTWHALE as u8,
                        turn: true,
                        strew: false,
                        water: true,
                    },
                ),
                ("Tree of glass", prop(P_GLASSTREE)),
                ("Glass spire", prop(P_SPIRE)),
                ("Glass spire, rose", prop(P_SPIRE + 1)),
                ("Glass spire, amber", prop(P_SPIRE + 2)),
                ("Fern", plant(P_FERN)),
                ("Mushrooms", strewn(O_MUSHROOM, 0, 0)),
                ("Boulder", strewn(O_BOULDER, 0, 0)),
                ("Standing stone", prop(P_MENHIR)),
                ("Bones", strewn(O_BONES, 0, 0)),
                ("The great tree", styled(O_BIGTREE, 0)),
                ("Golden great tree", styled(O_BIGTREE, GOLDEN)),
                ("Wheat", strewn(O_CROP, CROP_WHEAT, 0)),
                ("Barley", strewn(O_CROP, CROP_BARLEY, 0)),
                ("Maize", strewn(O_CROP, CROP_MAIZE, 0)),
                ("Rice", strewn(O_CROP, CROP_RICE, 0)),
                ("Flax", strewn(O_CROP, CROP_FLAX, 0)),
                ("Cabbage field", strewn(O_CROP, CROP_CABBAGE, 0)),
                ("Sugar cane", strewn(O_CROP, CROP_CANE, 0)),
                ("Vines", strewn(O_VINE, 0, 0)),
            ],
        );
        add(
            "Houses",
            HOUSE_STYLES
                .iter()
                .map(|&(s, n)| (n, Act::House(s)))
                .collect(),
        );
        add(
            "Quarters",
            QUARTERS
                .iter()
                .enumerate()
                .map(|(k, q)| (q.0, Act::Quarter(k)))
                .collect(),
        );
        add(
            "Alter",
            vec![
                ("A storey more", Act::Storey(true)),
                ("A storey less", Act::Storey(false)),
                ("Door", Act::Door),
                (
                    "Inner wall",
                    Act::Line {
                        o: O_PARTWALL,
                        style: 0,
                    },
                ),
                (
                    "Archway",
                    Act::Line {
                        o: O_ARCH,
                        style: 0,
                    },
                ),
                ("Furnish as a home", Act::Furnish(R_HOME)),
                ("Furnish as a flat", Act::Furnish(R_FLAT)),
                ("Furnish as lodgings", Act::Furnish(R_LODGE)),
                ("Furnish as a store", Act::Furnish(R_STORE)),
                ("Furnish as a tavern", Act::Furnish(R_TAVERN)),
                ("Furnish as a smithy", Act::Furnish(R_SMITHY)),
                ("Furnish as a chapel", Act::Furnish(R_CHAPEL)),
                ("Furnish as a library", Act::Furnish(R_LIBRARY)),
                ("Furnish as a crypt", Act::Furnish(R_CRYPT)),
                ("Furnish as barracks", Act::Furnish(R_BARRACKS)),
                ("Furnish as a great hall", Act::Furnish(R_GREATHALL)),
                ("Furnish as an alchemist's", Act::Furnish(R_ALCHEMIST)),
                ("Furnish as baths", Act::Furnish(R_BATHS)),
                ("Empty the rooms", Act::Furnish(0)),
                ("Pull down", Act::Raze),
            ],
        );
        add(
            "Shops",
            vec![
                ("Smithy", Act::Shop(V_SMITH)),
                ("General store", Act::Shop(V_PROV)),
                ("Mage's shop", Act::Shop(V_MAGE)),
                ("Healer", Act::Shop(V_HEALER)),
                ("Alchemist", Act::Shop(V_ALCHEMIST)),
                ("Bank", Act::Shop(V_BANKER)),
                ("Pub", Act::Shop(V_BARKEEP)),
                ("Library", Act::Shop(V_LIBRARIAN)),
                ("Stable", Act::Shop(V_STABLE)),
            ],
        );
        let wall = |style| Act::Line { o: O_WALL, style };
        add(
            "Walls",
            vec![
                ("Castle wall", wall(WALL_CASTLE)),
                ("Castle tower", wall(WALL_TOWER)),
                ("Fort wall", wall(WALL_FORT)),
                ("Fort bastion", wall(WALL_BASTION)),
                ("Mud wall", wall(WALL_MUDWALL)),
                ("Mud tower", wall(WALL_MUDTOWER)),
                ("Roman wall", wall(WALL_ROMWALL)),
                ("Roman tower", wall(WALL_ROMTOWER)),
                ("Arches", wall(WALL_ARENA)),
                ("Aqueduct", wall(WALL_AQUEDUCT)),
                ("Great Wall", wall(WALL_GREATWALL)),
                ("Great Wall tower", wall(WALL_GREATTOWER)),
                ("Old ruin", wall(WALL_DROWNED)),
                ("Fallen ruin", wall(WALL_DROWNED_LOW)),
                ("Gate", Act::Door),
                (
                    "Fence",
                    Act::Line {
                        o: O_FENCE,
                        style: 0,
                    },
                ),
                (
                    "Rail fence",
                    Act::Line {
                        o: O_FENCE,
                        style: 1,
                    },
                ),
                (
                    "Hedge",
                    Act::Line {
                        o: O_FENCE,
                        style: HEDGE,
                    },
                ),
                (
                    "Sandbags",
                    Act::Line {
                        o: O_SANDBAG,
                        style: 0,
                    },
                ),
            ],
        );
        add(
            "Furniture",
            [
                ("Bed", O_BED),
                ("Canopy bed", O_BIGBED),
                ("Cradle", O_CRADLE),
                ("Table", O_TABLE),
                ("Long table", O_LONGTABLE),
                ("Worktable", O_WORKTABLE),
                ("Desk", O_DESK),
                ("Chair", O_CHAIR),
                ("Stool", O_STOOL),
                ("Wing chair", O_ARMCHAIR),
                ("Bench", O_BENCH),
                ("Throne", O_THRONE),
                ("Bookshelf", O_SHELF),
                ("Wardrobe", O_WARDROBE),
                ("Dresser", O_DRESSER),
                ("Cupboard", O_CUPBOARD),
                ("Chest", O_CHEST),
                ("Hearth", O_HEARTH),
                ("Great fireplace", O_FIREPLACE),
                ("Range", O_STOVE),
                ("Cauldron", O_CAULDRON),
                ("Washstand", O_WASHSTAND),
                ("Tub", O_TUB),
                ("Loom", O_LOOM),
                ("Spinning wheel", O_SPINWHEEL),
                ("Folding screen", O_SCREEN),
                ("Clock", O_CLOCK),
                ("Coffin", O_COFFIN),
                ("Candle-stand", O_CANDLES),
                ("Plant", O_PLANT),
                ("Jars", O_JARS),
                ("Drying herbs", O_HERBS),
                ("Barrel", O_BARREL),
                ("Crate", O_CRATE),
                ("Sacks", O_SACKS),
                ("Weapon rack", O_RACK),
                ("Suit of armour", O_ARMOUR),
                ("Armillary sphere", O_ORRERY),
                ("Board of Lines", O_GAMEBOARD),
                ("Bearskin", O_BEARRUG),
                ("Wolf pelt", O_PELT),
                ("Picture of a ship", O_PAINT_SHIP),
                ("Picture of mountains", O_PAINT_LAND),
                ("Portrait", O_PAINT_FACE),
                ("Still life", O_PAINT_STILL),
                ("Tapestry", O_TAPESTRY),
                ("Tiger's head", O_TIGERHEAD),
                ("Antlers", O_ANTLERS),
            ]
            .iter()
            .map(|&(n, o)| (n, thing(o)))
            .collect(),
        );
        const RUGS: [&str; 18] = [
            "Northern rug",
            "Northern rug, second",
            "Northern rug, third",
            "Roman rug",
            "Roman rug, second",
            "Roman rug, third",
            "Chinese rug",
            "Chinese rug, second",
            "Chinese rug, third",
            "Desert rug",
            "Desert rug, second",
            "Desert rug, third",
            "Velaquara rug",
            "Velaquara rug, second",
            "Velaquara rug, third",
            "Elven rug",
            "Elven rug, second",
            "Elven rug, third",
        ];
        add(
            "Furniture",
            RUGS.iter()
                .enumerate()
                .map(|(k, n)| (*n, Act::Rug(k as u8)))
                .collect(),
        );
        add(
            "Town",
            vec![
                ("Street lamp", styled(O_LAMP, 0)),
                ("Red lantern", prop(P_LANTERN)),
                ("Twin iron lamp", prop(P_VLAMP)),
                ("Northern lamp", prop(P_LAMP)),
                ("Elven lantern", prop(P_ELFLAMP)),
                (
                    "Moonstone arch",
                    Act::Thing {
                        o: O_PROP_SOFT,
                        style: 0,
                        res: P_MOONARCH as u8,
                        turn: true,
                        strew: false,
                        water: false,
                    },
                ),
                ("Swan lady", prop(P_SWANLADY)),
                ("Star mosaic", plant(P_STARMOSAIC)),
                ("Moon mosaic", plant(P_MOONMOSAIC)),
                ("Star-machine", prop(P_STARWHEEL)),
                ("Camp fire", styled(O_FIRE, 0)),
                ("Well", styled(O_WELL, 0)),
                ("Fountain", styled(O_FOUNTAIN, 0)),
                ("Statue", styled(O_STATUE, 0)),
                ("Dwarf king", styled(O_STATUE, 1)),
                ("Stone lion", styled(O_STATUE, 2)),
                ("Marble column", styled(O_PILLAR, 2)),
                ("Great pillar", styled(O_PILLAR, 0)),
                ("Broken pillar", styled(O_PILLAR, 1)),
                ("Ankh shrine", styled(O_ANKH, 0)),
                ("Signpost", Act::Sign),
                ("Herb stall", styled(O_STALL, 0)),
                ("Bread stall", styled(O_STALL, 1)),
                ("Fish stall", styled(O_STALL, 2)),
                ("Cloth stall", styled(O_STALL, 3)),
                ("Ale stall", styled(O_STALL, 4)),
                ("Physic stall", styled(O_STALL, 5)),
                ("Cart", thing(O_CART)),
                ("Café table, red", styled(O_CAFE, 0)),
                ("Café table, teal", styled(O_CAFE, 1)),
                ("Café table, blue", styled(O_CAFE, 2)),
                ("Agave urn", styled(O_URN, 0)),
                ("Kiosk", styled(O_KIOSK, 0)),
                ("Bandstand", styled(O_BANDSTAND, 0)),
                ("Lighthouse", styled(O_LIGHTHOUSE, 0)),
                ("Red flag", styled(O_FLAGPOLE, 0)),
                ("Garden bench", thing(O_BENCH)),
                ("Roses", thing(O_ROSES)),
                ("Cabbages", strewn(O_CABBAGES, 0, 0)),
                ("Pumpkins", strewn(O_PUMPKINS, 0, 0)),
                ("Beehive", styled(O_BEEHIVE, 0)),
                ("Woodpile", thing(O_WOODPILE)),
                ("Anvil", styled(O_ANVIL, 0)),
                ("Forge", styled(O_FORGE, 0)),
                ("Tent", styled(O_TENT, 0)),
                ("Gravestone", strewn(O_GRAVE, 0, 0)),
                ("Skulls", styled(O_SKULLS, 0)),
                ("Heap of gold", styled(O_HOARD, 0)),
                ("Monolith", styled(O_RUIN, 0)),
                ("Drowned door", styled(O_RUIN, 1)),
                ("Violet crystal", styled(O_CRYSTAL, 0)),
                ("Blue crystal", styled(O_CRYSTAL, 1)),
                ("Boat", afloat(O_BOAT, 0)),
                ("Boat, across", afloat(O_BOAT, 0x10)),
                ("Dugout", afloat(O_BOAT, 4)),
                ("Swan ship", afloat(O_SHIP, 0)),
                ("Water wheel", afloat(O_WHEEL, 0)),
                ("Name this place", Act::Name),
            ],
        );
        let cap_first = |s: &str| {
            let s = s
                .trim_start_matches("the ")
                .trim_start_matches("an ")
                .trim_start_matches("a ");
            cap(s)
        };
        const TRADES: [(usize, &str); 20] = [
            (V_FOLK, "Townsfolk"),
            (V_GUARD, "Guard"),
            (V_SMITH, "Blacksmith"),
            (V_PROV, "Provisioner"),
            (V_MAGE, "Mage"),
            (V_HEALER, "Healer"),
            (V_ALCHEMIST, "Alchemist"),
            (V_BANKER, "Banker"),
            (V_BARKEEP, "Barkeep"),
            (V_MINSTREL, "Minstrel"),
            (V_LIBRARIAN, "Librarian"),
            (V_STABLE, "Stablemaster"),
            (V_STALL, "Stallkeeper"),
            (V_VILLAGER, "Villager"),
            (V_ELF, "Elf"),
            (V_LORD, "Lord"),
            (V_RAJA, "Raja"),
            (V_THANE, "Dwarf thane"),
            (V_MONK, "Monk"),
            (V_CELLARER, "Cellarer"),
        ];
        add(
            "China",
            vec![
                ("Willow", china(1, bake::china::C_WILLOW, true, false)),
                (
                    "Willow, old",
                    china(1, bake::china::C_WILLOW + 1, true, false),
                ),
                (
                    "Cloud pine",
                    china(1, bake::china::C_CLOUDPINE, true, false),
                ),
                ("Maple", china(1, bake::china::C_MAPLE, true, false)),
                ("Lotus", china(1, bake::china::C_LOTUS, false, true)),
                (
                    "Scholar's rock",
                    china(1, bake::china::C_SCHOLAR, true, false),
                ),
                ("Tea row", china(1, bake::china::C_TEA, true, false)),
                (
                    "Paddy, flooded",
                    china(1, bake::china::C_PADDY, false, false),
                ),
                (
                    "Paddy, green",
                    china(1, bake::china::C_PADDY + 1, false, false),
                ),
                (
                    "Paddy, ripe",
                    china(1, bake::china::C_PADDY + 2, false, false),
                ),
                (
                    "Crated porcelain",
                    china(1, bake::china::C_PORCELAIN, true, false),
                ),
                ("Great vase", china(1, bake::china::C_VASE, true, false)),
                ("Silks, red", china(1, bake::china::C_SILK, true, false)),
                (
                    "Silks, blue",
                    china(1, bake::china::C_SILK + 1, true, false),
                ),
                ("Bronze ding", china(1, bake::china::C_DING, true, false)),
                ("Temple bell", china(1, bake::china::C_BELL, true, false)),
                ("Great drum", china(1, bake::china::C_DRUM, true, false)),
                (
                    "Terracotta warrior",
                    china(1, bake::china::C_WARRIOR, true, false),
                ),
                (
                    "Tortoise stele",
                    china(1, bake::china::C_STELE, true, false),
                ),
                ("Sampan", china(1, bake::china::C_SAMPAN, false, true)),
                ("Water wheel", china(1, bake::china::C_WHEEL, true, false)),
                (
                    "Stone railing",
                    china(1, bake::china::C_RAILING, false, false),
                ),
                (
                    "String of lanterns",
                    china(1, bake::china::C_LANTERNS, false, false),
                ),
                ("Sedan chair", china(1, bake::china::C_SEDAN, true, false)),
                (
                    "Water buffalo",
                    china(1, bake::china::C_BUFFALO, true, false),
                ),
                ("Silk stall", china(1, bake::china::C_STALL, true, false)),
                (
                    "Fruit stall",
                    china(1, bake::china::C_STALL + 1, true, false),
                ),
                ("Tall banner", china(1, bake::china::C_BANNER, true, false)),
                ("Laden camel", china(1, bake::china::C_CAMEL, true, false)),
                (
                    "Stone lantern",
                    china(1, bake::china::C_STONELAMP, true, false),
                ),
                ("Moon gate", china(1, bake::china::C_MOONGATE, false, false)),
                (
                    "Barricade",
                    china(1, bake::china::C_BARRICADE, false, false),
                ),
                (
                    "Relief stall",
                    china(1, bake::china::C_RELIEF, false, false),
                ),
                ("Junk", china(2, bake::china::G_JUNK, true, true)),
                (
                    "Ship of Velaquara",
                    china(2, bake::china::G_CARRACK, true, true),
                ),
                (
                    "Memorial arch",
                    china(2, bake::china::G_PAIFANG, false, false),
                ),
                ("Dragon kiln", china(2, bake::china::G_KILN, true, false)),
                (
                    "Garden pavilion",
                    china(2, bake::china::G_PAVILION, false, false),
                ),
                ("Great Buddha", china(2, bake::china::G_BUDDHA, true, false)),
            ],
        );
        add(
            "Rome",
            vec![
                ("Amphorae", china(3, bake::warm::W_AMPHORAE, true, false)),
                (
                    "Cook-shop counter",
                    china(3, bake::warm::W_THERMO, true, false),
                ),
                (
                    "Roman stall, bread",
                    china(3, bake::warm::W_ROMSTALL, true, false),
                ),
                (
                    "Roman stall, fish",
                    china(3, bake::warm::W_ROMSTALL + 1, true, false),
                ),
                ("Legion's eagle", china(3, bake::warm::W_EAGLE, true, false)),
                ("Olive press", china(3, bake::warm::W_PRESS, true, false)),
                (
                    "Treading vat",
                    china(3, bake::warm::W_TREADING, true, false),
                ),
                ("Fallen columns", china(3, bake::warm::W_RUIN, true, false)),
                ("Litter", china(3, bake::warm::W_LITTER, true, false)),
                ("Altar", china(3, bake::warm::W_ALTAR, true, false)),
                ("Grain sacks", china(3, bake::warm::W_MODIUS, true, false)),
                ("Herm", china(3, bake::warm::W_HERM, true, false)),
                ("Sundial", china(3, bake::warm::W_SUNDIAL, true, false)),
                (
                    "Triumphal arch",
                    china(3, bake::warm::WG_ARCH, false, false),
                ),
                ("Obelisk", china(3, bake::warm::WG_OBELISK, true, false)),
                ("Lighthouse", china(3, bake::warm::WG_PHAROS, true, false)),
                ("Harbour crane", china(3, bake::warm::WG_CRANE, true, false)),
                ("Roman ship", china(3, bake::warm::WG_CORBITA, true, true)),
            ],
        );
        {
            use bake::wilds::*;
            let g = crate::world::nyanza::GREAT_WILD as usize;
            add(
                "Nyanza",
                vec![
                    ("Wall of stones", wild(V_STONES, true, false)),
                    ("Soapstone bird", wild(V_BIRD, true, false)),
                    ("Tower, no door", wild(g + VG_TOWER, true, false)),
                    ("Baobab", wild(g + VG_BAOBAB, true, false)),
                    ("Thorn tree", wild(g + VG_ACACIA, true, false)),
                    ("Rib of a giant", wild(g + VG_RIB, true, false)),
                    ("Rib, the other way", wild(g + VG_RIB2, true, false)),
                    ("Skull as big as a house", wild(g + VG_JAW, true, false)),
                    ("One who sits", wild(g + VG_SITTER, true, false)),
                    ("The kiln", wild(g + VG_KILN, true, false)),
                    ("Small thorn tree", wild(g + VG_ACACIA + 1, true, false)),
                    ("Granary", wild(V_GRANARY, true, false)),
                    ("Baskets", wild(V_BASKETS, true, false)),
                    ("Clay pots", wild(V_POTS, true, false)),
                    ("Loom", wild(V_LOOM, true, false)),
                    ("Mask on a post", wild(V_MASK, true, false)),
                    ("Fish on a mat", wild(V_FISHMAT, false, false)),
                    ("Dugout", wild(V_DUGOUT, true, true)),
                    ("Termites' tower", wild(V_TERMITES, true, false)),
                    ("Aloe", wild(V_ALOE, true, false)),
                    ("Thorn bush", wild(V_THORNS, true, false)),
                    ("Tall grass", wild(V_TALLGRASS, false, false)),
                    ("Reeds", wild(V_REEDS, false, true)),
                    ("Papyrus", wild(V_PAPYRUS, true, true)),
                    ("Water lilies", wild(V_LILIES, false, true)),
                ],
            );
        }
        add(
            "South & desert",
            vec![
                ("Spice heaps", china(3, bake::warm::W_SPICES, true, false)),
                ("Dyed cloth", china(3, bake::warm::W_DYED, true, false)),
                ("Garlands", china(3, bake::warm::W_GARLANDS, true, false)),
                ("Resting cow", china(3, bake::warm::W_ZEBU, true, false)),
                (
                    "Cobra in a basket",
                    china(3, bake::warm::W_COBRA, true, false),
                ),
                (
                    "Brass lamp-tree",
                    china(3, bake::warm::W_LAMPTREE, true, false),
                ),
                ("Leaf parasol", china(3, bake::warm::W_PARASOL, true, false)),
                ("River boat", china(3, bake::warm::W_RIVERBOAT, true, true)),
                ("Brassware", china(3, bake::warm::W_BRASS, true, false)),
                ("Banyan", china(3, bake::warm::WG_BANYAN, true, false)),
                ("Rugs", china(3, bake::warm::W_RUGS, true, false)),
                ("Censer", china(3, bake::warm::W_CENSER, true, false)),
                (
                    "Frankincense tree",
                    china(3, bake::warm::W_OLIBANUM, true, false),
                ),
                ("Water jars", china(3, bake::warm::W_WATERJARS, true, false)),
                ("Falcon", china(3, bake::warm::W_FALCON, true, false)),
                ("Coffee fire", china(3, bake::warm::W_COFFEE, true, false)),
                ("Camel saddle", china(3, bake::warm::W_SADDLE, true, false)),
                (
                    "Dates and melons",
                    china(3, bake::warm::W_DATES, true, false),
                ),
                ("Black tent", china(3, bake::warm::WG_TENT, false, false)),
                (
                    "Street awning",
                    china(3, bake::warm::WG_AWNING, false, false),
                ),
            ],
        );
        add(
            "Folk",
            TRADES.iter().map(|&(v, n)| (n, Act::Folk(v))).collect(),
        );
        let beasts: Vec<(String, Act)> = MONS
            .iter()
            .enumerate()
            .map(|(k, m)| (cap_first(m.name), Act::Beast(k)))
            .collect();
        add(
            "Great works",
            (bake::towns::TOWN_NAMES.iter().enumerate())
                .map(|(k, n)| (*n, china(3, bake::towns::T_TOWNS + k, true, false)))
                .collect(),
        );
        add(
            "Beasts",
            beasts.iter().map(|(n, a)| (n.as_str(), *a)).collect(),
        );
        v
    })
}

/// How an act is laid down: strokes of the brush, a line, a rectangle, or
/// one at a time where the finger is lifted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Brush,
    Line,
    Rect,
    One,
}
impl Act {
    pub fn way(&self) -> Way {
        match self {
            Act::Ground(_) | Act::Level(_) | Act::Flat | Act::Slope => Way::Brush,
            Act::Thing { strew: true, .. } => Way::Brush,
            Act::Line { .. } => Way::Line,
            Act::House(_) | Act::Rug(_) | Act::Quarter(_) => Way::Rect,
            _ => Way::One,
        }
    }
    fn turns(&self) -> bool {
        matches!(self, Act::Thing { turn: true, .. })
    }
}

pub fn catalog_json() -> String {
    let mut s = String::from("[");
    for (k, t) in catalog().iter().enumerate() {
        if k > 0 {
            s.push(',');
        }
        // (folk and beasts have no picture of their own to hand)
        let pic = !matches!(t.act, Act::Folk(_) | Act::Beast(_));
        s.push_str(&format!(
            "{{\"cat\":{},\"id\":{},\"name\":{},\"way\":{},\"turn\":{},\"pic\":{}}}",
            esc(t.cat),
            // (what the plan and the quests call folk and beasts)
            match t.act {
                Act::Folk(v) => v.to_string(),
                Act::Beast(m) => esc(MONS[m].id),
                _ => "null".into(),
            },
            esc(&t.name),
            t.act.way() as u8,
            t.act.turns(),
            pic
        ));
    }
    s.push(']');
    s
}

/// Every item there is, for a quest to ask for or give: `[[id, name, has a price], ...]`.
pub fn items_json() -> String {
    let v: Vec<String> = (ITEMS.iter())
        .map(|d| format!("[{},{},{}]", esc(d.id), esc(d.name), d.price > 0))
        .collect();
    format!("[{}]", v.join(","))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tool {
    /// look about: drag the view
    #[default]
    Look,
    /// build with what is chosen
    Item,
    Erase,
    /// take up what is touched as the thing to build with
    Pick,
    Copy,
    Paste,
    /// take a thing, or someone, elsewhere
    Move,
    /// show a place, for a quest or someone's day
    Spot,
}
const TOOLS: [(Tool, &str); 8] = [
    (Tool::Spot, "spot"),
    (Tool::Move, "move"),
    (Tool::Look, "look"),
    (Tool::Item, "item"),
    (Tool::Erase, "erase"),
    (Tool::Pick, "pick"),
    (Tool::Copy, "copy"),
    (Tool::Paste, "paste"),
];

/// What is chosen to build with: a thing in the catalogue, or a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chosen {
    Item(usize),
    Art(u8),
}
impl Default for Chosen {
    fn default() -> Self {
        Chosen::Item(0)
    }
}

/// A finger or the mouse at work: where it began and is, in tiles.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drag {
    pub from: (i32, i32),
    pub at: (i32, i32),
    pub moved: bool,
    /// where it was on the screen, for looking about
    pub(crate) scr: (f32, f32),
}

mod gift;
mod ledger;
pub(super) use ledger::walls_of;

/// The part of a plan that is not tiles nor houses' own.
#[derive(Clone, Debug, Default, PartialEq)]
struct Meta {
    /// the houses changed, by their place in `Map::buildings`
    houses: BTreeSet<usize>,
    razed: Vec<Rect>,
    folk: Vec<PlanFolk>,
    gone: Vec<PlanFolk>,
    signs: Vec<(i32, i32, String)>,
    places: Vec<(i32, i32, String)>,
    quests: Vec<PlanQuest>,
    trade: crate::economy::Changes,
}

/// One change, to be undone: each tile before and after, and whether the
/// plan had it before; the houses, rugs and the rest if they changed.
struct Step {
    cells: Vec<(usize, Cell, Cell, bool)>,
    houses: Vec<(usize, Option<Building>, Option<Building>)>,
    rugs: Option<(Vec<Rug>, Vec<Rug>)>,
    meta: Option<(Meta, Meta)>,
}

/// A piece of the world copied, its corner at (0, 0).
#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub w: i32,
    pub h: i32,
    pub cells: Vec<Option<Cell>>,
    houses: Vec<PlanHouse>,
    folk: Vec<PlanFolk>,
    lv: u8,
}

pub struct Studio {
    pub on: bool,
    /// where the player waits meanwhile: tile and storey
    pub back: Option<(f32, f32, u8)>,
    pub tool: Tool,
    pub chosen: Chosen,
    /// facing the other way
    pub turned: bool,
    /// the brush's reach in tiles, 1 to 5
    pub size: i32,
    /// of a hundred tiles, how many are strewn
    pub dens: i32,
    /// paint a whole rectangle instead of a stroke
    pub area: bool,
    pub roofs: bool,
    /// work by the hour's own light, not noon's
    pub dusk: bool,
    /// for a new house: storeys above the ground, and what it is furnished as
    pub up: usize,
    pub kind: u8,
    /// the walls of a new shop
    pub shop: u8,
    /// how many of a beast are set down: 1 the one, more a den of them
    pub den: usize,
    /// the storey looked at
    pub fl: u8,
    pub drag: Option<Drag>,
    pub hover: Option<(i32, i32)>,
    /// how much of the screen the panel covers: above, below, at the left
    cover: (f32, f32, f32),
    /// tiles as they were before the stroke under way, and if it was in
    /// the plan
    log: BTreeMap<usize, (Cell, bool)>,
    /// tiles this stroke has done
    done: HashSet<(i32, i32)>,
    flat: Option<u8>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    tiles: BTreeMap<usize, Cell>,
    meta: Meta,
    /// the player's own pictures; and every one, the world's too
    my_art: Vec<PlanArt>,
    pub arts: Vec<PlanArt>,
    pub art_id: Option<u32>,
    pub art_stale: bool,
    /// where their frames lie in the atlas, and the light they give
    pub art_at: Vec<Vec<(u32, u32)>>,
    pub art_glow: Vec<Option<u32>>,
    /// goes up when a picture is drawn or thrown away
    art_n: u32,
    /// the dens set down, in the order of their spawners, which come after
    /// the `wild` ones the land has of its own
    lairs: Vec<PlanFolk>,
    wild: usize,
    /// the plan that came with the world
    base: Plan,
    signs: Vec<(i32, i32, &'static str)>,
    /// how many places the map had names for of its own
    pois: usize,
    /// how many houses the land had of its own, before any plan
    made: usize,
    /// how many houses there were before this player's plan
    old: usize,
    /// folk set down, by the plan's word for them; and those sent away
    set_down: Vec<(PlanFolk, u32)>,
    sent: Vec<u32>,
    pub clip: Option<Clip>,
    /// a question for the host to put: what for, where, and what it says now
    ask: Option<(&'static str, i32, i32, String)>,
    note: String,
    note_n: u32,
    /// goes up with every change to the plan, for the host to keep it
    saved: u32,
    pub thumb: Canvas,
}

impl Default for Studio {
    fn default() -> Self {
        Studio {
            on: false,
            back: None,
            tool: Tool::Look,
            chosen: Chosen::default(),
            turned: false,
            size: 1,
            dens: 60,
            area: false,
            roofs: true,
            dusk: false,
            up: 0,
            kind: R_HOME,
            shop: 1,
            den: 1,
            fl: 0,
            drag: None,
            hover: None,
            cover: (0.0, 0.0, 0.0),
            log: BTreeMap::new(),
            done: HashSet::new(),
            flat: None,
            undo: vec![],
            redo: vec![],
            tiles: BTreeMap::new(),
            meta: Meta::default(),
            my_art: vec![],
            arts: vec![],
            art_id: None,
            art_stale: false,
            art_at: vec![],
            art_glow: vec![],
            art_n: 0,
            lairs: vec![],
            wild: 0,
            base: Plan::default(),
            signs: vec![],
            pois: 0,
            made: 0,
            old: 0,
            set_down: vec![],
            sent: vec![],
            clip: None,
            ask: None,
            note: String::new(),
            note_n: 0,
            saved: 0,
            thumb: Canvas::default(),
        }
    }
}

impl Studio {
    /// Working by noon's light?
    pub fn bright(&self) -> bool {
        self.on && !self.dusk
    }
    pub fn sign_at(&self, x: i32, y: i32) -> Option<&'static str> {
        self.signs
            .iter()
            .find(|s| (s.0, s.1) == (x, y))
            .map(|s| s.2)
    }
    pub fn den_list(&self) -> impl Iterator<Item = &PlanFolk> {
        self.lairs.iter()
    }
    pub fn den_spawners<'a>(&self, g: &'a Game) -> impl Iterator<Item = &'a Spawner> {
        g.spawners[self.wild.min(g.spawners.len())..].iter()
    }
    pub fn act(&self) -> Option<Act> {
        match self.chosen {
            Chosen::Item(k) => catalog().get(k).map(|t| t.act),
            Chosen::Art(id) => {
                let a = self.arts.iter().find(|a| a.id == id)?;
                Some(Act::Thing {
                    o: if a.kind == ART_SOLID {
                        O_ART
                    } else {
                        O_ART_SOFT
                    },
                    style: 0,
                    res: id,
                    turn: true,
                    // (what lies on the ground or is walked through can be
                    // painted: a mosaic, a path)
                    strew: a.kind != ART_SOLID,
                    water: false,
                })
            }
        }
    }
    /// The way what is being done is laid down, with the area switch.
    pub fn way(&self) -> Way {
        match self.tool {
            Tool::Item => match self.act().map(|a| a.way()) {
                Some(Way::Brush) if self.area => Way::Rect,
                Some(w) => w,
                None => Way::One,
            },
            Tool::Erase if self.area => Way::Rect,
            Tool::Erase => Way::Brush,
            Tool::Copy => Way::Rect,
            _ => Way::One,
        }
    }
    /// The tiles the brush covers about (x, y).
    pub fn brush(&self, x: i32, y: i32) -> Vec<(i32, i32)> {
        let r = self.size - 1;
        let mut v = vec![];
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r + 1 && inb(x + dx, y + dy) {
                    v.push((x + dx, y + dy));
                }
            }
        }
        v
    }
}

thread_local! {
    /// the plans to lay over each world made: the game's own, the player's
    static PLANS: RefCell<[Plan; 2]> = RefCell::default();
}
/// Take a plan's text for the worlds made from now on; says what could not
/// be read.
pub fn hand_plan(text: &str, mine: bool) -> String {
    let (p, bad) = Plan::parse(text);
    PLANS.with(|s| s.borrow_mut()[mine as usize] = p);
    bad.join("\n")
}

/// A townsman's day, its places moved; those that go nowhere are left out.
fn day_at(i: &Info, to: impl Fn((i32, i32)) -> Option<(i32, i32)>) -> Info {
    let day = i.day.iter().filter_map(|&(h, x, y)| {
        let (x, y) = to((x, y)).filter(|&(x, y)| inb(x, y))?;
        Some((h, x, y))
    });
    Info {
        day: day.collect(),
        ..i.clone()
    }
}

/// The face townsfolk of a name have: the same each time the world is made.
fn face_of(i: &Info) -> Option<u32> {
    let h = i.name.bytes().fold(0u32, |h, b| {
        (h ^ b as u32).wrapping_mul(0x0100_0193).rotate_left(5)
    });
    // (and another of the faces that go with it, if asked)
    (h != 0).then(|| h.wrapping_add((i.face as u32).wrapping_mul(0x9e37_79b9)))
}

/// Between two corners, however they lie: x0, y0, x1, y1, all inside.
fn corners(a: (i32, i32), b: (i32, i32)) -> Rect {
    (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
}
fn tiles(r: Rect) -> impl Iterator<Item = (i32, i32)> {
    (r.1..=r.3).flat_map(move |y| (r.0..=r.2).map(move |x| (x, y)))
}
/// chance of a hundred for a tile, always the same
fn luck(x: i32, y: i32) -> i32 {
    (crate::render::h2(x, y, 0x57d1) * 100.0) as i32
}

impl Game {
    // ------------------------------------------------------------ plans

    /// The plans laid over the world just made.
    pub(super) fn lay_plans(&mut self) {
        let [base, mine] = PLANS.with(|s| s.borrow().clone());
        self.studio.pois = self.map.pois.len();
        self.studio.wild = self.spawners.len();
        self.studio.made = self.map.buildings.len();
        self.studio.old = self.studio.made;
        if base.is_empty() && mine.is_empty() {
            self.sync_trade(&Default::default());
            return;
        }
        self.map.lay_plan(&base);
        self.studio.old = self.map.buildings.len();
        self.map.lay_plan(&mine);
        let houses = mine
            .houses
            .iter()
            .filter_map(|h| {
                self.map
                    .buildings
                    .iter()
                    .position(|b| (b.x, b.y, b.w, b.h) == (h.x, h.y, h.w, h.h))
            })
            .collect();
        let st = &mut self.studio;
        st.tiles = mine.tiles;
        st.meta = Meta {
            houses,
            razed: mine.razed,
            folk: mine.folk,
            gone: mine.gone,
            signs: mine.signs,
            places: mine.places,
            quests: mine.quests,
            trade: mine.trade,
        };
        st.my_art = mine.art;
        st.base = base;
        self.sync_arts();
        self.sync_meta();
        // no one is walled in
        if !self.map.passable(self.map.start.0, self.map.start.1) {
            let (x, y) = self.map.start;
            if let Some(p) = self.map.nearest_open(x, y, 12) {
                self.map.start = p;
                (self.ents[0].x, self.ents[0].y) = (p.0 as f32, p.1 as f32);
            }
        }
        self.free_the_walled_in();
    }

    /// Whoever stands where something has been built steps out of it.
    fn free_the_walled_in(&mut self) {
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let (x, y) = e.tile();
            if e.dead || e.fl > 0 || !inb(x, y) || self.map.passable_as(x, y, self.walker(i)) {
                continue;
            }
            // (only those the plan has shut in: the sea's own beasts, and
            // the folk of odd places, are where they mean to be)
            let near = |p: &Plan| p.tiles.contains_key(&idx(x, y));
            if !self.studio.tiles.contains_key(&idx(x, y)) && !near(&self.studio.base) {
                continue;
            }
            if let Some((nx, ny)) = self.map.nearest_open(x, y, 6) {
                let e = &mut self.ents[i];
                (e.x, e.y) = (nx as f32, ny as f32);
                e.path.clear();
            }
        }
    }

    /// Was house `b` put up in the studio, here or in the world's own plan?
    pub fn studio_built(&self, b: usize) -> bool {
        let bd = &self.map.buildings[b];
        b >= self.studio.made && self.pl.house != Some((bd.x, bd.y))
    }

    fn mine(&self) -> Plan {
        let st = &self.studio;
        Plan {
            tiles: st.tiles.clone(),
            houses: st
                .meta
                .houses
                .iter()
                .map(|&k| self.map.house_plan(k))
                .collect(),
            razed: st.meta.razed.clone(),
            folk: st.meta.folk.clone(),
            gone: st.meta.gone.clone(),
            signs: st.meta.signs.clone(),
            places: st.meta.places.clone(),
            quests: st.meta.quests.clone(),
            trade: st.meta.trade.clone(),
            art: st.my_art.clone(),
        }
    }
    pub fn studio_text(&self, all: bool) -> String {
        let mine = self.mine();
        if all {
            self.studio.base.clone().with(&mine).text()
        } else {
            mine.text()
        }
    }

    fn sync_arts(&mut self) {
        let st = &mut self.studio;
        st.arts = st.base.art.clone();
        for a in &st.my_art {
            st.arts.retain(|o| o.id != a.id);
            st.arts.push(a.clone());
        }
        st.arts.sort_by_key(|a| a.id);
        st.art_glow = st.arts.iter().map(bake::art::glow_of).collect();
        st.art_n += 1;
        st.art_stale = true;
    }

    /// Bring the folk, the signs and the names of places into line with the
    /// plan.
    fn sync_meta(&mut self) {
        let whole = {
            let st = &self.studio;
            let part = |p: &Plan| Plan {
                folk: p.folk.clone(),
                gone: p.gone.clone(),
                signs: p.signs.clone(),
                places: p.places.clone(),
                quests: p.quests.clone(),
                trade: p.trade.clone(),
                ..Plan::default()
            };
            part(&st.base).with(&Plan {
                folk: st.meta.folk.clone(),
                gone: st.meta.gone.clone(),
                signs: st.meta.signs.clone(),
                places: st.meta.places.clone(),
                quests: st.meta.quests.clone(),
                trade: st.meta.trade.clone(),
                ..Plan::default()
            })
        };
        self.tales.hand(&whole.quests);
        self.sync_trade(&whole.trade);
        // (names live as long as the game does: only new ones are leaked)
        let old = std::mem::take(&mut self.studio.signs);
        self.studio.signs = whole
            .signs
            .iter()
            .map(|(x, y, s)| {
                let had = old.iter().find(|o| o.2 == s).map(|o| o.2);
                (*x, *y, had.unwrap_or_else(|| crate::pack::leak(s.clone())))
            })
            .collect();
        let old = self.map.pois.split_off(self.studio.pois);
        for (x, y, s) in &whole.places {
            let had = old.iter().find(|o| o.0 == s).map(|o| o.0);
            let name = had.unwrap_or_else(|| crate::pack::leak(s.clone()));
            self.map.pois.push((name, *x, *y));
        }
        // folk set down: those no longer wanted go, the new ones come
        let had = std::mem::take(&mut self.studio.set_down);
        let mut keep = vec![];
        for (f, id) in had {
            if whole.folk.contains(&f) {
                keep.push((f, id));
            } else {
                self.ents.retain(|e| e.id != id);
            }
        }
        for f in &whole.folk {
            if matches!(who_is(&f.who), Some(Who::Den(..))) {
                continue;
            }
            if !keep.iter().any(|(o, _)| o == f) {
                if let Some(id) = self.put_folk(f) {
                    keep.push((f.clone(), id));
                }
            }
        }
        self.studio.set_down = keep;
        self.sync_dens(&whole.folk);
        // and the land's own sent away, or let back
        let sent = std::mem::take(&mut self.studio.sent);
        for e in self.ents.iter_mut() {
            if sent.contains(&e.id) {
                e.dead = false;
            }
        }
        for i in 1..self.ents.len() {
            let id = self.ents[i].id;
            if self.studio.set_down.iter().any(|s| s.1 == id) || self.ents[i].dead {
                continue;
            }
            if self.word_for(i).is_some_and(|w| whole.gone.contains(&w)) {
                self.ents[i].dead = true;
                self.studio.sent.push(id);
            }
        }
        if !self.studio.on {
            self.ents.retain(|e| !e.dead || e.k == EK::Player);
        }
    }

    /// Bring the dens into line with the plan: all of them anew when any has
    /// changed, each with its full number about it.
    fn sync_dens(&mut self, folk: &[PlanFolk]) {
        let want: Vec<PlanFolk> = folk
            .iter()
            .filter(|f| matches!(who_is(&f.who), Some(Who::Den(..))))
            .cloned()
            .collect();
        if want == self.studio.lairs {
            return;
        }
        let wild = self.studio.wild;
        self.ents.retain(|e| e.spawner < wild as i32);
        self.spawners.truncate(wild);
        for f in &want {
            let Some(Who::Den(n, m)) = who_is(&f.who) else {
                continue;
            };
            self.spawners.push(Spawner {
                mon: m,
                site: crate::sim::site_of(MONS[m].id),
                x: f.x,
                y: f.y,
                r: 2 + (n as i32 + 1) / 3,
                max: n,
                t: 60.0,
                den: true,
            });
            for _ in 0..n {
                self.spawn(self.spawners.len() - 1);
            }
        }
        self.studio.lairs = want;
    }

    /// The den beast `i` is of, if it is of one set down here.
    fn den_of(&self, i: usize) -> Option<&PlanFolk> {
        let k = usize::try_from(self.ents[i].spawner).ok()?;
        self.studio.lairs.get(k.checked_sub(self.studio.wild)?)
    }

    /// Who the plan has set down as beast or townsman `i`.
    fn planned(&self, i: usize) -> Option<PlanFolk> {
        let id = self.ents[i].id;
        let set = self.studio.set_down.iter().find(|s| s.1 == id);
        set.map(|s| &s.0).or_else(|| self.den_of(i)).cloned()
    }

    /// What was said of townsman `i` when they were set down.
    pub(crate) fn info(&self, i: usize) -> Option<&Info> {
        let id = self.ents[i].id;
        let set = self.studio.set_down.iter().find(|s| s.1 == id)?;
        Some(&set.0.info)
    }

    /// The painted portrait of townsman `i`, if they have one: as a plate.
    pub(crate) fn portrait_of(&self, i: usize) -> Option<String> {
        let f = self.info(i).filter(|f| !f.portrait.is_empty())?;
        Some(format!("portrait:{}", f.portrait))
    }

    /// What a plan calls townsman `i`, by trade and home.
    fn word_for(&self, i: usize) -> Option<PlanFolk> {
        let e = &self.ents[i];
        match e.k {
            EK::Npc(v) => Some(PlanFolk {
                who: format!("npc:{v}"),
                x: e.home.0,
                y: e.home.1,
                fl: e.fl,
                info: Info::default(),
            }),
            _ => None,
        }
    }

    /// Someone as the panel has them, not yet kept: their figure alone,
    /// facing us, as (width, height, its pixels). Nothing for a beast.
    pub fn studio_figure(&self, text: &str) -> Option<(usize, usize, Vec<u8>)> {
        let f = Plan::parse(text).0.folk.into_iter().next()?;
        let Who::Npc(v) = who_is(&f.who)? else {
            return None;
        };
        let mut e = Ent::new(1, EK::Npc(v), f.info.name.clone(), f.x, f.y, 500);
        e.look = face_of(&f.info).unwrap_or(1);
        e.dress = f.info.dress;
        e.guise = MONS.iter().position(|m| m.id == f.info.guise);
        e.size = f.info.size;
        let l = self.look_for_ent(&e)?;
        let mut a = bake::new_atlas(&l);
        bake::bake_frame(&l, &mut a, 0);
        let mut px = Vec::with_capacity(a.fw * a.fh * 4);
        for y in 0..a.fh {
            px.extend(&a.rgba[y * a.w * 4..(y * a.w + a.fw) * 4]);
        }
        Some((a.fw, a.fh, px))
    }

    fn put_folk(&mut self, f: &PlanFolk) -> Option<u32> {
        let who = who_is(&f.who)?;
        let id = self.nid();
        let mut e = match who {
            Who::Npc(v) => {
                let n = if f.info.name.is_empty() {
                    self.name_folk(v, f.x, f.y)
                } else {
                    f.info.name.clone()
                };
                Ent::new(id, EK::Npc(v), n, f.x, f.y, 500)
            }
            Who::Mon(m) => {
                let d = &MONS[m];
                Ent::new(id, EK::Mon(m), d.name.to_string(), f.x, f.y, d.hp)
            }
            Who::Den(..) => return None,
        };
        // (the same face each time the world is made)
        e.look = face_of(&f.info).unwrap_or_else(|| self.rng.next_u32());
        e.dress = f.info.dress;
        e.guise = MONS.iter().position(|m| m.id == f.info.guise);
        e.size = f.info.size;
        e.ai_t = self.rng.f() * 5.0;
        e.fl = f.fl;
        e.anim.vz = self.map.surface(f.x, f.y) + f.fl as f32 * crate::render::STOREY;
        self.ents.push(e);
        Some(id)
    }

    // ------------------------------------------------------------ in and out

    /// The console's `studio`.
    pub(super) fn studio_console(&mut self, a: &[&str]) -> String {
        match a.first().copied() {
            None if self.studio.on => {
                self.studio_leave(false);
                "the studio is shut: the world goes on".into()
            }
            None => match self.studio_enter() {
                Ok(()) => "the build studio is open".into(),
                Err(e) => format!("! {e}"),
            },
            Some("off" | "close") => {
                self.studio_leave(false);
                "the studio is shut".into()
            }
            Some("info") => {
                let p = self.mine();
                format!(
                    "thy plan: {} tiles, {} houses, {} pulled down, {} folk, {} pictures",
                    p.tiles.len(),
                    p.houses.len(),
                    p.razed.len(),
                    p.folk.len(),
                    p.art.len()
                )
            }
            Some(o) => format!("! studio [off|info|export|import|reset], not '{o}'"),
        }
    }

    pub fn studio_enter(&mut self) -> Res {
        if self.studio.on {
            return Ok(());
        }
        if !self.created {
            return Err("make a character first".into());
        }
        if self.pl.driving.is_some() {
            return Err("get down first".into());
        }
        if self.sleep.is_some() {
            return Err("thou art asleep".into());
        }
        self.cancel_activity();
        // (what quests have built and cleared is not the plan's)
        self.scene_over();
        self.scene_shade = 0.0;
        self.quest_land_off();
        self.win = Win::None;
        self.ptr_down = false;
        self.steering = false;
        let p = &self.ents[0];
        let (x, y) = p.tile();
        self.studio.back = Some((x as f32, y as f32, p.fl));
        self.studio.fl = p.fl;
        self.studio.on = true;
        self.ground.stale_roofs();
        self.touch_ui();
        Ok(())
    }

    /// Shut the studio; the player goes back where they were, or (`here`)
    /// comes to where the view is.
    pub fn studio_leave(&mut self, here: bool) {
        if !self.studio.on {
            return;
        }
        self.studio_cancel();
        self.studio.on = false;
        // (there may be more room for a town to grow, or less)
        for g in &mut self.sim.economy.growth {
            g.room = crate::economy::GROWN_MOST;
        }
        self.growth.no_room = 0;
        self.tales.begin_anew();
        self.studio.undo.clear();
        self.studio.redo.clear();
        self.studio.sent.clear();
        self.ents.retain(|e| !e.dead || e.k == EK::Player);
        let back = self.studio.back.take().unwrap_or((0.0, 0.0, 0));
        self.free_the_walled_in();
        if here {
            let (x, y) = self.ents[0].tile();
            self.dev_tp(x, y);
        } else {
            let (x, y) = (back.0 as i32, back.1 as i32);
            let p = &mut self.ents[0];
            (p.x, p.y, p.fl) = back;
            if !self.map.passable_as(x, y, self.walker(0)) {
                self.dev_tp(x, y);
            }
        }
        self.ents[0].path.clear();
        self.snap_camera();
        self.ground.stale_roofs();
        self.touch_ui();
    }

    pub(super) fn studio_tick(&mut self, dt: f32) {
        // the keys move the view
        let k = self.keys;
        let ax = |a: u8, b: u8| (k & a != 0) as i32 as f32 - (k & b != 0) as i32 as f32;
        let (dx, dy) = (ax(2, 8), ax(4, 1));
        if dx != 0.0 || dy != 0.0 {
            let v = 520.0 * dt;
            self.studio_pan(-dx * v, -dy * v);
        }
    }

    /// Move the view with the finger, by so much of the screen.
    pub fn studio_pan(&mut self, dx: f32, dy: f32) {
        if !self.studio.on {
            return;
        }
        let was = (self.camx, self.camy);
        self.camx -= dx / self.zoom;
        self.camy -= dy / self.zoom;
        let realm = self.view_realm();
        let (x, y) = self.studio_mid();
        // (a realm is not left this way: it would be dark beyond its edge)
        if !inb(x, y) || self.map.realm(x, y) != realm {
            (self.camx, self.camy) = was;
            return;
        }
        self.studio_stand();
    }

    /// Where on the screen the middle of what can be seen is, clear of the
    /// panel's parts.
    fn studio_mid_at(&self) -> (f32, f32) {
        let (a, b, l) = self.studio.cover;
        (
            ((l + self.w) / 2.0).clamp(self.w * 0.1, self.w * 0.9),
            ((a + self.h - b) / 2.0).clamp(self.h * 0.1, self.h * 0.9),
        )
    }

    /// Bring the tile the unseen player is on to the middle of the view.
    pub(super) fn studio_centre(&mut self) {
        self.snap_camera();
        let (mx, my) = self.studio_mid_at();
        self.camx += (self.w / 2.0 - mx) / self.zoom;
        self.camy += (self.h / 2.0 - my) / self.zoom;
    }

    /// The tile in the middle of the view.
    fn studio_mid(&self) -> (i32, i32) {
        let (x, y) = {
            let (mx, my) = self.studio_mid_at();
            self.tap_tile(mx, my)
        };
        (x.round() as i32, y.round() as i32)
    }

    /// Have the unseen player stand in the middle of the view, on the
    /// storey looked at while that is in a house that has it.
    fn studio_stand(&mut self) {
        let (x, y) = self.studio_mid();
        if !inb(x, y) {
            return;
        }
        let fl = self.studio.fl;
        let has = self.map.building_at(x, y).is_some_and(|b| {
            self.map.buildings[b].storeys() > fl && self.map.buildings[b].room(x, y)
        });
        if fl > 0 && !has {
            self.studio.fl = 0;
            self.camy += fl as f32 * crate::render::STOREY_PX;
            self.touch_ui();
        }
        let p = &mut self.ents[0];
        (p.x, p.y, p.fl) = (x as f32, y as f32, self.studio.fl);
        p.anim.vz = self.map.surface(x, y) + p.fl as f32 * crate::render::STOREY;
    }

    /// Look at another storey of the house in the middle of the view.
    fn studio_floor(&mut self, up: bool) -> Res {
        let (x, y) = self.ents[0].tile();
        let Some(b) = self.map.building_at(x, y) else {
            return Err("Bring a house to the middle of the view first.".into());
        };
        let bd = &self.map.buildings[b];
        let fl = self.studio.fl;
        if up && fl + 1 >= bd.storeys() {
            return Err("It has no higher storey. Add one under Alter.".into());
        }
        if !up && fl == 0 {
            return Err("This is the ground floor.".into());
        }
        // its middle, so it stays the house looked into
        let (mx, my) = (bd.x + bd.w / 2, bd.y + bd.h / 2);
        self.studio.fl = if up { fl + 1 } else { fl - 1 };
        let p = &mut self.ents[0];
        (p.x, p.y, p.fl) = (mx as f32, my as f32, self.studio.fl);
        self.studio_centre();
        Ok(())
    }

    // ------------------------------------------------------------ the pointer

    fn studio_tile(&self, sx: f32, sy: f32) -> (i32, i32) {
        let (x, y) = self.tap_tile(sx, sy);
        (
            (x.round() as i32).clamp(0, W - 1),
            (y.round() as i32).clamp(0, H - 1),
        )
    }

    pub fn studio_hover(&mut self, x: f32, y: f32) {
        if self.studio.on {
            self.studio.hover = Some(self.studio_tile(x, y));
        }
    }

    pub fn studio_down(&mut self, x: f32, y: f32) {
        let at = self.studio_tile(x, y);
        self.ptr_down = true;
        self.studio.hover = None;
        self.studio.done.clear();
        self.studio.flat = None;
        self.studio.drag = Some(Drag {
            from: at,
            at,
            moved: false,
            scr: (x, y),
        });
        if self.studio.tool == Tool::Item && self.studio.way() == Way::Brush {
            self.studio_stroke(at);
        }
    }

    pub fn studio_move(&mut self, x: f32, y: f32) {
        let Some(mut d) = self.studio.drag else {
            return;
        };
        if self.studio.tool == Tool::Look {
            // (a finger that trembles is a tap still)
            let far = (x - d.scr.0).hypot(y - d.scr.1);
            if !d.moved && far < 8.0 {
                return;
            }
            d.moved = true;
            self.studio_pan(x - d.scr.0, y - d.scr.1);
            d.scr = (x, y);
            self.studio.drag = Some(d);
            return;
        }
        let to = self.studio_tile(x, y);
        if to == d.at {
            return;
        }
        let was = d.at;
        d.at = to;
        let first = !d.moved;
        d.moved = true;
        self.studio.drag = Some(d);
        if self.studio.way() == Way::Brush {
            if first {
                self.studio_stroke(d.from);
            }
            // every tile between, so a quick stroke has no gaps
            let n = (to.0 - was.0).abs().max((to.1 - was.1).abs());
            for k in 1..=n {
                let f = k as f32 / n as f32;
                let at = |a: i32, b: i32| (a as f32 + (b - a) as f32 * f).round() as i32;
                self.studio_stroke((at(was.0, to.0), at(was.1, to.1)));
            }
        }
    }

    pub fn studio_up(&mut self, x: f32, y: f32) {
        self.studio_move(x, y);
        self.ptr_down = false;
        let Some(d) = self.studio.drag.take() else {
            return;
        };
        let r = corners(d.from, d.at);
        let way = self.studio.way();
        let done = match self.studio.tool {
            Tool::Look if d.moved => return,
            Tool::Look => self.ask_who(d.at),
            Tool::Spot => {
                self.studio.ask = Some(("spot", d.at.0, d.at.1, self.place_named(d.at)));
                Ok(())
            }
            _ if way == Way::Brush && (d.moved || self.studio.tool == Tool::Item) => {
                self.end_stroke();
                Ok(())
            }
            Tool::Item => match self.studio.act() {
                Some(a) => self.studio_do(a, d.from, d.at, d.moved),
                None => Ok(()),
            },
            Tool::Erase if way == Way::Rect && d.moved => self.change(r, |g| {
                for (x, y) in tiles(r) {
                    let _ = g.erase_thing(x, y);
                }
                Ok(())
            }),
            Tool::Erase => {
                let (x, y) = d.at;
                self.change((x - 2, y - 2, x + 2, y + 2), |g| g.erase_at(x, y))
            }
            Tool::Pick => self.studio_pick(d.at),
            Tool::Move => self.studio_carry(d.from, d.at),
            Tool::Copy => self.studio_copy(r),
            Tool::Paste => self.studio_paste(d.at),
        };
        if let Err(e) = done {
            self.studio_note(&e);
        }
        self.touch_ui();
    }

    /// A second finger came down, or the touch was lost: what was being
    /// done is not done.
    pub fn studio_cancel(&mut self) {
        if !self.studio.on {
            return;
        }
        self.studio.drag = None;
        let log = std::mem::take(&mut self.studio.log);
        if !log.is_empty() {
            for (&i, &(c, _)) in &log {
                self.map.set_cell(i, c);
            }
            self.changed(&log.keys().copied().collect::<Vec<_>>());
        }
    }

    pub fn studio_note(&mut self, s: &str) {
        self.studio.note = s.to_string();
        self.studio.note_n += 1;
        self.touch_ui();
    }

    // ------------------------------------------------------------ strokes

    /// Write a tile, minding how it was.
    fn write(&mut self, i: usize, c: Cell) {
        let was = self.map.cell(i);
        if was == c {
            return;
        }
        let had = self.studio.tiles.contains_key(&i);
        self.studio.log.entry(i).or_insert((was, had));
        self.map.set_cell(i, c);
        self.scars.tiles.remove(&i);
        if let Some(k) = self.blaze.char.get_mut(i) {
            *k = 0;
        }
    }

    fn studio_stroke(&mut self, at: (i32, i32)) {
        let mut hit = vec![];
        let mut why = None;
        let erase = self.studio.tool == Tool::Erase;
        for (x, y) in self.studio.brush(at.0, at.1) {
            if !self.studio.done.insert((x, y)) {
                continue;
            }
            let r = if erase {
                self.erase_thing(x, y).map(|_| ())
            } else {
                match self.studio.act() {
                    Some(a) => self.dab(a, x, y),
                    None => Ok(()),
                }
            };
            match r {
                Ok(()) => hit.push(idx(x, y)),
                Err(e) => why = Some(e),
            }
        }
        if hit.is_empty() {
            if let Some(e) = why {
                if self.studio.note != e || self.studio.done.len() < 2 {
                    self.studio_note(&e);
                }
            }
            return;
        }
        self.changed(&hit);
    }

    fn end_stroke(&mut self) {
        let log = std::mem::take(&mut self.studio.log);
        self.studio.done.clear();
        if log.is_empty() {
            return;
        }
        let cells: Vec<_> = log
            .into_iter()
            .map(|(i, (was, had))| (i, was, self.map.cell(i), had))
            .collect();
        for c in &cells {
            self.studio.tiles.insert(c.0, c.2);
        }
        self.push_step(Step {
            cells,
            houses: vec![],
            rugs: None,
            meta: None,
        });
    }

    /// One tile under the brush.
    fn dab(&mut self, a: Act, x: i32, y: i32) -> Res {
        self.may_build(x, y)?;
        let i = idx(x, y);
        let c = self.map.cell(i);
        let indoors = self.map.building_at(x, y).is_some();
        let new = match a {
            _ if indoors && !matches!(a, Act::Thing { .. }) => {
                return Err("A house stands there. Pull it down first (Alter).".into());
            }
            Act::Ground(t) => {
                if t == c.t {
                    return Ok(());
                }
                let wet = |t: u8| matches!(t, T_WATER | T_BRIDGE);
                let mut n = Cell { t, style: 0, ..c };
                if wet(t) || t == T_MOUNT {
                    self.clear_whole(x, y);
                    n.o = O_NONE;
                    n.ramp = false;
                } else if c.o != O_NONE {
                    n.style = c.style;
                }
                if wet(t) {
                    n.lv = 0;
                } else if wet(c.t) {
                    // land from the water: as high as the land beside it
                    n.lv = DIRS
                        .iter()
                        .map(|d| (x + d.0, y + d.1))
                        .filter(|&(a, b)| inb(a, b) && !wet(self.map.tile(a, b)))
                        .map(|(a, b)| self.map.level(a, b))
                        .min()
                        .unwrap_or(0);
                    if matches!(c.o, O_BOAT | O_SHIP | O_WHEEL) {
                        n.o = O_NONE;
                    }
                }
                n
            }
            Act::Level(_) | Act::Flat | Act::Slope if matches!(c.t, T_WATER | T_MOUNT) => {
                return Err("Only the land can be raised and lowered.".into());
            }
            Act::Level(d) => Cell {
                lv: (c.lv as i32 + d as i32).clamp(0, LV_MAX as i32) as u8,
                ramp: false,
                ..c
            },
            Act::Flat => {
                let lv = *self.studio.flat.get_or_insert(c.lv);
                Cell {
                    lv,
                    ramp: false,
                    ..c
                }
            }
            Act::Slope => Cell { ramp: !c.ramp, ..c },
            Act::Thing { o, .. } => {
                let one = self.studio.size == 1 && !self.studio.area;
                if !one && o != O_ART_SOFT && luck(x, y) >= self.studio.dens {
                    return Ok(());
                }
                // the brush strews over open ground, not over what is built
                if !one && c.o != O_NONE && !natural(c.o) {
                    return Ok(());
                }
                return self.set_thing(a, x, y);
            }
            _ => return Ok(()),
        };
        self.write(i, new);
        Ok(())
    }

    // ------------------------------------------------------------ changes

    /// Is this ground the studio's to change?
    pub(super) fn may_build(&self, x: i32, y: i32) -> Res {
        let no = |s: &str| Err(s.to_string());
        if !inb(x, y) || !self.seen(x, y) {
            return no("That is off the edge of the realm.");
        }
        let i = idx(x, y);
        if matches!(self.map.o[i], O_MOONGATE | O_HATCH | O_DEEPDOOR) {
            return no("That is a way between the realms: it stays.");
        }
        if self.pl.house.is_some_and(|(bx, by)| {
            use crate::world::house::{HOUSE_W, PLOT_H};
            x >= bx && y >= by && x < bx + HOUSE_W && y < by + PLOT_H
        }) {
            return no("That is thine own house: it goes with thy character, not the plan.");
        }
        Ok(())
    }

    /// Make a change that may touch anything within the rectangle, and any
    /// house, keeping it to be undone; nothing is changed if it fails.
    fn change(&mut self, r: Rect, f: impl FnOnce(&mut Game) -> Res) -> Res {
        let r = (r.0.max(0), r.1.max(0), r.2.min(W - 1), r.3.min(H - 1));
        self.end_stroke();
        let cells: Vec<(usize, Cell)> = tiles(r)
            .map(|(x, y)| (idx(x, y), self.map.cell(idx(x, y))))
            .collect();
        let houses = self.map.buildings.clone();
        let rugs = self.map.rugs.clone();
        let meta = self.studio.meta.clone();
        let done = f(self);
        // (what was written tile by tile is found with the rest)
        let log = std::mem::take(&mut self.studio.log);
        if done.is_err() {
            for (i, c) in cells {
                self.map.set_cell(i, c);
            }
            self.map.buildings = houses;
            self.map.rugs = rugs;
            self.studio.meta = meta;
            self.map.index_buildings();
            return done;
        }
        let mut diff: Vec<(usize, Cell, Cell, bool)> = vec![];
        for (i, was) in cells {
            let now = self.map.cell(i);
            if now != was {
                diff.push((i, was, now, self.studio.tiles.contains_key(&i)));
            }
        }
        for (i, (was, had)) in log {
            if !diff.iter().any(|d| d.0 == i) && self.map.cell(i) != was {
                diff.push((i, was, self.map.cell(i), had));
            }
        }
        let n = houses.len().max(self.map.buildings.len());
        let mut hs = vec![];
        for k in 0..n {
            let (a, b) = (houses.get(k), self.map.buildings.get(k));
            if a != b {
                hs.push((k, a.cloned(), b.cloned()));
            }
        }
        for d in &diff {
            self.studio.tiles.insert(d.0, d.2);
        }
        let step = Step {
            houses: hs,
            rugs: (rugs != self.map.rugs).then(|| (rugs, self.map.rugs.clone())),
            meta: (meta != self.studio.meta).then(|| (meta, self.studio.meta.clone())),
            cells: diff,
        };
        if step.cells.is_empty()
            && step.houses.is_empty()
            && step.rugs.is_none()
            && step.meta.is_none()
        {
            return Ok(());
        }
        self.after_step(&step);
        self.push_step(step);
        Ok(())
    }

    fn push_step(&mut self, s: Step) {
        self.studio.undo.push(s);
        if self.studio.undo.len() > 200 {
            self.studio.undo.remove(0);
        }
        self.studio.redo.clear();
        self.studio.saved += 1;
        self.mini_ver += 1;
        self.touch_ui();
    }

    /// Have what a step changed seen.
    fn after_step(&mut self, s: &Step) {
        let mut at: Vec<usize> = s.cells.iter().map(|c| c.0).collect();
        if !s.houses.is_empty() || s.rugs.is_some() {
            self.map.index_buildings();
            self.ground.stale_roofs();
            for b in s.houses.iter().flat_map(|h| [&h.1, &h.2]).flatten() {
                for (x, y) in tiles((b.x, b.y, b.x + b.w - 1, b.y + b.h - 1)) {
                    if inb(x, y) {
                        at.push(idx(x, y));
                    }
                }
            }
            if let Some((a, b)) = &s.rugs {
                for r in a.iter().chain(b) {
                    if !(a.contains(r) && b.contains(r)) {
                        at.extend(tiles((r.x0, r.y0, r.x1, r.y1)).map(|(x, y)| idx(x, y)));
                    }
                }
            }
        }
        if s.meta.is_some() {
            self.sync_meta();
        }
        self.changed(&at);
    }

    fn changed(&mut self, at: &[usize]) {
        self.redraw(at);
        self.studio_stand();
    }
    /// These tiles are not as they were: the ground there is drawn again.
    pub(super) fn redraw(&mut self, at: &[usize]) {
        let mut near = HashSet::new();
        let mut rock = false;
        for &i in at {
            let (x, y) = (i as i32 % W, i as i32 / W);
            rock |= (self.map.t[i] == T_MOUNT) != (self.map.mdep[i] > 0);
            // (a tile's edges are its neighbours' business too)
            near.extend(tiles((x - 1, y - 1, x + 1, y + 1)));
            let c = self.mini_px(i);
            self.mini[i * 4..i * 4 + 4].copy_from_slice(&c);
        }
        if rock {
            self.map.rock_depths();
        }
        self.ground
            .stale_tiles(&near.into_iter().collect::<Vec<_>>());
    }

    fn studio_undo(&mut self, back: bool) {
        self.studio_cancel();
        let st = &mut self.studio;
        let Some(mut s) = (if back { st.undo.pop() } else { st.redo.pop() }) else {
            return self.studio_note(if back {
                "Nothing to undo."
            } else {
                "Nothing to do again."
            });
        };
        for &(i, was, now, had) in &s.cells {
            self.map.set_cell(i, if back { was } else { now });
            if back && !had {
                self.studio.tiles.remove(&i);
            } else {
                self.studio.tiles.insert(i, if back { was } else { now });
            }
        }
        for (k, was, now) in &s.houses {
            match if back { was } else { now } {
                Some(b) if *k < self.map.buildings.len() => self.map.buildings[*k] = b.clone(),
                Some(b) => self.map.buildings.push(b.clone()),
                // (those put up last: they are at the end)
                None => self.map.buildings.truncate(*k),
            }
        }
        if let Some((was, now)) = &s.rugs {
            self.map.rugs = if back { was } else { now }.clone();
        }
        if let Some((was, now)) = &s.meta {
            self.studio.meta = if back { was } else { now }.clone();
        }
        self.after_step(&s);
        self.mini_ver += 1;
        self.studio.saved += 1;
        s.cells.shrink_to_fit();
        if back {
            self.studio.redo.push(s);
        } else {
            self.studio.undo.push(s);
        }
    }

    // ------------------------------------------------------------ things

    /// What is on a tile of the storey looked at.
    fn at_get(&self, x: i32, y: i32) -> (u8, u8) {
        self.map.obj_on(x, y, self.view_fl(x, y))
    }
    /// The storey of tile (x, y) worked on: the one looked at in the house
    /// in the middle of the view, the ground elsewhere.
    fn view_fl(&self, x: i32, y: i32) -> u8 {
        match self.floor_view() {
            Some((b, f)) if self.map.building_at(x, y) == Some(b) => f,
            _ => 0,
        }
    }
    fn at_set(&mut self, x: i32, y: i32, o: u8, style: u8, res: u8) {
        let fl = self.view_fl(x, y);
        if fl == 0 {
            let c = self.map.cell(idx(x, y));
            let shade = if o == O_NONE || !natural(o) {
                c.shade
            } else {
                self.rng.next_u32() as u8
            };
            self.write(
                idx(x, y),
                Cell {
                    o,
                    style,
                    res,
                    shade,
                    ..c
                },
            );
            return;
        }
        let b = self.map.building_at(x, y).unwrap();
        self.studio.meta.houses.insert(b);
        let bd = &mut self.map.buildings[b];
        let k = ((y - bd.y) * bd.w + x - bd.x) as usize;
        let f = &mut bd.floors[fl as usize - 1];
        (f.o[k], f.style[k]) = (o, style);
    }
    /// The style a bare tile has: its house's, or none.
    pub(super) fn bare(&self, x: i32, y: i32) -> u8 {
        self.map
            .building_at(x, y)
            .map_or(0, |b| self.map.buildings[b].style)
    }

    /// Every tile of the thing on (x, y), its front one first.
    pub(super) fn whole_thing(&self, x: i32, y: i32) -> Vec<(i32, i32)> {
        let (o, style) = self.at_get(x, y);
        if o == O_FOUNTAIN {
            // (four tiles, all of them it)
            let same = |x: i32, y: i32| self.at_get(x, y).0 == O_FOUNTAIN;
            let fx = if same(x + 1, y) { x + 1 } else { x };
            let fy = if same(fx, y + 1) { y + 1 } else { y };
            return tiles((fx - 1, fy - 1, fx, fy))
                .filter(|&(a, b)| same(a, b))
                .collect();
        }
        let behind = |s: u8| if s & FACE_S != 0 { (1, 0) } else { (0, 1) };
        if o == O_PART {
            for (dx, dy) in [(1, 0), (0, 1)] {
                let (o, s) = self.at_get(x + dx, y + dy);
                if size(o).0 > 1 && behind(s) == (dx, dy) {
                    return vec![(x + dx, y + dy), (x, y)];
                }
            }
        }
        if size(o).0 > 1 {
            let (dx, dy) = behind(style);
            if self.at_get(x - dx, y - dy).0 == O_PART {
                return vec![(x, y), (x - dx, y - dy)];
            }
        }
        vec![(x, y)]
    }

    /// Take away the thing on (x, y), all of it; true if there was one.
    fn clear_whole(&mut self, x: i32, y: i32) -> bool {
        if self.at_get(x, y).0 == O_NONE {
            return false;
        }
        for (a, b) in self.whole_thing(x, y) {
            let bare = self.bare(a, b);
            self.at_set(a, b, O_NONE, bare, 0);
        }
        true
    }

    /// As `clear_whole`, but a house keeps its walls and stairs.
    fn erase_thing(&mut self, x: i32, y: i32) -> Result<bool, String> {
        self.may_build(x, y)?;
        let (o, _) = self.at_get(x, y);
        let b = self.map.building_at(x, y);
        match o {
            O_STAIRS | O_FLIGHT => {
                Err("The stairs belong to the house: take off the storey (Alter).".into())
            }
            O_WALL if b.is_some() => {
                Err("That wall is the house's: pull the house down (Alter).".into())
            }
            O_DOOR if b.is_some_and(|b| !self.map.buildings[b].thin()) => {
                let s = self.bare(x, y);
                self.at_set(x, y, O_WALL, s, 0);
                Ok(true)
            }
            O_SIGN => {
                self.unsign(x, y);
                Ok(self.clear_whole(x, y))
            }
            _ => Ok(self.clear_whole(x, y)),
        }
    }

    fn unsign(&mut self, x: i32, y: i32) {
        let base = self.studio.base.signs.iter().any(|s| (s.0, s.1) == (x, y));
        let m = &mut self.studio.meta;
        m.signs.retain(|s| (s.0, s.1) != (x, y));
        if base {
            m.signs.push((x, y, String::new()));
        }
    }

    /// The eraser's tap: whoever stands there, else what does, else the rug.
    fn erase_at(&mut self, x: i32, y: i32) -> Res {
        let fl = self.view_fl(x, y);
        let who = (1..self.ents.len()).find(|&i| {
            let e = &self.ents[i];
            !e.dead && e.fl == fl && e.tile() == (x, y)
        });
        if let Some(i) = who {
            return self.send_away(i);
        }
        if self.erase_thing(x, y)? {
            return Ok(());
        }
        let den = self.studio.lairs.iter().find(|f| (f.x, f.y) == (x, y));
        if let Some(f) = den.cloned() {
            self.unplan(f);
            return Ok(());
        }
        let b = self.map.building_at(x, y);
        let n = self.map.rugs.len();
        self.map.rugs.retain(|r| {
            Some(r.b) != b || r.fl != fl || x < r.x0 || y < r.y0 || x > r.x1 || y > r.y1
        });
        if self.map.rugs.len() < n {
            self.studio.meta.houses.extend(b);
            return Ok(());
        }
        // a name on the map, near enough
        let near = |p: &(i32, i32, String)| (p.0 - x).abs().max((p.1 - y).abs()) <= 1;
        let m = &mut self.studio.meta;
        let n = m.places.len();
        m.places.retain(|p| !near(p));
        if m.places.len() < n {
            return Ok(());
        }
        Err("There is nothing there to take away.".into())
    }

    /// Take someone, or a den, the plan has set down out of it again.
    fn unplan(&mut self, f: PlanFolk) {
        let m = &mut self.studio.meta;
        let had = m.folk.len();
        m.folk.retain(|o| *o != f);
        if m.folk.len() == had {
            // (it came with the world's own plan)
            m.gone.push(f);
        }
    }

    fn send_away(&mut self, i: usize) -> Res {
        if let Some(f) = self.planned(i) {
            self.unplan(f);
            return Ok(());
        }
        match self.word_for(i) {
            Some(w) => {
                self.studio.meta.gone.push(w);
                Ok(())
            }
            None => Err("That beast lives wild there: another would come in its place.".into()),
        }
    }

    /// Set a thing down on (x, y) of the storey looked at.
    fn set_thing(&mut self, a: Act, x: i32, y: i32) -> Res {
        let Act::Thing {
            o,
            style,
            res,
            turn,
            water,
            ..
        } = a
        else {
            return Ok(());
        };
        let face = turn && self.studio.turned;
        let mut spots = vec![(x, y)];
        if o == O_FOUNTAIN {
            spots = vec![(x, y), (x - 1, y), (x, y - 1), (x - 1, y - 1)];
        } else if size(o).0 > 1 {
            spots.push(if face { (x - 1, y) } else { (x, y - 1) });
        }
        let home = self.map.building_at(x, y);
        for &(a, b) in &spots {
            self.may_build(a, b)?;
            let (was, _) = self.at_get(a, b);
            if self.map.building_at(a, b) != home {
                return Err("There is a wall in the way.".into());
            }
            if home.is_some_and(|h| !self.map.buildings[h].room(a, b)) {
                return Err("That is the house's wall.".into());
            }
            let t = self.map.tile(a, b);
            let ok = match t {
                T_WATER => water,
                T_MOUNT => return Err("It cannot stand on the rock.".into()),
                T_VOID => return Err("There is nothing there to stand on.".into()),
                _ => !water || o == O_BOAT,
            };
            if !ok {
                return Err(if water {
                    "That wants water under it."
                } else {
                    "Not in the water."
                }
                .into());
            }
            match was {
                O_STAIRS | O_FLIGHT => return Err("The stairs are there.".into()),
                O_DOOR | O_WALL => return Err("There is a door or a wall there.".into()),
                _ => {}
            }
        }
        for &(a, b) in &spots {
            if self.at_get(a, b).0 == O_SIGN {
                self.unsign(a, b);
            }
            self.clear_whole(a, b);
        }
        let style = if face { style | FACE_S } else { style };
        for (k, &(a, b)) in spots.iter().enumerate() {
            let what = if k == 0 || o == O_FOUNTAIN { o } else { O_PART };
            // (a tapestry or a rug's own style is its own; anything set
            // down in a house keeps nothing of the wall behind it)
            self.at_set(a, b, what, style, res);
        }
        Ok(())
    }

    /// Do what is chosen, from one tile to another.
    fn studio_do(&mut self, a: Act, from: (i32, i32), to: (i32, i32), moved: bool) -> Res {
        let r = corners(from, to);
        let (x, y) = to;
        let one = (x - 2, y - 2, x + 2, y + 2);
        match a {
            Act::Ground(_)
            | Act::Level(_)
            | Act::Flat
            | Act::Slope
            | Act::Thing { strew: true, .. } => {
                self.studio.flat = Some(self.map.level(from.0, from.1));
                let mut why = None;
                self.change((r.0 - 1, r.1 - 1, r.2 + 1, r.3 + 1), |g| {
                    let mut n = 0;
                    for (x, y) in tiles(r) {
                        match g.dab(a, x, y) {
                            Ok(()) => n += 1,
                            Err(e) => why = Some(e),
                        }
                    }
                    match why {
                        Some(e) if n == 0 => Err(e),
                        _ => Ok(()),
                    }
                })
            }
            Act::Thing { .. } => self.change(one, |g| g.set_thing(a, x, y)),
            Act::Line { o, style } => self.run_line(o, style, from, to),
            Act::Door => self.change(one, |g| g.put_door(x, y)),
            Act::House(style) if moved => self.new_house(r, style),
            Act::House(style) => {
                let b = self.house_under(x, y)?;
                self.change(one, |g| g.restyle(b, style))
            }
            Act::Shop(v) => self.new_shop(x, y, v),
            Act::Storey(up) => {
                let b = self.house_under(x, y)?;
                self.alter(b, |g| {
                    if g.map.plan_storey(b, up) {
                        Ok(())
                    } else if up {
                        Err("It is as tall as a house can be.".into())
                    } else {
                        Err("It has only its ground floor.".into())
                    }
                })
            }
            Act::Furnish(kind) => {
                let b = self.house_under(x, y)?;
                let fl = self.view_fl(x, y);
                self.alter(b, |g| {
                    g.map.plan_furnish(b, fl, kind);
                    Ok(())
                })
            }
            Act::Raze => self.pull_down(x, y),
            Act::Quarter(k) => self.new_quarter(r, k),
            Act::Rug(pal) => self.lay_rug(r, pal),
            Act::Folk(v) => self.set_folk(format!("npc:{v}"), x, y),
            Act::Beast(m) => {
                let id = MONS[m].id;
                let who = match self.studio.den {
                    0 | 1 => format!("mon:{id}"),
                    n => format!("den:{n}:{id}"),
                };
                self.set_folk(who, x, y)
            }
            Act::Sign => {
                self.may_build(x, y)?;
                let now = self.studio.sign_at(x, y).unwrap_or("").to_string();
                self.studio.ask = Some(("sign", x, y, now));
                Ok(())
            }
            Act::Name => {
                let near = self.map.pois[self.studio.pois..]
                    .iter()
                    .find(|p| (p.1 - x).abs().max((p.2 - y).abs()) <= 3)
                    .copied();
                let (n, x, y) = near.unwrap_or(("", x, y));
                self.studio.ask = Some(("place", x, y, n.to_string()));
                Ok(())
            }
        }
    }

    /// The host's answer to a question (`Studio::ask`).
    fn answer(&mut self, what: &str, x: i32, y: i32, text: &str) -> Res {
        let text: String = text.trim().chars().take(24).collect();
        self.studio.ask = None;
        self.change((x - 1, y - 1, x + 1, y + 1), |g| {
            if what == "place" {
                let m = &mut g.studio.meta;
                m.places.retain(|p| (p.0, p.1) != (x, y));
                let base = g.studio.base.places.iter().any(|p| (p.0, p.1) == (x, y));
                if !text.is_empty() || base {
                    g.studio.meta.places.push((x, y, text));
                }
                return Ok(());
            }
            g.set_thing(styled(O_SIGN, 0), x, y)?;
            let m = &mut g.studio.meta;
            m.signs.retain(|s| (s.0, s.1) != (x, y));
            if !text.is_empty() {
                m.signs.push((x, y, text));
            }
            Ok(())
        })
    }

    /// The tiles of a line of walls or fences: straight along the longer
    /// way, or right round the rectangle with the area switch on.
    pub fn line_tiles(&self, from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
        let r = corners(from, to);
        if self.studio.area {
            return tiles(r)
                .filter(|&(x, y)| x == r.0 || x == r.2 || y == r.1 || y == r.3)
                .collect();
        }
        if r.2 - r.0 >= r.3 - r.1 {
            (r.0..=r.2).map(|x| (x, from.1)).collect()
        } else {
            (r.1..=r.3).map(|y| (from.0, y)).collect()
        }
    }

    fn run_line(&mut self, o: u8, style: u8, from: (i32, i32), to: (i32, i32)) -> Res {
        let line = self.line_tiles(from, to);
        let inner = matches!(o, O_PARTWALL | O_ARCH);
        let r = corners(from, to);
        let along = r.2 - r.0 >= r.3 - r.1;
        self.change((r.0 - 1, r.1 - 1, r.2 + 1, r.3 + 1), |g| {
            let mut why = None;
            let mut n = 0;
            for &(x, y) in &line {
                let home = g.map.building_at(x, y);
                if inner && home.is_none() {
                    why = Some("Inner walls stand in a house.".to_string());
                    continue;
                }
                if !inner && home.is_some() {
                    why = Some("A house stands there.".to_string());
                    continue;
                }
                let style = if !inner {
                    style
                } else if g.studio.area {
                    // (round a room: along x at its top and bottom)
                    if y == r.1 || y == r.3 {
                        PART_X
                    } else {
                        0
                    }
                } else if from == to {
                    // one tile: as the wall it stands in runs, else as turned
                    let (was, s) = g.at_get(x, y);
                    if matches!(was, O_PARTWALL | O_ARCH) {
                        s
                    } else {
                        g.studio.turned as u8 * PART_X
                    }
                } else if along {
                    PART_X
                } else {
                    0
                };
                let a = Act::Thing {
                    o,
                    style,
                    res: 0,
                    turn: false,
                    strew: false,
                    water: false,
                };
                // a wall takes the place of a wall
                if !inner && matches!(g.map.obj(x, y), O_WALL | O_DOOR) {
                    if let Err(e) = g.may_build(x, y) {
                        why = Some(e);
                        continue;
                    }
                    g.at_set(x, y, O_NONE, 0, 0);
                }
                match g.set_thing(a, x, y) {
                    Ok(()) => n += 1,
                    Err(e) => why = Some(e),
                }
            }
            match why {
                Some(e) if n == 0 => Err(e),
                _ => Ok(()),
            }
        })
    }

    fn put_door(&mut self, x: i32, y: i32) -> Res {
        self.may_build(x, y)?;
        if self.view_fl(x, y) > 0 {
            return Err("Doors are on the ground floor.".into());
        }
        let i = idx(x, y);
        let c = self.map.cell(i);
        if let Some(b) = self.map.building_at(x, y) {
            let bd = &self.map.buildings[b];
            let (l, t) = (
                x == bd.x || x == bd.x + bd.w - 1,
                y == bd.y || y == bd.y + bd.h - 1,
            );
            if l == t {
                return Err("A door goes in an outer wall, away from its corners.".into());
            }
            if matches!(c.o, O_STAIRS | O_FLIGHT) {
                return Err("The stairs are there.".into());
            }
            let style = bd.style;
            self.clear_whole(x, y);
            let c = self.map.cell(i);
            self.write(
                i,
                Cell {
                    o: O_DOOR,
                    style,
                    ..c
                },
            );
            return Ok(());
        }
        if c.o != O_WALL {
            return Err("A door wants a wall: tap a house's edge, or a wall.".into());
        }
        self.write(i, Cell { o: O_DOOR, ..c });
        Ok(())
    }

    // ------------------------------------------------------------ houses

    fn house_under(&self, x: i32, y: i32) -> Result<usize, String> {
        self.may_build(x, y)?;
        self.map
            .building_at(x, y)
            .ok_or_else(|| "Tap a house. (A new one is dragged out, corner to corner.)".into())
    }

    /// A change to house `b`, wherever in it.
    fn alter(&mut self, b: usize, f: impl FnOnce(&mut Game) -> Res) -> Res {
        let bd = &self.map.buildings[b];
        let r = (bd.x - 1, bd.y - 1, bd.x + bd.w, bd.y + bd.h);
        self.change(r, |g| {
            g.studio.meta.houses.insert(b);
            f(g)
        })
    }

    fn restyle(&mut self, b: usize, style: u8) -> Res {
        if !self.map.buildings[b].thin() {
            return Err("Its walls are too thick to change.".into());
        }
        let h = self.map.house_of(b);
        for k in 0..self.map.buildings.len() {
            if self.map.house_of(k) == h {
                self.map.buildings[k].style = style;
                self.studio.meta.houses.insert(k);
            }
        }
        Ok(())
    }

    /// Is there room for a house over the rectangle? Why not, if not.
    pub fn house_room(&self, r: Rect) -> Res {
        let (w, h) = (r.2 - r.0 + 1, r.3 - r.1 + 1);
        if w < 3 || h < 3 {
            return Err("A house is three tiles a side at the least.".into());
        }
        if w > HOUSE_MAX || h > HOUSE_MAX {
            return Err(format!("A house is {HOUSE_MAX} tiles a side at the most."));
        }
        for (x, y) in tiles(r) {
            self.may_build(x, y)?;
            if self.map.building_at(x, y).is_some() {
                return Err("Another house stands in the way.".into());
            }
            if matches!(self.map.tile(x, y), T_WATER | T_MOUNT | T_VOID) {
                return Err("A house wants dry, open ground.".into());
            }
        }
        Ok(())
    }

    fn new_house(&mut self, r: Rect, style: u8) -> Res {
        self.house_room(r)?;
        let (up, kind) = (self.studio.up, self.studio.kind);
        self.change((r.0 - 2, r.1 - 2, r.2 + 2, r.3 + 2), |g| {
            for (x, y) in tiles(r) {
                g.clear_whole(x, y);
            }
            let size = (r.0, r.1, r.2 - r.0 + 1, r.3 - r.1 + 1);
            let b = g.map.plan_house(size, style, up, kind);
            g.studio.meta.houses.insert(b);
            Ok(())
        })
    }

    fn new_shop(&mut self, x: i32, y: i32, v: usize) -> Res {
        // its front step where it was tapped
        let (bx, by) = (x - 4, y - 5);
        self.house_room((bx, by, bx + 7, by + 5))?;
        for x in bx..bx + 8 {
            self.may_build(x, by + 6)?;
            if self.map.building_at(x, by + 6).is_some()
                || matches!(self.map.tile(x, by + 6), T_WATER | T_MOUNT | T_VOID)
            {
                return Err("It wants open ground before its door.".into());
            }
        }
        let style = self.studio.shop;
        self.change((bx - 2, by - 2, bx + 9, by + 8), |g| {
            for (x, y) in tiles((bx, by, bx + 7, by + 6)) {
                g.clear_whole(x, y);
            }
            let folk = g.map.plan_shop(bx, by, style, v);
            let b = g.map.buildings.len() - 1;
            g.studio.meta.houses.insert(b);
            for (v, x, y) in folk {
                g.studio.meta.folk.push(PlanFolk {
                    who: format!("npc:{v}"),
                    x,
                    y,
                    fl: 0,
                    info: Info::default(),
                });
            }
            Ok(())
        })
    }

    fn pull_down(&mut self, x: i32, y: i32) -> Res {
        let b = self.house_under(x, y)?;
        let h = self.map.house_of(b);
        // the whole of it, and room round
        let mut r = (x, y, x, y);
        for (k, b) in self.map.buildings.iter().enumerate() {
            if self.map.house_of(k) == h {
                r = (
                    r.0.min(b.x - 1),
                    r.1.min(b.y - 1),
                    r.2.max(b.x + b.w),
                    r.3.max(b.y + b.h),
                );
            }
        }
        self.change(r, |g| {
            let parts: Vec<usize> = (0..g.map.buildings.len())
                .filter(|&k| g.map.house_of(k) == h)
                .collect();
            let was: Vec<Rect> = g.map.plan_raze(h);
            // those who lived there go with it
            for i in 1..g.ents.len() {
                let (hx, hy) = g.ents[i].home;
                let lives = was
                    .iter()
                    .any(|r| hx >= r.0 && hy >= r.1 && hx < r.0 + r.2 && hy < r.1 + r.3);
                if lives && !g.ents[i].dead && matches!(g.ents[i].k, EK::Npc(_)) {
                    let _ = g.send_away(i);
                }
            }
            for (k, r) in parts.iter().rev().zip(was) {
                g.studio.meta.houses.remove(k);
                // (one of this plan's own simply is not in it any more)
                if *k < g.studio.old && !g.studio.meta.razed.contains(&r) {
                    g.studio.meta.razed.push(r);
                }
            }
            Ok(())
        })?;
        self.studio.fl = 0;
        self.studio_stand();
        Ok(())
    }

    /// Is there room for a quarter?
    pub fn quarter_room(&self, r: Rect) -> Res {
        let (w, h) = (r.2 - r.0 + 1, r.3 - r.1 + 1);
        if w < QUARTER.0 || h < QUARTER.0 {
            return Err(format!(
                "Drag out a quarter: {} tiles a side at the least.",
                QUARTER.0
            ));
        }
        if w > QUARTER.1 || h > QUARTER.1 {
            return Err(format!(
                "A quarter is {} tiles a side at the most.",
                QUARTER.1
            ));
        }
        Ok(())
    }

    /// A quarter of a town over the rectangle: rows of houses and shops
    /// with gardens between, a street before each row and lanes across, a
    /// square with a fountain if there is room, lamps, trees and folk. What
    /// is built there already, and water and rock, are left as they are.
    fn new_quarter(&mut self, r: Rect, k: usize) -> Res {
        self.quarter_room(r)?;
        self.change((r.0 - 2, r.1 - 2, r.2 + 2, r.3 + 2), |g| {
            let trades = vec![V_BARKEEP, V_PROV, V_SMITH, V_HEALER, V_MAGE, V_BANKER];
            let built = g.lay_quarter(r, k, trades, 1)?;
            g.studio.note = format!("{built} houses and shops.");
            g.studio.note_n += 1;
            Ok(())
        })
    }
    /// The building of it, within a change: how many houses there came to
    /// be. The `trades` come in turn, each third house from the `lead`.
    fn lay_quarter(
        &mut self,
        r: Rect,
        k: usize,
        mut trades: Vec<usize>,
        lead: i32,
    ) -> Result<usize, String> {
        const DEEP: i32 = 6;
        const STREET: i32 = 3;
        let (_, walls, shop, tree) = QUARTERS[k];
        let g = self;
        let land = |g: &Game, x: i32, y: i32| {
            g.may_build(x, y).is_ok()
                && g.map.building_at(x, y).is_none()
                && !matches!(g.map.tile(x, y), T_WATER | T_BRIDGE | T_MOUNT | T_VOID)
        };
        let free: HashSet<(i32, i32)> = tiles(r).filter(|&(x, y)| land(g, x, y)).collect();
        if free.len() * 2 < ((r.2 - r.0 + 1) * (r.3 - r.1 + 1)) as usize {
            return Err("There is too little open land there.".into());
        }
        // cleared, and levelled to what most of it has
        let mut n = [0; LV_MAX as usize + 1];
        for &(x, y) in &free {
            n[g.map.level(x, y).min(LV_MAX) as usize] += 1;
        }
        let lv = (0..n.len()).max_by_key(|&k| n[k]).unwrap_or(0) as u8;
        for (x, y) in tiles(r).filter(|p| free.contains(p)) {
            g.clear_whole(x, y);
            let i = idx(x, y);
            let c = g.map.cell(i);
            let t = if matches!(c.t, T_SAND | T_CAVE | T_ASTRAL) {
                c.t
            } else {
                T_GRASS
            };
            g.write(
                i,
                Cell {
                    t,
                    lv,
                    ramp: false,
                    style: 0,
                    ..c
                },
            );
        }
        let pave = |g: &mut Game, x: i32, y: i32| {
            if free.contains(&(x, y)) && g.map.building_at(x, y).is_none() {
                let i = idx(x, y);
                // a slope up or down to the land beyond, at its edges
                let step = DIRS.iter().step_by(2).any(|d| {
                    let p = (x + d.0, y + d.1);
                    !free.contains(&p) && g.map.level(p.0, p.1) == lv + 1
                });
                let c = g.map.cell(i);
                g.write(
                    i,
                    Cell {
                        t: T_COBBLE,
                        ramp: step,
                        ..c
                    },
                );
                for d in DIRS.iter().step_by(2) {
                    let p = (x + d.0, y + d.1);
                    if land(g, p.0, p.1) && !free.contains(&p) && g.map.level(p.0, p.1) + 1 == lv {
                        let j = idx(p.0, p.1);
                        let c = g.map.cell(j);
                        g.write(j, Cell { ramp: true, ..c });
                    }
                }
            }
        };
        let rows = (r.3 - r.1 + 1) / (DEEP + STREET);
        let square = rows >= 3 && r.2 - r.0 + 1 >= 24;
        let mut built = 0;
        for row in 0..rows {
            let y = r.1 + row * (DEEP + STREET);
            let last = row == rows - 1;
            let end = if last { r.3 } else { y + DEEP + STREET - 1 };
            for (x, y) in tiles((r.0, y + DEEP, r.2, end)) {
                pave(g, x, y);
            }
            // the square, in the middle of the middle row
            let mid = (r.0 + r.2) / 2;
            let sq = (square && row == rows / 2).then_some((mid - 4, mid + 4));
            if let Some((a, b)) = sq {
                for (x, y) in tiles((a, y, b, y + DEEP - 1)) {
                    pave(g, x, y);
                }
                let _ = g.set_thing(styled(O_FOUNTAIN, 0), mid + 1, y + 3);
                for (dx, dy) in [(-3, 1), (3, 1), (-3, 4), (3, 4)] {
                    let _ = g.set_thing(plant(tree), mid + dx, y + dy);
                }
            }
            let mut x = r.0;
            let mut since = 0;
            while x + 4 <= r.2 {
                if let Some((_, b)) = sq.filter(|s| x <= s.1 && x + 9 >= s.0) {
                    x = b + 1;
                    continue;
                }
                // a lane across after every few houses
                if since >= 3 && x + 7 <= r.2 {
                    for (x, y) in tiles((x, y, x + 1, y + DEEP - 1)) {
                        pave(g, x, y);
                    }
                    x += 2;
                    since = 0;
                }
                let left = r.2 - x + 1;
                let h = g.rng.range(5, DEEP);
                let w = g.rng.range(5, 8).min(left);
                // a shop now and then, the trades in turn
                let trade = (built % 3 == lead && left >= 8 && !trades.is_empty())
                    .then(|| trades[0])
                    .filter(|_| g.house_room((x, y, x + 7, y + 5)).is_ok());
                if let Some(v) = trade {
                    trades.remove(0);
                    let folk = g.map.plan_shop(x, y, shop, v);
                    let b = g.map.buildings.len() - 1;
                    g.studio.meta.houses.insert(b);
                    for (v, x, y) in folk {
                        g.studio.meta.folk.push(PlanFolk {
                            who: format!("npc:{v}"),
                            x,
                            y,
                            fl: 0,
                            info: Info::default(),
                        });
                    }
                    // (its sign and wares stand on the street)
                    for x in x..x + 8 {
                        pave(g, x, y + DEEP);
                    }
                    x += 8;
                } else {
                    let top = y + DEEP - h;
                    if g.house_room((x, top, x + w - 1, y + DEEP - 1)).is_err() {
                        x += 1;
                        continue;
                    }
                    let style = *g.rng.pick(walls);
                    let up = [0, 0, 1, 1, 2][g.rng.range(0, 4) as usize];
                    let b = g.map.plan_house((x, top, w, h), style, up, R_HOME);
                    g.studio.meta.houses.insert(b);
                    x += w;
                }
                built += 1;
                since += 1;
                // a strip of garden beside it
                let gap = g.rng.range(1, 2);
                for (gx, gy) in tiles((x, y, (x + gap - 1).min(r.2), y + DEEP - 1)) {
                    if !free.contains(&(gx, gy)) || g.map.building_at(gx, gy).is_some() {
                        continue;
                    }
                    let a = match g.rng.range(0, 9) {
                        0 => plant(tree),
                        1 | 2 => strewn(O_BUSH, 0, 0),
                        3..=5 => strewn(O_FLOWERS, 0, 0),
                        _ => continue,
                    };
                    let _ = g.set_thing(a, gx, gy);
                }
                x += gap;
            }
            // lamps down the street, clear of every door
            let ly = y + DEEP + 2;
            for x in (r.0 + 2..=r.2 - 2).step_by(7) {
                if free.contains(&(x, ly)) && g.map.obj(x, ly) == O_NONE {
                    let _ = g.set_thing(styled(O_LAMP, 0), x, ly);
                }
            }
            // and those who live there
            for (k, x) in (r.0 + 4..=r.2 - 2).step_by(9).enumerate() {
                let y = y + DEEP + 1;
                let v = if row == 0 && k == 0 { V_GUARD } else { V_FOLK };
                if free.contains(&(x, y)) && g.map.passable_as(x, y, PERSON) {
                    g.studio.meta.folk.push(PlanFolk {
                        who: format!("npc:{v}"),
                        x,
                        y,
                        fl: 0,
                        info: Info::default(),
                    });
                }
            }
        }
        if built == 0 {
            return Err("No house would fit there.".into());
        }
        Ok(built as usize)
    }

    fn lay_rug(&mut self, r: Rect, pal: u8) -> Res {
        let (x, y) = (r.0, r.1);
        let b = self.house_under(x, y)?;
        let fl = self.view_fl(x, y);
        let bd = &self.map.buildings[b];
        if !tiles(r).all(|(x, y)| bd.room(x, y)) {
            return Err("A rug lies within one house.".into());
        }
        if r.2 == r.0 || r.3 == r.1 {
            return Err("A rug is two tiles a side at the least: drag it out.".into());
        }
        self.change(r, |g| {
            // one lies in place of any it would lie over
            g.map.rugs.retain(|o| {
                (o.b, o.fl) != (b, fl) || o.x1 < r.0 || o.y1 < r.1 || o.x0 > r.2 || o.y0 > r.3
            });
            g.map.rugs.push(Rug {
                b,
                fl,
                x0: r.0,
                y0: r.1,
                x1: r.2,
                y1: r.3,
                pal,
            });
            g.studio.meta.houses.insert(b);
            Ok(())
        })
    }

    fn set_folk(&mut self, who: String, x: i32, y: i32) -> Res {
        self.may_build(x, y)?;
        let fl = self.view_fl(x, y);
        let swims = who_is(&who).is_some_and(|w| w.swims());
        if who.starts_with("den:") && fl > 0 {
            return Err("A den is on the ground.".into());
        }
        let w = Walker {
            fl,
            sail: swims,
            ..PERSON
        };
        if !self.map.passable_as(x, y, w) {
            return Err(if swims {
                "It wants water to swim in."
            } else {
                "There is no room to stand there."
            }
            .into());
        }
        let f = PlanFolk {
            who,
            x,
            y,
            fl,
            info: Info::default(),
        };
        self.change((x, y, x, y), |g| {
            g.studio
                .meta
                .folk
                .retain(|o| (o.x, o.y, o.fl) != (x, y, fl));
            g.studio.meta.folk.push(f);
            Ok(())
        })
    }

    // ------------------------------------------------------------ pick, copy, paste

    /// Take what is on one tile to another: whoever stands there, else what
    /// does.
    fn studio_carry(&mut self, from: (i32, i32), to: (i32, i32)) -> Res {
        if from == to {
            return Err("Drag a thing, or someone, to where it is to be.".into());
        }
        let fl = self.view_fl(from.0, from.1);
        let who = (1..self.ents.len()).find(|&i| {
            let e = &self.ents[i];
            !e.dead && e.fl == fl && e.tile() == from
        });
        let r = corners(from, to);
        let r = (r.0 - 2, r.1 - 2, r.2 + 2, r.3 + 2);
        if let Some(i) = who {
            let Some(f) = self.planned(i).or_else(|| self.word_for(i)) else {
                return Err("That beast lives wild there, and will not be led.".into());
            };
            self.may_build(to.0, to.1)?;
            let there = self.view_fl(to.0, to.1);
            let w = Walker {
                fl: there,
                sail: who_is(&f.who).is_some_and(|w| w.swims()),
                ..PERSON
            };
            if !self.map.passable_as(to.0, to.1, w) {
                return Err("There is no room to stand there.".into());
            }
            return self.change(r, |g| {
                g.send_away(i)?;
                g.studio.meta.folk.push(PlanFolk {
                    x: to.0,
                    y: to.1,
                    fl: there,
                    ..f
                });
                Ok(())
            });
        }
        let whole = self.whole_thing(from.0, from.1);
        let at = whole[0];
        let (o, style) = self.at_get(at.0, at.1);
        if o == O_NONE {
            return Err("There is nothing there to move.".into());
        }
        if matches!(o, O_WALL | O_DOOR | O_PART) {
            return Err("That is part of what is built: erase it, and build anew.".into());
        }
        let res = if fl == 0 {
            self.map.res[idx(at.0, at.1)]
        } else {
            0
        };
        let sign = self.studio.sign_at(at.0, at.1).filter(|_| o == O_SIGN);
        // held by the tile it was taken by
        let to = (to.0 + at.0 - from.0, to.1 + at.1 - from.1);
        let a = Act::Thing {
            o,
            style: style & !FACE_S,
            res,
            turn: true,
            strew: false,
            water: matches!(o, O_BOAT | O_SHIP | O_WHEEL),
        };
        let turned = self.studio.turned;
        self.studio.turned = style & FACE_S != 0;
        let done = self.change(r, |g| {
            g.erase_thing(at.0, at.1)?;
            g.set_thing(a, to.0, to.1)?;
            if let Some(s) = sign.filter(|s| !s.is_empty()) {
                g.studio.meta.signs.push((to.0, to.1, s.to_string()));
            }
            Ok(())
        });
        self.studio.turned = turned;
        done
    }

    /// A tap while looking about: whoever stands there, to be made someone.
    fn ask_who(&mut self, (x, y): (i32, i32)) -> Res {
        let fl = self.view_fl(x, y);
        // (a figure is taller than its tile: the one just below will do)
        let who = [(0, 0), (1, 1), (1, 0), (0, 1)]
            .iter()
            .find_map(|(dx, dy)| {
                (1..self.ents.len()).find(|&i| {
                    let e = &self.ents[i];
                    !e.dead
                        && e.fl == fl
                        && matches!(e.k, EK::Npc(_))
                        && e.tile() == (x + dx, y + dy)
                })
            });
        let Some(i) = who else {
            return Ok(());
        };
        let Some(mut f) = self.planned(i).or_else(|| self.word_for(i)) else {
            return Ok(());
        };
        if f.info.name.is_empty() {
            f.info.name = self.ents[i].name.clone();
        }
        let p = Plan {
            folk: vec![f],
            ..Plan::default()
        };
        let id = self.ents[i].id as i32;
        self.studio.ask = Some(("person", id, 0, p.text()));
        Ok(())
    }

    /// Someone made over in the panel: `id <entity>`, then their line as
    /// the plan has it.
    fn keep_person(&mut self, text: &str) -> Res {
        let (head, rest) = text.split_once('\n').unwrap_or((text, ""));
        let id = head
            .trim_start_matches("person ")
            .trim()
            .parse()
            .unwrap_or(0);
        let (p, bad) = Plan::parse(rest);
        let (Some(f), true) = (p.folk.into_iter().next(), bad.is_empty()) else {
            return Err("That could not be kept.".into());
        };
        let Some(i) = self.find(id) else {
            return Err("They are no longer here.".into());
        };
        let name = &f.info.name;
        let other = self
            .studio
            .set_down
            .iter()
            .find(|s| s.0.info.name == *name && s.1 != id);
        if !name.is_empty() && other.is_some() {
            return Err(format!("There is a {name} already."));
        }
        let was = self.ents[i].name.clone();
        self.change((f.x, f.y, f.x, f.y), |g| {
            g.send_away(i)?;
            // the quests' forms go by the name
            if !f.info.name.is_empty() && was != f.info.name {
                for q in &mut g.studio.meta.quests {
                    script::form::renamed(&mut q.form, &was, &f.info.name);
                }
            }
            g.studio.meta.folk.push(f);
            Ok(())
        })
    }

    /// The name of the place by a tile, if it is near one.
    fn place_named(&self, (x, y): (i32, i32)) -> String {
        let near = (self.map.pois.iter())
            .map(|p| ((p.1 - x).abs().max((p.2 - y).abs()), p.0))
            .filter(|p| p.0 <= 6)
            .min();
        near.map_or(String::new(), |p| crate::pack::t(p.1).to_string())
    }

    /// The people there are to give a quest or have a part in one: those
    /// with a name of their own from the studio first, then the land's.
    pub fn people(&self) -> Vec<(String, i32, i32)> {
        let mut v: Vec<_> = (self.studio.set_down.iter())
            .filter(|s| !s.0.info.name.is_empty())
            .map(|s| (s.0.info.name.clone(), s.0.x, s.0.y))
            .collect();
        v.sort();
        v
    }

    /// Every quest there is, the world's own too; and whether it is one of
    /// the player's.
    fn quest_list(&self) -> Vec<(&PlanQuest, bool)> {
        let mine = &self.studio.meta.quests;
        let mut v: Vec<_> = (self.studio.base.quests.iter())
            .filter(|q| !mine.iter().any(|m| m.id == q.id))
            .map(|q| (q, false))
            .chain(
                mine.iter()
                    .filter(|q| !q.title.is_empty())
                    .map(|q| (q, true)),
            )
            .collect();
        v.sort_by_key(|q| q.0.id);
        v
    }
    /// Quest `id` as the plan writes it.
    pub fn quest_text(&self, id: u16) -> String {
        let q = self.quest_list().into_iter().find(|q| q.0.id == id);
        q.map_or(String::new(), |q| q.0.text())
    }

    fn keep_quest(&mut self, text: &str) -> Res {
        let (p, bad) = Plan::parse(text);
        let (Some(mut q), true) = (p.quests.into_iter().next(), bad.is_empty()) else {
            return Err("That quest could not be kept.".into());
        };
        if q.title.is_empty() {
            q.title = "A quest".into();
        }
        if !self.quest_list().iter().any(|o| o.0.id == q.id) {
            // (a number used before, by one thrown away)
            self.tales.forget(q.id);
        }
        self.change((0, 0, 0, 0), |g| {
            g.studio.meta.quests.retain(|o| o.id != q.id);
            g.studio.meta.quests.push(q);
            Ok(())
        })
    }
    fn drop_quest(&mut self, id: u16) -> Res {
        self.change((0, 0, 0, 0), |g| {
            let base = g.studio.base.quests.iter().any(|q| q.id == id);
            let m = &mut g.studio.meta.quests;
            m.retain(|q| q.id != id);
            if base {
                m.push(PlanQuest {
                    id,
                    ..PlanQuest::default()
                });
            }
            Ok(())
        })
    }

    /// The piece copied, as a plan: for the host to keep, and hand back.
    pub fn clip_text(&self) -> String {
        let Some(c) = &self.studio.clip else {
            return String::new();
        };
        let mut p = Plan {
            houses: c.houses.clone(),
            folk: c.folk.clone(),
            // its far corner, and the level it stands on
            places: vec![(c.w - 1, c.h - 1, c.lv.to_string())],
            ..Plan::default()
        };
        for (k, cell) in c.cells.iter().enumerate() {
            if let Some(cell) = cell {
                p.tiles.insert(idx(k as i32 % c.w, k as i32 / c.w), *cell);
            }
        }
        p.text()
    }

    pub fn take_clip(&mut self, text: &str) -> bool {
        let (p, bad) = Plan::parse(text);
        let Some(&(x, y, ref lv)) = p.places.first() else {
            return false;
        };
        let inside = |a: i32, b: i32| a <= x && b <= y;
        if !bad.is_empty()
            || x >= 64
            || y >= 64
            || !p
                .houses
                .iter()
                .all(|h| inside(h.x + h.w - 1, h.y + h.h - 1))
            || !p.folk.iter().all(|f| inside(f.x, f.y))
        {
            return false;
        }
        let lv = lv.parse().unwrap_or(0);
        let r = (0, 0, x, y);
        self.studio_cancel();
        self.studio.clip = Some(Clip {
            w: x + 1,
            h: y + 1,
            cells: tiles(r)
                .map(|(a, b)| p.tiles.get(&idx(a, b)).copied())
                .collect(),
            houses: p.houses,
            folk: p.folk,
            lv,
        });
        self.studio.tool = Tool::Paste;
        self.touch_ui();
        true
    }

    /// The piece copied, turned: what ran down to the right runs down to
    /// the left.
    fn turn_clip(&mut self) {
        let Some(c) = self.studio.clip.take() else {
            return;
        };
        let turned = |o: u8, style: u8| match o {
            // (the stairs are laid anew where it is set down)
            O_STAIRS | O_FLIGHT => (O_NONE, style),
            O_PARTWALL | O_ARCH => (o, style ^ PART_X),
            O_BOAT => (o, style ^ 0x10),
            _ if faces(o) => (o, style ^ FACE_S),
            _ => (o, style),
        };
        let mut n = Clip {
            w: c.h,
            h: c.w,
            lv: c.lv,
            ..Clip::default()
        };
        for y in 0..n.h {
            for x in 0..n.w {
                n.cells.push(c.cells[(x * c.w + y) as usize].map(|mut k| {
                    (k.o, k.style) = turned(k.o, k.style);
                    k
                }));
            }
        }
        n.houses = c
            .houses
            .into_iter()
            .map(|h| PlanHouse {
                x: h.y,
                y: h.x,
                w: h.h,
                h: h.w,
                part_of: h.part_of.map(|(x, y)| (y, x)),
                floors: h
                    .floors
                    .iter()
                    .map(|f| {
                        let mut g = Floor {
                            o: vec![],
                            style: vec![],
                        };
                        for y in 0..h.w {
                            for x in 0..h.h {
                                let k = (x * h.w + y) as usize;
                                let (o, s) = turned(f.o[k], f.style[k]);
                                g.o.push(o);
                                g.style.push(s);
                            }
                        }
                        g
                    })
                    .collect(),
                rugs: h
                    .rugs
                    .iter()
                    .map(|&(a, b, c, d, fl, pal)| (b, a, d, c, fl, pal))
                    .collect(),
                ..h
            })
            .collect();
        n.folk = c
            .folk
            .into_iter()
            .map(|f| PlanFolk {
                x: f.y,
                y: f.x,
                info: day_at(&f.info, |(x, y)| Some((y, x))),
                ..f
            })
            .collect();
        self.studio.clip = Some(n);
    }

    fn studio_pick(&mut self, (x, y): (i32, i32)) -> Res {
        let (tx, ty) = self.whole_thing(x, y)[0];
        let (o, style) = self.at_get(tx, ty);
        let res = self.map.res[idx(tx, ty)];
        let own = style & !FACE_S;
        if matches!(o, O_ART | O_ART_SOFT) {
            self.studio.chosen = Chosen::Art(res);
        } else {
            let of = |a: &Act| match *a {
                Act::Thing {
                    o: k,
                    style: s,
                    res: r,
                    turn,
                    ..
                } if k == o => {
                    let prop = matches!(o, O_PROP | O_PROP_SOFT);
                    (!prop || r == res) as i32 * (1 + (turn || s == own) as i32)
                }
                Act::Line { o: k, style: s } if k == o => {
                    1 + (s == own || o != O_FENCE && o != O_WALL) as i32
                }
                Act::Ground(t) if o == O_NONE && t == self.map.tile(x, y) => 1,
                Act::Door if o == O_DOOR => 1,
                Act::Sign if o == O_SIGN => 1,
                _ => 0,
            };
            let best = catalog()
                .iter()
                .enumerate()
                .map(|(k, t)| (of(&t.act), std::cmp::Reverse(k)))
                .max()
                .filter(|b| b.0 > 0);
            let Some((_, std::cmp::Reverse(k))) = best else {
                return Err("That is not among the things to build with.".into());
            };
            self.studio.chosen = Chosen::Item(k);
        }
        self.studio.turned = style & FACE_S != 0 && o != O_NONE;
        self.studio.tool = Tool::Item;
        Ok(())
    }

    fn studio_copy(&mut self, r: Rect) -> Res {
        let (w, h) = (r.2 - r.0 + 1, r.3 - r.1 + 1);
        if w * h > 64 * 64 {
            return Err("That is too much to carry: 64 by 64 tiles at the most.".into());
        }
        // whole houses only: one the edge cuts through is left out
        let inside =
            |b: &Building| b.x >= r.0 && b.y >= r.1 && b.x + b.w - 1 <= r.2 && b.y + b.h - 1 <= r.3;
        let map = &self.map;
        let whole: Vec<bool> = (0..map.buildings.len())
            .map(|k| {
                let h = map.house_of(k);
                inside(&map.buildings[k])
                    && inside(&map.buildings[h])
                    && (0..map.buildings.len())
                        .all(|j| map.house_of(j) != h || inside(&map.buildings[j]))
            })
            .collect();
        let own = |x, y| self.may_build(x, y).is_ok();
        let cells: Vec<Option<Cell>> = tiles(r)
            .map(|(x, y)| {
                let ok = own(x, y)
                    && map.tile(x, y) != T_VOID
                    && map.building_at(x, y).is_none_or(|b| whole[b]);
                ok.then(|| map.cell(idx(x, y)))
            })
            .collect();
        let shift = |(x, y): (i32, i32)| (x - r.0, y - r.1);
        let houses: Vec<PlanHouse> = (0..map.buildings.len())
            .filter(|&k| whole[k] && own(map.buildings[k].x, map.buildings[k].y))
            .map(|k| {
                let mut p = map.house_plan(k);
                (p.x, p.y) = shift((p.x, p.y));
                p.part_of = p.part_of.map(shift);
                for g in &mut p.rugs {
                    (g.0, g.1) = shift((g.0, g.1));
                    (g.2, g.3) = shift((g.2, g.3));
                }
                p
            })
            .collect();
        let mut folk = vec![];
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            if self.den_of(i).is_some() {
                continue;
            }
            let word = self.planned(i).or_else(|| self.word_for(i));
            let Some(mut f) = word.filter(|_| !e.dead) else {
                continue;
            };
            if f.x >= r.0 && f.y >= r.1 && f.x <= r.2 && f.y <= r.3 {
                (f.x, f.y) = shift((f.x, f.y));
                // (of their day, what they do within the piece)
                f.info = day_at(&f.info, |(x, y)| {
                    let inside = x >= r.0 && y >= r.1 && x <= r.2 && y <= r.3;
                    inside.then(|| shift((x, y)))
                });
                folk.push(f);
            }
        }
        for f in &self.studio.lairs {
            if f.x >= r.0 && f.y >= r.1 && f.x <= r.2 && f.y <= r.3 {
                let (x, y) = shift((f.x, f.y));
                folk.push(PlanFolk { x, y, ..f.clone() });
            }
        }
        // the level most of its land is on, to set it down by
        let mut n = [0; LV_MAX as usize + 1];
        for c in cells.iter().flatten() {
            if !matches!(c.t, T_WATER | T_MOUNT | T_BRIDGE) {
                n[c.lv.min(LV_MAX) as usize] += 1;
            }
        }
        let lv = (0..n.len()).max_by_key(|&k| n[k]).unwrap_or(0) as u8;
        let said = format!(
            "Copied {w} by {h}, {} houses. Tap to set it down.",
            houses.len()
        );
        self.studio.clip = Some(Clip {
            w,
            h,
            cells,
            houses,
            folk,
            lv,
        });
        self.studio.tool = Tool::Paste;
        self.studio_note(&said);
        Ok(())
    }

    /// Where a piece set down at (x, y) has its corner: it hangs from its
    /// middle.
    pub fn clip_corner(&self, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        let c = self.studio.clip.as_ref()?;
        Some((x - c.w / 2, y - c.h / 2))
    }

    pub fn clip_room(&self, at: (i32, i32)) -> Res {
        let Some(c) = &self.studio.clip else {
            return Err("Nothing is copied yet.".into());
        };
        let (cx, cy) = self.clip_corner(at).unwrap();
        for (k, cell) in c.cells.iter().enumerate() {
            let (x, y) = (cx + k as i32 % c.w, cy + k as i32 / c.w);
            if cell.is_none() {
                continue;
            }
            self.may_build(x, y)?;
            if self.map.building_at(x, y).is_some() {
                return Err("A house stands in the way.".into());
            }
            if self.map.tile(x, y) == T_VOID {
                return Err("There is nothing there to stand on.".into());
            }
        }
        Ok(())
    }

    fn studio_paste(&mut self, at: (i32, i32)) -> Res {
        self.clip_room(at)?;
        let c = self.studio.clip.clone().unwrap();
        let (cx, cy) = self.clip_corner(at).unwrap();
        // by the level the land has there
        let by = self.map.level(at.0, at.1) as i32 - c.lv as i32;
        self.change((cx - 1, cy - 1, cx + c.w, cy + c.h), |g| {
            for (k, cell) in c.cells.iter().enumerate() {
                let (x, y) = (cx + k as i32 % c.w, cy + k as i32 / c.w);
                let Some(cell) = cell else {
                    continue;
                };
                let wet = matches!(cell.t, T_WATER | T_BRIDGE);
                let lv = if wet {
                    cell.lv
                } else {
                    (cell.lv as i32 + by).clamp(0, LV_MAX as i32) as u8
                };
                g.clear_whole(x, y);
                g.write(idx(x, y), Cell { lv, ..*cell });
            }
            let shift = |(x, y): (i32, i32)| (x + cx, y + cy);
            let mut put: Vec<(usize, Option<(i32, i32)>)> = vec![];
            for h in &c.houses {
                let (x, y) = shift((h.x, h.y));
                let b = g.map.buildings.len();
                g.map.buildings.push(Building {
                    x,
                    y,
                    w: h.w,
                    h: h.h,
                    vendor: h.vendor,
                    style: h.style,
                    floors: h.floors.clone(),
                    part_of: None,
                });
                put.push((b, h.part_of.map(shift)));
                g.studio.meta.houses.insert(b);
                for &(x0, y0, x1, y1, fl, pal) in &h.rugs {
                    let ((x0, y0), (x1, y1)) = (shift((x0, y0)), shift((x1, y1)));
                    g.map.rugs.push(Rug {
                        b,
                        fl,
                        x0,
                        y0,
                        x1,
                        y1,
                        pal,
                    });
                }
            }
            let main: Vec<(usize, i32, i32)> = put
                .iter()
                .filter(|p| p.1.is_none())
                .map(|p| (p.0, g.map.buildings[p.0].x, g.map.buildings[p.0].y))
                .collect();
            for (b, of) in put {
                g.map.buildings[b].part_of =
                    of.and_then(|(x, y)| main.iter().find(|m| (m.1, m.2) == (x, y)).map(|m| m.0));
            }
            g.map.index_buildings();
            // (a piece turned has lost its stairs)
            for (b, ..) in main {
                let bd = &g.map.buildings[b];
                if bd.floors.first().is_some_and(|f| !f.o.contains(&O_STAIRS)) {
                    g.map.plan_stairs(b);
                }
            }
            for f in &c.folk {
                let (x, y) = shift((f.x, f.y));
                let info = day_at(&f.info, |p| Some(shift(p)));
                g.studio.meta.folk.push(PlanFolk {
                    x,
                    y,
                    info,
                    ..f.clone()
                });
            }
            Ok(())
        })
    }

    // ------------------------------------------------------------ the host

    /// A command from the studio's panel.
    pub fn studio_cmd(&mut self, s: &str) {
        let (word, rest) = s.split_once(':').unwrap_or((s, ""));
        if word == "enter" {
            if let Err(e) = self.studio_enter() {
                self.msg(&cap(&e), C_WARN);
            }
            return;
        }
        if !self.studio.on {
            return;
        }
        self.studio_cancel();
        let n: i32 = rest.parse().unwrap_or(0);
        let st = &mut self.studio;
        match word {
            "leave" => self.studio_leave(rest == "here"),
            "tool" => {
                if let Some(t) = TOOLS.iter().find(|t| t.1 == rest) {
                    st.tool = t.0;
                }
            }
            "item" if (n as usize) < catalog().len() => {
                st.chosen = Chosen::Item(n as usize);
                st.tool = Tool::Item;
            }
            "art" => {
                st.chosen = Chosen::Art(n as u8);
                st.tool = Tool::Item;
            }
            "turn" if st.tool == Tool::Paste => self.turn_clip(),
            "turn" => st.turned = !st.turned,
            "size" => st.size = n.clamp(1, 5),
            "dens" => st.dens = n.clamp(5, 100),
            "area" => st.area = !st.area,
            "roofs" => {
                st.roofs = !st.roofs;
                self.ground.stale_roofs();
            }
            "light" => st.dusk = !st.dusk,
            "up" => st.up = (n.max(0) as usize).min(STOREYS_MAX),
            "kind" => st.kind = n.clamp(0, R_LAST as i32) as u8,
            "shop" => {
                if HOUSE_STYLES.iter().any(|h| h.0 as i32 == n) {
                    st.shop = n as u8;
                }
            }
            "cover" => {
                let v: Vec<f32> = rest.split(':').filter_map(|v| v.parse().ok()).collect();
                if let [a, b, l] = v[..] {
                    let was = self.studio_mid_at();
                    self.studio.cover = (a, b, l);
                    // what was in the middle stays there
                    let now = self.studio_mid_at();
                    self.camx += (was.0 - now.0) / self.zoom;
                    self.camy += (was.1 - now.1) / self.zoom;
                }
            }
            "den" => st.den = n.clamp(1, DEN_MAX as i32) as usize,
            "undo" => self.studio_undo(true),
            "redo" => self.studio_undo(false),
            "floor" => {
                if let Err(e) = self.studio_floor(rest == "up") {
                    self.studio_note(&e);
                }
            }
            "say" => {
                // say:<sign|place>:x:y:words
                let v: Vec<&str> = rest.splitn(4, ':').collect();
                if let [what, x, y, text] = v[..] {
                    if let (Ok(x), Ok(y)) = (x.parse(), y.parse()) {
                        if let Err(e) = self.answer(what, x, y, text) {
                            self.studio_note(&e);
                        }
                    }
                }
            }
            "unsaid" => st.ask = None,
            "afresh" => {
                self.tales.forget(n as u16);
                self.studio_note("The quest is as if never heard of.");
            }
            "unquest" => {
                if let Err(e) = self.drop_quest(n as u16) {
                    self.studio_note(&e);
                }
            }
            "trade" => {
                if let Err(e) = self.trade_cmd(rest) {
                    self.studio_note(&e);
                }
            }
            "look" => {
                let v: Vec<i32> = rest.split(':').filter_map(|v| v.parse().ok()).collect();
                if let [x, y] = v[..] {
                    self.dev_tp(x, y);
                }
            }
            "draw" => {
                let e = self.keep_art(rest);
                if let Err(e) = e {
                    self.studio_note(&e);
                }
            }
            "undraw" => {
                st.my_art.retain(|a| a.id as i32 != n);
                st.saved += 1;
                self.sync_arts();
            }
            _ => {}
        }
        self.touch_ui();
    }

    /// Keep a picture drawn in the panel, given as the plan writes it.
    fn keep_art(&mut self, text: &str) -> Res {
        let (p, bad) = Plan::parse(text);
        let (Some(a), true) = (p.art.into_iter().next(), bad.is_empty()) else {
            return Err("That picture could not be kept.".into());
        };
        let id = a.id;
        let st = &mut self.studio;
        st.my_art.retain(|o| o.id != id);
        st.my_art.push(a);
        st.chosen = Chosen::Art(id);
        st.tool = Tool::Item;
        st.saved += 1;
        self.sync_arts();
        Ok(())
    }

    /// Picture `id` as the plan writes it.
    pub fn art_text(&self, id: u8) -> String {
        let a = self.studio.arts.iter().find(|a| a.id == id);
        a.map_or(String::new(), |a| a.text())
    }

    /// Take what the host hands over: a piece to set down, or a picture
    /// just drawn.
    pub fn studio_take(&mut self, text: &str) -> bool {
        let word = text.split(' ').next().unwrap_or("");
        if !matches!(word, "art" | "person" | "quest") {
            return self.take_clip(text);
        }
        if !self.studio.on {
            return false;
        }
        self.studio_cancel();
        let done = match word {
            "art" => self.keep_art(text),
            "person" => self.keep_person(text),
            _ => self.keep_quest(text),
        };
        if let Err(e) = &done {
            self.studio_note(e);
        }
        self.touch_ui();
        done.is_ok()
    }

    pub fn studio_json(&self) -> String {
        let st = &self.studio;
        if !st.on {
            return format!("{{\"on\":false,\"saved\":{}}}", st.saved);
        }
        let (item, art) = match st.chosen {
            Chosen::Item(k) => (k as i32, -1),
            Chosen::Art(id) => (-1, id as i32),
        };
        let tool = TOOLS.iter().find(|t| t.0 == st.tool).unwrap().1;
        let ask = match &st.ask {
            Some((w, x, y, s)) => format!("[{},{x},{y},{}]", esc(w), esc(s)),
            None => "null".into(),
        };
        let arts: Vec<String> = st
            .arts
            .iter()
            .map(|a| {
                let mine = st.my_art.iter().any(|m| m.id == a.id);
                format!(
                    "{{\"id\":{},\"name\":{},\"mine\":{mine},\"solid\":{}}}",
                    a.id,
                    esc(&a.name),
                    a.kind == ART_SOLID
                )
            })
            .collect();
        let quests: Vec<String> = (self.quest_list().iter())
            .map(|(q, mine)| {
                format!(
                    "{{\"id\":{},\"title\":{},\"mine\":{mine},\"form\":{},\"how\":{}}}",
                    q.id,
                    esc(&q.title),
                    !q.form.is_empty(),
                    self.tales.how(q.id)
                )
            })
            .collect();
        let people: Vec<String> = (self.people().iter())
            .map(|(n, x, y)| format!("[{},{x},{y}]", esc(n)))
            .collect();
        let styles: Vec<String> = HOUSE_STYLES
            .iter()
            .map(|(s, n)| format!("[{s},{}]", esc(n)))
            .collect();
        let kinds: Vec<String> = FURNISH
            .iter()
            .map(|(s, n)| format!("[{s},{}]", esc(n)))
            .collect();
        format!(
            "{{\"on\":true,\"saved\":{},\"tool\":{},\"item\":{item},\"art\":{art},\"turned\":{},\"size\":{},\"dens\":{},\"area\":{},\"roofs\":{},\"dusk\":{},\"up\":{},\"kind\":{},\"shop\":{},\"fl\":{},\"way\":{},\"undo\":{},\"redo\":{},\"clip\":{},\"den\":{},\"artn\":{},\"note\":[{},{}],\"ask\":{ask},\"arts\":[{}],\"quests\":[{}],\"people\":[{}],\"styles\":[{}],\"kinds\":[{}]}}",
            st.saved,
            esc(tool),
            st.turned,
            st.size,
            st.dens,
            st.area,
            st.roofs,
            st.dusk,
            st.up,
            st.kind,
            st.shop,
            st.fl,
            st.way() as u8,
            st.undo.len(),
            st.redo.len(),
            st.clip.is_some(),
            st.den,
            st.art_n,
            st.note_n,
            esc(&st.note),
            arts.join(","),
            quests.join(","),
            people.join(","),
            styles.join(","),
            kinds.join(",")
        )
    }
}

/// Can a thing be set facing one way or the other?
fn faces(o: u8) -> bool {
    static FACES: OnceLock<HashSet<u8>> = OnceLock::new();
    FACES
        .get_or_init(|| {
            let of = |t: &Thing| match t.act {
                Act::Thing { o, turn: true, .. } => Some(o),
                _ => None,
            };
            let art = [O_ART, O_ART_SOFT, O_PROP_SOFT];
            catalog().iter().filter_map(of).chain(art).collect()
        })
        .contains(&o)
}

/// What grows and lies about of itself: the brush may strew over it.
fn natural(o: u8) -> bool {
    matches!(
        o,
        O_TREE
            | O_BUSH
            | O_FLOWERS
            | O_MUSHROOM
            | O_BOULDER
            | O_BONES
            | O_CROP
            | O_VINE
            | O_BAMBOO
            | O_PROP_SOFT
            | O_CABBAGES
            | O_PUMPKINS
            | O_GRAVE
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Mason", false, 0, "warrior", [0, 0, 0]);
        g.w = 800.0;
        g.h = 600.0;
        g.apply_zoom();
        g.snap_camera();
        g
    }
    fn open_studio() -> Game {
        let mut g = game();
        assert!(!g.console("studio").starts_with('!'));
        assert!(g.studio.on);
        g
    }
    /// open, level, empty land `n` tiles a side, in the North
    fn meadow(g: &Game, n: i32) -> (i32, i32) {
        meadow_from(g, n, 0)
    }
    fn meadow_from(g: &Game, n: i32, first: usize) -> (i32, i32) {
        (first..N)
            .map(|i| (i as i32 % W, i as i32 / W))
            .find(|&(x, y)| {
                x > 20
                    && y > 20
                    && y < 200
                    && tiles((x, y, x + n - 1, y + n - 1)).all(|(a, b)| {
                        inb(a, b)
                            && matches!(g.map.tile(a, b), T_GRASS | T_DIRT)
                            && g.map.level(a, b) == g.map.level(x, y)
                            && g.map.building_at(a, b).is_none()
                            && !g.map.is_ramp(a, b)
                            && g.may_build(a, b).is_ok()
                            && !g.map.by_witch(a, b)
                    })
            })
            .expect("a meadow")
    }
    fn look_at(g: &mut Game, x: i32, y: i32) {
        g.dev_tp(x, y);
        g.studio_stand();
    }
    fn choose(g: &mut Game, name: &str) {
        let k = catalog().iter().position(|t| t.name == name);
        g.studio_cmd(&format!("item:{}", k.unwrap_or_else(|| panic!("{name}?"))));
    }
    fn act(g: &mut Game, name: &str, from: (i32, i32), to: (i32, i32)) -> Res {
        choose(g, name);
        let a = g.studio.act().unwrap();
        g.studio_do(a, from, to, from != to)
    }
    /// the world made again with the plan it has now
    fn again(g: &Game) -> Game {
        assert_eq!(hand_plan(&g.studio_text(false), true), "");
        let h = game();
        hand_plan("", true);
        h
    }
    fn screen(g: &Game, x: i32, y: i32) -> (f32, f32) {
        g.scr_h(x as f32, y as f32, g.map.surface(x, y))
    }
    fn world(g: &Game) -> (Vec<Cell>, Vec<Building>, Vec<Rug>) {
        (
            (0..N).map(|i| g.map.cell(i)).collect(),
            g.map.buildings.clone(),
            g.map.rugs.clone(),
        )
    }

    #[test]
    fn the_studio_holds_the_world_still_and_lets_the_player_back() {
        let mut g = game();
        let was = (g.ents[0].x, g.ents[0].y);
        let t = g.time;
        g.console("studio");
        for _ in 0..30 {
            g.update(0.1);
        }
        assert_eq!(g.time, t);
        g.studio_pan(-600.0, -300.0);
        assert_ne!((g.ents[0].x, g.ents[0].y), was, "the view goes about");
        // a save made meanwhile has the player where they were
        let line = format!("pos={},{}", was.0 as i32, was.1 as i32);
        assert!(g.save().contains(&line));
        g.console("studio");
        assert_eq!((g.ents[0].x, g.ents[0].y), was);
        assert!(!g.studio.on);
    }

    #[test]
    fn the_brush_paints_and_is_undone() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 12);
        look_at(&mut g, x + 6, y + 6);
        let before = world(&g).0;
        choose(&mut g, "Paving");
        let (ax, ay) = screen(&g, x + 3, y + 4);
        let (bx, by) = screen(&g, x + 8, y + 4);
        g.studio_down(ax, ay);
        g.studio_move(bx, by);
        g.studio_up(bx, by);
        for k in 3..=8 {
            assert_eq!(g.map.tile(x + k, y + 4), T_COBBLE);
        }
        assert!(again(&g).map.tile(x + 5, y + 4) == T_COBBLE);
        g.studio_cmd("undo");
        assert!(world(&g).0 == before);
        assert_eq!(g.studio_text(false), "plan 1\n");
        g.studio_cmd("redo");
        assert_eq!(g.map.tile(x + 5, y + 4), T_COBBLE);
        // a second finger down calls the stroke off
        choose(&mut g, "Water");
        g.studio_down(ax, ay);
        assert_eq!(g.map.tile(x + 3, y + 4), T_WATER);
        g.studio_cancel();
        assert_eq!(g.map.tile(x + 3, y + 4), T_COBBLE);
    }

    #[test]
    fn a_house_is_built_furnished_raised_and_kept() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 14);
        look_at(&mut g, x + 6, y + 6);
        let clean = world(&g);
        g.studio_cmd("up:1");
        act(&mut g, "Roman stucco", (x + 2, y + 2), (x + 9, y + 8)).unwrap();
        let b = g.map.building_at(x + 4, y + 4).expect("a house");
        assert_eq!(g.map.buildings[b].storeys(), 2);
        // another cannot be built through it
        assert!(act(&mut g, "Brick", (x + 6, y + 6), (x + 12, y + 12)).is_err());
        act(&mut g, "A storey more", (x + 4, y + 4), (x + 4, y + 4)).unwrap();
        act(&mut g, "Empty the rooms", (x + 4, y + 4), (x + 4, y + 4)).unwrap();
        // up on the first floor, a table
        g.studio_cmd("floor:up");
        assert_eq!(g.studio.fl, 1);
        let free = tiles((x + 2, y + 2, x + 9, y + 8))
            .find(|&(a, b)| g.map.obj_on(a, b, 1).0 == O_NONE)
            .unwrap();
        act(&mut g, "Table", free, free).unwrap();
        assert_eq!(g.map.obj_on(free.0, free.1, 1).0, O_TABLE);
        g.studio_cmd("floor:down");
        // a second door, in the west wall; none in a corner
        act(&mut g, "Door", (x + 2, y + 5), (x + 2, y + 5)).unwrap();
        assert!(act(&mut g, "Door", (x + 2, y + 2), (x + 2, y + 2)).is_err());
        act(&mut g, "Roman rug", (x + 4, y + 4), (x + 6, y + 6)).unwrap();
        act(&mut g, "Plaster", (x + 4, y + 4), (x + 4, y + 4)).unwrap();
        // the same when the world is made again
        let h = again(&g);
        let k = h.map.building_at(x + 4, y + 4).expect("still there");
        assert_eq!(h.map.house_plan(k), g.map.house_plan(b));
        let rug = (x + 4, y + 4, x + 6, y + 6, 0, 3);
        assert!(h.map.house_plan(k).rugs.contains(&rug));
        assert_eq!(h.map.obj_on(free.0, free.1, 1).0, O_TABLE);
        assert_eq!(h.map.obj(x + 2, y + 5), O_DOOR);
        assert!(h.map.passable_as(x + 5, y + 7, PERSON));
        // all of it undone, step by step
        let last = world(&g);
        let n = g.studio.undo.len();
        for _ in 0..n {
            g.studio_cmd("undo");
        }
        assert!(world(&g) == clean);
        for _ in 0..n {
            g.studio_cmd("redo");
        }
        assert!(world(&g) == last);
    }

    #[test]
    fn a_house_of_the_lands_own_comes_down_for_good() {
        let mut g = open_studio();
        let (k, b) = g
            .map
            .buildings
            .iter()
            .enumerate()
            .find(|(_, b)| b.vendor == V_SMITH && b.y < 200)
            .map(|(k, b)| (k, b.clone()))
            .unwrap();
        let (x, y) = (b.x + 3, b.y + 3);
        look_at(&mut g, x, y);
        let smiths = |g: &Game| {
            g.ents
                .iter()
                .filter(|e| !e.dead && e.k == EK::Npc(V_SMITH))
                .count()
        };
        let n = smiths(&g);
        act(&mut g, "Pull down", (x, y), (x, y)).unwrap();
        assert_eq!(g.map.building_at(x, y), None);
        assert_eq!(smiths(&g), n - 1, "the smith goes with the smithy");
        let mut h = again(&g);
        assert_eq!(h.map.building_at(x, y), None);
        assert_eq!(smiths(&h), n - 1);
        // the world goes on with a hole in the list of houses
        h.console("quake 2");
        h.console("tornado 5");
        for _ in 0..200 {
            h.update(0.05);
            h.render();
        }
        g.studio_cmd("undo");
        assert_eq!(g.map.building_at(x, y), Some(k));
        assert_eq!(smiths(&g), n);
    }

    #[test]
    fn a_street_is_copied_and_set_down() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 13);
        let (px, py) = meadow_from(&g, 13, idx(0, y + 13));
        look_at(&mut g, x + 6, y + 6);
        act(&mut g, "Smithy", (x + 5, y + 6), (x + 5, y + 6)).unwrap();
        act(&mut g, "Fountain", (x + 10, y + 3), (x + 10, y + 3)).unwrap();
        act(&mut g, "Long table", (x + 10, y + 7), (x + 10, y + 7)).unwrap();
        // (whatever strays in there is not part of it)
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        let folk = g.ents.len();
        g.studio_copy((x, y, x + 11, y + 9)).unwrap();
        let c = g.studio.clip.clone().unwrap();
        assert_eq!((c.houses.len(), c.folk.len()), (1, 1));
        let to = (px + 6, py + 5);
        look_at(&mut g, to.0, to.1);
        g.studio_paste(to).unwrap();
        let (cx, cy) = (px, py);
        for (a, b) in tiles((0, 0, 11, 9)) {
            let (p, q) = (
                g.map.cell(idx(x + a, y + b)),
                g.map.cell(idx(cx + a, cy + b)),
            );
            assert_eq!((p.t, p.o, p.style), (q.t, q.o, q.style));
        }
        assert_eq!(g.ents.len(), folk + 1, "and its smith");
        assert!(g.studio_paste(to).is_err(), "not twice");
        // half of a table takes the other half with it
        let (tx, ty) = (cx + 10, cy + 7);
        assert_eq!(g.map.obj(tx, ty - 1), O_PART);
        g.change((tx - 2, ty - 2, tx + 2, ty + 2), |g| g.erase_at(tx, ty - 1))
            .unwrap();
        assert_eq!(g.map.obj(tx, ty), O_NONE);
        let h = again(&g);
        assert!(h.map.building_at(cx + 4, cy + 3).is_some());
    }

    #[test]
    fn a_quarter_goes_up_and_every_door_is_reached() {
        for k in 0..QUARTERS.len() {
            let mut g = open_studio();
            let (x, y) = meadow(&g, 13);
            look_at(&mut g, x + 6, y + 6);
            let clean = world(&g);
            let n = g.map.buildings.len();
            let r = ((x, y), (x + 30, y + 27));
            act(&mut g, QUARTERS[k].0, r.0, r.1).unwrap();
            let made = g.map.buildings.len() - n;
            assert!(made >= 4, "{}: {made}", QUARTERS[k].0);
            // from the first door to all the others
            let doors: Vec<(i32, i32)> = g.map.buildings[n..]
                .iter()
                .map(|b| {
                    let y = b.y + b.h - 1;
                    let x = (b.x..b.x + b.w).find(|&x| g.map.obj(x, y) == O_DOOR);
                    (x.unwrap(), y + 1)
                })
                .collect();
            let w = Walker {
                fl: 0,
                ..g.walker(0)
            };
            let (ax, ay) = doors[0];
            let far = doors
                .iter()
                .filter(|d| **d != doors[0])
                .filter(|d| g.map.find_path_as(ax, ay, d.0, d.1, 0, w).is_none())
                .count();
            // (a river may run through it)
            assert!(far * 3 <= doors.len(), "{far} of {} cut off", doors.len());
            let h = again(&g);
            assert_eq!(h.map.buildings.len(), g.map.buildings.len());
            g.studio_cmd("undo");
            assert!(world(&g) == clean);
        }
    }

    #[test]
    fn a_den_fills_again_and_is_moved_and_taken_up() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 13);
        look_at(&mut g, x + 6, y + 6);
        for (a, b) in tiles((x, y, x + 12, y + 12)) {
            g.map.o[idx(a, b)] = O_NONE;
        }
        let orc = MONS.iter().position(|m| m.id == "orc").unwrap();
        g.studio_cmd("den:4");
        let (at, n) = ((x + 6, y + 6), g.spawners.len());
        g.studio_do(Act::Beast(orc), at, at, false).unwrap();
        g.render();
        let of = |g: &Game, n: usize| {
            let own = |e: &&Ent| !e.dead && e.spawner == n as i32;
            g.ents.iter().filter(own).count()
        };
        assert_eq!((g.spawners.len(), of(&g, n)), (n + 1, 4));
        // the same in the world made again; and the slain are replaced
        let mut h = again(&g);
        let k = h.spawners.len() - 1;
        assert!(h.spawners[k].den);
        assert_eq!(of(&h, k), 4);
        h.ents.retain(|e| e.spawner != k as i32);
        for _ in 0..4 {
            h.spawners[k].t = 0.0;
            h.update(0.05);
        }
        assert_eq!(of(&h, k), 4);
        // moved by any of its own, copied, and undone
        let i = (1..g.ents.len()).find(|&i| g.den_of(i).is_some()).unwrap();
        let from = g.ents[i].tile();
        g.studio_carry(from, (x + 3, y + 3)).unwrap();
        assert_eq!(g.studio.lairs[0].x, x + 3);
        g.studio_copy((x, y, x + 8, y + 8)).unwrap();
        let c = g.studio.clip.as_ref().unwrap();
        assert_eq!(c.folk.iter().filter(|f| f.who == "den:4:orc").count(), 1);
        g.change((x, y, x + 6, y + 6), |g| {
            g.ents.retain(|e| e.spawner != n as i32);
            g.erase_at(x + 3, y + 3)
        })
        .unwrap();
        assert_eq!((g.spawners.len(), of(&g, n)), (n, 0));
        g.studio_cmd("undo");
        assert_eq!(of(&g, n), 4);
    }

    #[test]
    fn pictures_move_and_give_light() {
        let mut g = open_studio();
        let text = "art 5 2 2 0 solid:2:4:glow A flame\npx ffff\npx ....\npx ....\npx ffff\n";
        assert!(g.studio_take(text));
        assert_eq!(g.art_text(5), text);
        g.render();
        let st = &g.studio;
        assert_eq!(st.art_at[0].len(), 2);
        assert!(st.art_glow[0].is_some());
        assert!(!g.studio_take("art 6 2 2 0 solid:99:4 Too many\npx ffff\n"));
        // as many and as large as may be: what has no room is left out
        let big = PlanArt {
            w: 128,
            h: 128,
            frames: 8,
            px: vec![Some(1); 128 * 128 * 8],
            ..g.studio.arts[0].clone()
        };
        let (at, tall) = bake::art::lay_out(&vec![big; 80]);
        assert!(tall <= 4096);
        assert_eq!(at.iter().filter(|a| a.len() == 8).count(), 64);
    }

    #[test]
    fn themed_rooms_have_what_makes_them() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 13);
        look_at(&mut g, x + 6, y + 6);
        act(&mut g, "Brick", (x + 1, y + 1), (x + 10, y + 8)).unwrap();
        for (kind, o) in [
            ("a tavern", O_FIREPLACE),
            ("a smithy", O_FORGE),
            ("a chapel", O_ANKH),
            ("a library", O_SHELF),
            ("a crypt", O_COFFIN),
            ("barracks", O_BED),
            ("a great hall", O_THRONE),
            ("an alchemist's", O_CAULDRON),
            ("baths", O_TUB),
        ] {
            let at = (x + 5, y + 5);
            act(&mut g, &format!("Furnish as {kind}"), at, at).unwrap();
            let n = tiles((x + 1, y + 1, x + 10, y + 8))
                .filter(|&(a, b)| g.map.obj(a, b) == o)
                .count();
            assert!(n > 0, "{kind}");
            g.render();
        }
    }

    #[test]
    fn things_and_folk_are_moved() {
        let mut g = open_studio();
        // (nothing wild to be standing where things are put)
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        let (x, y) = meadow(&g, 13);
        look_at(&mut g, x + 6, y + 6);
        g.studio_cmd("turn");
        act(&mut g, "Cart", (x + 5, y + 5), (x + 5, y + 5)).unwrap();
        // taken by its hinder half
        g.studio_carry((x + 4, y + 5), (x + 8, y + 9)).unwrap();
        assert_eq!(g.map.obj(x + 5, y + 5), O_NONE);
        assert_eq!(g.map.obj(x + 9, y + 9), O_CART);
        assert_eq!(g.map.obj(x + 8, y + 9), O_PART);
        g.studio_cmd(&format!("say:sign:{}:{}:Inn", x + 2, y + 2));
        g.studio_carry((x + 2, y + 2), (x + 3, y + 6)).unwrap();
        assert_eq!(g.studio.sign_at(x + 3, y + 6), Some("Inn"));
        assert_eq!(g.studio.sign_at(x + 2, y + 2), None);
        act(&mut g, "Guard", (x + 1, y + 1), (x + 1, y + 1)).unwrap();
        g.studio_carry((x + 1, y + 1), (x + 1, y + 7)).unwrap();
        assert_eq!(g.studio.meta.folk.len(), 1);
        assert_eq!(g.studio.meta.folk[0].y, y + 7);
        assert!(g.studio_carry((x + 11, y), (x + 1, y + 7)).is_err());
    }

    #[test]
    fn a_piece_is_kept_turned_and_set_down() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 13);
        let (px, py) = meadow_from(&g, 13, idx(0, y + 13));
        look_at(&mut g, x + 6, y + 6);
        g.studio_cmd("up:2");
        act(&mut g, "Brick", (x + 1, y + 1), (x + 9, y + 7)).unwrap();
        g.studio_copy((x, y, x + 10, y + 8)).unwrap();
        let text = g.clip_text();
        g.studio.clip = None;
        assert!(g.take_clip(&text));
        assert_eq!(g.clip_text(), text);
        assert!(!g.take_clip("plan 1\n"));
        g.studio_cmd("turn");
        g.studio_cmd("turn");
        g.studio_cmd("turn");
        look_at(&mut g, px + 4, py + 5);
        g.studio_paste((px + 4, py + 5)).unwrap();
        let b = g.map.buildings.len() - 1;
        let bd = &g.map.buildings[b];
        assert_eq!((bd.w, bd.h, bd.floors.len()), (7, 9, 2));
        assert_eq!(g.map.flights(b).len(), 2);
        // its door is in the wall it was turned to
        let east = bd.x + bd.w - 1;
        assert!((bd.y..bd.y + bd.h).any(|y| g.map.obj(east, y) == O_DOOR));
    }

    /// A tap while looking about asks who stands there; a drag does not.
    #[test]
    fn someone_tapped_is_asked_after() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 6);
        look_at(&mut g, x, y);
        act(&mut g, "Banker", (x + 2, y + 2), (x + 2, y + 2)).unwrap();
        g.studio_cmd("tool:look");
        let (sx, sy) = screen(&g, x + 2, y + 2);
        g.studio_down(sx, sy);
        g.studio_move(sx + 3.0, sy + 2.0);
        g.studio_up(sx + 3.0, sy + 2.0);
        let ask = g.studio.ask.clone().expect("someone is there");
        assert_eq!(ask.0, "person");
        assert!(
            ask.3
                .contains(&format!("folk npc:4 {} {} 0 | ", x + 2, y + 2)),
            "{}",
            ask.3
        );
        g.studio_cmd("unsaid");
        g.studio_down(sx, sy);
        g.studio_move(sx + 40.0, sy);
        g.studio_up(sx + 40.0, sy);
        assert!(g.studio.ask.is_none());
        g.studio_cmd("tool:spot");
        g.studio_down(sx, sy);
        g.studio_up(sx, sy);
        assert_eq!(g.studio.ask.as_ref().unwrap().0, "spot");
    }

    #[test]
    fn folk_signs_names_and_pictures_are_kept() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 10);
        look_at(&mut g, x + 4, y + 4);
        act(&mut g, "Guard", (x + 2, y + 2), (x + 2, y + 2)).unwrap();
        g.studio_cmd(&format!("say:sign:{}:{}:The Broken Oar", x + 4, y + 4));
        g.studio_cmd(&format!("say:place:{}:{}:New Town", x + 5, y + 5));
        assert_eq!(g.studio.sign_at(x + 4, y + 4), Some("The Broken Oar"));
        g.studio_cmd("draw:art 7 2 2 0 soft A mark\npx ff..\npx 0102\n");
        assert_eq!(g.studio.act().map(|a| a.way()), Some(Way::Brush));
        let a = g.studio.act().unwrap();
        g.studio_do(a, (x + 6, y + 6), (x + 6, y + 6), false)
            .unwrap();
        g.render();
        assert!(g.studio.art_id.is_some());
        let mut h = again(&g);
        assert_eq!(h.studio.sign_at(x + 4, y + 4), Some("The Broken Oar"));
        assert!(h.map.pois.contains(&("New Town", x + 5, y + 5)));
        assert_eq!(h.map.obj(x + 6, y + 6), O_ART_SOFT);
        assert_eq!(h.studio.arts.len(), 1);
        let guard = |g: &Game| g.ents.iter().any(|e| e.home == (x + 2, y + 2));
        assert!(guard(&h));
        // rubbed out again, he is gone from the plan
        h.console("studio");
        look_at(&mut h, x + 4, y + 4);
        h.change((x, y, x + 4, y + 4), |g| g.erase_at(x + 2, y + 2))
            .unwrap();
        assert!(!guard(&h));
        assert!(!h.studio_text(false).contains("folk"));
    }

    /// Everything in the catalogue can be tried anywhere, drawn, and undone
    /// without harm.
    #[test]
    fn everything_can_be_tried() {
        let mut g = open_studio();
        let (x, y) = meadow(&g, 16);
        look_at(&mut g, x + 8, y + 8);
        let was = world(&g);
        for (k, t) in catalog().iter().enumerate() {
            g.studio_cmd(&format!("item:{k}"));
            g.studio_thumb(k);
            let pictured = !matches!(t.act, Act::Folk(_) | Act::Beast(_));
            assert_eq!(!g.studio.thumb.cmd.is_empty(), pictured, "{}", t.name);
            for (from, to) in [
                ((x + 3, y + 3), (x + 9, y + 9)),
                ((x + 5, y + 5), (x + 5, y + 5)),
            ] {
                let _ = g.studio_do(t.act, from, to, from != to);
                g.render();
            }
        }
        assert!(g.studio_json().contains("\"on\":true"));
        while !g.studio.undo.is_empty() {
            g.studio_cmd("undo");
        }
        // (two hundred steps are kept, and there are fewer than that here
        // that did anything, or the first of them stand)
        if g.studio_text(false) == "plan 1\n" {
            assert!(world(&g) == was);
        }
    }
}
