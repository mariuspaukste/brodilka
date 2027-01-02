//! Quests made in the build studio, told in Lua (`crate::lua`).
//!
//! A quest is a script in the plan, or a form filled in there that one is
//! made from (`form.rs`), so the two are played by the same means. When the
//! world begins, and whenever the plan's quests have changed, each script is
//! run once from top to bottom: it finds its people and says what is to
//! happen when (`person:topic`, `on.slain`, `on.reach`, `every` ...). What
//! it hands over is kept in `Tale::on` and called as those things come
//! about. A conversation, or anything with a `wait` in it, is a thread of
//! its own, stopped until the player has chosen or the time is up.
//!
//! What a quest has come to is `Kept`, by the quest's number, and is saved
//! with the game: the script itself starts afresh each time, but for what
//! it has put in its table `keep`.
//!
//! A script that fails says so once and in the console (`quest`), and the
//! game goes on.
use super::scene::Hold;
use super::*;
use crate::lua::{Args, Co, Host, Lua, Nobody, Oops, Out, Reply, Value, HOST};
use crate::world::plan::{Cell, PlanQuest};
use std::collections::{BTreeMap, VecDeque};

pub mod form;
#[cfg(test)]
mod tests;

/// the creatures a quest sets down, by `Ent::spawner`
pub const QUEST_FOE: i32 = -100;
/// how far off its routine one may be before it is seen to, and how near the
/// player must be for it to be walked and not skipped
const OFF: i32 = 2;
const SEEN: f32 = 26.0;

/// The game's functions, by their place here from `HOST` on. The rest of
/// what a script sees is said in Lua (`PRELUDE`).
const FUNCS: [&str; 67] = [
    "print",
    "say",
    "choose",
    "wait",
    "stage",
    "journal",
    "mark",
    "unmark",
    "finish",
    "begun",
    "done",
    "give",
    "take",
    "has",
    "fame",
    "karma",
    "tell",
    "foes",
    "foes_left",
    "lay",
    "near",
    "hour",
    "fete",
    "sound",
    "teleport",
    "place",
    "heal",
    "_on",
    "_who",
    "_say",
    "_go",
    "_back",
    "_at",
    "_player",
    "again",
    "day",
    "weather",
    "hurt",
    "skill",
    "befriend",
    "title",
    "unlay",
    "build",
    "ground",
    "clear",
    "scene",
    "camera",
    "fade",
    "shake",
    "_walk",
    "_face",
    "_act",
    "_hide",
    "till",
    "kept",
    "_town",
    "_fortune",
    "read",
    "_quiet",
    "_truce",
    "picture",
    "eclipse",
    "grumholm",
    "about",
    "_regard",
    "_think",
    "_hen",
];

const PRELUDE: &str = r#"
keep = {}
local Person = {}
Person.__index = Person
Person.__tostring = function(p) return p.name end
function person(name)
  _who(name)
  return setmetatable({name = name}, Person)
end
function Person:topic(label, f)
  if not f then label, f = title(), label end
  _on("talk", f, self.name, label)
end
function Person:say(s) _say(self.name, s) end
function Person:go(a, b) _go(self.name, a, b) end
function Person:hide() _hide(self.name, true) end
function Person:show() _hide(self.name, false) end
function Person:walk(a, b) _walk(self.name, a, b) end
function Person:face(a, b)
  if getmetatable(a) == Person then a = a:spot() end
  _face(self.name, a, b)
end
function Person:act(what) _act(self.name, what) end
hero = setmetatable({name = "@"}, Person)
function Person:regard() return _regard(self.name) end
function Person:think(n) _think(self.name, n) end
function Person:hen(yes) _hen(self.name, yes) end
function Person:back() _back(self.name) end
function Person:spot() return _at(self.name) end
function Person:near(r) return near(self:spot(), r) end

function spot(a, b)
  if type(a) == "table" then return a end
  if b then return {x = a, y = b} end
  return place(a)
end
function player() return _player() end
function night() local h = hour() return h >= 20 or h < 5 end

on = {}
function on.slain(what, f)
  if not f then what, f = nil, what end
  _on("slain", f, what)
end
function on.reach(where, r, f)
  if not f then r, f = 3, r end
  _on("reach", f, where, r)
end
function on.found(what, f)
  if not f then what, f = nil, what end
  _on("found", f, what)
end
function on.use(where, f) _on("use", f, where) end
function on.hour(h, f) _on("hour", f, h) end
function on.morning(f) _on("hour", f, 6) end
function on.dusk(f) _on("hour", f, 19) end
function every(s, f) _on("every", f, s) end
function after(s, f) _on("after", f, s) end
"#;

/// What is to be done when something comes about.
#[derive(Clone)]
enum When {
    Talk(String, Value),
    Slain(Option<String>),
    /// and whether the player is within
    Reach(i32, i32, f32, bool),
    Found(Option<String>),
    /// a place touched
    Use(i32, i32),
    /// and whether it was that hour when last looked
    Hour(i32, bool),
    /// how often, and how long till it is due
    Every(f32, f32),
    After(f32),
}
struct Hook {
    when: When,
    f: Value,
}

/// A quest being played.
struct Tale {
    id: u16,
    title: String,
    /// (away while it runs)
    lua: Option<Lua>,
    on: Vec<Hook>,
    /// threads that wait, and for how long yet
    tasks: Vec<(Co, f32)>,
    /// how often it has failed, and how last
    failed: u32,
    wrong: String,
    /// what the list of quests says of it (`game/ledger.rs`)
    about: ledger::About,
}

/// Creatures a quest has set down: by what name it asks after them, what
/// they are, how many are left, where.
#[derive(Clone, Debug, PartialEq)]
struct Foes {
    tag: String,
    mon: usize,
    left: u32,
    x: i32,
    y: i32,
}

/// What a quest has come to.
#[derive(Clone, Debug, Default, PartialEq)]
struct Kept {
    begun: bool,
    done: bool,
    stage: i32,
    /// what the journal says, and, when it is over, how it ended
    journal: String,
    mark: Option<(String, i32, i32)>,
    foes: Vec<Foes>,
    /// things of the quest's own: carried, and lying about
    things: Vec<String>,
    lies: Vec<(String, i32, i32)>,
    vals: Vec<(String, Plain)>,
    /// folk it has taken out of sight, by name
    away: Vec<String>,
    /// what it has built and cleared: tiles, as they are to be
    land: Vec<(usize, Cell)>,
    /// it has been told before by this one, and is being played again
    again: bool,
    /// whose opinion of the player it has changed
    felt: Vec<String>,
}
/// how many tiles one quest may change
const LAND: usize = 800;
#[derive(Clone, Debug, PartialEq)]
enum Plain {
    Num(f64),
    Str(String),
    Bool(bool),
}
impl Plain {
    fn of(v: &Value) -> Option<Plain> {
        match v {
            Value::Num(n) => Some(Plain::Num(*n)),
            Value::Str(s) => Some(Plain::Str(s.to_string())),
            Value::Bool(b) => Some(Plain::Bool(*b)),
            _ => None,
        }
    }
    fn value(&self) -> Value {
        match self {
            Plain::Num(n) => Value::Num(*n),
            Plain::Str(s) => Value::str(s),
            Plain::Bool(b) => Value::Bool(*b),
        }
    }
}

/// A conversation in a quest: whom with, what has been said since the last
/// choice, and what there is to choose from (nothing: it is over).
struct Talk {
    quest: u16,
    who: u32,
    lines: Vec<String>,
    asks: Vec<String>,
    co: Option<Co>,
}

#[derive(Default)]
pub struct Tales {
    /// the quests of the plan, and whether they are to be begun anew
    want: Vec<PlanQuest>,
    /// and those of the founded towns (`petitions.rs`)
    town: Vec<PlanQuest>,
    stale: bool,
    list: Vec<Tale>,
    kept: BTreeMap<u16, Kept>,
    talk: Option<Talk>,
    /// folk a quest has sent somewhere, by name
    pub(super) sent: BTreeMap<String, (i32, i32)>,
    log: VecDeque<String>,
    /// the creatures set down: which, of which quest, and by what name
    foe_of: Vec<(u32, u16, String)>,
    /// what each topic with the one spoken to is called, by quest and hook
    topics: BTreeMap<(u16, usize), String>,
    /// scenes that wait to begin, by their quests
    pub(super) scenes: Vec<(u16, Value)>,
    /// folk out of sight for a quest's sake
    pub away: Vec<u32>,
    /// the tiles quests have changed, as they were
    land: Vec<(usize, Cell)>,
    /// the quest whose beginning is marked on the map
    pub seek: Option<u16>,
    /// the quest that the player is being asked about: is it to be played
    /// again?
    pub sure: Option<u16>,
}

impl Tales {
    /// The plan's quests, from the studio.
    pub(super) fn hand(&mut self, q: &[PlanQuest]) {
        if self.want != q {
            self.want = q.to_vec();
            self.stale = true;
        }
    }
    /// The tales of a founded town, besides the plan's.
    pub(super) fn town_hand(&mut self, v: Vec<PlanQuest>) {
        self.town.extend(v);
        self.stale = true;
    }
    pub(super) fn town_has(&self, first: u16) -> bool {
        self.town.iter().any(|q| q.id == first)
    }
    pub(super) fn town_drop(&mut self, first: u16, n: u16) {
        self.town.retain(|q| !(first..first + n).contains(&q.id));
        for k in first..first + n {
            self.kept.remove(&k);
        }
        self.list.retain(|t| !(first..first + n).contains(&t.id));
        self.stale = true;
    }
    pub(super) fn at(&self, id: u16) -> Option<usize> {
        self.list.iter().position(|t| t.id == id)
    }
    /// A function of quest `k` as a thread, to be run.
    pub(super) fn thread(&self, k: usize, f: Value) -> Option<Co> {
        Some(self.list.get(k)?.lua.as_ref()?.start(f))
    }
    /// Have them all begun again from what they have come to.
    pub(super) fn begin_anew(&mut self) {
        self.stale |= !self.want.is_empty() || !self.town.is_empty();
    }
    /// How far a quest is: 0 not begun, 1 under way, 2 done.
    pub(super) fn how(&self, id: u16) -> u8 {
        self.kept
            .get(&id)
            .map_or(0, |k| k.begun as u8 + k.done as u8)
    }
    /// A quest is as if never heard of.
    pub(super) fn forget(&mut self, id: u16) {
        self.kept.remove(&id);
        // (what it was doing would be kept again as it ends)
        self.list.retain(|t| t.id != id);
        self.stale = true;
    }
    fn log(&mut self, s: String) {
        self.log.push_back(s);
        while self.log.len() > 60 {
            self.log.pop_front();
        }
    }
    /// What lies about for the player to find, for the renderer.
    pub fn lying(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.kept
            .iter()
            .filter(|(id, _)| self.list.iter().any(|t| t.id == **id))
            .flat_map(|(_, k)| k.lies.iter().map(|l| (l.1, l.2)))
    }
    /// The things of quests the player carries, and of which quest.
    pub fn carried(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.list.iter().flat_map(|t| {
            let k = self.kept.get(&t.id);
            k.into_iter()
                .flat_map(|k| k.things.iter())
                .map(|s| (s.as_str(), t.title.as_str()))
        })
    }
}

