//! Running the code. A call of one script function from another is a frame
//! on a list, so a thread can be put by at any depth and taken up again.
use super::code::Op;
use super::parse::{Bin, Un};
use super::*;

struct Frame {
    f: Rc<Closure>,
    pc: usize,
    /// where its locals begin; the function itself lies just under
    base: usize,
    dots: Vec<Value>,
    want: i32,
    /// called by `pcall`: an error comes no further
    guard: bool,
}

/// A thread of the script: its stack, and the functions it is in.
#[derive(Default)]
pub struct Co {
    stack: Vec<Value>,
    frames: Vec<Frame>,
    /// how many values the last call that gave all it had, gave
    many: usize,
    /// stopped in a call that is to give so many
    halt: Option<i32>,
}
impl Co {
    pub(super) fn values(&self, out: &mut Vec<Value>) {
        out.extend(self.stack.iter().cloned());
        for f in &self.frames {
            out.push(Value::Func(f.f.clone()));
            out.extend(f.dots.iter().cloned());
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Asleep,
    Running,
    Dead,
}
/// A script's own coroutine.
pub struct Thread {
    co: RefCell<Co>,
    state: std::cell::Cell<State>,
}
impl Thread {
    pub(super) fn values(&self, out: &mut Vec<Value>) {
        if let Ok(c) = self.co.try_borrow() {
            c.values(out);
        }
    }
}
/// A thread that waits for the one it has woken.
pub struct Waiting {
    co: Co,
    of: Rc<Thread>,
    want: i32,
    wrap: bool,
}

/// How a run ended: with what it returned, or stopped by the game.
pub enum Out {
    Done(Vec<Value>),
    Wait(Vec<Value>),
}

/// the library's functions that the machine itself sees to
pub const PCALL: u16 = 0;
pub const RESUME: u16 = 1;
pub const YIELD: u16 = 2;

const DEEP: usize = 180;
const NESTED: usize = 24;

fn no(what: &str, v: &Value) -> Oops {
    Oops::new(format!("{what} {}", a_kind(v)))
}
fn a_kind(v: &Value) -> String {
    match v {
        Value::Nil => "nothing (nil)".into(),
        v => format!("a {}", v.kind()),
    }
}

impl Lua {
    /// Begin a function, to be run with `resume`.
    pub fn start(&self, f: Value) -> Co {
        Co {
            stack: vec![f],
            ..Co::default()
        }
    }

    /// Run a thread, from its start or from where it stopped, till it ends
    /// or stops again.
    pub fn resume(
        &mut self,
        host: &mut dyn Host,
        co: &mut Co,
        vals: Vec<Value>,
    ) -> Result<Out, String> {
        (self.fuel, self.room) = (FUEL, ROOM);
        debug_assert!(self.waiting.is_empty());
        std::mem::swap(&mut self.th, co);
        let r = self.go(host, vals);
        std::mem::swap(&mut self.th, co);
        if let Err(e) = r {
            // what was waiting when it failed will wait no more
            self.waiting.clear();
            (self.fence, self.nested) = (0, 0);
            *co = Co::default();
            return Err(e.text());
        }
        r.map_err(|e| e.text())
    }
    fn go(&mut self, host: &mut dyn Host, vals: Vec<Value>) -> Res<Out> {
        match self.th.halt.take() {
            Some(want) => self.give(vals, want),
            None => {
                let n = vals.len();
                self.th.stack.extend(vals);
                self.call(host, 0, n, -1)?;
            }
        }
        if let Some(v) = self.run(host, 0, 0)? {
            return Ok(Out::Wait(v));
        }
        Ok(Out::Done(std::mem::take(&mut self.th.stack)))
    }

    /// Call a function from within one of the library's or the game's, and
    /// have its answer. (It cannot stop half way.)
    pub fn ask(&mut self, host: &mut dyn Host, f: Value, args: Vec<Value>) -> Res<Vec<Value>> {
        if self.nested >= NESTED {
            return Err("too many calls within calls".into());
        }
        let (at, floor, n) = (self.th.stack.len(), self.th.frames.len(), args.len());
        let up = self.waiting.len();
        let fence = std::mem::replace(&mut self.fence, up);
        self.nested += 1;
        self.th.stack.push(f);
        self.th.stack.extend(args);
        let r = self.call(host, at, n, -1);
        let r = r.and_then(|_| self.run(host, floor, up));
        self.nested -= 1;
        self.fence = fence;
        r?;
        Ok(self.th.stack.split_off(at))
    }

    fn pop(&mut self) -> Value {
        self.th.stack.pop().unwrap_or_default()
    }
    fn push(&mut self, v: Value) {
        self.th.stack.push(v);
    }
    /// The results of a call, as many as are wanted.
    fn give(&mut self, mut v: Vec<Value>, want: i32) {
        if want < 0 {
            self.th.many = v.len();
        } else {
            v.resize(want as usize, Value::Nil);
        }
        self.th.stack.append(&mut v);
    }

    /// Call what lies at `at` on the stack with the `n` values over it.
    fn call(&mut self, host: &mut dyn Host, at: usize, n: usize, want: i32) -> Res<()> {
        let f = self.th.stack[at].clone();
        match f {
            Value::Func(f) => {
                if self.th.frames.len() >= DEEP {
                    return Err(
                        "too many calls within calls (does it call itself for ever?)".into(),
                    );
                }
                let base = at + 1;
                let mut dots = vec![];
                if n > f.proto.params {
                    let more = self.th.stack.split_off(base + f.proto.params);
                    if f.proto.dots {
                        dots = more;
                    }
                }
                self.th.stack.resize(base + f.proto.params, Value::Nil);
                self.th.frames.push(Frame {
                    f,
                    pc: 0,
                    base,
                    dots,
                    want,
                    guard: false,
                });
            }
            Value::Native(PCALL) => {
                self.th.stack.remove(at);
                if n == 0 {
                    return Err("argument 1 should be a function, not nothing".into());
                }
                // (one of the library's goes through a function of the
                // script's own kind, so there is a frame to come back to)
                let n = if matches!(self.th.stack[at], Value::Func(_)) {
                    n - 1
                } else {
                    let by = self.by.clone();
                    self.th.stack.insert(at, by);
                    n
                };
                self.call(host, at, n, want)?;
                self.th.frames.last_mut().unwrap().guard = true;
            }
            Value::Native(RESUME) => {
                let mut a = self.th.stack.split_off(at + 1);
                self.th.stack.pop();
                if a.is_empty() || !matches!(a[0], Value::Thread(_)) {
                    return Err("argument 1 should be a coroutine".into());
                }
                let Value::Thread(t) = a.remove(0) else {
                    unreachable!()
                };
                self.wake(host, t, a, want, false)?;
            }
            Value::Wrap(t) => {
                let a = self.th.stack.split_off(at + 1);
                self.th.stack.pop();
                self.wake(host, t, a, want, true)?;
            }
            Value::Native(YIELD) => {
                let mut a = self.th.stack.split_off(at + 1);
                self.th.stack.pop();
                if self.waiting.len() <= self.fence {
                    return Err("this cannot yield here: it is not in a coroutine".into());
                }
                let w = self.waiting.pop().unwrap();
                self.th.halt = Some(want);
                let me = std::mem::replace(&mut self.th, w.co);
                w.of.co.replace(me);
                w.of.state.set(State::Asleep);
                if !w.wrap {
                    a.insert(0, Value::Bool(true));
                }
                self.give(a, w.want);
            }
            Value::Native(k) => {
                let a = Args(self.th.stack.split_off(at + 1));
                self.th.stack.pop();
                self.fuel -= 4;
                if k < HOST {
                    let v = lib::call(self, host, k, a)?;
                    self.give(v, want);
                } else {
                    match host.call(self, k, a)? {
                        Reply::Vals(v) => self.give(v, want),
                        Reply::Wait(v) => {
                            if !self.waiting.is_empty() || self.nested > 0 {
                                return Err("the player cannot be waited for here".into());
                            }
                            self.th.halt = Some(want);
                            // (`run` sees it is stopped, and takes these)
                            let t = Tab::default();
                            t.borrow_mut().list = v;
                            self.th.stack.push(Value::Table(t));
                        }
                    }
                }
            }
            v => {
                let m = self.meta(&v, "__call");
                if m.is_nil() {
                    return Err(no("this calls", &v));
                }
                self.th.stack.insert(at, m);
                return self.call(host, at, n + 1, want);
            }
        }
        Ok(())
    }

    /// Go on with coroutine `t`; the one running waits.
    fn wake(
        &mut self,
        host: &mut dyn Host,
        t: Rc<Thread>,
        a: Vec<Value>,
        want: i32,
        wrap: bool,
    ) -> Res<()> {
        if t.state.get() != State::Asleep || self.waiting.len() > 40 {
            let e = match t.state.get() {
                State::Dead => "that coroutine is over",
                _ => "that coroutine is running",
            };
            if wrap {
                return Err(e.into());
            }
            self.give(vec![Value::Bool(false), Value::str(e)], want);
            return Ok(());
        }
        t.state.set(State::Running);
        let co = std::mem::replace(&mut self.th, t.co.take());
        self.waiting.push(Waiting {
            co,
            of: t,
            want,
            wrap,
        });
        match self.th.halt.take() {
            Some(w) => {
                self.give(a, w);
                Ok(())
            }
            None => {
                let n = a.len();
                self.th.stack.extend(a);
                self.call(host, 0, n, -1)
            }
        }
    }
    /// The thread running has come to its end: back to the one that waits.
    fn over(&mut self, r: Result<Vec<Value>, Value>) -> Res<()> {
        let w = self.waiting.pop().unwrap();
        w.of.state.set(State::Dead);
        self.th = w.co;
        match r {
            Ok(mut v) => {
                if !w.wrap {
                    v.insert(0, Value::Bool(true));
                }
                self.give(v, w.want);
            }
            Err(what) if w.wrap => return Err(Oops { what, fatal: false }),
            Err(what) => self.give(vec![Value::Bool(false), what], w.want),
        }
        Ok(())
    }

    /// Run till there are `floor` frames left of the thread that was
    /// running when `up` waited. Some: the game has stopped it.
    fn run(&mut self, host: &mut dyn Host, floor: usize, up: usize) -> Res<Option<Vec<Value>>> {
        loop {
            if self.waiting.len() == up {
                if up == 0 && self.th.halt.is_some() {
                    let Some(Value::Table(t)) = self.th.stack.pop() else {
                        return Err(Oops::fatal("lost its place"));
                    };
                    return Ok(Some(std::mem::take(&mut t.borrow_mut().list)));
                }
                if self.th.frames.len() <= floor {
                    return Ok(None);
                }
            }
            let r = if self.th.frames.is_empty() {
                let v = std::mem::take(&mut self.th.stack);
                self.over(Ok(v))
            } else {
                self.steps(host)
            };
            if let Err(e) = r {
                self.catch(e, floor, up)?;
            }
        }
    }

    /// An error: to the nearest `pcall`, or out of the coroutine it was in.
    fn catch(&mut self, mut e: Oops, floor: usize, up: usize) -> Res<()> {
        loop {
            let mine = self.waiting.len() == up;
            let low = if mine { floor } else { 0 };
            let fr = &mut self.th.frames;
            let g = (low..fr.len()).rev().find(|&k| fr[k].guard);
            if let (Some(k), false) = (g, e.fatal) {
                let (at, want) = (fr[k].base - 1, fr[k].want);
                fr.truncate(k);
                self.th.stack.truncate(at);
                self.give(vec![Value::Bool(false), e.what], want);
                return Ok(());
            }
            if mine {
                return Err(e);
            }
            if e.fatal {
                let w = self.waiting.pop().unwrap();
                w.of.state.set(State::Dead);
                self.th = w.co;
                continue;
            }
            match self.over(Err(e.what)) {
                Ok(()) => return Ok(()),
                Err(o) => e = o,
            }
        }
    }

    /// Go on in the function that is running till it calls or returns.
    fn steps(&mut self, host: &mut dyn Host) -> Res<()> {
        let fr = self.th.frames.last().unwrap();
        let (f, base, mut pc) = (fr.f.clone(), fr.base, fr.pc);
        let p = &*f.proto;
        // whatever goes wrong is told with its line
        macro_rules! hm {
            ($e:expr) => {
                match $e {
                    Ok(v) => v,
                    Err(mut e) => {
                        if let Value::Str(s) = &e.what {
                            if !s.starts_with("line ") && p.lines[pc - 1] > 0 {
                                e.what = Value::str(&format!("line {}: {s}", p.lines[pc - 1]));
                            }
                        }
                        return Err(e);
                    }
                }
            };
        }
        loop {
            let op = p.code[pc];
            pc += 1;
            self.fuel -= 1;
            if self.fuel < 0 || self.room < 0 {
                hm!(Err(Oops::fatal(if self.fuel < 0 {
                    "it ran too long (a loop without an end?)"
                } else {
                    "it used too much memory"
                })))
            }
            match op {
                Op::Const(k) => self.push(p.consts[k as usize].clone()),
                Op::Nil => self.push(Value::Nil),
                Op::True => self.push(Value::Bool(true)),
                Op::False => self.push(Value::Bool(false)),
                Op::Local(k) => {
                    let v = self.th.stack[base + k as usize].clone();
                    self.push(v);
                }
                Op::Held(k) => {
                    let v = match &self.th.stack[base + k as usize] {
                        Value::Cell(c) => c.borrow().clone(),
                        _ => Value::Nil,
                    };
                    self.push(v);
                }
                Op::SetLocal(k) => {
                    let v = self.pop();
                    self.th.stack[base + k as usize] = v;
                }
                Op::SetHeld(k) => {
                    let v = self.pop();
                    if let Value::Cell(c) = &self.th.stack[base + k as usize] {
                        c.replace(v);
                    }
                }
                Op::Hold(k) => {
                    let v = std::mem::take(&mut self.th.stack[base + k as usize]);
                    let c = self.cell(v);
                    self.th.stack[base + k as usize] = c;
                }
                Op::Up(k) => {
                    let v = f.ups[k as usize].borrow().clone();
                    self.push(v);
                }
                Op::SetUp(k) => {
                    let v = self.pop();
                    f.ups[k as usize].replace(v);
                }
                Op::Global(k) => {
                    let v = self.globals.borrow().get(&p.consts[k as usize]);
                    self.push(v);
                }
                Op::SetGlobal(k) => {
                    let v = self.pop();
                    self.room -= 60;
                    self.globals
                        .borrow_mut()
                        .set(p.consts[k as usize].clone(), v);
                }
                Op::Index => {
                    let k = self.pop();
                    let o = self.pop();
                    let v = hm!(self.index(host, &o, &k));
                    self.push(v);
                }
                Op::Field(k) => {
                    let o = self.pop();
                    let v = match self.index(host, &o, &p.consts[k as usize]) {
                        Err(_) if o.is_nil() => hm!(Err(self.nameless(p, pc))),
                        r => hm!(r),
                    };
                    self.push(v);
                }
                Op::SetIndex => {
                    let v = self.pop();
                    let k = self.pop();
                    let o = self.pop();
                    hm!(self.set_index(host, &o, k, v));
                }
                Op::SetAt(d) => {
                    let v = self.pop();
                    let at = self.th.stack.len() - d as usize;
                    let (o, k) = (self.th.stack[at].clone(), self.th.stack[at + 1].clone());
                    hm!(self.set_index(host, &o, k, v));
                }
                Op::Method(k) => {
                    let o = self.pop();
                    let name = &p.consts[k as usize];
                    let v = match self.index(host, &o, name) {
                        Err(_) if o.is_nil() => hm!(Err(self.nameless(p, pc))),
                        r => hm!(r),
                    };
                    if v.is_nil() {
                        hm!(Err(Oops::new(format!(
                            "there is no ':{}' of {}",
                            name.show(),
                            a_kind(&o)
                        ))))
                    }
                    self.push(v);
                    self.push(o);
                }
                Op::Table => {
                    let t = self.table();
                    self.push(Value::Table(t));
                }
                Op::Put(k) => {
                    let v = self.pop();
                    self.room -= 100;
                    if let Some(Value::Table(t)) = self.th.stack.last() {
                        t.borrow_mut().set(p.consts[k as usize].clone(), v);
                    }
                }
                Op::PutAt => {
                    let v = self.pop();
                    let k = self.pop();
                    let o = self.th.stack.last().cloned().unwrap_or_default();
                    hm!(self.set_index(host, &o, k, v));
                }
                Op::List(n, from, many) => {
                    let n = n as usize + if many { self.th.many } else { 0 };
                    let v = self.th.stack.split_off(self.th.stack.len() - n);
                    self.room -= 24 * n as i64;
                    if let Some(Value::Table(t)) = self.th.stack.last() {
                        let mut t = t.borrow_mut();
                        for (i, v) in v.into_iter().enumerate() {
                            t.set(Value::Num((from as usize + i) as f64), v);
                        }
                    }
                }
                Op::Closure(k) => {
                    let proto = p.protos[k as usize].clone();
                    let mut ups = vec![];
                    for &(local, k) in &proto.ups {
                        ups.push(if local {
                            match &self.th.stack[base + k as usize] {
                                Value::Cell(c) => c.clone(),
                                _ => Cell::default(),
                            }
                        } else {
                            f.ups[k as usize].clone()
                        });
                    }
                    self.room -= 80;
                    self.push(Value::Func(Rc::new(Closure { proto, ups })));
                }
                Op::Call(n, many, want) => {
                    let n = n as usize + if many { self.th.many } else { 0 };
                    let at = self.th.stack.len() - n - 1;
                    let deep = self.th.frames.len();
                    let threads = self.waiting.len();
                    self.th.frames[deep - 1].pc = pc;
                    if self.th.stack[at].is_nil() {
                        hm!(Err(self.nameless_call(p, pc)))
                    }
                    hm!(self.call(host, at, n, want));
                    if self.th.frames.len() != deep
                        || self.waiting.len() != threads
                        || self.th.halt.is_some()
                    {
                        return Ok(());
                    }
                }
                Op::Dots(want) => {
                    let v = self.th.frames.last().unwrap().dots.clone();
                    self.give(v, want);
                }
                Op::Return(n, many) => {
                    let n = n as usize + if many { self.th.many } else { 0 };
                    let mut v = self.th.stack.split_off(self.th.stack.len() - n);
                    let fr = self.th.frames.pop().unwrap();
                    self.th.stack.truncate(fr.base - 1);
                    if fr.guard {
                        v.insert(0, Value::Bool(true));
                    }
                    self.give(v, fr.want);
                    return Ok(());
                }
                Op::Pop(n) => {
                    let n = self.th.stack.len() - n as usize;
                    self.th.stack.truncate(n);
                }
                Op::Bin(op) => {
                    let b = self.pop();
                    let a = self.pop();
                    let v = hm!(self.bin(host, op, a, b));
                    self.push(v);
                }
                Op::Un(op) => {
                    let a = self.pop();
                    let v = hm!(self.un(host, op, a));
                    self.push(v);
                }
                Op::Jump(t) => pc = t as usize,
                Op::Unless(t) => {
                    if !self.pop().truthy() {
                        pc = t as usize;
                    }
                }
                Op::And(t) | Op::Or(t) => {
                    let y = self.th.stack.last().is_some_and(|v| v.truthy());
                    if y == matches!(op, Op::Or(_)) {
                        pc = t as usize;
                    } else {
                        self.pop();
                    }
                }
                Op::ForPrep(at, t) => {
                    let at = base + at as usize;
                    let mut n = [0.0; 3];
                    for (k, n) in n.iter_mut().enumerate() {
                        let v = &self.th.stack[at + k];
                        match v.num() {
                            Some(x) => *n = x,
                            None => {
                                let e = no("a 'for' counts with numbers, not", v);
                                hm!(Err(e))
                            }
                        }
                    }
                    if n[2] == 0.0 {
                        hm!(Err(Oops::new("a 'for' that goes by 0 never ends")))
                    }
                    for (k, n) in n.iter().enumerate() {
                        self.th.stack[at + k] = Value::Num(*n);
                    }
                    if !(if n[2] > 0.0 {
                        n[0] <= n[1]
                    } else {
                        n[0] >= n[1]
                    }) {
                        pc = t as usize;
                    }
                }
                Op::ForNext(at, t) => {
                    let at = base + at as usize;
                    let n = |k: usize| self.th.stack[at + k].num().unwrap_or(0.0);
                    let (x, to, by) = (n(0) + n(2), n(1), n(2));
                    self.th.stack[at] = Value::Num(x);
                    if !(if by > 0.0 { x <= to } else { x >= to }) {
                        pc = t as usize;
                    }
                }
                Op::ForCall(at, n) => {
                    let at = base + at as usize;
                    let top = self.th.stack.len();
                    for k in 0..3 {
                        let v = self.th.stack[at + k].clone();
                        self.push(v);
                    }
                    if !self.th.stack[top].callable()
                        && self.meta(&self.th.stack[top], "__call").is_nil()
                    {
                        let what = a_kind(&self.th.stack[top]);
                        hm!(Err(Oops::new(format!(
                            "'for ... in' goes through pairs(t) or ipairs(t), not {what}"
                        ))))
                    }
                    let (deep, threads) = (self.th.frames.len(), self.waiting.len());
                    self.th.frames[deep - 1].pc = pc;
                    hm!(self.call(host, top, 2, n as i32));
                    if self.th.frames.len() != deep
                        || self.waiting.len() != threads
                        || self.th.halt.is_some()
                    {
                        return Ok(());
                    }
                }
                Op::ForTest(at, n, t) => {
                    let at = base + at as usize;
                    let v = self.th.stack[at + 3].clone();
                    if v.is_nil() {
                        let top = self.th.stack.len() - n as usize;
                        self.th.stack.truncate(top);
                        pc = t as usize;
                    } else {
                        self.th.stack[at + 2] = v;
                    }
                }
            }
        }
    }

    /// What was nil, by name if it can be told.
    fn nameless(&self, p: &code::Proto, pc: usize) -> Oops {
        let what = match p.code.get(pc.wrapping_sub(2)) {
            Some(Op::Global(k) | Op::Field(k)) => format!("'{}'", p.consts[*k as usize].show()),
            _ => "this".into(),
        };
        let of = match p.code[pc - 1] {
            Op::Field(k) => format!(".{}", p.consts[k as usize].show()),
            Op::Method(k) => format!(":{}", p.consts[k as usize].show()),
            _ => String::new(),
        };
        Oops::new(format!("{what} is nil, so it has no '{of}'"))
    }
    fn nameless_call(&self, p: &code::Proto, pc: usize) -> Oops {
        // back over the arguments, to where the function was found
        let line = p.lines[pc - 1];
        let name = (0..pc - 1)
            .rev()
            .take_while(|&k| p.lines[k] == line)
            .filter_map(|k| match p.code[k] {
                Op::Global(c) => Some(p.consts[c as usize].show()),
                _ => None,
            })
            .find(|n| self.globals.borrow().gets(n).is_nil());
        Oops::new(match name {
            Some(n) => format!("there is no function '{n}'"),
            None => "what is called here is nil, not a function".into(),
        })
    }

    // ------------------------------------------------------------ values

    pub(super) fn meta(&self, v: &Value, ev: &str) -> Value {
        let m = match v {
            Value::Table(t) => t.borrow().meta.clone(),
            _ => None,
        };
        m.map_or(Value::Nil, |m| m.borrow().gets(ev))
    }

    pub fn index(&mut self, host: &mut dyn Host, o: &Value, k: &Value) -> Res<Value> {
        let mut o = o.clone();
        for _ in 0..20 {
            let m = match &o {
                Value::Table(t) => {
                    let v = t.borrow().get(k);
                    if !v.is_nil() || t.borrow().meta.is_none() {
                        return Ok(v);
                    }
                    self.meta(&o, "__index")
                }
                Value::Str(_) => return Ok(self.strings.borrow().get(k)),
                v => {
                    return Err(Oops::new(format!(
                        "looked for '{}' in {}",
                        k.show(),
                        a_kind(v)
                    )))
                }
            };
            if m.is_nil() {
                return Ok(Value::Nil);
            }
            if m.callable() {
                let v = self.ask(host, m, vec![o, k.clone()])?;
                return Ok(v.into_iter().next().unwrap_or_default());
            }
            o = m;
        }
        Err("an __index that leads to itself".into())
    }

    fn set_index(&mut self, host: &mut dyn Host, o: &Value, k: Value, v: Value) -> Res<()> {
        let mut o = o.clone();
        for _ in 0..20 {
            let Value::Table(t) = &o else {
                return Err(Oops::new(format!(
                    "tried to put '{}' in {}",
                    k.show(),
                    a_kind(&o)
                )));
            };
            let plain = t.borrow().meta.is_none() || !t.borrow().get(&k).is_nil();
            let m = if plain {
                Value::Nil
            } else {
                self.meta(&o, "__newindex")
            };
            if m.is_nil() {
                match &k {
                    Value::Nil => return Err("a table's key cannot be nil".into()),
                    Value::Num(n) if n.is_nan() => return Err("a table's key cannot be nan".into()),
                    _ => {}
                }
                self.room -= 100;
                t.borrow_mut().set(k, v);
                return Ok(());
            }
            if m.callable() {
                self.ask(host, m, vec![o.clone(), k, v])?;
                return Ok(());
            }
            o = m;
        }
        Err("a __newindex that leads to itself".into())
    }

    fn meta2(&mut self, host: &mut dyn Host, ev: &str, a: &Value, b: &Value) -> Res<Option<Value>> {
        let mut m = self.meta(a, ev);
        if m.is_nil() {
            m = self.meta(b, ev);
        }
        if m.is_nil() {
            return Ok(None);
        }
        let v = self.ask(host, m, vec![a.clone(), b.clone()])?;
        Ok(Some(v.into_iter().next().unwrap_or_default()))
    }

    fn bin(&mut self, host: &mut dyn Host, op: Bin, a: Value, b: Value) -> Res<Value> {
        let ev = match op {
            Bin::Eq | Bin::Ne => {
                let mut y = a == b;
                if !y && matches!((&a, &b), (Value::Table(_), Value::Table(_))) {
                    y = self
                        .meta2(host, "__eq", &a, &b)?
                        .is_some_and(|v| v.truthy());
                }
                return Ok(Value::Bool(y == (op == Bin::Eq)));
            }
            Bin::Lt => return self.less(host, &a, &b, false),
            Bin::Le => return self.less(host, &a, &b, true),
            Bin::Gt => return self.less(host, &b, &a, false),
            Bin::Ge => return self.less(host, &b, &a, true),
            Bin::Concat => {
                let part = |v: &Value| match v {
                    Value::Str(s) => Some(s.to_string()),
                    Value::Num(n) => Some(show_num(*n)),
                    _ => None,
                };
                if let (Some(x), Some(y)) = (part(&a), part(&b)) {
                    if x.len() + y.len() > 1 << 20 {
                        return Err("that string is too long".into());
                    }
                    return Ok(self.string(&(x + &y)));
                }
                if let Some(v) = self.meta2(host, "__concat", &a, &b)? {
                    return Ok(v);
                }
                return Err(no(
                    "'..' cannot join",
                    if part(&a).is_none() { &a } else { &b },
                ));
            }
            _ => {
                if let (Some(x), Some(y)) = (a.num(), b.num()) {
                    return Ok(Value::Num(match op {
                        Bin::Add => x + y,
                        Bin::Sub => x - y,
                        Bin::Mul => x * y,
                        Bin::Div => x / y,
                        Bin::Idiv => (x / y).floor(),
                        Bin::Mod => {
                            let r = x % y;
                            if r != 0.0 && (r < 0.0) != (y < 0.0) {
                                r + y
                            } else {
                                r
                            }
                        }
                        _ => x.powf(y),
                    }));
                }
                match op {
                    Bin::Add => "__add",
                    Bin::Sub => "__sub",
                    Bin::Mul => "__mul",
                    Bin::Div => "__div",
                    Bin::Idiv => "__idiv",
                    Bin::Mod => "__mod",
                    _ => "__pow",
                }
            }
        };
        if let Some(v) = self.meta2(host, ev, &a, &b)? {
            return Ok(v);
        }
        Err(no(
            "cannot reckon with",
            if a.num().is_none() { &a } else { &b },
        ))
    }

    pub(super) fn less(
        &mut self,
        host: &mut dyn Host,
        a: &Value,
        b: &Value,
        or_same: bool,
    ) -> Res<Value> {
        let y = match (a, b) {
            (Value::Num(x), Value::Num(y)) => {
                if or_same {
                    x <= y
                } else {
                    x < y
                }
            }
            (Value::Str(x), Value::Str(y)) => {
                if or_same {
                    x <= y
                } else {
                    x < y
                }
            }
            _ => {
                let ev = if or_same { "__le" } else { "__lt" };
                match self.meta2(host, ev, a, b)? {
                    Some(v) => v.truthy(),
                    None => {
                        return Err(Oops::new(format!(
                            "cannot tell the greater of {} and {}",
                            a_kind(a),
                            a_kind(b)
                        )))
                    }
                }
            }
        };
        Ok(Value::Bool(y))
    }

    fn un(&mut self, host: &mut dyn Host, op: Un, a: Value) -> Res<Value> {
        match op {
            Un::Not => Ok(Value::Bool(!a.truthy())),
            Un::Neg => match a.num() {
                Some(n) => Ok(Value::Num(-n)),
                None => match self.meta2(host, "__unm", &a, &a)? {
                    Some(v) => Ok(v),
                    None => Err(no("cannot take the minus of", &a)),
                },
            },
            Un::Len => match &a {
                Value::Str(s) => Ok(Value::Num(s.len() as f64)),
                Value::Table(t) => {
                    if let Some(v) = self.meta2(host, "__len", &a, &a)? {
                        return Ok(v);
                    }
                    Ok(Value::Num(t.borrow().len() as f64))
                }
                v => Err(no("'#' counts a table or a string, not", v)),
            },
        }
    }

    /// `tostring`, with a table's own way of showing itself.
    pub fn show(&mut self, host: &mut dyn Host, v: &Value) -> Res<String> {
        let m = self.meta(v, "__tostring");
        if m.is_nil() {
            return Ok(v.show());
        }
        let r = self.ask(host, m, vec![v.clone()])?;
        Ok(r.first().map_or(String::new(), |v| v.show()))
    }

    // ------------------------------------------------------------ coroutines

    pub(super) fn thread(&mut self, f: Value) -> Rc<Thread> {
        self.room -= 300;
        Rc::new(Thread {
            co: RefCell::new(self.start(f)),
            state: std::cell::Cell::new(State::Asleep),
        })
    }
    pub(super) fn status(&self, t: &Thread) -> &'static str {
        match t.state.get() {
            State::Asleep => "suspended",
            State::Dead => "dead",
            State::Running if self.waiting.last().is_some_and(|w| std::ptr::eq(&*w.of, t)) => {
                "running"
            }
            State::Running => "normal",
        }
    }
    pub(super) fn may_yield(&self) -> bool {
        self.waiting.len() > self.fence
    }
    pub(super) fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }
}
