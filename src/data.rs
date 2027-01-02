//! Static game data: skills, items, spells, monsters, vendors, templates, recipes.

pub const SWORDS: usize = 0;
pub const MACE: usize = 1;
pub const WRESTLING: usize = 2;
pub const TACTICS: usize = 3;
pub const PARRY: usize = 4;
pub const MAGERY: usize = 5;
pub const MEDITATION: usize = 6;
pub const HEALING: usize = 7;
pub const MINING: usize = 8;
pub const LUMBER: usize = 9;
pub const SMITHING: usize = 10;
pub const FISHING: usize = 11;
pub const CLIMBING: usize = 12;
pub const TAMING: usize = 13;
pub const ARCHERY: usize = 14;
pub const COOKING: usize = 15;
pub const ALCHEMY: usize = 16;
pub const BOWCRAFT: usize = 17;
pub const LOCKPICK: usize = 18;
pub const TAILORING: usize = 19;
pub const POISONING: usize = 20;
pub const MUSIC: usize = 21;
pub const INSCRIBE: usize = 22;
pub const CARPENTRY: usize = 23;
pub const HIDING: usize = 24;
pub const TRACKING: usize = 25;
pub const CAMPING: usize = 26;
pub const N_SKILLS: usize = 27;

pub const SKILL_ID: [&str; N_SKILLS] = [
    "swords",
    "mace",
    "wrestling",
    "tactics",
    "parry",
    "magery",
    "meditation",
    "healing",
    "mining",
    "lumber",
    "smithing",
    "fishing",
    "climbing",
    "taming",
    "archery",
    "cooking",
    "alchemy",
    "bowcraft",
    "lockpicking",
    "tailoring",
    "poisoning",
    "musicianship",
    "inscription",
    "carpentry",
    "hiding",
    "tracking",
    "camping",
];
pub const SKILL_NAME: [&str; N_SKILLS] = [
    "Swordsmanship",
    "Mace Fighting",
    "Wrestling",
    "Tactics",
    "Parrying",
    "Magery",
    "Meditation",
    "Healing",
    "Mining",
    "Lumberjacking",
    "Blacksmithy",
    "Fishing",
    "Climbing",
    "Animal Taming",
    "Archery",
    "Cooking",
    "Alchemy",
    "Bowcraft/Fletching",
    "Lockpicking",
    "Tailoring",
    "Poisoning",
    "Musicianship",
    "Inscription",
    "Carpentry",
    "Hiding",
    "Tracking",
    "Camping",
];
/// Primary stat trained by the skill: 0 str, 1 dex, 2 int.
pub const SKILL_STAT: [usize; N_SKILLS] = [
    0, 0, 1, 0, 1, 2, 2, 2, 0, 0, 0, 1, 1, 2, 1, 2, 2, 1, 1, 1, 2, 1, 2, 0, 1, 2, 2,
];
pub const SKILL_TITLE: [&str; N_SKILLS] = [
    "Swordsman",
    "Armsman",
    "Wrestler",
    "Tactician",
    "Duelist",
    "Mage",
    "Stoic",
    "Healer",
    "Miner",
    "Woodsman",
    "Blacksmith",
    "Fisherman",
    "Mountaineer",
    "Tamer",
    "Bowman",
    "Cook",
    "Alchemist",
    "Bowyer",
    "Locksmith",
    "Tailor",
    "Assassin",
    "Bard",
    "Scribe",
    "Carpenter",
    "Shadow",
    "Tracker",
    "Wayfarer",
];
pub const STAT_NAME: [&str; 3] = ["strength", "dexterity", "intelligence"];
/// Skill values are stored in tenths: 1000 = 100.0
pub const SKILL_CAP: i32 = 7000;
pub const STAT_CAP: i32 = 225;

pub fn skill_rank(v: i32) -> &'static str {
    match v {
        1000.. => "Grandmaster",
        900.. => "Master",
        800.. => "Adept",
        700.. => "Expert",
        600.. => "Journeyman",
        500.. => "Apprentice",
        400.. => "Novice",
        300.. => "Neophyte",
        _ => "",
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum K {
    Gold,
    Weapon,
    Armor,
    Shield,
    Tool,
    Reagent,
    Resource,
    Consumable,
    Book,
    Scroll,
    Gem,
    /// a riding horse: bought from the stablemaster, it is led out, not packed
    Mount,
}

#[derive(Clone)]
pub struct ItemDef {
    pub id: &'static str,
    pub name: &'static str,
    pub k: K,
    pub skill: usize,
    pub dmg: (i32, i32),
    pub speed: f32,
    pub ar: i32,
    pub price: i32,
    /// skill this works as a tool for, or -1
    pub tool: i32,
    pub two: bool,
    pub stack: bool,
    pub icon: &'static str,
    /// spell index for scrolls, or -1
    pub spell: i32,
    /// colour used when worn (0xRRGGBBAA)
    pub color: u32,
    /// the name of several, when adding "s" will not do (from a world pack)
    pub plural: &'static str,
}

const B: ItemDef = ItemDef {
    id: "",
    name: "",
    k: K::Resource,
    skill: WRESTLING,
    dmg: (0, 0),
    speed: 2.0,
    ar: 0,
    price: 0,
    tool: -1,
    two: false,
    stack: false,
    icon: "",
    spell: -1,
    color: 0x9a9a9aff,
    plural: "",
};

static ITEMS_DEF: &[ItemDef] = &[
    ItemDef {
        id: "fists",
        name: "fists",
        k: K::Weapon,
        skill: WRESTLING,
        dmg: (1, 6),
        speed: 1.8,
        ..B
    },
    ItemDef {
        id: "dagger",
        name: "dagger",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (2, 8),
        speed: 1.7,
        price: 21,
        icon: "🗡️",
        ..B
    },
    ItemDef {
        id: "bow",
        name: "bow",
        k: K::Weapon,
        skill: ARCHERY,
        dmg: (5, 12),
        speed: 2.6,
        price: 40,
        icon: "🏹",
        ..B
    },
    ItemDef {
        id: "longbow",
        name: "longbow",
        k: K::Weapon,
        skill: ARCHERY,
        dmg: (8, 17),
        speed: 3.4,
        price: 80,
        icon: "🏹",
        ..B
    },
    ItemDef {
        id: "arrow",
        name: "arrow",
        k: K::Resource,
        price: 1,
        stack: true,
        icon: "➶",
        ..B
    },
    ItemDef {
        id: "katana",
        name: "katana",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (5, 13),
        speed: 2.2,
        price: 33,
        icon: "⚔️",
        ..B
    },
    ItemDef {
        id: "broadsword",
        name: "broadsword",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (6, 17),
        speed: 2.8,
        price: 35,
        icon: "⚔️",
        ..B
    },
    ItemDef {
        id: "longsword",
        name: "longsword",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (8, 19),
        speed: 3.1,
        price: 55,
        icon: "⚔️",
        ..B
    },
    ItemDef {
        id: "mythrilsword",
        name: "mythril sword",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (12, 24),
        speed: 2.7,
        price: 1500,
        icon: "⚔️",
        color: 0xd8e4f0ff,
        ..B
    },
    ItemDef {
        id: "hatchet",
        name: "hatchet",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (3, 11),
        speed: 2.6,
        price: 25,
        tool: LUMBER as i32,
        icon: "🪓",
        ..B
    },
    ItemDef {
        id: "mace",
        name: "mace",
        k: K::Weapon,
        skill: MACE,
        dmg: (4, 12),
        speed: 2.3,
        price: 28,
        icon: "🔨",
        ..B
    },
    ItemDef {
        id: "warhammer",
        name: "war hammer",
        k: K::Weapon,
        skill: MACE,
        dmg: (10, 24),
        speed: 3.6,
        price: 70,
        two: true,
        icon: "🔨",
        ..B
    },
    ItemDef {
        id: "pickaxe",
        name: "pickaxe",
        k: K::Weapon,
        skill: MACE,
        dmg: (1, 12),
        speed: 3.0,
        price: 25,
        tool: MINING as i32,
        icon: "⛏️",
        ..B
    },
    ItemDef {
        id: "smithhammer",
        name: "smith's hammer",
        k: K::Tool,
        price: 23,
        tool: SMITHING as i32,
        icon: "🔨",
        ..B
    },
    ItemDef {
        id: "fishingpole",
        name: "fishing pole",
        k: K::Tool,
        price: 15,
        tool: FISHING as i32,
        icon: "🎣",
        ..B
    },
    ItemDef {
        id: "robe",
        name: "robe",
        k: K::Armor,
        ar: 2,
        price: 12,
        icon: "👘",
        color: 0x3a4fa0ff,
        ..B
    },
    ItemDef {
        id: "leather",
        name: "leather tunic",
        k: K::Armor,
        ar: 12,
        price: 40,
        icon: "🦺",
        color: 0x7a5230ff,
        ..B
    },
    ItemDef {
        id: "ringmail",
        name: "ringmail tunic",
        k: K::Armor,
        ar: 22,
        price: 90,
        icon: "🛡️",
        color: 0x8a8f96ff,
        ..B
    },
    ItemDef {
        id: "chainmail",
        name: "chainmail tunic",
        k: K::Armor,
        ar: 28,
        price: 140,
        icon: "🛡️",
        color: 0xa0a6aeff,
        ..B
    },
    // mythril, smithed only at the forges of Dolgrim's kind: as light as
    // cloth and harder than steel
    ItemDef {
        id: "mythrilmail",
        name: "mythril shirt",
        k: K::Armor,
        ar: 42,
        price: 1800,
        icon: "🛡️",
        color: 0xd8e4f0ff,
        ..B
    },
    ItemDef {
        id: "platemail",
        name: "platemail",
        k: K::Armor,
        ar: 38,
        price: 250,
        icon: "🛡️",
        color: 0xd0d6dcff,
        ..B
    },
    ItemDef {
        id: "buckler",
        name: "buckler",
        k: K::Shield,
        ar: 7,
        price: 30,
        icon: "🛡️",
        color: 0x9a7a40ff,
        ..B
    },
    ItemDef {
        id: "heater",
        name: "heater shield",
        k: K::Shield,
        ar: 14,
        price: 60,
        icon: "🛡️",
        color: 0xb0b8c0ff,
        ..B
    },
    ItemDef {
        id: "bandage",
        name: "bandage",
        k: K::Consumable,
        price: 2,
        stack: true,
        icon: "🩹",
        ..B
    },
    ItemDef {
        id: "healpotion",
        name: "heal potion",
        k: K::Consumable,
        price: 20,
        stack: true,
        icon: "🧪",
        ..B
    },
    ItemDef {
        id: "curepotion",
        name: "cure potion",
        k: K::Consumable,
        price: 25,
        stack: true,
        icon: "🧪",
        color: 0xe08a2aff,
        ..B
    },
    ItemDef {
        id: "poisonpotion",
        name: "poison potion",
        k: K::Consumable,
        price: 40,
        stack: true,
        icon: "☠️",
        color: 0x4aa02aff,
        ..B
    },
    // the Powder Yard's (`game/blast.rs`): a flask of the purple, thrown
    // with its fuse lit as in Ultima Online; and a keg of black powder,
    // set down and lit
    ItemDef {
        id: "explopotion",
        name: "explosion potion",
        k: K::Consumable,
        price: 45,
        stack: true,
        icon: "💣",
        color: 0x7a2aa8ff,
        ..B
    },
    ItemDef {
        id: "powderkeg",
        name: "powder keg",
        k: K::Consumable,
        price: 90,
        stack: true,
        icon: "🛢️",
        color: 0x3a2418ff,
        ..B
    },
    ItemDef {
        id: "manapotion",
        name: "mana potion",
        k: K::Consumable,
        price: 24,
        stack: true,
        icon: "🧪",
        color: 0x2a5ad8ff,
        ..B
    },
    ItemDef {
        id: "nightsight",
        name: "nightsight potion",
        k: K::Consumable,
        price: 18,
        stack: true,
        icon: "🧪",
        color: 0x3ab84aff,
        ..B
    },
    ItemDef {
        id: "greaterheal",
        name: "greater heal potion",
        k: K::Consumable,
        price: 60,
        stack: true,
        icon: "🧪",
        color: 0xe8487aff,
        ..B
    },
    ItemDef {
        id: "strength",
        name: "strength potion",
        k: K::Consumable,
        price: 45,
        stack: true,
        icon: "🧪",
        color: 0xe0a020ff,
        ..B
    },
    ItemDef {
        id: "swiftness",
        name: "swiftness potion",
        k: K::Consumable,
        price: 45,
        stack: true,
        icon: "🧪",
        color: 0x38b8e0ff,
        ..B
    },
    ItemDef {
        id: "stoneskin",
        name: "stoneskin potion",
        k: K::Consumable,
        price: 55,
        stack: true,
        icon: "🧪",
        color: 0x8c94a0ff,
        ..B
    },
    ItemDef {
        id: "unseen",
        plural: "potions of the unseen",
        name: "potion of the unseen",
        k: K::Consumable,
        price: 65,
        stack: true,
        icon: "🧪",
        color: 0x4c3c8cff,
        ..B
    },
    ItemDef {
        id: "silvertongue",
        name: "silver-tongue potion",
        k: K::Consumable,
        price: 70,
        stack: true,
        icon: "🧪",
        color: 0xd8dcecff,
        ..B
    },
    ItemDef {
        id: "foresight",
        name: "foresight potion",
        k: K::Consumable,
        price: 90,
        stack: true,
        icon: "🧪",
        color: 0xb05ce0ff,
        ..B
    },
    // a bundle, as it comes from the hills: to be sorted (`game/alchemy.rs`)
    ItemDef {
        id: "herbs",
        name: "bundle of herbs",
        k: K::Resource,
        price: 24,
        stack: true,
        icon: "🌿",
        plural: "bundles of herbs",
        ..B
    },
    ItemDef {
        id: "boat",
        name: "small boat",
        k: K::Resource,
        price: 400,
        icon: "🛶",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "fletchkit",
        name: "fletcher's kit",
        k: K::Tool,
        price: 16,
        icon: "🪶",
        ..B
    },
    ItemDef {
        id: "lockpick",
        name: "lockpick",
        k: K::Tool,
        price: 12,
        icon: "🗝️",
        ..B
    },
    ItemDef {
        id: "scissors",
        name: "scissors",
        k: K::Tool,
        price: 10,
        icon: "✂️",
        ..B
    },
    ItemDef {
        id: "sewingkit",
        name: "sewing kit",
        k: K::Tool,
        price: 14,
        icon: "🪡",
        ..B
    },
    ItemDef {
        id: "wool",
        name: "wool",
        k: K::Resource,
        price: 3,
        icon: "🐑",
        color: 0xe6e0d0ff,
        stack: true,
        plural: "wool",
        ..B
    },
    ItemDef {
        id: "cloth",
        name: "bolt of cloth",
        k: K::Resource,
        price: 6,
        icon: "🧵",
        color: 0xc8b89aff,
        stack: true,
        plural: "bolts of cloth",
        ..B
    },
    ItemDef {
        id: "lute",
        name: "lute",
        k: K::Tool,
        price: 32,
        icon: "🪕",
        ..B
    },
    // (a quest's: `game/hill.rs`)
    ItemDef {
        id: "littlebell",
        name: "Little Agnes",
        k: K::Tool,
        icon: "🔔",
        ..B
    },
    ItemDef {
        id: "drum",
        name: "drum",
        k: K::Tool,
        price: 24,
        icon: "🥁",
        ..B
    },
    ItemDef {
        id: "scribepen",
        name: "scribe's pen",
        k: K::Tool,
        price: 12,
        icon: "🖋️",
        ..B
    },
    ItemDef {
        id: "blankscroll",
        name: "blank scroll",
        k: K::Resource,
        price: 5,
        stack: true,
        icon: "📃",
        ..B
    },
    ItemDef {
        id: "saw",
        name: "saw",
        k: K::Tool,
        price: 18,
        icon: "🪚",
        ..B
    },
    ItemDef {
        id: "f_stool",
        name: "stool",
        k: K::Resource,
        price: 6,
        icon: "🪑",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "f_chair",
        name: "chair",
        k: K::Resource,
        price: 10,
        icon: "🪑",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "f_table",
        name: "table",
        k: K::Resource,
        price: 16,
        icon: "🪵",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "f_shelf",
        name: "bookshelf",
        k: K::Resource,
        price: 22,
        icon: "📚",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "f_dresser",
        name: "dresser",
        k: K::Resource,
        price: 26,
        icon: "🗄️",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "f_desk",
        name: "writing desk",
        k: K::Resource,
        price: 26,
        icon: "🪵",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "f_wardrobe",
        name: "wardrobe",
        k: K::Resource,
        price: 30,
        icon: "🚪",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "f_rack",
        name: "weapon rack",
        k: K::Resource,
        price: 24,
        icon: "🗡️",
        color: 0x6a4628ff,
        ..B
    },
    ItemDef {
        id: "mortar",
        name: "mortar and pestle",
        k: K::Tool,
        price: 14,
        icon: "⚗️",
        ..B
    },
    ItemDef {
        id: "lantern",
        name: "lantern",
        k: K::Tool,
        price: 24,
        icon: "🏮",
        ..B
    },
    // a wooden bucket, for water to throw on a fire (`game/douse.rs`)
    ItemDef {
        id: "bucket",
        name: "bucket",
        k: K::Tool,
        price: 5,
        icon: "🪣",
        color: 0x7a5632ff,
        ..B
    },
    // a pitch torch, to set things alight (`game/blaze.rs`)
    ItemDef {
        id: "torch",
        name: "pitch torch",
        k: K::Tool,
        price: 6,
        stack: true,
        icon: "🔥",
        color: 0xe8802aff,
        ..B
    },
    ItemDef {
        id: "oil",
        name: "flask of lamp oil",
        k: K::Consumable,
        price: 3,
        stack: true,
        icon: "🫗",
        color: 0xc8902cff,
        plural: "flasks of lamp oil",
        ..B
    },
    ItemDef {
        id: "shroud",
        name: "wraith's shroud",
        k: K::Resource,
        price: 6,
        stack: true,
        icon: "🕸️",
        color: 0x4a4868ff,
        plural: "wraith's shrouds",
        ..B
    },
    ItemDef {
        id: "deed",
        name: "deed to a house",
        k: K::Resource,
        price: 2500,
        icon: "📜",
        color: 0xe0d0a8ff,
        ..B
    },
    ItemDef {
        id: "tmap",
        name: "tattered treasure map",
        k: K::Resource,
        price: 0,
        icon: "🗺️",
        color: 0xc8b088ff,
        ..B
    },
    ItemDef {
        id: "idoleye",
        name: "the idol's green eye",
        k: K::Resource,
        price: 1,
        icon: "🟢",
        color: 0x3aa060ff,
        ..B
    },
    ItemDef {
        id: "wyrmscale",
        name: "Grimscale's black scale",
        k: K::Resource,
        price: 1,
        icon: "🐉",
        color: 0x4a4e56ff,
        ..B
    },
    ItemDef {
        id: "clapper",
        name: "the drowned bell's clapper",
        k: K::Resource,
        price: 1,
        icon: "🔔",
        color: 0x4a6a5aff,
        ..B
    },
    ItemDef {
        id: "sting",
        name: "the Queen's sting",
        k: K::Resource,
        price: 1,
        icon: "🦂",
        color: 0x6a2418ff,
        ..B
    },
    ItemDef {
        id: "gravedust",
        name: "pinch of grave dust",
        k: K::Consumable,
        price: 90,
        stack: true,
        icon: "⚫",
        color: 0x6a6258ff,
        plural: "pinches of grave dust",
        ..B
    },
    ItemDef {
        id: "banelure",
        name: "bane-lure",
        k: K::Consumable,
        price: 180,
        stack: true,
        icon: "☠️",
        color: 0x8a2a2aff,
        ..B
    },
    ItemDef {
        id: "banetrophy",
        name: "skull of thy bane",
        k: K::Resource,
        price: 250,
        icon: "☠️",
        color: 0xd8d0b8ff,
        ..B
    },
    // what China makes (`world/china.rs`)
    ItemDef {
        id: "silk",
        name: "bolt of silk",
        k: K::Resource,
        price: 60,
        stack: true,
        icon: "🧵",
        plural: "bolts of silk",
        ..B
    },
    ItemDef {
        id: "goblet",
        name: "goblet of Velaquara glass",
        k: K::Resource,
        price: 45,
        stack: true,
        icon: "🍷",
        plural: "goblets of Velaquara glass",
        ..B
    },
    ItemDef {
        id: "pepper",
        name: "sack of pepper",
        k: K::Resource,
        price: 42,
        stack: true,
        icon: "🌶️",
        plural: "sacks of pepper",
        ..B
    },
    ItemDef {
        id: "cotton",
        name: "bale of cotton",
        k: K::Resource,
        price: 16,
        stack: true,
        icon: "🧵",
        plural: "bales of cotton",
        ..B
    },
    ItemDef {
        id: "frankincense",
        name: "casket of frankincense",
        k: K::Resource,
        price: 64,
        stack: true,
        icon: "🪔",
        plural: "caskets of frankincense",
        ..B
    },
    ItemDef {
        id: "oliveoil",
        name: "jar of olive oil",
        k: K::Resource,
        price: 24,
        stack: true,
        icon: "🫒",
        plural: "jars of olive oil",
        ..B
    },
    ItemDef {
        id: "amphora",
        name: "amphora of wine",
        k: K::Resource,
        price: 28,
        stack: true,
        icon: "🏺",
        plural: "amphorae of wine",
        ..B
    },
    ItemDef {
        id: "salt",
        name: "sack of sea salt",
        k: K::Resource,
        price: 12,
        stack: true,
        icon: "🧂",
        plural: "sacks of sea salt",
        ..B
    },
    ItemDef {
        id: "porcelain",
        name: "porcelain vase",
        k: K::Resource,
        price: 90,
        stack: true,
        icon: "🏺",
        ..B
    },
    ItemDef {
        id: "tea",
        name: "brick of tea",
        k: K::Consumable,
        price: 18,
        stack: true,
        icon: "🍵",
        plural: "bricks of tea",
        ..B
    },
    ItemDef {
        id: "mooncake",
        name: "mooncake",
        k: K::Consumable,
        price: 10,
        stack: true,
        icon: "🥮",
        ..B
    },
    ItemDef {
        id: "jian",
        name: "scholar's jian",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (10, 23),
        speed: 2.2,
        price: 1300,
        icon: "🗡️",
        color: 0xd0dce0ff,
        ..B
    },
    // the Whale's Shore's
    ItemDef {
        id: "pearl",
        name: "great pearl",
        k: K::Resource,
        price: 220,
        stack: true,
        icon: "⚪",
        ..B
    },
    ItemDef {
        id: "coconut",
        name: "coconut",
        k: K::Consumable,
        price: 12,
        stack: true,
        icon: "🥥",
        ..B
    },
    ItemDef {
        id: "trident",
        name: "coral trident",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (13, 29),
        speed: 3.1,
        price: 1800,
        two: true,
        icon: "🔱",
        color: 0xe04858ff,
        ..B
    },
    // the Moonwell's and the Glass Oasis's (`web/studio/plan.txt`)
    ItemDef {
        id: "moonpetal",
        name: "moonpetal",
        k: K::Consumable,
        price: 40,
        stack: true,
        icon: "🌸",
        ..B
    },
    ItemDef {
        id: "waybread",
        name: "leaf of waybread",
        k: K::Consumable,
        price: 35,
        stack: true,
        icon: "🍃",
        plural: "leaves of waybread",
        ..B
    },
    ItemDef {
        id: "rosetea",
        name: "cup of desert rose tea",
        k: K::Consumable,
        price: 30,
        stack: true,
        icon: "🍵",
        plural: "cups of desert rose tea",
        ..B
    },
    // of the year's celebrations (`game/fetes.rs`)
    ItemDef {
        id: "gingerbread",
        name: "gingerbread man",
        k: K::Consumable,
        price: 6,
        stack: true,
        icon: "🍪",
        plural: "gingerbread men",
        ..B
    },
    ItemDef {
        id: "mask",
        name: "carnival mask",
        k: K::Resource,
        price: 12,
        stack: true,
        icon: "🎭",
        plural: "carnival masks",
        ..B
    },
    // thrown back by a dancer (`game/shows/patron.rs`)
    ItemDef {
        id: "hairflower",
        name: "flower from a dancer's hair",
        k: K::Resource,
        price: 10,
        stack: true,
        icon: "🌺",
        plural: "flowers from dancers' hair",
        ..B
    },
    // where a worm has been (`game/worm.rs`)
    ItemDef {
        id: "emberspice",
        name: "pinch of emberspice",
        k: K::Consumable,
        price: 24,
        stack: true,
        icon: "🟠",
        plural: "pinches of emberspice",
        ..B
    },
    // what the elves and the dwarves alone can make (`economy.rs`)
    ItemDef {
        id: "moonsilver",
        name: "bar of moonsilver",
        k: K::Resource,
        price: 170,
        stack: true,
        icon: "🌙",
        plural: "bars of moonsilver",
        ..B
    },
    ItemDef {
        id: "dwarfclock",
        name: "dwarf clock",
        k: K::Resource,
        price: 110,
        stack: true,
        icon: "🕰️",
        plural: "dwarf clocks",
        ..B
    },
    // what the far lands trade (`economy.rs`)
    ItemDef {
        id: "furs",
        name: "bundle of furs",
        k: K::Resource,
        price: 60,
        stack: true,
        icon: "🦊",
        plural: "bundles of furs",
        ..B
    },
    ItemDef {
        id: "amber",
        name: "piece of amber",
        k: K::Resource,
        price: 45,
        stack: true,
        icon: "🟡",
        plural: "pieces of amber",
        ..B
    },
    ItemDef {
        id: "whaleoil",
        name: "cask of whale oil",
        k: K::Resource,
        price: 38,
        stack: true,
        icon: "🛢️",
        plural: "casks of whale oil",
        ..B
    },
    ItemDef {
        id: "redpot",
        name: "red pot",
        k: K::Resource,
        price: 24,
        stack: true,
        icon: "🏺",
        plural: "red pots",
        ..B
    },
    ItemDef {
        id: "golddust",
        name: "quill of gold dust",
        k: K::Resource,
        price: 90,
        stack: true,
        icon: "🪶",
        plural: "quills of gold dust",
        ..B
    },
    ItemDef {
        id: "starglass",
        name: "shard of starglass",
        k: K::Resource,
        price: 120,
        stack: true,
        icon: "🔷",
        plural: "shards of starglass",
        ..B
    },
    ItemDef {
        id: "moonblade",
        name: "moonsilver sword",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (11, 26),
        speed: 2.6,
        price: 1600,
        icon: "⚔️",
        color: 0xc8dcffff,
        ..B
    },
    ItemDef {
        id: "starcloak",
        name: "cloak of stars",
        k: K::Armor,
        ar: 30,
        price: 900,
        icon: "🌌",
        color: 0x2c3a7eff,
        ..B
    },
    // the Bonemarch's (`world/march.rs`)
    ItemDef {
        id: "greataxe",
        name: "great axe",
        k: K::Weapon,
        skill: SWORDS,
        dmg: (9, 23),
        speed: 3.4,
        price: 75,
        two: true,
        icon: "🪓",
        ..B
    },
    ItemDef {
        id: "furmantle",
        name: "mantle of fur",
        k: K::Armor,
        ar: 15,
        price: 60,
        icon: "🧥",
        color: 0x6c5038ff,
        ..B
    },
    // out of Hroc's own hand, at the Boar's Table (`game/revel.rs`)
    ItemDef {
        id: "drinkhorn",
        name: "Hroc's own drinking horn",
        k: K::Resource,
        price: 90,
        icon: "📯",
        ..B
    },
    ItemDef {
        id: "signet",
        name: "tarnished signet ring",
        k: K::Resource,
        price: 1,
        icon: "💍",
        color: 0xb09048ff,
        ..B
    },
    ItemDef {
        id: "fish",
        name: "raw fish",
        k: K::Consumable,
        price: 6,
        stack: true,
        icon: "🐟",
        ..B
    },
    ItemDef {
        id: "cookedfish",
        name: "cooked fish",
        k: K::Consumable,
        price: 9,
        stack: true,
        icon: "🍣",
        plural: "cooked fish",
        ..B
    },
    ItemDef {
        id: "ale",
        name: "tankard of ale",
        k: K::Consumable,
        price: 3,
        stack: true,
        icon: "🍺",
        ..B
    },
    ItemDef {
        id: "wine",
        name: "bottle of Greyveil red",
        k: K::Consumable,
        price: 14,
        stack: true,
        icon: "🍷",
        ..B
    },
    ItemDef {
        id: "bread",
        name: "loaf of bread",
        k: K::Consumable,
        price: 5,
        stack: true,
        icon: "🍞",
        plural: "loaves of bread",
        ..B
    },
    // a bull elephant's tusk (`game/elephant.rs`): only the bone-peddler
    // will take it, and asks nothing
    ItemDef {
        id: "ivory",
        name: "elephant tusk",
        k: K::Resource,
        price: 160,
        stack: true,
        icon: "🦷",
        ..B
    },
    ItemDef {
        id: "ore",
        name: "iron ore",
        k: K::Resource,
        price: 6,
        stack: true,
        icon: "🪨",
        ..B
    },
    ItemDef {
        id: "ingot",
        name: "iron ingot",
        k: K::Resource,
        price: 8,
        stack: true,
        icon: "🧱",
        ..B
    },
    // the ores of the deep veins (`game/dolgrim.rs`), and what they smelt to
    ItemDef {
        id: "silverore",
        name: "silver ore",
        k: K::Resource,
        price: 18,
        stack: true,
        icon: "🪨",
        ..B
    },
    ItemDef {
        id: "goldore",
        name: "gold ore",
        k: K::Resource,
        price: 30,
        stack: true,
        icon: "🪨",
        ..B
    },
    ItemDef {
        id: "mythrilore",
        name: "mythril ore",
        k: K::Resource,
        price: 90,
        stack: true,
        icon: "🪨",
        ..B
    },
    ItemDef {
        id: "silver",
        name: "silver bar",
        k: K::Resource,
        price: 30,
        stack: true,
        icon: "🧱",
        ..B
    },
    ItemDef {
        id: "mythril",
        name: "mythril ingot",
        k: K::Resource,
        price: 150,
        stack: true,
        icon: "🧱",
        ..B
    },
    ItemDef {
        id: "logs",
        name: "log",
        k: K::Resource,
        price: 4,
        stack: true,
        icon: "🪵",
        ..B
    },
    ItemDef {
        id: "spellbook",
        name: "spellbook",
        k: K::Book,
        price: 25,
        icon: "📖",
        ..B
    },
    ItemDef {
        id: "ruby",
        name: "ruby",
        k: K::Gem,
        price: 120,
        stack: true,
        icon: "🔴",
        ..B
    },
    ItemDef {
        id: "sapphire",
        name: "sapphire",
        k: K::Gem,
        price: 100,
        stack: true,
        icon: "🔷",
        ..B
    },
    ItemDef {
        id: "diamond",
        name: "diamond",
        k: K::Gem,
        price: 240,
        stack: true,
        icon: "💎",
        ..B
    },
    ItemDef {
        id: "bp",
        name: "black pearl",
        k: K::Reagent,
        price: 5,
        stack: true,
        icon: "⚫",
        ..B
    },
    ItemDef {
        id: "bm",
        name: "blood moss",
        k: K::Reagent,
        price: 5,
        stack: true,
        icon: "🟥",
        ..B
    },
    ItemDef {
        id: "ga",
        name: "garlic",
        k: K::Reagent,
        price: 3,
        stack: true,
        icon: "🧄",
        ..B
    },
    ItemDef {
        id: "gi",
        name: "ginseng",
        k: K::Reagent,
        price: 3,
        stack: true,
        icon: "🌱",
        ..B
    },
    ItemDef {
        id: "mr",
        name: "mandrake root",
        k: K::Reagent,
        price: 3,
        stack: true,
        icon: "🥕",
        ..B
    },
    ItemDef {
        id: "ns",
        name: "nightshade",
        k: K::Reagent,
        price: 3,
        stack: true,
        icon: "🍇",
        ..B
    },
    ItemDef {
        id: "ss",
        name: "spiders' silk",
        k: K::Reagent,
        price: 3,
        stack: true,
        icon: "🕸️",
        ..B
    },
    ItemDef {
        id: "sa",
        name: "sulfurous ash",
        k: K::Reagent,
        price: 3,
        stack: true,
        icon: "🟨",
        ..B
    },
    ItemDef {
        id: "scroll_magicarrow",
        name: "Magic Arrow scroll",
        k: K::Scroll,
        price: 12,
        stack: true,
        icon: "📜",
        spell: 0,
        ..B
    },
    ItemDef {
        id: "scroll_heal",
        name: "Heal scroll",
        k: K::Scroll,
        price: 12,
        stack: true,
        icon: "📜",
        spell: 1,
        ..B
    },
    ItemDef {
        id: "scroll_harm",
        name: "Harm scroll",
        k: K::Scroll,
        price: 18,
        stack: true,
        icon: "📜",
        spell: 2,
        ..B
    },
    ItemDef {
        id: "scroll_fireball",
        name: "Fireball scroll",
        k: K::Scroll,
        price: 28,
        stack: true,
        icon: "📜",
        spell: 3,
        ..B
    },
    ItemDef {
        id: "scroll_greaterheal",
        name: "Greater Heal scroll",
        k: K::Scroll,
        price: 40,
        stack: true,
        icon: "📜",
        spell: 4,
        ..B
    },
    ItemDef {
        id: "scroll_lightning",
        name: "Lightning scroll",
        k: K::Scroll,
        price: 40,
        stack: true,
        icon: "📜",
        spell: 5,
        ..B
    },
    ItemDef {
        id: "scroll_energybolt",
        name: "Energy Bolt scroll",
        k: K::Scroll,
        price: 90,
        stack: true,
        icon: "📜",
        spell: 6,
        ..B
    },
    ItemDef {
        id: "scroll_explosion",
        name: "Explosion scroll",
        k: K::Scroll,
        price: 90,
        stack: true,
        icon: "📜",
        spell: 7,
        ..B
    },
    ItemDef {
        id: "scroll_flamestrike",
        name: "Flamestrike scroll",
        k: K::Scroll,
        price: 140,
        stack: true,
        icon: "📜",
        spell: 8,
        ..B
    },
    ItemDef {
        id: "scroll_recall",
        name: "Recall scroll",
        k: K::Scroll,
        price: 60,
        stack: true,
        icon: "📜",
        spell: 9,
        ..B
    },
    ItemDef {
        id: "scroll_cure",
        name: "Cure scroll",
        k: K::Scroll,
        price: 30,
        stack: true,
        icon: "📜",
        spell: 11,
        ..B
    },
    ItemDef {
        id: "scroll_mark",
        name: "Mark scroll",
        k: K::Scroll,
        price: 110,
        stack: true,
        icon: "📜",
        spell: 10,
        ..B
    },
    ItemDef {
        id: "rune",
        name: "recall rune",
        k: K::Resource,
        price: 15,
        icon: "🪨",
        color: 0x8a6ac8ff,
        ..B
    },
    ItemDef {
        id: "horse_bay",
        name: "bay horse",
        k: K::Mount,
        price: 550,
        icon: "🐎",
        ..B
    },
    ItemDef {
        id: "horse_grey",
        name: "grey horse",
        k: K::Mount,
        price: 620,
        icon: "🐎",
        ..B
    },
    ItemDef {
        id: "horse_black",
        name: "black horse",
        k: K::Mount,
        price: 750,
        icon: "🐎",
        ..B
    },
    // the mahout's: one of the Raja's tuskers, in his war-cloth
    // (`game/mahout.rs`)
    ItemDef {
        id: "elephant",
        name: "war elephant",
        k: K::Mount,
        price: 2400,
        icon: "🐘",
        ..B
    },
    // the engine-master's steam carriages (`game/carriage.rs`)
    ItemDef {
        id: "phaeton",
        name: "steam phaeton",
        k: K::Mount,
        price: 2200,
        icon: "🚂",
        ..B
    },
    ItemDef {
        id: "traction",
        name: "traction engine",
        k: K::Mount,
        price: 1600,
        icon: "⚙️",
        ..B
    },
];

// ---------------------------------------------------------------- horses
/// Horse coats and their manes: bay, grey, black (sold at the stables), then
/// chestnut and dun (wild).
pub const HORSE_COATS: [(u32, u32); 5] = [
    (0x6a4028ff, 0x1a1410ff),
    (0x8a8680ff, 0xc8c4bcff),
    (0x2a2522ff, 0x151210ff),
    (0x7a4a2aff, 0x4a2a18ff),
    (0x8a7050ff, 0x3a2a1aff),
];
/// the coat a horse bought as `item` wears
pub fn horse_coat_of(item: &str) -> u8 {
    match item {
        "horse_grey" => 1,
        "horse_black" => 2,
        _ => 0,
    }
}
pub const HORSE_NAMES: [&str; 10] = [
    "Thistle", "Cinder", "Ash", "Bramble", "Mire", "Soot", "Raven", "Gloam", "Nettle", "Rook",
];
/// what the mahout's tuskers are called
pub const ELEPHANT_NAMES: [&str; 8] = [
    "Gajraj", "Badal", "Bijli", "Shamsher", "Kala Nag", "Moti", "Toofan", "Hira",
];

pub fn item_idx(id: &str) -> usize {
    ITEMS
        .iter()
        .position(|d| d.id == id)
        .unwrap_or_else(|| panic!("unknown item {id}"))
}
pub fn try_item_idx(id: &str) -> Option<usize> {
    ITEMS.iter().position(|d| d.id == id)
}

pub const REAGENTS: [&str; 8] = ["bp", "bm", "ga", "gi", "mr", "ns", "ss", "sa"];
pub const GEMS: [&str; 3] = ["ruby", "sapphire", "diamond"];

// ---------------------------------------------------------------- spells
pub const FX_ARROW: u8 = 0;
pub const FX_FIREBALL: u8 = 1;
pub const FX_EBOLT: u8 = 2;
pub const FX_LIGHTNING: u8 = 3;
pub const FX_EXPLOSION: u8 = 4;
pub const FX_FLAMESTRIKE: u8 = 5;
pub const FX_HARM: u8 = 6;
pub const FX_HEAL: u8 = 7;
pub const FX_FIZZLE: u8 = 8;
pub const FX_BREATH: u8 = 9;
pub const FX_RES: u8 = 10;
pub const FX_SPARK: u8 = 11;
pub const FX_BLOOD: u8 = 12;
/// an arrow from a bow (`game.rs`, the player's swing)
pub const FX_SHAFT: u8 = 13;
/// coins thrown to a dancer, and flowers
pub const FX_PETALS: u8 = 14;
/// a stone, thrown by one of the townsfolk (`game/hearts.rs`)
pub const FX_STONE: u8 = 15;

#[derive(Clone)]
pub struct SpellDef {
    pub id: &'static str,
    pub name: &'static str,
    pub circle: usize,
    pub words: &'static str,
    pub regs: &'static [&'static str],
    pub hostile: bool,
    pub amt: (i32, i32),
    pub fx: u8,
    pub range: f32,
}

