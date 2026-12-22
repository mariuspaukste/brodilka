//! A small Lua, for the quests written in the build studio
//! (`game/script.rs`). The game has no outside libraries, and this has what a
//! quest wants of the language: all its statements but `goto`, closures,
//! metatables, coroutines, and most of the `string`, `table` and `math`
//! libraries. There are no files, no clock and no `load`: a quest that came
//! with somebody else's plan can touch only what the game hands it.
//!
//! Nothing a script does may stop the game. Each time it is run it has so
//! many steps and so much memory, and is ended with an error when they are
//! spent; what it calls is kept on a stack of its own, not the machine's.
//! That also lets a function stop half way through (`Reply::Wait`) and go on
//! when the player has answered.
//!
//! `parse.rs` reads the text, `code.rs` makes it into code, `vm.rs` runs it,
//! `lib.rs` and `pat.rs` are its library.
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::{Rc, Weak};

mod code;
mod lib;
mod parse;
mod pat;
mod vm;

pub use vm::{Co, Out};

/// steps a script may take each time it is run, and bytes it may lay hold of
pub const FUEL: i64 = 400_000;
pub const ROOM: i64 = 8 << 20;
/// and the bytes a quest may keep between one time and the next
const KEEP: usize = 16 << 20;

pub type Tab = Rc<RefCell<Table>>;
type Cell = Rc<RefCell<Value>>;

#[derive(Clone, Default)]
pub enum Value {
    #[default]
    Nil,
    Bool(bool),
    Num(f64),
    Str(Rc<str>),
    Table(Tab),
    Func(Rc<Closure>),
    /// a function of the library, or (from `HOST` on) of the game
    Native(u16),
    Thread(Rc<vm::Thread>),
    /// `coroutine.wrap`: a thread that is called like a function
    Wrap(Rc<vm::Thread>),
    /// a local variable that a function within has hold of (never seen by
    /// a script)
    Cell(Cell),
}
/// the first of the numbers for the game's own functions
pub const HOST: u16 = 1000;

pub struct Closure {
    proto: Rc<code::Proto>,
    ups: Vec<Cell>,
}

/// An error on its way out: what was thrown, and whether `pcall` may catch
/// it (running out of steps, it may not).
#[derive(Clone)]
pub struct Oops {
    pub what: Value,
    fatal: bool,
}
impl Oops {
    pub fn new(s: impl AsRef<str>) -> Oops {
        Oops {
            what: Value::str(s.as_ref()),
            fatal: false,
        }
    }
    fn fatal(s: &str) -> Oops {
        Oops {
            what: Value::str(s),
            fatal: true,
        }
    }
    pub fn text(&self) -> String {
        match &self.what {
            Value::Table(_) => "an error (a table)".into(),
            v => v.show(),
        }
    }
}
impl<T: AsRef<str>> From<T> for Oops {
    fn from(s: T) -> Oops {
        Oops::new(s)
    }
}
pub type Res<T> = Result<T, Oops>;

/// What a function of the game answers: values, or that the script is to
/// stop here until it is resumed.
pub enum Reply {
    Vals(Vec<Value>),
    Wait(Vec<Value>),
}

/// The game, to a script: its functions, by number.
pub trait Host {
    fn call(&mut self, lua: &mut Lua, f: u16, args: Args) -> Res<Reply>;
}
/// No game at all: for the language alone.
pub struct Nobody;
impl Host for Nobody {
    fn call(&mut self, _: &mut Lua, _: u16, _: Args) -> Res<Reply> {
        Err("there is no such function".into())
    }
}

impl Value {
    pub fn str(s: &str) -> Value {
        Value::Str(Rc::from(s))
    }
    pub fn truthy(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
    }
    pub fn is_nil(&self) -> bool {
        matches!(self, Value::Nil)
    }
    pub fn callable(&self) -> bool {
        matches!(self, Value::Func(_) | Value::Native(_) | Value::Wrap(_))
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "boolean",
            Value::Num(_) => "number",
            Value::Str(_) => "string",
            Value::Table(_) => "table",
            Value::Func(_) | Value::Native(_) | Value::Wrap(_) => "function",
            Value::Thread(_) => "thread",
            Value::Cell(_) => "variable",
        }
    }
    /// As a number: a string that reads as one will do.
    pub fn num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            Value::Str(s) => parse::number(s.trim()),
            _ => None,
        }
    }
    fn ptr(&self) -> usize {
        match self {
            Value::Table(t) => Rc::as_ptr(t) as *const () as usize,
            Value::Func(f) => Rc::as_ptr(f) as *const () as usize,
            Value::Thread(t) | Value::Wrap(t) => Rc::as_ptr(t) as *const () as usize,
            Value::Cell(c) => Rc::as_ptr(c) as *const () as usize,
            Value::Native(n) => *n as usize,
            _ => 0,
        }
    }
    /// As `tostring` has it, metatables apart.
    pub fn show(&self) -> String {
        match self {
            Value::Nil => "nil".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => show_num(*n),
            Value::Str(s) => s.to_string(),
            v => format!("{}: {:06x}", v.kind(), v.ptr() & 0xff_ffff),
        }
    }
}
impl PartialEq for Value {
    fn eq(&self, o: &Value) -> bool {
        match (self, o) {
            (Value::Nil, Value::Nil) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Num(a), Value::Num(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Table(_), Value::Table(_))
            | (Value::Func(_), Value::Func(_))
            | (Value::Native(_), Value::Native(_))
            | (Value::Thread(_), Value::Thread(_))
            | (Value::Wrap(_), Value::Wrap(_)) => self.ptr() == o.ptr(),
            _ => false,
        }
    }
}

