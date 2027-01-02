//! The economy: towns that make goods out of goods, keep a real store of
//! them, and send one another what is dear there and cheap here. The
//! four cities of China (`world/china.rs`), and over the sea from their
//! port, Velaquara (`world/vela.rs`); the North, and Hrimland; the warm
//! lands and Rome; the Burning Sea, and Nyanza.
//!
//! One **production matrix** (`USES`) says what is used up in making a unit
//! of each good, and `WORK` how many days of work it takes. From what the
//! towns' people want (`d`) the guilds reckon all that must be made (`x`),
//! the goods used up on the way counted in: x = A x + d (Leontief's sum).
//!
//! Once each game day (`Economy::step`):
//!
//! 1. **want**: what each town's people, and the ships in port, ask for;
//! 2. **plan**: the matrix turns that, and what is wanting in the stores,
//!    into orders, shared out to the towns by what each can make;
//! 3. **make**: as far as hands, kilns and fields, and the inputs in store go;
//! 4. **consume**: what the people eat and use leaves the store, and where
//!    bread is short some of them leave, to come back when there is enough;
//! 5. **price**: toward the cost of the making times how scarce it is;
//! 6. **send**: goods go to where they fetch more than here and the freight.
//!
//! The lamps of the North burn **whale oil**, boiled at Skarvik in Hrimland
//! and brought over the fell by sledge: a mine wants light as much as a street.
//!
//! From the Bonemarch come furs, down from Hargath, and **red pots** out of the
//! Kiln. The oil of Skarvik is sent in them, and moonpetals wilt in anything
//! else: so there is one fire a long way off that a good deal hangs upon.
//!
//! **Herbs** grow in the hills, the woods and by the lakes, and the alchemists of
//! the greater towns boil **potions** of them, over a fire, in glass where there
//! is glass. A **fever** empties their shelves, and goes on to other towns with
//! the caravans (`economy/fever.rs`); and whoever can use a mortar
//! (`game/alchemy.rs`) may fill them again, and be paid for it.
//!
//! Some goods are one people's own. Nobody but the dwarves of Karak Dhum
//! brings up **mythril**, and nobody but the elves can work it into
//! **moonsilver**: half a bar goes into each, and starglass with it. So the
//! two, who do not speak of one another, cannot do without each other.
//!
//! Now and then something goes wrong (`KINDS`): a drought, a flood, rebels
//! on a road. What is made, what is asked for and which ways are open change
//! while it lasts, and the rest follows.
//!
//! **Money** goes the other way to the goods. Whoever a load comes in to pays
//! for it, whoever sent it is paid, and what is lost on the road nobody pays
//! for. A town with a full purse (`Town::gold` over `par`) buys more and all
//! is a little dearer there, so that goods come and the money goes out again;
//! one with an empty purse buys less, sells cheaper, and is paid for it; one
//! deep in debt has no credit for anything but bread. So no town drains the
//! rest for good (Hume's old answer to that); and a great city that eats more
//! than it makes lives on the rents of the others (`Town::rent`). Which are
//! rich and which
//! are poor just now is to be seen in the streets (`game/purse.rs`).
//!
//! It is plain numbers, kept in the save; the only chance in it is what goes
//! wrong and when, drawn from the world's seed.

use crate::data::ItemDef;

pub mod council;
pub mod fever;
pub mod origin;
pub mod plea;
pub mod polity;
pub mod war;
use council::{Odds, Seat};
use fever::{Fever, FEVER};
use polity::Polity;

pub const GOODS: usize = 28;
/// the towns of the world as it is made, and with room for those founded in
/// the studio (`FOUNDED` on)
pub const FOUNDED: usize = 27;
pub const TOWNS: usize = 31;
/// the most families a founded town draws beyond those it began with
pub const GROWN_MOST: u8 = 10;
pub const GRAIN: usize = 0;
pub const SILK: usize = 1;
pub const TEA: usize = 2;
pub const TIMBER: usize = 3;
pub const PORCELAIN: usize = 4;
pub const IRON: usize = 5;
pub const CARTS: usize = 6;
pub const GLASS: usize = 7;
pub const SALT: usize = 8;
pub const WOOL: usize = 9;
pub const SPICE: usize = 10;
pub const COTTON: usize = 11;
pub const INCENSE: usize = 12;
pub const OIL: usize = 13;
pub const WINE: usize = 14;
pub const EMBER: usize = 15;
pub const FURS: usize = 16;
pub const AMBER: usize = 17;
pub const GOLD: usize = 18;
pub const PETAL: usize = 19;
pub const STAR: usize = 20;
pub const MYTHRIL: usize = 21;
pub const MOONSILVER: usize = 22;
pub const CLOCKS: usize = 23;
pub const WHALE: usize = 24;
pub const REDWARE: usize = 25;
pub const HERBS: usize = 26;
pub const POTIONS: usize = 27;
pub type Goods = [f32; GOODS];

pub const GOOD_NAMES: [&str; GOODS] = [
    "grain",
    "silk",
    "tea",
    "clay & wood",
    "porcelain",
    "iron & tools",
    "boats & carts",
    "glass",
    "salt",
    "wool",
    "spices",
    "cotton",
    "incense",
    "olive oil",
    "wine",
    "emberspice",
    "furs",
    "amber",
    "gold",
    "moonpetals",
    "starglass",
    "mythril",
    "moonsilver",
    "dwarf clocks",
    "whale oil",
    "red pots",
    "herbs",
    "potions",
];
/// The towns: China's four and Velaquara, the North's four, and the five of
/// the warm lands: two of the tropics, the desert's, and Rome and its port;
/// Hrimland's, the Burning Sea's three, Nyanza's two, the elves' three, Hrimland's second,
/// and the Bonemarch's three. (To be
/// told of by `name`, which knows what a pack calls them.)
pub const TOWN_NAMES: [&str; FOUNDED] = [
    "Chang'an",
    "Suzhou",
    "Jingdezhen",
    "Quanzhou",
    "Velaquara",
    "Town",
    "Duskhold",
    "Village",
    "Karak Dhum",
    "Suryagarh",
    "Kanakpur",
    "Shabwa",
    "Roma",
    "Ostia",
    "Hrafnvik",
    "Zafaran",
    "Milh",
    "Hajar",
    "Dzimba",
    "Samaki",
    "Elf valley",
    "Elf wood",
    "Elf haven",
    "Skarvik",
    "Hargath",
    "Zhurr",
    "The Kiln",
];
/// the first of the North's
pub const TOWN: usize = 5;
pub const DUSKHOLD: usize = 6;
pub const VILLAGE: usize = 7;
pub const KARAK: usize = 8;
/// the first of the warm lands': the tropics' two, the desert's, and Rome's
pub const SURYA: usize = 9;
pub const KANAK: usize = 10;
pub const SHABWA: usize = 11;
pub const ROMA: usize = 12;
pub const OSTIA: usize = 13;
/// Hrimland's; the Burning Sea's three; and Nyanza's two
pub const HRAFN: usize = 14;
pub const ZAFARAN: usize = 15;
pub const MILH: usize = 16;
pub const HAJAR: usize = 17;
pub const DZIMBA: usize = 18;
pub const SAMAKI: usize = 19;
/// and the elves': the valley, the wood, the haven
pub const VALE: usize = 20;
pub const WOOD: usize = 21;
pub const HAVEN: usize = 22;
/// and Hrimland's other, under its cliff
pub const SKARV: usize = 23;
/// the Bonemarch's: the clan's hold, the red city, and the Kiln
pub const HARG: usize = 24;
pub const ZHURR: usize = 25;
pub const KILN: usize = 26;
/// The four parts of the world that trade within themselves: the empire and
/// the southern sea; the North, with Hrimland and the Bonemarch through their
/// moongates; Rome, the
/// tropics and the desert, joined by the ships from Ostia to Kanakpur and the
/// camels that go through the moongate to Shabwa; and the Burning Sea and
/// Nyanza, salt going the one way through theirs and gold the other. Nothing
/// goes from the one to the other but what somebody carries.
pub const REGIONS: usize = 4;
/// The lands goods go about on foot, and the part of the world each is of:
/// China, Velaquara, the North, the tropics, the desert, Rome, Hrimland, the
/// Burning Sea, Nyanza, the elves' three towns, which lie in the North, and the
/// Bonemarch, which one comes to from there.
pub const LANDS: [usize; 11] = [0, 0, 1, 2, 2, 2, 1, 3, 3, 1, 1];
pub const DESERT: usize = 4;
pub const HRIM: usize = 6;
pub const ERG: usize = 7;
pub const NYANZA: usize = 8;
pub const ELVES: usize = 9;
pub const MARCH: usize = 10;
pub fn region_of(t: usize) -> usize {
    LANDS[land_of(t)]
}
pub fn land_of(t: usize) -> usize {
    match t {
        ..VELA => 0,
        VELA => 1,
        ..SURYA => 2,
        ..SHABWA => 3,
        SHABWA => DESERT,
        ..HRAFN => 5,
        HRAFN => HRIM,
        ..DZIMBA => ERG,
        ..VALE => NYANZA,
        ..SKARV => ELVES,
        SKARV => HRIM,
        ..FOUNDED => MARCH,
        _ => book().found[t - FOUNDED].as_ref().map_or(2, |m| m.land),
    }
}
/// The pairs of lands with a moongate between them that goods go through.
pub const GATED: [(usize, usize); 4] = [(3, DESERT), (2, HRIM), (ERG, NYANZA), (2, MARCH)];
/// A town's number in a save. The first saves knew fourteen towns, and four
/// founded in the studio after them; those made since come after these there,
/// though here they stand before them.
pub fn kept_as(t: usize) -> usize {
    match t {
        ..HRAFN => t,
        ..FOUNDED => t + TOWNS - FOUNDED,
        _ => t - (FOUNDED - HRAFN),
    }
}
/// And the town that was kept as that.
pub fn kept_town(k: usize) -> usize {
    const SLOTS: usize = TOWNS - FOUNDED;
    match k {
        ..HRAFN => k,
        k if k < HRAFN + SLOTS => k + FOUNDED - HRAFN,
        k if k < TOWNS => k - SLOTS,
        _ => TOWNS,
    }
}
/// Could there be a road between two towns? (To the desert, to Hrimland, to
/// Nyanza and to the Bonemarch it is through the moongate.)
pub fn may_road(a: usize, b: usize) -> bool {
    let (p, q) = (land_of(a), land_of(b));
    a != b && (p == q || GATED.contains(&(p.min(q), p.max(q))) || ROAD[a][b].1 > 0)
}
/// The towns of one part of the world, those founded there too.
pub fn towns_of(region: usize) -> Vec<usize> {
    (0..TOWNS)
        .filter(|&t| there(t) && region_of(t) == region)
        .collect()
}
/// Is there such a town?
pub fn there(t: usize) -> bool {
    t < FOUNDED || t < TOWNS && book().found[t - FOUNDED].is_some()
}
/// What a town is called, in the middle of a sentence.
pub fn name(t: usize) -> String {
    if t >= FOUNDED {
        return (book().found[t - FOUNDED].as_ref()).map_or("nowhere".into(), |m| m.name.clone());
    }
    let s = crate::pack::t(TOWN_NAMES[t]);
    match t {
        TOWN | VILLAGE if s == TOWN_NAMES[t] => format!("the {}", s.to_lowercase()),
        _ => s,
    }
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    (c.next()).map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}
/// over the sea from the rest, and joined to them only by ship
pub const VELA: usize = 4;
pub const PORT: usize = 3;
/// The ways over the open sea, which is on no map.
pub const SEAS: [(usize, usize); 2] = [(PORT, VELA), (KANAK, OSTIA)];
pub fn over_sea(a: usize, b: usize) -> bool {
    SEAS.contains(&(a.min(b), a.max(b)))
}

/// `USES[j][i]`: how much of good i is used up in making one of good j.
/// (Glass is sand, and the ash of seaweed and a great deal of firewood; oil and
/// wine go in jars of clay.)
pub const USES: [Goods; GOODS] = [
    [
        0.1, 0.0, 0.0, 0.0, 0.0, 0.02, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.3, 0.0, 0.0, 0.1, 0.0, 0.03, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.15, 0.0, 0.0, 0.1, 0.0, 0.02, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.0, 0.0, 0.0, 0.0, 0.0, 0.06, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.1, 0.0, 0.0, 0.6, 0.0, 0.02, 0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.05, 0.0, 0.0, 0.5, 0.0, 0.1, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.0, 0.02, 0.0, 0.45, 0.0, 0.15, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.1, 0.0, 0.0, 0.5, 0.0, 0.03, 0.04, 0.0, 0.15, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.05, 0.0, 0.0, 0.12, 0.0, 0.02, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.15, 0.0, 0.0, 0.0, 0.0, 0.02, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.12, 0.0, 0.0, 0.03, 0.0, 0.02, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.12, 0.0, 0.0, 0.0, 0.0, 0.02, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.1, 0.0, 0.0, 0.02, 0.0, 0.01, 0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.08, 0.0, 0.0, 0.1, 0.0, 0.03, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.08, 0.0, 0.0, 0.14, 0.0, 0.03, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.1, 0.0, 0.0, 0.02, 0.0, 0.02, 0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.08, 0.0, 0.0, 0.0, 0.0, 0.03, 0.03, 0.0, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.08, 0.0, 0.0, 0.0, 0.0, 0.03, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.1, 0.0, 0.0, 0.25, 0.0, 0.08, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.08, 0.0, 0.0, 0.0, 0.0, 0.0, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.12, 0.0, 0.0,
    ],
    [
        0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.02, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.1, 0.0, 0.0, 0.35, 0.0, 0.15, 0.04, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.06, 0.0, 0.0, 0.0,
    ],
    [
        0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.15, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.0, 0.0, 0.0, 0.1, 0.0, 0.3, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.03, 0.0, 0.0, 0.05, 0.0, 0.0, 0.0,
    ],
    [
        0.0, 0.0, 0.0, 0.12, 0.0, 0.0, 0.05, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.03, 0.0, 0.0,
    ],
    [
        0.08, 0.0, 0.0, 0.55, 0.0, 0.02, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.05, 0.0, 0.0, 0.0, 0.0, 0.02, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        0.0, 0.0, 0.0, 0.2, 0.0, 0.02, 0.02, 0.12, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.6, 0.0,
    ],
];
/// days of work in the making of one of each
pub const WORK: Goods = [
    0.5, 1.6, 0.7, 0.4, 1.1, 0.9, 1.0, 1.2, 0.45, 0.6, 0.9, 0.65, 1.3, 0.7, 0.7, 1.4, 1.0, 1.5,
    2.2, 1.6, 3.2, 3.2, 2.6, 2.4, 1.2, 0.8, 0.7, 1.3,
];

