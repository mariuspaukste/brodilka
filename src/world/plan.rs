//! A plan: what the build studio (`game/studio.rs`) has changed in the
//! world, kept apart from the world itself. The land is made from its seed
//! as ever; a plan is then laid over it. It is a small text file, so a city
//! designed in the game can be kept in the browser, handed about, and put
//! in the repository (`web/studio/plan.txt`) to be part of the world for
//! everyone.
//!
//! A line each:
//!
//! ```text
//! plan 1
//! row <y> <x> <cell>[*n] ...          tiles, from x on along a row
//! raze <x> <y> <w> <h>                a house of the land's own, gone
//! house <x> <y> <w> <h> <style> <trade> <storeys above>
//! floor <o>.<style>[*n] ...           a storey of the last house, by rows
//! rug <x0> <y0> <x1> <y1> <storey> <colours>     and a rug in it
//! folk <who> <x> <y> <storey>         someone set down (npc:<n>, mon:<id>, or
//!                                     den:<how many>:<id>, which fills again)
//!      ... | <name> | <hour> <x> <y>, ... | <words> | <words> ...
//!                                     and, of a townsman, what they are called,
//!                                     where they are from each hour on, and what
//!                                     they say (`$face <n>`: which of their faces;
//!                                     `$dress <robe> <hair>`: the colours of
//!                                     them, rrggbb, or - for their own;
//!                                     `$as <creature>`: with its figure;
//!                                     `$size <n>`: so many hundredths as tall;
//!                                     `$portrait <name>`: painted, and shown when
//!                                     they speak in a quest (`bake/portraits.rs`);
//!                                     `$sells <item>,...`: their own wares)
//! quest <id> <title>                  a quest (`game/script.rs`): as filled in
//! form <key> <words>                  on the form it was made with, or as
//! lua <a line of Lua>                 it was written
//! gone <who> <x> <y> <storey>         someone of the land's own sent away
//! sign <x> <y> <words>
//! place <x> <y> <name>                a name on the map
//! art <id> <w> <h> <foot> <solid|soft|flat>[:<frames>:<a second>][:glow] <name>
//!                                     a picture (`bake/art.rs`), its frames' rows
//!                                     one after another
//! px <row of palette colours, two hex digits a pixel, .. for none>
//! ```
//!
//! A cell is `ground.object.style.level.slope.shade.res`.
use super::*;
use std::collections::BTreeMap;
use std::fmt::Write;

/// Everything about a tile that a plan can set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub t: u8,
    pub o: u8,
    pub style: u8,
    pub lv: u8,
    pub ramp: bool,
    pub shade: u8,
    pub res: u8,
}

impl Cell {
    pub fn text(&self) -> String {
        format!(
            "{}.{}.{}.{}.{}.{}.{}",
            self.t, self.o, self.style, self.lv, self.ramp as u8, self.shade, self.res
        )
    }
    pub fn parse(s: &str) -> Option<Cell> {
        let v: Vec<u8> = s
            .split('.')
            .map(|n| n.parse().ok())
            .collect::<Option<_>>()?;
        if v.len() != 7 || v[0] > T_ASTRAL || v[1] > O_LAST || v[3] > LV_MAX {
            return None;
        }
        Some(Cell {
            t: v[0],
            o: v[1],
            style: v[2],
            lv: v[3],
            ramp: v[4] != 0,
            shade: v[5],
            res: v[6],
        })
    }
}

/// the highest terrace there is
pub const LV_MAX: u8 = 4;
/// how large a house may be, a side
pub const HOUSE_MAX: i32 = 18;
/// and how many storeys it may have above the ground floor
pub const STOREYS_MAX: usize = 4;

/// A rug in a planned house: its corners, storey and colours.
pub type PlanRug = (i32, i32, i32, i32, u8, u8);

/// A house as a plan has it (its ground floor is in the tiles).
#[derive(Clone, Debug, PartialEq)]
pub struct PlanHouse {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub style: u8,
    pub vendor: usize,
    /// the house it is a room of, by its corner
    pub part_of: Option<(i32, i32)>,
    pub floors: Vec<Floor>,
    pub rugs: Vec<PlanRug>,
}

impl PlanHouse {
    fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.w, self.h)
    }
}

/// Someone set down, or sent away: who (`npc:<n>` or `mon:<id>`), where.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanFolk {
    pub who: String,
    pub x: i32,
    pub y: i32,
    pub fl: u8,
    pub info: Info,
}

/// What makes a townsman someone: empty, they are as their trade has them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub name: String,
    pub says: Vec<String>,
    /// from which hour (0 to 23) they are where, in order
    pub day: Vec<(u8, i32, i32)>,
    /// which of the faces that go with the name
    pub face: u8,
    /// a robe of this colour, and hair of that; 0 for what is theirs
    pub dress: [u32; 2],
    /// the creature whose figure they have, by its id; empty, their own
    pub guise: String,
    /// how tall, in hundredths (a child); 0 for as they come
    pub size: u8,
    /// the painted portrait that is shown when they speak in a quest, if any
    pub portrait: String,
    /// what they sell, by the items' ids, in place of their trade's wares
    pub sells: Vec<String>,
}
/// how many things one may sell
pub const SELLS_N: usize = 16;
/// how much one may have to say, and how many places to be
pub const SAYS_N: usize = 12;
pub const DAY_N: usize = 8;

