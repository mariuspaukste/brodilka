//! From statements to code for a machine with a stack: a function's locals
//! lie at its foot, and what is being worked out above them.
use super::parse::{Bin, Ex, Func, St, Un, Up};
use super::Value;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Const(u32),
    Nil,
    True,
    False,
    /// copy what is in a local's place, or in the variable shared there
    Local(u32),
    Held(u32),
    SetLocal(u32),
    SetHeld(u32),
    /// make what is in a place into a shared variable
    Hold(u32),
    Up(u32),
    SetUp(u32),
    Global(u32),
    SetGlobal(u32),
    /// [table key] -> value
    Index,
    /// [table] -> value, by a constant
    Field(u32),
    /// [table key value] ->
    SetIndex,
    /// a value for the table and key so far down
    SetAt(u32),
    /// [object] -> [method object]
    Method(u32),
    Table,
    /// [table .. value] put at a constant key; [table .. key value]
    Put(u32),
    PutAt,
    /// the last so many values into the list of the table under them, from
    /// this place on; with `many`, as many more as the last call gave
    List(u32, u32, bool),
    Closure(u32),
    /// so many arguments (and `many`), and how many results are wanted
    /// (below 0: as many as there are)
    Call(u32, bool, i32),
    Dots(i32),
    Return(u32, bool),
    Pop(u32),
    Bin(Bin),
    Un(Un),
    Jump(u32),
    /// jump if false, taking the value off
    Unless(u32),
    /// jump if false (true), leaving the value; else take it off
    And(u32),
    Or(u32),
    /// the three numbers of a loop at a place; jump there if it is over
    ForPrep(u32, u32),
    ForNext(u32, u32),
    /// call a loop's iterator for so many values; jump if the first is nil
    ForCall(u32, u32),
    ForTest(u32, u32, u32),
}

pub struct Proto {
    pub code: Vec<Op>,
    pub lines: Vec<u32>,
    pub consts: Vec<Value>,
    pub protos: Vec<Rc<Proto>>,
    /// (of the function outside: its local's place, or its own `ups`)
    pub ups: Vec<(bool, u32)>,
    pub params: usize,
    pub dots: bool,
}

impl Proto {
    /// The globals read, with their lines, and those given a value.
    pub fn names(&self, used: &mut Vec<(Rc<str>, u32)>, set: &mut Vec<Rc<str>>) {
        for (o, line) in self.code.iter().zip(&self.lines) {
            let (Op::Global(k) | Op::SetGlobal(k)) = o else {
                continue;
            };
            if let Value::Str(s) = &self.consts[*k as usize] {
                if matches!(o, Op::Global(_)) {
                    used.push((s.clone(), *line));
                } else {
                    set.push(s.clone());
                }
            }
        }
        for p in &self.protos {
            p.names(used, set);
        }
    }
}

struct Coder<'a> {
    f: &'a Func,
    p: Proto,
    line: u32,
    /// locals in place now
    n: u32,
    /// for each loop: how many locals to leave, and the jumps out of it
    loops: Vec<(u32, Vec<usize>)>,
}

pub fn compile(f: &Func) -> Rc<Proto> {
    let mut c = Coder {
        f,
        p: Proto {
            code: vec![],
            lines: vec![],
            consts: vec![],
            protos: vec![],
            ups: vec![],
            params: f.params,
            dots: f.dots,
        },
        line: f.line,
        n: f.params as u32,
        loops: vec![],
    };
    for l in &f.locals[..f.params] {
        if l.held {
            c.op(Op::Hold(l.slot as u32));
        }
    }
    c.block(&f.body);
    c.line = f.end;
    c.op(Op::Return(0, false));
    Rc::new(c.p)
}