/// the most a town makes of each good in a day, its people all there
const CAP: [Goods; FOUNDED] = [
    [
        52.0, 2.0, 0.0, 9.0, 0.0, 15.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.0,
    ],
    [
        78.0, 14.0, 4.0, 7.0, 0.0, 2.0, 3.0, 0.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0, 0.0,
    ],
    [
        14.0, 0.0, 14.0, 26.0, 14.0, 2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9.0, 0.0,
    ],
    [
        32.0, 0.0, 7.0, 7.0, 0.0, 4.0, 9.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0,
    ],
    [
        27.0, 0.0, 0.0, 13.0, 0.0, 2.0, 6.0, 11.0, 16.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.5, 3.0,
    ],
    [
        48.0, 0.0, 0.0, 8.0, 0.0, 2.0, 3.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 2.0,
    ],
    [
        28.0, 0.0, 0.0, 6.0, 0.0, 7.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.4,
    ],
    [
        46.0, 0.0, 0.0, 8.0, 0.0, 0.0, 1.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 7.0, 0.0,
    ],
    [
        9.0, 0.0, 0.0, 11.0, 0.0, 14.0, 2.0, 0.0, 5.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 2.4, 0.0, 2.2, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        52.0, 0.0, 0.0, 13.0, 0.0, 8.0, 4.0, 0.0, 0.0, 0.0, 6.0, 12.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 2.0,
    ],
    [
        44.0, 0.0, 0.0, 9.0, 0.0, 2.0, 6.0, 0.0, 8.0, 0.0, 16.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 8.0, 4.0,
    ],
    [
        22.0, 0.0, 0.0, 4.0, 0.0, 2.0, 1.0, 0.0, 6.0, 4.0, 0.0, 0.0, 18.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0,
    ],
    [
        20.0, 0.0, 0.0, 10.0, 0.0, 9.0, 4.0, 6.0, 0.0, 9.0, 0.0, 0.0, 0.0, 6.0, 9.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0, 3.4,
    ],
    [
        58.0, 0.0, 0.0, 11.0, 0.0, 3.0, 7.0, 2.0, 5.0, 0.0, 0.0, 0.0, 0.0, 10.0, 4.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0,
    ],
    [
        16.0, 0.0, 0.0, 17.0, 0.0, 3.0, 5.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9.0, 6.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        48.0, 0.0, 0.0, 6.0, 0.0, 3.0, 5.0, 0.0, 0.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0, 13.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 3.2,
    ],
    [
        20.0, 0.0, 0.0, 4.0, 0.0, 1.0, 2.0, 2.0, 26.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        26.0, 0.0, 0.0, 5.0, 0.0, 11.0, 3.0, 8.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        66.0, 0.0, 0.0, 17.0, 0.0, 8.0, 3.0, 0.0, 0.0, 0.0, 0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 8.0, 0.0,
    ],
    [
        40.0, 0.0, 0.0, 10.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 1.6,
    ],
    [
        20.0, 0.0, 0.0, 5.0, 0.0, 0.0, 1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 1.6,
    ],
    [
        25.5, 0.0, 0.0, 9.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 6.0, 1.2,
    ],
    [
        18.0, 0.0, 0.0, 5.0, 0.0, 0.0, 4.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 2.6, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        13.0, 0.0, 0.0, 4.0, 0.0, 0.0, 3.0, 0.0, 0.9, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0,
    ],
    [
        17.0, 0.0, 0.0, 13.0, 0.0, 2.0, 2.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 7.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        46.0, 0.0, 0.0, 7.0, 0.0, 9.0, 5.0, 0.0, 5.5, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ],
    [
        11.0, 0.0, 0.0, 17.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 12.0, 0.0, 0.0,
    ],
];
/// what its people ask for in a day
const WANT: [Goods; FOUNDED] = [
    [
        40.0, 4.0, 5.0, 2.0, 2.5, 2.4, 1.0, 0.9, 2.0, 0.0, 0.4, 0.0, 0.4, 0.0, 0.0, 0.5, 0.6, 0.4,
        0.8, 0.2, 0.2, 0.1, 0.3, 0.3, 0.4, 0.1, 0.8, 1.4,
    ],
    [
        27.0, 2.0, 3.5, 1.2, 1.5, 1.5, 0.8, 0.6, 1.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2, 0.2, 0.2,
        0.3, 0.2, 0.1, 0.1, 0.2, 0.2, 0.2, 0.0, 0.5, 0.9,
    ],
    [
        11.0, 0.6, 1.5, 0.8, 0.6, 0.8, 0.4, 0.2, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.0, 0.0,
        0.2, 0.0, 0.1, 0.0, 0.1, 0.1, 0.1, 0.0, 0.3, 0.4,
    ],
    [
        22.0, 1.4, 2.5, 1.0, 1.0, 1.3, 0.8, 0.5, 1.0, 0.0, 0.2, 0.0, 0.2, 0.0, 0.0, 0.3, 0.1, 0.1,
        0.3, 0.1, 0.1, 0.1, 0.1, 0.2, 0.2, 0.0, 0.4, 0.8,
    ],
    [
        24.0, 2.2, 2.8, 1.5, 2.0, 1.5, 1.0, 1.6, 1.6, 0.0, 0.4, 0.4, 0.1, 0.2, 0.4, 0.5, 0.2, 0.3,
        0.6, 0.4, 0.4, 0.1, 0.3, 0.5, 0.5, 0.1, 0.5, 0.9,
    ],
    [
        18.0, 0.2, 0.2, 1.5, 0.1, 1.1, 0.6, 0.1, 1.0, 1.3, 0.1, 0.0, 0.0, 0.0, 0.2, 0.1, 0.9, 0.1,
        0.1, 0.4, 0.1, 0.1, 0.05, 0.2, 1.5, 0.8, 0.5, 0.7,
    ],
    [
        26.0, 0.4, 0.3, 2.0, 0.3, 2.4, 1.0, 0.3, 1.5, 2.2, 0.3, 0.0, 0.1, 0.1, 0.4, 0.3, 1.0, 0.5,
        0.4, 0.3, 0.1, 0.2, 0.1, 0.3, 1.6, 1.0, 0.6, 1.2,
    ],
    [
        8.0, 0.1, 0.1, 0.8, 0.1, 0.6, 0.3, 0.1, 0.4, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.0,
        0.0, 0.2, 0.0, 0.0, 0.0, 0.1, 0.4, 0.4, 0.2, 0.3,
    ],
    [
        16.0, 0.2, 0.1, 0.8, 0.1, 1.3, 0.5, 0.1, 0.6, 1.5, 0.1, 0.0, 0.0, 0.0, 0.2, 0.1, 0.7, 0.1,
        0.6, 0.0, 0.1, 0.5, 0.1, 0.4, 1.0, 0.5, 0.2, 0.6,
    ],
    [
        26.0, 0.3, 0.0, 1.2, 0.1, 1.5, 0.8, 0.4, 1.0, 0.4, 1.5, 3.0, 1.2, 0.5, 0.3, 0.4, 0.0, 0.1,
        0.7, 0.3, 0.2, 0.1, 0.2, 0.2, 0.2, 0.0, 0.6, 1.0,
    ],
    [
        22.0, 0.2, 0.0, 1.0, 0.1, 1.2, 0.9, 0.4, 0.9, 0.4, 1.5, 2.5, 1.5, 0.4, 0.3, 0.4, 0.0, 0.1,
        0.7, 0.2, 0.1, 0.1, 0.2, 0.2, 0.2, 0.0, 0.6, 0.9,
    ],
    [
        15.0, 0.1, 0.1, 0.8, 0.0, 0.9, 0.4, 0.3, 0.6, 0.6, 0.8, 1.5, 0.8, 0.6, 0.0, 0.3, 0.0, 0.1,
        0.3, 0.1, 0.1, 0.0, 0.1, 0.1, 0.0, 0.0, 0.3, 0.5,
    ],
    [
        42.0, 0.5, 0.0, 2.0, 0.1, 2.2, 1.0, 1.4, 1.5, 2.0, 2.2, 2.2, 1.2, 3.5, 4.0, 0.9, 0.4, 0.7,
        1.0, 0.5, 0.3, 0.2, 0.4, 0.6, 0.5, 0.2, 0.7, 1.3,
    ],
    [
        16.0, 0.1, 0.0, 1.0, 0.0, 1.0, 0.8, 0.4, 0.6, 0.6, 0.5, 0.7, 0.3, 1.2, 1.3, 0.2, 0.1, 0.1,
        0.2, 0.1, 0.1, 0.1, 0.1, 0.3, 0.2, 0.0, 0.4, 0.6,
    ],
    [
        18.0, 0.1, 0.0, 1.6, 0.0, 1.2, 1.0, 0.1, 1.2, 1.4, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.9, 0.3,
        0.1, 0.2, 0.1, 0.2, 0.1, 0.1, 1.1, 0.5, 0.2, 0.4,
    ],
    [
        24.0, 0.3, 0.1, 1.0, 0.1, 1.2, 0.8, 0.8, 1.0, 0.4, 0.8, 1.8, 1.0, 0.3, 0.0, 1.6, 0.0, 0.1,
        0.6, 0.2, 0.2, 0.1, 0.2, 0.2, 0.0, 0.1, 0.4, 0.7,
    ],
    [
        15.0, 0.1, 0.1, 0.7, 0.0, 0.9, 0.5, 0.3, 0.3, 0.3, 0.3, 1.0, 0.4, 0.2, 0.0, 0.7, 0.0, 0.0,
        0.2, 0.1, 0.0, 0.1, 0.0, 0.1, 0.0, 0.0, 0.2, 0.3,
    ],
    [
        16.0, 0.1, 0.1, 0.8, 0.0, 1.0, 0.5, 0.4, 0.8, 0.8, 0.3, 1.2, 0.5, 0.2, 0.0, 0.9, 0.0, 0.0,
        0.3, 0.1, 0.1, 0.1, 0.1, 0.1, 0.0, 0.0, 0.3, 0.5,
    ],
    [
        24.0, 0.2, 0.0, 1.6, 0.3, 1.5, 0.6, 0.5, 2.4, 0.0, 0.2, 2.2, 0.1, 0.0, 0.0, 1.2, 0.0, 0.1,
        1.2, 0.2, 0.3, 0.1, 0.2, 0.2, 0.0, 0.1, 0.3, 0.5,
    ],
    [
        11.0, 0.0, 0.0, 0.9, 0.0, 0.8, 0.7, 0.1, 1.2, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
        0.1, 0.1, 0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.2, 0.4,
    ],
    [
        13.0, 0.4, 0.3, 0.8, 0.1, 0.4, 0.4, 0.3, 0.7, 1.0, 0.0, 0.0, 0.2, 0.0, 0.7, 0.0, 0.0, 0.2,
        0.0, 0.7, 0.4, 0.0, 0.3, 0.0, 0.3, 0.3, 0.3, 0.4,
    ],
    [
        15.0, 0.3, 0.3, 1.0, 0.0, 0.4, 0.4, 0.2, 0.8, 0.9, 0.1, 0.0, 0.0, 0.0, 0.8, 0.0, 0.0, 0.3,
        0.0, 0.8, 0.4, 0.0, 0.2, 0.0, 0.3, 0.3, 0.2, 0.3,
    ],
    [
        12.0, 0.3, 0.2, 1.2, 0.0, 0.6, 0.9, 0.4, 0.5, 0.8, 0.1, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0, 0.2,
        0.0, 0.5, 0.3, 0.1, 0.4, 0.0, 0.5, 0.3, 0.2, 0.3,
    ],
    [
        11.0, 0.1, 0.0, 1.0, 0.0, 0.9, 0.6, 0.0, 1.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.5, 0.1,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.6, 0.4, 0.1, 0.3,
    ],
    [
        14.0, 0.0, 0.0, 1.3, 0.0, 1.3, 0.5, 0.0, 1.0, 0.9, 0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.8, 0.2,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.4, 0.6, 0.2, 0.4,
    ],
    [
        24.0, 0.3, 0.2, 1.3, 0.0, 1.7, 0.9, 0.2, 1.3, 1.5, 0.3, 0.0, 0.0, 0.0, 0.6, 0.0, 0.7, 0.2,
        0.4, 0.2, 0.1, 0.1, 0.1, 0.2, 0.7, 1.2, 0.4, 0.8,
    ],
    [
        8.0, 0.0, 0.0, 0.6, 0.0, 0.6, 0.4, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.3, 0.1, 0.2,
    ],
];
/// and the ships of farther lands at Quanzhou, on an ordinary day
const SHIPS: Goods = [
    0.0, 1.0, 1.3, 0.0, 1.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.4, 0.4,
];
/// what goes through its warehouses besides, to Velaquara or from it
const TRANSIT: Goods = [
    5.0, 2.2, 2.8, 0.5, 2.0, 1.2, 0.0, 2.0, 4.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.6, 0.4,
];
/// and those between Ostia and Kanakpur, at either
const CROSSING: Goods = [
    6.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.8, 2.5, 3.0, 1.8, 2.0, 1.2, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5,
];
/// and what the caravans leave at Hajar and Dzimba, for the next to take on
const CARAVANS: Goods = [
    2.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.3, 2.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.6,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.8,
];
/// and between the dwarves' halls and the elves', at each town on the way
const ELFWAY: Goods = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.2, 0.0,
    1.6, 0.5, 1.2, 0.7, 0.4, 2.4, 2.0, 1.0, 0.5,
];
/// and what Hrafnvik passes on: oil from Skarvik, and what Skarvik eats
const FELLWAY: Goods = [
    2.0, 0.0, 0.0, 0.0, 0.0, 0.8, 0.0, 0.0, 2.2, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 3.6, 1.4, 0.2, 0.4,
];
/// and what Zhurr passes on, by the Ribs and through the gate
const RIBWAY: Goods = [
    2.0, 0.0, 0.0, 0.6, 0.0, 0.8, 0.0, 0.0, 2.6, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.2, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 5.0, 0.5, 1.0,
];
/// days of work its people have in them
const HANDS: [f32; FOUNDED] = [
    70.0, 78.0, 54.0, 44.0, 52.0, 46.0, 42.0, 38.0, 54.0, 58.0, 62.0, 46.0, 62.0, 62.0, 46.0, 60.0,
    42.0, 50.0, 68.0, 36.0, 42.0, 42.0, 40.0, 39.0, 42.0, 54.0, 32.0,
];
/// what a town is known for it makes cheaper; what it makes badly, dearer
const COST: [Goods; FOUNDED] = [
    [
        1.05, 1.25, 1.3, 1.1, 1.3, 0.8, 1.05, 1.2, 1.1, 1.0, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.1, 0.85,
    ],
    [
        0.85, 0.75, 1.1, 1.15, 1.25, 1.2, 1.05, 1.2, 1.2, 1.0, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.2, 1.3, 0.8, 0.8, 0.7, 1.1, 1.1, 1.2, 1.15, 1.0, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.75, 1.2,
    ],
    [
        1.05, 1.25, 1.0, 1.1, 1.25, 1.15, 0.8, 1.1, 1.1, 1.0, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.1, 1.25, 1.25, 1.1, 1.3, 1.2, 1.0, 0.7, 0.65, 1.0, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.1, 0.9,
    ],
    [
        0.95, 1.2, 1.2, 1.05, 1.2, 1.1, 1.05, 1.2, 1.2, 0.95, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.15, 1.2, 1.2, 1.1, 1.2, 1.0, 0.95, 1.2, 1.15, 1.25, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.9,
    ],
    [
        0.8, 1.2, 1.2, 0.9, 1.2, 1.25, 1.15, 1.2, 1.25, 0.7, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.8, 1.2,
    ],
    [
        1.3, 1.2, 1.2, 0.95, 1.2, 0.75, 1.05, 1.2, 0.68, 1.35, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 0.7, 1.2, 0.75, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        0.9, 1.2, 1.2, 0.9, 1.2, 0.9, 1.05, 1.2, 1.2, 1.2, 0.95, 0.75, 1.3, 1.3, 1.3, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        0.9, 1.2, 1.2, 1.05, 1.2, 1.15, 0.9, 1.2, 0.8, 1.2, 0.7, 0.9, 1.2, 1.3, 1.3, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.75, 0.85,
    ],
    [
        1.25, 1.2, 1.2, 1.2, 1.2, 1.15, 1.15, 1.2, 0.9, 1.1, 1.2, 1.2, 0.65, 1.3, 1.3, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.2, 1.2, 1.2, 1.15, 1.2, 0.9, 1.05, 0.85, 1.2, 0.9, 1.35, 1.35, 1.3, 1.05, 0.8, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.0, 0.9,
    ],
    [
        0.95, 1.2, 1.2, 1.0, 1.2, 1.1, 0.85, 1.05, 1.05, 1.1, 1.3, 1.3, 1.25, 0.75, 0.95, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.15, 1.2, 1.2, 0.85, 1.2, 1.15, 0.9, 1.2, 1.2, 1.15, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.65,
        0.75, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        0.95, 1.2, 1.2, 1.15, 1.2, 1.1, 1.0, 1.2, 1.2, 1.2, 1.2, 0.95, 1.2, 1.2, 1.2, 0.75, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.0, 0.85,
    ],
    [
        1.2, 1.2, 1.2, 1.2, 1.2, 1.15, 1.1, 1.1, 0.6, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.95, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.15, 1.2, 1.2, 1.15, 1.2, 0.85, 1.05, 0.72, 1.2, 0.95, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        0.85, 1.2, 1.2, 0.85, 1.2, 1.0, 1.05, 1.2, 1.2, 1.2, 1.2, 0.8, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 0.7, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.75, 1.2,
    ],
    [
        0.8, 1.2, 1.2, 0.95, 1.2, 1.2, 0.8, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.05, 1.2, 1.2, 1.1, 1.2, 1.2, 1.1, 1.2, 1.2, 1.15, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 0.9, 0.7, 1.2, 1.2, 1.2, 1.2, 1.2, 1.0, 0.9,
    ],
    [
        1.1, 1.2, 1.2, 1.0, 1.2, 1.2, 1.1, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 0.65, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.8, 1.0,
    ],
    [
        1.1, 1.2, 1.2, 1.0, 1.2, 1.2, 0.95, 1.2, 1.1, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 0.7, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.15, 1.2, 1.2, 1.05, 1.2, 1.2, 0.9, 1.2, 1.2, 1.15, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.8, 1.2, 1.2, 1.2,
    ],
    [
        1.1, 1.2, 1.2, 0.9, 1.2, 1.1, 1.2, 1.2, 1.2, 1.25, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.7, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        0.9, 1.2, 1.2, 1.1, 1.2, 0.95, 1.0, 1.2, 1.25, 1.1, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
    ],
    [
        1.1, 1.2, 1.2, 0.8, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2,
        1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2, 0.75, 1.2, 1.2,
    ],
];
/// the freight of one of anything between two towns, in days of work, and
/// the days it is on the way; by canal boat, camel or porter
const ROAD: [[(f32, u8); TOWNS]; TOWNS] = {
    let mut r = [[(0.0, 0); TOWNS]; TOWNS];
    // (each pair once; what is not here nothing goes straight between)
    let ways = [
        (0, 1, 0.12, 2),
        (0, 2, 0.10, 1),
        (0, 3, 0.16, 2),
        (1, 2, 0.12, 2),
        (1, 3, 0.10, 1),
        (2, 3, 0.12, 1),
        (PORT, VELA, 0.15, 3),
        (TOWN, DUSKHOLD, 0.05, 1),
        (TOWN, VILLAGE, 0.06, 1),
        (TOWN, KARAK, 0.14, 1),
        (DUSKHOLD, KARAK, 0.12, 1),
        (SURYA, KANAK, 0.07, 1),
        (SURYA, SHABWA, 0.12, 1),
        (ROMA, OSTIA, 0.05, 1),
        (KANAK, OSTIA, 0.13, 3),
        (TOWN, HRAFN, 0.14, 1),
        (HRAFN, SKARV, 0.10, 1),
        (TOWN, ZHURR, 0.13, 1),
        (ZHURR, HARG, 0.09, 1),
        (ZHURR, KILN, 0.05, 1),
        (ZAFARAN, MILH, 0.10, 1),
        (ZAFARAN, HAJAR, 0.10, 1),
        (MILH, HAJAR, 0.07, 1),
        (TOWN, VALE, 0.10, 1),
        (TOWN, WOOD, 0.12, 1),
        (VALE, HAVEN, 0.08, 1),
        (WOOD, HAVEN, 0.08, 1),
        (HAJAR, DZIMBA, 0.10, 1),
        (DZIMBA, SAMAKI, 0.06, 1),
    ];
    let mut k = 0;
    while k < ways.len() {
        let (a, b, freight, days) = ways[k];
        r[a][b] = (freight, days);
        r[b][a] = (freight, days);
        k += 1;
    }
    r
};

// --------------------------------------------------------------- the book

/// A market town founded in the studio: which of the `LANDS` it lies in, its bounds (x, y, width, height), what it is called.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub land: usize,
    pub rect: (i32, i32, i32, i32),
    pub name: String,
}
/// What the towns can make and want, the ways between them and how often
/// things go wrong: as above, but for what the studio has changed
/// (`game/studio.rs`, *Trade*).
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub cap: [Goods; TOWNS],
    pub want: [Goods; TOWNS],
    pub hands: [f32; TOWNS],
    pub cost: [Goods; TOWNS],
    pub road: [[(f32, u8); TOWNS]; TOWNS],
    /// days between troubles, about; 0 for none at all
    pub every: f32,
    pub found: [Option<Found>; TOWNS - FOUNDED],
    /// what goes through each town on an ordinary day (reckoned from the rest)
    usual: [Goods; TOWNS],
    /// what one of each good is worth at the cost of making it, in gold
    value: Goods,
    /// and the gold a town has by it when it is neither rich nor poor
    par: [f32; TOWNS],
}
/// The words a plan uses for the towns and the goods.
pub const GOOD_WORDS: [&str; GOODS] = [
    "grain",
    "silk",
    "tea",
    "timber",
    "porcelain",
    "iron",
    "carts",
    "glass",
    "salt",
    "wool",
    "spice",
    "cotton",
    "incense",
    "oil",
    "wine",
    "ember",
    "furs",
    "amber",
    "gold",
    "petals",
    "starglass",
    "mythril",
    "moonsilver",
    "clocks",
    "whaleoil",
    "redpots",
    "herbs",
    "potions",
];
pub const TOWN_WORDS: [&str; TOWNS] = [
    "changan",
    "suzhou",
    "jingdezhen",
    "quanzhou",
    "velaquara",
    "town",
    "city",
    "village",
    "hold",
    "suryagarh",
    "kanakpur",
    "shabwa",
    "roma",
    "ostia",
    "hrafnvik",
    "zafaran",
    "milh",
    "hajar",
    "dzimba",
    "samaki",
    "vale",
    "amberwood",
    "swanhaven",
    "skarvik",
    "hargath",
    "zhurr",
    "kiln",
    "market1",
    "market2",
    "market3",
    "market4",
];
fn word(list: &[&str], w: &str) -> Option<usize> {
    list.iter().position(|x| *x == w)
}
/// What the studio has changed, by what it is a change of: `make town grain`
/// is `60`, `road roma ostia` is `none`.
pub type Changes = std::collections::BTreeMap<String, String>;