impl Info {
    fn text(&self) -> String {
        if *self == Info::default() {
            return String::new();
        }
        let day: Vec<String> = (self.day.iter())
            .map(|(h, x, y)| format!("{h} {x} {y}"))
            .collect();
        let mut s = format!(" | {} | {}", words(&self.name, 40), day.join(", "));
        for l in &self.says {
            let _ = write!(s, " | {}", words(l.trim_start_matches(['$', ' ']), 200));
        }
        if self.face > 0 {
            let _ = write!(s, " | $face {}", self.face);
        }
        if self.dress != [0; 2] {
            let c = self.dress.map(|c| match c {
                0 => "-".to_string(),
                _ => format!("{:06x}", c >> 8),
            });
            let _ = write!(s, " | $dress {} {}", c[0], c[1]);
        }
        if !self.guise.is_empty() {
            let _ = write!(s, " | $as {}", self.guise);
        }
        if self.size > 0 {
            let _ = write!(s, " | $size {}", self.size);
        }
        if !self.portrait.is_empty() {
            let _ = write!(s, " | $portrait {}", self.portrait);
        }
        if !self.sells.is_empty() {
            let _ = write!(s, " | $sells {}", self.sells.join(","));
        }
        s
    }
    /// What comes after the first `|`.
    fn parse(s: &str) -> Option<Info> {
        let mut p = s.split('|').map(str::trim);
        let name = words(p.next()?, 40);
        let mut day = vec![];
        for e in p
            .next()
            .unwrap_or("")
            .split(',')
            .filter(|e| !e.trim().is_empty())
        {
            let v: Vec<i32> = e.split_whitespace().map_while(|n| n.parse().ok()).collect();
            let [h @ 0..=23, x, y] = v[..] else {
                return None;
            };
            if !inb(x, y) {
                return None;
            }
            day.push((h as u8, x, y));
        }
        day.sort();
        day.dedup_by_key(|d| d.0);
        day.truncate(DAY_N);
        let (mut says, mut face, mut sells, mut dress) = (vec![], 0, vec![], [0; 2]);
        let (mut guise, mut size, mut portrait) = (String::new(), 0, String::new());
        for l in p.filter(|l| !l.is_empty()) {
            if let Some(n) = l.strip_prefix("$face ") {
                face = n.trim().parse().ok()?;
            } else if let Some(v) = l.strip_prefix("$dress ") {
                for (d, c) in dress.iter_mut().zip(v.split_whitespace()) {
                    if c != "-" {
                        *d = u32::from_str_radix(c, 16).ok().filter(|c| *c < 1 << 24)? << 8 | 0xff;
                    }
                }
            } else if let Some(v) = l.strip_prefix("$as ") {
                guise = MONS.iter().find(|m| m.id == v.trim())?.id.to_string();
            } else if let Some(v) = l.strip_prefix("$size ") {
                size = v.trim().parse().ok().filter(|n| (15..=130).contains(n))?;
            } else if let Some(v) = l.strip_prefix("$portrait ") {
                // (one that there is no more is left out)
                let mut all = crate::bake::portraits::PORTRAITS.iter();
                portrait = all
                    .find(|p| **p == v.trim())
                    .map_or(String::new(), |p| p.to_string());
            } else if let Some(v) = l.strip_prefix("$sells ") {
                // (an item there is no more is left out)
                let v = v.split(',').map(str::trim);
                let v = v.filter(|i| ITEMS.iter().any(|d| d.id == *i && d.price > 0));
                sells = v.take(SELLS_N).map(String::from).collect();
            } else if says.len() < SAYS_N {
                says.push(words(l, 200));
            }
        }
        Some(Info {
            name,
            says,
            day,
            face,
            dress,
            guise,
            size,
            portrait,
            sells,
        })
    }
}

/// A quest: a script, or a form filled in that one is made from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanQuest {
    pub id: u16,
    /// empty: one of the world's own, taken away
    pub title: String,
    pub form: Vec<String>,
    pub lua: String,
}
/// how many quests there may be, and how long one's text
pub const QUEST_N: usize = 200;
pub const QUEST_MAX: usize = 60_000;
impl PlanQuest {
    pub fn text(&self) -> String {
        let mut s = format!("quest {} {}\n", self.id, words(&self.title, 60));
        for l in &self.form {
            let _ = writeln!(s, "form {}", l.replace(['\n', '\r'], " ").trim());
        }
        if self.form.is_empty() {
            for l in self.lua.lines() {
                let _ = writeln!(s, "lua {}", l.trim_end());
            }
        }
        s
    }
}

/// How a picture stands in the world.
pub const ART_SOLID: u8 = 0;
pub const ART_SOFT: u8 = 1;
/// lying on the ground: a mosaic, a drain, a chalk mark
pub const ART_FLAT: u8 = 2;
/// the largest a picture may be, a side, and how many there may be
pub const ART_MAX: usize = 128;
pub const ART_N: usize = 200;
/// and how many frames it may move through
pub const ART_FRAMES: usize = 8;

/// A picture drawn in the studio: palette colours by pixel (0 for none:
/// the game's palette begins with black, and has another).
#[derive(Clone, Debug, PartialEq)]
pub struct PlanArt {
    pub id: u8,
    pub name: String,
    pub w: usize,
    pub h: usize,
    /// how many pixels above its bottom row its middle stands on the ground
    pub foot: usize,
    pub kind: u8,
    /// how many frames it moves through, one after another in `px`, and how
    /// many of them a second
    pub frames: usize,
    pub fps: u8,
    /// it gives light: a lamp, a brazier, a window
    pub glow: bool,
    /// None: see-through
    pub px: Vec<Option<u8>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub tiles: BTreeMap<usize, Cell>,
    pub houses: Vec<PlanHouse>,
    pub razed: Vec<(i32, i32, i32, i32)>,
    pub folk: Vec<PlanFolk>,
    pub gone: Vec<PlanFolk>,
    pub signs: Vec<(i32, i32, String)>,
    pub places: Vec<(i32, i32, String)>,
    pub art: Vec<PlanArt>,
    pub quests: Vec<PlanQuest>,
    /// what the towns make and want, and the roads between them, where it is
    /// not as the world has it (`economy::Book`)
    pub trade: crate::economy::Changes,
}

