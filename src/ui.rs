//! UI state as JSON (rendered by the JS host as HTML "gumps") and UI commands.
use crate::data::*;
use crate::economy::{self, good_of};
use crate::game::vans;
use crate::game::*;
use crate::world::*;
use std::fmt::Write;

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => {}
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
/// shown text, as the world pack words it, escaped for JSON
fn tx(s: &str) -> String {
    esc(&crate::pack::t(s))
}
fn hex(c: u32) -> String {
    format!("\"#{:06x}\"", c >> 8)
}

/// a baked icon ("#k" into the icon sheet), or the item's emoji
pub(crate) fn icon(d: &ItemDef) -> String {
    match crate::bake::icons::icon_index(d.id) {
        Some(k) => format!("#{k}"),
        None => d.icon.to_string(),
    }
}

#[derive(Default)]
pub(crate) struct Row {
    pub(crate) icon: String,
    pub(crate) text: String,
    pub(crate) sub: String,
    pub(crate) bar: f32,
    pub(crate) btns: Vec<(String, String)>,
    pub(crate) dim: bool,
}
impl Row {
    pub(crate) fn new(icon: &str, text: &str, sub: &str) -> Row {
        Row {
            icon: icon.into(),
            text: text.into(),
            sub: sub.into(),
            bar: -1.0,
            ..Default::default()
        }
    }
    pub(crate) fn btn(mut self, l: &str, cmd: &str) -> Row {
        self.btns.push((l.into(), cmd.into()));
        self
    }
    pub(crate) fn json(&self) -> String {
        let mut s = format!(
            "{{\"i\":{},\"t\":{},\"s\":{}",
            esc(&self.icon),
            tx(&self.text),
            tx(&self.sub)
        );
        if self.bar >= 0.0 {
            let _ = write!(s, ",\"bar\":{:.3}", self.bar);
        }
        if self.dim {
            s.push_str(",\"dim\":true");
        }
        s.push_str(",\"b\":[");
        for (k, (l, c)) in self.btns.iter().enumerate() {
            if k > 0 {
                s.push(',');
            }
            let _ = write!(s, "[{},{}]", tx(l), esc(c));
        }
        s.push_str("]}");
        s
    }
}

pub(crate) struct WinJ {
    pub(crate) id: &'static str,
    pub(crate) title: String,
    pub(crate) head: Vec<String>,
    pub(crate) rows: Vec<Row>,
    pub(crate) foot: Vec<(String, String)>,
    pub(crate) tabs: Vec<(String, String, bool)>,
    /// a baked figure to show: atlas id, frame, frame size, anchor
    pub(crate) doll: Option<(u32, usize, usize, usize, f32, f32)>,
    /// a teller's portrait: its place on the sheet of faces (`bake/faces.rs`)
    pub(crate) face: Option<usize>,
    /// a book's plate, to be had of `book_plate`
    pub(crate) plate: Option<String>,
    /// a month of the calendar, as it is written
    pub(crate) grid: Option<String>,
}
impl WinJ {
    pub(crate) fn new(id: &'static str, title: &str) -> WinJ {
        WinJ {
            id,
            title: title.into(),
            head: vec![],
            rows: vec![],
            foot: vec![],
            tabs: vec![],
            doll: None,
            face: None,
            plate: None,
            grid: None,
        }
    }
    pub(crate) fn foot(&mut self, l: &str, c: &str) {
        self.foot.push((l.into(), c.into()));
    }
    pub(crate) fn json(&self) -> String {
        let mut s = format!(
            "{{\"id\":{},\"title\":{},\"head\":[",
            esc(self.id),
            tx(&self.title)
        );
        s.push_str(
            &self
                .head
                .iter()
                .map(|h| tx(h))
                .collect::<Vec<_>>()
                .join(","),
        );
        s.push_str("],\"rows\":[");
        s.push_str(
            &self
                .rows
                .iter()
                .map(|r| r.json())
                .collect::<Vec<_>>()
                .join(","),
        );
        s.push_str("],\"foot\":[");
        s.push_str(
            &self
                .foot
                .iter()
                .map(|(l, c)| format!("[{},{}]", tx(l), esc(c)))
                .collect::<Vec<_>>()
                .join(","),
        );
        s.push_str("],\"tabs\":[");
        s.push_str(
            &self
                .tabs
                .iter()
                .map(|(l, c, a)| format!("[{},{},{}]", tx(l), esc(c), a))
                .collect::<Vec<_>>()
                .join(","),
        );
        s.push(']');
        if let Some((id, f, fw, fh, ax, ay)) = self.doll {
            let _ = write!(s, ",\"doll\":[{id},{f},{fw},{fh},{ax},{ay}]");
        }
        if let Some(p) = &self.plate {
            let _ = write!(s, ",\"plate\":{}", esc(p));
        }
        if let Some(g) = &self.grid {
            let _ = write!(s, ",\"grid\":{g}");
        }
        if let Some(k) = self.face {
            use crate::bake::faces::{FACE_H, FACE_W};
            let _ = write!(s, ",\"face\":[{k},{FACE_W},{FACE_H}]");
        }
        s.push('}');
        s
    }
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn dir_name(dx: f32, dy: f32) -> &'static str {
    // tile axes are rotated 45° on screen: screen-up = (-1,-1)
    let sx = dx - dy;
    let sy = dx + dy;
    let a = (-sy).atan2(sx).to_degrees();
    let a = if a < 0.0 { a + 360.0 } else { a };
    [
        "east",
        "north-east",
        "north",
        "north-west",
        "west",
        "south-west",
        "south",
        "south-east",
    ][(((a + 22.5) / 45.0) as usize) % 8]
}

impl Game {
    /// A beast's window: the player's own (its health, and its biddings),
    /// or a wild one that might be tamed (`game/pets.rs`).
    fn beast_window(&self, i: usize, m: usize, mut w: WinJ) -> WinJ {
        // a beast says nothing aloud, so it gets a framed window (with its
        // close button and its words shown), not the floating Pagan talk
        w.id = "beast";
        let e = &self.ents[i];
        let id = e.id;
        if e.pet > 0 {
            let mut r = Row::new("❤", "Health", &format!("{}/{}", e.hp.max(0), e.mhp));
            r.bar = e.hp.max(0) as f32 / e.mhp.max(1) as f32;
            w.rows.push(r);
            let mut r = Row::new("🍖", "Loyalty", crate::game::pets::loyalty_word(e.loyal));
            r.bar = e.loyal / 100.0;
            w.rows.push(r);
            w.head.push(
                if e.pet == crate::game::pets::P_STAY {
                    "It waits where thou badest it stay."
                } else {
                    "It follows thee, and fights at thy side."
                }
                .into(),
            );
            if self.pet_food().is_some() {
                w.foot("Feed", &format!("pet:{id}:feed"));
            }
            w.foot("Name", &format!("petname:{id}"));
            w.foot("Follow", &format!("pet:{id}:follow"));
            w.foot("Stay", &format!("pet:{id}:stay"));
            w.foot("Release", &format!("pet:{id}:release"));
            w.foot("Bye", "close");
            return w;
        }
        let d = &MONS[m];
        match self.tameable(i) {
            Some(need) => {
                let sk = self.pl.skills[TAMING];
                w.head.push(format!(
                    "{} eyes thee warily. Taming it wants about {}.0 Animal Taming; thou hast {}.{}.",
                    crate::game::cap(d.name),
                    need / 10,
                    sk / 10,
                    sk % 10
                ));
                if self.pets().len() >= crate::game::pets::FOLLOWERS {
                    w.head
                        .push("Thou hast as many followers as thou canst keep.".into());
                } else {
                    w.foot("Tame", &format!("tame:{id}"));
                }
            }
            None => w
                .head
                .push(format!("{} cannot be tamed.", crate::game::cap(d.name))),
        }
        w.foot("Bye", "close");
        w
    }

    pub fn hud_json(&self) -> String {
        let p = &self.ents[0];
        let tgt = self.find(p.combat.target).map(|i| {
            let e = &self.ents[i];
            format!(
                "{{\"name\":{},\"hp\":{},\"mhp\":{}}}",
                tx(&e.name),
                e.hp.max(0),
                e.mhp
            )
        });
        let act = match self.pl.action {
            Action::Gather { skill, .. } => match skill {
                MINING => "Mining…",
                LUMBER => "Chopping…",
                _ => "Fishing…",
            },
            Action::Bandage { .. } => "Bandaging…",
            Action::Tame { .. } => "Taming…",
            Action::Pick { .. } => "Picking…",
            Action::Play { .. } => "Playing…",
            Action::Cast { .. } => "Casting…",
            Action::None if self.poisoned() => "Poisoned",
            Action::None if self.pl.hidden => "Hidden",
            // at the controls of a steam carriage (`carriage.rs`)
            Action::None if self.pl.driving.is_some() => "At the controls",
            // out of the light in Dolgrim, where the orcs see little
            Action::None if self.deep_lit() == Some(false) => "In shadow",
            Action::None => "",
        };
        let mut j = String::from("[");
        let n = self.journal.len();
        for (k, (id, t, c)) in self.journal.iter().skip(n.saturating_sub(7)).enumerate() {
            if k > 0 {
                j.push(',');
            }
            let _ = write!(j, "[{},{},{}]", id, tx(t), hex(*c));
        }
        j.push(']');
        let last = if self.pl.last_spell >= 0 {
            SPELLS[self.pl.last_spell as usize].name
        } else {
            ""
        };
        let targeting = if self.pl.targeting >= 0 {
            SPELLS[self.pl.targeting as usize].name
        } else {
            match self.pl.tool_target {
                Some(LUMBER) => "Chop",
                Some(MINING) => "Mine",
                Some(crate::game::blast::THROW) => "Throw",
                Some(crate::game::blaze::IGNITE) => "Burn",
                Some(crate::game::carry::HURL) => "Throw",
                Some(crate::game::douse::DOUSE) => "Water",
                Some(_) => "Fish",
                None => "",
            }
        };
        format!(
            "{{\"created\":{},\"name\":{},\"hp\":{},\"mhp\":{},\"mana\":{},\"mmana\":{},\"gold\":{},\"war\":{},\"ghost\":{},\"tgt\":{},\"act\":{},\"last\":{},\"targeting\":{},\"band\":{},\"pot\":{},\"night\":{},\"period\":{},\"blocking\":{},\"down\":{},\"lamp\":{},\"lit\":{},\"hide\":{},\"track\":{},\"sleep\":{},\"fury\":{},\"race\":{},\"scene\":{},\"crow\":{},\"j\":{}}}",
            self.created,
            esc(&self.pl.name),
            p.hp.max(0),
            p.mhp,
            p.mana.max(0),
            p.mmana,
            self.pl.gold,
            self.pl.war,
            self.pl.ghost,
            tgt.unwrap_or("null".into()),
            tx(act),
            tx(last),
            tx(targeting),
            self.pl.count(item_idx("bandage")),
            self.pl.count(item_idx("healpotion")),
            self.is_night(),
            esc(&self.period_line()),
            self.pl.blocking,
            p.down_t > 0.0,
            {
                // the lantern's button: hours of oil left, or how it stands
                let s = if !self.has_lantern() {
                    "none".to_string()
                } else if self.pl.lamp_off {
                    "off".to_string()
                } else {
                    match self.lamp_hours() {
                        None => "✦".to_string(),
                        Some(h) => format!("{h}h"),
                    }
                };
                esc(&s)
            },
            self.lamp_lit(),
            !self.pl.war && !self.pl.ghost && !self.pl.hidden && self.pl.skills[HIDING] > 0,
            !self.pl.war && !self.pl.ghost && self.pl.skills[TRACKING] > 0,
            self.bed_here().is_some(),
            self.fury_state(),
            self.race_json(),
            self.scene_json(),
            self.crow_json(),
            j
        )
    }