static SPELLS_DEF: &[SpellDef] = &[
    SpellDef {
        id: "magicarrow",
        name: "Magic Arrow",
        circle: 1,
        words: "In Por Ylem",
        regs: &["sa"],
        hostile: true,
        amt: (4, 8),
        fx: FX_ARROW,
        range: 11.0,
    },
    SpellDef {
        id: "heal",
        name: "Heal",
        circle: 1,
        words: "In Mani",
        regs: &["ga", "gi", "ss"],
        hostile: false,
        amt: (6, 12),
        fx: FX_HEAL,
        range: 11.0,
    },
    SpellDef {
        id: "harm",
        name: "Harm",
        circle: 2,
        words: "An Mani",
        regs: &["ns", "ss"],
        hostile: true,
        amt: (6, 11),
        fx: FX_HARM,
        range: 4.0,
    },
    SpellDef {
        id: "fireball",
        name: "Fireball",
        circle: 3,
        words: "Vas Flam",
        regs: &["bp"],
        hostile: true,
        amt: (9, 16),
        fx: FX_FIREBALL,
        range: 11.0,
    },
    SpellDef {
        id: "greaterheal",
        name: "Greater Heal",
        circle: 4,
        words: "In Vas Mani",
        regs: &["ga", "gi", "mr", "ss"],
        hostile: false,
        amt: (20, 34),
        fx: FX_HEAL,
        range: 11.0,
    },
    SpellDef {
        id: "lightning",
        name: "Lightning",
        circle: 4,
        words: "Por Ort Grav",
        regs: &["mr", "sa"],
        hostile: true,
        amt: (13, 22),
        fx: FX_LIGHTNING,
        range: 11.0,
    },
    SpellDef {
        id: "energybolt",
        name: "Energy Bolt",
        circle: 6,
        words: "Corp Por",
        regs: &["bp", "ns"],
        hostile: true,
        amt: (22, 34),
        fx: FX_EBOLT,
        range: 11.0,
    },
    SpellDef {
        id: "explosion",
        name: "Explosion",
        circle: 6,
        words: "Vas Ort Flam",
        regs: &["bm", "mr"],
        hostile: true,
        amt: (20, 32),
        fx: FX_EXPLOSION,
        range: 11.0,
    },
    SpellDef {
        id: "flamestrike",
        name: "Flamestrike",
        circle: 7,
        words: "Kal Vas Flam",
        regs: &["ss", "sa"],
        hostile: true,
        amt: (28, 42),
        fx: FX_FLAMESTRIKE,
        range: 11.0,
    },
    // the travelling spells (`game/runes.rs`)
    SpellDef {
        id: "recall",
        name: "Recall",
        circle: 4,
        words: "Kal Ort Por",
        regs: &["bp", "bm", "mr"],
        hostile: false,
        amt: (0, 0),
        fx: FX_RES,
        range: 1.0,
    },
    SpellDef {
        id: "mark",
        name: "Mark",
        circle: 6,
        words: "Kal Por Ylem",
        regs: &["bp", "bm", "mr"],
        hostile: false,
        amt: (0, 0),
        fx: FX_RES,
        range: 1.0,
    },
    // draws poison out (`game/poison.rs`)
    SpellDef {
        id: "cure",
        name: "Cure",
        circle: 2,
        words: "An Nox",
        regs: &["ga", "gi"],
        hostile: false,
        amt: (0, 0),
        fx: FX_HEAL,
        range: 11.0,
    },
];
pub const CIRCLE_MANA: [i32; 9] = [0, 4, 6, 9, 11, 14, 20, 40, 50];
/// minimum Magery (tenths) per circle
pub const CIRCLE_MIN: [i32; 9] = [0, 0, 100, 250, 350, 500, 600, 750, 850];