impl Book {
    /// The world's own.
    pub fn plain() -> Book {
        let own = |a: &[Goods; FOUNDED], or: f32| {
            std::array::from_fn(|t| if t < FOUNDED { a[t] } else { [or; GOODS] })
        };
        let mut b = Book {
            cap: own(&CAP, 0.0),
            want: own(&WANT, 0.0),
            hands: std::array::from_fn(|t| if t < FOUNDED { HANDS[t] } else { 40.0 }),
            cost: own(&COST, 1.05),
            road: ROAD,
            every: TROUBLE_EVERY,
            found: std::array::from_fn(|_| None),
            usual: [[0.0; GOODS]; TOWNS],
            value: [0.0; GOODS],
            par: [0.0; TOWNS],
        };
        b.reckon();
        b
    }
    fn reckon(&mut self) {
        self.value = std::array::from_fn(|g| {
            let mut one = [0.0; GOODS];
            one[g] = 1.0;
            worth(&one)
        });
        for t in 0..TOWNS {
            self.usual[t] = std::array::from_fn(|i| {
                let into: f32 = (0..GOODS).map(|g| 0.65 * self.cap[t][g] * USES[g][i]).sum();
                let ships = match t {
                    PORT => SHIPS[i] + TRANSIT[i],
                    KANAK | OSTIA => CROSSING[i],
                    HAJAR | DZIMBA => CARAVANS[i],
                    TOWN | VALE | WOOD => ELFWAY[i],
                    HRAFN => FELLWAY[i],
                    ZHURR => RIBWAY[i],
                    _ => 0.0,
                };
                self.want[t][i] + ships + into + 0.3 * self.cap[t][i]
            });
            let day: f32 = (0..GOODS).map(|g| self.usual[t][g] * self.value[g]).sum();
            self.par[t] = (PAR_DAYS * day).max(1000.0);
        }
    }
    /// The gold town `t` has by it when it is neither rich nor poor.
    pub fn par(&self, t: usize) -> f32 {
        self.par[t]
    }
    /// With the studio's changes; and those that make no sense.
    pub fn with(changes: &Changes) -> (Book, Vec<String>) {
        let mut b = Book::plain();
        let mut bad = vec![];
        // (the towns first, or there is nowhere for the rest)
        let (first, rest): (Vec<_>, Vec<_>) =
            (changes.iter()).partition(|(k, _)| k.starts_with("market "));
        for (k, v) in first.into_iter().chain(rest) {
            if b.change(k, v).is_none() {
                bad.push(format!("{k} = {v}"));
            }
        }
        b.reckon();
        (b, bad)
    }
    fn change(&mut self, key: &str, v: &str) -> Option<()> {
        let k: Vec<&str> = key.split(' ').collect();
        let num = |top: f32| (v.parse::<f32>().ok()).filter(|n| (0.0..=top).contains(n));
        let town = |w: &str| word(&TOWN_WORDS, w);
        match k[..] {
            ["make", t, g] => {
                self.cap[town(t)?][word(&GOOD_WORDS, g)?] = num(400.0)?;
            }
            ["want", t, g] => {
                self.want[town(t)?][word(&GOOD_WORDS, g)?] = num(200.0)?;
            }
            ["hands", t] => self.hands[town(t)?] = num(400.0)?.max(5.0),
            ["trouble"] => {
                self.every = if v == "never" {
                    0.0
                } else {
                    num(1000.0)?.max(2.0)
                };
            }
            ["road", a, b] => {
                let (a, b) = (town(a)?, town(b)?);
                if a == b {
                    return None;
                }
                let to = if v == "none" {
                    (0.0, 0)
                } else {
                    let (f, d) = v.split_once(' ')?;
                    let f = f.parse::<f32>().ok().filter(|f| (0.0..=2.0).contains(f))?;
                    (f, d.parse::<u8>().ok().filter(|d| (1..=20).contains(d))?)
                };
                self.road[a][b] = to;
                self.road[b][a] = to;
            }
            ["market", t] => {
                let slot = town(t)?.checked_sub(FOUNDED)?;
                if v == "none" {
                    self.found[slot] = None;
                    return Some(());
                }
                let mut f = v.splitn(6, ' ');
                let mut n = || f.next()?.parse::<i32>().ok();
                let (land, x, y, w, h) = (n()?, n()?, n()?, n()?, n()?);
                let name = f.next()?.trim();
                if !(0..LANDS.len() as i32).contains(&land)
                    || !(4..=80).contains(&w)
                    || !(4..=80).contains(&h)
                    || name.is_empty()
                {
                    return None;
                }
                self.found[slot] = Some(Found {
                    land: land as usize,
                    rect: (x, y, w, h),
                    name: name.chars().take(30).collect(),
                });
            }
            _ => return None,
        }
        Some(())
    }
}
/// What a newly founded town is like: small, fed by its own fields, with a
/// little wood; the rest is for whoever founded it to say.
pub fn new_market(t: usize) -> Vec<(String, String)> {
    let w = TOWN_WORDS[t];
    let mut v = vec![];
    for (g, make, want) in [
        ("grain", 24.0, 14.0),
        ("timber", 6.0, 0.8),
        ("iron", 0.0, 0.6),
        ("carts", 1.0, 0.4),
        ("salt", 0.0, 0.5),
    ] {
        if make > 0.0 {
            v.push((format!("make {w} {g}"), make.to_string()));
        }
        v.push((format!("want {w} {g}"), want.to_string()));
    }
    v
}

thread_local! {
    static BOOK: std::cell::RefCell<std::rc::Rc<Book>> =
        std::cell::RefCell::new(std::rc::Rc::new(Book::plain()));
}
pub fn book() -> std::rc::Rc<Book> {
    BOOK.with(|b| b.borrow().clone())
}
/// The book as the studio would have it, from now on.
pub fn open_book(changes: &Changes) -> Vec<String> {
    let (b, bad) = Book::with(changes);
    BOOK.with(|s| *s.borrow_mut() = std::rc::Rc::new(b));
    bad
}

/// a town likes so many days' use of everything in its store
const STORE_DAYS: f32 = 8.0;
/// It is neither rich nor poor with so many days' trade in its purse; may owe
/// so much of that before it has no more credit; and so much of what it is
/// over or short each day is buried under floors, or dug up.
const PAR_DAYS: f32 = 6.0;
const CREDIT: f32 = 0.5;
const HOARDED: f32 = 0.015;
/// What a town takes in by trade, one year with another, most of it owes in
/// rents and dues to whoever is short; reckoned over so many days.
const RENTS: f32 = 0.85;
const RENT_DAYS: f32 = 100.0;
/// A town is rich with so many times its usual gold, and poor with so little.
pub const RICH: f32 = 1.6;
pub const POOR: f32 = 0.4;
/// what comes back of a hundred gold lent to a town
pub const BACK: f32 = 1.1;
/// the least and the most scarcity does to a price
pub const LOW: f32 = 0.4;
pub const HIGH: f32 = 3.0;
/// A great fleet is in port at Quanzhou for some days of every so many, and
/// asks for so many times what the ships ordinarily do.
const FLEET_EVERY: i64 = 30;
const FLEET_DAYS: i64 = 6;
const FLEET_ASKS: f32 = 6.5;
/// days run before a world begins, for the stores and prices to settle
const SETTLE: i64 = 120;