fn hex(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"_- .'".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02x}"));
        }
    }
    o
}
fn unhex(s: &str) -> String {
    let b = s.as_bytes();
    let mut o = vec![];
    let mut i = 0;
    while i < b.len() {
        let n = (b[i] == b'%')
            .then(|| {
                s.get(i + 1..i + 3)
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
            })
            .flatten();
        o.push(n.unwrap_or(b[i]));
        i += 1 + 2 * n.is_some() as usize;
    }
    String::from_utf8_lossy(&o).into_owned()
}

impl Kept {
    fn line(&self) -> String {
        let mut v = vec![
            format!("s,{},{},{}", self.begun as u8, self.done as u8, self.stage),
            format!("j,{}", hex(&self.journal)),
        ];
        if let Some((n, x, y)) = &self.mark {
            v.push(format!("m,{},{x},{y}", hex(n)));
        }
        for f in &self.foes {
            v.push(format!(
                "f,{},{},{},{},{}",
                hex(&f.tag),
                MONS[f.mon].id,
                f.left,
                f.x,
                f.y
            ));
        }
        for t in &self.things {
            v.push(format!("t,{}", hex(t)));
        }
        for n in &self.away {
            v.push(format!("a,{}", hex(n)));
        }
        if self.again {
            v.push("r".into());
        }
        for n in &self.felt {
            v.push(format!("h,{}", hex(n)));
        }
        for (n, x, y) in &self.lies {
            v.push(format!("l,{},{x},{y}", hex(n)));
        }
        for (i, c) in &self.land {
            v.push(format!("g,{i},{}", c.text()));
        }
        for (k, p) in &self.vals {
            v.push(match p {
                Plain::Num(n) => format!("n,{},{n}", hex(k)),
                Plain::Str(s) => format!("w,{},{}", hex(k), hex(s)),
                Plain::Bool(b) => format!("b,{},{}", hex(k), *b as u8),
            });
        }
        v.join(";")
    }
    fn parse(s: &str) -> Kept {
        let mut k = Kept::default();
        for e in s.split(';') {
            let f: Vec<&str> = e.split(',').collect();
            let int = |i: usize| f.get(i).and_then(|v| v.parse::<i32>().ok());
            let text = |i: usize| f.get(i).map_or(String::new(), |v| unhex(v));
            let at = |i: usize| {
                let (x, y) = (int(i)?, int(i + 1)?);
                inb(x, y).then_some((x, y))
            };
            match f[0] {
                "s" => {
                    k.begun = int(1) == Some(1);
                    k.done = int(2) == Some(1);
                    k.stage = int(3).unwrap_or(0);
                }
                "j" => k.journal = text(1),
                "m" => k.mark = at(2).map(|(x, y)| (text(1), x, y)),
                "f" => {
                    let mon = MONS.iter().position(|m| Some(&m.id) == f.get(2));
                    if let (Some(mon), Some(n), Some((x, y))) = (mon, int(3), at(4)) {
                        k.foes.push(Foes {
                            tag: text(1),
                            mon,
                            left: n.clamp(0, 30) as u32,
                            x,
                            y,
                        });
                    }
                }
                "a" => k.away.push(text(1)),
                "r" => k.again = true,
                "h" => k.felt.push(text(1)),
                "t" => k.things.push(text(1)),
                "l" => k.lies.extend(at(2).map(|(x, y)| (text(1), x, y))),
                "g" => {
                    let c = f.get(2).and_then(|c| Cell::parse(c));
                    if let (Some(i @ 0..), Some(c)) = (int(1), c) {
                        if (i as usize) < N && k.land.len() < LAND {
                            k.land.push((i as usize, c));
                        }
                    }
                }
                "n" => {
                    if let Some(n) = f.get(2).and_then(|v| v.parse().ok()) {
                        k.vals.push((text(1), Plain::Num(n)));
                    }
                }
                "w" => k.vals.push((text(1), Plain::Str(text(2)))),
                "b" => k.vals.push((text(1), Plain::Bool(int(2) == Some(1)))),
                _ => {}
            }
        }
        k
    }
}

/// An item by its id or its name.
fn item_of(s: &str) -> Option<usize> {
    let l = s.trim().to_lowercase();
    ITEMS
        .iter()
        .position(|d| d.id == l)
        .or_else(|| ITEMS.iter().position(|d| d.name.to_lowercase() == l))
}
fn mon_of(s: &str) -> Option<usize> {
    let l = s.trim().to_lowercase();
    let bare = |n: &str| {
        let n = n.to_lowercase();
        ["a ", "an ", "the "]
            .iter()
            .find_map(|a| n.strip_prefix(a).map(String::from))
            .unwrap_or(n)
    };
    MONS.iter()
        .position(|m| m.id == l)
        .or_else(|| MONS.iter().position(|m| bare(m.name) == bare(&l)))
}
const SOUNDS: [(&str, u8); 21] = [
    ("splash", sfx::S_SPLASH),
    ("bell", sfx::S_BELL),
    ("coin", sfx::S_COIN),
    ("creak", sfx::S_CREAK),
    ("groan", sfx::S_GROAN),
    ("growl", sfx::S_GROWL),
    ("roar", sfx::S_ROAR),
    ("shriek", sfx::S_SHRIEK),
    ("moan", sfx::S_MOAN),
    ("shout", sfx::S_SHOUT),
    ("drum", sfx::S_DRUM),
    ("lute", sfx::S_LUTE),
    ("trumpet", sfx::S_TRUMPET),
    ("whistle", sfx::S_WHISTLE),
    ("boom", sfx::S_BOOM),
    ("glass", sfx::S_GLASS),
    ("thud", sfx::S_THUD),
    ("wind", sfx::S_WIND),
    ("spell", sfx::S_SPELL),
    ("heal", sfx::S_HEAL),
    ("gain", sfx::S_GAIN),
];

fn b(v: bool) -> Vec<Value> {
    vec![Value::Bool(v)]
}
fn num(v: f64) -> Vec<Value> {
    vec![Value::Num(v)]
}

/// What a script is being run for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Plain,
    Talk,
    /// a scene (`scene.rs`)
    Scene,
}

/// The game as a script has hold of it: which quest it is, and what for.
struct Hand<'a> {
    g: &'a mut Game,
    k: usize,
    mode: Mode,
}

impl Hand<'_> {
    fn kept(&mut self) -> &mut Kept {
        let id = self.g.tales.list[self.k].id;
        self.g.tales.kept.entry(id).or_default()
    }

    /// A place: a table with x and y, two numbers, or a name; and the
    /// argument after it.
    fn spot(&self, a: &Args, i: usize) -> Result<((i32, i32), usize), Oops> {
        let (x, y, next) = match a.get(i) {
            Value::Table(t) => {
                let t = t.borrow();
                let at = |k: &str, n: f64| match t.gets(k) {
                    Value::Nil => t.get(&Value::Num(n)).num(),
                    v => v.num(),
                };
                match (at("x", 1.0), at("y", 2.0)) {
                    (Some(x), Some(y)) => (x, y, i + 1),
                    _ => {
                        return Err(
                            format!("argument {} is not a place: it has no x and y", i + 1).into(),
                        )
                    }
                }
            }
            Value::Str(s) => {
                let (x, y) = self.place(&s)?;
                (x as f64, y as f64, i + 1)
            }
            Value::Nil => {
                return Err(format!(
                    "argument {} should be a place: spot(x, y), or a name on the map",
                    i + 1
                )
                .into())
            }
            _ => (a.num(i)?, a.num(i + 1)?, i + 2),
        };
        let at = (x.round() as i32, y.round() as i32);
        if !inb(at.0, at.1) {
            return Err(format!("{}, {} is off the map", at.0, at.1).into());
        }
        Ok((at, next))
    }
    fn place(&self, s: &str) -> Result<(i32, i32), Oops> {
        match self.g.find_place(s) {
            Some((_, x, y)) => Ok((x, y)),
            None => Err(format!("there is no place called '{s}' on the map").into()),
        }
    }
    fn who(&self, name: &str) -> Result<usize, Oops> {
        if name == "@" {
            return Ok(0);
        }
        self.g
            .person(name)
            .ok_or_else(|| Oops::new(format!("there is no one called '{name}' here")))
    }
    fn at(&self, lua: &mut Lua, x: f32, y: f32) -> Vec<Value> {
        let t = lua.table();
        t.borrow_mut().sets("x", Value::Num(x.round() as f64));
        t.borrow_mut().sets("y", Value::Num(y.round() as f64));
        vec![Value::Table(t)]
    }

    /// Stop the scene until this is over.
    fn hold(&mut self, h: Hold) -> Result<Reply, Oops> {
        if let Some(s) = &mut self.g.scene {
            s.hold = h;
        }
        self.g.touch_ui();
        Ok(Reply::Wait(vec![]))
    }
    fn words(&mut self, who: &str, s: String) -> Result<Reply, Oops> {
        let t = 2.2 + s.chars().count() as f32 * 0.065;
        self.hold(Hold::Words(who.into(), s, t))
    }

    /// May a quest change this tile?
    fn ours(&self, x: i32, y: i32) -> Result<(), Oops> {
        self.g.may_build(x, y).map_err(Oops::new)?;
        let m = &self.g.map;
        match m.building_at(x, y) {
            Some(b) if !m.buildings[b].room(x, y) => {
                Err("that is a house's wall: a quest may not touch it".into())
            }
            _ => Ok(()),
        }
    }
    /// Set down a thing the studio has, by its name there.
    fn build(&mut self, what: &str, (x, y): (i32, i32), face: bool) -> Result<(), Oops> {
        let found = studio::catalog().iter().find_map(|t| {
            if !t.name.eq_ignore_ascii_case(what) {
                return None;
            }
            match t.act {
                studio::Act::Thing { o, style, res, .. } => Some((o, style, res)),
                studio::Act::Line { o, style } => Some((o, style, 0)),
                _ => None,
            }
        });
        let drawn = |g: &Game| {
            let a = g
                .studio
                .arts
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case(what))?;
            let solid = a.kind == crate::world::plan::ART_SOLID;
            Some((if solid { O_ART } else { O_ART_SOFT }, 0, a.id))
        };
        let Some((o, style, res)) = found.or_else(|| drawn(self.g)) else {
            return Err(format!("the studio has nothing called '{what}'").into());
        };
        let mut at = vec![(x, y)];
        if o == O_FOUNTAIN {
            at.extend([(x - 1, y), (x, y - 1), (x - 1, y - 1)]);
        } else if size(o).0 > 1 {
            at.push(if face { (x - 1, y) } else { (x, y - 1) });
        }
        let mut v = vec![];
        for (k, &(x, y)) in at.iter().enumerate() {
            if !inb(x, y) {
                return Err("there is no room for it there".into());
            }
            self.ours(x, y)?;
            let i = idx(x, y);
            let o = if k == 0 || o == O_FOUNTAIN { o } else { O_PART };
            let style = if face { style | FACE_S } else { style };
            v.push((
                i,
                Cell {
                    o,
                    style,
                    res,
                    ..self.g.map.cell(i)
                },
            ));
        }
        self.g.quest_land(self.k, v)
    }

    fn hook(&mut self, a: &Args) -> Result<(), Oops> {
        let f = match a.get(1) {
            v if v.callable() => v,
            _ => return Err("it wants a function to call: function() ... end".into()),
        };
        let name = |i: usize| -> Result<Option<String>, Oops> {
            Ok(if a.has(i) {
                Some(a.text(i)?.to_lowercase())
            } else {
                None
            })
        };
        let when = match &*a.text(0)? {
            "talk" => When::Talk(a.text(2)?.to_string(), a.get(3)),
            "slain" => When::Slain(name(2)?),
            "found" => When::Found(name(2)?),
            "reach" => {
                let ((x, y), i) = self.spot(a, 2)?;
                let r = if a.has(i) { a.num(i)? } else { 3.0 };
                When::Reach(x, y, r as f32, false)
            }
            "use" => {
                let (x, y) = self.spot(a, 2)?.0;
                When::Use(x, y)
            }
            "hour" => When::Hour(a.int(2)?.rem_euclid(24) as i32, true),
            "every" => {
                let s = a.num(2)?.max(0.2) as f32;
                When::Every(s, s)
            }
            _ => When::After(a.num(2)?.max(0.0) as f32),
        };
        let on = &mut self.g.tales.list[self.k].on;
        if on.len() >= 300 {
            return Err(
                "too much for one quest to wait on (is this set up again and again?)".into(),
            );
        }
        on.push(Hook { when, f });
        Ok(())
    }
}

