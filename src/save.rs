//! Plain-text save format (key=value lines). No external crates.
use crate::data::*;
use crate::game::*;

fn items_str(v: &[Item]) -> String {
    v.iter().map(item_str).collect::<Vec<_>>().join(";")
}
fn item_str(i: &Item) -> String {
    format!(
        "{}*{}*{}*{}*{}*{}",
        ITEMS[i.id].id, i.qty, i.blessed as u8, i.exc as u8, i.magic, i.cursed
    )
}
fn parse_item(s: &str) -> Option<Item> {
    let p: Vec<&str> = s.split('*').collect();
    let id = try_item_idx(p.first()?)?;
    Some(Item {
        id,
        qty: p.get(1)?.parse().ok()?,
        blessed: p.get(2) == Some(&"1"),
        exc: p.get(3) == Some(&"1"),
        magic: p.get(4).and_then(|m| m.parse().ok()).unwrap_or(0).min(5),
        cursed: p.get(5).and_then(|m| m.parse().ok()).unwrap_or(0).min(2),
    })
}
fn parse_items(s: &str) -> Vec<Item> {
    s.split(';')
        .filter(|x| !x.is_empty())
        .filter_map(parse_item)
        .collect()
}

pub fn save_seed(s: &str) -> Option<u32> {
    s.lines()
        .find_map(|l| l.strip_prefix("seed="))
        .and_then(|v| v.parse().ok())
}