#[derive(Clone, Debug, PartialEq)]
pub struct Town {
    pub store: Goods,
    /// what each fetches, 1 being the price in the shops' lists
    pub price: Goods,
    /// the last day's making, and the share of what was asked for that was
    /// not to be had
    pub made: Goods,
    pub short: Goods,
    /// how much of the town is there: 1 when none have left it
    pub people: f32,
    /// what is in its purse, in gold; below 0, what it owes the others
    pub gold: f32,
    /// what it pays in rents each day (or lives on, below 0)
    pub rent: f32,
    /// and what it owes the player
    pub owed: f32,
}
impl Town {
    /// Town `t` in an ordinary year.
    fn quiet(t: usize) -> Town {
        Town {
            store: std::array::from_fn(|g| STORE_DAYS * usual(t)[g]),
            price: book().cost[t],
            made: [0.0; GOODS],
            short: [0.0; GOODS],
            people: 1.0,
            gold: book().par[t],
            rent: 0.0,
            owed: 0.0,
        }
    }
}
/// How a founded town has fared: the families drawn to it by its trade, how
/// its fortunes lean just now, and how many it has room for (`game/growth.rs`
/// finds that out).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Growth {
    pub size: u8,
    pub luck: f32,
    pub room: u8,
}
impl Growth {
    const NONE: Growth = Growth {
        size: 0,
        luck: 0.0,
        room: GROWN_MOST,
    };
    /// What a day is worth, and what it takes to bring a family or drive one
    /// away.
    const COME: f32 = 2.0;
    const GO: f32 = -3.0;
}
/// Goods on the road: where from and to, the day they were sent, what, how
/// much, and the days left. All that goes one way on one day goes together:
/// a caravan or a boat one may meet (`game/cargo.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct Load {
    pub from: usize,
    pub sent: i64,
    pub to: usize,
    pub good: usize,
    pub n: f32,
    pub days: u8,
    /// there is a fever among those who bring it
    pub fever: bool,
}
/// Something that has gone wrong (or, once in a while, well): what
/// (`KINDS`), the town, and for a road the town at its other end.
pub type Key = (usize, usize, usize);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trouble {
    pub key: Key,
    /// the first day of it, and the first day it is over
    pub start: i64,
    pub until: i64,
}
/// One kind of trouble.
pub struct Kind {
    /// for the console
    pub id: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    /// where it may be: a town, or for a road both its ends
    pub at: &'static [(usize, usize)],
    pub days: (i64, i64),
    /// what is made there is so many times the usual
    pub makes: &'static [(usize, f32)],
    /// and what is asked for
    pub asks: &'static [(usize, f32)],
    /// and so much is left of what was in store when it came
    pub leaves: &'static [(usize, f32)],
    pub roads: Roads,
    /// what is told when it comes and when it is over, and what the town
    /// says of it meanwhile ({t} the town, {o} the other)
    pub comes: &'static str,
    pub over: &'static str,
    pub say: &'static str,
    /// it comes of itself, by chance (or only when something brings it on)
    pub chance: bool,
    /// a barricade across the road, and those who hold it
    pub camp: bool,
    /// what would put an end to it: an item, and how many
    pub help: Option<(&'static str, u32)>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Roads {
    Open,
    /// the roads out of the town are under water; boats still go
    ByLand,
    /// the one way between the two towns
    Between,
}
pub const REBELS: usize = 7;
pub const FLOOD: usize = 1;
pub const STORMS: usize = 9;
pub const BURNT: usize = 12;
pub const SNOW: usize = 16;
/// the island of Grumholm has been through it (`game/hill.rs`)
pub const TRODDEN: usize = 52;
pub const HURRICANE: usize = 10;
pub const RAIDED: usize = 47;
pub const BLOCKADE: usize = 48;
pub const KINDS: [Kind; 53] = [
    Kind {
        id: "drought",
        icon: "☀️",
        name: "Drought at {t}",
        at: &[(0, 0), (1, 1), (3, 3), (TOWN, TOWN), (VILLAGE, VILLAGE)],
        days: (14, 22),
        makes: &[(GRAIN, 0.1)],
        asks: &[],
        leaves: &[(GRAIN, 0.45)],
        roads: Roads::Open,
        comes: "No rain at {t}. The harvest is lost.",
        over: "It has rained at {t}. The fields are green again.",
        say: "The fields are dust. Bread is counted out by the slice.",
        chance: true,
        camp: false,
        help: Some(("bread", 30)),
    },
    Kind {
        id: "flood",
        icon: "🌊",
        name: "Flood at {t}",
        at: &[(0, 0), (1, 1)],
        days: (6, 11),
        makes: &[(GRAIN, 0.35), (TIMBER, 0.3)],
        asks: &[],
        leaves: &[(GRAIN, 0.4), (SILK, 0.6)],
        roads: Roads::ByLand,
        comes: "The river is over its banks at {t}. No caravan can get in or out.",
        over: "The water has gone down at {t}, and the roads are open.",
        say: "The river is over the dyke. Nothing comes by road.",
        chance: true,
        camp: false,
        help: Some(("logs", 20)),
    },
    Kind {
        id: "harvest",
        icon: "🌾",
        name: "A great harvest at {t}",
        at: &[(0, 0), (1, 1), (3, 3), (TOWN, TOWN), (VILLAGE, VILLAGE)],
        days: (12, 18),
        makes: &[(GRAIN, 2.2)],
        asks: &[],
        leaves: &[(GRAIN, 1.6)],
        roads: Roads::Open,
        comes: "Nobody living has seen such a harvest as this year's at {t}.",
        over: "The great harvest at {t} is eaten and sold.",
        say: "Such a harvest! There is corn in the temple, for want of barns.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "blight",
        icon: "🐛",
        name: "Blight among the silkworms of {t}",
        at: &[(1, 1)],
        days: (14, 20),
        makes: &[(SILK, 0.05)],
        asks: &[],
        leaves: &[(SILK, 0.5)],
        roads: Roads::Open,
        comes: "The silkworms are dying at {t}.",
        over: "There are healthy silkworms at {t} again.",
        say: "The worms are dying in their trays. The looms stand still.",
        chance: true,
        camp: false,
        help: Some(("logs", 12)),
    },
    Kind {
        id: "fire",
        icon: "🔥",
        name: "The kilns burnt down at {t}",
        at: &[(2, 2)],
        days: (10, 16),
        makes: &[(PORCELAIN, 0.1)],
        asks: &[(TIMBER, 4.0)],
        leaves: &[(PORCELAIN, 0.2), (TIMBER, 0.4)],
        roads: Roads::Open,
        comes: "Fire in the kiln sheds of {t}. Half of them are gone.",
        over: "The kilns of {t} are built up and burning.",
        say: "Half the kiln sheds are ash. There'll be no bowls this month.",
        chance: true,
        camp: false,
        help: Some(("logs", 25)),
    },
    Kind {
        id: "frost",
        icon: "❄️",
        name: "Frost on the tea hills of {t}",
        at: &[(2, 2)],
        days: (12, 18),
        makes: &[(TEA, 0.1)],
        asks: &[],
        leaves: &[(TEA, 0.5)],
        roads: Roads::Open,
        comes: "A late frost has taken the young tea at {t}.",
        over: "The tea is in leaf again at {t}.",
        say: "Frost took the young leaves. We burn wood between the rows at night.",
        chance: true,
        camp: false,
        help: Some(("logs", 15)),
    },
    Kind {
        id: "mine",
        icon: "⛏️",
        name: "The mines flooded at {t}",
        at: &[(0, 0)],
        days: (10, 18),
        makes: &[(IRON, 0.1)],
        asks: &[],
        leaves: &[(IRON, 0.5)],
        roads: Roads::Open,
        comes: "Water has broken into the iron mines of {t}.",
        over: "The mines of {t} are pumped dry.",
        say: "The mines are full of water. The smiths have nothing to beat.",
        chance: true,
        camp: false,
        help: Some(("ingot", 15)),
    },
    Kind {
        id: "rebels",
        icon: "🚩",
        name: "Rebels on the road between {t} and {o}",
        at: &[(0, 2), (0, 3), (1, 2), (2, 3)],
        days: (12, 22),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Rebels have closed the road between {t} and {o}.",
        over: "The road between {t} and {o} is open.",
        say: "Rebels sit across the road to {o}. No caravan gets by.",
        chance: true,
        camp: true,
        help: None,
    },
    Kind {
        id: "lowwater",
        icon: "🏜️",
        name: "The canal too shallow, {t} to {o}",
        at: &[(0, 1)],
        days: (8, 14),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "The Grand Canal has silted up. No boat gets through between {t} and {o}.",
        over: "The canal is dug out. Boats go again between {t} and {o}.",
        say: "The canal is all mud. The boats for {o} lie on their sides.",
        chance: true,
        camp: false,
        help: Some(("pickaxe", 4)),
    },
    Kind {
        id: "storms",
        icon: "🌀",
        name: "Storms at sea, {t} to {o}",
        at: &[(1, 3), (PORT, VELA)],
        days: (4, 8),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Great storms off the coast. No ship will sail between {t} and {o}.",
        over: "The sea is quiet. Ships sail again between {t} and {o}.",
        say: "Nobody puts to sea in this. The ships for {o} wait.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "hurricane",
        icon: "🌴",
        name: "A hurricane at {t}",
        at: &[(VELA, VELA)],
        days: (8, 14),
        makes: &[(GRAIN, 0.4), (GLASS, 0.2), (SALT, 0.1), (CARTS, 0.5)],
        asks: &[(TIMBER, 5.0)],
        leaves: &[(GRAIN, 0.5), (GLASS, 0.3), (SALT, 0.2)],
        roads: Roads::Open,
        comes: "A hurricane has gone over {t}. The salt pans are sea, and the glasshouses are open to the sky.",
        over: "{t} has its roofs on again, and the furnaces are lit.",
        say: "The roof went over the harbour like a gull. We are still finding pieces.",
        chance: true,
        camp: false,
        help: Some(("logs", 25)),
    },
    Kind {
        id: "war",
        icon: "⚔️",
        name: "War on the northern frontier",
        at: &[(0, 0)],
        days: (12, 20),
        makes: &[(SILK, 0.6)],
        asks: &[(IRON, 4.0), (CARTS, 3.0), (GRAIN, 1.25)],
        leaves: &[(IRON, 0.5), (CARTS, 0.5)],
        roads: Roads::Open,
        comes: "War on the northern frontier. {t} buys iron, carts and bread for the army.",
        over: "There is peace in the north, and {t}'s army is home.",
        say: "All the iron goes to the army, and half the bread.",
        chance: true,
        camp: false,
        help: Some(("ingot", 25)),
    },
    Kind {
        id: "burnt",
        icon: "🔥",
        name: "Farms burnt outside {t}",
        at: &[(TOWN, TOWN), (DUSKHOLD, DUSKHOLD)],
        days: (6, 9),
        makes: &[(GRAIN, 0.2), (WOOL, 0.3)],
        asks: &[],
        leaves: &[(GRAIN, 0.45)],
        roads: Roads::Open,
        comes: "The farms outside {t} are ash. Bread will be dear.",
        over: "The barns are up again outside {t}.",
        say: "They burned the barns with the corn in them. We are sharing seed.",
        chance: false,
        camp: false,
        help: Some(("logs", 20)),
    },
    Kind {
        id: "murrain",
        icon: "🐑",
        name: "Murrain among the sheep of {t}",
        at: &[(VILLAGE, VILLAGE)],
        days: (12, 18),
        makes: &[(WOOL, 0.1)],
        asks: &[],
        leaves: &[(WOOL, 0.5)],
        roads: Roads::Open,
        comes: "There is murrain among the flocks of {t}. The wool is burnt with the sheep.",
        over: "The flocks of {t} are sound again.",
        say: "We lost forty ewes in a week. A healer could stop it, if we could pay one.",
        chance: true,
        camp: false,
        help: Some(("healpotion", 3)),
    },
    Kind {
        id: "cavein",
        icon: "⛰️",
        name: "The mines fallen in at {t}",
        at: &[(KARAK, KARAK)],
        days: (10, 16),
        makes: &[(IRON, 0.15), (SALT, 0.25), (TIMBER, 0.5)],
        asks: &[],
        leaves: &[(IRON, 0.5)],
        roads: Roads::Open,
        comes: "The deep galleries have fallen in at {t}. No iron comes up.",
        over: "The galleries of {t} are shored, and the hammers going.",
        say: "The third deep is down. It wants timber, more than we have.",
        chance: true,
        camp: false,
        help: Some(("logs", 25)),
    },
    Kind {
        id: "outlaws",
        icon: "🏴",
        name: "Outlaws on the road between {t} and {o}",
        at: &[(TOWN, VILLAGE), (TOWN, KARAK), (DUSKHOLD, KARAK)],
        days: (10, 18),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Outlaws hold the road between {t} and {o}. No wagon gets by.",
        over: "The road between {t} and {o} is open.",
        say: "There are outlaws on the road to {o}. The carters will not go.",
        chance: true,
        camp: true,
        help: None,
    },
    Kind {
        id: "snow",
        icon: "🏔️",
        name: "Snow in the pass, {t} to {o}",
        at: &[(TOWN, KARAK), (DUSKHOLD, KARAK)],
        days: (6, 12),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "The pass between {t} and {o} is under snow to the axles.",
        over: "The pass between {t} and {o} is clear.",
        say: "The pass is shut. Nothing for {o}, and nothing from it.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "muster",
        icon: "🛡️",
        name: "The muster at {t}",
        at: &[(DUSKHOLD, DUSKHOLD)],
        days: (12, 20),
        makes: &[(CARTS, 0.6)],
        asks: &[(IRON, 4.0), (GRAIN, 1.25), (CARTS, 2.0), (WOOL, 1.8)],
        leaves: &[(IRON, 0.4)],
        roads: Roads::Open,
        comes: "The muster is called at {t}. Every smith is beating spearheads.",
        over: "The muster at {t} is stood down.",
        say: "Every man over sixteen wants a spear, and a cloak to carry it in.",
        chance: true,
        camp: false,
        help: Some(("ingot", 20)),
    },
    Kind {
        id: "monsoon",
        icon: "🌧️",
        name: "The rains drown {t}",
        at: &[(SURYA, SURYA), (KANAK, KANAK)],
        days: (7, 12),
        makes: &[(GRAIN, 0.4), (COTTON, 0.2), (SPICE, 0.4)],
        asks: &[],
        leaves: &[(GRAIN, 0.5), (COTTON, 0.5), (SPICE, 0.5)],
        roads: Roads::ByLand,
        comes: "The rains have come to {t} and do not stop. The roads are rivers.",
        over: "The rains are over at {t}, and the roads are dry.",
        say: "The rain came in at the door and went out at the window. Nothing comes by road.",
        chance: true,
        camp: false,
        help: Some(("logs", 20)),
    },
    Kind {
        id: "locusts",
        icon: "🦗",
        name: "Locusts at {t}",
        at: &[(SURYA, SURYA), (SHABWA, SHABWA)],
        days: (10, 16),
        makes: &[(GRAIN, 0.15), (COTTON, 0.3)],
        asks: &[],
        leaves: &[(GRAIN, 0.5)],
        roads: Roads::Open,
        comes: "Locusts have come down on {t}. They darkened the sun.",
        over: "The locusts have gone from {t}, and there is green again.",
        say: "They ate the corn, and the leaves, and the washing.",
        chance: true,
        camp: false,
        help: Some(("bread", 30)),
    },
    Kind {
        id: "cyclone",
        icon: "🌀",
        name: "The sea closed, {t} to {o}",
        at: &[(KANAK, OSTIA)],
        days: (5, 9),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "The wind has turned. No ship will sail between {t} and {o}.",
        over: "The wind is fair. Ships sail again between {t} and {o}.",
        say: "Nobody sails for {o} against this wind.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "dacoits",
        icon: "🏴",
        name: "Dacoits on the road between {t} and {o}",
        at: &[(SURYA, KANAK)],
        days: (10, 18),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Dacoits hold the jungle road between {t} and {o}.",
        over: "The road between {t} and {o} is open.",
        say: "There are dacoits on the road to {o}. The mahouts will not go.",
        chance: true,
        camp: true,
        help: None,
    },
    Kind {
        id: "sandstorm",
        icon: "🌪️",
        name: "Sandstorms, {t} to {o}",
        at: &[(SURYA, SHABWA), (ZAFARAN, HAJAR)],
        days: (5, 10),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "The sand is walking between {t} and {o}. No camel will face it.",
        over: "The sand has lain down between {t} and {o}.",
        say: "Dost thou see the sky? Nothing goes to {o} in that, and nothing comes.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "drywells",
        icon: "🏺",
        name: "The wells dry at {t}",
        at: &[(SHABWA, SHABWA), (MILH, MILH), (HAJAR, HAJAR)],
        days: (10, 16),
        makes: &[(GRAIN, 0.3), (INCENSE, 0.4), (WOOL, 0.3)],
        asks: &[],
        leaves: &[(GRAIN, 0.6)],
        roads: Roads::Open,
        comes: "The great cistern of {t} is down to mud.",
        over: "There is water in the wells of {t}.",
        say: "We drink what the camels leave. They are digging, down past the old stones.",
        chance: true,
        camp: false,
        help: Some(("pickaxe", 4)),
    },
    Kind {
        id: "mildew",
        icon: "🍇",
        name: "Mildew on the vines of {t}",
        at: &[(ROMA, ROMA)],
        days: (12, 18),
        makes: &[(WINE, 0.1), (OIL, 0.4)],
        asks: &[],
        leaves: &[(WINE, 0.5)],
        roads: Roads::Open,
        comes: "The vines of {t} are grey with mildew.",
        over: "There are clean grapes on the vines of {t}.",
        say: "The vintage is vinegar. Do not tell the Praetorians.",
        chance: true,
        camp: false,
        help: Some(("logs", 12)),
    },
    Kind {
        id: "games",
        icon: "🏛️",
        name: "The games at {t}",
        at: &[(ROMA, ROMA)],
        days: (7, 12),
        makes: &[],
        asks: &[(WINE, 3.5), (GRAIN, 1.3), (INCENSE, 2.5), (OIL, 1.6)],
        leaves: &[],
        roads: Roads::Open,
        comes: "The Emperor gives games at {t}. All the land is coming, and all of it is thirsty.",
        over: "The games are over at {t}. They are sweeping out the sand.",
        say: "Bread and games! There is not a cup of wine to be had by noon.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "grainfleet",
        icon: "🚢",
        name: "The grain fleet late at {t}",
        at: &[(OSTIA, OSTIA)],
        days: (9, 14),
        makes: &[(GRAIN, 0.2)],
        asks: &[],
        leaves: &[(GRAIN, 0.5)],
        roads: Roads::Open,
        comes: "The grain ships have not come in at {t}. Rome counts its loaves.",
        over: "The grain fleet is in at {t}. They are ringing bells on the mole.",
        say: "The granaries echo. If the ships do not come, Rome will come here instead.",
        chance: true,
        camp: false,
        help: Some(("bread", 35)),
    },
    Kind {
        id: "drifts",
        icon: "❄️",
        name: "The far moongate snowed up, {t} to {o}",
        at: &[(TOWN, HRAFN)],
        days: (6, 11),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Snow has drifted over the gate in Hrimland, to the lintel. Nothing goes between {t} and {o}.",
        over: "They have dug out the gate. Wagons go again between {t} and {o}.",
        say: "One can put one's arm into the gate, as far as the elbow; and after that it is snow. Nothing for {o}.",
        chance: true,
        camp: false,
        help: Some(("pickaxe", 4)),
    },
    Kind {
        id: "noprey",
        icon: "🦊",
        name: "The traps empty at {t}",
        at: &[(HRAFN, HRAFN)],
        days: (12, 18),
        makes: &[(FURS, 0.1)],
        asks: &[],
        leaves: &[(FURS, 0.5)],
        roads: Roads::Open,
        comes: "The foxes have gone from the fells of {t}. The traps come up empty.",
        over: "There are tracks in the snow again above {t}.",
        say: "Eleven days on the fell, and one hare; and it looked at me.",
        chance: true,
        camp: false,
        help: Some(("bread", 25)),
    },
    Kind {
        id: "spiceblow",
        icon: "🟠",
        name: "A great blow at {t}",
        at: &[(ZAFARAN, ZAFARAN)],
        days: (9, 15),
        makes: &[(EMBER, 2.4)],
        asks: &[],
        leaves: &[(EMBER, 1.5)],
        roads: Roads::Open,
        comes: "A worm has turned over half the desert before the walls of {t}. The sand is orange as far as one can see.",
        over: "The great blow at {t} is gathered in.",
        say: "One wades in it! My grandmother is out there, with a bucket.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "wormroad",
        icon: "🐛",
        name: "The worm on the road, {t} to {o}",
        at: &[(ZAFARAN, MILH), (ZAFARAN, HAJAR)],
        days: (5, 9),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "There is a worm lying across the road between {t} and {o}. It has been asked to move.",
        over: "The worm has gone from the road between {t} and {o}.",
        say: "It is asleep; one can feel it, through one's shoes. No camel will go to {o}.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "raiders",
        icon: "🏴",
        name: "Raiders on the road between {t} and {o}",
        at: &[(ZAFARAN, MILH), (MILH, HAJAR)],
        days: (10, 18),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Raiders hold the wells between {t} and {o}.",
        over: "The wells between {t} and {o} are free again.",
        say: "There are raiders at the wells, on the way to {o}. They let one drink; and then they send one the bill.",
        chance: true,
        camp: true,
        help: None,
    },
    Kind {
        id: "trampled",
        icon: "🐘",
        name: "Elephants in the fields of {t}",
        at: &[(DZIMBA, DZIMBA)],
        days: (8, 13),
        makes: &[(GRAIN, 0.35), (COTTON, 0.4)],
        asks: &[(TIMBER, 2.0)],
        leaves: &[(GRAIN, 0.5)],
        roads: Roads::Open,
        comes: "The elephants have been through the fields of {t}, in the night, and seem to have enjoyed it.",
        over: "There is a new fence round the fields of {t}.",
        say: "They took down the fence, and laid it on one side. They were quite careful of the fence.",
        chance: true,
        camp: false,
        help: Some(("logs", 20)),
    },
    Kind {
        id: "nofish",
        icon: "🐟",
        name: "No fish in the nets of {t}",
        at: &[(SAMAKI, SAMAKI)],
        days: (9, 15),
        makes: &[(GRAIN, 0.35)],
        asks: &[],
        leaves: &[(GRAIN, 0.5)],
        roads: Roads::Open,
        comes: "The fish have gone down into the deep of the lake. The nets come up empty at {t}.",
        over: "The fish have come up again at {t}.",
        say: "I have been out since the moon. I have a boot; and it is mine.",
        chance: true,
        camp: false,
        help: Some(("bread", 25)),
    },
    Kind {
        id: "starless",
        icon: "☁️",
        name: "No stars over {t}",
        at: &[(VALE, VALE)],
        days: (10, 16),
        makes: &[(STAR, 0.1)],
        asks: &[],
        leaves: &[(STAR, 0.4)],
        roads: Roads::Open,
        comes: "There has been cloud over {t} for nine nights. Nobody can make glass of that.",
        over: "The stars are out over {t}. Everyone is up on the roofs.",
        say: "One spreads out the cloths, and one waits; and in the morning they are only wet.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "petalfall",
        icon: "🌸",
        name: "The moonpetals all fall at once in {t}",
        at: &[(WOOD, WOOD)],
        days: (8, 14),
        makes: &[(PETAL, 2.6)],
        asks: &[],
        leaves: &[(PETAL, 1.6)],
        roads: Roads::Open,
        comes: "Every moonflower in {t} has opened on the one night. One cannot find the paths.",
        over: "The moonpetals are gathered in at {t}.",
        say: "It happens once in an age. This is the fourth time, that I remember. We are wading.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "listening",
        icon: "🎵",
        name: "The elves have stopped to listen, {t} to {o}",
        at: &[(WOOD, HAVEN), (VALE, HAVEN)],
        days: (4, 8),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "On the way from {t} to {o} somebody heard a bird that nobody knew; and they have all sat down.",
        over: "The bird has flown off, and the elves between {t} and {o} have got up.",
        say: "Hush. It may do it again. It has been three days; but it may do it again.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "offence",
        icon: "🦢",
        name: "The elves are offended, {t} to {o}",
        at: &[(TOWN, VALE)],
        days: (7, 12),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Somebody from {t} has whistled at a swan. Nothing goes to {o}, and nothing comes from it.",
        over: "{o} has accepted that it was a very ordinary sort of whistle, and the road from {t} is open.",
        say: "It was only a whistle! I did not know that the bird was somebody's aunt.",
        chance: true,
        camp: false,
        help: Some(("amphora", 6)),
    },
    Kind {
        id: "hammersdown",
        icon: "🍺",
        name: "The hammers are down at {t}",
        at: &[(KARAK, KARAK)],
        days: (8, 14),
        makes: &[(MYTHRIL, 0.1), (CLOCKS, 0.1), (IRON, 0.5)],
        asks: &[],
        leaves: &[(MYTHRIL, 0.5), (CLOCKS, 0.5)],
        roads: Roads::Open,
        comes: "The dwarves of {t} have put down their hammers. It is about the beer.",
        over: "They have been given better beer at {t}, and the hammers are going.",
        say: "It was WATERED. We are not angry. We are sitting here until it is put right, and we are singing, so that they know where we are.",
        chance: true,
        camp: false,
        help: Some(("ale", 30)),
    },
    Kind {
        id: "nowhales",
        icon: "🐋",
        name: "No whales off {t}",
        at: &[(SKARV, SKARV)],
        days: (10, 16),
        makes: &[(WHALE, 0.1)],
        asks: &[],
        leaves: &[(WHALE, 0.5)],
        roads: Roads::Open,
        comes: "Not a spout has been seen off {t} since the new moon. The pots are cold.",
        over: "There is a spout off {t}! They have all run down to the boats in their stockings.",
        say: "One sits in a boat, and looks at the sea; and the sea looks at one. That is the whole of it.",
        chance: true,
        camp: false,
        help: Some(("bread", 25)),
    },
    Kind {
        id: "stranded",
        icon: "🐳",
        name: "Eleven whales ashore at {t}",
        at: &[(SKARV, SKARV)],
        days: (7, 12),
        makes: &[(WHALE, 2.2)],
        asks: &[(SALT, 1.6)],
        leaves: &[(WHALE, 1.7)],
        roads: Roads::Open,
        comes: "Eleven whales have come ashore at {t}, all in the one night. There are not pots enough.",
        over: "They have finished with the whales at {t}, and are washing the quay.",
        say: "I have been up to my knees in it for four days. I do not smell it any more. My wife says that is the worst sign.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "whiteout",
        icon: "🌨️",
        name: "The fell road lost in the snow, {t} to {o}",
        at: &[(HRAFN, SKARV)],
        days: (5, 10),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "It has blown for three days on the fell. Nobody can find the road from {t} to {o}; one sledge has found {t} again, twice.",
        over: "The wind has dropped, and there are sledges between {t} and {o}.",
        say: "The reindeer knows the way. But he will not say it, in this.",
        chance: true,
        camp: false,
        help: Some(("logs", 20)),
    },
    Kind {
        id: "bonesup",
        icon: "🦴",
        name: "The bones are walking under the Ribs, {t} to {o}",
        at: &[(ZHURR, HARG)],
        days: (5, 9),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "Nobody goes under the Ribs, between {t} and {o}. Some of the smaller bones have got up, and one would sooner not be asked for directions.",
        over: "The bones have lain down again between {t} and {o}. The mammoths are walking.",
        say: "It was only a hand. It waved. I waved back; one does; and then I thought about it.",
        chance: true,
        camp: false,
        help: Some(("logs", 20)),
    },
    Kind {
        id: "mammothsleep",
        icon: "🦣",
        name: "A mammoth has lain down in the road, {t} to {o}",
        at: &[(TOWN, ZHURR)],
        days: (4, 8),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "On the road from {t} to {o} a mammoth has lain down before the moongate. They have asked it. It has shut the other eye.",
        over: "The mammoth has got up. The road from {t} to {o} is open, and has a dent in it.",
        say: "One does not wake it. One stands about, and coughs.",
        chance: true,
        camp: false,
        help: Some(("bread", 30)),
    },
    Kind {
        id: "kilncrack",
        icon: "🧱",
        name: "The great kiln has cracked at {t}",
        at: &[(KILN, KILN)],
        days: (9, 15),
        makes: &[(REDWARE, 0.1)],
        asks: &[(TIMBER, 1.5)],
        leaves: &[(REDWARE, 0.5)],
        roads: Roads::Open,
        comes: "There is a crack in the great kiln at {t}, from the door to the chimney. Ishkeva says that it was TOLD to keep the door open by a finger.",
        over: "They have mended the kiln at {t}, and there is smoke.",
        say: "One can put one's whole arm in. One should not; but one can.",
        chance: true,
        camp: false,
        help: Some(("logs", 25)),
    },
    Kind {
        id: "bigfight",
        icon: "🥊",
        name: "A great fight at the Bowl of {t}",
        at: &[(ZHURR, ZHURR)],
        days: (6, 10),
        makes: &[],
        asks: &[(GRAIN, 1.5), (REDWARE, 2.6), (WINE, 2.0)],
        leaves: &[(REDWARE, 0.6)],
        roads: Roads::Open,
        comes: "There is to be a great fight at the Bowl, and everybody who has two feet has gone to {t}. They throw the cups.",
        over: "The great fight at {t} is over. It was a draw. They are sweeping up the cups.",
        say: "One drinks, and one shouts, and one throws the cup. Nobody knows why. It is a great comfort.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "beartraps",
        icon: "🐻",
        name: "The bears are in the traps of {t}",
        at: &[(HARG, HARG)],
        days: (9, 14),
        makes: &[(FURS, 0.12)],
        asks: &[],
        leaves: &[(FURS, 0.45)],
        roads: Roads::Open,
        comes: "The bears of the hills have found out the traps of {t}; and they are getting a good deal more out of them than the clan is.",
        over: "The bears have grown bored of the traps of {t}. There are furs again.",
        say: "He was sitting there, with a rabbit in either hand. I said, that is OURS. He looked at me. I said, very well.",
        chance: true,
        camp: false,
        help: Some(("bread", 25)),
    },
    // (these two are the pirates' doing: `powers.rs`)
    Kind {
        id: "raided",
        icon: "🏴‍☠️",
        name: "{t} has been raided from the sea",
        at: &[(PORT, PORT), (VELA, VELA), (KANAK, KANAK), (OSTIA, OSTIA), (HRAFN, HRAFN), (SKARV, SKARV)],
        days: (6, 9),
        makes: &[(CARTS, 0.5), (SALT, 0.5), (WHALE, 0.4)],
        asks: &[(IRON, 1.5), (TIMBER, 1.6)],
        leaves: &[(GRAIN, 0.7), (SILK, 0.45), (SALT, 0.5), (WINE, 0.45), (AMBER, 0.4), (GOLD, 0.3), (SPICE, 0.45)],
        roads: Roads::Open,
        comes: "Pirates have been ashore at {t}. The stores stand open, and there are people missing.",
        over: "They have mended the doors at {t}, and hung a bell where one can reach it.",
        say: "They came in on the tide, singing. They took the silver, and the cook. One can get silver.",
        chance: false,
        camp: false,
        help: Some(("logs", 20)),
    },
    Kind {
        id: "blockade",
        icon: "⚓",
        name: "Black sails between {t} and {o}",
        at: &SEAS,
        days: (4, 7),
        makes: &[],
        asks: &[],
        leaves: &[],
        roads: Roads::Between,
        comes: "There are black sails between {t} and {o}, a whole row of them, and no ship will put out.",
        over: "The black sails are gone from between {t} and {o}. The ships are going out again, all at once.",
        say: "One can see them from the wall. They are fishing. That is what makes it so insulting.",
        chance: false,
        camp: false,
        help: None,
    },
    // (herbs, and what is made of them)
    Kind {
        id: "fever",
        icon: "🤒",
        name: "A fever in {t}",
        // (everywhere but among the elves; it begins of itself in the great
        // towns, and lasts as long as there is no medicine: `economy/fever.rs`)
        at: &[
            (0, 0), (VELA, VELA), (DUSKHOLD, DUSKHOLD), (KANAK, KANAK), (ROMA, ROMA), (ZAFARAN, ZAFARAN), (SAMAKI, SAMAKI),
            (1, 1), (2, 2), (PORT, PORT), (TOWN, TOWN), (VILLAGE, VILLAGE), (KARAK, KARAK), (SURYA, SURYA), (SHABWA, SHABWA),
            (OSTIA, OSTIA), (HRAFN, HRAFN), (MILH, MILH), (HAJAR, HAJAR), (DZIMBA, DZIMBA), (SKARV, SKARV), (HARG, HARG),
            (ZHURR, ZHURR), (KILN, KILN),
        ],
        days: (8, 14),
        makes: &[],
        // (and potions, by how many are ill)
        asks: &[(HERBS, 2.5), (TEA, 1.4)],
        leaves: &[],
        roads: Roads::Open,
        comes: "There is a fever in {t}. It is in one street yet. The alchemists are selling all that they have, and the caravans are still going out.",
        over: "The fever has gone from {t}. People are out in the street, looking pale, and telling one another about it.",
        say: "I was hot; and then I was cold; and I saw my grandmother, and she was cross. A draught would have done it, if there had been one.",
        chance: true,
        camp: false,
        help: Some(("curepotion", 5)),
    },
    Kind {
        id: "herbblight",
        icon: "🥀",
        name: "Blight in the herb gardens of {t}",
        at: &[(2, 2), (VILLAGE, VILLAGE), (KANAK, KANAK), (DZIMBA, DZIMBA)],
        days: (9, 15),
        makes: &[(HERBS, 0.12)],
        asks: &[],
        leaves: &[(HERBS, 0.5)],
        roads: Roads::Open,
        comes: "There is a black spot on every leaf in the herb gardens of {t}. The alchemists will feel it, by and by.",
        over: "The herbs of {t} are coming up green again.",
        say: "It began with the sage. The sage! One can generally trust sage.",
        chance: true,
        camp: false,
        help: Some(("sa", 12)),
    },
    Kind {
        id: "herbyear",
        icon: "🌿",
        name: "A great year for herbs at {t}",
        at: &[(2, 2), (VILLAGE, VILLAGE), (KANAK, KANAK), (DZIMBA, DZIMBA)],
        days: (10, 16),
        makes: &[(HERBS, 2.2)],
        asks: &[],
        leaves: &[],
        roads: Roads::Open,
        comes: "It has rained at night and been fine by day, and one cannot see the path for herbs at {t}.",
        over: "They have got the last of the herbs in, at {t}.",
        say: "Take some. Please. My husband is sleeping under it.",
        chance: true,
        camp: false,
        help: None,
    },
    Kind {
        id: "trodden",
        icon: "🏝️",
        name: "An island has walked through {t}",
        // (those with open water by them)
        at: &[
            (1, 1),
            (3, 3),
            (VELA, VELA),
            (TOWN, TOWN),
            (DUSKHOLD, DUSKHOLD),
            (VILLAGE, VILLAGE),
            (KANAK, KANAK),
            (OSTIA, OSTIA),
            (HRAFN, HRAFN),
            (SAMAKI, SAMAKI),
            (HAVEN, HAVEN),
            (SKARV, SKARV),
        ],
        days: (3, 6),
        makes: &[],
        asks: &[(TIMBER, 2.0)],
        leaves: &[],
        roads: Roads::Open,
        comes: "{t} has been trodden on. They want timber there, and a new chart.",
        over: "The roofs are on again at {t}. The footprints are to be ponds.",
        say: "It looked in at my window. It was very polite. Then it put its foot down.",
        chance: false,
        camp: false,
        help: Some(("logs", 20)),
    },
];
/// of the days with fewer than two troubles, one in so many brings another
const TROUBLE_EVERY: f32 = 10.0;

impl Trouble {
    pub fn kind(&self) -> &'static Kind {
        &KINDS[self.key.0]
    }
    /// One of its sentences, with the towns' names in it.
    pub fn told(&self, s: &str) -> String {
        let s = s
            .replace("{t}", &name(self.key.1))
            .replace("{o}", &name(self.key.2));
        cap(&s)
    }
    /// What they say of it in town `t`, where it is any matter of theirs.
    pub fn said_in(&self, t: usize) -> Option<String> {
        let (_, a, b) = self.key;
        let s = self.kind().say;
        if t == a {
            Some(self.told(s))
        } else if t == b {
            Some(cap(&s.replace("{o}", &name(a))))
        } else {
            None
        }
    }
    pub fn shuts(&self, a: usize, b: usize) -> bool {
        let (_, t, o) = self.key;
        match self.kind().roads {
            Roads::Open => false,
            Roads::ByLand => (a == t || b == t) && !by_water(a, b),
            Roads::Between => (a, b) == (t, o) || (b, a) == (t, o),
        }
    }
}
/// Does anybody in that part of the world make this?
pub fn made_in(region: usize, g: usize) -> bool {
    let b = book();
    towns_of(region).into_iter().any(|t| b.cap[t][g] > 0.0)
}
/// Does town `t` make good `g`?
pub fn makes(t: usize, g: usize) -> bool {
    book().cap[t][g] > 0.0
}
/// Does town `t` deal in good `g` at all?
pub fn deals(t: usize, g: usize) -> bool {
    let b = book();
    b.want[t][g] > 0.0 || b.cap[t][g] > 0.0
}
/// The pairs of cities that send by water.
pub fn by_water(a: usize, b: usize) -> bool {
    matches!((a.min(b), a.max(b)), (0, 1) | (1, 3)) || over_sea(a, b)
}