impl Host for Hand<'_> {
    fn call(&mut self, lua: &mut Lua, f: u16, a: Args) -> Result<Reply, Oops> {
        let name = FUNCS.get((f - HOST) as usize).copied().unwrap_or("");
        let mut out = vec![];
        match name {
            "print" => {
                let s = format!("{}: {}", self.g.tales.list[self.k].title, a.text(0)?);
                self.g.tales.log(s);
            }
            "say" if self.mode == Mode::Scene => {
                let s = lua.show(self, &a.get(0))?;
                return self.words("", s);
            }
            "_say" if self.mode == Mode::Scene => {
                let i = self.who(&a.text(0)?)?;
                let s = lua.show(self, &a.get(1))?;
                let name = if i == 0 {
                    self.g.pl.name.clone()
                } else {
                    self.g.ents[i].name.clone()
                };
                // (they are seen to talk; the words are below the view)
                self.g.ents[i].talk(&s, 0xf0ead8ff);
                self.g.ents[i].say.text.clear();
                return self.words(&name, s);
            }
            "say" => {
                let s = lua.show(self, &a.get(0))?;
                if self.mode != Mode::Talk {
                    return Err("'say' is for a conversation (in person:topic); elsewhere it is person:say, or tell".into());
                }
                if let Some(t) = &mut self.g.tales.talk {
                    t.lines.push(s);
                }
            }
            "choose" => {
                if self.mode != Mode::Talk {
                    if self.mode != Mode::Scene {
                        return Err(
                            "'choose' is for a conversation (in person:topic), or a scene".into(),
                        );
                    }
                }
                let list = match a.get(0) {
                    Value::Table(t) => t.borrow().list().to_vec(),
                    _ => a.0.clone(),
                };
                let asks: Vec<String> = list.iter().map(|v| v.show()).take(12).collect();
                if asks.is_empty() {
                    return Err("there is nothing to choose from".into());
                }
                if self.mode == Mode::Scene {
                    return self.hold(Hold::Choice(asks));
                }
                if let Some(t) = &mut self.g.tales.talk {
                    t.asks = asks;
                }
                return Ok(Reply::Wait(vec![]));
            }
            "wait" => {
                if self.mode == Mode::Talk {
                    return Err(
                        "a conversation cannot 'wait'; use after(seconds, function() ... end)"
                            .into(),
                    );
                }
                let t = a.num(0)?.clamp(0.0, 1e6);
                if self.mode == Mode::Scene {
                    return self.hold(Hold::Time(t.min(60.0) as f32));
                }
                return Ok(Reply::Wait(num(t)));
            }
            "title" => out = vec![Value::str(&self.g.tales.list[self.k].title)],
            "stage" => {
                if a.has(0) {
                    let n = a.int(0)? as i32;
                    let k = self.kept();
                    k.stage = n;
                    k.begun |= n > 0;
                }
                out = num(self.kept().stage as f64);
            }
            "begun" | "done" => {
                let begun = name == "begun";
                out = b(if a.has(0) {
                    let t = a.text(0)?.to_lowercase();
                    let q = self
                        .g
                        .tales
                        .list
                        .iter()
                        .find(|q| q.title.to_lowercase() == t);
                    let Some(q) = q else {
                        return Err(format!("there is no quest called '{}'", a.text(0)?).into());
                    };
                    let k = self.g.tales.kept.get(&q.id);
                    k.is_some_and(|k| if begun { k.begun } else { k.done })
                } else if begun {
                    self.kept().begun
                } else {
                    self.kept().done
                })
            }
            "kept" => {
                // kept("Another quest", "ending"): what that one has kept
                let (t, key) = (a.text(0)?.to_lowercase(), a.text(1)?);
                let l = &self.g.tales.list;
                let Some(q) = l.iter().find(|q| q.title.to_lowercase() == t) else {
                    return Err(format!("there is no quest called '{}'", a.text(0)?).into());
                };
                // (as it stands now; what was last put by is older)
                let vals = if q.lua.is_some() {
                    self.g.tale_vals(q)
                } else {
                    self.g
                        .tales
                        .kept
                        .get(&q.id)
                        .map_or(vec![], |k| k.vals.clone())
                };
                let v = vals.iter().find(|v| v.0 == *key).map(|v| v.1.value());
                out = vec![v.unwrap_or(Value::Nil)];
            }
            "journal" => {
                let s = a.text(0)?;
                let k = self.kept();
                let new = !k.begun;
                k.begun = true;
                if k.journal != *s {
                    k.journal = s.to_string();
                    let t = self.g.tales.list[self.k].title.clone();
                    let how = if new { "A new tale" } else { "Thy journal" };
                    self.g.msg(&format!("{how}: {t}. {s}"), C_LORE);
                }
            }
            "about" => {
                // about(who begins it, where, what of it, "key=An ending=its plate", …)
                let mut t = ledger::About {
                    from: a.text(0)?.to_string(),
                    place: a.text(1)?.to_string(),
                    text: a.text(2)?.to_string(),
                    ends: vec![],
                };
                for i in 3..20 {
                    if a.has(i) {
                        t.ends.push(ledger::End::parse(&a.text(i)?)?);
                    }
                }
                self.g.tales.list[self.k].about = t;
            }
            "finish" => {
                // finish(words, key): the key says which ending it was
                if a.has(1) {
                    let key = Value::str(&a.text(1)?);
                    if let Value::Table(k) = lua.globals.borrow().gets("keep") {
                        k.borrow_mut().sets("ending", key);
                    }
                }
                let how = match lua.globals.borrow().gets("keep") {
                    Value::Table(k) => match k.borrow().gets("ending") {
                        Value::Str(s) => s.to_string(),
                        _ => String::new(),
                    },
                    _ => String::new(),
                };
                if let Some(e) = self.g.tales.list[self.k].found(&how) {
                    self.g.tales.log(e);
                }
                let s = if a.has(0) {
                    a.text(0)?.to_string()
                } else {
                    "It is done.".into()
                };
                let k = self.kept();
                let was = k.done;
                (k.begun, k.done, k.mark) = (true, true, None);
                k.journal = s;
                k.foes.clear();
                if !was {
                    let t = self.g.tales.list[self.k].title.clone();
                    self.g.sfx_me(sfx::S_BELL);
                    self.g.msg(&format!("The tale is told: {t}."), C_GOLD);
                }
            }
            "again" => {
                // as if never heard of
                *self.kept() = Kept::default();
                let v = lua.table();
                lua.globals.borrow_mut().sets("keep", Value::Table(v));
                let id = self.g.tales.list[self.k].id;
                self.g.foes_gone(id);
                self.g.tales_away();
                // (its land with it: the others' stays)
                self.g.quest_land_off();
                self.g.quest_land_on();
            }
            "mark" => {
                // mark(name, place) or mark(place)
                let (name, at) = if let (Value::Str(s), true) = (a.get(0), a.has(1)) {
                    (s.to_string(), self.spot(&a, 1)?.0)
                } else {
                    let t = self.g.tales.list[self.k].title.clone();
                    (t, self.spot(&a, 0)?.0)
                };
                self.kept().mark = Some((name, at.0, at.1));
            }
            "unmark" => self.kept().mark = None,
            "give" => {
                let (what, n) = (a.text(0)?, a.int_or(1, 1)?.clamp(0, 1_000_000));
                if n == 0 {
                } else if &*what == "gold" && self.kept().again {
                    // (it was paid for when it was told the first time)
                    self.g
                        .msg("Thou hast had the gold for this already.", C_SYS);
                } else if &*what == "gold" {
                    self.g.pl.gold += n;
                    self.g.sfx_me(sfx::S_COIN);
                    self.g.msg(&format!("You receive {n} gold."), C_GOOD);
                } else if let Some(i) = item_of(&what) {
                    // (what does not stack comes one by one)
                    if ITEMS[i].stack {
                        self.g.pl.add(Item::new(i, n as u32));
                    } else {
                        for _ in 0..n.min(20) {
                            self.g.pl.add(Item::new(i, 1));
                        }
                    }
                    let l = Item::new(i, n as u32).label();
                    self.g.msg(&format!("You receive {l}."), C_GOOD);
                } else {
                    let k = self.kept();
                    if k.things.len() + n as usize > 100 {
                        return Err("the quest has given too many things".into());
                    }
                    k.things.extend((0..n).map(|_| what.to_string()));
                    self.g.msg(&format!("You receive {what}."), C_GOOD);
                }
            }
            "has" | "take" => {
                let (what, n) = (a.text(0)?, a.int_or(1, 1)?.clamp(0, 1_000_000));
                let mine = |k: &Kept| k.things.iter().filter(|t| **t == *what).count() as i64;
                let have = if &*what == "gold" {
                    self.g.pl.gold
                } else if let Some(i) = item_of(&what) {
                    self.g.pl.count(i) as i64
                } else {
                    mine(self.kept())
                };
                if name == "has" {
                    // has(x): how many; has(x, n): are there so many?
                    out = if a.has(1) {
                        b(have >= n)
                    } else {
                        num(have as f64)
                    };
                    if !a.has(1) && have == 0 {
                        out = b(false);
                    }
                } else {
                    let y = have >= n;
                    if y && &*what == "gold" {
                        self.g.pl.gold -= n;
                    } else if y {
                        if let Some(i) = item_of(&what) {
                            self.g.pl.take(i, n as u32);
                        } else {
                            let k = self.kept();
                            for _ in 0..n {
                                if let Some(p) = k.things.iter().position(|t| **t == *what) {
                                    k.things.remove(p);
                                }
                            }
                        }
                    }
                    out = b(y);
                }
            }
            "fame" => {
                let n = a.int(0)?.clamp(-15000, 15000) as i32;
                if n < 0 || !self.kept().again {
                    self.g.pl.fame = (self.g.pl.fame + n).clamp(0, 15000);
                }
            }
            "karma" => {
                let n = a.int(0)?.clamp(-15000, 15000) as i32;
                if n < 0 || !self.kept().again {
                    self.g.pl.karma = (self.g.pl.karma + n).clamp(-15000, 15000);
                }
            }
            "tell" => {
                let s = lua.show(self, &a.get(0))?;
                self.g.msg(&s, C_LORE);
            }
            "foes" => {
                let what = a.text(0)?;
                let Some(mon) = mon_of(&what) else {
                    return Err(format!("there is no creature called '{what}'").into());
                };
                let n = a.int(1)?.clamp(1, 30) as u32;
                let ((x, y), i) = self.spot(&a, 2)?;
                let tag = if a.has(i) {
                    a.text(i)?.to_string()
                } else {
                    MONS[mon].id.to_string()
                };
                let k = self.kept();
                if k.foes.len() >= 20 {
                    return Err("too many bands of creatures in one quest".into());
                }
                // (called again with the same name: those come instead)
                k.foes.retain(|f| f.tag != tag);
                let f = Foes {
                    tag,
                    mon,
                    left: n,
                    x,
                    y,
                };
                k.foes.push(f.clone());
                let id = self.g.tales.list[self.k].id;
                self.g.foes_go(id, &f.tag);
                self.g.foes_come(id, &f);
            }
            "foes_left" => {
                let tag = if a.has(0) {
                    Some(a.text(0)?.to_lowercase())
                } else {
                    None
                };
                let n: u32 = (self.kept().foes.iter())
                    .filter(|f| tag.as_ref().is_none_or(|t| f.tag.to_lowercase() == *t))
                    .map(|f| f.left)
                    .sum();
                out = num(n as f64);
            }
            "lay" => {
                let what = a.text(0)?.to_string();
                let ((x, y), _) = self.spot(&a, 1)?;
                let k = self.kept();
                k.lies.retain(|l| l.0 != what);
                if k.lies.len() < 50 {
                    k.lies.push((what, x, y));
                }
            }
            "unlay" => {
                let what = a.text(0)?;
                self.kept().lies.retain(|l| *l.0 != *what);
            }
            "build" => {
                // build(thing, place, turned)
                let what = a.text(0)?;
                let ((x, y), i) = self.spot(&a, 1)?;
                let face = a.get(i).truthy();
                self.build(&what, (x, y), face)?;
            }
            "ground" => {
                // ground(kind, place, to)
                let what = a.text(0)?;
                let (p, i) = self.spot(&a, 1)?;
                let q = if a.has(i) { self.spot(&a, i)?.0 } else { p };
                let find = studio::catalog().iter().find_map(|t| match t.act {
                    studio::Act::Ground(g) if t.name.eq_ignore_ascii_case(&what) => Some(g),
                    _ => None,
                });
                let Some(t) = find else {
                    return Err(format!("there is no ground called '{what}'").into());
                };
                let mut v = vec![];
                for y in p.1.min(q.1)..=p.1.max(q.1) {
                    for x in p.0.min(q.0)..=p.0.max(q.0) {
                        self.ours(x, y)?;
                        let i = idx(x, y);
                        v.push((
                            i,
                            Cell {
                                t,
                                ..self.g.map.cell(i)
                            },
                        ));
                        if v.len() > LAND {
                            return Err("that is too much ground for one quest".into());
                        }
                    }
                }
                self.g.quest_land(self.k, v)?;
            }
            "clear" => {
                let ((x, y), _) = self.spot(&a, 0)?;
                self.ours(x, y)?;
                self.g.studio.fl = 0;
                let mut v = vec![];
                for (x, y) in self.g.whole_thing(x, y) {
                    let i = idx(x, y);
                    let style = self.g.bare(x, y);
                    v.push((
                        i,
                        Cell {
                            o: O_NONE,
                            style,
                            res: 0,
                            ..self.g.map.cell(i)
                        },
                    ));
                }
                self.g.quest_land(self.k, v)?;
            }
            "near" => {
                let ((x, y), i) = self.spot(&a, 0)?;
                let r = if a.has(i) { a.num(i)? as f32 } else { 3.0 };
                out = b(self.g.ents[0].dist(x as f32, y as f32) <= r);
            }
            "hour" => out = num(self.g.clock_hour() as f64),
            // where a celebration is kept today; nil, if it is not
            "fete" => {
                let what = a.text(0)?;
                let k = fetes::FETES.iter().position(|f| *f.key == *what);
                let Some(k) = k else {
                    return Err(format!("there is no celebration called '{what}'").into());
                };
                if let Some(at) = self.g.kept_at(k) {
                    out = self.at(lua, at.0 as f32, at.1 as f32);
                }
            }
            "day" => out = num(crate::sim::Sim::day(self.g.time) as f64),
            "till" => {
                // on to that hour, today or tomorrow
                let h = a.num(0)?.rem_euclid(24.0) as f32;
                let left = (h - self.g.clock_hour()).rem_euclid(24.0);
                self.g.time += left / 24.0 * crate::sim::DAY;
            }
            "weather" => {
                if a.has(0) {
                    let r = self.g.console(&format!("weather {}", a.text(0)?));
                    if let Some(e) = r.strip_prefix("! ") {
                        return Err(e.into());
                    }
                }
            }
            "sound" => {
                let s = a.text(0)?;
                match SOUNDS.iter().find(|k| k.0 == &*s) {
                    Some(k) => self.g.sfx_me(k.1),
                    None => {
                        let all: Vec<&str> = SOUNDS.iter().map(|k| k.0).collect();
                        return Err(format!("there is no sound '{s}': {}", all.join(", ")).into());
                    }
                }
            }
            "teleport" => {
                let ((x, y), _) = self.spot(&a, 0)?;
                self.g.dev_tp(x, y);
            }
            "place" => {
                let (x, y) = self.place(&a.text(0)?)?;
                out = self.at(lua, x as f32, y as f32);
            }
            "heal" => {
                let p = &mut self.g.ents[0];
                if p.hp > 0 {
                    let n = if a.has(0) {
                        a.int(0)?.clamp(0, 9999) as i32
                    } else {
                        p.mhp
                    };
                    p.hp = (p.hp + n).min(p.mhp);
                }
            }
            "hurt" => {
                let n = a.int(0)?.clamp(0, 9999) as i32;
                if n > 0 && self.g.ents[0].hp > 0 {
                    self.g.damage(0, n, false);
                }
            }
            "skill" => {
                let s = a.text(0)?.to_lowercase();
                let i = (0..SKILL_ID.len())
                    .find(|&i| SKILL_ID[i] == s || SKILL_NAME[i].to_lowercase() == s);
                let Some(i) = i else {
                    return Err(format!("there is no skill called '{s}'").into());
                };
                out = num(self.g.pl.skills[i] as f64 / 10.0);
            }
            "befriend" => {
                // the creatures of a band lay down their arms and are gone
                let tag = a.text(0)?.to_string();
                let id = self.g.tales.list[self.k].id;
                self.kept().foes.retain(|f| f.tag != tag);
                self.g.foes_go(id, &tag);
            }
            "scene" => {
                let f = a.func(0)?;
                if self.mode == Mode::Scene {
                    return Err("a scene cannot begin within another".into());
                }
                let id = self.g.tales.list[self.k].id;
                if self.g.tales.scenes.len() >= 20 {
                    return Err("too many scenes wait their turn".into());
                }
                self.g.tales.scenes.push((id, f));
            }
            "camera" | "fade" | "_walk" if self.mode != Mode::Scene => {
                let w = name.trim_start_matches('_');
                return Err(format!("'{w}' is for a scene: scene(function() ... end)").into());
            }
            "camera" => {
                // camera(): back to the player
                let at = if a.has(0) {
                    Some(self.spot(&a, 0)?.0)
                } else {
                    None
                };
                if let Some((x, y)) = at {
                    let far = self.g.ents[0].dist(x as f32, y as f32) > scene::CAM_FAR;
                    if far || !self.g.seen(x, y) {
                        return Err("the camera cannot go so far from the player".into());
                    }
                }
                if let Some(s) = &mut self.g.scene {
                    s.cam = at.map(|(x, y)| (x as f32, y as f32));
                }
                return self.hold(Hold::Camera(5.0));
            }
            "fade" => {
                // fade(how dark, how long)
                let to = a.num(0)?.clamp(0.0, 1.0) as f32;
                let t = if a.has(1) {
                    a.num(1)?.clamp(0.0, 10.0) as f32
                } else {
                    1.0
                };
                if let Some(s) = &mut self.g.scene {
                    s.fade = (to, t);
                }
                return self.hold(Hold::Time(t));
            }
            "shake" => {
                let n = if a.has(0) {
                    a.num(0)?.clamp(0.0, 3.0)
                } else {
                    1.0
                };
                self.g.shake = self.g.shake.max(n as f32);
            }
            "_walk" => {
                let i = self.who(&a.text(0)?)?;
                let (at, _) = self.spot(&a, 1)?;
                let (x, y) = self.g.ents[i].tile();
                if self.g.ents[i].fl > 0 {
                    return Err("only those on the ground can walk in a scene".into());
                }
                let w = self.g.walker(i);
                let path = [0, 1]
                    .iter()
                    .find_map(|&r| self.g.map.find_path_as(x, y, at.0, at.1, r, w));
                if i > 0 {
                    // (and stays there, till sent back)
                    let n = self.g.ents[i].name.to_lowercase();
                    self.g.tales.sent.insert(n, at);
                }
                let id = self.g.ents[i].id;
                let e = &mut self.g.ents[i];
                e.path = path.unwrap_or_default();
                e.ai_t = 2.0;
                return self.hold(Hold::Walk(id, at, 25.0));
            }
            "_face" => {
                let i = self.who(&a.text(0)?)?;
                let ((x, y), _) = self.spot(&a, 1)?;
                let e = &mut self.g.ents[i];
                let (dx, dy) = (x as f32 - e.x, y as f32 - e.y);
                if dx != 0.0 || dy != 0.0 {
                    e.dir8 = dir8_of(dx, dy);
                }
                e.path.truncate(1);
                e.ai_t = e.ai_t.max(4.0);
            }
            "_hide" => {
                let n = a.text(0)?.to_lowercase();
                if n == "@" {
                    return Err("the player cannot be hidden".into());
                }
                self.who(&n)?;
                let hide = a.get(1).truthy();
                let k = self.kept();
                k.away.retain(|o| *o != n);
                if hide {
                    k.away.push(n);
                }
                self.g.tales_away();
            }
            "_act" => {
                let i = self.who(&a.text(0)?)?;
                let what = a.text(1)?;
                if matches!(&*what, "sit" | "rise") {
                    // (a house on hen's legs: `witches.rs`)
                    if !witches::names_a_hut(&self.g.ents[i]) {
                        return Err("only a hut on hen's legs can sit or rise".into());
                    }
                    let id = self.g.ents[i].id;
                    self.g.hut_seat(id, &*what == "sit");
                    return Ok(Reply::Vals(out));
                }
                let e = &mut self.g.ents[i];
                match &*what {
                    "strike" => e.anim.atk = 1.0,
                    "hurt" => e.anim.hurt = 1.0,
                    "fall" => (e.down_t, e.down_total) = (2.5, 2.5),
                    _ => return Err(format!("no one can '{what}': strike, hurt or fall").into()),
                }
                e.ai_t = e.ai_t.max(3.0);
            }
            "_town" => {
                // how many families a founded town has drawn, and whether its
                // landmark stands
                let k = a.int(0)?.clamp(0, 3) as usize;
                let t = crate::economy::FOUNDED + k;
                let mark = (self.g.growth.works.iter()).any(|w| (w.town, w.what) == (t, 1));
                out = num(self.g.sim.economy.growth[k].size as f64);
                out.push(Value::Bool(mark));
            }
            "_fortune" => {
                let k = a.int(0)?.clamp(0, 3) as usize;
                self.g.sim.economy.fortune(k, a.num(1)? as f32);
            }
            "read" => {
                // whether a book has been read through, by its id
                let id = a.text(0)?;
                let Some(r) = self.g.has_read(&id) else {
                    return Err(format!("there is no book called '{id}'").into());
                };
                out = b(r);
            }
            "_quiet" => {
                // a hostile place settles down to this strength, and stays
                let (id, n) = (a.text(0)?.to_string(), a.num(1)? as f32);
                let sim = &mut self.g.sim;
                for s in sim.sites.iter_mut().filter(|s| s.id == id) {
                    s.base = s.base.min(n);
                    s.strength = s.strength.min(n);
                    // (and so does whoever sends it its people)
                    if let Some(r) = s.region.map(|r| &mut sim.regions[r]) {
                        r.min = r.min.min(n);
                        r.strength = r.strength.min(n);
                    }
                }
            }
            // the orcs let the player by, unless struck
            "_truce" => self.g.truce = a.get(0).truthy(),
            // what someone thinks of the player, -100 to 100 (`hearts.rs`)
            "_regard" => {
                let i = self.who(&a.text(0)?)?;
                out = num(self.g.regard(i) as f64);
            }
            "_think" => {
                let i = self.who(&a.text(0)?)?;
                let n = a.int(1)?.clamp(-200, 200) as i32;
                if i > 0 {
                    self.g.regard_by(i, n);
                    let who = self.g.ents[i].name.clone();
                    let k = self.kept();
                    if !k.felt.contains(&who) {
                        k.felt.push(who);
                    }
                }
            }
            "_hen" => {
                if self.who(&a.text(0)?)? > 0 {
                    return Err("only the player (hero) can be made a hen".into());
                }
                self.g.hen_for(a.get(1).truthy());
            }
            "eclipse" => {
                let secs = a.num(0)?.clamp(10.0, 120.0) as f32;
                self.g.eclipse.1 = secs;
            }
            "grumholm" => {
                // grumholm(place): the island comes up out of the water there,
                // and sits; grumholm(): it goes (`hill.rs`)
                let at = if a.has(0) {
                    Some(self.spot(&a, 0)?.0)
                } else {
                    None
                };
                if at.is_some_and(|(x, y)| self.g.map.tile(x, y) != T_WATER) {
                    return Err("'grumholm' wants a place in open water".into());
                }
                self.g.hill_comes_to(at);
            }
            "picture" => {
                // picture(id): a plate held up over the scene; picture() again
                if self.mode != Mode::Scene {
                    return Err("'picture' is for a scene: scene(function() ... end)".into());
                }
                let id = if a.has(0) {
                    a.text(0)?.to_string()
                } else {
                    String::new()
                };
                if !id.is_empty() && !crate::bake::plates::known(&id) {
                    return Err(format!("there is no picture called '{id}'").into());
                }
                if let Some(s) = &mut self.g.scene {
                    s.pic = id;
                }
            }
            "_on" => self.hook(&a)?,
            "_who" => {
                self.who(&a.text(0)?)?;
            }
            "_say" => {
                let i = self.who(&a.text(0)?)?;
                let s = lua.show(self, &a.get(1))?;
                self.g.ents[i].talk(&s, 0xf0ead8ff);
                let (px, py) = (self.g.ents[0].x, self.g.ents[0].y);
                if self.g.ents[i].dist(px, py) < 14.0 {
                    let l = format!("{}: {s}", self.g.ents[i].name);
                    self.g.msg(&l, C_SYS);
                }
            }
            "_go" => {
                let i = self.who(&a.text(0)?)?;
                let (at, _) = self.spot(&a, 1)?;
                let n = self.g.ents[i].name.to_lowercase();
                self.g.tales.sent.insert(n, at);
                self.g.ents[i].ai_t = 0.0;
                self.g.ents[i].path.truncate(1);
                // (from the other end of the land nobody waits for them to
                // walk; nor is it seen, when all is dark)
                let (x, y) = self.g.ents[i].tile();
                let long = (x - at.0).abs().max((y - at.1).abs()) > 60;
                let dark = self.g.in_scene() && self.g.scene_shade > 0.95;
                if (long || dark) && self.g.ents[i].fl == 0 {
                    self.g.ents[i].path.clear();
                    self.g.set_at(i, at);
                }
            }
            "_back" => {
                let n = a.text(0)?.to_lowercase();
                self.g.tales.sent.remove(&n);
            }
            "_at" => {
                let i = self.who(&a.text(0)?)?;
                let (x, y) = (self.g.ents[i].x, self.g.ents[i].y);
                out = self.at(lua, x, y);
            }
            "_player" => {
                let (x, y) = (self.g.ents[0].x, self.g.ents[0].y);
                out = self.at(lua, x, y);
                if let Value::Table(t) = &out[0] {
                    let (pl, p) = (&self.g.pl, &self.g.ents[0]);
                    let mut t = t.borrow_mut();
                    t.sets("name", Value::str(&pl.name));
                    t.sets("female", Value::Bool(pl.female));
                    t.sets("ghost", Value::Bool(pl.ghost));
                    // (of the thieves' trade: `thieves.rs`)
                    t.sets("thief", Value::Bool(self.g.thieves.joined));
                    for (k, v) in [
                        ("hp", p.hp),
                        ("max_hp", p.mhp),
                        ("fame", pl.fame),
                        ("karma", pl.karma),
                    ] {
                        t.sets(k, Value::Num(v as f64));
                    }
                }
            }
            _ => return Err("there is no such function".into()),
        }
        if !matches!(
            name,
            "near" | "hour" | "fete" | "day" | "has" | "stage" | "begun" | "done" | "_regard"
        ) {
            self.g.touch_ui();
        }
        Ok(Reply::Vals(out))
    }
}