/// Things run-length coded: `a*3 b c*2`.
fn runs(items: impl Iterator<Item = String>) -> String {
    let mut out: Vec<(String, usize)> = vec![];
    for s in items {
        match out.last_mut() {
            Some((l, n)) if *l == s => *n += 1,
            _ => out.push((s, 1)),
        }
    }
    out.iter()
        .map(|(s, n)| {
            if *n > 1 {
                format!("{s}*{n}")
            } else {
                s.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn unruns(s: &str) -> Vec<(&str, usize)> {
    s.split_whitespace()
        .map(|w| match w.split_once('*') {
            // (never more than a row of the map, however it was written)
            Some((a, n)) => (a, n.parse::<usize>().unwrap_or(1).min(N)),
            None => (w, 1),
        })
        .collect()
}
/// Words that can stand between bars.
fn words(s: &str, max: usize) -> String {
    s.replace(['\n', '\r', '|'], " ")
        .trim()
        .chars()
        .take(max)
        .collect()
}
fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
        .trim()
        .chars()
        .take(40)
        .collect()
}

impl PlanArt {
    /// `solid`, `soft` or `flat`, then `:<frames>:<a second>` if it moves
    /// and `:glow` if it gives light.
    fn manner(&self) -> String {
        let mut s = ["solid", "soft", "flat"][self.kind.min(2) as usize].to_string();
        if self.frames > 1 {
            let _ = write!(s, ":{}:{}", self.frames, self.fps);
        }
        if self.glow {
            s.push_str(":glow");
        }
        s
    }
    pub fn text(&self) -> String {
        let mut s = format!(
            "art {} {} {} {} {} {}\n",
            self.id,
            self.w,
            self.h,
            self.foot,
            self.manner(),
            one_line(&self.name)
        );
        for row in self.px.chunks(self.w) {
            s.push_str("px ");
            for p in row {
                match p {
                    Some(c) => {
                        let _ = write!(s, "{c:02x}");
                    }
                    None => s.push_str(".."),
                }
            }
            s.push('\n');
        }
        s
    }
    fn head(v: &[&str], rest: &str) -> Option<PlanArt> {
        let n = |k: usize| v.get(k)?.parse::<usize>().ok();
        let (id, w, h, foot) = (n(0)?, n(1)?, n(2)?, n(3)?);
        if id >= ART_N || !(1..=ART_MAX).contains(&w) || !(1..=ART_MAX).contains(&h) {
            return None;
        }
        let mut how: Vec<&str> = v.get(4)?.split(':').collect();
        let glow = how.len() > 1 && how.last() == Some(&"glow");
        if glow {
            how.pop();
        }
        let (frames, fps) = match how[1..] {
            [] => (1, 1),
            [n, r] => (n.parse().ok()?, r.parse().ok()?),
            _ => return None,
        };
        if !(1..=ART_FRAMES).contains(&frames) || !(1..=15).contains(&fps) {
            return None;
        }
        let kind = match how[0] {
            "solid" => ART_SOLID,
            "soft" => ART_SOFT,
            "flat" => ART_FLAT,
            _ => return None,
        };
        let name = rest.splitn(6, ' ').nth(5).unwrap_or("").trim();
        Some(PlanArt {
            id: id as u8,
            name: one_line(if name.is_empty() { "a picture" } else { name }),
            w,
            h,
            foot: foot.min(h),
            kind,
            frames,
            fps,
            glow,
            px: vec![],
        })
    }
    fn row(&mut self, s: &str) -> bool {
        let b = s.as_bytes();
        if b.len() != self.w * 2 || self.px.len() >= self.w * self.h * self.frames {
            return false;
        }
        for c in b.chunks(2) {
            let p = if c == b".." {
                None
            } else {
                match std::str::from_utf8(c)
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    Some(v) => Some(v),
                    None => return false,
                }
            };
            self.px.push(p);
        }
        true
    }
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        *self == Plan::default()
    }

    pub fn text(&self) -> String {
        let mut s = String::from("plan 1\n");
        // tiles: each unbroken stretch of a row
        let mut it = self.tiles.iter().peekable();
        while let Some((&i, c)) = it.next() {
            let mut run = vec![c.text()];
            let mut last = i;
            while let Some((&j, c)) = it.peek() {
                if j != last + 1 || j % W as usize == 0 {
                    break;
                }
                run.push(c.text());
                last = j;
                it.next();
            }
            let _ = writeln!(
                s,
                "row {} {} {}",
                i / W as usize,
                i % W as usize,
                runs(run.into_iter())
            );
        }
        for (x, y, w, h) in &self.razed {
            let _ = writeln!(s, "raze {x} {y} {w} {h}");
        }
        for b in &self.houses {
            let part = b
                .part_of
                .map_or(String::new(), |(x, y)| format!(" of {x} {y}"));
            let _ = writeln!(
                s,
                "house {} {} {} {} {} {} {}{part}",
                b.x,
                b.y,
                b.w,
                b.h,
                b.style,
                b.vendor,
                b.floors.len()
            );
            for f in &b.floors {
                let cells = f.o.iter().zip(&f.style).map(|(o, st)| format!("{o}.{st}"));
                let _ = writeln!(s, "floor {}", runs(cells));
            }
            for (x0, y0, x1, y1, fl, pal) in &b.rugs {
                let _ = writeln!(s, "rug {x0} {y0} {x1} {y1} {fl} {pal}");
            }
        }
        for (word, list) in [("folk", &self.folk), ("gone", &self.gone)] {
            for f in list {
                let info = f.info.text();
                let _ = writeln!(s, "{word} {} {} {} {}{info}", f.who, f.x, f.y, f.fl);
            }
        }
        for (word, list) in [("sign", &self.signs), ("place", &self.places)] {
            for (x, y, t) in list {
                let _ = writeln!(s, "{word} {x} {y} {}", one_line(t));
            }
        }
        for a in &self.art {
            s.push_str(&a.text());
        }
        for q in &self.quests {
            s.push_str(&q.text());
        }
        for (k, v) in &self.trade {
            let _ = writeln!(s, "trade {k} = {}", one_line(v));
        }
        s
    }

    /// Read a plan. What cannot be read is left out, and said.
    pub fn parse(text: &str) -> (Plan, Vec<String>) {
        let mut p = Plan::default();
        let mut bad = vec![];
        for (ln, line) in text.lines().enumerate() {
            // (a script's lines keep the space before them)
            let line = if line.starts_with("lua") {
                line.trim_end()
            } else {
                line.trim()
            };
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            if !p.read_line(word, rest) {
                bad.push(format!("line {}: {}", ln + 1, one_line(line)));
            }
        }
        p.art.retain(|a| a.px.len() == a.w * a.h * a.frames);
        p.houses
            .retain(|b| b.floors.iter().all(|f| f.o.len() == (b.w * b.h) as usize));
        p.follow_china();
        // (of a town founded in the plan beneath this one nothing can be said)
        for b in crate::economy::Book::with(&p.trade).1 {
            let k = b.split(" = ").next().unwrap_or("");
            if k.starts_with("market ") || !k.contains(" market") {
                p.trade.remove(k);
                bad.push(format!("trade {b}"));
            }
        }
        (p, bad)
    }

    /// What was built in China before it moved goes with it.
    fn follow_china(&mut self) {
        use super::china::moved;
        let at = |x: &mut i32, y: &mut i32| (*x, *y) = moved(*x, *y);
        let was: Vec<usize> = (self.tiles.keys().copied())
            .filter(|&i| {
                let (x, y) = (i as i32 % W, i as i32 / W);
                moved(x, y) != (x, y)
            })
            .collect();
        for i in was {
            if let Some(c) = self.tiles.remove(&i) {
                let (x, y) = moved(i as i32 % W, i as i32 / W);
                self.tiles.insert(idx(x, y), c);
            }
        }
        for r in &mut self.razed {
            at(&mut r.0, &mut r.1);
        }
        for h in &mut self.houses {
            at(&mut h.x, &mut h.y);
        }
        for f in self.folk.iter_mut().chain(&mut self.gone) {
            at(&mut f.x, &mut f.y);
            for d in &mut f.info.day {
                at(&mut d.1, &mut d.2);
            }
        }
        for s in self.signs.iter_mut().chain(&mut self.places) {
            at(&mut s.0, &mut s.1);
        }
    }

    fn read_line(&mut self, word: &str, rest: &str) -> bool {
        let v: Vec<&str> = rest.split_whitespace().collect();
        let ints: Vec<i32> = v.iter().map_while(|s| s.parse().ok()).collect();
        match word {
            "plan" => ints.first() == Some(&1),
            "row" => {
                let [y, x, ..] = ints[..] else {
                    return false;
                };
                if !inb(x, y) {
                    return false;
                }
                let cells = rest.splitn(3, ' ').nth(2).unwrap_or("");
                let mut x = x;
                for (c, n) in unruns(cells) {
                    let Some(c) = Cell::parse(c) else {
                        return false;
                    };
                    for _ in 0..n {
                        if !inb(x, y) {
                            return false;
                        }
                        self.tiles.insert(idx(x, y), c);
                        x += 1;
                    }
                }
                true
            }
            "raze" => match ints[..] {
                [x, y, w, h] => {
                    self.razed.push((x, y, w, h));
                    true
                }
                _ => false,
            },
            "house" => {
                let [x, y, w, h, style, vendor, _storeys, ..] = ints[..] else {
                    return false;
                };
                if !inb(x, y)
                    || w < 1
                    || h < 1
                    || w > W
                    || h > W
                    || !inb(x + w - 1, y + h - 1)
                    || !(0..=255).contains(&style)
                    || vendor < 0
                    || vendor as usize >= VENDORS.len()
                {
                    return false;
                }
                let part_of = (v.get(7) == Some(&"of"))
                    .then(|| Some((v.get(8)?.parse().ok()?, v.get(9)?.parse().ok()?)))
                    .flatten();
                self.houses.push(PlanHouse {
                    x,
                    y,
                    w,
                    h,
                    style: style as u8,
                    vendor: vendor as usize,
                    part_of,
                    floors: vec![],
                    rugs: vec![],
                });
                true
            }
            "floor" => {
                let Some(b) = self.houses.last_mut() else {
                    return false;
                };
                let mut f = Floor {
                    o: vec![],
                    style: vec![],
                };
                for (c, n) in unruns(rest) {
                    let Some((o, s)) = c.split_once('.') else {
                        return false;
                    };
                    let (Ok(o), Ok(s)) = (o.parse::<u8>(), s.parse::<u8>()) else {
                        return false;
                    };
                    if o > O_LAST {
                        return false;
                    }
                    f.o.extend(std::iter::repeat_n(o, n));
                    f.style.extend(std::iter::repeat_n(s, n));
                }
                if f.o.len() != (b.w * b.h) as usize {
                    return false;
                }
                b.floors.push(f);
                true
            }
            "rug" => match (ints.as_slice(), self.houses.last_mut()) {
                (&[x0, y0, x1, y1, fl, pal], Some(b))
                    if x0 >= b.x
                        && y0 >= b.y
                        && x1 >= x0
                        && y1 >= y0
                        && x1 < b.x + b.w
                        && y1 < b.y + b.h =>
                {
                    b.rugs
                        .push((x0, y0, x1, y1, fl.clamp(0, 9) as u8, pal.clamp(0, 17) as u8));
                    true
                }
                _ => false,
            },
            "folk" | "gone" => {
                let n = |k: usize| v.get(k).and_then(|s| s.parse::<i32>().ok());
                let (Some(who), Some(x), Some(y), Some(fl)) = (v.first(), n(1), n(2), n(3)) else {
                    return false;
                };
                if !inb(x, y) || who_is(who).is_none() {
                    return false;
                }
                let info = match rest.split_once('|') {
                    Some((_, s)) => match Info::parse(s) {
                        Some(i) => i,
                        None => return false,
                    },
                    None => Info::default(),
                };
                let f = PlanFolk {
                    who: who.to_string(),
                    x,
                    y,
                    fl: fl.clamp(0, 9) as u8,
                    info,
                };
                if word == "folk" {
                    self.folk.push(f);
                } else {
                    self.gone.push(f);
                }
                true
            }
            "sign" | "place" => {
                let ([x, y, ..], Some(t)) = (&ints[..], rest.splitn(3, ' ').nth(2)) else {
                    return false;
                };
                if !inb(*x, *y) {
                    return false;
                }
                let e = (*x, *y, one_line(t));
                if word == "sign" {
                    self.signs.push(e);
                } else {
                    self.places.push(e);
                }
                true
            }
            "art" => match PlanArt::head(&v, rest) {
                Some(a) => {
                    self.art.retain(|o| o.id != a.id);
                    self.art.push(a);
                    true
                }
                None => false,
            },
            "quest" => {
                let Some(id) = v.first().and_then(|s| s.parse().ok()) else {
                    return false;
                };
                if self.quests.len() >= QUEST_N {
                    return false;
                }
                self.quests.retain(|q| q.id != id);
                self.quests.push(PlanQuest {
                    id,
                    title: words(rest.split_once(' ').map_or("", |r| r.1), 60),
                    ..PlanQuest::default()
                });
                true
            }
            "form" | "lua" => {
                let Some(q) = self.quests.last_mut() else {
                    return false;
                };
                if q.lua.len() + rest.len() > QUEST_MAX || q.form.len() > 200 {
                    return false;
                }
                if word == "form" {
                    q.form.push(rest.to_string());
                } else {
                    q.lua.push_str(rest);
                    q.lua.push('\n');
                }
                true
            }
            "trade" => match rest.split_once(" = ") {
                Some((k, v)) if k.len() < 60 && self.trade.len() < 2000 => {
                    self.trade.insert(k.trim().into(), words(v, 80));
                    true
                }
                _ => false,
            },
            "px" => self.art.last_mut().is_some_and(|a| a.row(rest)),
            _ => false,
        }
    }

    /// This plan with `top` laid over it: what the two make together.
    pub fn with(mut self, top: &Plan) -> Plan {
        for r in &top.razed {
            // what stood in it goes with it
            self.houses.retain(|b| b.rect() != *r);
            if !self.razed.contains(r) {
                self.razed.push(*r);
            }
        }
        for b in &top.houses {
            self.houses.retain(|o| o.rect() != b.rect());
            self.houses.push(b.clone());
        }
        self.tiles.extend(top.tiles.iter().map(|(&i, &c)| (i, c)));
        self.folk.retain(|f| !top.gone.contains(f));
        for f in &top.folk {
            if !self.folk.contains(f) {
                self.folk.push(f.clone());
            }
        }
        for f in &top.gone {
            if !self.gone.contains(f) {
                self.gone.push(f.clone());
            }
        }
        for (mine, over) in [
            (&mut self.signs, &top.signs),
            (&mut self.places, &top.places),
        ] {
            for e in over {
                mine.retain(|o| (o.0, o.1) != (e.0, e.1));
                // (an empty one takes away the one that was there)
                if !e.2.is_empty() {
                    mine.push(e.clone());
                }
            }
        }
        for a in &top.art {
            self.art.retain(|o| o.id != a.id);
            self.art.push(a.clone());
        }
        for q in &top.quests {
            self.quests.retain(|o| o.id != q.id);
            if !q.title.is_empty() {
                self.quests.push(q.clone());
            }
        }
        for (k, v) in &top.trade {
            self.trade.insert(k.clone(), v.clone());
        }
        self
    }
}

/// Who a plan's word for someone means: a townsman's trade, or a creature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Who {
    Npc(usize),
    Mon(usize),
    /// a den: so many of a creature, others coming in place of the slain
    Den(usize, usize),
}
impl Who {
    /// Does it live in water?
    pub fn swims(&self) -> bool {
        matches!(*self, Who::Mon(m) | Who::Den(_, m) if MONS[m].swims)
    }
}
/// the most a den may hold
pub const DEN_MAX: usize = 12;
pub fn who_is(s: &str) -> Option<Who> {
    let (k, id) = s.split_once(':')?;
    match k {
        "npc" => id
            .parse()
            .ok()
            .filter(|&v: &usize| v < VENDORS.len())
            .map(Who::Npc),
        "den" => {
            let (n, id) = id.split_once(':')?;
            let n = n.parse().ok().filter(|n| (1..=DEN_MAX).contains(n))?;
            let m = MONS.iter().position(|m| m.id == id)?;
            Some(Who::Den(n, m))
        }
        "mon" => MONS.iter().position(|m| m.id == id).map(Who::Mon),
        _ => None,
    }
}