    pub fn ui_json(&self) -> String {
        if !self.created {
            let mut s = String::from("{\"screen\":\"create\",\"templates\":[");
            s.push_str(
                &TEMPLATES
                    .iter()
                    .map(|t| format!("[{},{},{}]", esc(t.id), tx(t.name), tx(t.desc)))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            s.push_str("],\"skills\":[");
            s.push_str(
                &(0..N_SKILLS)
                    .map(|k| format!("[{},{}]", k, tx(SKILL_NAME[k])))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            s.push_str("],\"hair\":[");
            s.push_str(&HAIR.iter().map(|&h| hex(h)).collect::<Vec<_>>().join(","));
            s.push_str("]}");
            return s;
        }
        let w = self.window();
        format!(
            "{{\"screen\":\"game\",\"win\":{}}}",
            w.map(|w| w.json()).unwrap_or("null".into())
        )
    }

    fn item_row(&self, it: &Item) -> Row {
        let d = it.def();
        let mut sub = match d.k {
            K::Weapon if it.magic > 0 => format!(
                "{} · dmg {}–{} +{}",
                SKILL_NAME[d.skill],
                d.dmg.0,
                d.dmg.1,
                crate::game::magic::magic_dmg(it.magic)
            ),
            K::Weapon => format!("{} · dmg {}–{}", SKILL_NAME[d.skill], d.dmg.0, d.dmg.1),
            K::Armor | K::Shield => format!("armor {}", it.ar()),
            _ => String::new(),
        };
        if it.blessed {
            if !sub.is_empty() {
                sub.push_str(" · ");
            }
            sub.push_str("blessed");
        }
        Row::new(&icon(d), &it.label(), &sub)
    }

    fn window(&self) -> Option<WinJ> {
        let pl = &self.pl;
        let p = &self.ents[0];
        Some(match self.win {
            Win::None => return None,
            Win::Paperdoll => {
                let mut w = WinJ::new("paperdoll", &pl.name);
                // the hero as baked, in their gear, facing out of the window
                if let Some(look) = self.look_for_ent(p) {
                    if let Some(info) = self.sprites.ids.get(&look.key()) {
                        let (f, _) =
                            crate::bake::frame_index(&look, crate::bake::Anim::Idle, 0.0, 3);
                        let f = crate::render::ready_frame(info, &look, f);
                        // (its place in the atlas as the host takes it: x in
                        // the low 16 bits, y in the high)
                        if let Some((sx, sy, fw, fh, ax, ay)) = info.cell(f) {
                            w.doll = Some((info.id, (sx | (sy << 16)) as usize, fw, fh, ax, ay));
                        }
                    }
                }
                w.head.push(pl.title());
                w.head.push(format!(
                    "Str {}  ·  Dex {}  ·  Int {}",
                    pl.str_, pl.dex, pl.int_
                ));
                w.head.push(format!(
                    "Hits {}/{}  ·  Mana {}/{}",
                    p.hp.max(0),
                    p.mhp,
                    p.mana,
                    p.mmana
                ));
                let wd = pl.weapon_def();
                w.head.push(format!(
                    "Armor rating {}  ·  {} {}–{}",
                    pl.ar(),
                    wd.name,
                    wd.dmg.0,
                    wd.dmg.1
                ));
                w.head.push(format!(
                    "Karma {}  ·  Fame {}  ·  Kills {}",
                    pl.karma, pl.fame, pl.kills
                ));
                if pl.ghost {
                    w.head.push("Thou art a ghost.".into());
                }
                if let Some(h) = &pl.horse {
                    w.head.push(if pl.riding {
                        format!("Riding {}", h.name)
                    } else if h.mammoth {
                        format!("Thy mammoth: {}", h.name)
                    } else if h.elephant {
                        format!("Thy elephant: {}", h.name)
                    } else {
                        format!("Thy horse: {}", h.name)
                    });
                }
                for (slot, it) in [
                    ("weapon", &pl.weapon),
                    ("shield", &pl.shield),
                    ("armor", &pl.armor),
                ] {
                    match it {
                        Some(i) => w
                            .rows
                            .push(self.item_row(i).btn("Remove", &format!("unequip:{}", slot))),
                        None => {
                            let mut r = Row::new("▫️", &format!("(no {})", slot), "");
                            r.dim = true;
                            w.rows.push(r)
                        }
                    }
                }
                if pl.riding {
                    w.foot("Dismount", "ride");
                } else if self.my_horse().is_some() && !pl.ghost {
                    w.foot("Mount", "ride");
                }
                w.foot("Skills", "open:skills");
                w.foot("Backpack", "open:pack");
                w.foot("Spellbook", "open:spells");
                w.foot("Help", "open:help");
                w
            }
            Win::Pack => {
                let mut w = WinJ::new("pack", "Backpack");
                w.head.push(format!("🪙 {} gold", pl.gold));
                if pl.pack.is_empty() {
                    w.head.push("Thy backpack is empty.".into());
                }
                // the things of the studio's quests
                for (what, of) in self.tales.carried() {
                    w.rows.push(Row::new("✨", what, of));
                }
                for (k, it) in pl.pack.iter().enumerate() {
                    let d = it.def();
                    let mut r = self.item_row(it);
                    r = match d.k {
                        K::Weapon | K::Armor | K::Shield => r.btn("Equip", &format!("use:{}", k)),
                        K::Consumable => r.btn(
                            match d.id {
                                "fish" | "bread" => "Eat",
                                "ale" | "wine" => "Drink",
                                _ => "Use",
                            },
                            &format!("use:{}", k),
                        ),
                        K::Scroll => r.btn("Inscribe", &format!("use:{}", k)),
                        K::Book => r.btn("Open", &format!("use:{}", k)),
                        K::Tool => r.btn("Use", &format!("use:{}", k)),
                        // the things in the pack that do something when used
                        K::Resource => match d.id {
                            "boat" => r.btn("Launch", &format!("use:{}", k)),
                            "deed" => r.btn("Build", &format!("use:{}", k)),
                            "tmap" => r.btn("Read", &format!("use:{}", k)),
                            "logs" => r.btn("Kindle", &format!("use:{}", k)),
                            id if id.starts_with("f_") => r.btn("Set down", &format!("use:{}", k)),
                            _ => r,
                        },
                        _ => r,
                    };
                    if !it.blessed {
                        r = r.btn("Drop", &format!("drop:{}", k));
                    }
                    w.rows.push(r);
                }
                w.foot("Paperdoll", "open:paperdoll");
                w
            }
            Win::Skills => {
                let mut w = WinJ::new("skills", "Skills");
                let tot = pl.total_skill();
                w.head.push(format!(
                    "Total {}.{} / 700.0 — skills rise as thou usest them",
                    tot / 10,
                    tot % 10
                ));
                for s in 0..N_SKILLS {
                    let v = pl.skills[s];
                    let mut r = Row::new(
                        "",
                        SKILL_NAME[s],
                        &format!("{}.{}  {}", v / 10, v % 10, skill_rank(v)),
                    );
                    r.bar = v as f32 / 1000.0;
                    r.dim = v == 0;
                    if s == HIDING && !pl.hidden && !pl.ghost {
                        r = r.btn("Hide", "hide");
                    }
                    if s == TRACKING && !pl.ghost {
                        r = r.btn("Track", "track");
                    }
                    w.rows.push(r);
                }
                w
            }
            Win::Spells => {
                let mut w = WinJ::new("spells", "Spellbook");
                if !pl.has_book() {
                    w.head
                        .push("Thou hast no spellbook. A mage in town sells them.".into());
                    return Some(w);
                }
                w.head.push(format!(
                    "Magery {:.1} · Mana {}/{}",
                    pl.sk(MAGERY),
                    p.mana,
                    p.mmana
                ));
                for (k, s) in SPELLS.iter().enumerate() {
                    let known = pl.spells & (1 << k) != 0;
                    let regs: Vec<String> = s
                        .regs
                        .iter()
                        .map(|r| format!("{}{}", ITEMS[item_idx(r)].icon, pl.count(item_idx(r))))
                        .collect();
                    let sub = format!(
                        "Circle {} · {} mana · {}",
                        s.circle,
                        CIRCLE_MANA[s.circle],
                        regs.join(" ")
                    );
                    let mut r = Row::new(
                        if s.hostile { "🔥" } else { "#5" },
                        &format!("{} — {}", s.name, s.words),
                        &sub,
                    );
                    if known {
                        r = r.btn("Cast", &format!("cast:{}", k));
                        let can = p.mana >= CIRCLE_MANA[s.circle]
                            && s.regs.iter().all(|x| pl.count(item_idx(x)) > 0);
                        r.dim = !can;
                    } else {
                        r.sub = format!("Circle {} · not in thy book (buy a scroll)", s.circle);
                        r.dim = true;
                    }
                    w.rows.push(r);
                }
                w
            }
            Win::Journal => {
                let mut w = WinJ::new("journal", "Journal");
                w.tabs.push(("Journal".into(), "open:journal".into(), true));
                w.tabs.push(("Quests".into(), "open:quests".into(), false));
                w.tabs
                    .push(("Calendar".into(), "open:calendar".into(), false));
                // the tales under way, then those done (`game/quests.rs`)
                for (title, sub, done) in self.tale_rows() {
                    let mut r = Row::new(if done { "✔" } else { "📜" }, &title, &sub);
                    r.dim = done;
                    if title.starts_with("Buried treasure") && self.at_treasure() {
                        r = r.btn("Dig", "dig");
                    }
                    w.rows.push(r);
                }
                for (_, t, _) in self.journal.iter().rev().take(60) {
                    w.rows.push(Row::new("", t, ""));
                }
                // the d20 rolls of every blow and spell (`game/dice.rs`)
                w.foot(
                    if pl.dice_log {
                        "🎲 Dice: shown"
                    } else {
                        "🎲 Dice: hidden"
                    },
                    "dice",
                );
                w
            }
            Win::Quests => {
                use crate::game::script::ledger::Stands;
                let mut w = WinJ::new("quests", "Quests");
                w.tabs
                    .push(("Journal".into(), "open:journal".into(), false));
                w.tabs.push(("Quests".into(), "open:quests".into(), true));
                w.tabs
                    .push(("Calendar".into(), "open:calendar".into(), false));
                let (v, n) = self.ledger();
                w.head.push(format!(
                    "{} of {} told \u{b7} {} of {} endings found",
                    n[0], n[1], n[2], n[3]
                ));
                for e in v {
                    let icon = match e.stands {
                        Stands::UnderWay => "\u{1f4dc}",
                        Stands::New => "\u{2726}",
                        Stands::Told => "\u{2714}",
                    };
                    let r = Row::new(icon, &e.title, &e.sub);
                    w.rows.push(r.btn("Open", &format!("leaf:{}", e.id)));
                }
                w
            }
            Win::Calendar(on) => {
                let mut w = WinJ::new("calendar", "Calendar");
                w.tabs
                    .push(("Journal".into(), "open:journal".into(), false));
                w.tabs.push(("Quests".into(), "open:quests".into(), false));
                w.tabs
                    .push(("Calendar".into(), "open:calendar".into(), true));
                let m = self.month(on);
                let days: Vec<String> = (m.days.iter())
                    .map(|d| format!("[{},{},{},{}]", d.n, esc(d.moon), esc(&d.marks), d.flags))
                    .collect();
                w.grid = Some(format!(
                    "{{\"title\":{},\"prev\":{},\"next\":\"cal:{}\",\"days\":[{}]}}",
                    tx(&m.title),
                    if on > 0 {
                        format!("\"cal:{}\"", on - 1)
                    } else {
                        "null".into()
                    },
                    on + 1,
                    days.join(",")
                ));
                for (k, sub, now) in self.fetes_ahead() {
                    let f = &crate::game::fetes::FETES[k];
                    let r = Row::new(f.icon, f.name, &sub);
                    let what = if now { "Now!" } else { "Open" };
                    w.rows.push(r.btn(what, &format!("fete:{k}")));
                }
                w
            }
            Win::Fete(k) => {
                let f = crate::game::fetes::FETES.get(k)?;
                let mut w = WinJ::new("fete", f.name);
                w.plate = Some(format!("fete:{k}"));
                w.head = self.fete_page(k);
                w.foot("The calendar", "open:calendar");
                let id = crate::game::script::ledger::FETE + k as u16;
                let what = if self.tales.seek == Some(id) {
                    "Unmark"
                } else {
                    "Show on map"
                };
                w.foot(what, &format!("seek:{id}"));
                w
            }
            Win::Quest(id) => {
                use crate::game::script::ledger::Stands;
                let l = self.leaf(id)?;
                let mut w = WinJ::new("quest", &l.title);
                w.plate = l.plate;
                w.head = l.head;
                for (name, mine) in l.ends {
                    let sub = if mine { "As thou hast told it" } else { "" };
                    let mut r = match &name {
                        Some(n) => Row::new("\u{2605}", n, sub),
                        None => Row::new("\u{2606}", "An ending not yet found", ""),
                    };
                    r.dim = name.is_none();
                    w.rows.push(r);
                }
                if l.stands == Stands::Told && self.tales.sure == Some(id) {
                    w.rows.clear();
                    w.plate = None;
                    w.head = vec![
                        "Play it again, from the beginning?".into(),
                        "Everybody in it goes back to where they were, and what it changed in the world is as it was before.".into(),
                        "The endings thou hast found stay found, and thou keepest what it gave thee. But its gold, fame and karma are not given twice.".into(),
                    ];
                    w.foot("Yes, from the beginning", &format!("again:{id}:yes"));
                    w.foot("No, leave it", &format!("leaf:{id}"));
                    return Some(w);
                }
                w.foot("All quests", "open:quests");
                if l.stands == Stands::Told {
                    w.foot("Play again", &format!("again:{id}"));
                }
                if l.stands == Stands::New {
                    let what = if l.sought { "Unmark" } else { "Show on map" };
                    w.foot(what, &format!("seek:{id}"));
                }
                w
            }
            Win::Help => {
                let mut w = WinJ::new("help", "How to play");
                for (i, t) in [
                    ("👆", "Tap the ground to walk there. Hold and drag to steer, like the mouse in the old days."),
                    ("⚔️", "Go to war, then tap a creature to attack it; at peace a tap only names it. Skills rise with use."),
                    ("🧑", "Tap townsfolk to trade, bank or be healed. Tap thyself for thy paperdoll."),
                    ("🍺", "The pub sells ale and bread; the library sells spellbooks and scrolls, and buys the scrolls thou findest."),
                    ("🌲", "Use a hatchet, a pickaxe or a fishing pole from thy pack, then tap the tree, the rock or the water to work it."),
                    ("🧗", "Walk straight at a ledge or a mountain's lower slopes to climb it, on foot. A slip puts thee back down, hurt; Climbing rises with use."),
                    ("🛶", "A provisioner sells a small boat: use it by open water to launch it, and tap the shore to land."),
                    ("🔮", "The mage sells Recall and Mark scrolls and recall runes: Mark a rune where thou standest, and Recall takes thee back there from anywhere."),
                    ("🐴", "Any provisioner in a town that trades sells a caravan: load it, choose a town, send it off. It sells there and the gold comes to thy bank. Hire a guard, or ride beside it."),
                    ("🏠", "A provisioner sells a deed to a house: use it on open ground away from towns and roads, and a house of three rooms rises there with a garden before it: a hall with a great fireplace, a kitchen and a bedroom. Its strongbox opens on thy bank box, and its bed is free."),
                    ("🍳", "Use a raw fish by a forge, campfire or hearth to cook it: cooked fish mends far more than raw."),
                    ("👤", "At peace, with nothing close on thy heels, press X (or Hide in the skills) to hide: creatures lose thee. Walk softly; running, fighting, casting or a blow brings thee out."),
                    ("🐾", "Press T (or Track in the skills) to read the ground for the creatures about thee: Follow one to mark the way to it."),
                    ("🧰", "The crafts want their tools, from the shops: a mortar for Alchemy, a fletcher's kit for arrows and bows, scissors and a sewing kit for Tailoring (shear the farms' sheep), a saw for Carpentry (furniture for thy house), a scribe's pen and blank scrolls for Inscription. Use the tool from thy pack for its window."),
                    ("🗝️", "Strongboxes in the Undercroft and buried chests are locked: lockpicks from the provisioner, and Lockpicking, open them."),
                    ("🪕", "A lute or a drum from the barkeep: play it to soothe the creatures about thee, or for coins at the pub."),
                    ("🔥", "Out of doors, Kindle logs from thy pack for a campfire: light by night, and a fire to cook over."),
                    ("🌙", "The deep of the night is long, and its hours crawl till first light; sleep and it is gone. Take a room from an innkeeper or a barkeep from dusk, sleep in thine own house, or lie down by a campfire in the open (Z) where it is not too cold, and risk what comes to the fire. Out of the towns by night come wolves, brigands on the roads, the walking dead, cutpurses, the cold and worse: a lantern, a fire and hiding each help."),
                    ("🧪", "Spiders and scorpions may poison thee: a cure potion, or the Cure spell, draws it out. A poison potion coats thy blade."),
                    ("✨", "The fiercer foes, and buried and locked chests, may hold magic arms: a longsword of might, platemail of fortification…"),
                    ("🔨", "Smelt ore at the forge, craft arms at the anvil (needs a smith's hammer)."),
                    ("📖", "Spells need reagents and mana. Buy scrolls from the mage to learn more."),
                    ("☠️", "Death leaves thy belongings on thy corpse. Find a healer or an ankh, then go back for them."),
                    ("🛡️", "Town guards slay any monster that enters the town."),
                    ("📜", "The world moves without thee: the Chronicle (C, or from the map) tells the date, how strong each dark place is, and the news. Slay its creatures and it weakens; leave it and it grows back. Under Cities is who rules each town, what its council has settled on, and why. Strong places raid the farms; caravans bring cheaper goods; a dark power's Shadow spreads from its places."),
                    ("🐺", "At peace, tap a wild beast to see whether thou canst tame it; Animal Taming rises with trying. Two may follow thee: tap one to bid it follow, stay, or go free. It fights what thou fightest, and what comes at thee."),
                    ("🐎", "The stablemaster east of town sells horses. Tap thy horse to mount, tap thyself to get down; riding is fast, but a heavy blow throws thee."),
                    ("🪷", "Perpetua, by the longship's jetty in the far north, sails to the Sundered Sea: pirates at Port Sorrow, an Empress in the east, an Emperor in the west. Either has work for thee. The Chronicle tells how it goes."),
                    ("🏁", "Once a day the mammoths race from Hargath to Zhurr. Ivo Half-Price, by the yard, takes bets and riders. HUP! (or Space) makes her run, and costs her breath."),
                    ("🦣", "A mammoth is not for sale. Ask Ulfa Long-Rope at Hargath's gate, in the Bonemarch. She carries goods from market to market, wolves go round her, and a kick from her neck is a stamp."),
                    ("🐘", "In Suryagarh's elephant yard the mahout sells a war elephant, taking thy horse in part payment. It goes slower than a horse, but only a crushing blow unseats its rider. Leave the wild herds be: crowd a calf and they charge."),
                    ("🛡️", "In war mode hold BLOCK to catch blows; KICK shoves a foe back and may floor it. Heavy blows can knock thee down."),
                    ("🎲", "Every blow is a d20 roll against Armour Class: a 20 is a critical, a 1 a miss. Spells allow a saving throw for half. At peace thou mayst go unseen, or tap a monster that hunts thee to talk it down."),
                    ("🗺️", "Tap the radar for the map of the whole land: pinch or scroll to zoom, drag to look about, tap a spot to walk there."),
                    ("⌨️", "Keys: WASD/arrows move · Tab war · Space block · F kick · B bandage · O lantern · N sound · U music · P pack · K skills · E mount · X hide · T track · H heal potion · R last spell · J journal · M map · L places · C chronicle · 1-9 cast · ` console · Esc close"),
                ] {
                    w.rows.push(Row::new(i, t, ""));
                }
                // sound is the host's (`web/audio.js`): it names the button
                w.foot("Sound", "sound");
                w.foot("Music", "music");
                // so is the circle of transparency's size (`render/see.rs`)
                w.foot("See-through", "seethrough");
                // the developer's console is the host's too
                w.foot("Console", "console");
                w.foot("Build", "studio");
                w
            }
            Win::Chronicle => {
                use crate::sim::{Sim, LEVELS};
                let sim = &self.sim;
                let day = Sim::day(self.time);
                let mut w = WinJ::new("map", "Chronicle");
                w.tabs.push(("Places".into(), "open:map".into(), false));
                w.tabs
                    .push(("Chronicle".into(), "open:chronicle".into(), true));
                w.tabs.push(("Cities".into(), "open:cities".into(), false));
                w.head
                    .push(format!("{} · {}", sim.date_str(day), sim.season(day)));
                const BANDS: [&str; 4] = ["weak", "holding", "strong", "mighty"];
                for r in sim.regions.iter() {
                    let b = (r.strength / 25.0).floor().clamp(0.0, 3.0) as usize;
                    let mut row = Row::new("🏴", &cap_first(&r.name), BANDS[b]);
                    row.bar = r.strength / 100.0;
                    w.rows.push(row);
                }
                let mut row = Row::new(
                    "⚖️",
                    "Trade on the roads",
                    &format!("{} · prices ×{:.2}", sim.trade_word(), sim.price_factor()),
                );
                row.bar = sim.trade / 100.0;
                w.rows.push(row);
                if sim.regions.iter().any(|r| r.shadow) {
                    let share = self.shadow_share();
                    let mut row = Row::new(
                        "🌑",
                        "The Shadow",
                        &format!("lies over {}% of the land", (share * 100.0).round() as i32),
                    );
                    row.bar = share;
                    w.rows.push(row);
                }
                w.rows.extend(self.rival_row());
                // the two thrones, and the sea between them (`powers.rs`)
                {
                    use crate::economy::{name, there, TOWNS};
                    let q = &sim.powers;
                    let held = |who: u8| -> String {
                        let v: Vec<String> = (0..TOWNS)
                            .filter(|&t| there(t) && q.sway[t] == who)
                            .map(name)
                            .collect();
                        if v.is_empty() {
                            "no town".into()
                        } else {
                            v.join(", ")
                        }
                    };
                    let mut row =
                        Row::new("🪷", "Empress Sujavani and Emperor Vanth", q.war_word());
                    row.bar = (q.war + 100.0) / 200.0;
                    w.rows.push(row);
                    w.rows.push(Row::new(
                        "🪔",
                        "Her lamps are lit in",
                        &held(crate::powers::LOTUS),
                    ));
                    w.rows.push(Row::new(
                        "🧮",
                        "His desks stand in",
                        &held(crate::powers::COUNTED),
                    ));
                    let mut row = Row::new(
                        "🏴\u{200d}☠️",
                        "The pirates",
                        &format!("{} · {} people in the Locker", q.sea_word(), q.held),
                    );
                    row.bar = q.sea / 100.0;
                    w.rows.push(row);
                    if let Some(t) = self.task_line() {
                        w.rows.push(Row::new("📜", "Thine errand", &t));
                    }
                }
                for (icon, what, (x, y)) in self.travel_rows() {
                    let (dx, dy) = (x - p.x, y - p.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    w.rows.push(Row::new(
                        icon,
                        &what,
                        &format!("{} paces {}", d as i32, dir_name(dx, dy)),
                    ));
                }
                const ICONS: [&str; 5] = ["🪦", "⛺", "🪨", "🐉", "🌲"];
                const LABELS: [&str; 5] =
                    ["Graveyard", "Orc Camp", "Troll Hills", "Dragon Lair", ""];
                for (k, s) in sim.sites.iter().enumerate() {
                    let lv = LEVELS[match s.strength {
                        v if v < 5.0 => 0,
                        v if v < 25.0 => 1,
                        v if v < 55.0 => 2,
                        v if v < 80.0 => 3,
                        _ => 4,
                    }];
                    let at = self.map.pois.iter().find(|(n, _, _)| *n == LABELS[k]);
                    let sub = match at {
                        Some((_, x, y)) => {
                            let (dx, dy) = (*x as f32 - p.x, *y as f32 - p.y);
                            let d = (dx * dx + dy * dy).sqrt();
                            format!("{lv} · {} paces {}", d as i32, dir_name(dx, dy))
                        }
                        None => lv.to_string(),
                    };
                    let mut row = Row::new(ICONS[k], &cap_first(&s.name), &sub);
                    row.bar = s.strength / 100.0;
                    row.dim = s.strength < 5.0;
                    w.rows.push(row);
                }
                if sim.events.is_empty() {
                    w.rows.push(Row::new("📜", "No news yet.", ""));
                }
                for (d, t) in sim.events.iter().rev() {
                    w.rows.push(Row::new("📜", t, &sim.date_str(*d)));
                }
                w
            }
            Win::Cities => self.cities_window(),
            Win::City(t) => self.city_window(t)?,
            Win::Speak(t, of) => self.speak_window(t, of)?,
            Win::Case => self.case_window()?,
            Win::Map => {
                let mut w = WinJ::new("map", "Places of note");
                w.tabs.push(("Places".into(), "open:map".into(), true));
                w.tabs
                    .push(("Chronicle".into(), "open:chronicle".into(), false));
                w.tabs.push(("Cities".into(), "open:cities".into(), false));
                // only what lies in this realm: the others are beyond the
                // moongates
                let realm = self.view_realm();
                let here = |x: i32, y: i32| self.map.realm(x, y) == realm;
                for (name, x, y) in self.map.pois.iter().filter(|p| here(p.1, p.2)) {
                    let (dx, dy) = (*x as f32 - p.x, *y as f32 - p.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    w.rows.push(Row::new(
                        "📍",
                        name,
                        &format!("{} paces {}", d as i32, dir_name(dx, dy)),
                    ));
                }
                for (x, y) in self.map.ankhs.iter().filter(|a| here(a.0, a.1)) {
                    let (dx, dy) = (*x as f32 - p.x, *y as f32 - p.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    w.rows.push(Row::new(
                        "☥",
                        "Ankh shrine",
                        &format!("{} paces {}", d as i32, dir_name(dx, dy)),
                    ));
                }
                if let Some(c) = self.corpses.iter().find(|c| c.player) {
                    let (dx, dy) = (c.x as f32 - p.x, c.y as f32 - p.y);
                    let d = (dx * dx + dy * dy).sqrt();
                    let sub = if here(c.x, c.y) {
                        format!("{} paces {}", d as i32, dir_name(dx, dy))
                    } else {
                        format!(
                            "in {}, beyond a moongate",
                            crate::pack::t(REALM_NAMES[self.map.realm(c.x, c.y) as usize])
                        )
                    };
                    w.rows.push(Row::new("☠️", "Thy corpse", &sub));
                }
                w
            }
            Win::Ctx(id) => {
                let i = self.find(id)?;
                let e = &self.ents[i];
                let mut w = WinJ::new("ctx", &e.name);
                let v = match e.k {
                    EK::Npc(v) => v,
                    EK::Mon(m) => return Some(self.beast_window(i, m, w)),
                    _ => return None,
                };
                let vd = &VENDORS[v];
                // (one made a person in the studio has a face of their own, not
                // their trade's portrait)
                if self.info(i).is_none_or(|f| f.name.is_empty()) {
                    w.face = self.teller_face(i, v);
                }
                if pl.ghost {
                    if v == V_HEALER && self.fallen() {
                        // (`karma.rs`)
                        w.head.push(
                            "\"I know what thou wast. I'll not raise the likes of thee. Find a shrine, if any god will have thee.\"".into(),
                        );
                    } else if v == V_HEALER {
                        w.head
                            .push("\"Thou art but a spirit. Shall I restore thee?\"".into());
                        w.foot("Resurrect", "res_yes");
                    } else {
                        w.head.push("They cannot see thee, ghost.".into());
                    }
                    return Some(w);
                }
                // in the midst of a quest's conversation (`game/script.rs`)
                if let Some((lines, asks)) = self.tale_window(id) {
                    w.id = "tale";
                    // (where there is a great deal to choose from, that has the room)
                    if asks.len() < 7 {
                        w.plate = self.portrait_of(i);
                    }
                    w.head = lines;
                    for (l, cmd) in asks {
                        w.foot(&l, &cmd);
                    }
                    return Some(w);
                }
                // the two thrones, the pirates, and who is only passing through
                // (`game/thrones.rs`, `game/moss.rs`)
                if let Some((lines, asks)) = (self.throne_talk(i))
                    .or_else(|| self.moss_talk(i))
                    .or_else(|| self.revel_talk(id))
                {
                    w.id = "tale";
                    if let Some(who) = self.throne_who(i) {
                        w.plate = self.throne_plate(who);
                    } else if self.is_moss(id) {
                        w.plate = Some("portrait:moss".into());
                    }
                    w.head = lines;
                    for (l, cmd) in asks {
                        w.foot(&l, &cmd);
                    }
                    w.foot("Bye", "close");
                    return Some(w);
                }
                // a dancer, or who drums for her (`game/shows/patron.rs`)
                if let Some((lines, asks)) = (self.dance_talk(id))
                    .or_else(|| self.lamp_talk(id))
                    .or_else(|| self.fair_talk(id))
                    .or_else(|| self.witch_talk(id))
                {
                    w.head = lines;
                    for (l, cmd) in asks {
                        w.foot(&l, &cmd);
                    }
                    w.foot("Bye", "close");
                    return Some(w);
                }
                // a thief, held or at home in the dark (`game/thieves.rs`)
                if let Some(asks) = self.thief_asks(id) {
                    for (l, cmd) in asks {
                        w.foot(&l, &cmd);
                    }
                    w.foot("Bye", "close");
                    return Some(w);
                }
                // a child at play (`game/streets.rs`)
                if let Some(asks) = self.child_asks(id) {
                    for (l, cmd) in asks {
                        w.foot(&l, &cmd);
                    }
                    w.foot("Bye", "close");
                    return Some(w);
                }
                // the master of a caravan talks of nothing else (`game/cargo.rs`)
                if let Some((lines, asks)) = self.cargo_talk(id) {
                    w.head = lines;
                    for (l, cmd) in asks {
                        w.foot(&l, &cmd);
                    }
                    w.foot("Bye", "close");
                    return Some(w);
                }
                let (hx, hy) = e.home;
                let lines = self.chatter_of(v, hx, hy);
                w.head.push(format!(
                    "\"{}\"",
                    lines[(self.clock as usize / 4) % lines.len()]
                ));
                let (lines, asks) = self.quest_talk(i, v);
                w.head.extend(lines);
                for (l, cmd) in asks {
                    w.foot(&l, &cmd);
                }
                let (lines, asks) = self.elf_talk(i);
                w.head.extend(lines);
                for (l, cmd) in asks {
                    w.foot(&l, &cmd);
                }
                for (l, cmd) in self.tale_topics(i) {
                    w.foot(&l, &cmd);
                }
                for (l, cmd) in self.race_asks(i) {
                    w.foot(&l, &cmd);
                }
                for (l, cmd) in self.mam_asks(i) {
                    w.foot(&l, &cmd);
                }
                for (l, cmd) in (self.pit_asks(i).into_iter()).chain(self.stone_asks(i)) {
                    w.foot(&l, &cmd);
                }
                for (l, cmd) in self.watch_asks(i) {
                    w.foot(&l, &cmd);
                }
                for (l, cmd) in self.life_asks(i) {
                    w.foot(&l, &cmd);
                }
                for (l, cmd) in self.heart_asks(i) {
                    w.foot(&l, &cmd);
                }
                if v == V_ALCHEMIST {
                    let (said, asks) = self.alchemy_asks(i);
                    // (one with a name has words of their own, and has sat
                    // for a portrait)
                    let own = self.info(i).filter(|f| !f.says.is_empty());
                    if let Some(f) = own {
                        let k = (self.clock as usize / 4) % f.says.len();
                        w.head[0] = format!("\"{}\"", f.says[k]);
                    }
                    w.plate = self.portrait_of(i);
                    if w.plate.is_some() {
                        w.id = "tale";
                    }
                    w.head.extend(said);
                    for (l, cmd) in asks {
                        w.foot(&l, &cmd);
                    }
                }
                let spurns = self.spurns(i);
                if !spurns && !self.wares(i).is_empty() {
                    w.foot("Buy", &format!("vendor:{}:buy", id));
                }
                if !spurns && (!vd.buys.is_empty() || !vd.buys_ids.is_empty()) {
                    w.foot("Sell", &format!("vendor:{}:sell", id));
                }
                if v == V_LIBRARIAN {
                    let here = self.map.in_isles(e.home.0, e.home.1);
                    w.foot(
                        if here {
                            "Which tale is true?"
                        } else {
                            "What hast thou on old Ardun?"
                        },
                        "shelf",
                    );
                }
                if v == V_BANKER {
                    w.foot("Bank box", "open:bank");
                }
                if self.lets_rooms(i, v) && self.evening() {
                    w.foot(
                        &format!("A room · {} gp", self.room_price()),
                        &format!("room:{id}"),
                    );
                }
                if v == V_STABLE && pl.horse.as_ref().is_some_and(|h| !h.elephant) && !pl.riding {
                    w.foot("Fetch my horse", "fetchhorse");
                }
                if v == V_MAHOUT
                    && pl.horse.as_ref().is_some_and(|h| h.elephant && !h.mammoth)
                    && !pl.riding
                {
                    w.foot("Fetch my elephant", "fetchhorse");
                }
                if v == V_POWDER && self.blast.dirty {
                    w.foot("Set up the yard again", "yardreset");
                }
                if v == V_ENGINE {
                    if let (Some(price), None) = (self.fetch_price(), pl.driving) {
                        let what = match pl.carriage.map(|o| o.works) {
                            Some(crate::game::carriage::MEND) => "Mend my carriage",
                            Some(n) if n > 0 => "Fish out my carriage",
                            _ => "Fetch my carriage",
                        };
                        w.foot(&format!("{what} · {price} gp"), "fetchcar");
                    }
                    if self.garage.dirty {
                        w.foot("Set out the course again", "coursereset");
                    }
                }
                let p0 = &self.ents[0];
                if v == V_HEALER && p0.hp < p0.mhp && self.pl.rot <= 0.0 && !self.fallen() {
                    let l = match self.tend_price() {
                        0 => "Tend my wounds".to_string(),
                        p => format!("Tend my wounds · {p} gp"),
                    };
                    w.foot(&l, "tend");
                }
                if v == V_HEALER && self.pl.kiss > 0.0 {
                    w.head.push(
                        "\"That mark on thy throat. Quickly, before the bells: silver and holy water.\"".into(),
                    );
                    w.foot(
                        &format!("Cleanse the bite · {} gp", crate::game::vampire::CLEANSE),
                        "cleanse",
                    );
                }
                if v == V_HEALER && self.pl.vampire {
                    w.head.push(
                        "\"I know what thou art. No herb of mine can mend that: only his death. Go to Morvaine, or go away.\"".into(),
                    );
                }
                if v == V_HEALER && self.pl.rot > 0.0 {
                    w.head.push(
                        "\"Thou hast the Rot on thee. I can smell it. Let me cut it out before it goes deeper.\"".into(),
                    );
                    w.foot(
                        &format!("Cure the Rot · {} gp", crate::game::rot::CURE_PRICE),
                        "curerot",
                    );
                }
                if v == V_HEALER {
                    if let Some(p) = self.lift_price() {
                        w.head.push(
                            "\"There is a curse on thee. I can see it from here. It can be lifted, for a price.\"".into(),
                        );
                        w.foot(&format!("Lift the curse · {p} gp"), "liftcurse");
                    }
                }
                w.foot("Bye", "close");
                w
            }
            Win::Vendor(id, sell) => {
                let i = self.find(id)?;
                let e = &self.ents[i];
                let v = match e.k {
                    EK::Npc(v) => v,
                    _ => return None,
                };
                let vd = &VENDORS[v];
                let mut w = WinJ::new("vendor", &e.name);
                w.tabs
                    .push(("Buy".into(), format!("vendor:{}:buy", id), !sell));
                if !vd.buys.is_empty() || !vd.buys_ids.is_empty() {
                    w.tabs
                        .push(("Sell".into(), format!("vendor:{}:sell", id), sell));
                }
                w.head.push(format!("🪙 Thou hast {} gold", pl.gold));
                // (in the cities of China, what the town is short of)
                let wares = self.wares(i);
                let town = (self.trade_town())
                    .filter(|_| wares.iter().any(|s| good_of(&ITEMS[item_idx(s)]).is_some()));
                w.head.push(match town {
                    Some(t) => self.sim.economy.talk(t),
                    None => format!("Trade on the roads is {}.", self.sim.trade_word()),
                });
                if v == V_PROV && self.trade_town().is_some() {
                    w.foot("Thy caravan", &format!("van:open:{id}"));
                    if self.mammoth_by() {
                        w.foot("Load thy mammoth", &format!("back:open:{id}"));
                    }
                }
                if !sell {
                    for sid in wares {
                        let ix = item_idx(sid);
                        let d = &ITEMS[ix];
                        let price = self.buy_price(d);
                        let mut sub = format!("{} gp", price);
                        if d.k == K::Weapon {
                            sub = format!(
                                "{} gp · {} {}–{}",
                                price, SKILL_NAME[d.skill], d.dmg.0, d.dmg.1
                            );
                        } else if d.k == K::Armor || d.k == K::Shield {
                            sub = format!("{} gp · armor {}", price, d.ar);
                        } else if d.k == K::Scroll && pl.spells & (1 << d.spell) != 0 {
                            sub.push_str(" · known");
                        } else if d.k == K::Mount && matches!(sid, "phaeton" | "traction") {
                            sub.push_str(if sid == "phaeton" {
                                " · quick and light · clears the canal"
                            } else {
                                " · slow and heavy · goes through"
                            });
                        } else if d.k == K::Mount && sid == "elephant" {
                            sub.push_str(" · in the Raja's red");
                            if pl.horse.as_ref().is_some_and(|h| !h.elephant) {
                                sub.push_str(&format!(
                                    " · thy horse taken for {} gp",
                                    crate::game::mahout::HORSE_TRADE
                                ));
                            }
                        } else if d.k == K::Mount {
                            sub.push_str(" · saddled and bridled");
                        }
                        let mut r =
                            Row::new(&icon(d), d.name, &sub).btn("Buy", &format!("buy:{}:1", sid));
                        if d.stack {
                            r = r.btn("×10", &format!("buy:{}:10", sid));
                        }
                        r.dim = pl.gold < price as i64;
                        if let Some((t, g, size)) = self.market_of(d) {
                            let left = self.sim.economy.left(t, g, size);
                            if left == 0 {
                                r.sub.push_str(" · none left");
                                r.dim = true;
                            } else if d.stack && left >= 10 {
                                r.sub
                                    .push_str(&format!(" · ten for {}", self.buy_cost(d, 10)));
                            }
                        }
                        w.rows.push(r);
                    }
                } else {
                    let mut any = false;
                    for (k, it) in pl.pack.iter().enumerate() {
                        let d = it.def();
                        if self.takes(v, d) {
                            any = true;
                            let mut r = self.item_row(it);
                            r.sub = format!("{} gp each", self.sell_for(it));
                            r = r.btn("Sell 1", &format!("sell:{}:1", k));
                            if it.qty > 1 {
                                r = r.btn("All", &format!("sell:{}:{}", k, it.qty));
                            }
                            w.rows.push(r);
                        }
                    }
                    if !any {
                        w.head.push("Thou hast nothing I wish to buy.".into());
                    }
                }
                w
            }
            // what was somebody's (`game/thrones.rs`)
            Win::Quay(id) => {
                let i = self.find(id)?;
                if self.ents[i].dist(p.x, p.y) > 6.0 {
                    return None;
                }
                let mut w = WinJ::new("vendor", "On the quay at Port Sorrow");
                w.head.push(format!("🪙 Thou hast {} gold", pl.gold));
                let wares = self.quay_wares();
                w.head.push(if wares.is_empty() {
                    "\"Nothing today. The ships have all got home. It is a scandal.\"".into()
                } else {
                    "It is cheap. It was on its way to somebody.".into()
                });
                for (ix, n, one) in wares {
                    let d = &ITEMS[ix];
                    let mut r = Row::new(&icon(d), d.name, &format!("{n} of them · {one} gp each"));
                    for k in [1, 10] {
                        if k == 1 || n >= 2 {
                            let k = k.min(n);
                            r = r.btn(&format!("Buy {k}"), &format!("quay:buy:{}:{k}", d.id));
                        }
                    }
                    w.rows.push(r);
                }
                w
            }
            // Ivo's slate (`game/race.rs`)
            Win::Race(id) => {
                use crate::game::race::{ENTRY, FIELD, STAKES};
                let i = self.find(id)?;
                if self.ents[i].dist(p.x, p.y) > 6.0 {
                    return None;
                }
                let mut w = WinJ::new("vendor", "The race to Zhurr");
                w.head.push(format!("🪙 Thou hast {} gold", pl.gold));
                if let Some(no) = self.no_race() {
                    w.head.push(format!("\"{no}\""));
                    return Some(w);
                }
                w.head.push(format!(
                    "From here, past the Jaw and under the Ribs, to the gate of Zhurr. The first gets {} gp.",
                    self.race_purse()
                ));
                for k in 0..4 {
                    let (name, how) = match FIELD.get(k) {
                        Some(r) => (format!("{}, on {}", r.name, r.beast), r.how.to_string()),
                        None if !self.race_ready() => continue,
                        None => {
                            let h = pl.horse.as_ref().map_or("", |h| &h.name);
                            (format!("Thyself, on {h}"), "she has not said".to_string())
                        }
                    };
                    let odds = self.race_odds(k);
                    let mut r = Row::new(
                        "🦣",
                        &name,
                        &format!("{how} · 100 gives {:.0}", odds * 100.0),
                    );
                    match self.race.bet {
                        Some((on, n)) if on == k => {
                            r.sub = format!("{n} gp on this one · {:.0} if first", n as f32 * odds);
                            r = r.btn("Take back", "race:back");
                        }
                        _ => {
                            for n in STAKES {
                                r = r.btn(&format!("Bet {n}"), &format!("race:bet:{k}:{n}"));
                            }
                        }
                    }
                    w.rows.push(r);
                }
                w.foot(&format!("Ride in it · {ENTRY} gp"), "race:ride");
                w.foot("Watch it", "race:watch");
                w
            }
            // the mammoth's back (`game/mammoth.rs`)
            Win::Back(id) => {
                let town = self.van_ctx()?;
                let v = self.mammoth_van(town);
                let name = pl.horse.as_ref().map_or("", |h| &h.name);
                let mut w = WinJ::new("vendor", &format!("On {name}'s back"));
                w.foot("Back to the shop", &format!("vendor:{id}:buy"));
                w.head.push(format!(
                    "🪙 Thou hast {} gold · 🦣 {:.0}% laden",
                    pl.gold,
                    v.used() / v.room() * 100.0
                ));
                w.head.push(if v.load.is_empty() {
                    "Load her, ride to another town that trades, and sell it to the provisioner there.".into()
                } else {
                    format!("All of it would fetch about {} gp here.", self.load_fetches(town, &v.load))
                });
                let best = |ix: usize| match self.best_for(town, ix) {
                    Some((t, p)) => format!("ten fetch {p} in {}", economy::name(t)),
                    None => "nobody near wants it".to_string(),
                };
                self.cart_rows(&mut w, &v, town, "back", &best);
                if !v.load.is_empty() {
                    w.foot("Sell it all here", "back:sell");
                }
                w
            }
            Win::Van(id) => {
                let town = self.van_ctx()?;
                let mut w = WinJ::new("vendor", "Thy caravan");
                w.foot("Back to the shop", &format!("vendor:{id}:buy"));
                let Some(v) = self.van_at(town) else {
                    w.head.push(format!("🪙 Thou hast {} gold", pl.gold));
                    w.head.push(
                        "Beasts and a carter of thy own: they take thy goods to another town, sell them there, put the gold in thy bank and come home."
                            .into(),
                    );
                    for (_, what, _) in self.van_rows() {
                        w.head.push(format!("{what}."));
                    }
                    if pl.vans.len() < vans::MOST {
                        w.foot(&format!("Buy a caravan · {} gp", vans::PRICE), "van:new");
                    }
                    return Some(w);
                };
                let there = vans::ways_from(town);
                let to = if there.contains(&v.to) {
                    v.to
                } else {
                    there[0]
                };
                for &t in &there {
                    let label = cap_first(&economy::name(t));
                    w.tabs.push((label, format!("van:to:{t}"), t == to));
                }
                w.head.push(format!(
                    "🪙 Thou hast {} gold · {:.0}% laden",
                    pl.gold,
                    v.used() / vans::ROOM * 100.0
                ));
                if !v.load.is_empty() {
                    w.head.push(format!(
                        "All of it should fetch about {} gp in {}.",
                        self.load_fetches(to, &v.load),
                        economy::name(to)
                    ));
                }
                match self.way_shut(town, to) {
                    Some(why) => w.head.push(why),
                    None => {
                        let days = economy::Economy::way_days((town, to, 0));
                        w.head.push(
                            match (economy::by_water(town, to), days) {
                                (_, 3..)
                                    if self.sim.powers.risk(crate::sim::Sim::day(self.time))
                                        == 0.0 =>
                                {
                                    "By ship, two nights each way. The pirates have been paid."
                                }
                                (_, 3..) if self.sim.powers.sea < 40.0 => {
                                    "By ship, two nights each way. There are pirates about."
                                }
                                (_, 3..) => {
                                    "By ship, two nights each way. The sea is full of pirates."
                                }
                                (true, _) => "By water, and nobody robs the boats.",
                                _ if economy::region_of(town) == 1 => {
                                    "By road, there and back in a day. There are wolves about."
                                }
                                _ if economy::land_of(town) == economy::NYANZA
                                    && economy::land_of(to) == economy::NYANZA =>
                                {
                                    "By road, there and back in a day. There are lions about."
                                }
                                _ => "By road, there and back in a day. There are bandits about.",
                            }
                            .into(),
                        );
                    }
                }
                let fetch = |ix: usize| match self.fetches_in(to, ix, 10) {
                    0 => "nobody wants it there".to_string(),
                    p => format!("ten fetch {p} there"),
                };
                self.cart_rows(&mut w, v, town, "van", &fetch);
                w.foot(
                    &if v.guard {
                        format!("Guard hired · {} gp", vans::GUARD)
                    } else {
                        format!("Hire a guard · {} gp", vans::GUARD)
                    },
                    "van:guard:",
                );
                let wages = vans::WAGE + if v.guard { vans::GUARD } else { 0 };
                w.foot(&format!("Send it off · {wages} gp"), "van:send:");
                w
            }
            Win::Bank => {
                let mut w = WinJ::new("bank", "Bank box");
                w.tabs
                    .push(("Bank box".into(), "banktab:0".into(), self.tab == 0));
                w.tabs
                    .push(("Backpack".into(), "banktab:1".into(), self.tab == 1));
                w.head.push(format!(
                    "🏦 {} gold in the bank · 🪙 {} carried",
                    pl.bank_gold, pl.gold
                ));
                w.foot("Deposit all gold", "bank:depgold");
                w.foot("Withdraw 100", "bank:wd:100");
                w.foot("Withdraw 1000", "bank:wd:1000");
                if self.tab == 0 {
                    if pl.bank.is_empty() {
                        w.head.push("The box is empty.".into());
                    }
                    for (k, it) in pl.bank.iter().enumerate() {
                        w.rows
                            .push(self.item_row(it).btn("Take", &format!("bank:take:{}", k)));
                    }
                } else {
                    for (k, it) in pl.pack.iter().enumerate() {
                        w.rows
                            .push(self.item_row(it).btn("Store", &format!("bank:put:{}", k)));
                    }
                }
                w
            }
            Win::Loot(cid) => {
                let c = self.corpses.iter().find(|c| c.id == cid)?;
                let mut w = WinJ::new("loot", &c.name);
                if c.gold > 0 {
                    w.rows.push(
                        Row::new("#10", &format!("{} gold coins", c.gold), "")
                            .btn("Take", "loot:gold"),
                    );
                }
                for (k, it) in c.items.iter().enumerate() {
                    w.rows
                        .push(self.item_row(it).btn("Take", &format!("loot:{}", k)));
                }
                if c.gold == 0 && c.items.is_empty() {
                    w.head.push("Nothing of value remains.".into());
                } else {
                    w.foot("Take all", "lootall");
                }
                w
            }
            Win::Craft => {
                let mut w = WinJ::new("craft", "Blacksmithy");
                let ing = pl.count(item_idx("ingot"));
                let myth = pl.count(item_idx("mythril"));
                let ores: u32 = ["ore", "silverore", "goldore", "mythrilore"]
                    .iter()
                    .map(|o| pl.count(item_idx(o)))
                    .sum();
                w.head.push(format!(
                    "Blacksmithy {:.1} · 🧱 {} ingots · 🪨 {} ore",
                    pl.sk(SMITHING),
                    ing,
                    ores
                ));
                if myth > 0 {
                    w.head.push(format!("✨ {} mythril ingots", myth));
                }
                if !pl.has_tool(SMITHING) {
                    w.head
                        .push("Thou needest a smith's hammer (the blacksmith sells them).".into());
                }
                for &(id, n, min) in RECIPES {
                    // mythril is shown once there is some to work
                    let mythril = recipe_metal(id) == "mythril";
                    if mythril && myth == 0 {
                        continue;
                    }
                    let have = if mythril { myth } else { ing };
                    let d = &ITEMS[item_idx(id)];
                    let ch = ((pl.skills[SMITHING] - min + 250) as f32 / 500.0).clamp(0.0, 1.0);
                    let mut r = Row::new(
                        &icon(d),
                        d.name,
                        &format!(
                            "{} {}ingots · {:.0}% success",
                            n,
                            if mythril { "mythril " } else { "" },
                            ch * 100.0
                        ),
                    )
                    .btn("Make", &format!("craft:{}", id));
                    r.dim = have < n || ch <= 0.0;
                    w.rows.push(r);
                }
                if self.near_obj(O_FORGE, 3) {
                    w.foot("Smelt all ore", "smelt");
                }
                w
            }
            Win::Fletch => {
                let mut w = WinJ::new("fletch", "Bowcraft");
                let logs = pl.count(item_idx("logs"));
                w.head.push(format!(
                    "Bowcraft {:.1} · 🪵 {} logs",
                    pl.sk(BOWCRAFT),
                    logs
                ));
                for &(id, n, need, min) in crate::game::bowcraft::FLETCH {
                    let d = &ITEMS[item_idx(id)];
                    let ch = self.fletch_chance(min);
                    let name = if n > 1 {
                        format!("{n} {}s", d.name)
                    } else {
                        d.name.to_string()
                    };
                    let mut r = Row::new(
                        &icon(d),
                        &name,
                        &format!("{need} logs · {:.0}% success", ch * 100.0),
                    )
                    .btn("Make", &format!("fletch:{id}"));
                    r.dim = logs < need || ch <= 0.0;
                    w.rows.push(r);
                }
                w
            }
            Win::Track => {
                let mut w = WinJ::new("track", "Tracking");
                w.head.push(format!(
                    "Tracking {:.1} · thou canst read the ground {:.0} paces about",
                    pl.sk(TRACKING),
                    self.track_range()
                ));
                if pl.tracked.is_empty() {
                    w.head.push("No signs of any creature about.".into());
                }
                let (px, py) = (self.ents[0].x, self.ents[0].y);
                for &id in &pl.tracked {
                    let Some(i) = self.find(id) else {
                        continue;
                    };
                    let e = &self.ents[i];
                    let d = e.dist(px, py);
                    let dir = self.compass_to(e.tile());
                    let r = Row::new(
                        "",
                        &cap(&e.name),
                        &format!("{dir}, {:.0} paces · {}", d, self.threat_word(i)),
                    )
                    .btn("Follow", &format!("trackto:{id}"));
                    w.rows.push(r);
                }
                w.foot("Look again", "track");
                w
            }
            Win::Bell(from) => {
                let mut w = WinJ::new("bell", "Little Agnes");
                w.head.push(
                    "Out on the water the great bell answers her. It will come, and it will carry thee. Once in a day, it is thought, is enough.".into(),
                );
                for t in self.hill_ways(from) {
                    let r = Row::new("🏝️", &economy::name(t), "")
                        .btn("Go", &format!("agnes:{t}"));
                    w.rows.push(r);
                }
                w.foot("Not now", "close");
                w
            }
            Win::Joinery => {
                let mut w = WinJ::new("joinery", "Carpentry");
                let logs = pl.count(item_idx("logs"));
                w.head.push(format!(
                    "Carpentry {:.1} · 🪵 {} logs",
                    pl.sk(CARPENTRY),
                    logs
                ));
                w.head
                    .push("Use a piece from thy pack inside thy house to set it down.".into());
                for &(id, _, need, min) in crate::game::carpentry::JOINERY {
                    let d = &ITEMS[item_idx(id)];
                    let ch = self.joinery_chance(min);
                    let mut r = Row::new(
                        &icon(d),
                        d.name,
                        &format!("{need} logs · {:.0}% success", ch * 100.0),
                    )
                    .btn("Make", &format!("join:{id}"));
                    r.dim = logs < need || ch <= 0.0;
                    w.rows.push(r);
                }
                if !pl.furniture.is_empty() {
                    w.foot("Take up thy furniture", "unfurnish");
                }
                w
            }
            Win::Scribe => {
                let mut w = WinJ::new("scribe", "Inscription");
                w.head.push(format!(
                    "Inscription {:.1} · 📃 {} blank · Mana {}/{}",
                    pl.sk(INSCRIBE),
                    pl.count(item_idx("blankscroll")),
                    p.mana,
                    p.mmana
                ));
                if pl.spells == 0 {
                    w.head
                        .push("Thy spellbook is empty: there is nothing to write out.".into());
                }
                for (k, s) in SPELLS.iter().enumerate() {
                    if pl.spells & (1 << k) == 0 {
                        continue;
                    }
                    let ch = self.scribe_chance(k);
                    let regs: Vec<String> = s
                        .regs
                        .iter()
                        .map(|r| format!("{}{}", ITEMS[item_idx(r)].icon, pl.count(item_idx(r))))
                        .collect();
                    let d = &ITEMS[item_idx(&format!("scroll_{}", s.id))];
                    let mut r = Row::new(
                        &icon(d),
                        &format!("{} scroll", s.name),
                        &format!(
                            "{} mana · {} · {:.0}% success",
                            CIRCLE_MANA[s.circle],
                            regs.join(" "),
                            ch * 100.0
                        ),
                    )
                    .btn("Write", &format!("scribe:{}", s.id));
                    r.dim = ch <= 0.0
                        || pl.count(item_idx("blankscroll")) == 0
                        || s.regs.iter().any(|g| pl.count(item_idx(g)) == 0);
                    w.rows.push(r);
                }
                w
            }
            Win::Tailor => {
                let mut w = WinJ::new("tailor", "Tailoring");
                w.head.push(format!(
                    "Tailoring {:.1} · 🐑 {} wool · 🧵 {} cloth",
                    pl.sk(TAILORING),
                    pl.count(item_idx("wool")),
                    pl.count(item_idx("cloth"))
                ));
                for &(id, n, from, need, min) in crate::game::tailoring::SEW {
                    let d = &ITEMS[item_idx(id)];
                    let s = &ITEMS[item_idx(from)];
                    let ch = self.sew_chance(min);
                    let name = if n > 1 {
                        format!("{n} {}s", d.name)
                    } else {
                        d.name.to_string()
                    };
                    let mut r = Row::new(
                        &icon(d),
                        &name,
                        &format!("{need} {} · {:.0}% success", s.name, ch * 100.0),
                    )
                    .btn("Make", &format!("sew:{id}"));
                    r.dim = pl.count(item_idx(from)) < need || ch <= 0.0;
                    w.rows.push(r);
                }
                w
            }
            Win::Alchemy => self.alchemy_window(),
            // the host puts the game itself up for this one (web/lines98)
            Win::Lines => {
                let mut w = WinJ::new("lines", "Lines");
                w.head.push(format!("Thy best: {}", pl.lines_best));
                w.foot("Leave the table", "close");
                w
            }
            // the host puts the library's pictures up for this one (web/library)
            Win::Library => {
                let mut w = WinJ::new("library", "The Library of Velaquara");
                w.foot("Leave the library", "close");
                w
            }
            Win::Shelf(lib) => {
                let mut w = WinJ::new(
                    "shelf",
                    if lib == "lotus" {
                        "The tales of the Lotus Isle"
                    } else {
                        "Old books: the history of Ardun"
                    },
                );
                for (k, b, read) in self.shelf(lib) {
                    let r = Row::new(if read { "\u{1f4d6}" } else { "\u{1f4d5}" }, b.title, b.by);
                    let l = if read { "Again" } else { "Read" };
                    w.rows.push(r.btn(l, &format!("book:{k}:0")));
                }
                w.foot("Put them back", "close");
                w
            }
            Win::Book(_, k, p) => {
                let b = &crate::game::books::books()[k];
                let mut w = WinJ::new("book", b.title);
                let (text, plate) = self.page(k, p);
                w.plate = plate.map(String::from);
                w.head = text
                    .split('\n')
                    .filter(|l| !l.is_empty())
                    .map(String::from)
                    .collect();
                if p > 0 {
                    w.foot("Back", &format!("book:{k}:{}", p - 1));
                }
                w.foot("The shelf", "shelf");
                if p + 1 < b.pages.len() {
                    let l = format!("Turn over \u{b7} {} of {}", p + 1, b.pages.len());
                    w.foot(&l, &format!("book:{k}:{}", p + 1));
                }
                w
            }
            Win::Painting(k) => {
                let (title, by) =
                    crate::bake::revue::TITLES[k.min(crate::bake::revue::PAINTINGS - 1)];
                let mut w = WinJ::new("painting", title);
                w.plate = Some(format!("painting:{k}"));
                w.head.push(by.into());
                w.foot("Step back", "close");
                w
            }
            Win::Shrine => {
                let mut w = WinJ::new("shrine", "The Shrine");
                let (head, foot) = self.shrine_lines();
                w.head = head;
                for (l, c) in foot {
                    w.foot(&l, &c);
                }
                w
            }
            Win::Res => {
                let mut w = WinJ::new("res", "Resurrection");
                w.head.push(
                    "A warm light surrounds thee. Wilt thou return to the world of the living?"
                        .into(),
                );
                w.foot("Yes", "res_yes");
                w.foot("No", "close");
                w
            }
        })
    }

    /// The HUD's line under the gold: the period of the day, the weather,
    /// the red moon, the Shadow.
    pub fn period_line(&self) -> String {
        let mut s = crate::pack::t(self.period()).to_string();
        let w = self.weather_word();
        if !w.is_empty() {
            s = format!("{s} · {}", crate::pack::t(w));
        }
        if self.blood_moon() {
            s = format!("{s} · {}", crate::pack::t("Blood Moon"));
        } else if self.evening() && !self.below() && !self.in_void() {
            // the moon, at its full or its new
            let m = self.moon_phase();
            if m > 0.95 {
                s = format!("{s} · {}", crate::pack::t("full moon"));
            } else if m < 0.05 {
                s = format!("{s} · {}", crate::pack::t("new moon"));
            }
        }
        if self.blessed() {
            s = format!("{s} · {}", crate::pack::t("blessed"));
        }
        if let Some(v) = self.vampire_word() {
            s = format!("{s} · {}", crate::pack::t(v));
        }
        if let Some(r) = self.rot_word() {
            s = format!("{s} · {}", crate::pack::t(r));
        }
        if self.in_shadow {
            s = format!("{s} · {}", crate::pack::t("in the Shadow"));
        }
        s
    }

    pub fn ui_cmd(&mut self, cmd: &str) {
        let a: Vec<&str> = cmd.split(':').collect();
        let arg = |k: usize| a.get(k).copied().unwrap_or("");
        let num = |k: usize| a.get(k).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
        // in a scene there is only the scene
        if self.in_scene() && a[0] != "scene" {
            return;
        }
        if self.crow.is_some() && a[0] != "crow" {
            return;
        }
        match a[0] {
            "crow" => {
                let what = arg(1).to_string();
                self.crow_cmd(&what, num(2).max(0) as usize);
            }
            "scene" => {
                let what = arg(1).to_string();
                self.scene_cmd(&what, num(2) as usize);
            }
            "cargo" => self.hire_on(num(1) as u32),
            "city" => self.win = Win::City(num(1).max(0) as usize),
            "speak" => {
                let n = |k: usize| (a.len() > k).then(|| num(k).max(0) as usize);
                let (t, of, why) = (num(1).max(0) as usize, n(2), n(3));
                self.speak_cmd(t, of, why);
            }
            "case" => {
                let what = arg(1).to_string();
                self.case_cmd(&what, num(2).max(0) as usize);
            }
            "feud" => {
                let what = arg(1).to_string();
                self.war_cmd(&what, num(2).max(0) as usize, num(3).max(0) as usize);
            }
            "life" => {
                let what = arg(1).to_string();
                self.life_cmd(&what, num(2).max(0) as u32, num(3) as u32);
            }
            "rival" => {
                let what = arg(1).to_string();
                self.rival_cmd(&what);
            }
            "met" => {
                let what = arg(1).to_string();
                self.met_cmd(&what);
            }
            "spy" => self.spy_cmd(num(1).max(0) as usize, num(2).max(0) as usize),
            "follow" => self.follow_city(num(1).max(0) as usize),
            "back_house" => self.back_house(num(1).max(0) as usize, num(2).max(0) as usize),
            "physic" => self.physic_convoy(num(1) as u32),
            "van" if arg(1) == "open" => self.win = Win::Van(num(2) as u32),
            "back" if arg(1) == "open" => self.win = Win::Back(num(2) as u32),
            "back" => match self.van_ctx() {
                Some(t) => {
                    let (op, a) = (arg(1).to_string(), arg(2).to_string());
                    self.back_cmd(t, &op, &a, num(3));
                }
                None => self.msg("Thou art too far away to trade.", C_WARN),
            },
            "van" => match self.van_ctx() {
                Some(t) => {
                    let (op, a) = (arg(1).to_string(), arg(2).to_string());
                    self.van_cmd(t, &op, &a, num(3));
                }
                None => self.msg("Thou art too far away to trade.", C_WARN),
            },
            "shelf" => self.open_shelf(),
            "book" => self.turn_to(num(1).max(0) as usize, num(2).max(0) as usize),
            "passage" => self.take_passage(num(1) as u32),
            "longship" => self.take_longship(num(1) as u32),
            "trouble" => {
                let what = arg(1).to_string();
                self.trouble_cmd(&what, num(2) as u32);
            }
            "elf" => {
                let what = arg(1).to_string();
                self.elf_cmd(&what, num(2) as u32, num(3) as u16);
            }
            "purse" => {
                let what = arg(1).to_string();
                self.purse_cmd(&what, num(2) as u32, num(3));
            }
            "st" => self.studio_cmd(cmd.get(3..).unwrap_or("")),
            "create" => {
                // create:name:f|m:hair:template[:s1:s2:s3]
                let custom = [num(5) as usize, num(6) as usize, num(7) as usize];
                self.create(arg(1), arg(2) == "f", num(3) as usize, arg(4), custom);
            }
            "open" => {
                self.win = match arg(1) {
                    "pack" => Win::Pack,
                    "skills" => Win::Skills,
                    "spells" => Win::Spells,
                    "paperdoll" => Win::Paperdoll,
                    "journal" => Win::Journal,
                    "quests" => Win::Quests,
                    "calendar" => Win::Calendar(0),
                    "help" => Win::Help,
                    "map" => Win::Map,
                    "chronicle" => Win::Chronicle,
                    "cities" => Win::Cities,
                    "bank" => {
                        if self.near_npc(V_BANKER) {
                            self.tab = 0;
                            Win::Bank
                        } else {
                            Win::None
                        }
                    }
                    _ => Win::None,
                };
            }
            "cal" => self.win = Win::Calendar((num(1) as i32).clamp(0, 11)),
            "fete" => self.win = Win::Fete(num(1) as usize),
            "leaf" => {
                self.tales.sure = None;
                self.win = Win::Quest(num(1) as u16);
            }
            "again" => {
                let id = num(1) as u16;
                if arg(2) != "yes" {
                    self.tales.sure = Some(id);
                } else if self.tales.sure == Some(id) {
                    self.play_again(id);
                }
            }
            "seek" => self.seek(num(1) as u16),
            // travel: walk to a tile picked on the big map
            "goto" => {
                let (x, y) = (num(1) as i32, num(2) as i32);
                self.cancel_activity();
                self.pl.chase = false;
                self.ents[0].combat.target = 0;
                if self.walk_to(x, y, 1) {
                    self.msg("Thou settest out.", C_SYS);
                } else {
                    self.msg("Thou canst find no way there from here.", C_WARN);
                }
            }
            "toggle" => {
                let w = match arg(1) {
                    "pack" => Win::Pack,
                    "skills" => Win::Skills,
                    "spells" => Win::Spells,
                    "paperdoll" => Win::Paperdoll,
                    "journal" => Win::Journal,
                    "quests" => Win::Quests,
                    "calendar" => Win::Calendar(0),
                    "map" => Win::Map,
                    "chronicle" => Win::Chronicle,
                    "cities" => Win::Cities,
                    _ => Win::Help,
                };
                self.win = if self.win == w { Win::None } else { w };
            }
            "close" => self.win = Win::None,
            "dice" => {
                self.pl.dice_log = !self.pl.dice_log;
                self.msg(
                    if self.pl.dice_log {
                        "The dice will be shown in the journal."
                    } else {
                        "The dice will roll unseen."
                    },
                    C_SYS,
                );
            }
            // a game of Lines played out at the pub's table: lines:<score>
            "lines" => self.lines_score(num(1)),
            // what is carried is set down (`carry.rs`)
            "escape" | "canceltarget" if self.pl.carry.is_some() => {
                self.put_down(true);
            }
            // a lit flask cannot be put away: only thrown (`blast.rs`)
            "escape" | "canceltarget" if self.blast.held.is_some() => {
                self.pl.tool_target = Some(crate::game::blast::THROW);
                self.msg("The fuse is lit! Throw it, quickly!", C_WARN);
            }
            "escape" => {
                if self.pl.targeting >= 0 || self.pl.tool_target.is_some() {
                    self.pl.targeting = -1;
                    self.pl.tool_target = None;
                } else {
                    self.win = Win::None;
                }
            }
            "war" => self.toggle_war(),
            "block" => self.set_block(arg(1) == "1"),
            "kick" => self.kick(),
            "jump" => self.jump(),
            "ride" => self.ride(),
            "yardreset" => {
                self.yard_reset();
                self.win = Win::None;
            }
            "fetchcar" => {
                if self.near_npc(V_ENGINE) {
                    self.fetch_carriage();
                    self.win = Win::None;
                }
            }
            "coursereset" => {
                if self.near_npc(V_ENGINE) {
                    self.course_reset();
                    self.win = Win::None;
                }
            }
            "fetchhorse" => {
                if self.near_npc(self.steed_keeper()) {
                    self.fetch_horse();
                    self.win = Win::None;
                }
            }
            "bandage" => self.bandage(),
            "potion" => self.drink_potion(),
            "cast" => {
                let k = num(1) as usize;
                if k < SPELLS.len() {
                    self.begin_cast(k);
                }
            }
            "lastspell" => {
                if self.pl.last_spell >= 0 {
                    self.begin_cast(self.pl.last_spell as usize);
                } else {
                    self.win = Win::Spells;
                }
            }
            "canceltarget" => {
                self.pl.targeting = -1;
                self.pl.tool_target = None;
            }
            "use" => self.use_item(num(1) as usize),
            "lamp" => self.lamp_button(),
            "sleep" => self.sleep_cmd(),
            "room" => self.take_room(num(1) as u32),
            "fair" => {
                let what = arg(2).to_string();
                self.fair_cmd(num(1) as u32, &what)
            }
            "street" => {
                let what = arg(1).to_string();
                self.street_cmd(&what, num(2) as u32)
            }
            "watch" => {
                let what = arg(1).to_string();
                self.watch_cmd(&what, num(2) as u32)
            }
            "pit" => {
                let what = arg(1).to_string();
                self.pit_cmd(&what, num(2) as u32)
            }
            "stone" => {
                let what = arg(1).to_string();
                self.stone_cmd(&what, num(2) as u32)
            }
            "throne" => {
                let what = arg(1).to_string();
                self.throne_cmd(&what, num(2) as u32)
            }
            "quay" => {
                let (what, a) = (arg(1).to_string(), arg(2).to_string());
                self.quay_cmd(&what, &a, num(3))
            }
            "moss" => {
                let what = arg(1).to_string();
                self.moss_cmd(&what, num(2) as u32)
            }
            "race" => {
                let what = arg(1).to_string();
                self.race_cmd(&what, num(2), num(3))
            }
            "revel" => {
                let what = arg(2).to_string();
                self.revel_cmd(num(1) as u32, &what)
            }
            "hup" => self.hup(),
            "mam" => {
                let what = arg(1).to_string();
                self.mam_cmd(&what, num(2) as u32)
            }
            "fury" => self.fury_cmd(),
            "thief" => {
                let what = arg(1).to_string();
                self.thief_cmd(&what, num(2) as u32)
            }
            "heart" => {
                let what = arg(2).to_string();
                self.heart_cmd(num(1) as u32, &what)
            }
            "witch" => {
                let what = arg(2).to_string();
                self.witch_cmd(num(1) as u32, &what)
            }
            "feast" => {
                let what = arg(2).to_string();
                self.lamp_cmd(num(1) as u32, &what)
            }
            "dance" => {
                let what = arg(2).to_string();
                self.dance_cmd(num(1) as u32, &what, num(3) as usize)
            }
            "dig" => self.dig_treasure(),
            "tame" => self.start_tame(num(1) as u32),
            "pet" if arg(2) == "name" => self.name_pet(num(1) as u32, arg(3)),
            "pet" => self.pet_cmd(num(1) as u32, arg(2)),
            "quest" => self.quest_cmd(arg(1)),
            "tale" => {
                let what = arg(1).to_string();
                self.tale_cmd(&what, num(2) as usize, num(3) as usize);
            }
            "drop" => {
                let k = num(1) as usize;
                if k < self.pl.pack.len() && !self.pl.pack[k].blessed {
                    let it = self.pl.pack.remove(k);
                    self.msg(&format!("You discard {}.", it.label()), C_SYS);
                }
            }
            "unequip" => self.unequip(arg(1)),
            "vendor" => {
                let id = num(1) as u32;
                // (nor will just anyone trade with one: `game/hearts.rs`)
                if self.find(id).is_none_or(|i| !self.spurns(i)) {
                    self.win = Win::Vendor(id, arg(2) == "sell");
                }
            }
            "buy" => self.buy(arg(1), num(2).max(1) as u32),
            "sell" => self.sell(num(1) as usize, num(2).max(1) as u32),
            "banktab" => self.tab = num(1) as u8,
            "bank" => self.bank(arg(1), num(2)),
            "loot" => {
                self.loot(arg(1));
            }
            "lootall" => {
                if let Win::Loot(cid) = self.win {
                    loop {
                        let Some(c) = self.corpses.iter().find(|c| c.id == cid) else {
                            break;
                        };
                        if c.gold > 0 {
                            self.loot("gold");
                        } else if !c.items.is_empty() {
                            if !self.loot("0") {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                    self.win = Win::None;
                }
            }
            "craft" => self.craft(arg(1)),
            "brew" => self.brew(arg(1), arg(2).parse().unwrap_or(1)),
            "alch" => {
                self.pl.mixing = arg(1) == "1";
                self.touch_ui();
            }
            "mortar" if arg(1).is_empty() => self.mortar_empty(),
            "mortar" => self.mortar_add(arg(1)),
            "grind" => self.grind(),
            "card" => self.bring_card(arg(1).parse().unwrap_or(0)),
            "learnmix" => self.learn_mix(arg(1).parse().unwrap_or(0), arg(2).parse().unwrap_or(99)),
            "fletch" => self.fletch(arg(1)),
            "sew" => self.sew(arg(1)),
            "scribe" => self.scribe(arg(1)),
            "join" => self.join(arg(1)),
            "agnes" => self.ride_hill(num(1) as usize),
            "unfurnish" => self.take_up_furniture(),
            "hide" => self.hide(),
            "track" => self.start_tracking(),
            "trackto" => self.follow_track(num(1) as u32),
            "smelt" => self.smelt(),
            "shrine" => self.shrine_cmd(arg(1)),
            "cleanse" => {
                if self.near_npc(V_HEALER) {
                    self.healer_cleanse();
                }
            }
            "tend" => {
                if self.near_npc(V_HEALER) && !self.fallen() {
                    self.tend();
                }
            }
            "curerot" => {
                if self.near_npc(V_HEALER) {
                    self.healer_cure_rot();
                }
            }
            "liftcurse" => {
                if self.near_npc(V_HEALER) {
                    self.lift_curse();
                } else {
                    self.msg("Only a healer can lift a curse.", C_WARN);
                }
            }
            "res_yes" => {
                let shrine = self.near_obj(O_ANKH, 3);
                let ok = (self.near_npc(V_HEALER) && !self.fallen()) || shrine;
                if ok {
                    self.resurrect();
                } else {
                    if self.near_npc(V_HEALER) && self.fallen() {
                        self.msg(
                            "The healer turns away from thee. Only a shrine will raise the fallen.",
                            C_WARN,
                        );
                    } else {
                        self.msg("Thou must be near a healer or an ankh shrine.", C_WARN);
                    }
                }
            }
            "zoom" => {
                let f = if arg(1) == "in" { 1.15 } else { 1.0 / 1.15 };
                self.zoom_by(f);
            }
            _ => {}
        }
        self.touch_ui();
    }

    pub fn zoom_by(&mut self, f: f32) {
        self.zoom_mul = (self.zoom_mul * f).clamp(0.4, 2.0);
        self.apply_zoom();
    }
    pub fn apply_zoom(&mut self) {
        // one world unit per art pixel: a 64-pixel floor tile, Pagan's framing
        self.zoom = self.pix.max(0.25) * self.zoom_mul;
    }

    fn near_npc(&self, v: usize) -> bool {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        self.ents
            .iter()
            .any(|e| e.k == EK::Npc(v) && e.dist(px, py) <= 5.0)
    }

    /// What is aboard, what the town sells straight into the wagon, and what is
    /// in the pack: a caravan's, or a mammoth's.
    fn cart_rows(
        &self,
        w: &mut WinJ,
        v: &vans::Van,
        town: usize,
        word: &str,
        fetch: &dyn Fn(usize) -> String,
    ) {
        for (j, &(ix, n)) in v.load.iter().enumerate() {
            let it = Item::new(ix, n);
            let mut r = self.item_row(&it);
            r.sub = format!("aboard · {}", fetch(ix));
            w.rows
                .push(r.btn("Take off", &format!("{word}:unload:{j}")));
        }
        // what the town sells, straight into the wagon
        for sid in self.van_wares(town) {
            let ix = item_idx(sid);
            let d = &ITEMS[ix];
            let Some((t, g, size)) = self.market_of(d) else {
                continue;
            };
            let (cost, left) = (self.load_cost(d, 10), self.sim.economy.left(t, g, size));
            let mut r = Row::new(
                &icon(d),
                d.name,
                &format!("ten for {cost} gp · {}", fetch(ix)),
            )
            .btn("+10", &format!("{word}:buy:{sid}:10"))
            .btn("Fill", &format!("{word}:buy:{sid}:999"));
            r.dim = left == 0 || v.takes(ix) == 0 || self.pl.gold * 10 < cost;
            w.rows.push(r);
        }
        // and what is in the pack
        for (k, it) in self.pl.pack.iter().enumerate() {
            if it.magic != 0 || good_of(it.def()).is_none() {
                continue;
            }
            let mut r = self.item_row(it);
            r.sub = format!("in thy pack · {}", fetch(it.id));
            r.dim = v.takes(it.id) == 0;
            w.rows
                .push(r.btn("Load", &format!("{word}:load:{k}:{}", it.qty)));
        }
    }

    /// The town whose provisioner the player is loading a caravan before.
    fn van_ctx(&self) -> Option<usize> {
        let (Win::Van(id) | Win::Back(id)) = self.win else {
            return None;
        };
        let e = &self.ents[self.find(id)?];
        if e.k != EK::Npc(V_PROV) || e.dist(self.ents[0].x, self.ents[0].y) > 5.0 {
            return None;
        }
        self.trade_town()
    }

    fn vendor_ctx(&self) -> Option<(usize, bool, usize)> {
        if let Win::Vendor(id, sell) = self.win {
            let i = self.find(id)?;
            if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0 {
                return None;
            }
            if let EK::Npc(v) = self.ents[i].k {
                return Some((v, sell, i));
            }
        }
        None
    }

    /// Will a shopkeeper of this kind buy such a thing? (Provisioners in the
    /// cities of China deal in all that the towns make.)
    fn takes(&self, v: usize, d: &ItemDef) -> bool {
        let vd = &VENDORS[v];
        vd.buys.contains(&d.k)
            || vd.buys_ids.contains(&d.id)
            || (v == V_PROV && self.market_of(d).is_some())
    }

    fn buy(&mut self, id: &str, n: u32) {
        let Some((_, _, vi)) = self.vendor_ctx() else {
            self.msg("Thou art too far away to trade.", C_WARN);
            self.win = Win::None;
            return;
        };
        if self.pl.ghost || !self.wares(vi).contains(&id) {
            return;
        }
        let ix = item_idx(id);
        let d = &ITEMS[ix];
        // a steam carriage from the engine-master (`game/carriage.rs`)
        if let Some(m) = crate::game::carriage::SPECS
            .iter()
            .position(|s| s.item == id)
        {
            let price = self.buy_price(d) as i64;
            if self.buy_carriage(m, price) {
                self.win = Win::None;
            }
            return;
        }
        // a tusker from the mahout (`game/mahout.rs`): a horse goes in part
        // payment
        if id == "elephant" {
            let price = self.buy_price(d) as i64;
            if self.buy_elephant(price) {
                self.win = Win::None;
            }
            return;
        }
        if d.k == K::Mount && self.pl.horse.is_some() {
            let w = self.steed_word();
            let a = if w == "elephant" { "an" } else { "a" };
            self.msg(
                &format!("Thou hast {a} {w} already, and canst ride but one."),
                C_WARN,
            );
            return;
        }
        let n = if d.stack { n } else { 1 };
        if let Some((t, g, size)) = self.market_of(d) {
            if self.sim.economy.left(t, g, size) < n {
                self.msg("There is not so much of it to be had in the town.", C_WARN);
                return;
            }
        }
        let cost = self.buy_cost(d, n);
        if self.pl.gold < cost {
            self.msg("Thou canst not afford that.", C_WARN);
            return;
        }
        self.pl.gold -= cost;
        self.goods_moved(d, -(n as i32));
        if d.k == K::Mount {
            self.msg(&format!("You buy a {} for {} gold.", d.name, cost), C_GOLD);
            self.lead_out_horse(horse_coat_of(id));
            self.win = Win::None;
            return;
        }
        self.pl.add(Item::new(ix, n));
        let label = Item::new(ix, n).label();
        self.msg(&format!("You buy {} for {} gold.", label, cost), C_GOLD);
        self.sfx_me(crate::game::sfx::S_COIN);
    }

    fn sell(&mut self, k: usize, n: u32) {
        let Some((v, _, _)) = self.vendor_ctx() else {
            self.msg("Thou art too far away to trade.", C_WARN);
            self.win = Win::None;
            return;
        };
        if k >= self.pl.pack.len() {
            return;
        }
        let it = self.pl.pack[k].clone();
        let d = it.def();
        if !self.takes(v, d) {
            return;
        }
        let n = n.min(it.qty);
        let gold = self.sell_gain(&it, n);
        if it.magic == 0 {
            self.goods_moved(d, n as i32);
        }
        self.pl.pack[k].qty -= n;
        if self.pl.pack[k].qty == 0 {
            self.pl.pack.remove(k);
        }
        self.pl.gold += gold;
        self.sfx_me(crate::game::sfx::S_COIN);
        self.msg(
            &format!(
                "You sell {} for {} gold.",
                Item { qty: n, ..it }.label(),
                gold
            ),
            C_GOLD,
        );
    }

    fn bank(&mut self, op: &str, n: i64) {
        if !self.near_npc(V_BANKER) && !self.in_own_house() {
            self.msg("Thou must be near a banker.", C_WARN);
            self.win = Win::None;
            return;
        }
        match op {
            "depgold" => {
                let g = self.pl.gold;
                self.pl.bank_gold += g;
                self.pl.gold = 0;
                self.msg(&format!("Thou hast deposited {} gold.", g), C_GOLD);
            }
            "wd" => {
                let g = n.min(self.pl.bank_gold);
                self.pl.bank_gold -= g;
                self.pl.gold += g;
                self.msg(&format!("Thou hast withdrawn {} gold.", g), C_GOLD);
            }
            "put" => {
                let k = n as usize;
                if k < self.pl.pack.len() {
                    let it = self.pl.pack.remove(k);
                    if it.def().stack {
                        if let Some(e) = self
                            .pl
                            .bank
                            .iter_mut()
                            .find(|e| e.id == it.id && e.blessed == it.blessed)
                        {
                            e.qty += it.qty;
                            return;
                        }
                    }
                    self.pl.bank.push(it);
                }
            }
            "take" => {
                let k = n as usize;
                if k < self.pl.bank.len() {
                    let it = self.pl.bank.remove(k);
                    self.pl.add(it);
                }
            }
            _ => {}
        }
    }

    fn loot(&mut self, what: &str) -> bool {
        let Win::Loot(cid) = self.win else {
            return false;
        };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let Some(ci) = self.corpses.iter().position(|c| c.id == cid) else {
            return false;
        };
        let c = &self.corpses[ci];
        if ((c.x as f32 - px).abs()).max((c.y as f32 - py).abs()) > 2.5 {
            self.msg("That is too far away.", C_WARN);
            self.win = Win::None;
            return false;
        }
        if self.pl.ghost {
            self.msg("Thou canst not carry things as a ghost.", C_WARN);
            return false;
        }
        if what == "gold" {
            let g = self.corpses[ci].gold;
            self.corpses[ci].gold = 0;
            self.pl.gold += g;
            if g > 0 {
                self.msg(&format!("You take {} gold.", g), C_GOLD);
            }
        } else {
            let k: usize = what.parse().unwrap_or(usize::MAX);
            if k >= self.corpses[ci].items.len() {
                return false;
            }
            let it = self.corpses[ci].items.remove(k);
            self.msg(&format!("You take {}.", it.label()), C_SYS);
            self.pl.add(it);
        }
        let c = &self.corpses[ci];
        if c.player && c.items.is_empty() && c.gold == 0 {
            self.corpses[ci].t = 5.0;
            self.corpses[ci].player = false;
        }
        true
    }
}