fn new_lua(seed: u64) -> Lua {
    let mut l = Lua::new(seed);
    for (k, n) in FUNCS.iter().enumerate() {
        l.globals
            .borrow_mut()
            .sets(n, Value::Native(HOST + k as u16));
    }
    l.preload(PRELUDE);
    l
}

/// Is a script well written? What is wrong with it, a line each; nothing if
/// it will do as far as can be told without playing it.
pub fn check(text: &str) -> String {
    let mut l = new_lua(1);
    match l.load(text) {
        Err(e) => e,
        Ok(f) => l.unknown(&f).join("\n"),
    }
}

/// What a quest's script is, written or made from its form.
pub(super) fn script_of(q: &PlanQuest) -> Result<String, String> {
    if q.form.is_empty() {
        Ok(q.lua.clone())
    } else {
        form::lua(&q.title, &q.form)
    }
}

#[path = "ledger.rs"]
pub mod ledger;

impl Game {
    /// The hour by the clock, 0 to 24: the day of `night.rs` begins at six.
    pub fn clock_hour(&self) -> f32 {
        (self.hour() * 24.0 + 6.0) % 24.0
    }

    /// The townsman of that name: one set down in the studio, or the land's.
    pub(super) fn named(&self, name: &str) -> Option<usize> {
        self.person(name)
    }
    pub(super) fn person(&self, name: &str) -> Option<usize> {
        let n = name.trim().to_lowercase();
        let is = |i: &usize| {
            let e = &self.ents[*i];
            !e.dead && matches!(e.k, EK::Npc(_)) && e.name.to_lowercase() == n
        };
        let mut all = (1..self.ents.len()).filter(is);
        let first = all.next()?;
        if self.info(first).is_some() {
            return Some(first);
        }
        Some(all.find(|&i| self.info(i).is_some()).unwrap_or(first))
    }