impl Game {
    /// Where the player's body is, wherever they look from.
    fn where_body(&self) -> (f32, f32, u8) {
        let p = &self.ents[0];
        (self.studio.back)
            .or(self.crow.as_ref().map(|c| c.back))
            .unwrap_or((p.x, p.y, p.fl))
    }
    pub fn save(&self) -> String {
        let pl = &self.pl;
        let p = &self.ents[0];
        let sk: Vec<String> = pl.skills.iter().map(|v| v.to_string()).collect();
        let mut o = String::new();
        let mut kv = |k: &str, v: String| {
            o.push_str(k);
            o.push('=');
            o.push_str(&v.replace('\n', " "));
            o.push('\n');
        };
        kv("v", "3".into());
        kv("seed", self.seed.to_string());
        kv("name", pl.name.clone());
        kv("female", (pl.female as u8).to_string());
        kv(
            "hair",
            HAIR.iter()
                .position(|&h| h == pl.hair)
                .unwrap_or(0)
                .to_string(),
        );
        kv("stats", format!("{},{},{}", pl.str_, pl.dex, pl.int_));
        kv("skills", sk.join(","));
        kv("gold", pl.gold.to_string());
        kv("bank_gold", pl.bank_gold.to_string());
        for v in &pl.vans {
            kv("van", v.save());
        }
        kv("elves", pl.elves.save());
        kv("hearts", self.hearts_line());
        kv("thieves", self.thieves_line());
        kv("watch", self.watch_line());
        kv("bowl", self.pit_line());
        kv("fury", self.fury_line());
        kv("mammoth", self.mam_line());
        kv("hill", self.hill_line());
        kv("race", self.race_line());
        kv("alchemy", self.alchemy_line());
        kv("revel", self.revel_line());
        kv("thrones", self.thrones_line());
        kv("teller", self.teller_line());
        kv("lives", self.lives_line());
        if let Some(r) = &self.rival {
            kv("rival", r.save());
        }
        kv("karma", pl.karma.to_string());
        kv("fame", pl.fame.to_string());
        kv("kills", pl.kills.to_string());
        kv("lines", pl.lines_best.to_string());
        kv("read", self.read_line());
        if let Some(id) = self.tales.seek {
            kv("seek", id.to_string());
        }
        kv("dice", (pl.dice_log as u8).to_string());
        kv("spells", pl.spells.to_string());
        kv("ghost", (pl.ghost as u8).to_string());
        kv("quests", self.quests.save_line());
        for l in self.tale_lines() {
            kv("tale", l);
        }
        for l in self.growth_lines() {
            kv("grown", l);
        }
        kv("pets", self.pets_line());
        let emptied = self.emptied_under_chests();
        if !emptied.is_empty() {
            kv(
                "uchest",
                emptied
                    .iter()
                    .map(|k| k.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        if let Some(n) = &self.nemesis {
            kv("nemesis", n.save_line());
        }
        if !self.robbed.is_empty() {
            kv("robbed", self.robbed_line());
        }
        if pl.rot > 0.0 {
            kv("rot", format!("{:.3}", pl.rot));
        }
        if pl.kiss > 0.0 {
            kv("kiss", format!("{:.1}", pl.kiss));
        }
        if let Some((k, d)) = pl.fairing {
            kv("fairing", format!("{k},{d}"));
        }
        if let Some(d) = pl.lamp_day {
            kv("lampday", d.to_string());
        }
        if pl.tips != [0; crate::game::shows::HOUSES] {
            kv("tips", pl.tips.map(|n| n.to_string()).join(","));
        }
        if pl.vampire {
            kv("vampire", "1".into());
        }
        if self.count_slain {
            kv("count", "slain".into());
        }
        if let Some(d) = pl.dust_day {
            kv("dust", d.to_string());
        }
        if let Some(d) = pl.blessed_day {
            kv("blessed", d.to_string());
        }
        if pl.atoned.1 > 0 {
            kv("atoned", format!("{},{}", pl.atoned.0, pl.atoned.1));
        }
        if let Some((x, y)) = self.pl.house {
            kv("house", format!("{x},{y}"));
            if !pl.furniture.is_empty() {
                kv(
                    "furn",
                    crate::game::carpentry::furniture_line(&pl.furniture),
                );
            }
        }
        if pl.sailing {
            kv("sail", "1".into());
        }
        if let Some((x, y)) = self.pl.rune {
            kv("rune", format!("{x},{y}"));
        }
        kv(
            "lamp",
            format!(
                "{:.0},{},{}",
                pl.lamp_fuel, pl.lamp_off as u8, pl.starlamp as u8
            ),
        );
        kv("pos", {
            // (in the build studio the player waits where they left off)
            let (x, y, _) = self.where_body();
            format!("{},{}", x.round() as i32, y.round() as i32)
        });
        kv("floor", self.where_body().2.to_string());
        kv("hp", p.hp.to_string());
        kv("mana", p.mana.to_string());
        kv("time", (self.time as i64).to_string());
        kv("zoom", format!("{:.3}", self.zoom_mul));
        for (k, v) in self.sim.save_lines() {
            kv(k, v);
        }
        kv("pack", items_str(&pl.pack));
        kv("bank", items_str(&pl.bank));
        kv(
            "weapon",
            pl.weapon.as_ref().map(item_str).unwrap_or_default(),
        );
        kv(
            "shield",
            pl.shield.as_ref().map(item_str).unwrap_or_default(),
        );
        kv("armor", pl.armor.as_ref().map(item_str).unwrap_or_default());
        if let Some(h) = &pl.horse {
            kv(
                "horse",
                format!(
                    "{},{},{}",
                    h.coat,
                    pl.riding as u8,
                    h.name.replace(',', " ")
                ),
            );
            if h.elephant {
                kv(
                    "steed",
                    if h.mammoth { "mammoth" } else { "elephant" }.to_string(),
                );
            }
            if let Some(i) = self.my_horse() {
                let (x, y) = self.ents[i].tile();
                kv("horsepos", format!("{},{}", x, y));
            }
        }
        // the steam carriage: its model, what the works ask for it, and
        // where it stands (`game/carriage.rs`)
        if let Some(o) = pl.carriage {
            let (x, y, th) = self
                .my_car()
                .map(|k| {
                    let c = &self.garage.cars[k];
                    (c.x, c.y, c.th)
                })
                .unwrap_or((0.0, 0.0, 0.0));
            kv(
                "carriage",
                format!("{},{},{:.2},{:.2},{:.3}", o.model, o.works, x, y, th),
            );
        }
        if let Some(c) = self.corpses.iter().find(|c| c.player) {
            kv(
                "corpse",
                format!("{},{},{}|{}", c.x, c.y, c.gold, items_str(&c.items)),
            );
        }
        o
    }

    pub fn load(&mut self, s: &str) -> bool {
        let mut pl = Pl::new();
        let mut pos = self.map.start;
        let mut floor: u8 = 0;
        let (mut hp, mut mana) = (1, 0);
        let mut ok = false;
        let mut corpse: Option<(i32, i32, i64, Vec<Item>)> = None;
        let mut horse_pos: Option<(i32, i32)> = None;
        let mut car_at: Option<(f32, f32, f32)> = None;
        let mut steed = String::new();
        let mut ver = 1;
        let mut lamp = false;
        let mut quests = None;
        let mut tales = vec![];
        let mut seek = None;
        let mut grown: Vec<String> = vec![];
        let mut pets = String::new();
        let mut uchest: Vec<usize> = vec![];
        let mut nemesis = None;
        let mut hearts = crate::game::hearts::Hearts::default();
        let mut thieves = crate::game::thieves::Thieves::default();
        let mut watch = crate::game::watch::Watch::default();
        let mut pit = crate::game::pit::Pit::default();
        let mut fury = crate::game::fury::Fury::default();
        let mut mam = crate::game::mammoth::Mam::default();
        let mut hill = crate::game::hill::Hill::default();
        let mut race = (crate::game::race::Race::default(), 0);
        let mut revel = crate::game::revel::Revel::default();
        let mut thrones = crate::game::thrones::Thrones::default();
        let mut teller = crate::game::teller::Teller::default();
        let mut rival = None;
        let mut lives = crate::game::lives::Lives::default();
        let mut robbed = vec![];
        let mut count_slain = false;
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            if self.sim.load_line(k, v) {
                continue;
            }
            let nums = |v: &str| {
                v.split(',')
                    .map(|x| x.trim().parse::<i32>().unwrap_or(0))
                    .collect::<Vec<_>>()
            };
            match k {
                "v" => ver = v.parse().unwrap_or(1),
                "name" => {
                    pl.name = v.to_string();
                    ok = true;
                }
                "female" => pl.female = v == "1",
                "hair" => pl.hair = HAIR[v.parse::<usize>().unwrap_or(0) % HAIR.len()],
                "stats" => {
                    let n = nums(v);
                    if n.len() == 3 {
                        pl.str_ = n[0].clamp(1, 100);
                        pl.dex = n[1].clamp(1, 100);
                        pl.int_ = n[2].clamp(1, 100);
                    }
                }
                "skills" => {
                    for (i, x) in nums(v).into_iter().enumerate().take(N_SKILLS) {
                        pl.skills[i] = x.clamp(0, 1000);
                    }
                }
                "gold" => pl.gold = v.parse().unwrap_or(0),
                "bank_gold" => pl.bank_gold = v.parse().unwrap_or(0),
                "karma" => pl.karma = v.parse().unwrap_or(0),
                "fame" => pl.fame = v.parse().unwrap_or(0),
                "kills" => pl.kills = v.parse().unwrap_or(0),
                "lines" => pl.lines_best = v.parse().unwrap_or(0).max(0),
                "read" => pl.read = Game::read_of(v),
                "seek" => seek = v.parse().ok(),
                "dice" => pl.dice_log = v != "0",
                "spells" => pl.spells = v.parse().unwrap_or(0),
                "ghost" => pl.ghost = v == "1",
                "tale" => tales.push(v.to_string()),
                "grown" => grown.push(v.to_string()),
                "van" => {
                    if pl.vans.len() < vans::MOST {
                        pl.vans.extend(vans::Van::load_line(v));
                    }
                }
                "elves" => pl.elves = crate::game::elftrade::Elves::load_line(v),
                "quests" => quests = Some(quests::Quests::load_line(v)),
                "pets" => pets = v.to_string(),
                "uchest" => uchest = v.split(',').filter_map(|x| x.parse().ok()).collect(),
                "sail" => pl.sailing = v == "1",
                "rune" => {
                    let n: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                    if n.len() == 2 {
                        pl.rune = Some((n[0], n[1]));
                    }
                }
                "furn" => pl.furniture = crate::game::carpentry::load_furniture(v),
                "nemesis" => nemesis = crate::game::nemesis::Nemesis::load_line(v),
                "robbed" => robbed = Game::load_robbed(v),
                "blessed" => pl.blessed_day = v.parse().ok(),
                "dust" => pl.dust_day = v.parse().ok(),
                "hearts" => hearts = Game::hearts_from(v),
                "thieves" => thieves = Game::thieves_from(v),
                "watch" => watch = Game::watch_from(v),
                "bowl" => pit = Game::pit_from(v),
                "fury" => fury = Game::fury_from(v),
                "mammoth" => mam = Game::mam_from(v),
                "hill" => hill = Game::hill_from(v),
                "race" => race = Game::race_from(v),
                "alchemy" => Game::alchemy_from(&mut pl, v),
                "revel" => revel = Game::revel_from(v),
                "thrones" => thrones = Game::thrones_from(v),
                "lives" => lives = Game::lives_from(v),
                "rival" => rival = crate::game::rival::Rival::load(v),
                "teller" => teller = Game::teller_from(v),
                "kiss" => {
                    pl.kiss = v
                        .parse::<f32>()
                        .unwrap_or(0.0)
                        .clamp(0.0, crate::game::vampire::TURN_T)
                }
                "fairing" => {
                    pl.fairing = (v.split_once(','))
                        .and_then(|(k, d)| Some((k.parse().ok()?, d.parse().ok()?)));
                }
                "lampday" => pl.lamp_day = v.parse().ok(),
                "tips" => {
                    for (n, x) in pl.tips.iter_mut().zip(v.split(',')) {
                        *n = x.parse().unwrap_or(0);
                    }
                }
                "vampire" => pl.vampire = v == "1",
                "count" => count_slain = v == "slain",
                "atoned" => {
                    let f: Vec<i64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                    if f.len() == 2 {
                        pl.atoned = (f[0], f[1].clamp(0, 255) as u8);
                    }
                }
                "rot" => {
                    pl.rot = v
                        .parse::<f32>()
                        .unwrap_or(0.0)
                        .clamp(0.0, crate::game::rot::DEEP)
                }
                "house" => {
                    let n: Vec<i32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                    if n.len() == 2 {
                        pl.house = Some((n[0], n[1]));
                    }
                }
                "lamp" => {
                    lamp = true;
                    let mut f = v.split(',');
                    pl.lamp_fuel = f
                        .next()
                        .and_then(|x| x.parse::<f32>().ok())
                        .unwrap_or(0.0)
                        .clamp(0.0, lamp::FLASK);
                    pl.lamp_off = f.next() == Some("1");
                    pl.starlamp = f.next() == Some("1");
                }
                "pos" => {
                    let n = nums(v);
                    if n.len() == 2 {
                        pos = (n[0], n[1]);
                    }
                }
                "floor" => floor = v.parse().unwrap_or(0),
                "hp" => hp = v.parse().unwrap_or(1),
                "mana" => mana = v.parse().unwrap_or(0),
                "time" => self.time = v.parse::<f32>().unwrap_or(60.0),
                "zoom" => self.zoom_mul = v.parse::<f32>().unwrap_or(1.0).clamp(0.5, 2.5),
                "pack" => pl.pack = parse_items(v),
                "bank" => pl.bank = parse_items(v),
                "weapon" => pl.weapon = parse_item(v),
                "shield" => pl.shield = parse_item(v),
                "armor" => pl.armor = parse_item(v),
                "horse" => {
                    let mut it = v.splitn(3, ',');
                    let coat = it.next().and_then(|c| c.parse::<u8>().ok()).unwrap_or(0);
                    let riding = it.next() == Some("1");
                    let name = it.next().unwrap_or("").trim();
                    pl.horse = Some(Steed {
                        name: if name.is_empty() {
                            HORSE_NAMES[0].to_string()
                        } else {
                            name.chars().take(20).collect()
                        },
                        coat: coat % HORSE_COATS.len() as u8,
                        elephant: false,
                        mammoth: false,
                    });
                    pl.riding = riding;
                }
                "steed" => steed = v.to_string(),
                "carriage" => {
                    let n: Vec<&str> = v.split(',').collect();
                    if n.len() == 5 {
                        let model: usize = n[0].parse().unwrap_or(0);
                        let works: i64 = n[1].parse().unwrap_or(0);
                        let f = |s: &str| s.parse::<f32>().unwrap_or(0.0);
                        if model < crate::game::carriage::SPECS.len() {
                            pl.carriage = Some(crate::game::carriage::Owned {
                                model,
                                works: works.max(0),
                            });
                            if works == 0 {
                                car_at = Some((f(n[2]), f(n[3]), f(n[4])));
                            }
                        }
                    }
                }
                "horsepos" => {
                    let n = nums(v);
                    if n.len() == 2 {
                        horse_pos = Some((n[0], n[1]));
                    }
                }
                "corpse" => {
                    if let Some((head, its)) = v.split_once('|') {
                        let n: Vec<i64> = head.split(',').map(|x| x.parse().unwrap_or(0)).collect();
                        if n.len() == 3 {
                            corpse = Some((n[0] as i32, n[1] as i32, n[2], parse_items(its)));
                        }
                    }
                }
                _ => {}
            }
        }
        // a save from before the desert: the Void lay 80 rows further north
        if ver < 2 {
            let shift = |p: &mut (i32, i32)| {
                if p.1 >= crate::world::OLD_VOID_Y0 {
                    p.1 += crate::world::VOID_Y0 - crate::world::OLD_VOID_Y0;
                }
            };
            shift(&mut pos);
            if let Some(h) = horse_pos.as_mut() {
                shift(h);
            }
            if let Some(cp) = corpse.as_mut() {
                let mut p = (cp.0, cp.1);
                shift(&mut p);
                (cp.0, cp.1) = p;
            }
        }
        // and from before China had a band of its own (`world/china.rs`)
        if ver < 3 {
            let to = |p: &mut (i32, i32)| *p = crate::world::china::moved(p.0, p.1);
            to(&mut pos);
            for p in [&mut horse_pos, &mut pl.rune, &mut pl.house] {
                if let Some(p) = p.as_mut() {
                    to(p);
                }
            }
            if let Some(cp) = corpse.as_mut() {
                (cp.0, cp.1) = crate::world::china::moved(cp.0, cp.1);
            }
        }
        if !ok {
            return false;
        }
        // (before anyone is set down in one of them)
        self.load_growth(&grown);
        // a save from before lanterns were carried: hand one over, filled
        if !lamp {
            for (id, q) in [("lantern", 1), ("oil", 2)] {
                let id = item_idx(id);
                if pl.count(id) == 0 {
                    let mut it = Item::new(id, q);
                    it.blessed = true;
                    pl.add(it);
                }
            }
            pl.lamp_fuel = lamp::FLASK;
        }
        // a save from an older map may stand where it can no longer get out
        // (one saved up on a range's lower slopes stays there)
        let w = crate::world::Walker {
            fl: floor,
            doors: true,
            stairs: true,
            climb: true,
            sail: false,
        };
        let on_rock = self.map.tile(pos.0, pos.1) == crate::world::T_MOUNT;
        if !self.map.passable_as(pos.0, pos.1, w)
            || (floor == 0 && !on_rock && !self.map.reach[crate::world::idx(pos.0, pos.1)])
        {
            pos = self.map.start;
            floor = 0;
        }
        let mhp = pl.mhp();
        let mm = pl.mmana();
        let nm = pl.name.clone();
        let ghost = pl.ghost;
        if ghost {
            pl.riding = false;
        }
        if let Some(h) = &mut pl.horse {
            h.mammoth = steed == "mammoth";
            h.elephant = h.mammoth || steed == "elephant";
        }
        self.pl = pl;
        self.nemesis = nemesis;
        self.hearts = hearts;
        self.thieves = thieves;
        self.watch = watch;
        self.pit = pit;
        self.fury = fury;
        self.mam = mam;
        self.hill = hill;
        self.race = race.0;
        self.revel = revel;
        self.thrones = thrones;
        self.teller = teller;
        self.rival = rival;
        self.lives = lives;
        self.beside = Default::default();
        self.fates = Default::default();
        self.moss = Default::default();
        self.pl.gold += race.1;
        self.settle_herd();
        self.robbed = robbed;
        self.count_slain = count_slain;
        self.quests = quests.unwrap_or_default();
        self.tale_load(&tales);
        self.tales.seek = seek;
        self.empty_under_chests(&uchest);
        self.idol_fallen();
        let p = &mut self.ents[0];
        p.name = nm;
        p.x = pos.0 as f32;
        p.y = pos.1 as f32;
        p.fl = floor;
        p.path.clear();
        p.mhp = mhp;
        p.mmana = mm;
        p.hp = if ghost { 0 } else { hp.clamp(1, mhp) };
        p.mana = mana.clamp(0, mm);
        if let Some((x, y, gold, items)) = corpse {
            let id = self.nid();
            let name = format!("the corpse of {}", self.pl.name);
            self.corpses.push(Corpse {
                id,
                x,
                y,
                name,
                items,
                gold,
                t: 3600.0,
                player: true,
                size: 1.0,
                color: 0xc8a080ff,
                look: None,
                dir8: 3,
                age: 10.0,
            });
        }
        // the horse waits where it was left (or by the player, if that spot is gone)
        self.ents.retain(|e| e.tame() != 1);
        if let Some(h) = self.pl.horse.clone() {
            if !self.pl.riding {
                let (x, y) = horse_pos
                    .filter(|&(x, y)| {
                        self.map.passable(x, y) && self.map.reach[crate::world::idx(x, y)]
                    })
                    .unwrap_or(pos);
                self.spawn_steed(x, y, &h);
            }
        }
        // the carriage stands where it was left, or (if that is no longer
        // ground it can stand on) is brought round to the Proving Ground
        if let Some(o) = self.pl.carriage {
            if o.works == 0 {
                let (x, y, th) = car_at.unwrap_or(crate::game::carriage::DELIVER);
                let (tx, ty) = (x.round() as i32, y.round() as i32);
                let ok = self.map.in_vela(tx, ty)
                    && self.map.passable(tx, ty)
                    && self.map.tile(tx, ty) != crate::world::T_WATER;
                let (x, y, th) = if ok {
                    (x, y, th)
                } else {
                    crate::game::carriage::DELIVER
                };
                self.garage
                    .cars
                    .retain(|c| c.whose != crate::game::carriage::Whose::Mine);
                self.park_new(o.model, crate::game::carriage::Whose::Mine, x, y, th);
            }
        }
        // move monsters away from the loaded position so we don't wake up in a fight
        let (px, py) = (pos.0 as f32, pos.1 as f32);
        for e in self.ents.iter_mut().skip(1) {
            if matches!(e.k, EK::Mon(_)) && e.tame() == 0 && e.dist(px, py) < 6.0 {
                e.dead = true;
            }
        }
        self.ents
            .retain(|e| (!e.dead && e.pet == 0) || e.k == EK::Player);
        // the house goes up again where it stood
        if let Some((bx, by)) = self.pl.house {
            if self.map.building_at(bx + 3, by + 2).is_none() {
                self.raise_house(bx, by);
            }
            self.refurnish();
        }
        // the pets come back at the player's heel (any of an earlier life go)
        self.load_pets(&pets);
        self.snap_camera();
        self.created = true;
        let name = self.pl.name.clone();
        self.msg(&format!("Welcome back, {}.", name), C_GOLD);
        if self.pl.ghost {
            self.msg("Thou art still a ghost. Seek a healer or an ankh.", C_WARN);
        }
        self.touch_ui();
        true
    }
}
