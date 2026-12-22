//! Reading Lua: words, then statements. Names are found as they are read, so
//! what comes out already tells a local variable from one of a function
//! outside and from a global.
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bin {
    Add,
    Sub,
    Mul,
    Div,
    Idiv,
    Mod,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Un {
    Neg,
    Not,
    Len,
}

pub enum Ex {
    Nil,
    True,
    False,
    Num(f64),
    Str(Rc<str>),
    Dots,
    Local(usize),
    Up(usize),
    Global(Rc<str>, u32),
    Index(Box<Ex>, Box<Ex>, u32),
    Call(Box<Ex>, Vec<Ex>, u32),
    Method(Box<Ex>, Rc<str>, Vec<Ex>, u32),
    Func(Box<Func>),
    Bin(Bin, Box<Ex>, Box<Ex>, u32),
    Un(Un, Box<Ex>, u32),
    /// a list's items have no key
    Table(Vec<(Option<Ex>, Ex)>, u32),
    /// in brackets: one value only
    One(Box<Ex>),
}
impl Ex {
    /// May it give more than one value?
    pub fn many(&self) -> bool {
        matches!(self, Ex::Dots | Ex::Call(..) | Ex::Method(..))
    }
}

pub enum St {
    Local(Vec<usize>, Vec<Ex>),
    LocalFunc(usize, Box<Func>),
    Set(Vec<Ex>, Vec<Ex>, u32),
    Call(Ex),
    Do(Vec<St>),
    While(Ex, Vec<St>),
    Repeat(Vec<St>, Ex),
    If(Vec<(Ex, Vec<St>)>, Option<Vec<St>>),
    For(usize, [Ex; 3], Vec<St>, u32),
    ForIn(Vec<usize>, Vec<Ex>, Vec<St>, u32),
    Return(Vec<Ex>, u32),
    Break,
}

pub struct Local {
    pub slot: usize,
    /// some function within has hold of it
    pub held: bool,
}
/// Where a function finds a variable of one outside it.
#[derive(Clone, Copy)]
pub enum Up {
    Local(usize),
    Up(usize),
}
#[derive(Default)]
pub struct Func {
    pub line: u32,
    pub end: u32,
    pub params: usize,
    pub dots: bool,
    pub locals: Vec<Local>,
    pub ups: Vec<Up>,
    pub body: Vec<St>,
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Name(Rc<str>),
    /// a word of the language, or a sign
    Word(&'static str),
    Num(f64),
    Str(Rc<str>),
    End,
}

const WORDS: [&str; 22] = [
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];
/// longest first
const SIGNS: [&str; 33] = [
    "...", "..", "==", "~=", "<=", ">=", "//", "::", "<<", ">>", "+", "-", "*", "/", "%", "^", "#",
    "<", ">", "=", "(", ")", "{", "}", "[", "]", ";", ":", ",", ".", "&", "|", "~",
];

/// A number as Lua writes them: 3, 0.5, 1e3, 0xff.
pub fn number(s: &str) -> Option<f64> {
    let (neg, t) = match s.strip_prefix('-') {
        Some(t) => (true, t),
        None => (false, s),
    };
    let n = if let Some(h) = t.strip_prefix("0x").or(t.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()? as f64
    } else {
        if !t.starts_with(|c: char| c.is_ascii_digit() || c == '.')
            || !t.bytes().any(|c| c.is_ascii_digit())
        {
            return None;
        }
        t.parse().ok()?
    };
    Some(if neg { -n } else { n })
}

type R<T> = Result<T, String>;
fn at<T>(line: u32, s: impl std::fmt::Display) -> R<T> {
    Err(format!("line {line}: {s}"))
}

/// `[[`, `[=[`…: how many `=`, if one begins at `i`.
fn long(b: &[u8], i: usize) -> Option<usize> {
    let n = b[i + 1..].iter().take_while(|c| **c == b'=').count();
    (b[i] == b'[' && b.get(i + 1 + n) == Some(&b'[')).then_some(n)
}

fn words(src: &str) -> R<Vec<(Tok, u32)>> {
    let b = src.as_bytes();
    let mut v = vec![];
    let (mut i, mut line) = (0, 1u32);
    // the inside of a long bracket from `i` on: its end, and past the close
    let shut = |i: usize, n: usize, line: u32| -> R<(usize, usize)> {
        let close = format!("]{}]", "=".repeat(n));
        match src[i..].find(&close) {
            Some(k) => Ok((i + k, i + k + close.len())),
            None => at(line, format!("a [{}[ is never closed", "=".repeat(n))),
        }
    };
    while i < b.len() {
        let c = b[i];
        let from = line;
        if c == b'\n' {
            line += 1;
            i += 1;
        } else if c.is_ascii_whitespace() {
            i += 1;
        } else if b[i..].starts_with(b"--") {
            match b.get(i + 2).and_then(|_| long(b, i + 2)) {
                Some(n) => {
                    let (_, e) = shut(i + 4 + n, n, line)?;
                    line += src[i..e].matches('\n').count() as u32;
                    i = e;
                }
                None => {
                    while i < b.len() && b[i] != b'\n' {
                        i += 1;
                    }
                }
            }
        } else if c == b'_' || c.is_ascii_alphabetic() {
            let s = i;
            while i < b.len() && (b[i] == b'_' || b[i].is_ascii_alphanumeric()) {
                i += 1;
            }
            let w = &src[s..i];
            v.push((
                match WORDS.iter().find(|k| **k == w) {
                    Some(k) => Tok::Word(k),
                    None => Tok::Name(Rc::from(w)),
                },
                line,
            ));
        } else if c.is_ascii_digit()
            || c == b'.' && b.get(i + 1).is_some_and(|c| c.is_ascii_digit())
        {
            let s = i;
            while i < b.len()
                && (b[i].is_ascii_alphanumeric()
                    || b[i] == b'.'
                    || matches!(b[i], b'+' | b'-')
                        && matches!(b[i - 1], b'e' | b'E')
                        && !src[s..i].starts_with("0x"))
            {
                i += 1;
            }
            match number(&src[s..i]) {
                Some(n) => v.push((Tok::Num(n), line)),
                None => return at(line, format!("'{}' is not a number", &src[s..i])),
            }
        } else if c == b'"' || c == b'\'' {
            let mut s: Vec<u8> = vec![];
            i += 1;
            loop {
                match b.get(i) {
                    None | Some(b'\n') => return at(line, "this string is never closed"),
                    Some(q) if *q == c => break,
                    Some(b'\\') => {
                        i += 1;
                        let e = b.get(i).copied().unwrap_or(0);
                        i += 1;
                        match e {
                            b'n' => s.push(b'\n'),
                            b't' => s.push(b'\t'),
                            b'r' => s.push(b'\r'),
                            b'a' | b'b' | b'f' | b'v' => {}
                            b'\n' => {
                                line += 1;
                                s.push(b'\n');
                            }
                            b'z' => {
                                while b.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
                                    line += (b[i] == b'\n') as u32;
                                    i += 1;
                                }
                            }
                            b'x' => {
                                let h = src
                                    .get(i..i + 2)
                                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                                let Some(h) = h else {
                                    return at(line, "\\x wants two hex digits");
                                };
                                s.push(h);
                                i += 2;
                            }
                            b'u' => {
                                let h = src[i..].strip_prefix('{').and_then(|t| t.split_once('}'));
                                let u = h.and_then(|(h, _)| {
                                    Some((
                                        char::from_u32(u32::from_str_radix(h, 16).ok()?)?,
                                        h.len(),
                                    ))
                                });
                                let Some((u, n)) = u else {
                                    return at(line, "\\u wants a number in {}");
                                };
                                s.extend(u.to_string().as_bytes());
                                i += n + 2;
                            }
                            b'0'..=b'9' => {
                                let mut n = (e - b'0') as u32;
                                for _ in 0..2 {
                                    if let Some(d) = b.get(i).filter(|d| d.is_ascii_digit()) {
                                        n = n * 10 + (*d - b'0') as u32;
                                        i += 1;
                                    }
                                }
                                s.push(n.min(255) as u8);
                            }
                            b'"' | b'\'' | b'\\' => s.push(e),
                            _ => return at(line, "there is no such escape in a string"),
                        }
                    }
                    Some(o) => {
                        s.push(*o);
                        i += 1;
                    }
                }
            }
            i += 1;
            v.push((Tok::Str(Rc::from(&*String::from_utf8_lossy(&s))), from));
        } else if let Some(n) = (c == b'[').then(|| long(b, i)).flatten() {
            let s = i + 2 + n;
            let (e, past) = shut(s, n, line)?;
            let t = &src[s..e];
            line += t.matches('\n').count() as u32;
            i = past;
            let t = t.strip_prefix("\r\n").or(t.strip_prefix('\n')).unwrap_or(t);
            v.push((Tok::Str(Rc::from(t)), from));
        } else if let Some(s) = SIGNS.iter().find(|s| b[i..].starts_with(s.as_bytes())) {
            v.push((Tok::Word(s), line));
            i += s.len();
        } else {
            // (a phone's keyboard likes to curl quotation marks)
            let ch = src[i..].chars().next().unwrap_or('?');
            return at(
                line,
                if matches!(
                    ch,
                    '\u{201c}' | '\u{201d}' | '\u{2018}' | '\u{2019}' | '\u{201e}'
                ) {
                    format!("{ch} is a curled quotation mark: a string wants straight ones, \"")
                } else {
                    format!("'{ch}' means nothing here")
                },
            );
        }
    }
    v.push((Tok::End, line));
    Ok(v)
}

#[derive(Default)]
struct Scope {
    f: Func,
    /// the locals that can be seen, by name
    seen: Vec<(Rc<str>, usize)>,
    ups: Vec<Rc<str>>,
    loops: usize,
}

struct Parser {
    t: Vec<(Tok, u32)>,
    i: usize,
    fs: Vec<Scope>,
    deep: usize,
}

enum Var {
    Local(usize),
    Up(usize),
}

pub fn parse(src: &str) -> R<Func> {
    let mut p = Parser {
        t: words(src)?,
        i: 0,
        fs: vec![Scope::default()],
        deep: 0,
    };
    p.fs[0].f.dots = true;
    p.fs[0].f.line = 1;
    let body = p.block()?;
    if p.t[p.i].0 != Tok::End {
        return p.want("the end of the script");
    }
    let mut s = p.fs.pop().unwrap();
    s.f.body = body;
    s.f.end = p.t[p.i].1;
    Ok(s.f)
}

impl Parser {
    fn line(&self) -> u32 {
        self.t[self.i].1
    }
    fn is(&self, w: &str) -> bool {
        matches!(self.t[self.i].0, Tok::Word(x) if x == w)
    }
    fn eat(&mut self, w: &str) -> bool {
        let y = self.is(w);
        self.i += y as usize;
        y
    }
    fn want<T>(&self, what: &str) -> R<T> {
        let got = match &self.t[self.i].0 {
            Tok::Name(n) => format!("'{n}'"),
            Tok::Word(w) => format!("'{w}'"),
            Tok::Num(n) => super::show_num(*n),
            Tok::Str(s) => format!("\"{}\"", s.chars().take(20).collect::<String>()),
            Tok::End => "the end of the script".into(),
        };
        at(self.line(), format!("{what} was looked for, not {got}"))
    }
    fn need(&mut self, w: &str) -> R<()> {
        if self.eat(w) {
            Ok(())
        } else {
            self.want(&format!("'{w}'"))
        }
    }
    /// The `end` (or other close) of what began on `from`.
    fn close(&mut self, w: &str, of: &str, from: u32) -> R<()> {
        if self.eat(w) {
            Ok(())
        } else if self.line() == from {
            self.want(&format!("'{w}'"))
        } else {
            self.want(&format!("'{w}' (for the '{of}' on line {from})"))
        }
    }
    fn name(&mut self) -> R<Rc<str>> {
        if let Tok::Name(n) = &self.t[self.i].0 {
            let n = n.clone();
            self.i += 1;
            Ok(n)
        } else {
            self.want("a name")
        }
    }

    fn me(&mut self) -> &mut Scope {
        self.fs.last_mut().unwrap()
    }
    fn declare(&mut self, n: Rc<str>) -> R<usize> {
        let line = self.line();
        let s = self.me();
        if s.seen.len() >= 200 {
            return at(line, "too many local variables in one function");
        }
        let id = s.f.locals.len();
        s.f.locals.push(Local {
            slot: s.seen.len(),
            held: false,
        });
        s.seen.push((n, id));
        Ok(id)
    }
    fn find(&mut self, d: usize, n: &str) -> Option<Var> {
        if let Some(l) = self.fs[d].seen.iter().rev().find(|l| &*l.0 == n) {
            return Some(Var::Local(l.1));
        }
        if let Some(k) = self.fs[d].ups.iter().position(|u| &**u == n) {
            return Some(Var::Up(k));
        }
        if d == 0 {
            return None;
        }
        let up = match self.find(d - 1, n)? {
            Var::Local(id) => {
                self.fs[d - 1].f.locals[id].held = true;
                Up::Local(id)
            }
            Var::Up(k) => Up::Up(k),
        };
        let s = &mut self.fs[d];
        s.f.ups.push(up);
        s.ups.push(Rc::from(n));
        Some(Var::Up(s.ups.len() - 1))
    }

    fn deeper(&mut self) -> R<()> {
        self.deep += 1;
        if self.deep > 120 {
            return at(self.line(), "this is nested too deep");
        }
        Ok(())
    }

    /// Statements to the end of the block; its own locals go out of sight
    /// with it.
    fn block(&mut self) -> R<Vec<St>> {
        let n = self.me().seen.len();
        let b = self.stats()?;
        self.me().seen.truncate(n);
        Ok(b)
    }
    fn stats(&mut self) -> R<Vec<St>> {
        self.deeper()?;
        let mut v = vec![];
        loop {
            while self.eat(";") {}
            if self.t[self.i].0 == Tok::End
                || ["end", "else", "elseif", "until"]
                    .iter()
                    .any(|w| self.is(w))
            {
                break;
            }
            if self.is("return") {
                let line = self.line();
                self.i += 1;
                let none = self.t[self.i].0 == Tok::End
                    || ["end", "else", "elseif", "until", ";"]
                        .iter()
                        .any(|w| self.is(w));
                let e = if none { vec![] } else { self.exprs()? };
                while self.eat(";") {}
                v.push(St::Return(e, line));
                break;
            }
            v.push(self.stat()?);
        }
        self.deep -= 1;
        Ok(v)
    }

    fn body_of_loop(&mut self) -> R<Vec<St>> {
        self.me().loops += 1;
        let b = self.block();
        self.me().loops -= 1;
        b
    }

    fn stat(&mut self) -> R<St> {
        let line = self.line();
        let w = match self.t[self.i].0 {
            Tok::Word(w) => w,
            _ => "",
        };
        match w {
            "local" => {
                self.i += 1;
                if self.eat("function") {
                    let n = self.name()?;
                    let id = self.declare(n)?;
                    return Ok(St::LocalFunc(id, self.func(false, line)?));
                }
                let mut names = vec![self.name()?];
                while self.eat(",") {
                    names.push(self.name()?);
                }
                let e = if self.eat("=") { self.exprs()? } else { vec![] };
                let ids = names
                    .into_iter()
                    .map(|n| self.declare(n))
                    .collect::<R<_>>()?;
                Ok(St::Local(ids, e))
            }
            "if" => {
                let mut arms = vec![];
                let mut other = None;
                loop {
                    self.i += 1;
                    let c = self.expr(0)?;
                    self.need("then")?;
                    arms.push((c, self.block()?));
                    if !self.is("elseif") {
                        break;
                    }
                }
                if self.eat("else") {
                    other = Some(self.block()?);
                }
                self.close("end", "if", line)?;
                Ok(St::If(arms, other))
            }
            "while" => {
                self.i += 1;
                let c = self.expr(0)?;
                self.need("do")?;
                let b = self.body_of_loop()?;
                self.close("end", "while", line)?;
                Ok(St::While(c, b))
            }
            "do" => {
                self.i += 1;
                let b = self.block()?;
                self.close("end", "do", line)?;
                Ok(St::Do(b))
            }
            "repeat" => {
                self.i += 1;
                let n = self.me().seen.len();
                self.me().loops += 1;
                let b = self.stats()?;
                self.me().loops -= 1;
                self.close("until", "repeat", line)?;
                // (the test sees the body's own locals)
                let c = self.expr(0)?;
                self.me().seen.truncate(n);
                Ok(St::Repeat(b, c))
            }
            "for" => {
                self.i += 1;
                let a = self.name()?;
                let seen = self.me().seen.len();
                let st = if self.eat("=") {
                    let from = self.expr(0)?;
                    self.need(",")?;
                    let to = self.expr(0)?;
                    let by = if self.eat(",") {
                        self.expr(0)?
                    } else {
                        Ex::Num(1.0)
                    };
                    self.need("do")?;
                    for _ in 0..3 {
                        self.declare("(for)".into())?;
                    }
                    let id = self.declare(a)?;
                    let b = self.body_of_loop()?;
                    St::For(id, [from, to, by], b, line)
                } else {
                    let mut names = vec![a];
                    while self.eat(",") {
                        names.push(self.name()?);
                    }
                    self.need("in")?;
                    let e = self.exprs()?;
                    self.need("do")?;
                    for _ in 0..3 {
                        self.declare("(for)".into())?;
                    }
                    let ids = names
                        .into_iter()
                        .map(|n| self.declare(n))
                        .collect::<R<_>>()?;
                    let b = self.body_of_loop()?;
                    St::ForIn(ids, e, b, line)
                };
                self.close("end", "for", line)?;
                self.me().seen.truncate(seen);
                Ok(st)
            }
            "function" => {
                self.i += 1;
                let n = self.name()?;
                let mut to = self.var(n, line);
                let mut method = false;
                while !method && (self.is(".") || self.is(":")) {
                    method = self.is(":");
                    self.i += 1;
                    let k = self.name()?;
                    to = Ex::Index(Box::new(to), Box::new(Ex::Str(k)), line);
                }
                let f = self.func(method, line)?;
                Ok(St::Set(vec![to], vec![Ex::Func(f)], line))
            }
            "break" => {
                self.i += 1;
                if self.me().loops == 0 {
                    return at(line, "a 'break' outside a loop");
                }
                Ok(St::Break)
            }
            "goto" | "::" => at(line, "there is no 'goto' here"),
            _ => {
                let e = self.suffixed()?;
                if self.is("=") || self.is(",") {
                    let mut to = vec![e];
                    while self.eat(",") {
                        to.push(self.suffixed()?);
                    }
                    self.need("=")?;
                    if !to.iter().all(|e| {
                        matches!(e, Ex::Local(_) | Ex::Up(_) | Ex::Global(..) | Ex::Index(..))
                    }) {
                        return at(line, "only a variable can be given a value");
                    }
                    return Ok(St::Set(to, self.exprs()?, line));
                }
                if !matches!(e, Ex::Call(..) | Ex::Method(..)) {
                    if matches!(e, Ex::Global(..)) {
                        return self.want("'=' or a call");
                    }
                    return at(line, "this does nothing: a call or an '=' was looked for");
                }
                Ok(St::Call(e))
            }
        }
    }

    fn func(&mut self, method: bool, line: u32) -> R<Box<Func>> {
        self.deeper()?;
        self.fs.push(Scope::default());
        if method {
            self.declare("self".into())?;
        }
        self.need("(")?;
        if !self.is(")") {
            loop {
                if self.eat("...") {
                    self.me().f.dots = true;
                    break;
                }
                let n = self.name()?;
                self.declare(n)?;
                if !self.eat(",") {
                    break;
                }
            }
        }
        self.need(")")?;
        let params = self.me().seen.len();
        let body = self.block()?;
        let end = self.line();
        self.close("end", "function", line)?;
        let mut f = self.fs.pop().unwrap().f;
        (f.line, f.end, f.params, f.body) = (line, end, params, body);
        self.deep -= 1;
        Ok(Box::new(f))
    }

    fn exprs(&mut self) -> R<Vec<Ex>> {
        let mut v = vec![self.expr(0)?];
        while self.eat(",") {
            v.push(self.expr(0)?);
        }
        Ok(v)
    }
    fn var(&mut self, n: Rc<str>, line: u32) -> Ex {
        match self.find(self.fs.len() - 1, &n) {
            Some(Var::Local(id)) => Ex::Local(id),
            Some(Var::Up(k)) => Ex::Up(k),
            None => Ex::Global(n, line),
        }
    }

    /// A name or a bracket, and what is hung on it.
    fn suffixed(&mut self) -> R<Ex> {
        let line = self.line();
        let mut e = if self.eat("(") {
            let e = self.expr(0)?;
            self.close(")", "(", line)?;
            Ex::One(Box::new(e))
        } else if let Tok::Name(n) = self.t[self.i].0.clone() {
            self.i += 1;
            self.var(n, line)
        } else {
            return self.want("a statement");
        };
        loop {
            let line = self.line();
            if self.eat(".") {
                e = Ex::Index(Box::new(e), Box::new(Ex::Str(self.name()?)), line);
            } else if self.eat("[") {
                let k = self.expr(0)?;
                self.need("]")?;
                e = Ex::Index(Box::new(e), Box::new(k), line);
            } else if self.eat(":") {
                let n = self.name()?;
                match self.args()? {
                    Some(a) => e = Ex::Method(Box::new(e), n, a, line),
                    None => return self.want("'(' for the call"),
                }
            } else if let Some(a) = self.args()? {
                e = Ex::Call(Box::new(e), a, line);
            } else {
                return Ok(e);
            }
        }
    }
    fn args(&mut self) -> R<Option<Vec<Ex>>> {
        let line = self.line();
        if let Tok::Str(s) = self.t[self.i].0.clone() {
            self.i += 1;
            return Ok(Some(vec![Ex::Str(s)]));
        }
        if self.is("{") {
            return Ok(Some(vec![self.table()?]));
        }
        if !self.eat("(") {
            return Ok(None);
        }
        let v = if self.is(")") { vec![] } else { self.exprs()? };
        self.close(")", "(", line)?;
        Ok(Some(v))
    }
    fn table(&mut self) -> R<Ex> {
        let line = self.line();
        self.need("{")?;
        let mut v = vec![];
        while !self.is("}") {
            if self.eat("[") {
                let k = self.expr(0)?;
                self.need("]")?;
                self.need("=")?;
                v.push((Some(k), self.expr(0)?));
            } else if matches!(
                (&self.t[self.i].0, &self.t[self.i + 1].0),
                (Tok::Name(_), Tok::Word("="))
            ) {
                let k = self.name()?;
                self.i += 1;
                v.push((Some(Ex::Str(k)), self.expr(0)?));
            } else {
                v.push((None, self.expr(0)?));
            }
            if !self.eat(",") && !self.eat(";") {
                break;
            }
        }
        self.close("}", "{", line)?;
        Ok(Ex::Table(v, line))
    }

    fn simple(&mut self) -> R<Ex> {
        let line = self.line();
        let e = match self.t[self.i].0.clone() {
            Tok::Num(n) => Ex::Num(n),
            Tok::Str(s) => Ex::Str(s),
            Tok::Word("nil") => Ex::Nil,
            Tok::Word("true") => Ex::True,
            Tok::Word("false") => Ex::False,
            Tok::Word("...") => {
                if !self.me().f.dots {
                    return at(line, "'...' outside a function that takes it");
                }
                Ex::Dots
            }
            Tok::Word("{") => return self.table(),
            Tok::Word("function") => {
                self.i += 1;
                return Ok(Ex::Func(self.func(false, line)?));
            }
            Tok::Word("(") | Tok::Name(_) => return self.suffixed(),
            _ => return self.want("a value"),
        };
        self.i += 1;
        Ok(e)
    }

    fn expr(&mut self, low: u8) -> R<Ex> {
        self.deeper()?;
        let line = self.line();
        let un = match self.t[self.i].0 {
            Tok::Word("not") => Some(Un::Not),
            Tok::Word("-") => Some(Un::Neg),
            Tok::Word("#") => Some(Un::Len),
            _ => None,
        };
        let mut l = if let Some(u) = un {
            self.i += 1;
            match (u, self.expr(12)?) {
                (Un::Neg, Ex::Num(n)) => Ex::Num(-n),
                (u, e) => Ex::Un(u, Box::new(e), line),
            }
        } else {
            self.simple()?
        };
        loop {
            let Tok::Word(w) = self.t[self.i].0 else {
                break;
            };
            // how tightly it holds what is on its left, and on its right
            let (op, a, b) = match w {
                "or" => (Bin::Or, 1, 2),
                "and" => (Bin::And, 2, 3),
                "<" => (Bin::Lt, 3, 4),
                ">" => (Bin::Gt, 3, 4),
                "<=" => (Bin::Le, 3, 4),
                ">=" => (Bin::Ge, 3, 4),
                "~=" => (Bin::Ne, 3, 4),
                "==" => (Bin::Eq, 3, 4),
                ".." => (Bin::Concat, 9, 8),
                "+" => (Bin::Add, 10, 11),
                "-" => (Bin::Sub, 10, 11),
                "*" => (Bin::Mul, 11, 12),
                "/" => (Bin::Div, 11, 12),
                "//" => (Bin::Idiv, 11, 12),
                "%" => (Bin::Mod, 11, 12),
                "^" => (Bin::Pow, 14, 13),
                "&" | "|" | "~" | "<<" | ">>" => {
                    return at(self.line(), format!("there is no '{w}' here"))
                }
                _ => break,
            };
            if a <= low {
                break;
            }
            let line = self.line();
            self.i += 1;
            let r = self.expr(b - 1)?;
            l = Ex::Bin(op, Box::new(l), Box::new(r), line);
        }
        self.deep -= 1;
        Ok(l)
    }
}