    /// Where someone with a day of their own, or sent by a quest, ought to
    /// be now.
    pub(super) fn post(&self, i: usize) -> Option<(i32, i32)> {
        if !self.tales.sent.is_empty() {
            if let Some(&at) = self.tales.sent.get(&self.ents[i].name.to_lowercase()) {
                return Some(at);
            }
        }
        let day = &self.info(i)?.day;
        let h = self.clock_hour();
        // (before the first of the day they are still where the last had them)
        let now = day.iter().rev().find(|d| d.0 as f32 <= h).or(day.last())?;
        Some((now.1, now.2))
    }

    /// Send them there, if they are not there: on foot if the player may see
    /// it. True if they are on their way.
    pub(super) fn to_post(&mut self, i: usize, at: (i32, i32)) -> bool {
        let (x, y) = self.ents[i].tile();
        if self.ents[i].fl > 0 || (x - at.0).abs().max((y - at.1).abs()) <= OFF {
            return false;
        }
        if !self.ents[i].path.is_empty() {
            return true;
        }
        let p = &self.ents[0];
        let far = p.dist(x as f32, y as f32) > SEEN && p.dist(at.0 as f32, at.1 as f32) > SEEN;
        if !far {
            let w = self.walker(i);
            for r in 0..=1 {
                if let Some(p) = self.map.find_path_as(x, y, at.0, at.1, r, w) {
                    self.ents[i].path = p;
                    self.ents[i].ai_t = 1.0;
                    return true;
                }
            }
            if p_near(&self.ents[0], x, y) || p_near(&self.ents[0], at.0, at.1) {
                return false;
            }
        }
        self.set_at(i, at);
        false
    }
    /// Put them there, at once.
    fn set_at(&mut self, i: usize, at: (i32, i32)) {
        let w = self.walker(i);
        let to = if self.map.passable_as(at.0, at.1, w) {
            Some(at)
        } else {
            self.map.nearest_open(at.0, at.1, 3)
        };
        if let Some((x, y)) = to {
            let e = &mut self.ents[i];
            (e.x, e.y) = (x as f32, y as f32);
            e.anim.vz = self.map.surface(x, y);
        }
    }