/// A number as Lua writes it: whole ones without a point.
pub fn show_num(n: f64) -> String {
    if n.is_nan() {
        "nan".into()
    } else if n.is_infinite() {
        if n > 0.0 { "inf" } else { "-inf" }.into()
    } else if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        lib::fmt_g(n, 14)
    }
}

/// What a table's entry is found by.
#[derive(Clone)]
struct Key(Value);
impl PartialEq for Key {
    fn eq(&self, o: &Key) -> bool {
        self.0 == o.0
    }
}
impl Eq for Key {}
impl Hash for Key {
    fn hash<H: Hasher>(&self, h: &mut H) {
        match &self.0 {
            Value::Num(n) => (if *n == 0.0 { 0.0f64 } else { *n }).to_bits().hash(h),
            Value::Str(s) => s.hash(h),
            Value::Bool(b) => b.hash(h),
            v => v.ptr().hash(h),
        }
    }
}

/// A table: a list from 1 on, and the rest by key, in the order it was put
/// in (so that `pairs` goes the same way each time).
#[derive(Default)]
pub struct Table {
    list: Vec<Value>,
    at: HashMap<Key, usize>,
    rest: Vec<(Value, Value)>,
    /// how many of `rest` have been taken out
    gone: usize,
    pub meta: Option<Tab>,
}
impl Table {
    pub fn get(&self, k: &Value) -> Value {
        if let Value::Num(n) = k {
            if *n >= 1.0 && *n <= self.list.len() as f64 && *n == n.trunc() {
                return self.list[*n as usize - 1].clone();
            }
        }
        if self.at.is_empty() {
            return Value::Nil;
        }
        // (a string's key is only borrowed for the looking)
        match self.at.get(&Key(k.clone())) {
            Some(&i) => self.rest[i].1.clone(),
            None => Value::Nil,
        }
    }
    pub fn gets(&self, k: &str) -> Value {
        self.get(&Value::str(k))
    }
    /// Put `v` at `k` (which is neither nil nor nan).
    pub fn set(&mut self, k: Value, v: Value) {
        if let Value::Num(n) = k {
            let len = self.list.len();
            if n >= 1.0 && n <= len as f64 && n == n.trunc() {
                let i = n as usize - 1;
                self.list[i] = v;
                while matches!(self.list.last(), Some(Value::Nil)) {
                    self.list.pop();
                }
                return;
            }
            if n == len as f64 + 1.0 && !v.is_nil() {
                self.list.push(v);
                self.take_rest(&k);
                // what was waiting past the end comes into the list
                while !self.at.is_empty() {
                    let k = Value::Num(self.list.len() as f64 + 1.0);
                    match self.take_rest(&k) {
                        Value::Nil => break,
                        v => self.list.push(v),
                    }
                }
                return;
            }
        }
        match self.at.get(&Key(k.clone())) {
            Some(&i) => {
                let was = self.rest[i].1.is_nil();
                self.gone = self.gone + v.is_nil() as usize - was as usize;
                self.rest[i].1 = v;
            }
            None if v.is_nil() => {}
            None => {
                if self.gone > 16 && self.gone * 2 > self.rest.len() {
                    self.rest.retain(|e| !e.1.is_nil());
                    self.gone = 0;
                    self.at = (self.rest.iter().enumerate())
                        .map(|(i, e)| (Key(e.0.clone()), i))
                        .collect();
                }
                self.at.insert(Key(k.clone()), self.rest.len());
                self.rest.push((k, v));
            }
        }
    }
    pub fn sets(&mut self, k: &str, v: Value) {
        self.set(Value::str(k), v);
    }
    fn take_rest(&mut self, k: &Value) -> Value {
        match self.at.get(&Key(k.clone())) {
            Some(&i) if !self.rest[i].1.is_nil() => {
                self.gone += 1;
                std::mem::take(&mut self.rest[i].1)
            }
            _ => Value::Nil,
        }
    }
    pub fn len(&self) -> usize {
        self.list.len()
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty() && self.rest.len() == self.gone
    }
    pub fn list(&self) -> &[Value] {
        &self.list
    }
    /// The entry after `k`, for `next`; None if there is no such `k`.
    fn next(&self, k: &Value) -> Option<Option<(Value, Value)>> {
        let n = self.list.len();
        let mut i = match k {
            Value::Nil => 0,
            Value::Num(x) if *x >= 1.0 && *x <= n as f64 && *x == x.trunc() => *x as usize,
            k => match self.at.get(&Key(k.clone())) {
                Some(&i) => n + i + 1,
                // (the last of a list, taken out as it was walked over)
                None if matches!(k, Value::Num(x) if *x == n as f64 + 1.0) => n,
                None => return None,
            },
        };
        while i < n + self.rest.len() {
            let (k, v) = if i < n {
                (Value::Num(i as f64 + 1.0), &self.list[i])
            } else {
                (self.rest[i - n].0.clone(), &self.rest[i - n].1)
            };
            if !v.is_nil() {
                return Some(Some((k, v.clone())));
            }
            i += 1;
        }
        Some(None)
    }
    pub fn pairs(&self) -> Vec<(Value, Value)> {
        let mut v = vec![];
        let mut k = Value::Nil;
        while let Some(Some((a, b))) = self.next(&k) {
            k = a.clone();
            v.push((a, b));
        }
        v
    }
}