impl Coder<'_> {
    fn op(&mut self, o: Op) -> usize {
        self.p.code.push(o);
        self.p.lines.push(self.line);
        self.p.code.len() - 1
    }
    fn here(&self) -> u32 {
        self.p.code.len() as u32
    }
    /// Have the jump at `k` come here.
    fn land(&mut self, k: usize) {
        let h = self.here();
        match &mut self.p.code[k] {
            Op::Jump(t)
            | Op::Unless(t)
            | Op::And(t)
            | Op::Or(t)
            | Op::ForPrep(_, t)
            | Op::ForNext(_, t)
            | Op::ForTest(_, _, t) => *t = h,
            _ => unreachable!(),
        }
    }
    fn konst(&mut self, v: Value) -> u32 {
        if let Some(k) = self.p.consts.iter().position(|c| *c == v) {
            return k as u32;
        }
        self.p.consts.push(v);
        self.p.consts.len() as u32 - 1
    }
    fn text(&mut self, s: &Rc<str>) -> u32 {
        self.konst(Value::Str(s.clone()))
    }

    /// The value on top becomes local `id`.
    fn born(&mut self, id: usize) {
        self.n += 1;
        let l = &self.f.locals[id];
        debug_assert_eq!(l.slot as u32 + 1, self.n);
        if l.held {
            self.op(Op::Hold(l.slot as u32));
        }
    }
    fn block(&mut self, b: &[St]) {
        let n = self.n;
        for s in b {
            self.stat(s);
        }
        self.leave(n);
    }
    fn leave(&mut self, n: u32) {
        if self.n > n {
            self.op(Op::Pop(self.n - n));
            self.n = n;
        }
    }

    /// Values for `want` places.
    fn fit(&mut self, e: &[Ex], want: usize) {
        for (i, x) in e.iter().enumerate() {
            let last = i + 1 == e.len();
            if last && x.many() && want > i {
                self.many(x, (want - i) as i32);
                return;
            }
            self.expr(x);
            if i >= want {
                self.op(Op::Pop(1));
            }
        }
        for _ in e.len()..want {
            self.op(Op::Nil);
        }
    }
    /// All of a list; true if the last gives as many as it will.
    fn list(&mut self, e: &[Ex]) -> (u32, bool) {
        for (i, x) in e.iter().enumerate() {
            if i + 1 == e.len() && x.many() {
                self.many(x, -1);
                return (i as u32, true);
            }
            self.expr(x);
        }
        (e.len() as u32, false)
    }

    fn many(&mut self, e: &Ex, want: i32) {
        match e {
            Ex::Dots => {
                self.op(Op::Dots(want));
            }
            Ex::Call(f, a, line) => {
                self.expr(f);
                let (n, many) = self.list(a);
                self.line = *line;
                self.op(Op::Call(n, many, want));
            }
            Ex::Method(o, name, a, line) => {
                self.expr(o);
                self.line = *line;
                let k = self.text(name);
                self.op(Op::Method(k));
                let (n, many) = self.list(a);
                self.line = *line;
                self.op(Op::Call(n + 1, many, want));
            }
            _ => unreachable!(),
        }
    }

    fn stat(&mut self, s: &St) {
        match s {
            St::Local(ids, e) => {
                self.fit(e, ids.len());
                // (each is where it is to be already)
                for &id in ids {
                    self.born(id);
                }
            }
            St::LocalFunc(id, f) => {
                self.op(Op::Nil);
                self.born(*id);
                self.func(f);
                self.set_local(*id);
            }
            St::Set(to, e, line) => {
                self.line = *line;
                if let ([to], [e]) = (&to[..], &e[..]) {
                    if let Ex::Index(o, k, line) = to {
                        self.expr(o);
                        self.expr(k);
                        self.expr(e);
                        self.line = *line;
                        self.op(Op::SetIndex);
                    } else {
                        self.expr(e);
                        self.set(to);
                    }
                    return;
                }
                let mut held = 0;
                for t in to {
                    if let Ex::Index(o, k, _) = t {
                        self.expr(o);
                        self.expr(k);
                        held += 2;
                    }
                }
                self.fit(e, to.len());
                let mut at = 0;
                for (i, t) in to.iter().enumerate().rev() {
                    self.line = *line;
                    if matches!(t, Ex::Index(..)) {
                        at += 2;
                        // (its table and key, with `i` values still over them)
                        self.op(Op::SetAt(at + i as u32));
                    } else {
                        self.set(t);
                    }
                }
                if held > 0 {
                    self.op(Op::Pop(held));
                }
            }
            St::Call(e) => self.many(e, 0),
            St::Do(b) => self.block(b),
            St::While(c, b) => {
                let top = self.here();
                self.expr(c);
                let out = self.op(Op::Unless(0));
                self.loops.push((self.n, vec![]));
                self.block(b);
                self.op(Op::Jump(top));
                self.land(out);
                self.end_loop();
            }
            St::Repeat(b, c) => {
                let top = self.here();
                let n = self.n;
                self.loops.push((n, vec![]));
                for s in b {
                    self.stat(s);
                }
                self.expr(c);
                let again = self.op(Op::Unless(0));
                let held = self.n - n;
                self.op(Op::Pop(held));
                let out = self.op(Op::Jump(0));
                self.land(again);
                self.op(Op::Pop(held));
                self.op(Op::Jump(top));
                self.n = n;
                self.land(out);
                self.end_loop();
            }
            St::If(arms, other) => {
                let mut outs = vec![];
                for (c, b) in arms {
                    self.expr(c);
                    let next = self.op(Op::Unless(0));
                    self.block(b);
                    outs.push(self.op(Op::Jump(0)));
                    self.land(next);
                }
                if let Some(b) = other {
                    self.block(b);
                }
                for o in outs {
                    self.land(o);
                }
            }
            St::For(id, e, b, line) => {
                for x in e {
                    self.expr(x);
                }
                self.line = *line;
                let at = self.n;
                self.n += 3;
                let prep = self.op(Op::ForPrep(at, 0));
                let top = self.here();
                self.loops.push((self.n, vec![]));
                self.op(Op::Local(at));
                self.born(*id);
                self.block(b);
                self.leave(at + 3);
                self.line = *line;
                let next = self.op(Op::ForNext(at, 0));
                self.op(Op::Jump(top));
                self.land(prep);
                self.land(next);
                self.end_loop();
                self.leave(at);
            }
            St::ForIn(ids, e, b, line) => {
                self.fit(e, 3);
                self.line = *line;
                let at = self.n;
                self.n += 3;
                self.loops.push((self.n, vec![]));
                let top = self.here();
                self.op(Op::ForCall(at, ids.len() as u32));
                let test = self.op(Op::ForTest(at, ids.len() as u32, 0));
                for &id in ids {
                    self.born(id);
                }
                self.block(b);
                self.leave(at + 3);
                self.op(Op::Jump(top));
                self.land(test);
                self.end_loop();
                self.leave(at);
            }
            St::Return(e, line) => {
                let (n, many) = self.list(e);
                self.line = *line;
                self.op(Op::Return(n, many));
            }
            St::Break => {
                let n = self.loops.last().unwrap().0;
                if self.n > n {
                    self.op(Op::Pop(self.n - n));
                }
                let j = self.op(Op::Jump(0));
                self.loops.last_mut().unwrap().1.push(j);
            }
        }
    }
    fn end_loop(&mut self) {
        for j in self.loops.pop().unwrap().1 {
            self.land(j);
        }
    }

    fn set_local(&mut self, id: usize) {
        let l = &self.f.locals[id];
        self.op(if l.held {
            Op::SetHeld(l.slot as u32)
        } else {
            Op::SetLocal(l.slot as u32)
        });
    }
    fn set(&mut self, to: &Ex) {
        match to {
            Ex::Local(id) => self.set_local(*id),
            Ex::Up(k) => {
                self.op(Op::SetUp(*k as u32));
            }
            Ex::Global(n, _) => {
                let k = self.text(n);
                self.op(Op::SetGlobal(k));
            }
            _ => unreachable!(),
        }
    }

    fn func(&mut self, f: &Func) {
        let mut p = compile(f);
        let ups = (f.ups.iter())
            .map(|u| match *u {
                Up::Local(id) => (true, self.f.locals[id].slot as u32),
                Up::Up(k) => (false, k as u32),
            })
            .collect();
        Rc::get_mut(&mut p).unwrap().ups = ups;
        self.p.protos.push(p);
        self.op(Op::Closure(self.p.protos.len() as u32 - 1));
    }

    fn expr(&mut self, e: &Ex) {
        match e {
            Ex::Nil => {
                self.op(Op::Nil);
            }
            Ex::True => {
                self.op(Op::True);
            }
            Ex::False => {
                self.op(Op::False);
            }
            Ex::Num(n) => {
                let k = self.konst(Value::Num(*n));
                self.op(Op::Const(k));
            }
            Ex::Str(s) => {
                let k = self.text(s);
                self.op(Op::Const(k));
            }
            Ex::Local(id) => {
                let l = &self.f.locals[*id];
                self.op(if l.held {
                    Op::Held(l.slot as u32)
                } else {
                    Op::Local(l.slot as u32)
                });
            }
            Ex::Up(k) => {
                self.op(Op::Up(*k as u32));
            }
            Ex::Global(n, line) => {
                self.line = *line;
                let k = self.text(n);
                self.op(Op::Global(k));
            }
            Ex::Index(o, k, line) => {
                self.expr(o);
                if let Ex::Str(s) = &**k {
                    self.line = *line;
                    let k = self.text(s);
                    self.op(Op::Field(k));
                } else {
                    self.expr(k);
                    self.line = *line;
                    self.op(Op::Index);
                }
            }
            Ex::Dots | Ex::Call(..) | Ex::Method(..) => self.many(e, 1),
            Ex::Func(f) => self.func(f),
            Ex::Bin(op @ (Bin::And | Bin::Or), a, b, _) => {
                self.expr(a);
                let j = self.op(if *op == Bin::And {
                    Op::And(0)
                } else {
                    Op::Or(0)
                });
                self.expr(b);
                self.land(j);
            }
            Ex::Bin(op, a, b, line) => {
                self.expr(a);
                self.expr(b);
                self.line = *line;
                self.op(Op::Bin(*op));
            }
            Ex::Un(op, a, line) => {
                self.expr(a);
                self.line = *line;
                self.op(Op::Un(*op));
            }
            Ex::Table(v, line) => {
                self.line = *line;
                self.op(Op::Table);
                let mut from = 1;
                let mut held = 0;
                for (i, (k, x)) in v.iter().enumerate() {
                    match k {
                        Some(k) => {
                            // (what of the list is waiting goes in first)
                            if held > 0 {
                                self.op(Op::List(held, from, false));
                                (from, held) = (from + held, 0);
                            }
                            if let Ex::Str(s) = k {
                                self.expr(x);
                                let k = self.text(s);
                                self.op(Op::Put(k));
                            } else {
                                self.expr(k);
                                self.expr(x);
                                self.op(Op::PutAt);
                            }
                        }
                        None if i + 1 == v.len() && x.many() => {
                            self.many(x, -1);
                            self.op(Op::List(held, from, true));
                            held = 0;
                        }
                        None => {
                            self.expr(x);
                            held += 1;
                            if held == 50 {
                                self.op(Op::List(held, from, false));
                                (from, held) = (from + held, 0);
                            }
                        }
                    }
                }
                if held > 0 {
                    self.op(Op::List(held, from, false));
                }
            }
            Ex::One(e) => self.expr(e),
        }
    }
}