impl Map {
    pub fn cell(&self, i: usize) -> Cell {
        Cell {
            t: self.t[i],
            o: self.o[i],
            style: self.style[i],
            lv: self.lv[i],
            ramp: self.ramp[i],
            shade: self.shade[i],
            res: self.res[i],
        }
    }

    /// Make tile `i` so.
    pub fn set_cell(&mut self, i: usize, c: Cell) {
        self.t[i] = c.t;
        self.o[i] = c.o;
        self.style[i] = c.style;
        self.lv[i] = c.lv;
        self.ramp[i] = c.ramp;
        self.shade[i] = c.shade;
        self.res[i] = c.res;
        self.regrow.retain(|r| r.0 != i);
        if !matches!(c.t, T_DIRT | T_COBBLE | T_BRIDGE) {
            self.road[i] = false;
        }
        if c.o == O_DOOR {
            self.door[i] = 0.0;
            if !self.doors.contains(&i) {
                self.doors.push(i);
            }
        }
        let (x, y) = (i as i32 % W, i as i32 / W);
        self.reach[i] = self.passable_as(x, y, PERSON);
    }

    /// Lay a plan over the world. The houses first, then the tiles, which
    /// hold their ground floors.
    pub fn lay_plan(&mut self, p: &Plan) {
        for r in &p.razed {
            for k in 0..self.buildings.len() {
                let b = &self.buildings[k];
                if (b.x, b.y, b.w, b.h) == *r {
                    self.bury(k);
                }
            }
        }
        let mut parts = vec![];
        for h in &p.houses {
            let b = Building {
                x: h.x,
                y: h.y,
                w: h.w,
                h: h.h,
                vendor: h.vendor,
                style: h.style,
                floors: h.floors.clone(),
                part_of: None,
            };
            let at = self
                .buildings
                .iter()
                .position(|o| (o.x, o.y, o.w, o.h) == h.rect());
            let k = match at {
                Some(k) => {
                    self.rugs.retain(|r| r.b != k);
                    let part_of = self.buildings[k].part_of;
                    self.buildings[k] = Building { part_of, ..b };
                    k
                }
                None => {
                    self.buildings.push(b);
                    self.buildings.len() - 1
                }
            };
            if let Some(m) = h.part_of {
                parts.push((k, m));
            }
            for &(x0, y0, x1, y1, fl, pal) in &h.rugs {
                self.rugs.push(Rug {
                    b: k,
                    fl,
                    x0,
                    y0,
                    x1,
                    y1,
                    pal,
                });
            }
        }
        for (k, m) in parts {
            let main = self
                .buildings
                .iter()
                .position(|o| (o.x, o.y) == m && o.part_of.is_none());
            self.buildings[k].part_of = main.filter(|&j| j != k);
        }
        self.index_buildings();
        let mut rock = false;
        for (&i, &c) in &p.tiles {
            rock |= (self.t[i] == T_MOUNT) != (c.t == T_MOUNT);
            self.set_cell(i, c);
        }
        // (a shop outside the walls is on the guards' round)
        for h in p.houses.iter().filter(|h| h.vendor == V_ALCHEMIST) {
            let (x, y) = (h.x + h.w / 2, h.y + h.h / 2);
            if !self.guarded(x, y) || !self.guarded(x, h.y + h.h) {
                self.posts.push((x, y));
            }
        }
        // whatever has been laid over a moongate, it is still there, and can be
        // seen (where they stand is not the same in every world)
        for k in 0..self.gates.len() {
            let (x, y) = self.gates[k];
            for (a, b) in (-1..=2).flat_map(|b| (-1..=2).map(move |a| (x + a, y + b))) {
                if inb(a, b) && self.o[idx(a, b)] == O_TREE {
                    self.o[idx(a, b)] = O_NONE;
                }
            }
            self.o[idx(x, y)] = O_MOONGATE;
        }
        if rock {
            self.rock_depths();
        }
    }