pub fn spell_idx(id: &str) -> Option<usize> {
    SPELLS.iter().position(|s| s.id == id)
}

// ---------------------------------------------------------------- monsters
#[derive(Clone)]
pub struct MonDef {
    pub id: &'static str,
    pub name: &'static str,
    pub hp: i32,
    pub dmg: (i32, i32),
    pub skill: i32,
    pub speed: f32,
    pub mv: f32,
    pub passive: bool,
    pub gold: (i32, i32),
    pub fame: i32,
    pub karma: i32,
    pub size: f32,
    pub color: u32,
    pub ar: i32,
    pub regen: i32,
    pub caster: &'static [usize],
    pub magery: i32,
    pub breath: bool,
    /// shoots arrows from afar (`game.rs`, the monster's turn)
    pub archer: bool,
    pub regs: bool,
    pub drops: &'static [&'static str],
    pub flies: bool,
    /// a beast of the streets (`game/critters.rs`): it lives on guarded
    /// ground, keeps out of doors and has its own habits; slaying one costs
    /// `karma` rather than earning it
    pub domestic: bool,
    /// a venomous bite: the level of poison it may give (`game/poison.rs`)
    pub venom: u8,
    /// lives in the water and cannot leave it (`game/serpents.rs`)
    pub swims: bool,
}

const MB: MonDef = MonDef {
    id: "",
    name: "",
    hp: 10,
    dmg: (1, 2),
    skill: 20,
    speed: 2.2,
    mv: 3.0,
    passive: false,
    gold: (0, 0),
    fame: 0,
    karma: 0,
    size: 1.0,
    color: 0x888888ff,
    ar: 0,
    regen: 0,
    caster: &[],
    magery: 0,
    breath: false,
    archer: false,
    regs: false,
    drops: &[],
    flies: false,
    domestic: false,
    venom: 0,
    swims: false,
};

static MONS_DEF: &[MonDef] = &[
    MonDef {
        id: "rabbit",
        name: "a rabbit",
        hp: 6,
        dmg: (1, 2),
        skill: 10,
        speed: 2.0,
        mv: 4.5,
        passive: true,
        size: 0.45,
        color: 0xa07850ff,
        ..MB
    },
    MonDef {
        id: "rat",
        name: "a giant rat",
        hp: 14,
        dmg: (2, 4),
        skill: 25,
        mv: 3.5,
        gold: (4, 14),
        fame: 10,
        size: 0.6,
        color: 0x6d5a4aff,
        ..MB
    },
    MonDef {
        id: "mongbat",
        name: "a mongbat",
        hp: 10,
        dmg: (1, 5),
        skill: 25,
        speed: 1.8,
        mv: 4.0,
        gold: (5, 12),
        fame: 10,
        karma: -10,
        size: 0.55,
        color: 0x7a5d7aff,
        flies: true,
        ..MB
    },
    MonDef {
        id: "spider",
        name: "a giant spider",
        hp: 32,
        dmg: (3, 8),
        skill: 42,
        speed: 2.0,
        mv: 3.6,
        gold: (10, 30),
        fame: 45,
        karma: -45,
        size: 0.9,
        color: 0x3a3028ff,
        venom: 1,
        ..MB
    },
    MonDef {
        id: "slime",
        name: "a slime",
        hp: 24,
        dmg: (2, 6),
        skill: 30,
        speed: 2.4,
        mv: 2.0,
        gold: (8, 18),
        fame: 15,
        karma: -15,
        size: 0.65,
        color: 0x6cbf3cff,
        ..MB
    },
    MonDef {
        id: "wolf",
        name: "a grey wolf",
        hp: 28,
        dmg: (3, 8),
        skill: 40,
        speed: 1.9,
        mv: 4.6,
        fame: 30,
        size: 0.75,
        color: 0x8d8d8dff,
        ..MB
    },
    // the desert's: lean jackals that run in packs, and great scorpions
    // under the stones
    MonDef {
        id: "jackal",
        name: "a jackal",
        hp: 20,
        dmg: (2, 6),
        skill: 36,
        speed: 1.7,
        mv: 4.9,
        fame: 20,
        size: 0.6,
        color: 0xb08a58ff,
        ..MB
    },
    MonDef {
        id: "scorpion",
        name: "a great scorpion",
        hp: 40,
        dmg: (4, 10),
        skill: 48,
        speed: 2.2,
        mv: 3.2,
        gold: (12, 36),
        fame: 55,
        karma: -40,
        size: 0.95,
        color: 0x8a6a30ff,
        ar: 18,
        venom: 2,
        ..MB
    },
    MonDef {
        id: "skeleton",
        name: "a skeleton",
        hp: 34,
        dmg: (3, 8),
        skill: 45,
        mv: 3.2,
        gold: (20, 45),
        fame: 45,
        karma: -45,
        size: 0.9,
        color: 0xe8e2cfff,
        regs: true,
        ..MB
    },
    MonDef {
        id: "zombie",
        name: "a zombie",
        hp: 44,
        dmg: (3, 7),
        skill: 35,
        speed: 2.6,
        mv: 2.2,
        gold: (18, 40),
        fame: 40,
        karma: -40,
        size: 0.95,
        color: 0x7b8f62ff,
        ..MB
    },
    MonDef {
        id: "orc",
        name: "an orc",
        hp: 55,
        dmg: (5, 11),
        skill: 55,
        speed: 2.4,
        mv: 3.4,
        gold: (30, 70),
        fame: 60,
        karma: -60,
        size: 1.0,
        color: 0x5f8a3aff,
        ar: 10,
        drops: &["ore", "logs", "bandage"],
        ..MB
    },
    MonDef {
        id: "orcarcher",
        name: "an orc archer",
        hp: 45,
        dmg: (4, 10),
        skill: 55,
        speed: 2.9,
        mv: 3.4,
        gold: (30, 70),
        fame: 60,
        karma: -60,
        size: 0.98,
        color: 0x5f8a3aff,
        ar: 6,
        archer: true,
        drops: &["arrow", "arrow", "bandage"],
        ..MB
    },
    MonDef {
        id: "orclord",
        name: "an orc lord",
        hp: 95,
        dmg: (8, 15),
        skill: 70,
        speed: 2.4,
        mv: 3.4,
        gold: (80, 160),
        fame: 150,
        karma: -150,
        size: 1.1,
        color: 0x486e2aff,
        ar: 18,
        drops: &["ringmail", "katana", "healpotion"],
        ..MB
    },
    MonDef {
        id: "troll",
        name: "a troll",
        hp: 110,
        dmg: (8, 15),
        skill: 70,
        speed: 2.6,
        mv: 3.0,
        gold: (90, 180),
        fame: 200,
        karma: -200,
        size: 1.25,
        color: 0x7a6e52ff,
        ar: 15,
        regen: 2,
        drops: &["healpotion"],
        ..MB
    },
    MonDef {
        id: "ettin",
        name: "an ettin",
        hp: 140,
        dmg: (9, 18),
        skill: 75,
        speed: 2.9,
        mv: 2.8,
        gold: (110, 220),
        fame: 260,
        karma: -260,
        size: 1.4,
        color: 0xa3866aff,
        ar: 14,
        drops: &["gems", "warhammer"],
        ..MB
    },
    MonDef {
        id: "lich",
        name: "a lich",
        hp: 120,
        dmg: (6, 12),
        skill: 70,
        speed: 2.5,
        mv: 2.8,
        gold: (180, 360),
        fame: 400,
        karma: -400,
        size: 1.05,
        color: 0x6a4c93ff,
        caster: &[0, 3, 5, 6],
        magery: 900,
        regs: true,
        drops: &["gems", "scroll"],
        ..MB
    },
    // the vampire and his get (`game/vampire.rs`): they drink as they strike,
    // and the sun burns them
    MonDef {
        id: "vampire",
        name: "a vampire",
        hp: 95,
        dmg: (7, 14),
        skill: 75,
        speed: 2.0,
        mv: 3.6,
        gold: (120, 260),
        fame: 900,
        karma: -900,
        size: 1.0,
        color: 0x1a1418ff,
        ar: 10,
        regen: 2,
        drops: &["gems"],
        ..MB
    },
    MonDef {
        id: "vampirelord",
        name: "Count Vharos",
        hp: 560,
        dmg: (14, 24),
        skill: 95,
        speed: 1.8,
        mv: 3.8,
        gold: (900, 1500),
        fame: 6000,
        karma: -6000,
        size: 1.1,
        color: 0x120c10ff,
        ar: 25,
        regen: 4,
        caster: &[0, 3, 5],
        magery: 900,
        drops: &["gems", "gems", "scroll"],
        ..MB
    },
    MonDef {
        id: "thrall",
        name: "a thrall",
        hp: 45,
        dmg: (4, 9),
        skill: 45,
        speed: 2.6,
        mv: 2.6,
        gold: (10, 40),
        fame: 120,
        karma: -150,
        size: 1.0,
        color: 0x8a8078ff,
        ..MB
    },
    MonDef {
        id: "horse",
        name: "a wild horse",
        hp: 45,
        dmg: (2, 6),
        skill: 30,
        mv: 4.2,
        passive: true,
        fame: 20,
        size: 1.3,
        color: 0x7a4a2aff,
        ..MB
    },
    MonDef {
        id: "dragon",
        name: "a dragon",
        hp: 650,
        dmg: (16, 26),
        skill: 100,
        speed: 2.4,
        mv: 3.6,
        gold: (900, 1600),
        fame: 2500,
        karma: -2500,
        size: 2.3,
        color: 0xb8352bff,
        ar: 45,
        caster: &[3, 5],
        magery: 1000,
        breath: true,
        drops: &["gems", "gems", "gems", "platemail", "scroll", "scroll"],
        ..MB
    },
    // the Bane of Dolgrim, woken in the Pit of Flame (`world/dolgrim.rs`):
    // a demon of shadow and flame, with a whip of fire
    MonDef {
        id: "deepbane",
        name: "the Bane of Dolgrim",
        hp: 900,
        dmg: (20, 34),
        skill: 110,
        speed: 2.6,
        mv: 3.4,
        gold: (1500, 2500),
        fame: 4000,
        karma: -4000,
        size: 2.6,
        color: 0x1a0e0cff,
        ar: 50,
        caster: &[3, 8],
        magery: 1100,
        breath: true,
        drops: &[
            "mythrilore",
            "mythrilore",
            "mythrilore",
            "gems",
            "gems",
            "scroll",
        ],
        ..MB
    },
    // the jungles of the south
    MonDef {
        id: "tiger",
        name: "a tiger",
        hp: 62,
        dmg: (6, 15),
        skill: 65,
        speed: 2.0,
        mv: 5.2,
        fame: 120,
        size: 0.95,
        color: 0xd8781aff,
        ar: 6,
        ..MB
    },
    // the elephants of the southern lowlands (`game/elephant.rs`): left be,
    // they leave the player be; struck, the whole herd comes on. A shame
    // to kill, and a bull's tusks are worth it to some
    MonDef {
        id: "elephant",
        name: "an elephant",
        hp: 150,
        dmg: (10, 22),
        skill: 70,
        speed: 3.2,
        mv: 2.4,
        passive: true,
        fame: 60,
        karma: 120,
        size: 1.9,
        color: 0x6e6862ff,
        ar: 10,
        ..MB
    },
    // the things of the deep, risen with R'lyeh (`game/deep.rs`)
    MonDef {
        id: "cthulhu",
        name: "Cthulhu",
        hp: 2400,
        dmg: (22, 40),
        skill: 110,
        speed: 2.8,
        mv: 2.0,
        fame: 6000,
        karma: -6000,
        size: 2.6,
        color: 0x3e5a3aff,
        ar: 55,
        regen: 5,
        caster: &[2, 6, 7],
        magery: 1100,
        ..MB
    },
    MonDef {
        id: "deepone",
        name: "a deep one",
        hp: 70,
        dmg: (6, 13),
        skill: 65,
        speed: 2.3,
        mv: 3.2,
        gold: (20, 70),
        fame: 90,
        karma: -90,
        size: 1.0,
        color: 0x5e7e6cff,
        ar: 10,
        drops: &["fish", "gems"],
        ..MB
    },
    // drowned Saltgrave's: the deep ones' priest at the idol, and the great
    // crabs of its shore
    MonDef {
        id: "deeppriest",
        name: "a priest of the deep",
        hp: 95,
        dmg: (4, 9),
        skill: 60,
        speed: 2.5,
        mv: 2.8,
        gold: (60, 150),
        fame: 160,
        karma: -160,
        size: 1.05,
        color: 0x5e7e6cff,
        ar: 6,
        caster: &[0, 2, 5],
        magery: 850,
        regs: true,
        drops: &["scroll", "gems"],
        ..MB
    },
    // its people, who pass for fishermen until the town turns
    // (`game/saltgrave.rs`)
    MonDef {
        id: "saltfolk",
        name: "a fisherman of Saltgrave",
        hp: 60,
        dmg: (5, 11),
        skill: 55,
        speed: 2.4,
        mv: 3.0,
        gold: (5, 40),
        fame: 50,
        karma: -50,
        size: 1.0,
        color: 0xa8b0a0ff,
        ar: 4,
        drops: &["fish"],
        ..MB
    },
    MonDef {
        id: "crab",
        name: "a great crab",
        hp: 40,
        dmg: (4, 9),
        skill: 45,
        speed: 2.2,
        mv: 2.6,
        passive: true,
        fame: 40,
        karma: -20,
        size: 0.8,
        color: 0x8a3a26ff,
        ar: 20,
        drops: &["fish"],
        ..MB
    },
    // the beasts of the streets: pigeons, dogs, cats and hens in the towns
    // and cities, and cows, pigs and monkeys in the cities of the south as well
    MonDef {
        id: "pigeon",
        name: "a pigeon",
        hp: 4,
        dmg: (1, 1),
        skill: 5,
        mv: 1.6,
        passive: true,
        size: 0.45,
        color: 0x86889aff,
        flies: true,
        domestic: true,
        ..MB
    },
    MonDef {
        id: "dog",
        name: "a dog",
        hp: 24,
        dmg: (2, 5),
        skill: 30,
        mv: 2.8,
        passive: true,
        size: 0.75,
        color: 0xb4844eff,
        karma: 15,
        domestic: true,
        ..MB
    },
    MonDef {
        id: "cat",
        name: "a cat",
        hp: 10,
        dmg: (1, 3),
        skill: 25,
        mv: 2.2,
        passive: true,
        size: 0.55,
        color: 0xc4783aff,
        karma: 15,
        domestic: true,
        ..MB
    },
    MonDef {
        id: "cow",
        name: "a cow",
        hp: 60,
        dmg: (2, 6),
        skill: 20,
        mv: 1.3,
        passive: true,
        size: 1.2,
        color: 0xe2ddd2ff,
        karma: 40,
        domestic: true,
        ..MB
    },
    // the farms': sheep in the paddocks, hens in the yards (and the streets)
    MonDef {
        id: "sheep",
        name: "a sheep",
        hp: 22,
        dmg: (1, 3),
        skill: 12,
        mv: 1.5,
        passive: true,
        size: 0.75,
        color: 0xe6e0d0ff,
        karma: 15,
        domestic: true,
        ..MB
    },
    MonDef {
        id: "hen",
        name: "a hen",
        hp: 6,
        dmg: (1, 1),
        skill: 5,
        mv: 1.7,
        passive: true,
        size: 0.4,
        color: 0xc8823aff,
        domestic: true,
        ..MB
    },
    MonDef {
        id: "pig",
        name: "a pig",
        hp: 30,
        dmg: (1, 4),
        skill: 15,
        mv: 1.8,
        passive: true,
        size: 0.8,
        color: 0xd8a090ff,
        domestic: true,
        ..MB
    },
    // Velaquara's parrots (`world/vela.rs`): macaws in the parks and
    // gardens, scarlet, blue and gold, green; they flock like the pigeons,
    // and are louder about it
    MonDef {
        id: "parrot",
        name: "a parrot",
        hp: 6,
        dmg: (1, 2),
        skill: 8,
        mv: 1.6,
        passive: true,
        size: 0.55,
        color: 0xc8281eff,
        flies: true,
        domestic: true,
        karma: 10,
        ..MB
    },
    // and its capybaras, grazing by the park's ponds: placid, and not to be
    // hurried
    MonDef {
        id: "capybara",
        name: "a capybara",
        hp: 28,
        dmg: (1, 4),
        skill: 15,
        mv: 1.5,
        passive: true,
        size: 0.75,
        color: 0x8a6440ff,
        karma: 20,
        domestic: true,
        ..MB
    },
    // the monkeys of the southern cities: troops about the temples and the
    // bazaar, and thieves of anything edible
    MonDef {
        id: "monkey",
        name: "a monkey",
        hp: 16,
        dmg: (1, 3),
        skill: 30,
        mv: 2.6,
        passive: true,
        size: 0.6,
        color: 0x8a6a48ff,
        karma: 40,
        domestic: true,
        ..MB
    },
    // the giant pandas of the bamboo groves (`game/panda.rs`): gentle,
    // and a shame to kill
    MonDef {
        id: "panda",
        name: "a giant panda",
        hp: 70,
        dmg: (4, 10),
        skill: 40,
        speed: 2.2,
        mv: 2.2,
        passive: true,
        size: 1.15,
        color: 0xe8e4dcff,
        karma: 60,
        ..MB
    },
    // the walking trees of the old woods (`game/treefolk.rs`): friendly to
    // all but orcs, slow to anger, and a great shame to fell
    MonDef {
        id: "walkingtree",
        name: "a walking tree",
        hp: 220,
        dmg: (12, 24),
        skill: 80,
        speed: 3.6,
        mv: 1.7,
        passive: true,
        fame: 120,
        karma: 150,
        size: 1.7,
        color: 0x4a3524ff,
        ar: 30,
        regen: 2,
        drops: &["logs", "logs"],
        ..MB
    },
    // the things of the Ethereal Void (`world/void.rs`)
    MonDef {
        id: "starbat",
        name: "a starbat",
        hp: 22,
        dmg: (2, 7),
        skill: 40,
        speed: 1.8,
        mv: 4.4,
        gold: (10, 30),
        fame: 30,
        karma: -30,
        size: 0.62,
        color: 0x5a4a9aff,
        flies: true,
        ..MB
    },
    MonDef {
        id: "stalker",
        name: "a star-stalker",
        hp: 60,
        dmg: (5, 12),
        skill: 60,
        speed: 2.0,
        mv: 5.0,
        gold: (40, 90),
        fame: 120,
        karma: -120,
        size: 0.9,
        color: 0x2a2450ff,
        ar: 8,
        drops: &["gems"],
        ..MB
    },
    MonDef {
        id: "voidwraith",
        name: "a voidwraith",
        hp: 90,
        dmg: (5, 11),
        skill: 65,
        speed: 2.4,
        mv: 3.0,
        gold: (90, 200),
        fame: 250,
        karma: -250,
        size: 1.05,
        color: 0x8a80c8ff,
        caster: &[0, 5, 6],
        magery: 800,
        regs: true,
        drops: &["gems", "scroll"],
        ..MB
    },
    // Grimscale, the wyrm the dwarves woke in the range (`game/quests.rs`)
    MonDef {
        id: "seamwyrm",
        name: "Grimscale",
        hp: 800,
        dmg: (16, 28),
        skill: 100,
        speed: 2.6,
        mv: 3.2,
        gold: (800, 1400),
        fame: 2000,
        karma: -1500,
        size: 2.6,
        color: 0x4a4e56ff,
        ar: 50,
        breath: true,
        drops: &["gems", "gems", "gems", "gems"],
        ..MB
    },
    // the serpents of the open sea, drawn up by boats (`game/serpents.rs`)
    MonDef {
        id: "seaserpent",
        name: "a sea serpent",
        hp: 120,
        dmg: (8, 16),
        skill: 70,
        speed: 2.2,
        mv: 3.4,
        gold: (60, 160),
        fame: 300,
        karma: -200,
        size: 1.6,
        color: 0x2e5a56ff,
        ar: 18,
        drops: &["gems", "fish", "fish"],
        swims: true,
        ..MB
    },
    // the Queen of the Dunes, who takes Shabwa's caravans (`game/quests.rs`)
    MonDef {
        id: "dunequeen",
        name: "the Queen of the Dunes",
        hp: 300,
        dmg: (10, 22),
        skill: 80,
        speed: 2.4,
        mv: 3.0,
        gold: (200, 400),
        fame: 400,
        karma: -200,
        size: 1.9,
        color: 0x6a2418ff,
        ar: 30,
        drops: &["gems", "gems"],
        venom: 3,
        ..MB
    },
    // the dacoits of the ghats below the Rao's fort (`game/quests.rs`)
    MonDef {
        id: "dacoit",
        name: "a dacoit",
        hp: 48,
        dmg: (4, 10),
        skill: 50,
        speed: 2.2,
        mv: 3.4,
        gold: (20, 50),
        fame: 50,
        karma: -60,
        color: 0x5a4030ff,
        ar: 6,
        drops: &["bandage", "healpotion"],
        ..MB
    },
    MonDef {
        id: "dacoitchief",
        name: "the dacoit chief",
        hp: 110,
        dmg: (7, 15),
        skill: 72,
        speed: 2.3,
        mv: 3.4,
        gold: (120, 240),
        fame: 180,
        karma: -150,
        size: 1.08,
        color: 0x3a2420ff,
        ar: 14,
        drops: &["gems", "healpotion"],
        ..MB
    },
    // the empires' outlaws and raiders (`world/empires.rs`): barbarians
    // camped under the Alps and brigands on the Via Appia; the nomads of
    // the steppe beyond the Great Wall and bandits in China's hills
    MonDef {
        id: "barbarian",
        name: "a barbarian",
        hp: 60,
        dmg: (5, 12),
        skill: 55,
        speed: 2.3,
        mv: 3.3,
        gold: (20, 60),
        fame: 70,
        karma: -60,
        size: 1.06,
        color: 0x6a5a3aff,
        ar: 8,
        drops: &["bandage", "healpotion"],
        ..MB
    },
    MonDef {
        id: "brigand",
        name: "a brigand",
        hp: 44,
        dmg: (4, 9),
        skill: 48,
        speed: 2.2,
        mv: 3.4,
        gold: (25, 60),
        fame: 45,
        karma: -60,
        color: 0x4a3a2eff,
        ar: 5,
        drops: &["bandage", "healpotion"],
        ..MB
    },
    MonDef {
        id: "nomad",
        name: "a steppe nomad",
        hp: 50,
        dmg: (4, 10),
        skill: 55,
        speed: 2.6,
        mv: 3.6,
        gold: (20, 50),
        fame: 60,
        karma: -50,
        color: 0x7a5a3aff,
        ar: 6,
        archer: true,
        drops: &["arrow", "bandage"],
        ..MB
    },
    MonDef {
        id: "bandit",
        name: "a bandit",
        hp: 46,
        dmg: (4, 10),
        skill: 52,
        speed: 2.2,
        mv: 3.5,
        gold: (25, 60),
        fame: 50,
        karma: -60,
        color: 0x3a3a44ff,
        ar: 5,
        drops: &["bandage", "healpotion"],
        ..MB
    },
    // the pirates of the Sundered Sea (`world/isles.rs`)
    MonDef {
        id: "corsair",
        name: "a corsair",
        hp: 58,
        dmg: (5, 13),
        skill: 58,
        speed: 2.1,
        mv: 3.5,
        gold: (30, 80),
        fame: 70,
        karma: -70,
        color: 0x4c5c6cff,
        ar: 6,
        drops: &["bandage", "ale"],
        ..MB
    },
    MonDef {
        id: "corsairmate",
        name: "a corsair's mate",
        hp: 120,
        dmg: (9, 20),
        skill: 72,
        speed: 2.2,
        mv: 3.4,
        gold: (90, 200),
        fame: 180,
        karma: -110,
        size: 1.05,
        color: 0x7c2c2cff,
        ar: 14,
        drops: &["healpotion", "sapphire"],
        ..MB
    },
    // the camels of the desert: Shabwa's caravans couched by the gates and
    // led through the streets
    MonDef {
        id: "camel",
        name: "a camel",
        hp: 70,
        dmg: (2, 7),
        skill: 20,
        mv: 1.4,
        passive: true,
        size: 1.45,
        color: 0xc49a64ff,
        karma: 40,
        domestic: true,
        ..MB
    },
    // the beasts of Nyanza (`game/safari.rs`)
    MonDef {
        id: "giraffe",
        name: "a giraffe",
        hp: 90,
        dmg: (4, 12),
        skill: 20,
        mv: 2.7,
        size: 1.4,
        color: 0xe0b878ff,
        karma: 30,
        passive: true,
        ..MB
    },
    MonDef {
        id: "zebra",
        name: "a zebra",
        hp: 45,
        dmg: (2, 8),
        skill: 20,
        mv: 3.1,
        size: 1.1,
        color: 0xe8e4dcff,
        karma: 30,
        passive: true,
        ..MB
    },
    MonDef {
        id: "impala",
        name: "an impala",
        hp: 26,
        dmg: (1, 4),
        skill: 20,
        mv: 3.4,
        size: 0.9,
        color: 0xb87444ff,
        karma: 30,
        passive: true,
        ..MB
    },
    MonDef {
        id: "lion",
        name: "a lion",
        hp: 85,
        dmg: (9, 18),
        skill: 60,
        mv: 3.0,
        size: 1.1,
        color: 0xd0a060ff,
        karma: 30,
        fame: 30,
        ..MB
    },
    MonDef {
        id: "lioness",
        name: "a lioness",
        hp: 70,
        dmg: (8, 16),
        skill: 62,
        mv: 3.2,
        size: 1.0,
        color: 0xd0a060ff,
        karma: 30,
        fame: 25,
        ..MB
    },
    MonDef {
        id: "hippo",
        name: "a hippo",
        hp: 150,
        dmg: (12, 24),
        skill: 55,
        mv: 2.4,
        size: 1.5,
        color: 0x8c7480ff,
        karma: 30,
        swims: true,
        ar: 12,
        ..MB
    },
    MonDef {
        id: "crocodile",
        name: "a crocodile",
        hp: 80,
        dmg: (9, 20),
        skill: 58,
        mv: 2.6,
        size: 1.1,
        color: 0x5c6c40ff,
        karma: 30,
        swims: true,
        ar: 18,
        fame: 20,
        ..MB
    },
    MonDef {
        id: "flamingo",
        name: "a flamingo",
        hp: 8,
        dmg: (1, 1),
        skill: 5,
        mv: 1.2,
        size: 0.6,
        color: 0xf09090ff,
        karma: 30,
        passive: true,
        flies: true,
        ..MB
    },
    MonDef {
        id: "rhino",
        name: "a rhino",
        hp: 170,
        dmg: (12, 26),
        skill: 52,
        mv: 2.7,
        size: 1.5,
        color: 0x8c8880ff,
        karma: 30,
        ar: 25,
        ..MB
    },
    MonDef {
        id: "buffalo",
        name: "a buffalo",
        hp: 110,
        dmg: (8, 18),
        skill: 50,
        mv: 2.6,
        size: 1.3,
        color: 0x40342eff,
        karma: 30,
        ar: 10,
        ..MB
    },
    MonDef {
        id: "tembo",
        name: "an elephant of the grass",
        hp: 220,
        dmg: (14, 30),
        skill: 50,
        mv: 2.3,
        size: 1.8,
        color: 0x8c8480ff,
        karma: 30,
        ar: 15,
        ..MB
    },
    MonDef {
        id: "gorilla",
        name: "a gorilla",
        hp: 120,
        dmg: (9, 20),
        skill: 54,
        mv: 2.5,
        size: 1.2,
        color: 0x2c2a2eff,
        karma: 30,
        ar: 5,
        ..MB
    },
    MonDef {
        id: "draugr",
        name: "a draugr",
        hp: 72,
        dmg: (6, 13),
        skill: 62,
        speed: 2.4,
        mv: 2.5,
        gold: (45, 95),
        fame: 110,
        karma: -80,
        ar: 14,
        size: 1.04,
        color: 0x7890a4ff,
        ..MB
    },
    // the Bonemarch's (`world/march.rs`)
    MonDef {
        id: "marchbear",
        name: "a grey bear",
        hp: 95,
        dmg: (8, 18),
        skill: 56,
        speed: 2.3,
        mv: 3.2,
        fame: 60,
        size: 1.2,
        color: 0x74583cff,
        ar: 8,
        ..MB
    },
    MonDef {
        id: "mammoth",
        name: "a mammoth",
        hp: 220,
        dmg: (14, 30),
        skill: 55,
        speed: 2.8,
        mv: 2.4,
        fame: 60,
        karma: 30,
        size: 1.6,
        color: 0x74482cff,
        ar: 18,
        ..MB
    },
    MonDef {
        id: "bonehound",
        name: "a bone hound",
        hp: 36,
        dmg: (4, 10),
        skill: 50,
        speed: 1.9,
        mv: 4.2,
        fame: 50,
        karma: -40,
        size: 0.8,
        color: 0xe0d4b4ff,
        ar: 6,
        ..MB
    },
    MonDef {
        id: "mireape",
        name: "an ape of the mire",
        hp: 105,
        dmg: (9, 20),
        skill: 60,
        speed: 2.4,
        mv: 3.0,
        gold: (30, 80),
        fame: 110,
        karma: -60,
        size: 1.3,
        color: 0x4c5038ff,
        ar: 8,
        ..MB
    },
    MonDef {
        id: "claysoldier",
        name: "a man of clay",
        hp: 64,
        dmg: (6, 14),
        skill: 60,
        speed: 2.6,
        mv: 2.3,
        gold: (10, 40),
        fame: 90,
        karma: -40,
        size: 1.05,
        color: 0xb4683cff,
        ar: 22,
        ..MB
    },
    MonDef {
        id: "stonewight",
        name: "a stone wight",
        hp: 130,
        dmg: (10, 22),
        skill: 66,
        speed: 3.0,
        mv: 1.9,
        gold: (60, 160),
        fame: 200,
        karma: -90,
        size: 1.3,
        color: 0x707880ff,
        ar: 34,
        drops: &["gems"],
        ..MB
    },
    // whoever has won the Bowl oftenest (`game/pit.rs`)
    MonDef {
        id: "pitchampion",
        name: "the champion of the Bowl",
        hp: 170,
        dmg: (10, 22),
        skill: 82,
        speed: 2.1,
        mv: 3.4,
        fame: 300,
        size: 1.1,
        color: 0xc08058ff,
        ar: 16,
        regen: 1,
        ..MB
    },
    // a witch's hut on hen's legs, and a witch going by overhead
    // (`game/witches.rs`): both gentle, if left so
    MonDef {
        id: "henhut",
        name: "a hut on hen's legs",
        hp: 320,
        dmg: (14, 26),
        skill: 85,
        speed: 2.6,
        mv: 2.0,
        passive: true,
        fame: 150,
        karma: 200,
        size: 2.5,
        color: 0x7c6e3eff,
        ar: 32,
        regen: 3,
        drops: &["logs", "logs", "logs", "healpotion"],
        ..MB
    },
    MonDef {
        id: "broomwitch",
        name: "somebody on a broom",
        hp: 90,
        dmg: (1, 2),
        skill: 90,
        speed: 3.0,
        mv: 6.0,
        passive: true,
        karma: 100,
        size: 1.0,
        color: 0x3a2c48ff,
        ar: 40,
        ..MB
    },
];