/// Something to be told of, and in which part of the world.
pub type Told = (usize, String);
/// A caravan or boat: from, to, and the day it left.
pub type Way = (usize, usize, i64);
#[derive(Clone, Debug, PartialEq)]
pub struct Economy {
    /// the last game day reckoned
    pub day: i64,
    pub towns: [Town; TOWNS],
    pub road: Vec<Load>,
    /// the roads shut to a town (by flood, by war; from the console)
    pub shut: [bool; TOWNS],
    /// what troubles them just now; and what the next ones are drawn from,
    /// so that no two worlds have the same
    pub troubles: Vec<Trouble>,
    /// how the founded towns have fared
    pub growth: [Growth; TOWNS - FOUNDED],
    /// how each stands with the fever
    pub fevers: [Fever; TOWNS],
    /// who rules the towns, and what they think of one another
    pub polity: Polity,
    pub seed: u32,
    /// gold paid back to the player, to be put in the bank (not kept here:
    /// `game/purse.rs` takes it the same moment)
    pub paid: f32,
    /// how strong the dark powers of the North are, 0 to 1 (`sim.rs`: not
    /// kept here): the stronger, the more goes wrong there
    pub war: f32,
    /// what each town's council has settled on (`economy/council.rs`); the
    /// decision server's word for its next sitting, and the last day asked for
    /// (neither is kept)
    pub seats: [Seat; TOWNS],
    pub advice: [Option<(i64, Odds)>; TOWNS],
    pub asked: i64,
}

/// All that must be made for `d` to be left over: x = A x + d, the using up
/// followed back until there is nothing left of it (each round is under a
/// third of the last).
pub fn gross(d: &Goods) -> Goods {
    let mut x = *d;
    let mut round = *d;
    for _ in 0..40 {
        let mut next = [0.0; GOODS];
        for j in 0..GOODS {
            for i in 0..GOODS {
                next[i] += USES[j][i] * round[j];
            }
        }
        for i in 0..GOODS {
            x[i] += next[i];
        }
        round = next;
    }
    x
}

/// Is a fleet in port on this day?
pub fn fleet(day: i64) -> bool {
    day.rem_euclid(FLEET_EVERY) >= FLEET_EVERY - FLEET_DAYS
}

impl Economy {
    pub fn new(day: i64) -> Economy {
        let towns = std::array::from_fn(Town::quiet);
        let mut e = Economy {
            day: day - SETTLE,
            towns,
            road: vec![],
            shut: [false; TOWNS],
            troubles: vec![],
            growth: [Growth::NONE; TOWNS - FOUNDED],
            fevers: [Fever::NONE; TOWNS],
            polity: Polity::new(day),
            seed: 0,
            paid: 0.0,
            war: 0.5,
            seats: [Seat::NONE; TOWNS],
            advice: [None; TOWNS],
            asked: 0,
        };
        // (a world begins in quiet times)
        while e.day < day {
            e.day += 1;
            e.step();
        }
        e
    }

    /// The book is another than it was: towns that were not there begin as
    /// in a quiet year, and nothing is on its way to those that are gone.
    pub fn rebook(&mut self, was: &Book) {
        let now = book();
        for (k, (a, b)) in was.found.iter().zip(&now.found).enumerate() {
            let t = FOUNDED + k;
            if a.is_some() != b.is_some() {
                self.towns[t] = Town::quiet(t);
                self.shut[t] = false;
                self.growth[k] = Growth::NONE;
            }
        }
        self.road.retain(|l| there(l.from) && there(l.to));
    }

    /// Reckon every day up to `day`; what is worth telling of the last. (Far ahead,
    /// or gone back, the days between are passed over.)
    pub fn run_to(&mut self, day: i64) -> Vec<Told> {
        if day < self.day || day - self.day > 400 {
            self.day = day;
            self.troubles.clear();
        }
        let mut news = vec![];
        while self.day < day {
            self.day += 1;
            news = self.turn();
        }
        self.write_letters(&news);
        news
    }

    /// Run `n` days ahead, and leave the calendar where it was.
    pub fn ahead(&mut self, n: i64) -> Vec<String> {
        let day = self.day;
        let mut out = vec![];
        for _ in 0..n {
            self.day += 1;
            out.extend(self.turn().into_iter().map(|t| t.1));
        }
        let on = self.day - day;
        self.day = day;
        for t in &mut self.troubles {
            t.start -= on;
            t.until -= on;
        }
        for l in &mut self.road {
            l.sent -= on;
        }
        for h in &mut self.polity.halls {
            h.since -= on;
            h.backed = h.backed.saturating_sub(on);
        }
        for x in &mut self.polity.ties {
            x.until -= on;
        }
        self.polity.strife.shift(on);
        self.polity.word.shift(on);
        self.polity.cases.shift(on);
        for n in self.polity.notes.iter_mut().flatten() {
            n.day -= on;
        }
        for s in &mut self.seats {
            s.until = s.until.saturating_sub(on);
        }
        out
    }