    /// A building taken out of the world. The others keep their places in
    /// the list (so much is known by them): it is only put where nothing is.
    pub fn bury(&mut self, k: usize) {
        self.buildings[k] = Building {
            x: -99,
            y: -99,
            w: 1,
            h: 1,
            vendor: V_FOLK,
            style: 0,
            floors: vec![],
            part_of: None,
        };
        self.rugs.retain(|r| r.b != k);
    }

    /// The upstairs of a house taken away with its stairs, to be laid anew.
    fn strip_stairs(&mut self, b: usize) {
        let (x0, y0, w, h) = {
            let b = &self.buildings[b];
            (b.x, b.y, b.w, b.h)
        };
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let i = idx(x, y);
                if matches!(self.o[i], O_STAIRS | O_FLIGHT) {
                    self.o[i] = O_NONE;
                }
            }
        }
        for f in &mut self.buildings[b].floors {
            for o in &mut f.o {
                if matches!(*o, O_STAIRS | O_FLIGHT) {
                    *o = O_NONE;
                }
            }
        }
    }

    /// Put up a house: walls of `style` round (x, y, w, h), its door in the
    /// middle of its front, `up` storeys above the ground floor, each
    /// furnished as a `kind` of storey (`R_HOME` and the rest; 0: bare).
    /// The caller has seen that there is room.
    pub fn plan_house(&mut self, r: (i32, i32, i32, i32), style: u8, up: usize, kind: u8) -> usize {
        let (bx, by, w, h) = r;
        // on the level most of its plot has
        let mut n = [0; LV_MAX as usize + 1];
        for y in by..by + h {
            for x in bx..bx + w {
                n[self.level(x, y).min(LV_MAX) as usize] += 1;
            }
        }
        let lv = (0..n.len()).max_by_key(|&k| n[k]).unwrap_or(0) as u8;
        for y in by..by + h {
            for x in bx..bx + w {
                self.set_cell(
                    idx(x, y),
                    Cell {
                        t: T_FLOOR,
                        o: O_NONE,
                        style,
                        lv,
                        ramp: false,
                        shade: self.shade[idx(x, y)],
                        res: 0,
                    },
                );
            }
        }
        let mid = bx + w / 2;
        let leaves = if w >= 7 { mid - 1..=mid } else { mid..=mid };
        for x in leaves {
            let i = idx(x, by + h - 1);
            self.set_cell(
                i,
                Cell {
                    o: O_DOOR,
                    ..self.cell(i)
                },
            );
            // the step before it clear
            if inb(x, by + h) && matches!(self.obj(x, by + h), O_TREE | O_BUSH | O_BOULDER) {
                self.o[idx(x, by + h)] = O_NONE;
            }
        }
        let k = self.buildings.len();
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
        self.index_buildings();
        for _ in 0..up {
            self.push_floor(k);
        }
        if kind != 0 {
            for f in 0..=up as u8 {
                self.compose.push((k, f, kind));
            }
            self.compose_rooms();
        }
        self.place_stairs(k);
        k
    }

    fn push_floor(&mut self, b: usize) {
        let bd = &mut self.buildings[b];
        let n = (bd.w * bd.h) as usize;
        let mut o = vec![O_NONE; n];
        if !bd.thin() {
            for y in 0..bd.h {
                for x in 0..bd.w {
                    if x == 0 || y == 0 || x == bd.w - 1 || y == bd.h - 1 {
                        o[(y * bd.w + x) as usize] = O_WALL;
                    }
                }
            }
        }
        bd.floors.push(Floor {
            o,
            style: vec![bd.style & !FACE_S; n],
        });
    }

    /// A storey more on a house, or its top one off. False when it cannot.
    pub fn plan_storey(&mut self, b: usize, up: bool) -> bool {
        let n = self.buildings[b].floors.len();
        if up && n >= STOREYS_MAX || !up && n == 0 {
            return false;
        }
        self.strip_stairs(b);
        if up {
            self.push_floor(b);
        } else {
            self.buildings[b].floors.pop();
            self.rugs.retain(|r| r.b != b || (r.fl as usize) < n);
        }
        self.place_stairs(b);
        true
    }

    /// The stairs of a house laid anew, wherever they now fit.
    pub fn plan_stairs(&mut self, b: usize) {
        self.strip_stairs(b);
        self.place_stairs(b);
    }

    /// A storey of a house set out anew as a `kind` of storey (0: bare).
    pub fn plan_furnish(&mut self, b: usize, fl: u8, kind: u8) {
        self.strip_stairs(b);
        let (x0, y0, w, h, style) = {
            let b = &self.buildings[b];
            (b.x, b.y, b.w, b.h, b.style)
        };
        let keep = |o: u8| matches!(o, O_WALL | O_DOOR);
        if fl == 0 {
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    let i = idx(x, y);
                    if !keep(self.o[i]) {
                        self.o[i] = O_NONE;
                        self.style[i] = style;
                    }
                }
            }
        } else if let Some(f) = self.buildings[b].floors.get_mut(fl as usize - 1) {
            for (o, s) in f.o.iter_mut().zip(f.style.iter_mut()) {
                if !keep(*o) {
                    (*o, *s) = (O_NONE, style);
                }
            }
        }
        self.rugs.retain(|r| (r.b, r.fl) != (b, fl));
        if kind != 0 {
            self.compose.push((b, fl, kind));
            self.compose_rooms();
        }
        self.place_stairs(b);
    }

    /// A shop of the land's own kind, keeper and all, its corner at
    /// (bx, by): eight by six, and a row before it for its sign and wares.
    /// Those who come with it are given back, for the plan to keep.
    pub fn plan_shop(
        &mut self,
        bx: i32,
        by: i32,
        style: u8,
        vendor: usize,
    ) -> Vec<(usize, i32, i32)> {
        let lv = self.level(bx + 4, by + 6);
        for y in by..by + 6 {
            for x in bx..bx + 8 {
                let i = idx(x, y);
                (self.lv[i], self.ramp[i], self.road[i], self.res[i]) = (lv, false, false, 0);
            }
        }
        for x in bx..bx + 8 {
            let i = idx(x, by + 6);
            if self.o[i] != O_NONE {
                (self.o[i], self.style[i]) = (O_NONE, 0);
            }
        }
        let first = self.buildings.len();
        let n = self.npcs.len();
        self.building(bx, by, style, vendor);
        self.thin_walls_from(first);
        // (doors are made ajar while the world is being made)
        for x in [bx + 3, bx + 4] {
            self.door[idx(x, by + 5)] = 0.0;
        }
        self.npcs.split_off(n)
    }

    /// A house, every part of it, pulled down: open ground where it stood.
    pub fn plan_raze(&mut self, b: usize) -> Vec<(i32, i32, i32, i32)> {
        let h = self.house_of(b);
        let parts: Vec<usize> = (0..self.buildings.len())
            .filter(|&k| self.house_of(k) == h)
            .collect();
        let mut out = vec![];
        for &k in parts.iter().rev() {
            let b = &self.buildings[k];
            let (x0, y0, w, h) = (b.x, b.y, b.w, b.h);
            // the ground there is most about it
            let mut n = [0; T_ASTRAL as usize + 1];
            for x in x0 - 1..=x0 + w {
                for y in y0 - 1..=y0 + h {
                    let ring = x < x0 || y < y0 || x == x0 + w || y == y0 + h;
                    let t = self.tile(x, y);
                    if ring && matches!(t, T_GRASS | T_DIRT | T_COBBLE | T_SAND | T_CAVE | T_ASTRAL)
                    {
                        n[t as usize] += 1;
                    }
                }
            }
            let t = (0..n.len()).max_by_key(|&k| n[k]).filter(|&k| n[k] > 0);
            let t = t.map_or(T_DIRT, |t| t as u8);
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    let i = idx(x, y);
                    let c = Cell {
                        t,
                        o: O_NONE,
                        style: 0,
                        ramp: false,
                        res: 0,
                        ..self.cell(i)
                    };
                    self.set_cell(i, c);
                }
            }
            out.push((x0, y0, w, h));
            self.bury(k);
        }
        self.index_buildings();
        out
    }

    /// A house as a plan keeps it.
    pub fn house_plan(&self, k: usize) -> PlanHouse {
        let b = &self.buildings[k];
        PlanHouse {
            x: b.x,
            y: b.y,
            w: b.w,
            h: b.h,
            style: b.style,
            vendor: b.vendor,
            part_of: b
                .part_of
                .map(|m| (self.buildings[m].x, self.buildings[m].y)),
            floors: b.floors.clone(),
            rugs: self
                .rugs
                .iter()
                .filter(|r| r.b == k)
                .map(|r| (r.x0, r.y0, r.x1, r.y1, r.fl, r.pal))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(t: u8, o: u8) -> Cell {
        Cell {
            t,
            o,
            style: 0x81,
            lv: 2,
            ramp: true,
            shade: 200,
            res: 12,
        }
    }

    fn a_plan() -> Plan {
        let mut p = Plan::default();
        for x in 5..12 {
            p.tiles.insert(idx(x, 9), cell(T_COBBLE, O_NONE));
        }
        // a stretch that would run on into the next row
        p.tiles.insert(idx(W - 1, 30), cell(T_GRASS, O_TREE));
        p.tiles.insert(idx(0, 31), cell(T_GRASS, O_TREE));
        p.razed.push((3, 4, 8, 6));
        p.houses.push(PlanHouse {
            x: 20,
            y: 20,
            w: 4,
            h: 3,
            style: WALL_ROMAN,
            vendor: V_FOLK,
            part_of: Some((18, 20)),
            floors: vec![Floor {
                o: vec![O_NONE; 12],
                style: (0..12).collect(),
            }],
            rugs: vec![(20, 20, 22, 21, 1, 3)],
        });
        p.folk.push(PlanFolk {
            who: format!("npc:{V_GUARD}"),
            x: 9,
            y: 9,
            fl: 0,
            info: Info::default(),
        });
        p.gone.push(PlanFolk {
            who: format!("mon:{}", MONS[0].id),
            x: 8,
            y: 9,
            fl: 1,
            info: Info::default(),
        });
        p.signs.push((4, 5, "The Broken Oar".into()));
        p.places.push((40, 50, "New Town".into()));
        p.art.push(PlanArt {
            id: 3,
            name: "a red mark".into(),
            w: 3,
            h: 2,
            foot: 1,
            kind: ART_FLAT,
            frames: 1,
            fps: 1,
            glow: false,
            px: vec![None, Some(255), Some(0), Some(7), None, None],
        });
        p.art.push(PlanArt {
            id: 4,
            name: "a flame".into(),
            w: 1,
            h: 2,
            foot: 0,
            kind: ART_SOLID,
            frames: 3,
            fps: 6,
            glow: true,
            px: vec![None, Some(1), Some(2), None, Some(3), Some(4)],
        });
        p.folk.push(PlanFolk {
            who: format!("den:4:{}", MONS[0].id),
            x: 12,
            y: 9,
            fl: 0,
            info: Info::default(),
        });
        p.folk.push(PlanFolk {
            who: format!("npc:{V_FOLK}"),
            x: 14,
            y: 9,
            fl: 0,
            info: Info {
                name: "Marta".into(),
                says: vec!["\"Good morrow.\"".into(), "My cat, he's gone!".into()],
                day: vec![(6, 14, 9), (20, 30, 31)],
                face: 3,
                dress: [0, 0xf0e0a0ff],
                guise: "orc".into(),
                size: 66,
                portrait: "ines".into(),
                sells: vec!["bread".into(), "healpotion".into()],
            },
        });
        p.quests.push(PlanQuest {
            id: 2,
            title: "The Miller's Cat".into(),
            form: vec!["giver Marta".into(), "step go|1|2|x".into()],
            lua: String::new(),
        });
        p.quests.push(PlanQuest {
            id: 5,
            title: "Told in Lua".into(),
            form: vec![],
            lua: "if a then\n  -- # b\n\n    c()\nend\n".into(),
        });
        for (k, v) in [
            ("make town grain", "60"),
            ("market market1", "2 90 90 24 24 Far End"),
            ("road market1 town", "0.05 1"),
        ] {
            p.trade.insert(k.into(), v.into());
        }
        p
    }

    #[test]
    fn a_plan_is_written_and_read_back() {
        let p = a_plan();
        let s = p.text();
        let (q, bad) = Plan::parse(&s);
        assert!(bad.is_empty(), "{bad:?}\n{s}");
        assert_eq!(p, q);
        assert!(s.contains("*7"), "runs are shortened: {s}");
    }

    #[test]
    fn nonsense_is_left_out_and_said() {
        let (p, bad) = Plan::parse(
            "plan 1\nrow 5 5 1.2.3\nrow 99999 1 2.0.0.1.0.0.0\nrow 4 238 2.0.0.1.0.0.0*9\n\
             house 1 1 999 4 1 6 0\nfloor 1.1\nfolk npc:999 1 1 0\nart 1 2 2 0 solid x\npx zzzz\nhm\n\
             trade make town gems = 5\ntrade",
        );
        assert_eq!(bad.len(), 10, "{bad:?}");
        assert!(p.houses.is_empty() && p.folk.is_empty() && p.art.is_empty());
    }

    #[test]
    fn one_plan_over_another() {
        let base = a_plan();
        let mut top = Plan::default();
        top.tiles.insert(idx(5, 9), cell(T_SAND, O_NONE));
        top.razed.push((20, 20, 4, 3));
        top.signs.push((4, 5, String::new()));
        let all = base.with(&top);
        assert_eq!(all.tiles[&idx(5, 9)].t, T_SAND);
        assert_eq!(all.tiles[&idx(6, 9)].t, T_COBBLE);
        assert!(all.houses.is_empty() && all.signs.is_empty());
    }

    /// Every size and style of house can be put up, raised, furnished each
    /// way and pulled down again.
    #[test]
    fn houses_of_every_size_go_up_and_come_down() {
        let mut m = generate(1997);
        let (x0, y0) = (0..N)
            .map(|i| (i as i32 % W, i as i32 / W))
            .find(|&(x, y)| {
                (y..y + 20).all(|b| {
                    (x..x + 20).all(|a| {
                        inb(a, b)
                            && matches!(m.tile(a, b), T_GRASS | T_SAND)
                            && m.building_at(a, b).is_none()
                    })
                })
            })
            .expect("open ground");
        let styles = [
            0,
            1,
            2,
            3,
            WALL_ELVEN,
            WALL_DWARF,
            WALL_ROMAN,
            WALL_PAGODA,
            WALL_VTOWER,
        ];
        let mut k = 0;
        for w in 3..=12 {
            for h in 3..=10 {
                k += 1;
                let style = styles[k % styles.len()];
                let kind = (k % (R_LAST as usize + 1)) as u8;
                let r = (x0 + 1, y0 + 1, w, h);
                let b = m.plan_house(r, style, k % 4, kind);
                assert_eq!(m.building_at(r.0, r.1), Some(b));
                let doors = (0..w).filter(|x| m.obj(r.0 + x, r.1 + h - 1) == O_DOOR);
                assert!(doors.count() >= 1);
                assert!(m.plan_storey(b, true));
                m.plan_furnish(b, 1, 1 + (k % R_LAST as usize) as u8);
                let up = m.buildings[b].floors.len();
                assert_eq!(m.flights(b).len(), up, "{w}x{h}: a flight to each storey");
                assert!(m.plan_storey(b, false));
                assert_eq!(m.plan_raze(b), vec![r]);
                assert_eq!(m.building_at(r.0, r.1), None);
                assert!((0..w).all(|x| m.obj(r.0 + x, r.1 + h - 1) == O_NONE));
            }
        }
    }
}