    // ------------------------------------------------------------ a quest's creatures

    /// Find again who is out of sight.
    pub(super) fn tales_away(&mut self) {
        let names: Vec<String> = (self.tales.list.iter())
            .filter_map(|t| self.tales.kept.get(&t.id))
            .flat_map(|k| k.away.iter().cloned())
            .collect();
        self.tales.away = (names.iter())
            .filter_map(|n| self.person(n))
            .map(|i| self.ents[i].id)
            .collect();
        self.tales.away.extend(self.gone_off());
        // (and who is upon the stage is not also in the third row)
        if let Some(i) = self.fourth_on().and_then(|n| self.person(n)) {
            self.tales.away.push(self.ents[i].id);
        }
    }

    // ------------------------------------------------------------ what a quest builds

    /// Quest `k` makes these tiles so.
    fn quest_land(&mut self, k: usize, v: Vec<(usize, Cell)>) -> Result<(), Oops> {
        let id = self.tales.list[k].id;
        let land = &mut self.tales.kept.entry(id).or_default().land;
        for (i, c) in &v {
            land.retain(|l| l.0 != *i);
            land.push((*i, *c));
        }
        if land.len() > LAND {
            return Err("this quest has changed too much of the land".into());
        }
        self.land_set(&v);
        Ok(())
    }
    fn land_set(&mut self, v: &[(usize, Cell)]) {
        for (i, c) in v {
            if !self.tales.land.iter().any(|l| l.0 == *i) {
                self.tales.land.push((*i, self.map.cell(*i)));
            }
            self.map.set_cell(*i, *c);
        }
        let at: Vec<usize> = v.iter().map(|l| l.0).collect();
        self.redraw(&at);
        self.mini_ver += 1;
        // whoever stood there steps out of it
        for n in 0..self.ents.len() {
            let (x, y) = self.ents[n].tile();
            if self.ents[n].fl > 0 || !inb(x, y) || !at.contains(&idx(x, y)) {
                continue;
            }
            if !self.map.passable_as(x, y, self.walker(n)) {
                if let Some((x, y)) = self.map.nearest_open(x, y, 6) {
                    let e = &mut self.ents[n];
                    (e.x, e.y) = (x as f32, y as f32);
                    e.path.clear();
                }
            }
        }
    }
    /// The land as it was without any quest; and with what they have made
    /// of it.
    pub(super) fn quest_land_off(&mut self) {
        let was = std::mem::take(&mut self.tales.land);
        if was.is_empty() {
            return;
        }
        for (i, c) in &was {
            self.map.set_cell(*i, *c);
        }
        let at: Vec<usize> = was.iter().map(|l| l.0).collect();
        self.redraw(&at);
        self.mini_ver += 1;
    }
    fn quest_land_on(&mut self) {
        for t in 0..self.tales.list.len() {
            let id = self.tales.list[t].id;
            let v = self.tales.kept.get(&id).map_or(vec![], |k| k.land.clone());
            if !v.is_empty() {
                self.land_set(&v);
            }
        }
    }

    /// Is there something at this point of the screen that a quest waits to
    /// have touched?
    pub(super) fn quest_use_at(&self, sx: f32, sy: f32) -> Option<(i32, i32)> {
        let z = self.zoom;
        let mut best = None;
        for h in self.tales.list.iter().flat_map(|t| &t.on) {
            let When::Use(x, y) = h.when else {
                continue;
            };
            let (a, b) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
            let (dx, up) = ((sx - a).abs(), b - sy);
            // (what stands there is as tall as a man, or so)
            let tall = if self.map.obj(x, y) == O_NONE {
                14.0
            } else {
                44.0
            };
            if dx < 20.0 * z && up > -14.0 * z && up < tall * z {
                let d = dx + (up - 10.0 * z).abs() * 0.5;
                if best.is_none_or(|(_, e)| d < e) {
                    best = Some(((x, y), d));
                }
            }
        }
        best.map(|b| b.0)
    }
    pub(super) fn quest_use(&mut self, x: i32, y: i32) {
        self.tale_event(
            vec![],
            |_, w| matches!(w, When::Use(a, b) if (*a, *b) == (x, y)),
        );
    }