    /// One day, and what chance brings with it.
    fn turn(&mut self) -> Vec<Told> {
        let mut out = vec![];
        let day = self.day;
        self.troubles.retain(|t| {
            // (a fever is over when nobody is ill, not by the calendar)
            let on = t.until > day || t.key.0 == FEVER;
            if !on {
                out.push((region_of(t.key.1), t.told(t.kind().over)));
            }
            on
        });
        let every = book().every;
        for n in 0..REGIONS {
            let lot = |salt: u32| {
                let salt = salt as i32 + n as i32 * 16;
                crate::world::hash(day as i32, salt, self.seed ^ 0x7_0b1e)
            };
            let on = (self.troubles.iter())
                // (fevers go their own way, and do not keep the rest off)
                .filter(|t| region_of(t.key.1) == n && t.key.0 != FEVER)
                .count();
            let often = if n == 1 { 0.4 + 0.8 * self.war } else { 1.0 };
            if every > 0.0 && on < 2 && lot(1) < often / every {
                // (whatever may happen here, and one of the places it may)
                let may: Vec<Key> = (KINDS.iter().enumerate())
                    .filter(|(_, k)| k.chance)
                    .flat_map(|(i, k)| k.at.iter().map(move |a| (i, a.0, a.1)))
                    .filter(|k| region_of(k.1) == n)
                    // (which have days of their own: `fever.rs`)
                    .filter(|k| k.0 != FEVER)
                    .collect();
                let mut kinds: Vec<usize> = may.iter().map(|k| k.0).collect();
                kinds.dedup();
                let k = kinds[(lot(2) * kinds.len() as f32) as usize % kinds.len()];
                let at: Vec<&Key> = may.iter().filter(|a| a.0 == k).collect();
                let key = *at[(lot(3) * at.len() as f32) as usize % at.len()];
                let (least, most) = KINDS[k].days;
                let days = least + ((most - least + 1) as f32 * lot(4)) as i64;
                out.extend(self.begin(key, days).map(|s| (n, s)));
            }
        }
        if every > 0.0 {
            out.extend(self.fevers_begin());
        }
        out.extend(self.politics());
        out.extend(self.sit());
        out.extend(self.step());
        self.sat();
        out.extend(self.fare());
        out
    }
    /// Something befalls a town of region `n`, good or bad, because the teller
    /// would have it so (`game/teller.rs`). `lot`: which, and for how long.
    pub fn befall(&mut self, n: usize, good: bool, lot: (f32, f32)) -> Option<String> {
        let kind = |k: &Kind| {
            let lucky = k.help.is_none()
                && !k.camp
                && k.roads == Roads::Open
                && k.makes.iter().chain(k.leaves).all(|m| m.1 >= 1.0)
                && !(k.makes.is_empty() && k.leaves.is_empty() && k.asks.is_empty());
            k.chance && lucky == good && (good || k.help.is_some() || k.camp)
        };
        let may: Vec<Key> = (KINDS.iter().enumerate())
            .filter(|(i, k)| *i != FEVER && kind(k))
            .flat_map(|(i, k)| k.at.iter().map(move |a| (i, a.0, a.1)))
            .filter(|k| region_of(k.1) == n)
            .filter(|k| !self.troubles.iter().any(|t| t.key.1 == k.1))
            .collect();
        let key = *may.get((lot.0 * may.len() as f32) as usize)?;
        let (least, most) = KINDS[key.0].days;
        let days = least + ((most - least) as f32 * lot.1 * 0.7) as i64;
        self.begin(key, days)
    }
    /// The days there is bread for in town `t`.
    pub fn bread_days(&self, t: usize) -> f32 {
        self.towns[t].store[GRAIN] / book().want[t][GRAIN].max(1e-3)
    }
    /// The town of region `n` that has the least bread, and the days it lasts.
    pub fn hungriest(&self, n: usize) -> Option<(usize, f32)> {
        (0..TOWNS)
            .filter(|&t| there(t) && region_of(t) == n && book().want[t][GRAIN] > 0.0)
            .map(|t| (t, self.bread_days(t)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// The founded towns draw families when they are fed and trade is
    /// lively, and lose them when they are hungry or nothing comes or goes.
    fn fare(&mut self) -> Vec<Told> {
        let mut out = vec![];
        for t in (FOUNDED..TOWNS).filter(|&t| there(t)) {
            let trade: f32 = (self.road.iter())
                .filter(|l| (l.from == t || l.to == t) && !self.closed(l.from, l.to))
                .map(|l| l.n * WORK[l.good])
                .sum();
            let hungry = self.towns[t].short[GRAIN];
            let was = &mut self.growth[t - FOUNDED];
            let day = if hungry > 0.05 {
                -1.0 - hungry
            } else if trade < 0.5 {
                -0.5
            } else {
                (0.4 + trade / 12.0).min(1.0)
            };
            was.luck = (was.luck + day).clamp(Growth::GO, Growth::COME);
            let name = name(t);
            let n = region_of(t);
            if was.luck >= Growth::COME && was.size < was.room.min(GROWN_MOST) {
                (was.size, was.luck) = (was.size + 1, 0.0);
                let s = format!("Trade is good in {name}: another family has come to live there.");
                out.push((n, s));
            } else if was.luck <= Growth::GO && was.size > 0 {
                (was.size, was.luck) = (was.size - 1, 0.0);
                let s = format!("Times are bad in {name}: a family has shut its house and gone.");
                out.push((n, s));
            }
        }
        out
    }
    /// Something has been done for founded town `k`, or to it: its fortunes
    /// lean that way.
    pub fn fortune(&mut self, k: usize, n: f32) {
        let g = &mut self.growth[k];
        g.luck = (g.luck + n).clamp(Growth::GO, Growth::COME);
    }
    /// How many live in town `t` when all is well there, of those it began
    /// with: 1, and something for each family come since.
    pub fn full(&self, t: usize) -> f32 {
        match t.checked_sub(FOUNDED) {
            Some(k) => 1.0 + 0.05 * self.growth[k].size as f32,
            None => 1.0,
        }
    }
    /// Trouble begins, today, for so many days: what is told of it. (Not
    /// where it is already. How long a fever lasts is its own affair.)
    pub fn begin(&mut self, key: Key, days: i64) -> Option<String> {
        // (a town has one harvest, good or bad: drought, flood or plenty)
        let corn = |k: usize| k <= 2 || k == BURNT;
        let same = |t: &Trouble| t.key == key || t.key.1 == key.1 && corn(t.key.0) && corn(key.0);
        if self.troubles.iter().any(same) {
            return None;
        }
        let days = if key.0 == FEVER {
            self.sicken(key.1)
        } else {
            days
        };
        let t = Trouble {
            key,
            start: self.day,
            until: self.day + days,
        };
        self.troubles.push(t);
        if key.0 == FEVER {
            self.note(key.1, polity::What::Fever, key.1, 0);
            self.open_case(key.1);
        }
        for &(g, part) in t.kind().leaves {
            self.towns[key.1].store[g] *= part;
        }
        Some(t.told(t.kind().comes))
    }
    /// And is put an end to: what is told of that.
    pub fn end(&mut self, key: Key) -> Option<String> {
        let k = self.troubles.iter().position(|t| t.key == key)?;
        let t = self.troubles.remove(k);
        Some(t.told(t.kind().over))
    }
    /// Does nothing go between these two?
    pub fn closed(&self, a: usize, b: usize) -> bool {
        a != b && book().road[a][b].1 == 0
            || self.shut[a]
            || self.shut[b]
            || self.troubles.iter().any(|t| t.shuts(a, b))
    }
    /// How the North fares: the roads shut there, and the troubles.
    pub fn north(&self) -> (usize, usize) {
        let here = |t: &&Trouble| region_of(t.key.1) == 1;
        let on = self.troubles.iter().filter(here).count();
        let shut = (self.troubles.iter().filter(here))
            .filter(|t| t.kind().roads != Roads::Open)
            .count();
        (shut, on)
    }
    /// How many times the usual, by what troubles the town.
    fn times(&self, t: usize, g: usize, of: fn(&Kind) -> &'static [(usize, f32)]) -> f32 {
        (self.troubles.iter())
            .filter(|x| x.key.1 == t)
            .flat_map(|x| of(x.kind()).iter().map(move |v| (x.key.0, v)))
            .filter(|(_, v)| v.0 == g)
            // (of a fever, as much as there are sick)
            .map(|(k, v)| match k {
                FEVER => 1.0 + (v.1 - 1.0) * self.craving(t),
                _ => v.1,
            })
            .product()
    }

    /// How many times the ordinary the ships of farther lands ask for today.
    fn ships(&self) -> f32 {
        if self.shut[PORT] {
            0.0
        } else if fleet(self.day) {
            FLEET_ASKS
        } else {
            1.0
        }
    }
    /// How full a town's purse is: 1 as a rule, below 0 when it owes.
    pub fn wealth(&self, t: usize) -> f32 {
        self.towns[t].gold / book().par[t]
    }
    /// Where there is money all is a little dearer, and where there is none
    /// a little cheaper.
    fn level(&self, t: usize) -> f32 {
        (1.0 + 0.045 * (self.wealth(t) - 1.0)).clamp(0.92, 1.1)
    }
    /// What part of what it would buy a town may have on credit.
    fn credit(&self, t: usize) -> f32 {
        (1.0 + self.wealth(t) / CREDIT).clamp(0.0, 1.0)
    }
    /// The purses at the end of a day: what is put by and what is dug up,
    /// what is paid back to the player, and what there is to tell of it.
    fn purses(&mut self, was: &[Town; TOWNS]) -> Vec<Told> {
        let b = book();
        let mut out = vec![];
        for t in (0..TOWNS).filter(|&t| there(t)) {
            let (par, w) = (b.par[t], &mut self.towns[t]);
            w.rent += (w.gold - was[t].gold - w.rent) / RENT_DAYS;
            w.gold += (par - w.gold) * HOARDED - RENTS * w.rent;
            w.gold = w.gold.clamp(-CREDIT * 1.4 * par, 8.0 * par);
            // (once it is on its feet: a tenth of what it has, till all is paid)
            if w.owed > 0.0 && w.gold > 0.5 * par {
                let pay = w.owed.min((0.02 * w.gold).max(100.0)).round().max(1.0);
                w.gold -= pay;
                w.owed = (w.owed - pay).max(0.0);
                self.paid += pay;
                if w.owed < 1.0 {
                    w.owed = 0.0;
                    out.push((
                        region_of(t),
                        format!("{} has paid thee back all it owed.", cap(&name(t))),
                    ));
                }
            }
        }
        out
    }
    /// What is said in the street of a town's purse, when there is anything to
    /// say.
    pub fn purse_talk(&self, t: usize) -> Option<&'static str> {
        match self.wealth(t) {
            w if w >= RICH => Some("We have never had such a year. My neighbour has gilded his gate; and it is not even a good gate."),
            w if w < 0.0 => Some("The town owes money to everybody. They have started to count the candles."),
            w if w < POOR => Some("Purses are thin. One buys half an onion, these days, and goes back for the other half."),
            _ => None,
        }
    }
    /// The player lends a town so much: it will pay back `BACK` times that.
    pub fn lend(&mut self, t: usize, n: f32) {
        self.towns[t].gold += n;
        self.towns[t].owed += (n * BACK).round();
    }

    /// What town `t` asks for today.
    fn wants(&self, t: usize) -> Goods {
        let ships = if t == PORT { self.ships() } else { 0.0 };
        let b = book();
        std::array::from_fn(|g| {
            // (what is very dear people do without, but for bread; and they buy
            // more or less by what is in the purse)
            let dear = self.towns[t].price[g] / b.cost[t][g];
            let buy = if g == GRAIN {
                1.0
            } else {
                (1.6 / dear).min(1.0).powi(2) * (0.75 + 0.25 * self.wealth(t)).clamp(0.6, 1.3)
            };
            b.want[t][g]
                * self.towns[t].people
                * self.times(t, g, |k| k.asks)
                * self.asked_more(t, g)
                * buy
                + SHIPS[g] * ships
                // (the sick do not ask what it costs)
                + if g == POTIONS { self.physic(t) } else { 0.0 }
        })
    }

    /// One day.
    pub fn step(&mut self) -> Vec<Told> {
        let was = self.towns.clone();
        let b = book();
        let lands: Vec<Vec<usize>> = (0..REGIONS).map(towns_of).collect();
        let made: Vec<[bool; GOODS]> = (0..REGIONS)
            .map(|n| std::array::from_fn(|g| made_in(n, g)))
            .collect();
        // what was on the road comes in
        let mut shut = [[false; TOWNS]; TOWNS];
        for (a, row) in shut.iter_mut().enumerate() {
            for (b, s) in row.iter_mut().enumerate() {
                *s = self.closed(a, b);
            }
        }
        let towns = &mut self.towns;
        let mut came = vec![];
        self.road.retain_mut(|l| {
            if shut[l.from][l.to] {
                return true;
            }
            l.days = l.days.saturating_sub(1);
            if l.days == 0 {
                towns[l.to].store[l.good] += l.n;
                if l.fever {
                    came.push((l.from, l.to));
                }
                // (paid for at the door, half way between the two prices)
                let (p, q) = (towns[l.from].price[l.good], towns[l.to].price[l.good]);
                let pay = l.n * b.value[l.good] * (p + q) / 2.0;
                if l.from != l.to {
                    towns[l.to].gold -= pay;
                    towns[l.from].gold += pay;
                }
            }
            l.days > 0
        });
        // 1. want
        let want: [Goods; TOWNS] = std::array::from_fn(|t| self.wants(t));
        // 2. plan: the wants of all, and a part of what the stores lack (or
        // less, of what they are too full of)
        // (each part of the world for itself)
        let plans: [Goods; REGIONS] = std::array::from_fn(|n| {
            let mut d = [0.0; GOODS];
            for &t in &lands[n] {
                let u = usual(t);
                for g in 0..GOODS {
                    let lack = STORE_DAYS * u[g] - self.towns[t].store[g];
                    d[g] += want[t][g] + lack / 6.0;
                }
            }
            for l in self.road.iter().filter(|l| lands[n].contains(&l.to)) {
                d[l.good] -= l.n / 6.0;
            }
            gross(&d.map(|v| v.max(0.0)))
        });
        // 3. make
        for t in 0..TOWNS {
            if !there(t) {
                continue;
            }
            let land = &lands[region_of(t)];
            let x = &plans[region_of(t)];
            let mut go: Goods = std::array::from_fn(|g| {
                let all: f32 = land.iter().map(|&k| self.most(k, g)).sum();
                let cap = self.most(t, g);
                // (nobody goes on making what he has the cellar full of)
                let full = self.towns[t].store[g] / (STORE_DAYS * usual(t)[g]).max(1e-3);
                if all <= 0.0 {
                    0.0
                } else {
                    (x[g] * cap / all).min(cap) * (4.0 - full).clamp(0.0, 1.0)
                }
            });
            // (with the bin near empty a town sows all it has, whatever the
            // others would like of it)
            if self.towns[t].store[GRAIN] < 3.0 * want[t][GRAIN] {
                go[GRAIN] = self.most(t, GRAIN);
            }
            // no more than there are hands for, the fields first
            let hands = b.hands[t] * self.towns[t].people * self.afoot(t);
            let fields = go[GRAIN] * WORK[GRAIN];
            let work: f32 = (1..GOODS).map(|g| go[g] * WORK[g]).sum();
            if fields + work > hands {
                let part = ((hands - fields) / work).max(0.0);
                for v in &mut go[1..] {
                    *v *= part;
                }
                go[GRAIN] = go[GRAIN].min(hands / WORK[GRAIN]);
            }
            // nor than there is in store to make it of; the people's own
            // bread for the day is not to be fed to silkworms
            let s = &mut self.towns[t];
            let have: Goods = std::array::from_fn(|i| {
                let kept = if i == GRAIN { want[t][GRAIN] } else { 0.0 };
                (s.store[i] - kept).max(0.0)
            });
            let need: Goods =
                std::array::from_fn(|i| (0..GOODS).map(|g| go[g] * USES[g][i]).sum::<f32>());
            let part: Goods = std::array::from_fn(|i| {
                if need[i] > have[i] {
                    have[i] / need[i]
                } else {
                    1.0
                }
            });
            for g in 0..GOODS {
                let k = (0..GOODS)
                    // (what is not made in their part of the world they do
                    // without: the North sews its sails with flax)
                    .filter(|&i| USES[g][i] > 0.0 && made[region_of(t)][i])
                    // (worn tools and bare backs slow work down, and do not
                    // stop it: tools are made with tools, and a land that
                    // had once run out of them would make nothing again)
                    .map(|i| match i {
                        // (seed corn is not eaten)
                        GRAIN if g == GRAIN => {
                            (s.store[GRAIN] / (go[GRAIN] * USES[GRAIN][GRAIN]).max(1e-3)).min(1.0)
                        }
                        IRON | CARTS => part[i].max(0.35),
                        _ => part[i],
                    })
                    .fold(1.0, f32::min);
                // (corn grows, if poorly, for worn hoes and borrowed seed)
                // and old iron can always be beaten into something
                go[g] *= match g {
                    GRAIN => k.max(0.6),
                    IRON => k.max(0.25),
                    _ => k,
                };
            }
            for g in 0..GOODS {
                for i in 0..GOODS {
                    s.store[i] = (s.store[i] - go[g] * USES[g][i]).max(0.0);
                }
            }
            for g in 0..GOODS {
                s.store[g] += go[g];
            }
            s.made = go;
        }
        // 4. consume, and leave, or come back
        let ships = self.ships();
        for (t, w) in want.iter().enumerate() {
            let full = self.full(t);
            let s = &mut self.towns[t];
            for g in 0..GOODS {
                // (of tools and carts the workshops keep back half)
                let sold = if matches!(g, IRON | CARTS) { 0.5 } else { 1.0 };
                let got = (s.store[g] * sold).min(w[g]);
                s.store[g] -= got;
                s.short[g] = if w[g] > 0.0 { 1.0 - got / w[g] } else { 0.0 };
                // (the ships of farther lands pay in silver)
                if t == PORT && ships > 0.0 {
                    let theirs = got * (SHIPS[g] * ships / w[g].max(1e-6)).min(1.0);
                    s.gold += theirs * s.price[g] * b.value[g];
                }
            }
            let hungry = s.short[GRAIN];
            s.people = if hungry > 0.05 {
                (s.people - 0.03 * hungry).max(0.25)
            } else {
                (s.people + 0.004).min(full)
            };
        }
        // (and the sick are the better for what they had of it)
        let sick = self.sick_day(&came);
        // 5. price
        for t in 0..TOWNS {
            for g in 0..GOODS {
                let to = (self.scarcity(t, g) * self.level(t)).clamp(LOW, HIGH) * b.cost[t][g];
                self.towns[t].price[g] += (to - self.towns[t].price[g]) * 0.35;
            }
        }
        self.send();
        let mut out = self.purses(&was);
        out.extend(self.news(&was));
        out.extend(sick);
        out
    }

    /// The most of good `g` that town `t` makes in a day, with the people
    /// that are there. (Fewer hands on the same fields: each brings in more.)
    fn most(&self, t: usize, g: usize) -> f32 {
        let p = self.towns[t].people;
        book().cap[t][g]
            * if g == GRAIN { p.sqrt() } else { p }
            * self.afoot(t)
            * self.times(t, g, |k| k.makes)
            * self.made_more(t, g)
    }

    /// How scarce good `g` is in town `t`: 1 with the store it likes.
    pub fn scarcity(&self, t: usize, g: usize) -> f32 {
        scarce(t, g, self.towns[t].store[g])
    }

    /// 6. send: from each town, of each good, to the towns it gains by, the
    /// best first.
    fn send(&mut self) {
        let b = book();
        for from in 0..TOWNS {
            if self.shut[from] {
                continue;
            }
            for g in 0..GOODS {
                let here = self.towns[from].price[g];
                let mut best: Vec<(usize, f32)> = (0..TOWNS)
                    .filter(|&to| to != from && !self.closed(from, to))
                    // (in a war nothing goes between the two but bread)
                    .filter(|&to| g == GRAIN || self.tie(from, to) != polity::WAR)
                    .map(|to| {
                        let freight = b.road[from][to].0 / WORK[g] * self.toll(from, to);
                        (to, self.towns[to].price[g] - here - freight)
                    })
                    .filter(|b| b.1 > 0.0)
                    .collect();
                best.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (to, gain) in best {
                    // what it can spare, and what is wanting there and not
                    // already on its way
                    // (the more is to be had for it, the less is kept back)
                    let keep = 0.5 / (1.0 + gain) * STORE_DAYS * usual(from)[g];
                    let spare = self.towns[from].store[g] - keep;
                    let coming: f32 = (self.road.iter())
                        .filter(|l| l.to == to && l.good == g)
                        .map(|l| l.n)
                        .sum();
                    let lack = 1.2 * STORE_DAYS * self.laid_by(to, g) * usual(to)[g]
                        - self.towns[to].store[g]
                        - coming
                        // (and some days of what the sick there drink)
                        + if g == POTIONS { 4.0 * self.physic(to) } else { 0.0 };
                    // (bread is always to be had on credit)
                    let ill = g == POTIONS && self.ill(to) > 0.0;
                    let trust = if g == GRAIN || ill {
                        1.0
                    } else {
                        self.credit(to)
                    };
                    let n = (spare * 0.35).min(lack * (gain * 2.0).min(1.0)) * trust;
                    if n > 0.05 {
                        self.towns[from].store[g] -= n;
                        self.road.push(Load {
                            from,
                            sent: self.day,
                            to,
                            good: g,
                            n,
                            days: b.road[from][to].1,
                            fever: self.infects(from, to),
                        });
                    }
                }
            }
        }
    }

    /// What people would be talking of.
    fn news(&self, was: &[Town; TOWNS]) -> Vec<Told> {
        let mut out = vec![];
        let bk = book();
        for t in (0..TOWNS).filter(|&t| there(t)) {
            let (n, name) = (region_of(t), name(t));
            let (a, b) = (&was[t], &self.towns[t]);
            for g in 0..GOODS {
                let (p, q) = (a.price[g] / bk.cost[t][g], b.price[g] / bk.cost[t][g]);
                if !made_in(region_of(t), g) || !deals(t, g) {
                    continue;
                }
                if p < 1.7 && q >= 1.7 {
                    out.push((
                        n,
                        format!(
                            "There is little {} left in {name}, and it is dear.",
                            GOOD_NAMES[g]
                        ),
                    ));
                } else if p > 0.62 && q <= 0.62 {
                    out.push((
                        n,
                        format!(
                            "There is more {} in {name} than anybody knows what to do with.",
                            GOOD_NAMES[g]
                        ),
                    ));
                }
            }
            let (p, q) = (a.gold / bk.par[t], b.gold / bk.par[t]);
            if p < RICH && q >= RICH {
                out.push((
                    n,
                    format!("There is money in {name}: they are gilding things."),
                ));
            } else if p >= 0.0 && q < 0.0 {
                out.push((
                    n,
                    format!(
                        "{} is in debt, and its shops are putting up shutters.",
                        cap(&name)
                    ),
                ));
            } else if p < 0.0 && q >= 0.0 {
                out.push((n, format!("{} is out of debt.", cap(&name))));
            }
            if a.people >= 0.85 && b.people < 0.85 {
                out.push((
                    n,
                    format!("There is no bread in {name}. People are leaving."),
                ));
            } else if a.people < 0.97 && b.people >= 0.97 {
                out.push((n, format!("The empty houses in {name} are lived in again.")));
            }
        }
        if fleet(self.day) && !fleet(self.day - 1) {
            out.push((
                0,
                "A great fleet has come into Quanzhou, and is buying.".into(),
            ));
        }
        out
    }

    // ------------------------------------------------------ on the road

    /// The caravans and boats under way: from, to, and the day they left.
    pub fn convoys(&self) -> Vec<Way> {
        let mut v: Vec<Way> = (self.road.iter())
            .filter(|l| l.from != l.to && !self.closed(l.from, l.to))
            .map(|l| (l.from, l.to, l.sent))
            .collect();
        v.sort();
        v.dedup();
        v
    }
    /// The days one is on the way.
    pub fn way_days(w: Way) -> u8 {
        book().road[w.0][w.1].1
    }
    /// What one carries.
    pub fn cargo(&self, w: Way) -> [f32; GOODS] {
        let mut v = [0.0; GOODS];
        for l in self.road.iter().filter(|l| (l.from, l.to, l.sent) == w) {
            v[l.good] += l.n;
        }
        v
    }
    /// Take that part (0 to 1) of what one carries: what was taken, which
    /// now comes to no market.
    pub fn rob(&mut self, w: Way, part: f32) -> [f32; GOODS] {
        let mut v = [0.0; GOODS];
        for l in self.road.iter_mut() {
            if (l.from, l.to, l.sent) == w {
                v[l.good] += l.n * part;
                l.n *= 1.0 - part;
            }
        }
        self.road.retain(|l| l.n > 0.01);
        v
    }

    // --------------------------------------------------------- the shops

    /// What `n` of an item that is `size` of good `g` come to, times the
    /// price in the lists: each one bought makes the next a little dearer,
    /// and each one sold (`n` below 0) a little cheaper. The store is left
    /// as it was.
    pub fn quote(&self, t: usize, g: usize, size: f32, n: i32) -> f32 {
        let step = if n > 0 { -size } else { size };
        let (mut store, mut price) = (self.towns[t].store[g], self.towns[t].price[g]);
        let mut sum = 0.0;
        for _ in 0..n.abs() {
            let was = price;
            (store, price) = moved(t, g, store, price, step);
            sum += (was + price) / 2.0;
        }
        sum
    }
    /// What a provisioner of town `t` has of all that: what the town deals
    /// in, and of what comes from the other end of the world, what is there.
    pub fn wares(&self, t: usize) -> Vec<&'static str> {
        (TRADE_WARES.iter().copied())
            .filter(|id| {
                let d = &crate::data::ITEMS[crate::data::item_idx(id)];
                good_of(d).is_some_and(|(g, size)| {
                    deals(t, g) && (made_in(region_of(t), g) || self.left(t, g, size) > 0)
                })
            })
            .collect()
    }
    /// How many of `size` there are to be had.
    pub fn left(&self, t: usize, g: usize, size: f32) -> u32 {
        (self.towns[t].store[g] / size) as u32
    }
    /// Put `n` of a good into a town's store (or take it out): the price it
    /// went at.
    pub fn trade(&mut self, t: usize, g: usize, n: f32) -> f32 {
        let p = self.towns[t].price[g];
        let (store, price) = moved(t, g, self.towns[t].store[g], p, n);
        self.towns[t].store[g] = store;
        self.towns[t].price[g] = price;
        // (and the gold for it goes in at one door and out at the other)
        self.towns[t].gold -= n * book().value[g] * (p + price) / 2.0;
        (p + price) / 2.0
    }

    /// What is dear and what is cheap in a town, for its shopkeepers to say.
    pub fn talk(&self, t: usize) -> String {
        let p = &self.towns[t].price;
        let pick = |f: &dyn Fn(f32) -> bool| {
            let v: Vec<&str> = (0..GOODS)
                .filter(|&g| deals(t, g) && f(p[g]))
                .map(|g| GOOD_NAMES[g])
                .collect();
            v.join(", ")
        };
        let (dear, cheap) = (pick(&|v| v >= 1.22), pick(&|v| v <= 0.85));
        let mut s = format!("In {}", name(t));
        match (dear.is_empty(), cheap.is_empty()) {
            (true, true) => s.push_str(" nothing is dear and nothing is cheap."),
            (false, true) => s.push_str(&format!(", dear: {dear}.")),
            (true, false) => s.push_str(&format!(", cheap: {cheap}.")),
            _ => s.push_str(&format!(", dear: {dear}; cheap: {cheap}.")),
        }
        if self.towns[t].people < 0.85 {
            s.push_str(" Half the street is gone for want of bread.");
        }
        s.push_str(match self.wealth(t) {
            w if w >= RICH => " There is money about: nobody asks what a thing costs.",
            w if w < 0.0 => " The town is in debt to all its neighbours.",
            w if w < POOR => " Purses are thin.",
            _ => "",
        });
        let woes = self.troubles.iter().filter_map(|x| x.said_in(t));
        for w in woes.chain(self.fever_said(t)) {
            s.push(' ');
            s.push_str(&w);
        }
        s
    }

    /// The books, for the console: of the one town, or of one part of the
    /// world.
    pub fn table(&self, only: Option<usize>) -> String {
        self.books(|t| only.is_none_or(|o| o == t))
    }
    pub fn books(&self, of: impl Fn(usize) -> bool) -> String {
        let mut s = format!(
            "day {}{}\n",
            self.day,
            if fleet(self.day) {
                " · a fleet is in at Quanzhou"
            } else {
                ""
            }
        );
        for t in self.troubles.iter().filter(|x| of(x.key.1) || of(x.key.2)) {
            s.push_str(&format!(
                "{} · {} days more\n",
                t.told(t.kind().name),
                t.until - self.day
            ));
        }
        for t in (0..TOWNS).filter(|&t| there(t) && of(t)) {
            let w = &self.towns[t];
            s.push_str(&format!(
                "{} · people {:.0}% · {:.0} gold ({:.0}%){}{}{}\n",
                cap(&name(t)),
                w.people * 100.0,
                w.gold,
                self.wealth(t) * 100.0,
                if w.owed > 0.0 {
                    format!(" · owes thee {:.0}", w.owed)
                } else {
                    String::new()
                },
                if self.shut[t] { " · roads shut" } else { "" },
                self.fever_books(t)
            ));
            for g in (0..GOODS).filter(|&g| deals(t, g)) {
                s.push_str(&format!(
                    "  {}: price ×{:.2} · store {:.0} · made {:.1}{}\n",
                    GOOD_NAMES[g],
                    w.price[g],
                    w.store[g],
                    w.made[g],
                    if w.short[g] > 0.05 {
                        format!(" · short {:.0}%", w.short[g] * 100.0)
                    } else {
                        String::new()
                    }
                ));
            }
        }
        s.push_str(&format!("{} loads on the road", self.road.len()));
        s
    }

    // --------------------------------------------------------- the save

    pub fn save(&self) -> String {
        let row = |v: &Goods| v.map(|x| format!("{x:.2}")).join(",");
        let towns: Vec<String> = (0..TOWNS)
            .map(|k| {
                let t = &self.towns[kept_town(k)];
                format!(
                    "{}/{}/{}/{}/{:.4}/{:.0}/{:.0}/{:.0}",
                    row(&t.store),
                    row(&t.price),
                    row(&t.made),
                    row(&t.short),
                    t.people,
                    t.gold,
                    t.owed,
                    t.rent
                )
            })
            .collect();
        let road: Vec<String> = (self.road.iter())
            .map(|l| {
                let Load {
                    from,
                    sent,
                    to,
                    good,
                    n,
                    days,
                    fever,
                } = l;
                let ill = if *fever { ",1" } else { "" };
                let (from, to) = (kept_as(*from), kept_as(*to));
                format!("{to},{good},{n:.2},{days},{from},{sent}{ill}")
            })
            .collect();
        let shut: String = (0..TOWNS)
            .map(|k| if self.shut[kept_town(k)] { '1' } else { '0' })
            .collect();
        let troubles: Vec<String> = (self.troubles.iter())
            .map(|t| {
                let (k, a, b) = (t.key.0, kept_as(t.key.1), kept_as(t.key.2));
                // (by its name: there may be more kinds one day)
                format!("{},{a},{b},{},{}", KINDS[k].id, t.start, t.until)
            })
            .collect();
        format!(
            "{}|{}|{}|{shut}|{}|{}|{}|{}|{}|{}",
            self.day,
            towns.join(";"),
            road.join(";"),
            self.seed,
            troubles.join(";"),
            (self.growth.iter())
                .map(|g| format!("{},{:.2},{}", g.size, g.luck, g.room))
                .collect::<Vec<_>>()
                .join(";"),
            self.seats_kept(),
            self.fevers_kept(),
            self.polity_kept()
        )
    }
    pub fn load(s: &str) -> Option<Economy> {
        let mut p = s.split('|');
        let day = p.next()?.parse().ok()?;
        let row = |s: &str, lo: f32, hi: f32| -> Option<Vec<f32>> {
            let v: Vec<f32> = s
                .split(',')
                .map(|x| x.parse::<f32>().ok().filter(|x| x.is_finite()))
                .map(|x| x.map(|x| x.clamp(lo, hi)))
                .collect::<Option<_>>()?;
            Some(v)
        };
        // (the first saves knew neither glass nor salt, nor Velaquara: what
        // they do not say is as in a quiet year)
        let row = |s: &str, lo: f32, hi: f32, usual: Goods| -> Option<Goods> {
            let v = row(s, lo, hi)?;
            let mut out = usual;
            (7..=GOODS).contains(&v.len()).then_some(())?;
            out[..v.len()].copy_from_slice(&v);
            Some(out)
        };
        let gold = |s: Option<&str>, or: f32| match s {
            None => Some(or),
            Some(s) => (s.parse::<f32>().ok()).filter(|v| v.is_finite() && v.abs() < 1e8),
        };
        let rows = p.next()?;
        let moneyed = rows.split(';').next()?.split('/').count() > 5;
        let mut towns: Vec<Town> = (rows.split(';'))
            .enumerate()
            .take(TOWNS)
            .map(|(k, t)| {
                let mut f = t.split('/');
                let was = Town::quiet(kept_town(k));
                Some(Town {
                    store: row(f.next()?, 0.0, 1e6, was.store)?,
                    price: row(f.next()?, 0.05, 10.0, was.price)?,
                    made: row(f.next()?, 0.0, 1e6, was.made)?,
                    short: row(f.next()?, 0.0, 1.0, was.short)?,
                    people: f.next()?.parse::<f32>().ok()?.clamp(0.25, 2.0),
                    // (the first saves knew no money)
                    gold: gold(f.next(), was.gold)?,
                    owed: gold(f.next(), 0.0)?.max(0.0),
                    rent: gold(f.next(), 0.0)?,
                })
            })
            .collect::<Option<_>>()?;
        if towns.len() < 4 {
            return None;
        }
        // (a save from before there was money: each has what it would have
        // had by now, and pays the rents it would)
        if !moneyed {
            let settled = Economy::new(0);
            for (k, t) in towns.iter_mut().enumerate() {
                let was = &settled.towns[kept_town(k)];
                (t.gold, t.rent) = (was.gold, was.rent);
            }
        }
        towns.extend((towns.len()..TOWNS).map(|k| Town::quiet(kept_town(k))));
        let mut towns: Vec<Town> = (0..TOWNS).map(|t| towns[kept_as(t)].clone()).collect();
        // (founded since it was saved)
        for t in (FOUNDED..TOWNS).filter(|&t| there(t)) {
            if towns[t].store.iter().sum::<f32>() <= 0.0 {
                towns[t] = Town::quiet(t);
            }
        }
        let road = (p.next()?.split(';'))
            .filter(|l| !l.is_empty())
            .map(|l| {
                let v: Vec<f64> = l.split(',').filter_map(|x| x.parse().ok()).collect();
                // (the first saves did not say where from: such goods come
                // in, but are not met with on the way)
                let fever = v.len() == 7 && v[6] == 1.0;
                let (to, good, n, days, from, sent) = match v[..v.len().min(6)] {
                    [to, good, n, days] => (to, good, n, days, to, 0.0),
                    [to, good, n, days, from, sent] => (to, good, n, days, from, sent),
                    _ => return None,
                };
                Some(Load {
                    from: kept_town(from as usize).min(TOWNS - 1),
                    sent: sent as i64,
                    to: kept_town(to as usize),
                    good: good as usize,
                    n: n.clamp(0.0, 1e6) as f32,
                    days: days as u8,
                    fever,
                })
                .filter(|l| l.to < TOWNS && l.good < GOODS)
            })
            .collect::<Option<_>>()?;
        let mut shut = [false; TOWNS];
        for (k, c) in p.next().unwrap_or("").chars().take(TOWNS).enumerate() {
            shut[kept_town(k)] = c == '1';
        }
        // (earlier saves had neither)
        let seed = p.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let troubles: Vec<Trouble> = (p.next().unwrap_or("").split(';'))
            .filter_map(|s| {
                let v: Vec<&str> = s.split(',').collect();
                let [id, a, b, start, until] = v[..] else {
                    return None;
                };
                let k = KINDS.iter().position(|k| k.id == id)?;
                let at = (kept_town(a.parse().ok()?), kept_town(b.parse().ok()?));
                KINDS[k].at.contains(&at).then_some(())?;
                Some(Trouble {
                    key: (k, at.0, at.1),
                    start: start.parse().ok()?,
                    until: until.parse().ok()?,
                })
            })
            .collect();
        let mut growth = [Growth::NONE; TOWNS - FOUNDED];
        for (g, s) in growth.iter_mut().zip(p.next().unwrap_or("").split(';')) {
            let v: Vec<f32> = s.split(',').filter_map(|n| n.parse().ok()).collect();
            if let [size, luck, room] = v[..] {
                *g = Growth {
                    size: (size as u8).min(GROWN_MOST),
                    luck: luck.clamp(Growth::GO, Growth::COME),
                    room: (room as u8).min(GROWN_MOST),
                };
            }
        }
        // (earlier saves knew no councils)
        let seats = Self::seats_from(p.next().unwrap_or(""), day);
        let fevers = Self::fevers_from(p.next().unwrap_or(""), &troubles);
        let polity = Self::polity_from(&mut p, day);
        Some(Economy {
            day,
            towns: towns.try_into().ok()?,
            road,
            shut,
            troubles,
            growth,
            fevers,
            polity,
            seed,
            paid: 0.0,
            war: 0.5,
            seats,
            advice: [None; TOWNS],
            asked: 0,
        })
    }
}

/// What goes through town `t` on an ordinary day: its people's wants, the
/// ships', what goes into its own making, and a part of what it makes to
/// send away.
fn usual(t: usize) -> Goods {
    book().usual[t]
}

fn scarce(t: usize, g: usize, store: f32) -> f32 {
    let like = STORE_DAYS * usual(t)[g];
    (like / store.max(0.01)).sqrt().clamp(LOW, HIGH)
}
/// The store and the price once `n` is put in (or taken out): the price
/// follows at once, by as much as the scarcity changed.
fn moved(t: usize, g: usize, store: f32, price: f32, n: f32) -> (f32, f32) {
    let to = (store + n).max(0.0);
    (to, price * scarce(t, g, to) / scarce(t, g, store))
}

/// Which good a thing in the shops is, and how much of one: `None` for what
/// the towns do not reckon with. Magic is not made of clay and iron, and
/// neither is anything made of silver or mythril.
pub fn good_of(d: &ItemDef) -> Option<(usize, f32)> {
    let g = match d.id {
        "bread" | "mooncake" | "ale" => GRAIN,
        "silk" => SILK,
        "tea" | "rosetea" => TEA,
        "porcelain" => PORCELAIN,
        "logs" => TIMBER,
        "goblet" => GLASS,
        "salt" => SALT,
        "wool" | "cloth" => WOOL,
        "boat" => CARTS,
        "pepper" => SPICE,
        "cotton" => COTTON,
        "frankincense" => INCENSE,
        "oliveoil" => OIL,
        "amphora" | "wine" => WINE,
        "emberspice" => EMBER,
        "furs" | "furmantle" => FURS,
        "amber" => AMBER,
        "golddust" => GOLD,
        "moonpetal" => PETAL,
        "starglass" => STAR,
        "mythril" => MYTHRIL,
        "moonsilver" => MOONSILVER,
        "dwarfclock" => CLOCKS,
        "whaleoil" => WHALE,
        "redpot" => REDWARE,
        "herbs" | "ga" | "gi" | "mr" | "ns" | "bm" => HERBS,
        "healpotion" | "curepotion" | "manapotion" | "nightsight" | "poisonpotion"
        | "greaterheal" | "strength" | "swiftness" | "stoneskin" | "unseen" | "silvertongue"
        | "foresight" => POTIONS,
        "ingot" | "dagger" | "katana" | "broadsword" | "longsword" | "hatchet" | "mace"
        | "warhammer" | "greataxe" | "pickaxe" | "ringmail" | "chainmail" | "platemail"
        | "buckler" | "heater" | "smithhammer" | "saw" | "scissors" | "lockpick" => IRON,
        f if f.starts_with("f_") => TIMBER,
        _ => return None,
    };
    // (a day's work is a hundred gold)
    let mut one = [0.0; GOODS];
    one[g] = 1.0;
    let x = gross(&one);
    let days: f32 = (0..GOODS).map(|i| x[i] * WORK[i]).sum();
    Some((g, d.price as f32 / (100.0 * days)))
}

/// What such a cargo is worth, in gold, at the cost of making it.
pub fn worth(v: &[f32; GOODS]) -> f32 {
    let x = gross(v);
    (0..GOODS).map(|i| x[i] * WORK[i]).sum::<f32>() * 100.0
}

/// What a provisioner in a trading town has besides the usual.
pub const TRADE_WARES: [&str; 25] = [
    "bread",
    "tea",
    "silk",
    "porcelain",
    "goblet",
    "salt",
    "wool",
    "cloth",
    "pepper",
    "cotton",
    "frankincense",
    "oliveoil",
    "amphora",
    "emberspice",
    "furs",
    "amber",
    "golddust",
    "moonpetal",
    "starglass",
    "mythril",
    "moonsilver",
    "dwarfclock",
    "whaleoil",
    "redpot",
    "herbs",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_gives_what_the_plan_worked_through() {
        let mut d = [0.0; GOODS];
        d[..7].copy_from_slice(&[100.0, 10.0, 15.0, 5.0, 8.0, 6.0, 3.0]);
        let x = gross(&d);
        for (a, b) in x.iter().zip([118.6, 10.2, 15.0, 22.4, 8.0, 13.0, 8.0]) {
            assert!((a - b).abs() < 0.06, "{x:?}");
        }
        // what is made, less what is used up in the making, is what was
        // wanted
        for i in 0..GOODS {
            let used: f32 = (0..GOODS).map(|j| USES[j][i] * x[j]).sum();
            assert!((x[i] - used - d[i]).abs() < 1e-3);
        }
        // three times the porcelain wants half as much clay and wood again
        let mut more = d;
        more[PORCELAIN] *= 3.0;
        assert!((gross(&more)[TIMBER] / x[TIMBER] - 1.48).abs() < 0.01);
    }

    #[test]
    fn a_hundred_years_go_by_and_nobody_starves() {
        let mut e = Economy::new(0);
        let mut sum = [[0.0f64; GOODS]; TOWNS];
        let mut short = [[0.0f64; GOODS]; TOWNS];
        let n = 36_500;
        for _ in 0..n {
            e.day += 1;
            e.step();
            for t in 0..TOWNS {
                let w = &e.towns[t];
                assert!(w.people > 0.99, "day {}: {}", e.day, e.table(None));
                for g in 0..GOODS {
                    let k = w.price[g] / book().cost[t][g];
                    assert!((0.39..=3.01).contains(&k), "{}", e.table(None));
                    assert!(w.store[g].is_finite() && w.store[g] >= 0.0);
                    sum[t][g] += w.price[g] as f64;
                    short[t][g] += w.short[g] as f64;
                }
            }
            assert!(e.road.len() < 430, "{}", e.road.len());
        }
        for t in 0..TOWNS {
            for g in 0..GOODS {
                let (p, s) = (sum[t][g] / n as f64, short[t][g] / n as f64);
                if !deals(t, g) || !made_in(region_of(t), g) {
                    continue;
                }
                // (Shabwa's incense is dear in Rome, at the far end of it all)
                assert!(
                    (0.45..3.0).contains(&p),
                    "{t} {g}: ×{p:.2}\n{}",
                    e.table(None)
                );
                assert!(s < 0.05, "{t} {g}: short {s:.2}\n{}", e.table(None));
            }
        }
        // each is cheapest where it is known for it
        for (g, t) in [
            (SILK, 1),
            (TEA, 2),
            (PORCELAIN, 2),
            (IRON, 0),
            (GLASS, 4),
            (SALT, 4),
            (IRON, KARAK),
            (SALT, KARAK),
            (WOOL, VILLAGE),
            (GRAIN, VILLAGE),
            (COTTON, SURYA),
            (SPICE, KANAK),
            (INCENSE, SHABWA),
            (WINE, ROMA),
            (OIL, OSTIA),
            // (Hrafnvik has amber besides; the clan has bears)
            (FURS, HARG),
            (AMBER, HRAFN),
            (EMBER, ZAFARAN),
            (SALT, MILH),
            (GLASS, HAJAR),
            (IRON, HAJAR),
            (GOLD, DZIMBA),
            (GRAIN, SAMAKI),
            (PETAL, WOOD),
            (STAR, VALE),
            (MYTHRIL, KARAK),
            (MOONSILVER, HAVEN),
            (CLOCKS, KARAK),
            (WHALE, SKARV),
            (REDWARE, KILN),
        ] {
            for o in towns_of(region_of(t))
                .into_iter()
                .filter(|&o| o != t && deals(o, g))
            {
                let (a, b) = (sum[t][g] / n as f64, sum[o][g] / n as f64);
                assert!(a < b, "{}: {t} ×{a:.2}, {o} ×{b:.2}", GOOD_NAMES[g]);
            }
        }
    }

    #[test]
    fn a_fleet_in_port_makes_porcelain_dear() {
        let mut e = Economy::new(0);
        let at = |e: &mut Economy, f: bool| {
            // the last day of the fleet's stay, or of the time between
            loop {
                e.day += 1;
                e.step();
                if fleet(e.day) == f && fleet(e.day + 1) != f {
                    return e.towns[3].price[PORCELAIN];
                }
            }
        };
        let calm = at(&mut e, false);
        let busy = at(&mut e, true);
        assert!(busy > calm * 1.06, "{calm} {busy}");
        let after = at(&mut e, false);
        assert!(after < busy, "{busy} {after}");
    }

    #[test]
    fn a_town_cut_off_goes_hungry_and_comes_back() {
        let mut e = Economy::new(0);
        e.shut[2] = true;
        let mut said = vec![];
        for _ in 0..120 {
            e.day += 1;
            said.extend(e.step());
        }
        assert!(e.towns[2].people < 0.95, "{}", e.table(None));
        // (it shrinks to what its own fields feed, and does not die)
        assert!(e.towns[2].people > 0.4, "{}", e.table(None));
        assert!(said.iter().any(|s| s.1.contains("Jingdezhen")), "{said:?}");
        // the others feel it in the price of a bowl
        assert!(e.towns[0].price[PORCELAIN] > 2.0, "{}", e.table(None));
        e.shut[2] = false;
        for _ in 0..400 {
            e.day += 1;
            e.step();
        }
        assert!(e.towns[2].people > 0.99, "{}", e.table(None));
        assert!(e.towns[0].price[PORCELAIN] < 2.0, "{}", e.table(None));
    }

    #[test]
    fn buying_makes_dear_and_there_is_no_money_in_going_round_in_a_ring() {
        let e0 = Economy::new(0);
        let mut e = e0.clone();
        let one = e.quote(1, SILK, 0.5, 1);
        let ten = e.quote(1, SILK, 0.5, 10);
        assert!(ten > one * 10.0);
        assert_eq!(e, e0, "asking changes nothing");
        let paid: f32 = (0..60).map(|_| e.trade(1, SILK, -0.5)).sum();
        assert!(e.towns[1].price[SILK] > e0.towns[1].price[SILK] * 1.1);
        let got: f32 = (0..60).map(|_| e.trade(1, SILK, 0.5)).sum();
        assert!(got <= paid * 1.001, "{paid} {got}");
    }

    #[test]
    fn robbers_on_the_roads_do_not_ruin_the_towns() {
        let mut e = Economy::new(0);
        let mut r = crate::rng::Rng::new(5);
        for _ in 0..3600 {
            e.day += 1;
            e.step();
            for w in e.convoys() {
                if w.2 == e.day && r.f() < 0.15 {
                    let v = e.cargo(w);
                    assert!(worth(&v) > 0.0);
                    assert_eq!(e.rob(w, 1.0), v);
                    assert_eq!(e.cargo(w), [0.0; GOODS]);
                }
            }
            assert!(e.towns.iter().all(|t| t.people > 0.9), "{}", e.table(None));
        }
    }

    #[test]
    fn a_hundred_years_of_troubles_are_hard_and_not_the_end() {
        for seed in [1, 640, 1997] {
            let mut e = Economy::new(0);
            e.seed = seed;
            let n = 36_500;
            let (mut seen, mut on, mut worst) = ([0; KINDS.len()], 0, [1.0f32; TOWNS]);
            let (mut fevered, mut at_once, mut loads) = (0, 0, 0);
            let mut lean = 0;
            let mut swing = [[(9.0f32, 0.0f32); GOODS]; TOWNS];
            for _ in 0..n {
                e.day += 1;
                e.turn();
                on += !e.troubles.is_empty() as i32;
                for t in &e.troubles {
                    seen[t.key.0] += (t.start == e.day) as i32;
                }
                // (hungry, that is: a war empties houses too)
                lean += e.towns.iter().any(|t| t.short[GRAIN] > 0.05) as i32;
                for t in 0..TOWNS {
                    worst[t] = worst[t].min(e.towns[t].people);
                    for g in 0..GOODS {
                        let k = e.towns[t].price[g] / book().cost[t][g];
                        assert!((0.39..=3.01).contains(&k), "{}", e.table(None));
                        let s = &mut swing[t][g];
                        *s = (s.0.min(e.towns[t].price[g]), s.1.max(e.towns[t].price[g]));
                    }
                }
                // (fevers come on top of the rest, and are over in their time)
                let ill = e.troubles.iter().filter(|t| t.key.0 == FEVER).count();
                assert!(e.troubles.len() - ill <= 8);
                assert!((e.troubles.iter()).all(|t| t.key.0 != FEVER || e.day - t.start < 45));
                (fevered, at_once) = (fevered + (ill > 0) as i32, at_once.max(ill));
                loads = loads.max(e.road.len());
            }
            println!("{seed}: fever {fevered} days, {at_once} towns at once; {loads} loads");
            assert!(loads < 520 && fevered < n * 4 / 5 && at_once < 16);
            println!("{seed}: {seen:?} on {on} lean {lean} worst {worst:?}\n{swing:.2?}");
            for (k, &n) in seen.iter().enumerate() {
                assert!(if KINDS[k].chance { n > 50 } else { n == 0 }, "{seen:?}");
            }
            // (somewhere in the world, that is: there are four parts of it)
            assert!((n / 3..n).contains(&on), "{on}");
            assert!(worst.iter().all(|&p| p > 0.5), "{worst:?}");
            assert!(lean < n / 5, "hungry {lean} days of {n}");
        }
    }

    /// What good `g` fetches in town `t` at the most (or the least) in so
    /// many days of trouble, against what it would have.
    fn after(key: Key, days: i64, t: usize, g: usize) -> f32 {
        let (mut e, mut calm) = (Economy::new(0), Economy::new(0));
        e.begin(key, 99).expect("begun");
        let mut most = 1.0f32;
        for _ in 0..days {
            for e in [&mut e, &mut calm] {
                e.day += 1;
                e.step();
            }
            let k = e.towns[t].price[g] / calm.towns[t].price[g];
            if (k.ln()).abs() > most.ln().abs() {
                most = k;
            }
        }
        most
    }

    #[test]
    fn each_trouble_is_felt_where_it_should_be() {
        let k = |id: &str| KINDS.iter().position(|k| k.id == id).unwrap();
        for (id, a, b, t, g, up) in [
            ("drought", 0, 0, 0, GRAIN, true),
            ("harvest", 1, 1, 1, GRAIN, false),
            ("blight", 1, 1, 0, SILK, true),
            ("fire", 2, 2, 3, PORCELAIN, true),
            ("frost", 2, 2, 0, TEA, true),
            ("mine", 0, 0, 0, IRON, true),
            ("rebels", 0, 2, 0, PORCELAIN, true),
            ("rebels", 0, 2, 2, PORCELAIN, false),
            ("lowwater", 0, 1, 0, SILK, true),
            ("storms", 1, 3, 3, SILK, true),
            ("war", 0, 0, 0, IRON, true),
            ("hurricane", 4, 4, 3, GLASS, true),
            ("storms", 3, 4, 4, SILK, true),
            ("storms", 3, 4, 0, SALT, true),
            ("burnt", TOWN, TOWN, TOWN, GRAIN, true),
            ("murrain", VILLAGE, VILLAGE, VILLAGE, WOOL, true),
            ("cavein", KARAK, KARAK, KARAK, SALT, true),
            ("outlaws", TOWN, VILLAGE, TOWN, WOOL, true),
            ("snow", DUSKHOLD, KARAK, DUSKHOLD, SALT, true),
            ("muster", DUSKHOLD, DUSKHOLD, DUSKHOLD, IRON, true),
            ("flood", 0, 0, 0, PORCELAIN, true),
            ("monsoon", KANAK, KANAK, KANAK, SPICE, true),
            ("locusts", SURYA, SURYA, SURYA, GRAIN, true),
            ("cyclone", KANAK, OSTIA, OSTIA, SPICE, true),
            ("dacoits", SURYA, KANAK, SURYA, WINE, true),
            ("sandstorm", SURYA, SHABWA, SURYA, INCENSE, true),
            ("drywells", SHABWA, SHABWA, SHABWA, GRAIN, true),
            ("mildew", ROMA, ROMA, ROMA, WINE, true),
            ("games", ROMA, ROMA, ROMA, WINE, true),
            ("grainfleet", OSTIA, OSTIA, ROMA, GRAIN, true),
            ("drifts", TOWN, HRAFN, TOWN, FURS, true),
            ("noprey", HRAFN, HRAFN, HRAFN, FURS, true),
            ("spiceblow", ZAFARAN, ZAFARAN, ZAFARAN, EMBER, false),
            ("wormroad", ZAFARAN, HAJAR, HAJAR, EMBER, true),
            ("raiders", ZAFARAN, MILH, ZAFARAN, SALT, true),
            ("trampled", DZIMBA, DZIMBA, DZIMBA, GRAIN, true),
            ("nofish", SAMAKI, SAMAKI, SAMAKI, GRAIN, true),
            ("starless", VALE, VALE, VALE, STAR, true),
            ("petalfall", WOOD, WOOD, WOOD, PETAL, false),
            ("listening", WOOD, HAVEN, HAVEN, PETAL, true),
            ("offence", TOWN, VALE, TOWN, STAR, true),
            ("hammersdown", KARAK, KARAK, KARAK, MYTHRIL, true),
            ("nowhales", SKARV, SKARV, SKARV, WHALE, true),
            ("stranded", SKARV, SKARV, SKARV, WHALE, false),
            ("whiteout", HRAFN, SKARV, HRAFN, WHALE, true),
            ("bonesup", ZHURR, HARG, HARG, REDWARE, true),
            ("mammothsleep", TOWN, ZHURR, TOWN, REDWARE, true),
            ("kilncrack", KILN, KILN, KILN, REDWARE, true),
            ("bigfight", ZHURR, ZHURR, ZHURR, REDWARE, true),
            ("beartraps", HARG, HARG, HARG, FURS, true),
        ] {
            let r = after((k(id), a, b), 9, t, g);
            println!("{id} {} {}: ×{r:.2}", TOWN_NAMES[t], GOOD_NAMES[g]);
            assert!(if up { r > 1.1 } else { r < 0.96 }, "{id}: ×{r:.2}");
        }
    }

    #[test]
    fn a_land_stripped_bare_gets_on_its_feet_again() {
        let mut e = Economy::new(0);
        for t in &mut e.towns {
            t.store = [0.0; GOODS];
        }
        e.road.clear();
        for _ in 0..400 {
            e.day += 1;
            e.step();
        }
        for t in &e.towns {
            assert!(
                t.people > 0.99
                    && (0..GOODS).all(|g| t.short[g] < 0.3
                        || g == SILK
                        || g == TEA
                        || g == PORCELAIN
                        || g >= GLASS),
                "{}",
                e.table(None)
            );
        }
    }

    #[test]
    fn a_closed_road_carries_nothing_and_opens_again() {
        let mut e = Economy::new(0);
        let said = e.begin((REBELS, 0, 2), 9).unwrap();
        assert!(said.contains("Chang'an") && said.contains("Jingdezhen"));
        assert!(e.begin((REBELS, 0, 2), 9).is_none(), "not twice");
        for _ in 0..5 {
            e.day += 1;
            e.step();
            assert!(!e
                .convoys()
                .iter()
                .any(|w| (w.0.min(w.1), w.0.max(w.1)) == (0, 2)));
            assert!(e.convoys().iter().any(|w| (w.0, w.1) == (1, 0)), "by water");
        }
        assert!(e.talk(0).contains("Jingdezhen") && e.talk(2).contains("Chang'an"));
        assert!(e.end((REBELS, 0, 2)).unwrap().contains("open"));
        for _ in 0..3 {
            e.day += 1;
            e.step();
        }
        assert!(e.convoys().iter().any(|w| (w.0, w.1) == (2, 0)));
        // run ahead, the calendar stays and the troubles with it
        e.begin((REBELS, 0, 2), 50);
        e.ahead(10);
        assert!(e.troubles[0].until == e.day + 40 && e.road.iter().all(|l| l.sent <= e.day));
    }

    #[test]
    fn it_is_kept_and_taken_up_again() {
        let mut e = Economy::new(500);
        e.shut[1] = true;
        e.seed = 640;
        e.begin((REBELS, 2, 3), 9);
        e.begin((FLOOD, 0, 0), 5);
        e.step();
        let s = e.save();
        let f = Economy::load(&s).expect("read back");
        assert_eq!(f.save(), s);
        assert_eq!((&f.troubles, f.seed), (&e.troubles, 640));
        // a save from before there were any
        let old = s.split('|').take(4).collect::<Vec<_>>().join("|");
        assert!(Economy::load(&old).unwrap().troubles.is_empty());
        assert_eq!((f.day, f.shut, f.road.len()), (e.day, e.shut, e.road.len()));
        // and one from before Velaquara was in it
        let short = |t: &str| {
            let mut v: Vec<String> = t.split('/').map(String::from).collect();
            for r in &mut v[..4] {
                *r = r.split(',').take(7).collect::<Vec<_>>().join(",");
            }
            v.join("/")
        };
        let mut p: Vec<String> = s.split('|').map(String::from).collect();
        p[1] = p[1]
            .split(';')
            .take(4)
            .map(short)
            .collect::<Vec<_>>()
            .join(";");
        let mut old = Economy::load(&p.join("|")).expect("an older save");
        assert_eq!(old.towns[0].store[..7], f.towns[0].store[..7]);
        assert_eq!(old.towns[VELA].people, 1.0);
        old.shut = [false; TOWNS];
        for _ in 0..200 {
            old.day += 1;
            old.step();
        }
        assert!(old.towns[VELA].people > 0.9);
        for bad in ["", "x", "5|1,2|", &s[..s.len() / 2], &s.replace(".", "x")] {
            assert!(Economy::load(bad).is_none(), "{bad}");
        }
    }

    /// Saved when there were fourteen towns, four founded and fifteen goods:
    /// each is where it was, and those made since are there besides.
    #[test]
    fn a_save_from_before_the_far_lands_loses_nothing() {
        for t in 0..TOWNS {
            assert_eq!(kept_town(kept_as(t)), t);
        }
        let mut c = Changes::new();
        c.insert("market market2".into(), "2 100 90 20 14 Fernhollow".into());
        c.extend(new_market(FOUNDED + 1));
        c.insert("road town market2".into(), "0.05 1".into());
        open_book(&c);
        let mut e = Economy::new(300);
        (e.growth[1].size, e.towns[FOUNDED + 1].people) = (3, 0.77);
        e.shut[OSTIA] = true;
        e.road.retain(|l| {
            [l.from, l.to]
                .iter()
                .all(|&t| !(HRAFN..FOUNDED).contains(&t))
        });
        e.road.retain(|l| l.good < EMBER);
        assert!(e.road.iter().any(|l| l.from == FOUNDED + 1));
        let mut p: Vec<String> = e.save().split('|').map(String::from).collect();
        p[1] = (p[1].split(';').take(18))
            .map(|t| {
                let mut v: Vec<String> = t.split('/').map(String::from).collect();
                for r in &mut v[..4] {
                    *r = r.split(',').take(15).collect::<Vec<_>>().join(",");
                }
                // (nor was there any money)
                v.truncate(5);
                v.join("/")
            })
            .collect::<Vec<_>>()
            .join(";");
        p[3].truncate(18);
        assert!(p[1].split(';').nth(15).unwrap().ends_with("/0.7700"));
        let f = Economy::load(&p.join("|")).expect("read");
        assert_eq!(f.road.len(), e.road.len());
        for (a, b) in f.road.iter().zip(&e.road) {
            assert_eq!(
                (a.from, a.to, a.good, a.sent),
                (b.from, b.to, b.good, b.sent)
            );
        }
        assert_eq!((f.growth, f.shut), (e.growth, e.shut));
        for t in (0..TOWNS).filter(|&t| there(t)) {
            let new = (HRAFN..FOUNDED).contains(&t);
            assert_eq!(f.towns[t].people, if new { 1.0 } else { e.towns[t].people });
            if !new {
                for g in 0..EMBER {
                    assert!((f.towns[t].store[g] - e.towns[t].store[g]).abs() < 0.01);
                }
            }
            assert!(f.towns[t].store[GRAIN] > 0.0 && f.towns[t].price[GRAIN] > 0.0);
            assert!(f.wealth(t) > -0.5 && f.towns[t].owed == 0.0);
        }
        open_book(&Changes::new());
    }

    #[test]
    fn money_goes_where_the_goods_came_from_and_nobody_is_ruined() {
        for seed in [1, 640, 1997] {
            let mut e = Economy::new(0);
            e.seed = seed;
            let (mut rich, mut owing) = ([0; TOWNS], [0; TOWNS]);
            let n = 8000;
            for _ in 0..n {
                e.day += 1;
                e.turn();
                for t in 0..FOUNDED {
                    let w = e.wealth(t);
                    assert!((-0.71..8.01).contains(&w), "{}", e.table(Some(t)));
                    rich[t] += (w >= RICH) as i32;
                    owing[t] += (w < 0.0) as i32;
                }
            }
            println!("{seed}: rich {rich:?} owing {owing:?}");
            // there is always something to see somewhere, and none is always so
            // (pacts between neighbours spread the money, and fevers cost some)
            assert!(rich.iter().sum::<i32>() > n / 3, "{rich:?}");
            assert!(rich.iter().chain(&owing).all(|&d| d < n * 7 / 10));
        }
        // a load is paid for when it comes in, and not before
        let mut e = Economy::new(0);
        e.road.clear();
        let load = Load {
            from: 2,
            sent: e.day,
            to: 0,
            good: PORCELAIN,
            n: 5.0,
            days: 1,
            fever: false,
        };
        let mut f = e.clone();
        e.road.push(load);
        for x in [&mut e, &mut f] {
            x.day += 1;
            x.step();
        }
        assert!(e.towns[2].gold > f.towns[2].gold + 500.0);
        assert!(e.towns[0].gold < f.towns[0].gold - 500.0);
        // and buying in a town puts gold in its purse
        let was = e.towns[1].gold;
        e.trade(1, SILK, -4.0);
        assert!(e.towns[1].gold > was);
    }

    #[test]
    fn the_studio_founds_a_market_and_it_thrives() {
        let mut c = Changes::new();
        c.insert("market market1".into(), "2 100 90 20 14 Fernhollow".into());
        c.extend(new_market(FOUNDED));
        c.insert("make market1 salt".into(), "12".into());
        c.insert("road town market1".into(), "0.05 1".into());
        c.insert("make town grain".into(), "60".into());
        c.insert("trouble".into(), "never".into());
        assert!(open_book(&c).is_empty());
        assert!(there(FOUNDED) && !there(FOUNDED + 1));
        assert_eq!(
            (name(FOUNDED), region_of(FOUNDED)),
            ("Fernhollow".into(), 1)
        );
        assert_eq!(
            towns_of(1),
            vec![5, 6, 7, 8, HRAFN, VALE, WOOD, HAVEN, SKARV, HARG, ZHURR, KILN, FOUNDED]
        );
        let mut e = Economy::new(0);
        for _ in 0..400 {
            e.day += 1;
            e.turn();
        }
        assert!(e.troubles.is_empty(), "never means never");
        assert!(e.towns[FOUNDED].people > 0.99, "{}", e.table(None));
        assert!(e.convoys().iter().any(|w| w.0 == FOUNDED || w.1 == FOUNDED));
        assert!(e.table(None).contains("Fernhollow"));
        // kept, and read again
        assert_eq!(Economy::load(&e.save()).unwrap().save(), e.save());
        // and in all that time it has grown as big as it may, and feeds
        // all who came
        assert_eq!(e.growth[0].size, GROWN_MOST, "{}", e.table(None));
        assert!(e.towns[FOUNDED].people > 1.4, "{}", e.table(None));
        assert!(e.towns[FOUNDED].made[SALT] > 1.0, "{}", e.table(None));
        open_book(&Changes::new());
        assert!(!there(FOUNDED));
        // nonsense is said, and does no harm
        for (k, v) in [
            ("make nowhere grain", "4"),
            ("make town gems", "4"),
            ("make town grain", "-4"),
            ("make town grain", "NaN"),
            ("road town town", "0.1 1"),
            ("road town city", "9 9 9"),
            ("market town", "1 1 1 9 9 X"),
            ("market market2", "11 1 1 9 9 X"),
            ("what", "ever"),
        ] {
            let c = Changes::from([(k.to_string(), v.to_string())]);
            assert_eq!(open_book(&c).len(), 1, "{k} {v}");
            assert_eq!(*book(), Book::plain(), "{k} {v}");
        }
    }
}