/// What a function was called with; asking for one of the wrong kind says
/// so as Lua does.
pub struct Args(pub Vec<Value>);
impl Args {
    pub fn get(&self, i: usize) -> Value {
        self.0.get(i).cloned().unwrap_or_default()
    }
    pub fn has(&self, i: usize) -> bool {
        self.0.get(i).is_some_and(|v| !v.is_nil())
    }
    fn wrong<T>(&self, i: usize, want: &str) -> Res<T> {
        let got = self.0.get(i).map_or("nothing", |v| v.kind());
        Err(format!("argument {} should be a {want}, not {got}", i + 1).into())
    }
    pub fn num(&self, i: usize) -> Res<f64> {
        match self.0.get(i).and_then(|v| v.num()) {
            Some(n) => Ok(n),
            None => self.wrong(i, "number"),
        }
    }
    pub fn int(&self, i: usize) -> Res<i64> {
        let n = self.num(i)?;
        if n.is_nan() || n.abs() > 9e15 {
            return Err(format!("argument {} is not a whole number", i + 1).into());
        }
        Ok(n.floor() as i64)
    }
    pub fn int_or(&self, i: usize, d: i64) -> Res<i64> {
        if self.has(i) {
            self.int(i)
        } else {
            Ok(d)
        }
    }
    pub fn text(&self, i: usize) -> Res<Rc<str>> {
        match self.0.get(i) {
            Some(Value::Str(s)) => Ok(s.clone()),
            Some(Value::Num(n)) => Ok(Rc::from(show_num(*n))),
            _ => self.wrong(i, "string"),
        }
    }
    pub fn table(&self, i: usize) -> Res<Tab> {
        match self.0.get(i) {
            Some(Value::Table(t)) => Ok(t.clone()),
            _ => self.wrong(i, "table"),
        }
    }
    pub fn func(&self, i: usize) -> Res<Value> {
        match self.0.get(i) {
            Some(v) if v.callable() => Ok(v.clone()),
            _ => self.wrong(i, "function"),
        }
    }
}

/// One script's world: its globals and what it is running.
pub struct Lua {
    pub globals: Tab,
    strings: Tab,
    /// the thread running, and those that wait for it
    th: Co,
    waiting: Vec<vm::Waiting>,
    fence: usize,
    nested: usize,
    fuel: i64,
    room: i64,
    /// every table and shared variable there is, to find those that only
    /// hold on to one another
    tabs: Vec<Weak<RefCell<Table>>>,
    cells: Vec<Weak<RefCell<Value>>>,
    sweep: usize,
    seed: u64,
    /// what `pcall` calls the library's functions by
    by: Value,
}

impl Lua {
    pub fn new(seed: u64) -> Lua {
        let mut l = Lua {
            globals: Tab::default(),
            strings: Tab::default(),
            th: Co::default(),
            waiting: vec![],
            fence: 0,
            nested: 0,
            fuel: FUEL,
            room: ROOM,
            tabs: vec![],
            cells: vec![],
            sweep: 4000,
            seed: seed | 1,
            by: Value::Nil,
        };
        l.tabs.push(Rc::downgrade(&l.globals));
        l.tabs.push(Rc::downgrade(&l.strings));
        l.open();
        l
    }

