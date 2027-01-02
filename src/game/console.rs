//! The developer's console, as in Quake: a line of text in, lines of text
//! out. The host (`web/main.js`) opens it with the backquote key or from the
//! Help window, keeps its history and log, and handles `clear` and `fps`
//! itself; everything else comes here. Commands change the live game for
//! testing: move about, summon, arm, heal, turn the clock and the weather.
use super::*;
use crate::sim::DAY;
use crate::world::{REALM_NAMES, W};

/// Switches the console sets that the game reads as it runs.
#[derive(Clone, Copy)]
pub struct Dev {
    /// blows do the player no harm, and nothing (a fall, poison) kills them
    pub god: bool,
    /// the player's walking speed, times this
    pub speed: f32,
    /// the game's clock runs this many times as fast
    pub timescale: f32,
    /// tonight's moon rises red, whatever the day (`bloodmoon.rs`)
    pub blood: bool,
    /// it is the Night of Lamps, whatever the moon (`feast.rs`)
    pub feast: bool,
    /// and which of the others it is (`fetes.rs`)
    pub fete: Option<usize>,
    /// a storm hails, whenever it storms (`storm.rs`)
    pub hail: bool,
}

impl Default for Dev {
    fn default() -> Dev {
        Dev {
            god: false,
            speed: 1.0,
            timescale: 1.0,
            blood: false,
            feast: false,
            fete: None,
            hail: false,
        }
    }
}

/// Every command: name, arguments, what it does.
pub const COMMANDS: &[(&str, &str, &str)] = &[
    ("help", "[command]", "list the commands, or explain one"),
    ("clear", "", "clear the console"),
    ("fps", "", "show or hide the frame rate"),
    ("canvas", "[gpu|memory]", "where the world is painted"),
    (
        "witch",
        "[hut|talk|fly|hen]",
        "ask the hut near by to kneel, talk to who is near, have a witch fly over, or be turned into a hen (tp witch <n> goes to one)",
    ),
    ("bowl", "[1-8]", "into the ring at Zhurr, for that fight of the seven (8: as champion)"),
    ("powers", "[sea N|war N|held N|raid TOWN|lotus TOWN|counted TOWN|nobody TOWN|run DAYS]", "how it goes between the Empress, the Emperor and the pirates; or change it"),
    ("moss", "", "to Hollowbrook, where a stranger has a kettle on"),
    ("revel", "", "the clan's feast for whoever has won the mammoth race, at Hargath, by night"),
    ("race", "[watch]", "up on a mammoth and to the string at Hargath, against the clan's three; watch: only that"),
    ("mammoth", "[calf]", "she is thine, and comes; calf: to the one that strayed, under the Ribs"),
    ("fury", "", "have lifted the stone at Hargath: the fury is thine"),
    ("watch", "", "by night: be of the watch, and begin a round of five lamps"),
    ("thief", "[join|job]", "by night: a thief comes to a house near by; or be of the trade, and have a house"),
    ("rounds", "", "who near by is up, at the inn or in bed, and when they go (try it with: time night)"),
    (
        "crow",
        "[TOWN|up|next|else|fast|down]",
        "look on from the air, over a town: whatever goes on in it",
    ),
    (
        "doings",
        "[quarrel|stroll|speaker|queue|dance|cutpurse|goose|burial|doom|beggar|drunk|drill]",
        "what the townsfolk do together in the street; or have one of it now",
    ),
    ("streets", "[talk|tag|hoop|kite]", "two of the townsfolk have a word; or children come out to play"),
    (
        "folk",
        "[regard]",
        "what those near by think of you (-100 to 100), and who says what they will do; or set it",
    ),
    (
        "fates",
        "[tale|rival|bond MOVE]",
        "what is settled once a day: how thy tale goes, thy rival, and the townsfolk; or have one of it happen now",
    ),
    ("mind", "[on|off|address]", "the decision server the councils ask: whether it answers, and where it is"),
    ("where", "", "where you stand: tile, realm, ground"),
    (
        "tp",
        "<x> <y> | <place> | gate <n> | witch <n>",
        "go somewhere at once",
    ),
    ("places", "[filter]", "list the named places tp knows"),
    ("gates", "", "list the moongates"),
    (
        "house",
        "[build|go]",
        "where your house stands; raise one here (no deed needed); go to its gate",
    ),
    ("god", "", "toggle: blows do no harm, and nothing kills you"),
    (
        "speed",
        "<times>",
        "walk this many times as fast (1 is normal)",
    ),
    (
        "timescale",
        "<times>",
        "run the clock this many times as fast",
    ),
    ("heal", "", "full health and mana, poison drawn out"),
    ("res", "", "bring your ghost back to life"),
    (
        "kill",
        "[radius]",
        "slay your target, or every hostile within radius",
    ),
    ("spawn", "<monster> [n]", "summon monsters beside you"),
    ("mons", "[filter]", "list monster ids"),
    ("give", "<item> [n]", "put items in your pack"),
    ("items", "[filter]", "list item ids"),
    ("gold", "<n>", "set the gold you carry"),
    ("skill", "<skill|all> <0-100>", "set a skill"),
    ("skills", "", "list skills and their values"),
    ("stat", "<str|dex|int|all> <n>", "set a stat"),
    ("spells", "", "write every spell into your book"),
    ("karma", "<n>", "set your karma"),
    ("fame", "<n>", "set your fame"),
    (
        "time",
        "[day|dusk|night|dawn|0-1|+days]",
        "show or set the hour",
    ),
    (
        "weather",
        "[clear|rain|storm|fog|snow|auto]",
        "show or force the weather",
    ),
    (
        "economy",
        "[town] | council | shut|open <town> | purse <town> <%> | run <days> | trouble [what] [town] [days] | calm",
        "the books of the towns in this part of the world: prices, stores, what was made; what their councils have settled on; shut or open a town's roads; run the markets ahead; bring on a drought, flood, rebels and so on, or end them all",
    ),
    (
        "caravans",
        "[n|ambush]",
        "the caravans, wagons and boats under way in this part of the world; n: go to that one; ambush: bandits fall on the nearest",
    ),
    ("calendar", "", "the celebrations of the year, and how far off each is"),
    ("bloodmoon", "", "toggle: tonight the moon rises red"),
    (
        "festival",
        "[lamps|lanterns|carnival|maypole|midsummer|harvest|midwinter|off]",
        "one of the year's celebrations, now: go to it at its hour (calendar: what is kept and when)",
    ),
    (
        "carriage",
        "[phaeton|traction|course]",
        "a steam carriage of thy own set down beside thee (Velaquara only); course: set the Proving Ground out again",
    ),
    ("hail", "", "toggle: every storm brings hail"),
    ("strike", "", "lightning strikes beside you"),
    (
        "tornado",
        "[distance]",
        "a tornado comes down that far off (12) and heads past you",
    ),
    (
        "quake",
        "[power]",
        "the ground heaves about you (power 1, up to 2)",
    ),
    (
        "worm",
        "",
        "a worm hears you, in the Burning Sea",
    ),
    (
        "hill",
        "[town|home]",
        "the island of Grumholm gets up, and walks to that town (or this one); where it is; home: it turns back",
    ),
    (
        "season",
        "[spring|summer|autumn|winter|blossom]",
        "show the season, or go on to the next one",
    ),
    ("zoom", "<times>", "set the zoom"),
    ("near", "[radius]", "list what stands near you"),
    ("seed", "", "the world's seed"),
    (
        "quest",
        "[log|reset [title]|stage <title> <n>|end <title> <ending>]",
        "the quests made in the studio: how each stands, what they printed, begin them again",
    ),
    ("lua", "<code>", "run a line of Lua as a quest would"),
    (
        "studio",
        "[off|info|export|import|reset]",
        "the build studio: design towns and country in the world itself, set out houses and furniture, draw pixel art; export or import the plan",
    ),
];