    /// Set a band of them down about its place.
    fn foes_come(&mut self, id: u16, f: &Foes) {
        let d = &MONS[f.mon];
        let mut at = vec![];
        let w = Walker {
            sail: d.swims,
            ..PERSON
        };
        'out: for r in 0i32..6 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (x, y) = (f.x + dx, f.y + dy);
                    // (not shoulder to shoulder, while there is room)
                    if self.map.passable_as(x, y, w)
                        && self.map.building_at(x, y) == self.map.building_at(f.x, f.y)
                        && (r > 3 || f.left > 8 || (dx + dy) % 2 == 0)
                    {
                        at.push((x, y));
                        if at.len() as u32 >= f.left {
                            break 'out;
                        }
                    }
                }
            }
        }
        if at.is_empty() {
            at.push((f.x, f.y));
        }
        for k in 0..f.left as usize {
            let p = at[k % at.len()];
            // one alone goes by the name the quest gave it
            let own = f.left == 1 && f.tag != d.id;
            let name = if own { f.tag.as_str() } else { d.name };
            let eid = self.nid();
            let mut e = Ent::new(eid, EK::Mon(f.mon), name.to_string(), p.0, p.1, d.hp);
            e.spawner = QUEST_FOE;
            e.ai_t = self.rng.f() * 2.0;
            e.look = self.rng.next_u32();
            if !d.caster.is_empty() {
                (e.mana, e.mmana) = (200, 200);
            }
            self.ents.push(e);
            self.tales.foe_of.push((eid, id, f.tag.clone()));
        }
    }
    fn foes_go(&mut self, id: u16, tag: &str) {
        let ids: Vec<u32> = (self.tales.foe_of.iter())
            .filter(|f| f.1 == id && f.2 == tag)
            .map(|f| f.0)
            .collect();
        self.foes_out(&ids);
    }
    fn foes_gone(&mut self, id: u16) {
        let ids: Vec<u32> = (self.tales.foe_of.iter())
            .filter(|f| f.1 == id)
            .map(|f| f.0)
            .collect();
        self.foes_out(&ids);
    }
    fn foes_out(&mut self, ids: &[u32]) {
        // (swept up with the dead at the end of the tick)
        for e in &mut self.ents {
            e.dead |= ids.contains(&e.id);
        }
        self.tales.foe_of.retain(|f| !ids.contains(&f.0));
    }

    /// Creature `i` has been slain.
    pub(super) fn tale_slain(&mut self, i: usize, by_player: bool) {
        let e = &self.ents[i];
        let (id, name) = (e.id, e.name.clone());
        let EK::Mon(m) = e.k else {
            return;
        };
        let of = self.tales.foe_of.iter().position(|f| f.0 == id);
        let of = of.map(|k| self.tales.foe_of.swap_remove(k));
        if let Some((_, q, tag)) = &of {
            if let Some(k) = self.tales.kept.get_mut(q) {
                for f in k.foes.iter_mut().filter(|f| f.tag == *tag) {
                    f.left = f.left.saturating_sub(1);
                }
            }
        }
        if !by_player && of.is_none() {
            return;
        }
        let tag = of.as_ref().map(|o| o.2.clone());
        let names = [
            MONS[m].id.to_lowercase(),
            MONS[m].name.to_lowercase(),
            name.to_lowercase(),
        ];
        let args = vec![
            Value::str(MONS[m].id),
            tag.as_ref().map_or(Value::Nil, |t| Value::str(t)),
        ];
        self.tale_event(args, |q, w| match w {
            When::Slain(None) => true,
            When::Slain(Some(n)) => {
                names.contains(n)
                    || of
                        .as_ref()
                        .is_some_and(|o| o.1 == q && o.2.to_lowercase() == *n)
            }
            _ => false,
        });
    }

    // ------------------------------------------------------------ running them

    /// Call every hook that `is` for this, with `args`.
    fn tale_event(&mut self, args: Vec<Value>, is: impl Fn(u16, &When) -> bool) {
        for k in 0..self.tales.list.len() {
            let t = &self.tales.list[k];
            let fs: Vec<Value> = (t.on.iter())
                .filter(|h| is(t.id, &h.when))
                .map(|h| h.f.clone())
                .collect();
            for f in fs {
                self.tale_call(k, f, args.clone());
            }
        }
    }

    /// Run a function of quest `k`, in a thread of its own.
    fn tale_call(&mut self, k: usize, f: Value, args: Vec<Value>) {
        let Some(l) = &self.tales.list[k].lua else {
            return;
        };
        let co = l.start(f);
        self.tale_go(k, co, args);
    }
    fn tale_go(&mut self, k: usize, mut co: Co, vals: Vec<Value>) {
        if let Some(Out::Wait(v)) = self.tale_run(k, &mut co, vals, Mode::Plain) {
            let t = v.first().and_then(|v| v.num()).unwrap_or(0.0);
            let tasks = &mut self.tales.list[k].tasks;
            if tasks.len() < 100 {
                tasks.push((co, t as f32));
            } else {
                self.tale_wrong(k, "too much waits at once in this quest".into());
            }
        }
    }
    pub(super) fn tale_run(
        &mut self,
        k: usize,
        co: &mut Co,
        vals: Vec<Value>,
        mode: Mode,
    ) -> Option<Out> {
        // (a script that has failed again and again is left alone)
        if self.tales.list[k].failed > 20 {
            return None;
        }
        let mut lua = self.tales.list[k].lua.take()?;
        let r = lua.resume(&mut Hand { g: self, k, mode }, co, vals);
        self.tales.list[k].lua = Some(lua);
        match r {
            Ok(o) => Some(o),
            Err(e) => {
                self.tale_wrong(k, e);
                None
            }
        }
    }
    fn tale_wrong(&mut self, k: usize, e: String) {
        let t = &mut self.tales.list[k];
        t.failed += 1;
        let new = t.wrong != e;
        t.wrong = e.clone();
        let title = t.title.clone();
        if new {
            self.tales.log(format!("! {title}: {e}"));
            self.msg(
                &format!("The quest \"{title}\" has a mistake in it, {e}"),
                C_WARN,
            );
        }
    }

    /// Whether the quest of this title (in small letters) has been done.
    pub(super) fn tale_is_done(&self, title: &str) -> bool {
        let t = &self.tales;
        let mut l = t.list.iter().filter(|q| q.title.to_lowercase() == title);
        l.any(|q| t.kept.get(&q.id).is_some_and(|k| k.done))
    }
    /// How the quest of this title ended, by what its script calls it.
    pub(super) fn tale_ending(&self, title: &str) -> Option<String> {
        let q = (self.tales.list.iter()).find(|q| q.title.eq_ignore_ascii_case(title))?;
        let k = self.tales.kept.get(&q.id).filter(|k| k.done)?;
        let vals = if q.lua.is_some() {
            self.tale_vals(q)
        } else {
            k.vals.clone()
        };
        vals.into_iter().find_map(|v| match v {
            (n, Plain::Str(s)) if n == "ending" => Some(s.to_string()),
            _ => None,
        })
    }
    /// The quests seen to the end, the latest first: which, and their titles.
    pub(super) fn tales_done(&self) -> Vec<(u16, String)> {
        let t = &self.tales;
        (t.list.iter().rev())
            .filter(|q| t.kept.get(&q.id).is_some_and(|k| k.done))
            .map(|q| (q.id, q.title.clone()))
            .collect()
    }
    #[cfg(test)]
    pub(super) fn tale_ended(&mut self, id: u16) {
        self.tales.kept.entry(id).or_default().done = true;
    }
    /// What scripts have put in `keep`, to be saved.
    fn tale_vals(&self, t: &Tale) -> Vec<(String, Plain)> {
        let Some(l) = &t.lua else {
            return vec![];
        };
        let Value::Table(k) = l.globals.borrow().gets("keep") else {
            return vec![];
        };
        let k = k.borrow();
        (k.pairs().iter())
            .filter_map(|(k, v)| Some((k.show(), Plain::of(v)?)))
            .take(200)
            .collect()
    }

    /// Begin the plan's quests anew, each from what it has come to.
    fn tales_begin(&mut self) {
        self.tales.stale = false;
        self.tales_keep();
        self.quest_land_off();
        let ids: Vec<u32> = self.tales.foe_of.iter().map(|f| f.0).collect();
        self.foes_out(&ids);
        self.tales.talk = None;
        self.tales.scenes.clear();
        self.scene_over();
        self.tales.sent.clear();
        self.truce = false;
        self.tales.list.clear();
        let all: Vec<PlanQuest> = (self.tales.want.iter())
            .chain(&self.tales.town)
            .cloned()
            .collect();
        for q in all {
            let mut lua = new_lua(self.rng.next_u32() as u64 + 1);
            let k = self.tales.kept.entry(q.id).or_default().clone();
            let keep = lua.table();
            for (n, v) in &k.vals {
                // (a list's places were numbers)
                let n = n.parse().map_or_else(|_| Value::str(n), Value::Num);
                keep.borrow_mut().set(n, v.value());
            }
            lua.globals.borrow_mut().sets("keep", Value::Table(keep));
            let f = script_of(&q).and_then(|s| lua.load(&s));
            self.tales.list.push(Tale {
                id: q.id,
                title: q.title,
                lua: Some(lua),
                on: vec![],
                tasks: vec![],
                failed: 0,
                wrong: String::new(),
                about: ledger::About::default(),
            });
            if !k.done {
                for f in k.foes.iter().filter(|f| f.left > 0) {
                    self.foes_come(q.id, f);
                }
            }
            let at = self.tales.list.len() - 1;
            // (the land is as it left it before it looks about)
            if !k.land.is_empty() {
                self.land_set(&k.land);
            }
            match f {
                Ok(f) => self.tale_call(at, f, vec![]),
                Err(e) => self.tale_wrong(at, e),
            }
            // (told before endings were counted, or on another page)
            if let (true, Some(t)) = (k.done, self.tales.list.get(at)) {
                let how = k.vals.iter().find(|v| v.0 == "ending");
                t.found(match how {
                    Some((_, Plain::Str(s))) => s,
                    _ => "",
                });
            }
        }
        self.tales_away();
        self.ents.retain(|e| !e.dead || e.k == EK::Player);
    }
    /// Put what the running scripts keep into `Kept`.
    fn tales_keep(&mut self) {
        for k in 0..self.tales.list.len() {
            let vals = self.tale_vals(&self.tales.list[k]);
            let id = self.tales.list[k].id;
            self.tales.kept.entry(id).or_default().vals = vals;
        }
    }

    /// Each frame: what has come about.
    pub(super) fn tales_tick(&mut self, dt: f32) {
        if self.tales.stale {
            self.tales_begin();
        }
        self.scene_tick(dt);
        if self.tales.list.is_empty() {
            return;
        }
        // a conversation the player has walked away from is over
        if let Some(t) = &self.tales.talk {
            if self.win != Win::Ctx(t.who) {
                self.tales.talk = None;
            }
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let hour = self.clock_hour() as i32;
        let here = self.ents[0].fl == 0 && !self.pl.ghost;
        for k in 0..self.tales.list.len() {
            let mut call = vec![];
            let mut found = vec![];
            let t = &mut self.tales.list[k];
            let id = t.id;
            t.on.retain_mut(|h| {
                match &mut h.when {
                    When::Reach(x, y, r, within) => {
                        let now = (px - *x as f32).hypot(py - *y as f32) <= *r && here;
                        if now && !*within {
                            call.push(h.f.clone());
                        }
                        *within = now;
                    }
                    When::Hour(h2, was) => {
                        let now = *h2 == hour;
                        if now && !*was {
                            call.push(h.f.clone());
                        }
                        *was = now;
                    }
                    When::Every(by, left) => {
                        *left -= dt;
                        if *left <= 0.0 {
                            *left = *by;
                            call.push(h.f.clone());
                        }
                    }
                    When::After(left) => {
                        *left -= dt;
                        if *left <= 0.0 {
                            call.push(h.f.clone());
                            return false;
                        }
                    }
                    _ => {}
                }
                true
            });
            let mut due = vec![];
            for (co, mut left) in std::mem::take(&mut t.tasks) {
                left -= dt;
                if left <= 0.0 {
                    due.push(co);
                } else {
                    t.tasks.push((co, left));
                }
            }
            if let Some(kept) = self.tales.kept.get_mut(&id).filter(|_| here) {
                kept.lies.retain(|(n, x, y)| {
                    let at = (px - *x as f32).hypot(py - *y as f32) < 1.3;
                    if at {
                        found.push(n.clone());
                    }
                    !at
                });
                kept.things.extend(found.iter().cloned());
            }
            for n in found {
                self.sfx_me(sfx::S_GAIN);
                self.msg(&format!("You find {n}."), C_GOOD);
                self.touch_ui();
                let l = n.to_lowercase();
                self.tale_event(vec![Value::str(&n)], |q, w| match w {
                    When::Found(None) => q == id,
                    When::Found(Some(x)) => q == id && *x == l,
                    _ => false,
                });
            }
            for co in due {
                self.tale_go(k, co, vec![]);
            }
            for f in call {
                self.tale_call(k, f, vec![]);
            }
            // what the script has dropped is let go
            let t = &mut self.tales.list[k];
            let mut vals: Vec<Value> = vec![];
            for h in &t.on {
                vals.push(h.f.clone());
                if let When::Talk(_, l) = &h.when {
                    vals.push(l.clone());
                }
            }
            vals.extend(self.tales.scenes.iter().map(|s| s.1.clone()));
            let mut cos: Vec<&Co> = t.tasks.iter().map(|t| &t.0).collect();
            if let Some(tk) = self.tales.talk.as_ref().filter(|tk| tk.quest == t.id) {
                cos.extend(tk.co.as_ref());
            }
            if let Some(s) = self.scene.as_ref().filter(|s| s.quest == t.id) {
                cos.extend(s.co.as_ref());
            }
            let ok = t.lua.as_mut().is_none_or(|l| l.tidy(&cos, &vals));
            if !ok {
                t.failed = 99;
                self.tale_wrong(k, "it holds on to too much, and is stopped".into());
            }
        }
    }

    // ------------------------------------------------------------ talking

    /// What there is to talk of with townsman `i` in the quests: the words,
    /// and the command for each.
    pub(crate) fn tale_topics(&self, i: usize) -> Vec<(String, String)> {
        let name = &self.ents[i].name;
        let mut v = vec![];
        for t in &self.tales.list {
            for (n, h) in t.on.iter().enumerate() {
                match &h.when {
                    When::Talk(who, _)
                        if who.eq_ignore_ascii_case(name)
                            || who.to_lowercase() == name.to_lowercase() =>
                    {
                        let words = self
                            .tales
                            .topics
                            .get(&(t.id, n))
                            .cloned()
                            .unwrap_or_default();
                        if !words.is_empty() {
                            v.push((words, format!("tale:topic:{}:{n}", t.id)));
                        }
                    }
                    _ => {}
                }
            }
        }
        v
    }
    /// Ask the scripts what each topic with townsman `i` is called now (one
    /// that is not to be spoken of has no words).
    pub(super) fn tale_greet(&mut self, i: usize) {
        self.tales.talk = None;
        self.tales.topics.clear();
        let name = self.ents[i].name.to_lowercase();
        for k in 0..self.tales.list.len() {
            let id = self.tales.list[k].id;
            let asks: Vec<(usize, Value)> = (self.tales.list[k].on.iter().enumerate())
                .filter_map(|(n, h)| match &h.when {
                    When::Talk(w, l) if w.to_lowercase() == name => Some((n, l.clone())),
                    _ => None,
                })
                .collect();
            for (n, l) in asks {
                let v = if l.callable() {
                    let Some(lua) = &self.tales.list[k].lua else {
                        continue;
                    };
                    let mut co = lua.start(l);
                    match self.tale_run(k, &mut co, vec![], Mode::Plain) {
                        Some(Out::Done(v)) => v.into_iter().next().unwrap_or_default(),
                        _ => Value::Nil,
                    }
                } else {
                    l
                };
                if v.truthy() {
                    self.tales.topics.insert((id, n), v.show());
                }
            }
        }
    }

    /// `tale:topic:<quest>:<which>`, `tale:say:<answer>`, `tale:back`.
    pub(crate) fn tale_cmd(&mut self, what: &str, a: usize, n: usize) {
        let Win::Ctx(who) = self.win else {
            return;
        };
        let Some(i) = self.find(who) else {
            return;
        };
        match what {
            "topic" => {
                let Some(k) = self.tales.list.iter().position(|t| t.id as usize == a) else {
                    return;
                };
                let t = &self.tales.list[k];
                let f = match t.on.get(n) {
                    Some(h) if matches!(&h.when, When::Talk(w, _) if w.to_lowercase() == self.ents[i].name.to_lowercase()) => {
                        h.f.clone()
                    }
                    _ => return,
                };
                let co = t.lua.as_ref().map(|l| l.start(f));
                self.tales.talk = Some(Talk {
                    quest: t.id,
                    who,
                    lines: vec![],
                    asks: vec![],
                    co,
                });
                self.tale_talk(k, vec![]);
            }
            "say" => {
                let Some(t) = &mut self.tales.talk else {
                    return;
                };
                if a >= t.asks.len() {
                    return;
                }
                let v = vec![Value::Num(a as f64 + 1.0), Value::str(&t.asks[a])];
                (t.lines, t.asks) = (vec![], vec![]);
                let q = t.quest;
                if let Some(k) = self.tales.list.iter().position(|t| t.id == q) {
                    self.tale_talk(k, v);
                }
            }
            _ => self.tale_greet(i),
        }
        self.touch_ui();
    }
    /// Go on with the conversation till the next choice, or its end.
    fn tale_talk(&mut self, k: usize, vals: Vec<Value>) {
        let Some(mut co) = self.tales.talk.as_mut().and_then(|t| t.co.take()) else {
            return;
        };
        let r = self.tale_run(k, &mut co, vals, Mode::Talk);
        let Some(t) = &mut self.tales.talk else {
            return;
        };
        let (who, first) = (t.who, t.lines.first().cloned());
        if matches!(r, Some(Out::Wait(_))) {
            t.co = Some(co);
        } else if t.lines.is_empty() {
            // nothing more was said
            self.tales.talk = None;
            self.win = Win::None;
        }
        // (they are seen to talk; the words are in the window)
        if let (Some(l), Some(i)) = (first, self.find(who)) {
            self.ents[i].talk(&l, 0xf0ead8ff);
            self.ents[i].say.text.clear();
        }
    }
    /// The conversation with `who`, for its window: what was said, and what
    /// can be answered.
    pub(crate) fn tale_window(&self, who: u32) -> Option<(Vec<String>, Vec<(String, String)>)> {
        let t = self.tales.talk.as_ref().filter(|t| t.who == who)?;
        let mut asks: Vec<(String, String)> = (t.asks.iter().enumerate())
            .map(|(n, s)| (s.clone(), format!("tale:say:{n}")))
            .collect();
        if asks.is_empty() {
            asks.push(("Speak of something else".into(), "tale:back".into()));
            asks.push(("Farewell".into(), "close".into()));
        }
        Some((t.lines.clone(), asks))
    }

    // ------------------------------------------------------------ the journal, the map, the save

    pub(super) fn tale_book(&self) -> Vec<(String, String, bool)> {
        self.told()
            .map(|(t, k)| (t.title.clone(), k.journal.clone(), k.done))
            .collect()
    }
    pub(super) fn tale_places(&self) -> Vec<(String, i32, i32)> {
        (self.told().filter_map(|(_, k)| k.mark.clone()))
            .chain(self.sought())
            .collect()
    }
    fn told(&self) -> impl Iterator<Item = (&Tale, &Kept)> {
        (self.tales.list.iter())
            .filter_map(|t| Some((t, self.tales.kept.get(&t.id)?)))
            .filter(|t| t.1.begun)
    }

    /// `<id> <what it has come to>` for each quest that has come to anything.
    pub fn tale_lines(&self) -> Vec<String> {
        let mut all = self.tales.kept.clone();
        for t in &self.tales.list {
            all.entry(t.id).or_default().vals = self.tale_vals(t);
        }
        (all.iter())
            // (what the console's `lua` has done is not kept)
            .filter(|(id, k)| **k != Kept::default() && **id != u16::MAX)
            .map(|(id, k)| format!("{id} {}", k.line()))
            .collect()
    }
    /// A game loaded, or begun: what its quests had come to.
    pub fn tale_load(&mut self, lines: &[String]) {
        // (how the houses sit is for the scripts to say again)
        self.coven.seats.clear();
        self.quest_land_off();
        self.tales.seek = None;
        self.tales.away.clear();
        self.tales.kept = (lines.iter())
            .filter_map(|l| {
                let (id, k) = l.split_once(' ')?;
                Some((id.parse().ok()?, Kept::parse(k)))
            })
            .collect();
        self.tales.list.clear();
        self.tales.stale = !self.tales.want.is_empty() || !self.tales.town.is_empty();
    }

    /// The console's `quest`.
    pub(super) fn quest_console(&mut self, a: &[&str]) -> String {
        let find = |g: &Game, q: &[&str]| {
            let q = q.join(" ").to_lowercase();
            let t = &g.tales.list;
            t.iter()
                .position(|t| t.title.to_lowercase() == q)
                .or_else(|| t.iter().position(|t| t.title.to_lowercase().contains(&q)))
        };
        if self.tales.stale && !self.studio.on {
            self.tales_begin();
        }
        match a.first().copied() {
            None => {
                let mut v = vec![];
                for t in &self.tales.list {
                    let k = self.tales.kept.get(&t.id).cloned().unwrap_or_default();
                    let how = if k.done {
                        "done".to_string()
                    } else if k.begun {
                        format!("under way, stage {}", k.stage)
                    } else {
                        "not begun".into()
                    };
                    v.push(format!("{}: {how}", t.title));
                    if !t.wrong.is_empty() {
                        v.push(format!("! {}", t.wrong));
                    }
                }
                if v.is_empty() {
                    return "no quests: make one in the studio, under Quests".into();
                }
                v.join("\n")
            }
            Some("log") => {
                if self.tales.log.is_empty() {
                    return "nothing printed, nothing wrong".into();
                }
                self.tales
                    .log
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            Some("reset") => {
                let id = if a.len() < 2 {
                    None
                } else {
                    match find(self, &a[1..]) {
                        Some(k) => Some(self.tales.list[k].id),
                        None => return "! no such quest".into(),
                    }
                };
                self.tales_keep();
                self.tales.list.clear();
                self.tales.kept.retain(|k, _| id.is_some_and(|i| i != *k));
                self.tales.stale = true;
                match id {
                    Some(_) => "that quest is as if never heard of".into(),
                    None => "every quest is as if never heard of".into(),
                }
            }
            Some("stage") => {
                let n = a.last().and_then(|n| n.parse::<i32>().ok());
                let (Some(n), true) = (n, a.len() > 2) else {
                    return "! quest stage <title> <n>".into();
                };
                match find(self, &a[1..a.len() - 1]) {
                    Some(k) => {
                        let id = self.tales.list[k].id;
                        let kept = self.tales.kept.entry(id).or_default();
                        (kept.stage, kept.begun) = (n, n > 0 || kept.begun);
                        format!("{} is at stage {n}", self.tales.list[k].title)
                    }
                    None => "! no such quest".into(),
                }
            }
            Some("end") => {
                // as if it had ended so (but for what is given, and built)
                let Some(k) = (a.len() > 2)
                    .then(|| find(self, &a[1..a.len() - 1]))
                    .flatten()
                else {
                    return "! quest end <title> <which ending>".into();
                };
                let (id, title) = (self.tales.list[k].id, self.tales.list[k].title.clone());
                let ends: Vec<String> = (self.tales.list[k].about.ends.iter())
                    .map(|e| e.key.clone())
                    .collect();
                let how = a[a.len() - 1].to_lowercase();
                if !ends.contains(&how) {
                    return format!("! {title} ends as: {}", ends.join(", "));
                }
                self.tales_keep();
                let kept = self.tales.kept.entry(id).or_default();
                (kept.begun, kept.done, kept.mark) = (true, true, None);
                kept.vals.retain(|v| v.0 != "ending" && v.0 != "how");
                for n in ["ending", "how"] {
                    kept.vals.push((n.into(), Plain::Str(how.as_str().into())));
                }
                self.tales.list.clear();
                self.tales.stale = true;
                format!("{title} has ended, as '{how}'")
            }
            Some(o) => format!(
                "! quest [log|reset [title]|stage <title> <n>|end <title> <ending>], not '{o}'"
            ),
        }
    }

    /// The console's `lua`: a line of it, in a quest of its own.
    pub(super) fn lua_console(&mut self, text: &str) -> String {
        if text.trim().is_empty() {
            return "! lua <code>, such as: lua give(\"gold\", 50)".into();
        }
        const ID: u16 = u16::MAX;
        let k = match self.tales.list.iter().position(|t| t.id == ID) {
            Some(k) => k,
            None => {
                self.tales.list.push(Tale {
                    id: ID,
                    title: "console".into(),
                    lua: Some(new_lua(self.rng.next_u32() as u64 + 1)),
                    on: vec![],
                    tasks: vec![],
                    failed: 0,
                    wrong: String::new(),
                    about: ledger::About::default(),
                });
                self.tales.list.len() - 1
            }
        };
        let mut l = self.tales.list[k].lua.take().unwrap_or_else(|| new_lua(1));
        // (a value alone is shown)
        let f = l.load(&format!("return {text}")).or_else(|_| l.load(text));
        let f = match f {
            Ok(f) => f,
            Err(e) => {
                self.tales.list[k].lua = Some(l);
                return format!("! {e}");
            }
        };
        let mut co = l.start(f);
        let from = self.tales.log.len();
        let r = l.resume(
            &mut Hand {
                g: self,
                k,
                mode: Mode::Plain,
            },
            &mut co,
            vec![],
        );
        let mut out: Vec<String> = (self.tales.log.iter().skip(from))
            .map(|s| s.trim_start_matches("console: ").to_string())
            .collect();
        match r {
            Err(e) => out.push(format!("! {e}")),
            Ok(Out::Wait(v)) => {
                let t = v.first().and_then(|v| v.num()).unwrap_or(0.0);
                self.tales.list[k].tasks.push((co, t as f32));
            }
            Ok(Out::Done(v)) => {
                for v in v {
                    out.push(l.show(&mut Nobody, &v).unwrap_or_else(|_| v.show()));
                }
            }
        }
        self.tales.list[k].lua = Some(l);
        if out.is_empty() {
            "done".into()
        } else {
            out.join("\n")
        }
    }
}
fn p_near(p: &Ent, x: i32, y: i32) -> bool {
    p.dist(x as f32, y as f32) < 13.0
}

#[cfg(test)]
impl Game {
    /// A creature of the wild, by the player.
    fn tale_mon_for_test(&mut self, id: &str, at: (i32, i32)) {
        let m = mon_idx(id);
        let e = self.nid();
        self.ents
            .push(Ent::new(e, EK::Mon(m), MONS[m].name.into(), at.0, at.1, 5));
    }
}