/// The things of the deep: Cthulhu and what serves him. They belong to no
/// site of the wild, and come and go with R'lyeh (`game/deep.rs`).
pub fn of_the_deep(id: &str) -> bool {
    matches!(
        id,
        "cthulhu" | "deepone" | "deeppriest" | "crab" | "saltfolk"
    )
}

/// Gentle beasts of the wild that belong to no site of it: slaying them
/// weakens nothing, and costs karma.
pub fn gentle_wild(id: &str) -> bool {
    matches!(
        id,
        "panda"
            | "elephant"
            | "dacoit"
            | "dacoitchief"
            | "dunequeen"
            | "seamwyrm"
            | "seaserpent"
            | "walkingtree"
            | "henhut"
            | "broomwitch"
            | "claysoldier"
            | "corsair"
            | "corsairmate"
            | "stonewight"
            | "pitchampion"
    ) || crate::bake::wilds::row_of(id).is_some()
}

/// The things of the Ethereal Void, which belong to no site of the wild.
pub fn of_the_void(id: &str) -> bool {
    matches!(id, "starbat" | "stalker" | "voidwraith")
}

pub fn mon_idx(id: &str) -> usize {
    MONS.iter()
        .position(|m| m.id == id)
        .unwrap_or_else(|| panic!("unknown monster {id}"))
}

// ---------------------------------------------------------------- vendors
pub const V_SMITH: usize = 0;
pub const V_MAGE: usize = 1;
pub const V_PROV: usize = 2;
pub const V_HEALER: usize = 3;
pub const V_BANKER: usize = 4;
pub const V_GUARD: usize = 5;
/// townsfolk with no trade, wandering the streets
pub const V_FOLK: usize = 6;
pub const V_BARKEEP: usize = 7;
pub const V_LIBRARIAN: usize = 8;
/// the lord of Duskhold castle, on the throne in the keep
pub const V_LORD: usize = 9;
/// the stablemaster by the town's east side: sells horses, fetches lost ones
pub const V_STABLE: usize = 10;
/// the small folk of the village in the west: no trade, a quiet life
pub const V_VILLAGER: usize = 11;
/// the elves of the valley, the wood and the haven: no trade, long memories
pub const V_ELF: usize = 12;
/// the keepers of the market stalls in Duskhold: each sells its stall's wares
pub const V_STALL: usize = 13;
/// the Raja of Suryagarh, on the throne in the palace in the south
pub const V_RAJA: usize = 14;
/// the King of Karak Dhum, the dwarf hold in the eastern range, on his throne
pub const V_THANE: usize = 15;
/// the old mage who keeps the chapel in Hollowmere's cemetery: rare
/// reagents and the great scrolls, and talk of the dead
pub const V_OLDMAGE: usize = 16;
/// the folk of Gloamhold, the small castle in the deep wood: no trade, all
/// alike, smiling, and not right
pub const V_ODDFOLK: usize = 17;
/// Gloamhold's castellan, in the hall of its keep
pub const V_CASTELLAN: usize = 18;
/// the lords and ladies of the tropics' hill forts and lake palace: a Rao,
/// a Rana or a Rani, in the palace hall
pub const V_RAO: usize = 19;
/// the monks of Greyveil Abbey, in their grey shrouds (`world/monastery.rs`),
/// those of them who have been at the wine, and their cellarer
pub const V_MONK: usize = 20;
pub const V_DRUNKMONK: usize = 21;
pub const V_CELLARER: usize = 22;
/// the players of the pubs and inns, who give verses by the hearth
/// (`game/minstrel.rs`)
pub const V_MINSTREL: usize = 23;
/// the hooded peddler of bones, met on the roads by night (`game/peddler.rs`)
pub const V_PEDDLER: usize = 24;
/// the keeper of the Raja's elephants in Suryagarh, who sells a tusker
/// (`game/mahout.rs`)
pub const V_MAHOUT: usize = 25;
/// the powder-master of Velaquara's arsenal, who keeps the Powder Yard
/// (`world/yard.rs`, `game/blast.rs`)
pub const V_POWDER: usize = 26;
/// the engine-master of the arsenal's Proving Ground in Velaquara, who
/// lends its steam carriages to try and sells them (`world/course.rs`,
/// `game/carriage.rs`)
pub const V_ENGINE: usize = 27;
/// a witch of the woods (`game/witches.rs`)
pub const V_WITCH: usize = 28;
/// the alchemists of the trading towns (`game/alchemy.rs`)
pub const V_ALCHEMIST: usize = 29;

/// What each kind of market stall sells, by its style.
pub const STALL_WARES: [&[&str]; 6] = [
    &["ga", "gi", "mr", "bm"],
    &["bread"],
    &["fish"],
    &["robe", "leather"],
    &["ale"],
    &["bandage", "healpotion"],
];
/// The keeper of each kind of stall.
pub const STALL_TITLES: [&str; 6] = [
    "the herb-seller",
    "the baker",
    "the fishmonger",
    "the clothier",
    "the alewife",
    "the apothecary",
];
/// What the keepers cry over the square.
pub const STALL_CRIES: [&[&str]; 6] = [
    &[
        "Garlic! Ginseng! Mandrake root!",
        "Herbs for the pot and the spell-book!",
    ],
    &[
        "Bread! Fresh from the oven!",
        "Warm loaves, a copper the loaf!",
    ],
    &[
        "Fish! Caught at dawn in the Greyflow!",
        "Trout and pike, fresh as the morning!",
    ],
    &[
        "Good wool, fine leather!",
        "Cloth to keep the cold off, cheap!",
    ],
    &[
        "Ale! Brown ale, the best in the north!",
        "Wet your throats, friends!",
    ],
    &["Bandages and draughts!", "A potion for every hurt!"],
];
/// What shoppers say at a stall.
pub const SHOP_TALK: [&str; 8] = [
    "How much for this?",
    "Two of those, if you please.",
    "That's too dear!",
    "I'll take it.",
    "Is it fresh?",
    "Half that, and not a copper more.",
    "A fine day for the market.",
    "What will you give me for the lot?",
];
/// And what the keepers answer.
pub const KEEP_REPLY: [&str; 6] = [
    "For you, a copper less.",
    "Fresh this morning!",
    "Done, and thank you kindly.",
    "Haggle elsewhere, then!",
    "Best in Duskhold, I swear it.",
    "Come back tomorrow, there'll be more.",
];

#[derive(Clone)]
pub struct VendorDef {
    pub title: &'static str,
    pub names: &'static [&'static str],
    pub sells: &'static [&'static str],
    pub buys: &'static [K],
    pub buys_ids: &'static [&'static str],
    pub robe: u32,
    pub chatter: &'static [&'static str],
}