fn num<T: std::str::FromStr>(a: Option<&&str>) -> Option<T> {
    a.and_then(|s| s.parse().ok())
}

impl Game {
    /// Go on to the first day of season `s` (0 spring to 3 winter; the next
    /// one, if it is that season now), keeping the hour.
    pub fn go_to_season(&mut self, s: u8) {
        let day = crate::sim::Sim::day(self.time);
        let mut d = day + 1;
        // a season's first day: that season, the day before another
        while !(self.sim.season_ix(d) == s && self.sim.season_ix(d - 1) != s) {
            d += 1;
        }
        self.time += (d - day) as f32 * DAY;
    }

    /// Run one console line; returns what it prints. A line starting `!`
    /// is an error.
    pub fn console(&mut self, line: &str) -> String {
        let line = line.trim();
        let a: Vec<&str> = line.split_whitespace().collect();
        let Some(&c) = a.first() else {
            return String::new();
        };
        let rest = line[c.len()..].trim();
        let c = c.to_ascii_lowercase();
        let out = self.console_run(&c, &a[1..], rest);
        self.hud_ver += 1;
        self.touch_ui();
        out
    }

    fn console_run(&mut self, c: &str, a: &[&str], rest: &str) -> String {
        let p0 = self.ents[0].tile();
        match c {
            "help" | "?" | "cmdlist" => match a.first() {
                Some(n) => match COMMANDS.iter().find(|k| k.0 == *n) {
                    Some((n, args, what)) => format!("{n} {args}\n  {what}"),
                    None => format!("! no command '{n}'"),
                },
                None => {
                    let mut s = String::from("Commands (Tab completes, ↑↓ history):");
                    for (n, args, what) in COMMANDS {
                        s.push_str(&format!("\n  {n} {args} — {what}"));
                    }
                    s
                }
            },
            "where" | "pos" => {
                let (x, y) = p0;
                format!(
                    "{x} {y} in {} · ground level {} · floor {}{}",
                    REALM_NAMES[self.map.realm(x, y) as usize],
                    self.map.level(x, y),
                    self.ents[0].fl,
                    if self.pl.sailing { " · afloat" } else { "" }
                )
            }
            "house" => match a.first().copied() {
                None => match self.pl.house {
                    Some(_) => {
                        let (gx, gy) = self.house_gate().unwrap();
                        let d = (gx - p0.0).abs().max((gy - p0.1).abs());
                        format!(
                            "thy house's gate is at {gx} {gy}, {d} paces to the {} (house go: there at once)",
                            self.compass_to((gx, gy))
                        )
                    }
                    None => "! no house yet (house build: raise one where you stand)".into(),
                },
                Some("build") | Some("place") => {
                    if self.pl.house.is_some() {
                        return "! thou hast a house already".into();
                    }
                    // as if a deed were used here: the same ground it wants
                    self.pl.add(Item::new(item_idx("deed"), 1));
                    self.use_deed();
                    if self.pl.house.is_none() {
                        self.pl.take(item_idx("deed"), 1);
                        return "! no room for a house here (see the journal for the nearest ground)".into();
                    }
                    let (gx, gy) = self.house_gate().unwrap();
                    format!("a house raised; its gate at {gx} {gy}")
                }
                Some("go") | Some("tp") => match self.house_gate() {
                    Some((gx, gy)) => self.dev_tp(gx, gy),
                    None => "! no house yet (house build)".into(),
                },
                Some(o) => format!("! house [build|go], not '{o}'"),
            },
            "tp" | "goto" | "teleport" => {
                if a.first() == Some(&"house") {
                    return match self.house_gate() {
                        Some((gx, gy)) => self.dev_tp(gx, gy),
                        None => "! no house yet (house build)".into(),
                    };
                }
                if a.first() == Some(&"witch") {
                    // (three in cottages, three in huts, and never the same
                    // woods in two worlds)
                    let n = self.map.haunts.len();
                    let k = num::<usize>(a.get(1)).unwrap_or(1).max(1) - 1;
                    let Some(h) = self.map.haunts.get(k) else {
                        return format!("! there are {n} witches (tp witch <1-{n}>)");
                    };
                    let (x, y) = (h.x + 2, h.y + 2);
                    let (x, y) = self.map.nearest_open(x, y, 3).unwrap_or((x, y));
                    return self.dev_tp(x, y);
                }
                if a.first() == Some(&"gate") {
                    let Some(k) = num::<usize>(a.get(1)) else {
                        return "! tp gate <n> (see: gates)".into();
                    };
                    if k >= self.map.gates.len() {
                        return format!("! there are {} gates", self.map.gates.len());
                    }
                    let (x, y) = self.map.gates[k];
                    return self.dev_tp(x, y + 1);
                }
                if let (Some(x), Some(y)) = (num::<i32>(a.first()), num::<i32>(a.get(1))) {
                    return self.dev_tp(x, y);
                }
                if rest.is_empty() {
                    return "! tp <x> <y> | <place> | gate <n>".into();
                }
                match self.find_place(rest) {
                    Some((n, x, y)) => {
                        let r = self.dev_tp(x, y);
                        format!("{n}: {r}")
                    }
                    None => format!("! no place like '{rest}' (see: places)"),
                }
            }
            "places" => {
                let f = rest.to_lowercase();
                let mut s = String::new();
                for (n, x, y) in &self.map.pois {
                    if n.to_lowercase().contains(&f) {
                        s.push_str(&format!("{n} — {x} {y}\n"));
                    }
                }
                if s.is_empty() {
                    "! none".into()
                } else {
                    s.trim_end().into()
                }
            }
            "gates" => {
                let mut s = String::new();
                for (k, (x, y)) in self.map.gates.iter().enumerate() {
                    s.push_str(&format!(
                        "{k}: {x} {y} in {} → {}\n",
                        REALM_NAMES[self.map.realm(*x, *y) as usize],
                        REALM_NAMES[self.map.gate_leads_to(k) as usize]
                    ));
                }
                if s.is_empty() {
                    "! no gates".into()
                } else {
                    s.trim_end().into()
                }
            }
            "god" => {
                self.dev.god = !self.dev.god;
                format!("god mode {}", if self.dev.god { "on" } else { "off" })
            }
            "speed" => match num::<f32>(a.first()) {
                Some(v) if v > 0.0 && v <= 20.0 => {
                    self.dev.speed = v;
                    format!("speed ×{v}")
                }
                Some(_) => "! between 0 and 20".into(),
                None => format!("speed ×{}", self.dev.speed),
            },
            "timescale" => match num::<f32>(a.first()) {
                Some(v) if v > 0.0 && v <= 200.0 => {
                    self.dev.timescale = v;
                    format!("timescale ×{v}")
                }
                Some(_) => "! between 0 and 200".into(),
                None => format!("timescale ×{}", self.dev.timescale),
            },
            "heal" => {
                if self.pl.ghost {
                    return "! you are a ghost: res".into();
                }
                self.sync_stats();
                let p = &mut self.ents[0];
                p.hp = p.mhp;
                p.mana = p.mmana;
                p.combat.poison = 0;
                "healed".into()
            }
            "res" | "resurrect" => {
                if !self.pl.ghost {
                    return "! you are alive".into();
                }
                self.resurrect();
                "resurrected".into()
            }
            "kill" => {
                let tid = self.ents[0].combat.target;
                let r: Option<f32> = num(a.first());
                let mut n = 0;
                if r.is_none() && tid != 0 {
                    if let Some(i) = self.ents.iter().position(|e| e.id == tid && !e.dead) {
                        if matches!(self.ents[i].k, EK::Mon(_)) {
                            self.kill_mon(i, true);
                            return "target slain".into();
                        }
                    }
                }
                let r = r.unwrap_or(8.0);
                let (px, py) = (self.ents[0].x, self.ents[0].y);
                for i in 1..self.ents.len() {
                    let e = &self.ents[i];
                    // every wild thing: not the farms' and streets' beasts,
                    // nor your own pets and horse
                    let wild = matches!(e.mon(), Some(d) if !d.domestic);
                    if e.dead || !wild || e.pet > 0 || e.tame() > 0 || e.dist(px, py) > r {
                        continue;
                    }
                    self.kill_mon(i, true);
                    n += 1;
                }
                format!("{n} slain within {r}")
            }
            "spawn" | "summon" => {
                let Some(id) = a.first() else {
                    return "! spawn <monster> [n] (see: mons)".into();
                };
                let Some(mi) = MONS.iter().position(|m| m.id == *id) else {
                    return format!("! no monster '{id}' (see: mons)");
                };
                let n = num::<usize>(a.get(1)).unwrap_or(1).clamp(1, 30);
                let mut made = 0;
                let (px, py) = p0;
                'all: for ring in 1i32..8 {
                    for dy in -ring..=ring {
                        for dx in -ring..=ring {
                            if made >= n {
                                break 'all;
                            }
                            if dx.abs().max(dy.abs()) != ring {
                                continue;
                            }
                            let (x, y) = (px + dx, py + dy);
                            if !self.map.passable(x, y) || self.occupied(x, y, 0) {
                                continue;
                            }
                            let d = &MONS[mi];
                            let id = self.nid();
                            let mut e = Ent::new(id, EK::Mon(mi), d.name.to_string(), x, y, d.hp);
                            e.home = (x, y);
                            e.look = self.rng.next_u32();
                            e.fl = self.ents[0].fl;
                            self.ents.push(e);
                            made += 1;
                        }
                    }
                }
                format!("{made} × {} summoned", MONS[mi].id)
            }
            "mons" | "monsters" => {
                let f = rest.to_lowercase();
                let v: Vec<String> = MONS
                    .iter()
                    .filter(|m| m.id.contains(&f) || m.name.to_lowercase().contains(&f))
                    .map(|m| format!("{} ({}, hp {})", m.id, m.name, m.hp))
                    .collect();
                if v.is_empty() {
                    "! none".into()
                } else {
                    v.join("\n")
                }
            }
            "give" | "item" => {
                let Some(id) = a.first() else {
                    return "! give <item> [n] (see: items)".into();
                };
                let Some(ii) = try_item_idx(id) else {
                    return format!("! no item '{id}' (see: items)");
                };
                let n = num::<u32>(a.get(1)).unwrap_or(1).clamp(1, 10_000);
                // things that don't stack come one by one: keep it sane
                let n = if ITEMS[ii].stack { n } else { n.min(20) };
                self.pl.add(Item::new(ii, n));
                format!("{n} × {} into your pack", ITEMS[ii].name)
            }
            "items" => {
                let f = rest.to_lowercase();
                let v: Vec<String> = ITEMS
                    .iter()
                    .filter(|d| d.id.contains(&f) || d.name.to_lowercase().contains(&f))
                    .map(|d| format!("{} ({})", d.id, d.name))
                    .collect();
                if v.is_empty() {
                    "! none".into()
                } else {
                    v.join("\n")
                }
            }
            "gold" => match num::<i64>(a.first()) {
                Some(g) if g >= 0 => {
                    self.pl.gold = g;
                    format!("gold {g}")
                }
                _ => format!("gold {} (bank {})", self.pl.gold, self.pl.bank_gold),
            },
            "skill" => {
                let (Some(s), Some(v)) = (a.first(), num::<f32>(a.get(1))) else {
                    return "! skill <skill|all> <0-100> (see: skills)".into();
                };
                let v = (v.clamp(0.0, 100.0) * 10.0).round() as i32;
                if *s == "all" {
                    self.pl.skills = [v; N_SKILLS];
                    return format!("every skill {:.1}", v as f32 / 10.0);
                }
                match SKILL_ID
                    .iter()
                    .position(|k| k.starts_with(&s.to_lowercase()))
                {
                    Some(k) => {
                        self.pl.skills[k] = v;
                        format!("{} {:.1}", SKILL_ID[k], v as f32 / 10.0)
                    }
                    None => format!("! no skill '{s}' (see: skills)"),
                }
            }
            "skills" => SKILL_ID
                .iter()
                .enumerate()
                .map(|(k, n)| format!("{n} {:.1}", self.pl.sk(k)))
                .collect::<Vec<_>>()
                .join("\n"),
            "stat" => {
                let (Some(s), Some(v)) = (a.first(), num::<i32>(a.get(1))) else {
                    return format!(
                        "str {} · dex {} · int {}",
                        self.pl.str_, self.pl.dex, self.pl.int_
                    );
                };
                let v = v.clamp(1, 500);
                let which: &[usize] = match *s {
                    "str" => &[0],
                    "dex" => &[1],
                    "int" => &[2],
                    "all" => &[0, 1, 2],
                    _ => return "! str, dex, int or all".into(),
                };
                for &k in which {
                    *self.pl.stat_mut(k) = v;
                }
                self.sync_stats();
                format!(
                    "str {} · dex {} · int {}",
                    self.pl.str_, self.pl.dex, self.pl.int_
                )
            }
            "spells" => {
                let n = SPELLS.len().min(32);
                self.pl.spells = if n >= 32 { u32::MAX } else { (1u32 << n) - 1 };
                if !self.pl.has_book() {
                    self.pl.add(Item::new(item_idx("spellbook"), 1));
                }
                format!("{n} spells in your book")
            }
            "karma" | "fame" => match num::<i32>(a.first()) {
                Some(v) => {
                    if c == "karma" {
                        self.pl.karma = v;
                    } else {
                        self.pl.fame = v;
                    }
                    format!("{c} {v}")
                }
                None => format!("karma {} · fame {}", self.pl.karma, self.pl.fame),
            },
            "time" => {
                let day = crate::sim::Sim::day(self.time);
                let set = match a.first().copied() {
                    None => None,
                    Some("day") | Some("morning") => Some(0.05),
                    Some("noon") => Some(0.25),
                    Some("dusk") => Some(0.5),
                    Some("night") => Some(0.7),
                    Some("dawn") => Some(0.85),
                    Some(s) if s.starts_with('+') => match s[1..].parse::<f32>() {
                        Ok(d) => {
                            self.time += d * DAY;
                            return format!("{d} days on: {}", self.time_line());
                        }
                        Err(_) => return "! +<days>".into(),
                    },
                    Some(s) => match s.parse::<f32>() {
                        Ok(f) if (0.0..1.0).contains(&f) => Some(f),
                        _ => return "! day, dusk, night, dawn, 0-1 or +days".into(),
                    },
                };
                if let Some(f) = set {
                    self.time = day as f32 * DAY + f * DAY;
                }
                self.time_line()
            }
            "season" => {
                let s = match a.first().copied() {
                    None => None,
                    Some("spring") => Some(0),
                    Some("summer") => Some(1),
                    Some("autumn") | Some("fall") => Some(2),
                    Some("winter") => Some(3),
                    // the cherries flower in the first weeks of spring
                    Some("blossom") => Some(0),
                    Some(s) => return format!("! no season '{s}'"),
                };
                if let Some(s) = s {
                    self.go_to_season(s);
                }
                let day = crate::sim::Sim::day(self.time);
                format!("{}: {}", self.sim.season(day), self.time_line())
            }
            "hail" => {
                self.dev.hail = !self.dev.hail;
                if self.dev.hail {
                    "every storm hails (weather storm to see it)".into()
                } else {
                    "hail only now and then".into()
                }
            }
            "quake" => {
                let p = num::<f32>(a.first()).unwrap_or(1.0).clamp(0.2, 2.0);
                let (x, y) = (self.ents[0].x + 2.0, self.ents[0].y + 1.0);
                self.start_quake(x, y, p);
                format!("an earthquake, power {p}")
            }
            "worm" => self.call_worm(),
            "hill" | "grumholm" => self.hill_cmd(a),
            "tornado" => {
                let d = num::<f32>(a.first()).unwrap_or(12.0).clamp(3.0, 60.0);
                self.spawn_twister(d);
                format!("a tornado, {d} tiles off")
            }
            "strike" => {
                let (x, y) = self.ents[0].tile();
                self.strike_at(x + 2, y);
                "crack!".into()
            }
            "carriage" | "car" => {
                use crate::bake::carriage::{PHAETON, TRACTION};
                let (x, y) = self.ents[0].tile();
                match a.first().copied() {
                    Some("course") => {
                        self.set_out_course();
                        return "the Proving Ground is set out again".into();
                    }
                    _ if self.map.realm(x, y) != crate::world::R_VELA => {
                        return "carriages go only in Velaquara (tp proving ground)".into();
                    }
                    _ if self.pl.driving.is_some() => {
                        return "get down from this one first".into();
                    }
                    _ => {}
                }
                let m = match a.first().copied() {
                    Some("traction" | "engine" | "hauler") => TRACTION,
                    _ => PHAETON,
                };
                match self.spawn_car(m) {
                    Some(_) => format!(
                        "a {} of thy own stands beside thee: tap it to climb aboard",
                        carriage::SPECS[m].name
                    ),
                    None => "no room for it here".into(),
                }
            }
            "festival" | "feast" => {
                if a.first() == Some(&"off") {
                    (self.dev.feast, self.dev.fete) = (false, None);
                    return "the celebrations are left to their own days".into();
                }
                let what = a.first().copied().unwrap_or("lamps");
                if what != "lamps" {
                    return self.fete_begin(what);
                }
                self.dev.fete = None;
                self.dev.feast = true;
                self.dev.blood = false;
                let mut day = crate::sim::Sim::day(self.time);
                self.time = day as f32 * DAY + 0.585 * DAY;
                while self.blood_moon_day() {
                    day += 1;
                    self.time = day as f32 * DAY + 0.585 * DAY;
                }
                self.force_weather = Some(sky::Weather::Clear);
                let went = self.dev_tp(feast::SEAT.0, feast::SEAT.1);
                if went.starts_with('!') {
                    return went;
                }
                "the Night of Lamps, at Kanakpur (festival off: leave it to the full moon)".into()
            }
            "calendar" => {
                let v = self.fetes_ahead();
                let say =
                    |(k, sub, _): (usize, String, bool)| format!("{}: {sub}", fetes::FETES[k].name);
                v.into_iter().map(say).collect::<Vec<_>>().join("\n")
            }
            "bloodmoon" => {
                self.dev.blood = !self.dev.blood;
                self.touch_ui();
                if self.dev.blood {
                    "the moon will rise red tonight".into()
                } else {
                    "the red moon is left to its own nights".into()
                }
            }
            "weather" => {
                use sky::Weather;
                let w = match a.first().copied() {
                    None => {
                        let (w, k) = self.weather();
                        let word = if w.word().is_empty() || k <= 0.0 {
                            "clear"
                        } else {
                            w.word()
                        };
                        return format!(
                            "{word} ({:.0}%){}",
                            k * 100.0,
                            if self.force_weather.is_some() {
                                ", forced"
                            } else {
                                ""
                            }
                        );
                    }
                    Some("auto") | Some("off") => None,
                    Some("clear") => Some(Weather::Clear),
                    Some("rain") => Some(Weather::Rain),
                    Some("storm") => Some(Weather::Storm),
                    Some("fog") => Some(Weather::Fog),
                    Some("snow") => Some(Weather::Snow),
                    Some(s) => return format!("! no weather '{s}'"),
                };
                self.force_weather = w;
                format!("weather {}", a[0])
            }
            "zoom" => match num::<f32>(a.first()) {
                Some(z) if (0.25..=4.0).contains(&z) => {
                    self.zoom_mul = z;
                    self.apply_zoom();
                    format!("zoom ×{z}")
                }
                Some(_) => "! between 0.25 and 4".into(),
                None => format!("zoom ×{}", self.zoom_mul),
            },
            "near" => {
                let r: f32 = num(a.first()).unwrap_or(10.0);
                let (px, py) = (self.ents[0].x, self.ents[0].y);
                let mut v: Vec<(f32, String)> = self.ents[1..]
                    .iter()
                    .filter(|e| !e.dead && e.dist(px, py) <= r)
                    .map(|e| {
                        let kind = match e.k {
                            EK::Mon(m) => MONS[m].id.to_string(),
                            EK::Npc(_) => "npc".into(),
                            _ => "other".into(),
                        };
                        (
                            e.dist(px, py),
                            format!(
                                "#{} {} [{kind}] hp {}/{} at {:.0} {:.0}",
                                e.id, e.name, e.hp, e.mhp, e.x, e.y
                            ),
                        )
                    })
                    .collect();
                v.sort_by(|a, b| a.0.total_cmp(&b.0));
                if v.is_empty() {
                    format!("nothing within {r}")
                } else {
                    v.into_iter().map(|x| x.1).collect::<Vec<_>>().join("\n")
                }
            }
            "caravans" | "caravan" => self.caravan_console(a),
            "economy" | "market" => self.economy_console(a),
            "witch" => self.witch_console(a),
            "folk" => self.folk_console(a),
            "fates" => self.fates_console(a),
            "streets" => self.streets_console(a),
            "rounds" => self.rounds_console(),
            "thief" => self.thieves_console(a),
            "crow" => self.crow_console(a),
            "doings" => self.doings_console(a),
            "watch" => self.watch_console(),
            "bowl" => self.pit_console(a),
            "powers" => self.powers_console(a),
            "moss" => self.moss_console(),
            "revel" => self.revel_console(),
            "race" => self.race_console(a.first().copied().unwrap_or("")),
            "mammoth" => self.mammoth_console(a.first().copied().unwrap_or("")),
            "fury" => {
                self.fury = fury::Fury {
                    known: true,
                    lifted: -1,
                    ..Default::default()
                };
                self.hud_ver += 1;
                "the fury is thine: the V key, or its button when at war".into()
            }
            "seed" => format!("seed {}", self.seed),
            "studio" | "build" => self.studio_console(a),
            "quest" | "quests" => self.quest_console(a),
            "lua" => self.lua_console(rest),
            _ => format!("! unknown command '{c}' (try: help)"),
        }
    }

    /// The caravans and boats of China (`game/cargo.rs`).
    fn caravan_console(&mut self, a: &[&str]) -> String {
        let mut rows = self.van_rows();
        rows.extend(self.cargo_rows());
        match a.first() {
            None if rows.is_empty() => "none under way here (they go by day)".into(),
            None => (rows.iter().enumerate())
                .map(|(k, (_, what, (x, y)))| format!("{} {what} at {x:.0} {y:.0}", k + 1))
                .collect::<Vec<_>>()
                .join("\n"),
            Some(&"ambush") => self.ambush_now(),
            Some(n) => {
                let k = n.parse::<usize>().unwrap_or(0).wrapping_sub(1);
                match rows.get(k) {
                    Some((_, what, (x, y))) => {
                        let (x, y) = (x.round() as i32, y.round() as i32);
                        self.dev_tp(x, y);
                        what.clone()
                    }
                    None => format!("! there are {} of them", rows.len()),
                }
            }
        }
    }

    /// The books of the towns (`economy.rs`), and ways to upset them.
    fn economy_console(&mut self, a: &[&str]) -> String {
        use crate::economy::{name, region_of, there, TOWNS, TOWN_NAMES};
        let (x, y) = self.ents[0].tile();
        let here = self.map.trade_region(x, y).unwrap_or(1);
        let town = |q: Option<&&str>| {
            let q = q?.to_lowercase();
            (0..TOWNS).filter(|&t| there(t)).find(|&t| {
                (TOWN_NAMES.get(t)).is_some_and(|n| n.to_lowercase().starts_with(&q))
                    || name(t)
                        .trim_start_matches("the ")
                        .to_lowercase()
                        .starts_with(&q)
            })
        };
        let e = &mut self.sim.economy;
        match a.first() {
            None => e.books(|t| region_of(t) == here),
            Some(&"council" | &"councils") => e.councils(|t| region_of(t) == here),
            Some(&w @ ("shut" | "open")) => match town(a.get(1)) {
                Some(t) => {
                    e.shut[t] = w == "shut";
                    format!("the roads to {} are {w}", name(t))
                }
                None => format!("! {w} which town?"),
            },
            // (in hundredths of what it would have when neither rich nor poor)
            Some(&"purse") => {
                match (town(a.get(1)), a.get(2).and_then(|n| n.parse::<f32>().ok())) {
                    (Some(t), Some(n)) if n.is_finite() => {
                        let par = crate::economy::book().par(t);
                        e.towns[t].gold = par * (n / 100.0).clamp(-0.7, 8.0);
                        format!("{} has {:.0} gold", name(t), e.towns[t].gold)
                    }
                    _ => "! economy purse <town> <percent of the usual, or below 0 in debt>".into(),
                }
            }
            Some(&"calm") => {
                e.troubles.clear();
                "all is well".into()
            }
            Some(&"trouble") => {
                use crate::economy::KINDS;
                let ids: Vec<&str> = KINDS.iter().map(|k| k.id).collect();
                let Some(k) = (a.get(1)).and_then(|q| ids.iter().position(|i| i.starts_with(q)))
                else {
                    return format!("which? {}", ids.join(", "));
                };
                // (where it may be: in the town named, or the first there is)
                let t = town(a.get(2));
                let at = (KINDS[k].at.iter())
                    .find(|w| match t {
                        Some(t) => w.0 == t || w.1 == t,
                        None => region_of(w.0) == here,
                    })
                    .unwrap_or(&KINDS[k].at[0]);
                let days = (a.iter().skip(2))
                    .find_map(|n| n.parse().ok())
                    .unwrap_or(KINDS[k].days.0)
                    .clamp(1, 100);
                (e.begin((k, at.0, at.1), days)).unwrap_or("! there is that already".into())
            }
            Some(&"run") => {
                let n = a.get(1).and_then(|n| n.parse().ok()).unwrap_or(1i64);
                let n = n.clamp(1, 3600);
                let mut told = e.ahead(n);
                let more = told.len().saturating_sub(8);
                told.drain(..more);
                told.push(e.books(|t| region_of(t) == here));
                told.join("\n")
            }
            t => match town(t) {
                Some(t) => e.table(Some(t)),
                None => {
                    let all: Vec<String> = (0..TOWNS).filter(|&t| there(t)).map(name).collect();
                    format!("! no such town ({})", all.join(", "))
                }
            },
        }
    }

    fn time_line(&self) -> String {
        let day = crate::sim::Sim::day(self.time);
        let f = (self.time / DAY).fract();
        let part = match f {
            f if f < 0.5 => "day",
            f if f < 4.0 / 6.0 => "dusk",
            f if f < 5.0 / 6.0 => "night",
            _ => "dawn",
        };
        format!("day {day}, {part} ({f:.2}) · {}", self.sim.date_str(day))
    }

    /// The named place whose name best fits `q`: an exact name, then one it
    /// starts, then one it is part of.
    pub(super) fn find_place(&self, q: &str) -> Option<(&'static str, i32, i32)> {
        let q = q.to_lowercase();
        let pois = &self.map.pois;
        let by = |f: &dyn Fn(&str) -> bool| pois.iter().find(|p| f(&p.0.to_lowercase())).copied();
        by(&|n| n == q)
            .or_else(|| by(&|n| n.starts_with(&q)))
            .or_else(|| by(&|n| n.contains(&q)))
    }

    /// Set the player down at (or nearest open ground to) a tile.
    pub(super) fn dev_tp(&mut self, x: i32, y: i32) -> String {
        if self.pl.driving.is_some() {
            self.alight_car(true);
        }
        if !(0..W).contains(&x) || !(0..crate::world::H).contains(&y) {
            return format!("! off the map (0-{} × 0-{})", W - 1, crate::world::H - 1);
        }
        let mut to = None;
        'find: for ring in 0i32..12 {
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    if dx.abs().max(dy.abs()) != ring {
                        continue;
                    }
                    let (nx, ny) = (x + dx, y + dy);
                    if self.map.passable(nx, ny) && !self.occupied(nx, ny, 0) {
                        to = Some((nx, ny));
                        break 'find;
                    }
                }
            }
        }
        let Some((tx, ty)) = to else {
            return "! no open ground near there".into();
        };
        self.cancel_activity();
        self.studio.fl = 0;
        self.fold_boat();
        let followers: Vec<usize> = self
            .pets()
            .into_iter()
            .filter(|&i| self.ents[i].pet == pets::P_FOLLOW)
            .collect();
        let p = &mut self.ents[0];
        p.x = tx as f32;
        p.y = ty as f32;
        p.fl = 0;
        p.path.clear();
        p.combat.target = 0;
        self.pl.chase = false;
        self.pl.pending = Pending::None;
        self.dest = None;
        if self.studio.on {
            self.studio_centre();
        } else {
            self.snap_camera();
        }
        for i in followers {
            self.heel(i);
        }
        self.isle_seen = None;
        format!(
            "at {tx} {ty} in {}",
            REALM_NAMES[self.map.realm(tx, ty) as usize]
        )
    }

    /// Ways to finish a console line: whole lines, each ending where the
    /// completion stops.
    pub fn console_complete(&self, line: &str) -> Vec<String> {
        let ends_space = line.ends_with(' ');
        let a: Vec<&str> = line.split_whitespace().collect();
        let mut out = vec![];
        if a.is_empty() || (a.len() == 1 && !ends_space) {
            let q = a.first().copied().unwrap_or("").to_lowercase();
            for (n, _, _) in COMMANDS {
                if n.starts_with(&q) {
                    out.push(format!("{n} "));
                }
            }
            return out;
        }
        let c = a[0].to_lowercase();
        let head = |n: usize| a[..n].join(" ") + " ";
        // which word is being written, and what it may be
        let (k, q) = if ends_space {
            (a.len(), String::new())
        } else {
            (a.len() - 1, a[a.len() - 1].to_lowercase())
        };
        let words: Vec<String> = match (c.as_str(), k) {
            ("give" | "item" | "items", 1) => ITEMS.iter().map(|d| d.id.to_string()).collect(),
            ("spawn" | "summon" | "mons", 1) => MONS.iter().map(|d| d.id.to_string()).collect(),
            ("skill", 1) => {
                let mut v: Vec<String> = SKILL_ID.iter().map(|s| s.to_string()).collect();
                v.push("all".into());
                v
            }
            ("stat", 1) => ["str", "dex", "int", "all"].map(String::from).to_vec(),
            ("carriage", 1) => ["phaeton", "traction", "course"].map(String::from).to_vec(),
            ("time", 1) => ["day", "noon", "dusk", "night", "dawn", "+1"]
                .map(String::from)
                .to_vec(),
            ("festival", 1) => {
                let keys = fetes::FETES.iter().map(|f| f.key.to_string());
                keys.chain(["off".to_string()]).collect()
            }
            ("season", 1) => ["spring", "summer", "autumn", "winter", "blossom"]
                .map(String::from)
                .to_vec(),
            ("weather", 1) => ["clear", "rain", "storm", "fog", "snow", "auto"]
                .map(String::from)
                .to_vec(),
            ("studio" | "build", 1) => ["off", "info", "export", "import", "reset"]
                .map(String::from)
                .to_vec(),
            ("quest" | "quests", 1) => ["log", "reset", "stage", "end"].map(String::from).to_vec(),
            ("house", 1) => ["build", "go"].map(String::from).to_vec(),
            ("help", 1) => COMMANDS.iter().map(|c| c.0.to_string()).collect(),
            ("tp" | "goto" | "teleport" | "places", _) => {
                // place names have spaces: match the whole rest of the line
                let rest = line[a[0].len()..].trim_start().to_lowercase();
                for (n, _, _) in &self.map.pois {
                    if n.to_lowercase().starts_with(&rest) {
                        out.push(format!("{} {n}", a[0]));
                    }
                }
                if rest.is_empty() || "gate".starts_with(&rest) {
                    out.push(format!("{} gate ", a[0]));
                }
                if self.pl.house.is_some() && (rest.is_empty() || "house".starts_with(&rest)) {
                    out.push(format!("{} house", a[0]));
                }
                return out;
            }
            _ => vec![],
        };
        for w in words {
            if w.starts_with(&q) {
                out.push(format!("{}{w} ", head(k)));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.created = true;
        g
    }

    #[test]
    fn help_lists_every_command() {
        let mut g = game();
        let h = g.console("help");
        for (n, _, _) in COMMANDS {
            assert!(h.contains(n), "{n} missing from help");
        }
        assert!(g.console("nonsense").starts_with('!'));
    }

    #[test]
    fn give_gold_skill_stat_and_spells() {
        let mut g = game();
        let ii = item_idx(ITEMS[1].id);
        let before = g.pl.count(ii);
        g.console(&format!("give {} 3", ITEMS[1].id));
        assert!(g.pl.count(ii) >= before + 1);
        g.console("gold 12345");
        assert_eq!(g.pl.gold, 12345);
        g.console("skill magery 87.5");
        assert_eq!(g.pl.skills[MAGERY], 875);
        g.console("stat str 90");
        assert_eq!(g.pl.str_, 90);
        assert_eq!(g.ents[0].mhp, g.pl.mhp());
        g.console("spells");
        assert!(g.pl.has_book());
        assert!(g.pl.spells != 0);
    }

    #[test]
    fn teleport_spawn_kill() {
        let mut g = game();
        let (n, x, y) = g.map.pois[0];
        let r = g.console(&format!("tp {}", n.to_lowercase()));
        assert!(!r.starts_with('!'), "{r}");
        let (px, py) = g.ents[0].tile();
        assert!((px - x).abs() <= 12 && (py - y).abs() <= 12);
        let r = g.console("tp 10 10");
        assert!(!r.starts_with('!'), "{r}");
        let hostile = MONS.iter().find(|m| m.karma < 0 && !m.passive).unwrap().id;
        let before = g.ents.len();
        g.console(&format!("spawn {hostile} 3"));
        assert_eq!(g.ents.len(), before + 3);
        let r = g.console("kill 10");
        assert!(r.starts_with(char::is_numeric), "{r}");
        assert!(g.ents[before..].iter().all(|e| e.dead));
    }

    #[test]
    fn god_keeps_harm_away() {
        let mut g = game();
        g.console("god");
        let hp = g.ents[0].hp;
        g.damage_player_for_test(25);
        assert_eq!(g.ents[0].hp, hp);
        g.console("god");
        g.damage_player_for_test(5);
        assert!(g.ents[0].hp < hp);
        g.console("heal");
        assert_eq!(g.ents[0].hp, g.ents[0].mhp);
    }

    #[test]
    fn time_and_weather() {
        let mut g = game();
        g.console("time night");
        assert!(g.console("time").contains("night"));
        g.console("weather storm");
        assert!(matches!(g.weather().0, sky::Weather::Storm));
        g.console("weather auto");
        assert!(g.force_weather.is_none());
        // the seasons come round in turn, each from its first day, the hour kept
        let hour = g.time.rem_euclid(DAY);
        for s in ["summer", "autumn", "winter", "spring", "winter"] {
            assert!(g.console(&format!("season {s}")).starts_with(s));
            let day = crate::sim::Sim::day(g.time);
            assert_ne!(g.sim.season(day - 1), s);
            assert!((g.time.rem_euclid(DAY) - hour).abs() < 0.5);
        }
        assert!(g.console("season monsoon").starts_with('!'));
    }

    #[test]
    fn completion() {
        let g = game();
        assert!(g.console_complete("sp").contains(&"spawn ".to_string()));
        assert!(g
            .console_complete("weather st")
            .contains(&"weather storm ".to_string()));
        let n = g.map.pois[0].0;
        let c = g.console_complete(&format!("tp {}", &n[..3]));
        assert!(c.iter().any(|l| l.ends_with(n)), "{c:?}");
    }
}