    pub fn table(&mut self) -> Tab {
        let t = Tab::default();
        self.tabs.push(Rc::downgrade(&t));
        self.room -= 160;
        t
    }
    pub fn list(&mut self, v: Vec<Value>) -> Value {
        let t = self.table();
        self.room -= 24 * v.len() as i64;
        for (i, v) in v.into_iter().enumerate() {
            t.borrow_mut().set(Value::Num(i as f64 + 1.0), v);
        }
        Value::Table(t)
    }
    fn cell(&mut self, v: Value) -> Value {
        let c = Rc::new(RefCell::new(v));
        self.cells.push(Rc::downgrade(&c));
        self.room -= 60;
        Value::Cell(c)
    }
    /// A string made by a script counts against its room.
    fn string(&mut self, s: &str) -> Value {
        self.spend(s.len());
        Value::str(s)
    }
    fn spend(&mut self, bytes: usize) {
        self.room -= bytes as i64 + 32;
        self.fuel -= bytes as i64 / 32;
    }

    /// Read a script: a function to run, or what is wrong with it.
    pub fn load(&mut self, text: &str) -> Result<Value, String> {
        let f = parse::parse(text)?;
        Ok(Value::Func(Rc::new(Closure {
            proto: code::compile(&f),
            ups: vec![],
        })))
    }

    /// The names a script uses that nobody has given a value: words
    /// misspelt, most likely. A line of text each.
    pub fn unknown(&self, f: &Value) -> Vec<String> {
        let Value::Func(f) = f else {
            return vec![];
        };
        let (mut used, mut set) = (vec![], vec![]);
        f.proto.names(&mut used, &mut set);
        let g = self.globals.borrow();
        used.retain(|(n, _)| !set.contains(n) && g.gets(n).is_nil());
        used.sort_by_key(|u| u.1);
        let mut told: Vec<Rc<str>> = vec![];
        let mut out = vec![];
        for (n, line) in used {
            if !told.contains(&n) {
                out.push(format!("line {line}: there is nothing called '{n}'"));
                told.push(n);
            }
        }
        out
    }

    /// Let go of what nothing can reach any more. To be called when no
    /// script is running: what may still be wanted is in the globals, the
    /// threads that wait and the values given. False if it keeps too much.
    pub fn tidy(&mut self, threads: &[&Co], vals: &[Value]) -> bool {
        if self.tabs.len() + self.cells.len() < self.sweep {
            return true;
        }
        let kept = self.collect(threads, vals, true);
        self.sweep = 4000.max((self.tabs.len() + self.cells.len()) * 2);
        kept < KEEP
    }

    fn collect(&mut self, threads: &[&Co], vals: &[Value], keep: bool) -> usize {
        let mut seen = std::collections::HashSet::new();
        let mut todo: Vec<Value> = vec![];
        let mut kept = 0;
        if keep {
            todo.push(Value::Table(self.globals.clone()));
            todo.push(Value::Table(self.strings.clone()));
            todo.extend(vals.iter().cloned());
            for t in threads {
                t.values(&mut todo);
            }
        }
        while let Some(v) = todo.pop() {
            if let Value::Str(s) = &v {
                kept += s.len();
                continue;
            }
            let p = v.ptr();
            if p < HOST as usize * 8 || !seen.insert(p) {
                continue;
            }
            match &v {
                Value::Table(t) => {
                    let t = t.borrow();
                    kept += 160 + t.list.len() * 24 + t.rest.len() * 100;
                    todo.extend(t.list.iter().cloned());
                    for (k, v) in &t.rest {
                        todo.push(k.clone());
                        todo.push(v.clone());
                    }
                    todo.extend(t.meta.clone().map(Value::Table));
                }
                Value::Func(f) => todo.extend(f.ups.iter().cloned().map(Value::Cell)),
                Value::Cell(c) => {
                    kept += 60;
                    todo.push(c.borrow().clone());
                }
                Value::Thread(t) | Value::Wrap(t) => t.values(&mut todo),
                _ => {}
            }
        }
        // (what is thrown out is held until all the clearing is done)
        let mut out = vec![];
        self.tabs.retain(|w| {
            let Some(t) = w.upgrade() else {
                return false;
            };
            let live = seen.contains(&(Rc::as_ptr(&t) as *const () as usize));
            if !live {
                out.push(std::mem::take(&mut *t.borrow_mut()));
            }
            live
        });
        let mut cells = vec![];
        self.cells.retain(|w| {
            let Some(c) = w.upgrade() else {
                return false;
            };
            let live = seen.contains(&(Rc::as_ptr(&c) as *const () as usize));
            if !live {
                cells.push(c.replace(Value::Nil));
            }
            live
        });
        kept
    }
}
impl Drop for Lua {
    fn drop(&mut self) {
        self.collect(&[], &[], false);
    }
}

#[cfg(test)]
mod tests;