static VENDORS_DEF: &[VendorDef] = &[
    VendorDef {
        title: "the blacksmith",
        names: &["Gareth", "Bryn", "Hilda"],
        sells: &[
            "dagger",
            "katana",
            "broadsword",
            "longsword",
            "mace",
            "warhammer",
            "greataxe",
            "pickaxe",
            "smithhammer",
            "bow",
            "longbow",
            "arrow",
            "fletchkit",
            "buckler",
            "heater",
            "ringmail",
            "chainmail",
            "platemail",
            "ingot",
        ],
        buys: &[K::Weapon, K::Armor, K::Shield],
        buys_ids: &[
            "ingot",
            "ore",
            "silverore",
            "goldore",
            "mythrilore",
            "silver",
            "mythril",
        ],
        robe: 0x5a3a22ff,
        chatter: &[
            "Fine steel, forged this very morn!",
            "Bring me ingots and I shall pay fair coin.",
            "Smelt thine ore at my forge, friend.",
        ],
    },
    VendorDef {
        title: "the mage",
        names: &["Mirelle", "Aldous", "Theron"],
        sells: &[
            "spellbook",
            "mortar",
            "manapotion",
            "nightsight",
            "bp",
            "bm",
            "ga",
            "gi",
            "mr",
            "ns",
            "ss",
            "sa",
            "scroll_magicarrow",
            "scroll_heal",
            "scroll_harm",
            "scroll_fireball",
            "scroll_greaterheal",
            "scroll_lightning",
            "scroll_energybolt",
            "scroll_explosion",
            "scroll_flamestrike",
            "scroll_recall",
            "scroll_mark",
            "scroll_cure",
            "rune",
        ],
        buys: &[K::Reagent, K::Scroll, K::Gem],
        buys_ids: &[],
        robe: 0x2e3f9aff,
        chatter: &[
            "Reagents! Fresh reagents!",
            "The arcane arts reward the patient.",
            "Practise thy spells and thy Magery shall grow.",
        ],
    },
    VendorDef {
        title: "the provisioner",
        names: &["Tobin", "Wenna", "Corwin"],
        sells: &[
            "bandage",
            "lockpick",
            "saw",
            "scissors",
            "sewingkit",
            "lantern",
            "oil",
            "torch",
            "bucket",
            "arrow",
            "boat",
            "deed",
            "hatchet",
            "fishingpole",
            "leather",
            "furmantle",
            "robe",
            "fish",
        ],
        buys: &[K::Gem, K::Tool],
        buys_ids: &["logs", "fish", "wool", "cloth"],
        robe: 0x3f6a34ff,
        chatter: &[
            "Bandages, tools, all a traveller needs.",
            "The woods are thick with timber.",
            "Fish from the shore fetch a good price.",
        ],
    },
    VendorDef {
        title: "the healer",
        names: &["Sister Ana", "Brother Ewan"],
        sells: &["bandage", "healpotion", "curepotion", "ga", "gi"],
        buys: &[],
        buys_ids: &[],
        robe: 0xa8a090ff,
        chatter: &[
            "Should death find thee, seek me out.",
            "Bandages mend the flesh, if thy hand be steady.",
            "The ankh shrines can also restore the dead.",
        ],
    },
    VendorDef {
        title: "the banker",
        names: &["Oswin", "Marta"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x6b2d6bff,
        chatter: &[
            "Thy gold is safe with me.",
            "Carry less, lose less, as they say.",
            "Deposits and withdrawals, friend.",
        ],
    },
    VendorDef {
        title: "the guard",
        names: &["Sir Roland", "Dame Ysolde", "Sir Cedric"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x8a8e96ff,
        chatter: &[
            "All is well.",
            "Keep thy blade sheathed within the town.",
            "Undead stir in the graveyard to the north-east.",
            "Orcs have made camp in the south-west.",
            "Trolls roam the rocky hills to the north-west.",
            "They say a dragon sleeps in the south-east.",
        ],
    },
    VendorDef {
        title: "",
        names: &[
            "Old Tam",
            "Mirela",
            "Joss",
            "Widow Agna",
            "Pell",
            "Hanne",
            "Corwin",
            "Ilse",
            "Brother Aldo",
            "Fen",
        ],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x5a4a38ff,
        chatter: &[
            "The bell tolls for another burial today.",
            "Bar thy door after dark, stranger.",
            "My son went to the hills. He has not come back.",
            "The well water tastes of iron of late.",
            "Bread costs twice what it did last winter.",
            "The dead walk in the graveyard. I have seen them.",
            "Stay off the roads at night.",
            "Pray, and keep thy coin close.",
        ],
    },
    VendorDef {
        title: "the barkeep",
        names: &["Old Hob", "Greta", "Dunstan"],
        sells: &["ale", "bread", "fish", "lute", "drum"],
        buys: &[],
        buys_ids: &["fish"],
        robe: 0x6a4a2aff,
        chatter: &[
            "Ale's a copper or three. Sit, warm thy bones.",
            "A drover swore he saw the dead walking the north road.",
            "The orcs pay no tithe, and want no ale. Ill-mannered folk.",
            "Last fool who went for the dragon's gold drank here first.",
            "Pay before thou drinkest. House rule.",
        ],
    },
    VendorDef {
        title: "the librarian",
        names: &["Master Quill", "Sister Hesper", "Anselm"],
        sells: &[
            "spellbook",
            "scroll_magicarrow",
            "scroll_heal",
            "scroll_harm",
            "scroll_greaterheal",
            "scribepen",
            "blankscroll",
        ],
        buys: &[K::Scroll],
        buys_ids: &[],
        robe: 0x3a3430ff,
        chatter: &[
            "Hush. This is a house of learning.",
            "The lich was a scholar once, they say. Mind thy studies.",
            "The chronicles name six periods of the day, Bloodwatch to Eventide.",
            "Bring me scrolls thou hast found. I pay for knowledge.",
            "A spell learnt from a scroll is never forgot.",
        ],
    },
    VendorDef {
        title: "of Duskhold",
        names: &["Lord Aldric", "Lady Morwen", "Lord Ulfgar"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x5a1a1aff,
        chatter: &[
            "Kneel, or state thy business.",
            "The dead stir in the graveyard east of my walls. Put them down.",
            "Orcs raid my roads from the south-west. I would see their lord's head.",
            "My guards keep the peace within these walls. Beyond them, thou art alone.",
            "Slay the dragon, and Duskhold will sing thy name.",
            "The trolls in the hills grow bold. Thin their number.",
        ],
    },
    VendorDef {
        title: "the stablemaster",
        names: &["Edda", "Garric", "Wynn"],
        sells: &["horse_bay", "horse_grey", "horse_black"],
        buys: &[],
        buys_ids: &[],
        robe: 0x5a4a32ff,
        chatter: &[
            "A good horse outruns any wolf on the road.",
            "Tap thy horse to mount. Tap thyself to get down.",
            "Lost thy horse? I'll send the lad to fetch it home.",
            "Wild horses run the western meadows. Leave them be.",
            "A heavy blow will throw thee from the saddle. Hold on tight.",
        ],
    },
    VendorDef {
        title: "",
        names: &[
            "Pip Thistlebrook",
            "Daisy Hollowell",
            "Barnaby Mossfoot",
            "Clover Puddleby",
            "Tobin Fernbank",
            "Wren Applethorn",
            "Bramble Sweetwater",
            "Nell Underbough",
            "Ollie Hedgerow",
            "Poppy Fairbrook",
        ],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x5a6a32ff,
        chatter: &[
            "Fine weather for the garden.",
            "The mill-wheel's been turning since before my grandmother's time.",
            "Mind the cabbages, if you please!",
            "Nothing ever happens here, and that's just how we like it.",
            "Big Folk from the town? You'll be wanting the inn, I expect.",
            "There's to be a party under the great tree come midsummer.",
            "The hedge keeps out the wolves, and the hayward keeps out the rest.",
            "Elevenses! Is it elevenses already?",
            "A pipe, a good chair and a window on the river. What more is there?",
            "Adventures are for Big Folk. We have a garden to see to.",
        ],
    },
    VendorDef {
        title: "",
        names: &[
            "Elaith", "Varneth", "Ilyrin", "Sorael", "Caelir", "Liriel", "Faelan", "Ithriel",
            "Aelor", "Myrren",
        ],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x6a7a70ff,
        chatter: &[
            "The stars were brighter when I was young. That was long ago.",
            "Be welcome, traveller. Rest; no shadow comes here.",
            "The ships leave for the west, one by one. One day I shall go too.",
            "Your kind live so briefly, and do so much.",
            "Listen: the river is singing. It sings of the snows.",
            "We remember the kingdoms of men when they were young and bright.",
            "Walk softly in the wood. The trees are older than your cities.",
            "Our lamps burn without smoke and our songs without end.",
        ],
    },
    VendorDef {
        title: "the stallholder",
        names: &[
            "Edda", "Hob", "Marn", "Tilda", "Osric", "Brenna", "Col", "Sabine", "Aldo", "Greta",
        ],
        // all a market sells; each keeper sells only their own stall's
        sells: &[
            "ga",
            "gi",
            "mr",
            "bm",
            "bread",
            "fish",
            "robe",
            "leather",
            "ale",
            "bandage",
            "healpotion",
        ],
        buys: &[],
        buys_ids: &[],
        robe: 0x7a5a3aff,
        chatter: &[
            "Market day, friend! Best prices in the north.",
            "Come closer, come and see!",
            "All fresh, all honest, all cheap.",
        ],
    },
    VendorDef {
        title: "the Raja of Suryagarh",
        names: &["Vikram Singh", "Rani Padmini", "Udai Singh"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0xc8a040ff,
        chatter: &[
            "Be welcome in Suryagarh, traveller. Speak, and be brief.",
            "The sun rose first on these walls, so the old songs say.",
            "When the rains come, the jungle comes with them. Keep to the roads.",
            "My guards keep the peace within the walls. Beyond them, the tiger rules.",
            "The pass over the mountains is old. Few come down it any more.",
            "Kanakpur's temple is greater than mine, its priests remind me daily.",
        ],
    },
    VendorDef {
        title: "the King of Karak Dhum",
        names: &["Durgan Ironbrow", "Hjalmar Coalbeard", "Grimdal Deepdelver"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x7a1a1aff,
        chatter: &[
            "Thou standest in Karak Dhum, under the mountain. Speak, surface-dweller.",
            "My fathers cut this hall from the living rock. It will stand when thy towns are dust.",
            "The deep seams run rich again. Our forges have not been so loud in an age.",
            "Trolls gnaw at the eastern passes. Bring me their hides and I'll think well of thee.",
            "The elves of the valley below call us hard. Stone is hard. That is the point of it.",
            "My guards keep the gate. Inside, thou art under my peace; mind that thou keep it.",
        ],
    },
    VendorDef {
        title: "the old mage",
        names: &["Malachai", "Ormund", "Corvinus"],
        sells: &[
            "spellbook",
            "bp",
            "bm",
            "ga",
            "gi",
            "mr",
            "ns",
            "ss",
            "sa",
            "scroll_harm",
            "scroll_greaterheal",
            "scroll_lightning",
            "scroll_energybolt",
            "scroll_explosion",
            "scroll_flamestrike",
        ],
        buys: &[K::Reagent, K::Scroll, K::Gem],
        buys_ids: &[],
        robe: 0x1e1a26ff,
        chatter: &[
            "The dead sleep lightly here. Tread softly, and speak softer.",
            "Every candle on these graves I light myself. Someone must.",
            "Nightshade grows best on old graves. Ask me not how I know.",
            "This chapel was built to keep something in. I keep it in still.",
            "Thou hast a living smell about thee. How very refreshing.",
            "The mere keeps its own counsel. So do I.",
            "I was old when the town's first stones were laid. Or so it feels.",
            "Sit with the dead a while. They are better company than most.",
            "Hark. Didst thou hear that? No? Good. Neither did I.",
            "Mind the third grave from the yew. It does not care for visitors.",
        ],
    },
    VendorDef {
        title: "of Gloamhold",
        names: &[
            "Goodman Pell",
            "Mother Hask",
            "Little Wem",
            "Sister Orla",
            "Old Tobin",
            "Mistress Quell",
            "Brother Anselm",
            "Cousin Fenn",
            "Aunt Mott",
            "Young Ebb",
        ],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x4a3a4aff,
        chatter: &[
            "Thou art expected. Thou wert always expected.",
            "We do not eat here. We have no need. Wouldst thou like some soup?",
            "The well is not for water.",
            "Count the towers. Now count them again. Dost thou see?",
            "The trees lean a little closer every night. We are so grateful to them.",
            "There is no cellar. Do not go down to the cellar.",
            "Smile. It helps.",
            "I have always lived here. Since Tuesday.",
            "Hast thou seen my face? I put it down somewhere.",
            "We were seven. Then we were nine. Now we are seven again.",
            "Thy shadow is very handsome. Might we keep it?",
            "Do not mind the singing at night. It is only the walls.",
            "No birds come here. Birds are wise.",
            "Stay for supper. Stay for always.",
            "The elves will not come up this road. We wave to them anyway.",
            "We are all cousins here. All of us. Even thee, soon.",
            "What day is it outside? No, do not tell me. It does not matter.",
            "Hush. The castellan is listening. The castellan is always listening.",
        ],
    },
    VendorDef {
        title: "the Castellan of Gloamhold",
        names: &["Lord Ashby Vane", "Lord Edric Vane", "Lord Silas Crane"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x1a1218ff,
        chatter: &[
            "Welcome to Gloamhold. Thy room is ready. It has been ready a long while.",
            "We are simple folk here. We want only what thou hast.",
            "The road brought thee. The road brings everyone, in the end.",
            "Thou mayest leave whenever thou wishest. Few wish it.",
            "My guests never complain. Not once. Not ever.",
            "Do sit. The chair remembers thee. Chairs here have long memories.",
            "We keep the candles lit by day. The night has its own arrangements.",
        ],
    },
    VendorDef {
        title: "",
        names: &[
            "Rao Jodha",
            "Rana Kumbha",
            "Rao Maldev",
            "Rana Hammir",
            "Rani Durgavati",
            "Rani Karnavati",
        ],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x2a5a3aff,
        chatter: &[
            "From these walls one sees three days' ride in every direction. Nothing comes unseen.",
            "My fathers held this hill against the Sultan's elephants. The gates still wear the spikes.",
            "The road turns back on itself at every gate. An elephant cannot charge round a corner.",
            "The monsoon fills the tanks, and the fort drinks all year. Water is the true wall.",
            "Suryagarh's Raja calls me cousin when he wants soldiers, and rebel when he wants taxes.",
            "In the hot months the court goes down to the lake palace. The water keeps it cool.",
            "Peacocks on the battlements mean rain. Peacocks in the kitchen mean a careless cook.",
            "Sit. Thou hast climbed far. Bring our guest water, and something sweet.",
        ],
    },
    // the monks of Greyveil Abbey (`world/monastery.rs`): grey shrouds, few
    // words, and those strange
    VendorDef {
        title: "of Greyveil",
        names: &[
            "Brother Anselm",
            "Brother Ivo",
            "Brother Corvin",
            "Brother Hesk",
            "Sister Maud",
            "Sister Oriel",
            "Brother Tobiah",
            "Sister Ysolde",
        ],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x8a8478ff,
        chatter: &[
            "The bell rang at midnight. No one rang it.",
            "We do not speak of the eighth hour. Thou hast not heard of it. Good.",
            "Every stair in the abbey has one step more going down than coming up.",
            "The mountain is listening. Speak softly, and only of small things.",
            "The candle on the altar has burned three hundred years. It is the same candle.",
            "Thou art expected. Thou wert always expected.",
            "The first abbot walked into the rock and did not come out. We keep his chair.",
            "There is a door under the church we do not open. It is opened from the other side.",
            "The vines remember every hand that tended them. Some hands they remember fondly.",
            "Silence is a language. Thou art speaking it badly.",
            "What thou seekest is not here. What seeks thee is.",
            "The stars over the cloister are not the stars over the town. Count them.",
            "We wear the grey so the dead will think us their own, and pass us by.",
            "Drink of the wine and thou wilt dream of us. Everyone does.",
        ],
    },
    // the brothers who have been at the barrels
    VendorDef {
        title: "of Greyveil",
        names: &["Brother Barnabas", "Brother Fulk", "Brother Oswin", "Brother Dunstan"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x8a7e70ff,
        chatter: &[
            "*hic* The vow of silence... is... *hic* ...overrated.",
            "I have seen God and He is a very large cheese. A very holy cheese.",
            "Shh! Shh. The barrels are sleeping. Do not wake the barrels.",
            "Thou hast two heads. Both of them are lovely. *hic*",
            "The abbot says one cup. I had one cup. Seven times.",
            "I am not drunk. I am... contemplating... horizontally.",
            "The mountain moved! No. That was me. I moved.",
            "Sing with me! 'O the grape, the grape, the holy holy grape...' Thou knowest it!",
            "Every saint was a sinner once. I am getting a head start. *hic*",
            "Where is my sandal? This is a goat. Why is there a goat?",
            "Brother Anselm says the bell rings itself. Nonsense. It is the bats. *hic*",
            "I love thee. I love everyone. I love that wall.",
            "Tell the abbot I was praying. Very... very deeply... praying.",
        ],
    },
    // the cellarer, who keeps the wine and sells it
    VendorDef {
        title: "the cellarer",
        names: &["Brother Ambrose", "Sister Gisla", "Brother Petronus"],
        sells: &["wine", "bread"],
        buys: &[],
        buys_ids: &[],
        robe: 0x6a5a4aff,
        chatter: &[
            "The Greyveil red. Grown on the mountain's knees, pressed under the full moon.",
            "One bottle for the road. Two for the night. Three, and thou wilt see the bell-ringer.",
            "The barrels in the deep cellar are older than the abbey. We do not ask who filled them.",
            "Taste it slowly. It tastes of the mountain, and of something under the mountain.",
            "The brothers say it is the vintage of the long silence. It is the year I lost the key.",
        ],
    },
    // the minstrel by the hearth, who plays, and gives verses of their own
    VendorDef {
        title: "the minstrel",
        names: &["Wat", "Linnet", "Corwen", "Merry Tam", "Isolde", "Fennick"],
        sells: &[],
        buys: &[],
        buys_ids: &[],
        robe: 0x2e5048ff,
        chatter: &[
            "A verse, friend? I have one for every road, and two for the bad ones.",
            "Mind the lute. It has been to Dolgrim and back, which is more than most.",
            "Every tale in this land ends in a grave. I only rhyme them.",
            "Sit. The fire is warm and the dead are not invited.",
            "I learnt my trade on the ghat road, where they pay in dust and good advice.",
        ],
    },
    VendorDef {
        title: "the bone-peddler",
        names: &["Mother Hesk", "Old Sallow", "Crooked Ennis", "Widow Marrow"],
        sells: &["gravedust", "banelure", "bm", "ns", "curepotion"],
        buys: &[K::Gem],
        buys_ids: &["banetrophy", "ivory"],
        robe: 0x2a2420ff,
        chatter: &[
            "Dust from a hanged man's grave, dearie. The dead won't smell thee through it.",
            "I walk the roads at night because no one asks me why.",
            "That thing that killed thee? Burn this, and it will come to thee. Whether thou wantest it to is thy affair.",
            "Bring me the skull of thy bane. I have a use for it. Several.",
            "Gems, I buy. Where thou got them is no affair of mine.",
            "Tusks? Lay them here, dearie. The great grey ghosts never come this far north.",
            "Off the road before dawn, me. The light is bad for business.",
        ],
    },
    // the mahout of Suryagarh, in the Raja's elephant yard
    VendorDef {
        title: "the mahout",
        names: &["Raghu", "Bhim", "Kesar", "Ganpat"],
        sells: &["elephant"],
        buys: &[],
        buys_ids: &[],
        robe: 0xe0d8c8ff,
        chatter: &[
            "Sit on his neck, knees behind his ears. He will feel thee steer.",
            "A tusker in the Raja's red does not fear the tiger. The tiger knows it.",
            "Leave the wild herds be. A cow with a calf has killed better men than thee.",
            "He will walk through a blow that throws a horseman. He will not walk through a river of fire.",
            "Thy horse? The Raja's stables will take it in part payment.",
            "Lost him? I will send the boy. Elephants do not wander far from their supper.",
        ],
    },
    // the powder-master of the arsenal, at the Powder Yard in Velaquara
    VendorDef {
        title: "the powder-master",
        names: &["Ignatz", "Osvaldo", "Brannoc", "Halvard"],
        sells: &["explopotion", "powderkeg", "torch"],
        buys: &[],
        buys_ids: &["sa"],
        robe: 0x3a2a20ff,
        chatter: &[
            "Light it and walk. Do not run. Running men trip.",
            "Brick goes in pieces. Timber goes in splinters. Stone goes in thy teeth, if thou standest close.",
            "Count the fuse, not thy prayers. Four, three, two, and gone.",
            "I had eyebrows once. Fine ones.",
            "The bottles are for the glass-men's guild. They pay me to break them. Do not ask.",
            "Never stand a keg beside a keg. One wakes the other.",
            "Sulphur ash, I buy. Bring me all the sulphur ash in the world.",
            "The sea took the Ward. The powder will take what is left, one day.",
        ],
    },
    // the engine-master of the arsenal, at the Proving Ground in Velaquara
    VendorDef {
        title: "the engine-master",
        names: &["Cassius", "Thaddeus", "Mirela", "Augustin"],
        sells: &["phaeton", "traction"],
        buys: &[],
        buys_ids: &[],
        robe: 0x2a3428ff,
        chatter: &[
            "Take one round the course. Steer where thou wouldst go; she will get there, in her own time.",
            "The oiled setts are for learning how she slides. Learn it there, not on the Grand Canal.",
            "Over the kicker at full steam and thou wilt clear the canal. At half steam thou wilt not.",
            "The hauler will not jump. The hauler does not need to jump. The hauler goes through.",
            "Mind the boiler. Knock her about enough and she lets go, and thee with her.",
            "Blow the whistle at the folk in the road. Most of them move.",
            "A hundred years of horses, and now this. The horses are glad of it.",
            "Fish her out of the canal? Aye, for a price. The lads hate the canal.",
        ],
    },
    // the witches of the woods; what they say is their own (`game/witches.rs`)
    VendorDef {
        title: "the witch",
        names: &["Baba Kostra", "Mother Sedge"],
        sells: &["ns", "mr", "sa", "bm", "gravedust", "curepotion", "nightsight"],
        buys: &[K::Gem, K::Reagent],
        buys_ids: &["ivory"],
        robe: 0x3c3048ff,
        chatter: &[
            "Something is about to boil over. It is either the pot or the weather.",
            "Thou hast stood on a toadstool. Somebody lived there.",
            "The cat has heard of thee.",
        ],
    },
    // the alchemists; what they teach, and what they ask for, is in
    // `game/alchemy.rs`
    VendorDef {
        title: "the alchemist",
        names: &["Perenelle", "Balthazar Quill", "Ottoline"],
        sells: &[
            "mortar",
            "herbs",
            "ga",
            "gi",
            "mr",
            "ns",
            "bm",
            "bp",
            "ss",
            "sa",
            "healpotion",
            "curepotion",
            "manapotion",
            "nightsight",
        ],
        buys: &[K::Reagent],
        buys_ids: &[
            "herbs",
            "healpotion",
            "curepotion",
            "manapotion",
            "nightsight",
            "poisonpotion",
            "explopotion",
            "greaterheal",
            "strength",
            "swiftness",
            "stoneskin",
            "unseen",
            "silvertongue",
            "foresight",
            "moonpetal",
            "emberspice",
        ],
        robe: 0x3c5c54ff,
        chatter: &[
            "Do not sniff that one. Nor that one.",
            "Grind it finer. No; finer. When thine arm hurts, begin counting.",
            "It is not the colour that matters. It is what it does to the spoon.",
            "If it goes green, stand back. If it goes quiet, run.",
            "I had eyebrows, once. One gets used to it.",
        ],
    },
];

/// The southern cities' own people: their names by trade (none: the trade's
/// usual names), titles where they differ, and what they talk about.
/// The people of Shabwa, the desert's stone city: names, a title and their
/// own talk, by trade (empty for those it has none of).
pub fn desert_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_SMITH => (
            &["Ma'dikarib", "Hashid", "Yasir"],
            "the bladesmith",
            &[
                "A jambiya's horn hilt, a blade curved like the new moon. I make nothing else as well.",
                "Steel off the caravans, worked in the cool of the morning.",
                "The heat at noon? I shut the forge and sleep, like a sensible man.",
            ],
        ),
        V_MAGE => (
            &["Ilsharah the Astrologer", "Bilqis", "Watar"],
            "the star-reader",
            &[
                "The desert sky hides nothing. Read it with me, for a price.",
                "The old kings of Saba wrote their spells in stone. I write mine on scrolls.",
                "Frankincense on the coals opens the mind. Or so the buyers believe.",
            ],
        ),
        V_PROV => (
            &["Zayd", "Arwa", "Nashwan"],
            "the merchant",
            &[
                "Dates, water skins, rope, incense. Everything the road takes from thee.",
                "Fill thy skins twice. The sand drinks the first.",
                "The caravans bring cloth from the north and take our frankincense away.",
            ],
        ),
        V_HEALER => (
            &["Shams", "Hakim Yahya", "Salma"],
            "the healer",
            &[
                "Myrrh for the wound, honey for the throat, shade for the head.",
                "Thou art burnt. Everyone who walks in at noon is burnt.",
                "Rest a while in the mafraj upstairs. The wind blows cool there.",
            ],
        ),
        V_BANKER => (
            &["Abkarib", "Hawfi'athat"],
            "the moneychanger",
            &[
                "Silver of Suryagarh, gold of the north: I weigh it all the same.",
                "Thy box is safer in my tower than in any tent in the sand.",
                "Count it again if thou wilt. The scales do not lie.",
            ],
        ),
        V_GUARD => (
            &["Wahb", "Kahlan", "Murthid", "Sa'd"],
            "of the Qayl's guard",
            &[
                "Keep to the city at night. The jackals come close to the walls.",
                "Nothing from the sand comes past these gates.",
                "Mind the scorpions in the stones outside. Look before thou sittest.",
            ],
        ),
        V_FOLK => (
            &[
                "Yada'il", "Karib", "Sumayya", "Nashwan", "Arwa", "Hamdan", "Lamis", "Awsan",
                "Qatban", "Raydan", "Ghalib", "Hind",
            ],
            "",
            &[
                "My grandfather's grandfather built our tower. Each of us added a storey.",
                "The water is sweet in the cistern this year. God be thanked.",
                "Hast thou seen the oasis? Palms and grass and water, a morning's walk east.",
                "The windows' coloured glass? Alabaster once, in the old days. Glass now.",
                "We whitewash the windows every spring. The sand wears it grey.",
                "Up in the mafraj the afternoon goes slowly, and that is how we like it.",
            ],
        ),
        V_BARKEEP => (
            &["Ghamdan", "Rayhana"],
            "the caravanserai-keeper",
            &[
                "Coffee, bread, a bed upstairs and a place for thy beast. Sit.",
                "The caravans sleep here and leave before dawn, while the sand is cool.",
                "Three storeys of rooms, and the roof for the hot nights.",
            ],
        ),
        V_RAJA => (
            &["Sumhu'ali", "Yada'ab", "Karib'il"],
            "the Qayl of Shabwa",
            &[
                "Be welcome in Shabwa. Its towers have stood since before the sand came.",
                "My tower is the tallest in the city, as my grandfather's was before me.",
                "The incense road runs through my gates. Whoever keeps it safe I will reward.",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

/// The folk of the Roman Empire (`world/empires.rs`): their names, their
/// trade's title and what they say; empty where none of that trade is.
pub fn roman_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_SMITH => (
            &["Vulcanius", "Tertius", "Brocchus"],
            "the faber",
            &[
                "A gladius from my forge has gone to every frontier of the Empire.",
                "Spanish iron, quenched in the Tiber. Feel the edge.",
                "The legion's armourers buy from me. So should thou.",
            ],
        ),
        V_MAGE => (
            &["Aulus the Augur", "Sibylla", "Nigidius"],
            "the augur",
            &[
                "The birds flew west at dawn. An omen. Of what, buy a scroll and see.",
                "The gods speak in thunder and in entrails. I translate, for a fee.",
                "The Sibyl's books are locked in the temple. Mine are for sale.",
            ],
        ),
        V_PROV => (
            &["Mercurius", "Felicula", "Vibius"],
            "the mercator",
            &[
                "Oil, wine, garum, bread. Everything the road eats.",
                "The ships from Egypt bring the grain. Rome would starve without them.",
                "Fixed prices, citizen. This is not a barbarian bazaar.",
            ],
        ),
        V_HEALER => (
            &["Flamen Lucius", "Vestalia", "Galenus"],
            "the priest of Jupiter",
            &[
                "Jupiter Best and Greatest watches over Rome. And over thee, it seems.",
                "Leave an offering at the altar. The god remembers.",
                "Asclepius heals the body; Jupiter keeps the city. I serve them both.",
            ],
        ),
        V_BANKER => (
            &["Crassus", "Lucilla", "Atticus"],
            "the argentarius",
            &[
                "Thy coin is safe in the Basilica. Safer than in the Treasury, some say.",
                "Denarii, aurei, sestertii. I change them all, and keep the difference.",
                "Usury? No. A small consideration for my trouble.",
            ],
        ),
        V_GUARD => (
            &["Marcus", "Titus", "Decimus", "Gnaeus", "Lucius", "Quintus"],
            "of the legion",
            &[
                "Keep moving, citizen. The road is for the legions first.",
                "Barbarians under the Alps again. We'll see them off.",
                "Twenty-five years under the eagle, and then a plot of land. That's the bargain.",
                "The games are on soon. Lions, they say, and a sea battle.",
            ],
        ),
        V_FOLK => (
            &[
                "Gaius", "Lucius", "Marcus", "Julia", "Livia", "Cornelia", "Quintus", "Tullia",
                "Publius", "Claudia", "Sextus", "Aemilia",
            ],
            "",
            &[
                "Bread and circuses, friend. Today it's the circus.",
                "My insula's four storeys high. I live at the top, with the pigeons.",
                "The water's fresh from the hills, all the way on the aqueduct's arches.",
                "Hast thou been to the baths? Hot, warm, cold, and all the gossip of Rome.",
                "All roads lead here. That's what we tell the provinces, anyway.",
                "The Emperor feasts tonight. We get the smell of it.",
            ],
        ),
        V_BARKEEP => (
            &["Caupo Fabius", "Rufina"],
            "the caupo",
            &[
                "Wine, watered or not. Bread, olives, a bed upstairs. Sit.",
                "The best Falernian in the city, or the worst. Depends on the price.",
                "Dice in the back room. Don't tell the aediles.",
            ],
        ),
        V_RAJA => (
            &["Aurelius Severus", "Valerius Maximus", "Flavius Constans"],
            "Imperator of Rome",
            &[
                "Rome has stood a thousand years. It will stand a thousand more.",
                "The barbarians press on the frontier. Rome rewards those who hold it.",
                "Kneel or don't. Thou art a guest, and Rome is generous to guests.",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

/// The folk of the Chinese Empire (`world/empires.rs`).
pub fn chinese_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_SMITH => (
            &["Ou Ye", "Gan Jiang", "Mo Ye"],
            "the swordsmith",
            &[
                "A jian is folded a hundred times. Then once more, for luck.",
                "The Wall's garrison buys my blades by the cartload.",
                "Iron from the hills, fire from the bellows, patience from the gods.",
            ],
        ),
        V_MAGE => (
            &["Master Zhang", "Lan the Diviner", "Hermit Ge"],
            "the Taoist sage",
            &[
                "The Way that can be spoken is not the eternal Way. The scrolls can be bought, though.",
                "I read the yarrow stalks. They say thou art travelling. Wise stalks.",
                "Heaven and earth are not kind. A good spell helps.",
            ],
        ),
        V_PROV => (
            &["Merchant Wang", "Madam Liu", "Old Sun"],
            "the silk merchant",
            &[
                "Silk, tea, rice, lamp oil. The caravans carry it west to the ends of the earth.",
                "Feel this silk. Like water. Like moonlight.",
                "The price is the price. The tea is free.",
            ],
        ),
        V_HEALER => (
            &["Abbot Xuan", "Brother Hui", "Sister Jing"],
            "of the temple",
            &[
                "Peace, traveller. The Buddha turns no one from the door.",
                "Burn a stick of incense. It costs nothing but a moment.",
                "The pagoda keeps the sutras the pilgrims brought from the west.",
            ],
        ),
        V_BANKER => (
            &["Treasurer Qian", "Madam Bao"],
            "the money-changer",
            &[
                "Strings of cash, silver by weight, gold for the great. I hold it all.",
                "Thy box is kept behind three locks and an honest man. Two of those are true.",
                "Paper money? Perhaps one day. Today, coin.",
            ],
        ),
        V_GUARD => (
            &["Zhao", "Wei", "Li", "Chen", "Huang", "Zhou"],
            "of the Imperial Guard",
            &[
                "The Wall holds. The nomads ride up, look at it, and ride away.",
                "The curfew drum sounds at dusk. Be indoors, or be quick.",
                "Ten thousand li of Wall, and I stand on this bit of it.",
                "Bandits in the southern hills. Mind thy purse on the road.",
            ],
        ),
        V_FOLK => (
            &[
                "Wei Lin", "Zhang Hua", "Li Mei", "Chen Bo", "Wang Fang", "Liu Ying", "Sun Li",
                "Zhou Ming", "Xu Lan", "Ma Jun", "Lin Xue", "Gao Peng",
            ],
            "",
            &[
                "The plum blossom is out. Spring is coming, whatever the wind says.",
                "My grandmother says the Wall was built by giants. My grandfather says by us.",
                "Hast thou climbed the pagoda? Seven storeys, and the whole city below.",
                "The lanterns are lit for the festival. Thou shouldst stay and see.",
                "Tea first. Business after.",
                "The Son of Heaven sits in the north of the city, as the Pole Star sits in the north of the sky.",
            ],
        ),
        V_BARKEEP => (
            &["Teamaster Hu", "Auntie Feng"],
            "of the tea house",
            &[
                "Green tea, red tea, rice wine. A storyteller every evening.",
                "Sit. The kettle is always on.",
                "Mahjong in the back. Bring thy own luck.",
            ],
        ),
        V_RAJA => (
            &["Zhaowen", "Jingde", "Xuanming"],
            "the Son of Heaven",
            &[
                "Heaven's mandate is upon this house. Kneel, traveller, or thou mayst stand.",
                "The Wall is long, and the steppe is wide. Those who keep it are remembered.",
                "Thou comest from the far west, they say. Tell me of it.",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

/// The folk of Velaquara (`world/vela.rs`): the city of a thousand canals.
pub fn vela_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_SMITH => (
            &["Tiago Ferro", "Iracema", "Bento of the Anvil"],
            "the smith",
            &[
                "Salt eats iron here. My blades are oiled twice a day, and so should thine be.",
                "The watch carries my cutlasses. Light, for the heat; sharp, for the Ward.",
                "Hear the hammer over the canal? That is the city's heartbeat, friend.",
            ],
        ),
        V_MAGE => (
            &["Mother Ybá", "Ceci the Seer", "Old Anhangá"],
            "the conjurer",
            &[
                "The tides keep their own almanac. I read it, and I sell what it says.",
                "Moonlight on the canals is good for scrying. Sunlight is good for nothing but fever.",
                "Something stirs under the Sunken Ward. The scrolls do not say what. Buy one and look.",
            ],
        ),
        V_PROV => (
            &["Dona Graça", "Joaquim", "Potira"],
            "the chandler",
            &[
                "Mangoes, cassava, dried fish, rope, oil for thy lamp. The city eats and the city burns.",
                "Everything comes by boat, and everything costs the boatman's cut.",
                "Bread goes green in a day in this heat. Buy it in the morning.",
            ],
        ),
        V_HEALER => (
            &["Sister Jaci", "Brother Inácio", "Mãe Iara"],
            "of the Tide Temple",
            &[
                "The fevers come up the canals with the evening mist. Drink nothing from them.",
                "The tide gives and the tide takes. We tend what it leaves us.",
                "We bury the drowned of the Ward at the turn of the tide, so the sea will not ask for them again.",
            ],
        ),
        V_BANKER => (
            &["Senhor Avelar", "Dona Leonor", "Prudêncio"],
            "the moneychanger",
            &[
                "Gold, pearls, letters of credit on any port. The counting-house never floods. We made sure.",
                "Half the city owes the other half. I keep the books of both.",
                "Interest? In Velaquara everything gathers interest. Moss, debt, rumour.",
            ],
        ),
        V_GUARD => (
            &["Ubirajara", "Sergeant Coelho", "Moacir", "Rui", "Tupã", "Lourenço"],
            "of the City Watch",
            &[
                "Keep off the Sunken Ward after dark. We don't go in, and we don't fish anyone out.",
                "The bridges are ours. The canals are the boatmen's. The Ward is the sea's.",
                "Pickpockets in the Saltmarket, cutthroats in the Ward, and the heat everywhere.",
                "Carnival's in a month. Then we sleep in shifts.",
            ],
        ),
        V_FOLK => (
            &[
                "Ana", "Caetano", "Jurema", "Raimundo", "Iara", "Benedita", "Cauã", "Luzia", "Moema",
                "Isadora", "Tibério", "Araci", "Zé", "Rosário", "Inês", "Bartolomeu",
            ],
            "",
            &[
                "Hot today. Hot yesterday. Hot tomorrow, they say.",
                "My flat's on the sixth floor of the Hives. I see the sea, and the sea sees me.",
                "The parrots in the Garden know more swear words than the dockers.",
                "Take a boat down the Grand Canal at sunset. Then tell me thou'lt ever leave.",
                "My grandmother lived in the Ward before the water came. She still won't speak of that night.",
                "At night, by the Sunken Ward, the lamps burn green. My cousin says it's marsh-gas.",
                "The Governor dines under his dome while the Hives drink rainwater from the roofs.",
                "The rains come every afternoon at four. Thou canst set thy clock by them.",
                "A capybara ate my hat in the Garden. It did not even look sorry.",
                "Watch thy purse on the bridges. Watch thy feet on the quays. Watch the water in the Ward.",
                "They say a moongate stands in the Ward, among the drowned houses. Who would go through it?",
                "Velaquara never sleeps. It only dozes, between the bells.",
            ],
        ),
        V_BARKEEP => (
            &["Zé Bigode", "Dona Florinda", "Malaquias"],
            "the taverner",
            &[
                "Cane spirit, coconut, lime. Sit down before thou fallest down.",
                "The rooms are upstairs. The fan works when the boy remembers to pull it.",
                "Musicians every night till the bells. Thou'lt not sleep, but thou'lt not mind.",
            ],
        ),
        V_RAJA => (
            &["Governor Sá de Velaquara", "Governor Albuquerque", "the Lady Governor Amaraci"],
            "Governor of Velaquara",
            &[
                "Velaquara was built on stilts and stubbornness. It stands on both still.",
                "The sea took the Ward. It will not have another stone of my city.",
                "Thou art welcome in Velaquara, stranger. Mind the canals: they are deeper than they look.",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

/// The folk of Hrimland (`world/norse.rs`), north of the North.
pub fn norse_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_SMITH => (
            &["Ketil", "Brand", "Asvor"],
            "the smith",
            &[
                "Bog iron, birch coal, and patience. The sword is the easy part.",
                "An axe is the better friend. It will build thee a house, and then defend it.",
                "Rivets. A ship is planks that rivets have talked into agreeing.",
            ],
        ),
        V_MAGE => (
            &["Heid", "Groa", "Thorbjorg"],
            "the seeress",
            &[
                "I ask the dead, and the dead answer. They have so little else to do.",
                "Buy a scroll, or have the bones cast. The scroll is kinder.",
                "It turned over in its sleep last winter. The whole ice sang. Nobody speaks of it.",
            ],
        ),
        V_PROV => (
            &["Ulf Fish-Nose", "Ragna", "Halla"],
            "the trader",
            &[
                "Stockfish, tallow, rope, wool. If thou canst not eat it, thou canst wear it.",
                "Everything here came over the water, but the weather. The weather is our own.",
                "The fish will keep for seven years. By then thou'lt be hungry enough.",
            ],
        ),
        V_HEALER => (
            &["Eir", "Gudrun", "Solveig"],
            "the healer",
            &[
                "Leeks for a belly wound. If thou smellest leeks after, do not buy a new coat.",
                "Go and sit in the hot spring. Then come back, and tell me it still hurts.",
                "Frost takes the toes first. It is polite, for a while.",
            ],
        ),
        V_BANKER => (
            &["Snorri", "Aud the Deep-Minded", "Grim Silver-Scale"],
            "the hoard-keeper",
            &[
                "Silver by weight. I do not care whose face was on it.",
                "We used to bury it. Then nobody could remember where. So: a bank.",
                "Thy hoard is safe. A cousin of mine sits on it.",
            ],
        ),
        V_GUARD => (
            &["Hrolf", "Sigurd", "Tora", "Orm", "Bersi", "Ylva"],
            "of the jarl's household",
            &[
                "Hang no blade within the hall. The jarl's rule, and his father's.",
                "Wolves in the pines, trolls in the passes. The fence is not for show.",
                "Quiet watch. I like a quiet watch. My father died of an interesting one.",
                "If one comes to the gate by night, and will not say his name, we do not open.",
            ],
        ),
        V_FOLK => (
            &[
                "Astrid", "Leif", "Ingrid", "Bjorn", "Freydis", "Harald", "Signy", "Knut", "Thora",
                "Gunnar", "Yrsa", "Eyvind", "Hild", "Svein", "Ragnhild", "Torvald",
            ],
            "",
            &[
                "Winter is long. The other one, I mean. This is the short winter.",
                "When the lights are green, it is only the sky. When they are red, stay in.",
                "My brother rowed to Miklagard and back. He will tell thee. He tells everyone.",
                "The mead's in the jarl's hall. So is the jarl, so wipe thy boots.",
                "Go and sit in the springs above the town. Mind the reindeer: they think it theirs.",
                "The ship on the stocks has no name yet. It is bad luck to ask. Thou hast asked.",
                "We bury our captains in their ships. Most stay in them.",
                "That stone by the hall is for the old jarl. He spelled his own name wrong on it.",
                "Two ravens sat on the hall this morning. One flew, one stayed. Make of it what thou wilt.",
                "South? That is where the weather goes when we have finished with it.",
            ],
        ),
        V_BARKEEP => (
            &["Gyda", "Olaf Half-Barrel", "Bergthora"],
            "the alewife",
            &[
                "Ale, or stronger ale. The first is for breakfast.",
                "Leave thy axe at the door. Thou'lt find it again; it has thy tooth-marks on it.",
                "The bench by the fire is taken. It has been taken since my grandfather's day.",
            ],
        ),
        V_MINSTREL => (
            &["Egil", "Bragi", "Kormak"],
            "the skald",
            &[
                "I have one hundred and forty verses on the old jarl. The jarl asks for forty.",
                "A king gave me a ring for a poem once, and my head for another. I had to give back the ring.",
                "Say 'whale-road' for the sea, and they fill thy cup. It is not hard work.",
            ],
        ),
        V_RAJA => (
            &["Jarl Hakon", "Jarl Eirik", "the Lady Jarl Sigrid"],
            "of Hrafnvik",
            &[
                "Sit. Drink. Then tell me what the South wants of us this time.",
                "My father held this fjord with three ships. I hold it with four, and worse weather.",
                "The dead in the mounds were quiet in his day. That is all I'll say before the young ones.",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

pub fn south_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_SMITH => (
            &["Ramesh", "Bhola", "Kamla", "Arjun"],
            "the lohar",
            &[
                "Steel from the hills, tempered in the river. None finer.",
                "Watered blades, traveller. They sing when they cut.",
                "The heat? This forge is cooler than the noonday street.",
            ],
        ),
        V_MAGE => (
            &["Pandit Shastri", "Meera", "Govind"],
            "the jyotishi",
            &[
                "The stars stand well for thee. Or ill. Buy a scroll and see.",
                "Every word of power was a prayer once.",
                "Mind the monsoon. Wet reagents fizzle.",
            ],
        ),
        V_PROV => (
            &["Lalit", "Sunita", "Mohan", "Asha"],
            "the bania",
            &[
                "Rice, oil, rope, lanterns: all that a journey eats.",
                "Fixed price, and a good one. Ask anyone.",
                "Take water, friend. The jungle roads are long.",
            ],
        ),
        V_HEALER => (
            &["Acharya Dev", "Savitri", "Pujari Hari"],
            "the priest",
            &[
                "Peace be on thee. The temple turns no one away.",
                "Ring the bell as thou enterest, so the gods know thee.",
                "Even the dead may return, if they find their way here.",
            ],
        ),
        V_BANKER => (
            &["Seth Jamnadas", "Rukmini", "Seth Kishan"],
            "the sahukar",
            &[
                "Gold kept here is kept as in a king's vault.",
                "My books balance to the last cowrie.",
                "Thy box is safe with me, from Suryagarh to the sea.",
            ],
        ),
        V_BARKEEP => (
            &["Gopal", "Parvati", "Bhim"],
            "the sarai-keeper",
            &[
                "Sit, sit! Tea, bread, a bed upstairs. The roads can wait.",
                "The caravan men say the rains will be early this year.",
                "Mind the monkeys on the roof. They steal the chapatis.",
            ],
        ),
        V_LIBRARIAN => (
            &["Pandit Vyas", "Gargi", "Kalidas"],
            "the keeper of books",
            &[
                "Palm-leaf and birch-bark, copied a hundred times.",
                "Bring me any scroll thou findest. Any at all.",
                "Read slowly. The old poets hid their meaning in the metre.",
            ],
        ),
        V_GUARD => (
            &["Rao", "Bhairav", "Prithvi", "Madho", "Ajit", "Hamir"],
            "the sipahi",
            &[
                "All quiet within the walls.",
                "Keep to the road. Tigers hunt the jungle at dusk.",
                "Move along, traveller.",
                "The rains will turn these streets to rivers soon.",
            ],
        ),
        V_FOLK => (
            &[
                "Ravi", "Lakshmi", "Kiran", "Devi", "Anand", "Uma", "Sanjay", "Gita", "Manoj",
                "Radha",
            ],
            "",
            &[
                "Namaste!",
                "Hot today. Hotter tomorrow.",
                "Have you seen the tank by moonlight? Like silver.",
                "The temple bells woke me again. A blessing, I suppose.",
                "My cousin went north over the mountains. He says it is cold. Cold!",
                "Mangoes! The mangoes are in!",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

/// The dwarves of Karak Dhum, the hold in the eastern range: for each trade,
/// their names, title and talk (empty for a kind with none of its own there).
/// The star-folk of Asterhal, in the Ethereal Void (`world/astral.rs`):
/// their names, what they are called, and what they say.
pub fn star_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_MAGE => (
            &["Ithrel", "Saelune", "Orvane"],
            "the starwright",
            &[
                "Every spell thou knowest was a star's name once. We still remember some.",
                "Reagents gathered where the light falls slowest. They keep.",
                "Read the scroll aloud, and the sky will listen.",
            ],
        ),
        V_HEALER => (
            &["Aelis", "Venn", "Sorrowmere"],
            "the lightmender",
            &[
                "Out here a wound bleeds starlight. I can close it.",
                "Should the dark take thee, the ankh at the crossroads will give thee back.",
                "Rest a while. Time runs slow in Asterhal.",
            ],
        ),
        V_PROV => (
            &["Quill", "Thessaly", "Moth"],
            "the outfitter",
            &[
                "Lamp oil from the land below: it burns, out here, like nowhere else.",
                "Rope for the starways. Do not look down.",
                "We trade with all who come through the gate. Few do.",
            ],
        ),
        V_BARKEEP => (
            &["Hollin", "Mira of the Lamps"],
            "the innkeeper",
            &[
                "Wine of the pale vines. It tastes of nothing, and then of everything.",
                "There is no night here, nor day. Sleep when thou art tired.",
                "Sit. Tell me of the land below. Is it true thy sky is blue?",
            ],
        ),
        V_GUARD => (
            &["Warden"],
            "",
            &[
                "Pass in peace, landwalker.",
                "Nothing crosses the gulf to Asterhal but by the gate. We watch the gate.",
                "Mind the edge. The fall is very long.",
            ],
        ),
        V_FOLK => (
            &[
                "Ilen", "Sarith", "Vael", "Corrin", "Lyse", "Taurin", "Elowen",
            ],
            "",
            &[
                "Thou art from below? Thy shadow falls so strangely.",
                "We came here when the stars were young. Or they came to us.",
                "The orrery turns by itself. No one remembers who wound it.",
                "Listen. That is the sound the stars make, between the words.",
                "The wraiths keep to their isles. They fear the lamps.",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

pub fn dwarf_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_SMITH => (
            &["Thorgrim", "Bruna", "Sindri Hammerhand", "Halli Anvilson"],
            "the forgemaster",
            &[
                "Dwarf steel. It will outlast thine arm, and thy grandson's arm.",
                "Hear that? Forty hammers and not one out of time.",
                "Mine thine own ore if thou wilt. The great forge is free to any who keep it hot.",
            ],
        ),
        V_MAGE => (
            &["Runa", "Odvar Runecutter", "Skeggi"],
            "the runecaster",
            &[
                "Our magic is cut in stone, not mumbled into the wind.",
                "A rune is a word that does not forget itself.",
                "Buy a scroll if thou must. Thy kind never learnt to carve.",
            ],
        ),
        V_PROV => (
            &["Gudrik", "Hilde", "Orri Sackhauler", "Asta"],
            "the outfitter",
            &[
                "Rope, lanterns, picks, provisions. All that a delving needs.",
                "Thou'lt want a lantern. The deeps are darker than thy darkest night.",
                "Mushroom bread keeps a month. Tastes of it too.",
            ],
        ),
        V_HEALER => (
            &["Ingrid", "Old Fjalar", "Sigrun"],
            "the stone-priest",
            &[
                "The mountain mends what it can. I mend the rest.",
                "Rest a while. Even granite needs a quiet age now and then.",
                "Thou art not the first to stagger in from the passes.",
            ],
        ),
        V_BANKER => (
            &["Nali Goldcount", "Ragna", "Fror"],
            "the vault-warden",
            &[
                "Our vaults are cut thirty fathoms into the rock. Thy gold sleeps soundly.",
                "Every coin weighed, every coin counted, every coin remembered.",
                "Thy box is safe here as in any vault from the sea to the mountains.",
            ],
        ),
        V_BARKEEP => (
            &["Barli", "Gunnhild", "Orm Aletap"],
            "the brewmaster",
            &[
                "Stout, brewed deep where it's cool. Sit, drink, sing if thou knowest the words.",
                "The beds upstairs are dwarf-length. Bend thy knees.",
                "Ale's the only thing we trade the elves. They pretend not to like it.",
            ],
        ),
        V_GUARD => (
            &[
                "Brokk", "Hrolf", "Thrar", "Ulfar", "Dagna", "Grimm", "Vali", "Eitri",
            ],
            "the gatewarden",
            &[
                "Halt. State thy name and thy business under the mountain.",
                "No troll has passed this gate in three hundred years.",
                "Keep to the lit halls, stranger.",
                "The road down runs to the elves' valley. Mind the wolves on it.",
            ],
        ),
        V_FOLK => (
            &[
                "Bofri",
                "Hlin",
                "Nyr",
                "Tora",
                "Hepti Deepseam",
                "Svala",
                "Draupnir",
                "Ketil",
                "Frida",
                "Austri",
            ],
            "",
            &[
                "Mind thy head. No, lower.",
                "A good seam this week. Silver in the iron.",
                "The surface? Too much sky. Makes me dizzy.",
                "Hammer, pick and flame. What more does a body need?",
                "My grandmother dug the hall thou'rt standing in. Mind the floor.",
                "Hear the forges? That's the mountain's heart beating.",
                "I went down to the elves' valley once. All trees and singing.",
            ],
        ),
        _ => (&[], "", &[]),
    }
}

// ---------------------------------------------------------------- templates
#[derive(Clone)]
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub skills: [(usize, i32); 3],
    pub stats: (i32, i32, i32),
    pub items: &'static [(&'static str, u32)],
    pub spells: u32,
}

static TEMPLATES_DEF: &[Template] = &[
    Template {
        id: "warrior",
        name: "Warrior",
        desc: "Swordsmanship, Tactics, Healing. Strong and sturdy.",
        skills: [(SWORDS, 500), (TACTICS, 300), (HEALING, 200)],
        stats: (45, 35, 10),
        items: &[("broadsword", 1), ("leather", 1), ("bandage", 15)],
        spells: 0,
    },
    Template {
        id: "barbarian",
        name: "Barbarian",
        desc: "Swordsmanship, Tactics, Camping. A great axe, a mantle of fur, and a FURY that others learn late.",
        skills: [(SWORDS, 500), (TACTICS, 300), (CAMPING, 200)],
        stats: (50, 30, 10),
        items: &[("greataxe", 1), ("furmantle", 1), ("bandage", 12), ("cookedfish", 3)],
        spells: 0,
    },
    Template {
        id: "mage",
        name: "Mage",
        desc: "Magery, Meditation, Wrestling. Fragile but deadly.",
        skills: [(MAGERY, 500), (MEDITATION, 300), (WRESTLING, 200)],
        stats: (25, 20, 45),
        items: &[
            ("spellbook", 1),
            ("robe", 1),
            ("dagger", 1),
            ("bp", 10),
            ("ga", 15),
            ("gi", 15),
            ("ss", 15),
            ("sa", 25),
            ("mr", 10),
            ("ns", 8),
        ],
        spells: 0b1111,
    },
    Template {
        id: "blacksmith",
        name: "Blacksmith",
        desc: "Blacksmithy, Mining, Mace Fighting. Forge thine own arms.",
        skills: [(SMITHING, 500), (MINING, 300), (MACE, 200)],
        stats: (45, 20, 15),
        items: &[
            ("pickaxe", 1),
            ("smithhammer", 1),
            ("leather", 1),
            ("ingot", 12),
            ("bandage", 5),
        ],
        spells: 0,
    },
    Template {
        id: "tamer",
        name: "Tamer",
        desc: "Animal Taming, Healing, Wrestling. Walks with beasts.",
        skills: [(TAMING, 500), (HEALING, 300), (WRESTLING, 200)],
        stats: (25, 30, 25),
        items: &[("bandage", 12), ("leather", 1), ("fish", 4)],
        spells: 0,
    },
    Template {
        id: "ranger",
        name: "Ranger",
        desc: "Archery, Tactics, Animal Taming. Strikes from afar.",
        skills: [(ARCHERY, 500), (TACTICS, 300), (TAMING, 200)],
        stats: (30, 40, 10),
        items: &[("bow", 1), ("arrow", 80), ("leather", 1), ("bandage", 8)],
        spells: 0,
    },
    Template {
        id: "bard",
        name: "Bard",
        desc: "Musicianship, Swordsmanship, Healing. Soothes what it cannot fight.",
        skills: [(MUSIC, 500), (SWORDS, 300), (HEALING, 200)],
        stats: (25, 30, 25),
        items: &[("lute", 1), ("broadsword", 1), ("robe", 1), ("bandage", 15)],
        spells: 0,
    },
    Template {
        id: "rogue",
        name: "Rogue",
        desc: "Lockpicking, Hiding, Poisoning. Opens what is shut, unseen.",
        skills: [(LOCKPICK, 500), (HIDING, 300), (POISONING, 200)],
        stats: (25, 40, 15),
        items: &[
            ("lockpick", 15),
            ("dagger", 1),
            ("poisonpotion", 3),
            ("leather", 1),
            ("bandage", 8),
        ],
        spells: 0,
    },
    Template {
        id: "woodsman",
        name: "Woodsman",
        desc: "Lumberjacking, Swordsmanship, Fishing. Lives off the land.",
        skills: [(LUMBER, 500), (SWORDS, 300), (FISHING, 200)],
        stats: (40, 30, 10),
        items: &[
            ("hatchet", 1),
            ("fishingpole", 1),
            ("leather", 1),
            ("bandage", 8),
        ],
        spells: 0,
    },
];

// ---------------------------------------------------------------- crafting
/// (item id, ingots, minimum skill in tenths)
pub static RECIPES: &[(&str, u32, i32)] = &[
    ("dagger", 3, 0),
    ("buckler", 5, 50),
    ("mace", 6, 100),
    ("pickaxe", 4, 100),
    ("broadsword", 10, 300),
    ("katana", 8, 350),
    ("heater", 12, 400),
    ("ringmail", 18, 400),
    ("longsword", 12, 450),
    ("chainmail", 20, 550),
    ("warhammer", 16, 600),
    ("platemail", 25, 700),
    // of mythril ingots, not iron (`recipe_metal`)
    ("mythrilsword", 8, 850),
    ("mythrilmail", 14, 900),
];

/// The ingots a recipe is smithed from.
pub fn recipe_metal(id: &str) -> &'static str {
    if id.starts_with("mythril") {
        "mythril"
    } else {
        "ingot"
    }
}

pub const HAIR: [u32; 6] = [
    0x3b2414ff, 0x8a5a2bff, 0xd8b45aff, 0x1a1a1aff, 0xa83a1eff, 0xd0d0d0ff,
];

// ---------------------------------------------------------------- world packs
/// Vendor ids as a world pack names them in `[vendor.<id>]`, by V_* index.
pub const VENDOR_IDS: [&str; 30] = [
    "smith",
    "mage",
    "provisioner",
    "healer",
    "banker",
    "guard",
    "folk",
    "barkeep",
    "librarian",
    "lord",
    "stablemaster",
    "villager",
    "elf",
    "stallholder",
    "raja",
    "thane",
    "oldmage",
    "castlefolk",
    "castellan",
    "rao",
    "monk",
    "drunkmonk",
    "cellarer",
    "minstrel",
    "peddler",
    "mahout",
    "powdermaster",
    "enginemaster",
    "witch",
    "alchemist",
];

/// A game table built once from the engine's data and the active world pack
/// (see `pack.rs`), then read like a plain slice.
pub struct Table<T: 'static> {
    cell: std::sync::OnceLock<Vec<T>>,
    init: fn() -> Vec<T>,
}
impl<T> Table<T> {
    const fn new(init: fn() -> Vec<T>) -> Table<T> {
        Table {
            cell: std::sync::OnceLock::new(),
            init,
        }
    }
}
impl<T> std::ops::Deref for Table<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.cell.get_or_init(self.init)
    }
}

pub static ITEMS: Table<ItemDef> = Table::new(|| items_for(crate::pack::get()));
pub static SPELLS: Table<SpellDef> = Table::new(|| spells_for(crate::pack::get()));
pub static MONS: Table<MonDef> = Table::new(|| mons_for(crate::pack::get()));
pub static VENDORS: Table<VendorDef> = Table::new(|| vendors_for(crate::pack::get()));
pub static TEMPLATES: Table<Template> = Table::new(|| templates_for(crate::pack::get()));

use crate::pack::{leak, leak_list, Pack};

fn name_of(p: &Pack, sec: &str, key: &str, dflt: &'static str) -> &'static str {
    p.str(sec, key).map(|s| leak(s.to_string())).unwrap_or(dflt)
}

pub fn items_for(p: &Pack) -> Vec<ItemDef> {
    ITEMS_DEF
        .iter()
        .map(|d| {
            let sec = format!("item.{}", d.id);
            ItemDef {
                name: name_of(p, &sec, "name", d.name),
                icon: name_of(p, &sec, "icon", d.icon),
                plural: name_of(p, &sec, "plural", d.plural),
                ..d.clone()
            }
        })
        .collect()
}
pub fn spells_for(p: &Pack) -> Vec<SpellDef> {
    SPELLS_DEF
        .iter()
        .map(|d| {
            let sec = format!("spell.{}", d.id);
            SpellDef {
                name: name_of(p, &sec, "name", d.name),
                words: name_of(p, &sec, "words", d.words),
                ..d.clone()
            }
        })
        .collect()
}
pub fn mons_for(p: &Pack) -> Vec<MonDef> {
    MONS_DEF
        .iter()
        .map(|d| {
            let sec = format!("mon.{}", d.id);
            MonDef {
                name: name_of(p, &sec, "name", d.name),
                color: p.color(&sec, "color").unwrap_or(d.color),
                hp: p
                    .int(&sec, "hp")
                    .map(|n| n.clamp(1, 100_000) as i32)
                    .unwrap_or(d.hp),
                ..d.clone()
            }
        })
        .collect()
}
pub fn vendors_for(p: &Pack) -> Vec<VendorDef> {
    VENDORS_DEF
        .iter()
        .zip(VENDOR_IDS)
        .map(|(d, id)| {
            let sec = format!("vendor.{id}");
            VendorDef {
                title: name_of(p, &sec, "title", d.title),
                names: p.strs(&sec, "names").map(leak_list).unwrap_or(d.names),
                chatter: p.strs(&sec, "chatter").map(leak_list).unwrap_or(d.chatter),
                robe: p.color(&sec, "robe").unwrap_or(d.robe),
                ..d.clone()
            }
        })
        .collect()
}
pub fn templates_for(p: &Pack) -> Vec<Template> {
    TEMPLATES_DEF
        .iter()
        .map(|d| {
            let sec = format!("template.{}", d.id);
            Template {
                name: name_of(p, &sec, "name", d.name),
                desc: name_of(p, &sec, "desc", d.desc),
                ..d.clone()
            }
        })
        .collect()
}

/// What in a pack the engine will not use: unknown ids, sections and keys.
pub fn pack_warnings(p: &Pack) -> Vec<String> {
    use crate::sim::{REGION_KEYS, SIM_KEYS, SITE_IDS, SITE_KEYS};
    let known: [(&str, Vec<&str>, &[&str]); 7] = [
        (
            "mon",
            MONS_DEF.iter().map(|d| d.id).collect(),
            &["name", "color", "hp"],
        ),
        (
            "item",
            ITEMS_DEF.iter().map(|d| d.id).collect(),
            &["name", "icon", "plural"],
        ),
        (
            "spell",
            SPELLS_DEF.iter().map(|d| d.id).collect(),
            &["name", "words"],
        ),
        (
            "template",
            TEMPLATES_DEF.iter().map(|d| d.id).collect(),
            &["name", "desc"],
        ),
        (
            "vendor",
            VENDOR_IDS.to_vec(),
            &["title", "names", "chatter", "robe"],
        ),
        ("site", SITE_IDS.to_vec(), &SITE_KEYS),
        ("void", crate::world::isle_ids(), &crate::world::ISLE_KEYS),
    ];
    let mut w = vec![];
    for sec in p.sections.keys() {
        let (kind, id) = sec.split_once('.').unwrap_or((sec.as_str(), ""));
        // [sim] and any [region.<id>] have keys to check but no fixed ids
        let free: Option<&[&str]> = match (kind, id) {
            ("sim", "") => Some(&SIM_KEYS),
            ("region", r) if !r.is_empty() => Some(&REGION_KEYS),
            _ => None,
        };
        if id.is_empty() && free.is_none() {
            if !matches!(kind, "pack" | "text" | "words") {
                w.push(format!("[{sec}] is not a section the engine reads"));
            }
            continue;
        }
        let (ids, keys): (Vec<&str>, &[&str]) = match free {
            Some(keys) => (vec![id], keys),
            None => match known.iter().find(|(k, _, _)| *k == kind) {
                Some((_, ids, keys)) => (ids.clone(), keys),
                None => {
                    w.push(format!("[{sec}] is not a section the engine reads"));
                    continue;
                }
            },
        };
        if kind == "site" {
            if let Some(r) = p.str(sec, "region") {
                if !p.sections.contains_key(&format!("region.{r}")) {
                    w.push(format!("[{sec}] region: no [region.{r}] in this pack"));
                }
            }
        }
        if kind == "void" {
            if let Some(f) = p.str(sec, "folk") {
                if !MONS_DEF.iter().any(|d| d.id == f) {
                    w.push(format!("[{sec}] folk: no monster with id \"{f}\""));
                }
            }
        }
        if kind == "sim" {
            if let Some(d) = p.str(sec, "start") {
                if crate::sim::parse_date(d).is_none() {
                    w.push(format!(
                        "[sim] start: \"{d}\" is not a date like \"640-03-01\""
                    ));
                }
            }
            if p.strs(sec, "months").is_some_and(|m| m.len() != 12) {
                w.push("[sim] months: needs all twelve".into());
            }
        }
        if !ids.contains(&id) {
            w.push(format!("[{sec}]: no {kind} with id \"{id}\""));
            continue;
        }
        let mut ks: Vec<&String> = p.sections[sec].keys().collect();
        ks.sort();
        for k in ks {
            if !keys.contains(&k.as_str()) {
                w.push(format!(
                    "[{sec}] {k}: not used (known: {})",
                    keys.join(", ")
                ));
            }
        }
    }
    w.sort();
    w
}

#[cfg(test)]
mod pack_tests {
    use super::*;

    #[test]
    fn a_pack_renames_without_touching_rules() {
        let p = Pack::parse(
            r##"[pack]
id = "t"
[mon.wolf]
name = "a warg"
color = "#102030"
hp = 40
[vendor.guard]
title = "the watchman"
names = ["Ned"]
[item.katana]
name = "long knife"
[spell.fireball]
words = "Naur"
[template.mage]
name = "Loremaster"
[mon.balrog]
name = "nope"
[vendor.guard2]
title = "x"
[mon.rat]
speed = 3
"##,
        )
        .unwrap();
        let m = mons_for(&p);
        let w = &m[MONS_DEF.iter().position(|d| d.id == "wolf").unwrap()];
        assert_eq!((w.name, w.color, w.hp), ("a warg", 0x102030ff, 40));
        assert_eq!(w.dmg, (3, 8));
        let v = vendors_for(&p);
        assert_eq!(v[V_GUARD].title, "the watchman");
        assert_eq!(v[V_GUARD].names, &["Ned"]);
        assert_eq!(v[V_GUARD].chatter, VENDORS_DEF[V_GUARD].chatter);
        let it = items_for(&p);
        assert_eq!(
            it.iter().find(|d| d.id == "katana").unwrap().name,
            "long knife"
        );
        let sp = spells_for(&p);
        assert_eq!(
            sp.iter().find(|d| d.id == "fireball").unwrap().words,
            "Naur"
        );
        let t = templates_for(&p);
        assert_eq!(
            t.iter().find(|t| t.id == "mage").unwrap().name,
            "Loremaster"
        );
        let warn = pack_warnings(&p);
        assert_eq!(warn.len(), 3, "{warn:?}");
        assert!(warn.iter().any(|s| s.contains("balrog")));
        assert!(warn.iter().any(|s| s.contains("guard2")));
        assert!(warn.iter().any(|s| s.contains("speed")));
    }

    #[test]
    fn the_engine_world_is_unchanged_without_a_pack() {
        let p = crate::pack::builtin();
        assert_eq!(mons_for(&p).len(), MONS_DEF.len());
        assert_eq!(vendors_for(&p)[V_LORD].title, "of Duskhold");
        assert!(pack_warnings(&p).is_empty());
    }
}

/// The folk of the Burning Sea (`world/erg.rs`), by the city or the people
/// they are of (`Map::erg_place`).
#[allow(clippy::type_complexity)]
pub fn erg_folk(
    v: usize,
    place: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    const NAMES: &[&str] = &[
        "Zahra", "Idris", "Tariq", "Samira", "Yunus", "Layla", "Harun", "Nadira", "Omar", "Farida",
        "Jalil", "Amina", "Rashid", "Thurayya", "Karim", "Hayat",
    ];
    match (place, v) {
        (0, V_FOLK) => (
            NAMES,
            "",
            &[
                "Spice in the bread, spice in the coffee, spice in the bathwater. Thou'lt stop tasting it by Thursday.",
                "A pinch buys a camel's supper. A sack buys the camel.",
                "The gatherers go out walking, and come back running, or do not come back.",
                "It blooms where a worm has turned. So: first find thy worm.",
                "The domes keep the heat out. The walls keep out everybody else.",
                "My uncle says that he saw a worm as long as the market. He says it after supper, mostly.",
            ],
        ),
        (1, V_FOLK) => (
            NAMES,
            "",
            &[
                "Do not lick the houses. Everyone does it once.",
                "It rained here in my grandmother's time. We rebuilt.",
                "No worm comes on to the salt. It burns them, the Drum People say. Good.",
                "A slab for thy camel, two for thy trouble. The whole desert eats our walls.",
                "White by day, blue by moonlight. By lamplight, the whole street glows. Stay for it.",
            ],
        ),
        (2, V_FOLK) => (
            NAMES,
            "",
            &[
                "The halls were here when we came. We only swept.",
                "Knock on the rock. It is hollow, a long way in. We do not knock at night.",
                "Stone under thy feet: that is what a city is. The rest is decoration.",
                "The coiled stones are older than the halls. Whoever cut them had looked very carefully.",
                "From the cliff thou seest them, some evenings. Long ripples, going against the wind.",
            ],
        ),
        (3, V_FOLK) => (
            &["Tin Hinan", "Amastan", "Dassine", "Ghali", "Kella", "Moussa", "Illi", "Aghali"],
            "of the Azraq",
            &[
                "The blue comes off on the skin. So we know our own, even without the veil.",
                "Go slowly on the open sand. It is the running that they hear.",
                "Three wells, and we know a fourth. No, I shall not tell thee about the fourth.",
                "A camel forgets nothing, and forgives less. Be civil to her.",
                "Rock, sand, rock: that is how one crosses. He who goes sand, sand, sand is a story.",
            ],
        ),
        (4, V_FOLK) => (
            &["Baba Dum", "Sabra", "Duma", "Ayo", "Nuru", "Tamba", "Kesi", "Jengo"],
            "of the Drum",
            &[
                "A worm is a lullaby away from sleep, like any other child.",
                "Beat a drum when the sand hums. Slow. It will think that thou art its mother.",
                "Four drums, four nights, and once a year one comes and lies down, and listens.",
                "That tooth fell out on its own. Nobody pulled it. Who would?",
                "We do not kill them. What would the desert be for?",
            ],
        ),
        (5, V_FOLK) => (
            &["Noor", "Ilham", "Shams", "Badr", "Suha", "Qamar", "Najm", "Rayyan"],
            "of the Glass",
            &[
                "Where the lightning stands, the sand remembers it. We break off a little, and sell it.",
                "We walk by night. The stars do not burn thy neck.",
                "Listen, when the wind is in the spires. It is not a tune. It only nearly is.",
                "Glass is only sand that has been frightened.",
                "Tread softly here. Partly the worms. Mostly the glass.",
            ],
        ),
        (0, V_PROV) => (
            &["Mansur", "Umm Saffar"],
            "the spice-seller",
            &[
                "Red for the tongue, gold for the eye, ember for the dreams.",
                "I buy it by the pinch. Out there it lies about for nothing, but for what comes with it.",
            ],
        ),
        (1, V_PROV) => (&["Mazin", "Balqis"], "the salter", &["Salt, and things that have been in salt."]),
        (3, V_PROV) => (&["Akli", "Lalla"], "the caravanner", &["Water, dates, rope. In that order, traveller."]),
        (4, V_PROV) => (&["Zuri", "Old Tembo"], "the drum-maker", &["Goat for the small voice, camel for the great one. A drum is a good thing to have with thee."]),
        (5, V_PROV) => (&["Lujayn", "Zahir"], "the glass-trader", &["Hold it up to the moon. There. Now try to leave without it."]),
        (_, V_PROV) => (&["Salim", "Warda"], "the outfitter", &["Whatever thou hast forgotten, I have, at twice the price of remembering."]),
        (_, V_SMITH) => (&["Dawud", "Hadid", "Rima"], "the smith", &["Curved, so that it leaves as easily as it goes in.", "Sand is in everything here, the steel too. It does no harm."]),
        (_, V_MAGE) => (&["Azhar the Dreamer", "Sihr"], "the dreamer", &["A pinch upon the tongue, and tomorrow is a room with the door ajar.", "They dream, down there. We only overhear."]),
        (_, V_HEALER) => (&["Shifa", "Hakim Yusuf"], "the physician", &["Shade, water, and no heroics. That will be two coins."]),
        (_, V_BARKEEP) => (&["Zubayda", "Fat Nasir"], "of the coffee-house", &["Sit. Three cups: one for the guest, one for the talk, one for the road."]),
        (_, V_BANKER) => (&["Ibn Mizan", "Qadira"], "the weigher", &["I weigh it, I write it, I lock it up. I do not taste it. Often."]),
        (_, V_GUARD) => (
            &["Sakhr", "Laith", "Najda", "Fahd", "Usama"],
            "of the watch",
            &[
                "Within the walls, run all thou likest.",
                "If the sand hums, stand still, or get up on a rock. Do not come and ask me.",
                "Quiet out there. It is always quiet, and then it is not.",
            ],
        ),
        (0, V_RAJA) => (&["the Sultana Zumurrud"], "of Zafaran", &["All the spice in the world is weighed in my square. Some of it twice.", "They are not beasts, traveller. They are weather, with teeth."]),
        (1, V_RAJA) => (&["the Emir al-Abyad"], "of Milh", &["My palace is worth nine thousand camels, and one good storm."]),
        (2, V_RAJA) => (&["the Keeper Shahida"], "of Hajar", &["We keep the halls. Do not ask me for whom. I have asked."]),
        (3, V_RAJA) => (&["the Amenokal Tariq ag Ulli"], "of the Azraq", &["We go between. Take that from the desert, and it is only distance."]),
        (4, V_RAJA) => (&["Grandmother Ngoma"], "of the Drum", &["When it comes for thee, child, do not run. Play it something. It has had a long day too."]),
        (5, V_RAJA) => (&["the Lady of the Spires"], "of the Glass", &["We were a city once. Then there was a very great deal of lightning."]),
        _ => (&[], "", &[]),
    }
}

/// The folk of the Bonemarch (`world/march.rs`): the hill clans in the west,
/// the red city in the east, and those three who have a post of their own.
#[allow(clippy::type_complexity)]
pub fn march_folk(
    v: usize,
    (x, y): (i32, i32),
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    use crate::world::march as m;
    if v == V_RAJA {
        return match (x, y) {
            m::PIT_POST => (&["Orla One-Ear"], "of the Bowl", &["Twenty gold to go in. What thou comest out with is thine own affair.", "Nobody is killed in my Bowl. Dead men tell nobody how good it was.", "I had two ears when I began. I won, that time."]),
            m::STONE_POST => (&["Old Durn"], "who minds the stone", &["It does not mind how strong thou art. It minds whether thou comest back.", "My father lifted it. Then he put it down on his foot. We do not talk about the second part.", "Bend the KNEES."]),
            m::RACE_POST => (&["Ivo Half-Price"], "who has the string", &["Once a day, by daylight. Four at the string, one through the gate first. All the rest is conversation.", "I take bets. I also take advice, but I charge for it.", "Is it safe? It is safe for the MAMMOTHS."]),
            m::MAM_POST => (&["Ulfa Long-Rope"], "who minds the mammoths", &["The rope is for me. I hold on to it, and they go where they like.", "They are not sold. Thou canst not sell a thing that is looking at thee like that.", "People ask what they eat. They ask it from quite a long way off."]),
            _ => (&["Hallgerd Boar-Mother"], "of Hargath", &["We were here before the city, and after the giants. We mean to go on being here.", "A king? We tried one. He kept wanting things.", "Sit. Eat. If thou art an enemy thou canst be one after supper."]),
        };
    }
    if x < 80 {
        return match v {
            V_FOLK => (
                &["Brenna", "Torvald the Small", "Ysolt", "Garrick", "Una", "Fenn", "Morag", "Dagr", "Sunniva", "Hroc", "Keth", "Aud"],
                "",
                &[
                    "Those are ribs. The hill is what they were ribs OF.",
                    "In the city they pay to see a fight. Here one need only sit in the wrong chair.",
                    "My grandfather killed a bear with a spoon. It was a big spoon. It was a small bear. He tells it otherwise.",
                    "Lift the stone, and we will listen to thee. Lift it twice, and we will ask thee to move some furniture.",
                    "When the mammoths go by, one takes off one's hat. They were here first as well.",
                    "Lowlanders say that we have no manners. We have ONE. It is about the salt.",
                    "Go round the marsh, not through. There are steps in there that are too high for anybody.",
                    "It is not anger, the fury. It is only that one stops being polite to one's arms.",
                ],
            ),
            V_GUARD => (&["Skarde", "Ragna", "Oslak", "Thyra"], "of the stakes", &["The gate is shut at night. It has no door in it. We shut it by standing there.", "Bears are no trouble. They knock."]),
            V_SMITH => (&["Gunnhild Hammer-Hand", "Orm"], "the axe-smith", &["An axe is a door that one carries about.", "Both hands. It is called a great axe because thou wilt be tired."]),
            V_HEALER => (&["Mother Nettle", "Eir"], "the bone-setter", &["Bite on this. No, not yet.", "Was it the stone, or the bear? One of them I do for nothing."]),
            V_BARKEEP => (&["Big Asa", "Ulfar Two-Cups"], "of the mead-hall", &["Mead. There is also mead.", "Whoever sings pays half. Thou payest whole, whatever thou singest."]),
            V_PROV => (&["Halla", "Ketil Packsaddle"], "the trader", &["Furs, rope, and things that fell off a cart. I was behind the cart."]),
            _ => (&[], "", &[]),
        };
    }
    match v {
        V_FOLK => (
            &["Dzora", "Karsh", "Ilka", "Dov", "Marisz", "Tamar", "Rusk", "Yevna", "Osk", "Bronka the Tall", "Sorrel", "Vash", "Imre", "Kasimira"],
            "",
            &[
                "Red walls, red dust, red wine. One gives up on white shirts.",
                "I have money on the hound tonight. The hound does not know. It would only worry.",
                "Orla has never cheated anybody. She stands so that they cheat themselves.",
                "There is a woman south of here who makes men out of clay. They do as they are told. I am thinking of having one.",
                "Through the Ribs by daylight, please. After dark some of the smaller bones go for a walk.",
                "The hill people came down to burn the city once. They stayed for the melons.",
                "The inn is in its jaw, traveller. Nobody has been able to tell me where the REST of it is.",
                "Something in Ummat is sitting down. I would like it to go on with that.",
            ],
        ),
        V_GUARD => (&["Bardan", "Ilona", "Teg", "Rozsa", "Gorm the Lesser"], "of the red gate", &["What is done in the Bowl is the Bowl's affair. What is done outside it is mine.", "Swords in the sheath, hounds on the string, and no clay men after sunset."]),
        V_SMITH => (&["Vasko", "Black Ilse"], "the armourer", &["They come to me before the fight for an edge, and after it for a new one."]),
        V_MAGE => (&["Sabrath the Unasked", "Old Meret"], "the sorcerer", &["I can raise the dead. I do not. They are such poor company.", "Ishkeva and I were at school together. She was always good with her hands."]),
        V_PROV => (&["Pasha Cumin", "Lidka"], "the merchant", &["Everything is for sale. I am told that I had a brother."]),
        V_HEALER => (&["Sister Tansy", "Doctor Absalom"], "of the Bowl's surgeons", &["Busy? It is a fight night. It is always a fight night.", "Count thy fingers, and tell me. I shall wait."]),
        V_BANKER => (&["Mazur", "the Widow Kreshin"], "the counting-house", &["We hold the stakes. We hold them very well."]),
        V_BARKEEP => (&["Fat Lazar", "Nadja"], "the innkeeper", &["Red wine or redder?", "Mind thy head on the tooth."]),
        _ => (&[], "", &[]),
    }
}

/// The folk of the Sundered Sea (`world/isles.rs`): of Port Sorrow, of the
/// Lotus Isle, of Reckoning, of Halcyon; and those who have a post.
#[allow(clippy::type_complexity)]
pub fn isle_folk(
    v: usize,
    (x, y): (i32, i32),
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    use crate::world::isles as w;
    if v == V_RAJA {
        return match (x, y) {
            w::EMPRESS_POST => (
                &["Empress Sujavani Lilavati"],
                "of the Lotus Throne",
                &[
                    "Come up out of the sun.",
                    "They will have told thee to bow. Thou hast forgotten, and I am glad.",
                ],
            ),
            w::VANTH_POST => (
                &["Ozmar Vanth,"],
                "Emperor of the Counted",
                &[
                    "One moment. There. Thou art entered.",
                    "I do not shout. Thou wilt have to listen.",
                ],
            ),
            w::FATHOM_POST => (
                &["Bettany Fathom,"],
                "captain of the Unpaid Debt",
                &[
                    "Hold on to thy purse. No, I say that to everybody.",
                    "It is a house. One keeps one's habits.",
                ],
            ),
            w::FENCE_POST => (
                &["Honest Lubbert"],
                "of the quay",
                &[
                    "Finest goods, from all over. How they come to be here costs extra.",
                    "It fell off a ship. I was holding the ship.",
                ],
            ),
            _ => (
                &["Mother Ubalda"],
                "of Halcyon",
                &[
                    "We were on our way to somewhere else. This turned out to be it.",
                    "There is always room for one more row of beans.",
                ],
            ),
        };
    }
    if v == V_FOLK && w::DOCKS.contains(&(x, y)) {
        return (
            &[
                "Barnaby Wet-Feet",
                "Ansel Half-Oar",
                "Old Tuck",
                "Nial of the skiff",
            ],
            "with the boat",
            &[
                "Mind the wet bit. All of it is the wet bit.",
                "I row round the back way. Nobody shoots at the back way.",
            ],
        );
    }
    // Port Sorrow, and Halcyon
    let part = if y >= 1912 {
        3
    } else if x < 78 {
        2
    } else if x >= 160 {
        1
    } else {
        0
    };
    match (part, v) {
        (0, V_FOLK) => (
            &["Black Moll", "Three-Finger Joss", "Gentle Harkon", "Sally Brine", "Pike", "Rosamund Knives", "Little Ezekiel", "Doctor Grapnel", "Anne of the Lee", "Crab-Tom", "Juno Spars", "Mad Wilfred"],
            "",
            &[
                "I was a dentist. It is the same faces, only they run.",
                "We do not say STOLEN. We say it has come to stay.",
                "The Emperor sent us a letter that says we may rob anybody. We had been doing it WRONG all those years.",
                "The white ships are quicker. It is because they have washed them.",
                "Buried treasure? Who would bury it? One would only have to dig it up again.",
                "The captain cannot swim. She says that it concentrates the mind.",
                "There is a parrot here that says what everybody owes. Nobody has been able to catch it.",
                "I have a hook for best.",
            ],
        ),
        (1, V_FOLK) => (
            &["Meera", "Devika", "Arjun", "Padma", "Ishaan", "Kaveri", "Rohan", "Tara", "Vikram", "Anjali", "Suresh", "Leela"],
            "",
            &[
                "Hast thou eaten? It is not a question here. It is how one says good day.",
                "They say that the first Sujavani gave a bowl of rice and milk to a man who was only bones, and did not ask him what for. It is why there is a cook at every gate.",
                "She fell out of that mango tree when she was six. It has got a rail round it now. Round the TREE.",
                "The water-clock is an hour short, every evening. One gets used to it. One is always a little hungry, that is all.",
                "The Empress sits there from morning until they are all gone. Then she asks whether that was everybody.",
                "There are lamps lit for each town that is hers. On a good night one can read by them.",
                "My grandmother says that Lilavati could make a sum so pretty that people asked for it at weddings.",
                "White ships take rice out, and bring people back.",
            ],
        ),
        (2, V_FOLK) => (
            &["Number Eleven", "Number Forty", "Number Two Hundred and Six", "Number Nineteen", "Number Eighty-One", "Number Three", "Number Seventy", "Number One Thousand"],
            "of Reckoning",
            &[
                "Good day. That is the third.",
                "All the houses are the one size. It saves asking.",
                "I used to have a name. It is in a drawer. I may look at it on Thursdays.",
                "He has never been unkind. It would be so much EASIER.",
                "They have entered the sea. Up to the second rock.",
                "I laughed, last spring. There was a form.",
                "He works until midnight, every night. Then he comes out, and counts the lamps, and there is always the right number.",
                "One hour is missing, they say, from the very first page. Nobody mentions it.",
            ],
        ),
        (_, V_FOLK) => (
            &["Ubaldo", "Pia", "Little Marco", "Signe", "Old Benno", "Chiara", "Tomaso", "Wilhelmina"],
            "of Halcyon",
            &[
                "We were forty when we landed. We are fifty-three. Nobody has COME.",
                "The pirates call on Sundays. They bring back the plates.",
                "In the city I had a carriage. I cannot remember where I was going in it.",
                "At night one can hear them singing, in the Locker. We sing the second part.",
                "There is no money here. We tried shells. The children had all of it by the evening.",
            ],
        ),
        (0, V_GUARD) => (&["Bosun Crake", "Hatch", "Iron Dolly", "Slack Jim"], "of the watch, more or less", &["No fighting in the port. It is bad for trade. Fight on the quay.", "I look the other way. It is a big responsibility; there are two of them."]),
        (1, V_GUARD) => (&["Yashodhara", "Bhim", "Chandrika", "Veer"], "of the Lotus Guard", &["Go up. She likes people to come up.", "The sword is mostly for the mangoes."]),
        (2, V_GUARD) => (&["Number Four", "Number Five", "Number Six", "Number Seven"], "of the Tally", &["State thy number. No? Then state how many of thee there are.", "Do not run. Somebody would have to write it down."]),
        (0, V_BARKEEP) => (&["Ma Scuttle"], "of the Last Drop", &["Rum, or the bill."]),
        (0, V_SMITH) => (&["Cutlass Bess"], "the grinder", &["Hooks sharpened while thou waitest. Bring something to bite."]),
        (0, V_HEALER) => (&["Sawbones Percival"], "the surgeon", &["Which one? No, do not tell me. I like to find out."]),
        (0, V_PROV) => (&["Tarry Nell"], "the chandler", &["Rope, biscuit, black cloth. I do a very good black cloth."]),
        (1, V_HEALER) => (&["Vaidya Suhasini"], "the physician", &["Sit. Breathe. No; the way that thou didst when thou wast five."]),
        (1, V_PROV) => (&["Gopal"], "the rice-seller", &["For the ships it is weighed. For the hungry it is only poured."]),
        (1, V_LIBRARIAN) => (&["Pandit Bhaskari"], "who keeps the shelves", &["Three books. One is true, one is beautiful, and one has been corrected."]),
        (2, V_BANKER) => (&["Number Two"], "of the Counting House", &["It is quite safe here. Nothing has ever come OUT."]),
        (2, V_SMITH) => (&["Number Sixteen"], "the nib-maker", &["Nibs. I may make a sword, if there is a requisition."]),
        (2, V_PROV) => (&["Number Twenty"], "of the Stores", &["One is allowed one. What wouldst thou like one of?"]),
        _ => (&[], "", &[]),
    }
}

/// The folk of Nyanza (`world/nyanza.rs`), the land of the great lake.
#[allow(clippy::type_complexity)]
pub fn nyanza_folk(
    v: usize,
) -> (
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
) {
    match v {
        V_FOLK => (
            &[
                "Themba", "Nandi", "Tendai", "Rudo", "Sipho", "Zola", "Farai", "Chipo", "Kagiso", "Naledi", "Tafara",
                "Lerato", "Jabu", "Ayanda", "Tatenda", "Thandi",
            ],
            "",
            &[
                "Walk, and the zebra will let thee be. Run, and thou shalt have the whole grass to thyself.",
                "The lions sleep now. That is what the day is for. Ask me again at sundown.",
                "Never stand between a hippo and the water. Never stand anywhere near a hippo at all.",
                "My grandmother says that the baobab was planted upside down, for its pride. It has done well on it.",
                "Hear that? The Smoke that Sings. When the wind is from the north it sings all night.",
                "The tower has no door. We have looked. We look every year; it is a sort of festival.",
                "Not one stone of the wall is stuck to the next. They stay because they like it.",
                "A crocodile can wait all day for one mouthful. Fill thy jar quickly.",
                "The elephants go down to drink at first light. One gets out of their way, and says good morning.",
                "They fish by lamplight, out by Kisiwa. From the hill it looks like a second sky.",
                "Gold goes north, and beads come south. I have never understood who thinks that he is cheating whom.",
                "The birds went up all pink at once, and my mother said: there, now thou hast seen something.",
            ],
        ),
        V_GUARD => (
            &["Mandla", "Bheki", "Tariro", "Sizwe", "Nomsa", "Kudzai"],
            "of the king's spears",
            &[
                "The wall is for the look of the thing. The spears are for the lions.",
                "A quiet night. I counted eleven eyes. One of them must have been asleep.",
                "If the buffalo look at thee, look at something else.",
            ],
        ),
        V_SMITH => (&["Gwiro", "Mai Simbi", "Dumisani"], "the ironmaster", &["We were smelting this when thy people were still hitting it with stones. No offence.", "A leaf-bladed spear: broad, light, and it argues well with a lion."]),
        V_MAGE => (&["Nehanda", "Old Chaminuka"], "the spirit-wife", &["The birds on the pillars are the old kings. They have opinions. I pass them on, for a fee.", "Something large sleeps in the lake too. It is only polite. Let it sleep."]),
        V_PROV => (&["Mai Tino", "Kwame of the Beads", "Amahle"], "the trader", &["Beads from over the sea, salt from Milh, dried fish from just there.", "Buy a gourd. Whatever is wrong, thou shalt be glad of water."]),
        V_HEALER => (&["Gogo Lindiwe", "Sekuru Banda"], "the herbalist", &["Bitter bark for the fever. Bitter is how one knows that it is working.", "Was it a hippo? Then sit down, before thou lookest at it."]),
        V_BANKER => (&["Mutasa", "Dada Zuwena"], "of the king's gold", &["Gold dust in quills, cattle on the hill. We take either."]),
        V_BARKEEP => (&["Mama Sorghum", "Big Lungile"], "of the beer-pots", &["Sorghum beer: food, drink, and company. Sit. Pass the pot to the left.", "He who drinks last tells the story. That is always the trouble."]),
        V_RAJA => (&["the Mambo Rusvingo", "the Queen Mother Masuko"], "of Dzimba", &["My fathers built in stone, so that the elephants should know where to stop.", "Thou hast come a long way over the sand. The lake is thine to look at. Everything else we can discuss."]),
        _ => (&[], "", &[]),
    }
}
