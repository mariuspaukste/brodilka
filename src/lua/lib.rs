//! The library: the functions a script finds there. Those of `string` that
//! match patterns are in `pat.rs`.
use super::vm::{PCALL, RESUME, YIELD};
use super::*;

/// each function's number is its place here; the first are the machine's own
const NAMES: &[(&str, &str)] = &[
    ("", "pcall"),
    ("coroutine", "resume"),
    ("coroutine", "yield"),
    ("", "print"),
    ("", "type"),
    ("", "tostring"),
    ("", "tonumber"),
    ("", "next"),
    ("", "pairs"),
    ("", "ipairs"),
    ("", "error"),
    ("", "assert"),
    ("", "select"),
    ("", "unpack"),
    ("", "setmetatable"),
    ("", "getmetatable"),
    ("", "rawget"),
    ("", "rawset"),
    ("", "rawequal"),
    ("", "rawlen"),
    ("coroutine", "create"),
    ("coroutine", "wrap"),
    ("coroutine", "status"),
    ("coroutine", "isyieldable"),
    ("table", "insert"),
    ("table", "remove"),
    ("table", "concat"),
    ("table", "sort"),
    ("table", "unpack"),
    ("table", "pack"),
    ("string", "len"),
    ("string", "sub"),
    ("string", "upper"),
    ("string", "lower"),
    ("string", "rep"),
    ("string", "reverse"),
    ("string", "byte"),
    ("string", "char"),
    ("string", "format"),
    ("string", "find"),
    ("string", "match"),
    ("string", "gsub"),
    ("math", "abs"),
    ("math", "ceil"),
    ("math", "floor"),
    ("math", "sqrt"),
    ("math", "sin"),
    ("math", "cos"),
    ("math", "tan"),
    ("math", "exp"),
    ("math", "log"),
    ("math", "max"),
    ("math", "min"),
    ("math", "fmod"),
    ("math", "modf"),
    ("math", "random"),
    ("math", "atan"),
    // the step of `ipairs`, not to be found by name
    ("", "(ipairs)"),
];
fn id(lib: &str, name: &str) -> u16 {
    NAMES.iter().position(|n| *n == (lib, name)).unwrap() as u16
}

/// what is easier said in Lua
const PRELUDE: &str = r#"
function string.gmatch(s, p)
  local at = 1
  return function()
    if at > #s + 1 then return nil end
    local r = table.pack(string.find(s, p, at))
    if not r[1] then at = #s + 2 return nil end
    at = r[2] >= r[1] and r[2] + 1 or r[1] + 1
    if r.n > 2 then return unpack(r, 3, r.n) end
    return s:sub(r[1], r[2])
  end
end
"#;

impl Lua {
    /// Put the library in the globals.
    pub(super) fn open(&mut self) {
        debug_assert_eq!(id("", "pcall"), PCALL);
        debug_assert_eq!(id("coroutine", "resume"), RESUME);
        debug_assert_eq!(id("coroutine", "yield"), YIELD);
        for (k, (lib, name)) in NAMES.iter().enumerate() {
            let t = match *lib {
                "" => self.globals.clone(),
                "string" => self.strings.clone(),
                l => match self.globals.borrow().gets(l) {
                    Value::Table(t) => t,
                    _ => Tab::default(),
                },
            };
            if !name.starts_with('(') {
                t.borrow_mut().sets(name, Value::Native(k as u16));
            }
            if !lib.is_empty() {
                self.tabs.push(Rc::downgrade(&t));
                self.globals.borrow_mut().sets(lib, Value::Table(t));
            }
        }
        if let Value::Table(m) = self.globals.borrow().gets("math") {
            m.borrow_mut().sets("pi", Value::Num(std::f64::consts::PI));
            m.borrow_mut().sets("huge", Value::Num(f64::INFINITY));
        }
        let g = Value::Table(self.globals.clone());
        self.globals.borrow_mut().sets("_G", g);
        self.preload(PRELUDE);
        let mut f = parse::parse("local f = ... return f(select(2, ...))").expect("plain");
        f.line = 0;
        let mut proto = code::compile(&f);
        Rc::get_mut(&mut proto).unwrap().lines.fill(0);
        self.by = Value::Func(Rc::new(Closure { proto, ups: vec![] }));
    }

    /// Run a piece of Lua that came with the game.
    pub fn preload(&mut self, text: &str) {
        let f = self.load(text).expect("the game's own Lua");
        let mut co = self.start(f);
        if let Err(e) = self.resume(&mut Nobody, &mut co, vec![]) {
            panic!("the game's own Lua: {e}");
        }
    }
}

fn at(i: i64, len: usize) -> i64 {
    if i < 0 {
        (len as i64 + i + 1).max(0)
    } else {
        i
    }
}
fn n(v: f64) -> Res<Vec<Value>> {
    Ok(vec![Value::Num(v)])
}
fn bytes(b: &[u8]) -> std::borrow::Cow<'_, str> {
    String::from_utf8_lossy(b)
}

pub(super) fn call(l: &mut Lua, h: &mut dyn Host, k: u16, a: Args) -> Res<Vec<Value>> {
    let (lib, name) = NAMES[k as usize];
    match (lib, name) {
        ("", "print") => {
            let mut s = vec![];
            for v in &a.0 {
                s.push(l.show(h, v)?);
            }
            // (the game may have a `print`; if not, no one hears)
            let _ = h.call(l, HOST, Args(vec![Value::str(&s.join("  "))]));
            Ok(vec![])
        }
        ("", "type") => {
            if a.0.is_empty() {
                return a.wrong(0, "value");
            }
            Ok(vec![Value::str(a.0[0].kind())])
        }
        ("", "tostring") => {
            let s = l.show(h, &a.get(0))?;
            Ok(vec![l.string(&s)])
        }
        ("", "tonumber") => Ok(vec![if a.has(1) {
            let base = a.int(1)?.clamp(2, 36) as u32;
            match i64::from_str_radix(a.text(0)?.trim(), base) {
                Ok(n) => Value::Num(n as f64),
                Err(_) => Value::Nil,
            }
        } else {
            a.get(0).num().map_or(Value::Nil, Value::Num)
        }]),
        ("", "next") => match a.table(0)?.borrow().next(&a.get(1)) {
            Some(Some((k, v))) => Ok(vec![k, v]),
            Some(None) => Ok(vec![Value::Nil]),
            None => Err("'next' was asked of a key that is not in the table".into()),
        },
        ("", "pairs") => {
            if !matches!(a.get(0), Value::Table(_)) {
                return a.wrong(0, "table");
            }
            Ok(vec![Value::Native(id("", "next")), a.get(0), Value::Nil])
        }
        ("", "ipairs") => {
            if !matches!(a.get(0), Value::Table(_)) {
                return a.wrong(0, "table");
            }
            let step = Value::Native(NAMES.len() as u16 - 1);
            Ok(vec![step, a.get(0), Value::Num(0.0)])
        }
        ("", "(ipairs)") => {
            let k = Value::Num(a.num(1)? + 1.0);
            let v = l.index(h, &a.get(0), &k)?;
            Ok(if v.is_nil() {
                vec![Value::Nil]
            } else {
                vec![k, v]
            })
        }
        ("", "error") => Err(Oops {
            what: a.get(0),
            fatal: false,
        }),
        ("", "assert") => {
            if a.get(0).truthy() {
                return Ok(a.0);
            }
            Err(Oops {
                what: if a.has(1) {
                    a.get(1)
                } else {
                    Value::str("something asserted was not so")
                },
                fatal: false,
            })
        }
        ("", "select") => {
            if let Value::Str(s) = a.get(0) {
                if &*s == "#" {
                    return n(a.0.len() as f64 - 1.0);
                }
            }
            let i = a.int(0)?;
            let len = a.0.len() - 1;
            let i = if i < 0 { len as i64 + i + 1 } else { i };
            if i < 1 {
                return Err("argument 1 is out of range".into());
            }
            Ok(a.0.into_iter().skip(i as usize).collect())
        }
        ("" | "table", "unpack") => {
            let t = a.table(0)?;
            let t = t.borrow();
            let (i, j) = (a.int_or(1, 1)?, a.int_or(2, t.len() as i64)?);
            if j - i >= 10_000 {
                return Err("too many values to unpack".into());
            }
            Ok((i..=j).map(|k| t.get(&Value::Num(k as f64))).collect())
        }
        ("table", "pack") => {
            let len = a.0.len();
            let t = l.list(a.0);
            if let Value::Table(t) = &t {
                t.borrow_mut().sets("n", Value::Num(len as f64));
            }
            Ok(vec![t])
        }
        ("", "setmetatable") => {
            let t = a.table(0)?;
            t.borrow_mut().meta = if a.has(1) { Some(a.table(1)?) } else { None };
            Ok(vec![a.get(0)])
        }
        ("", "getmetatable") => Ok(vec![match a.get(0) {
            Value::Table(t) => t.borrow().meta.clone().map_or(Value::Nil, Value::Table),
            _ => Value::Nil,
        }]),
        ("", "rawget") => Ok(vec![a.table(0)?.borrow().get(&a.get(1))]),
        ("", "rawset") => {
            if a.get(1).is_nil() || a.get(1).num().is_some_and(|n| n.is_nan()) {
                return Err("that cannot be a table's key".into());
            }
            l.room -= 100;
            a.table(0)?.borrow_mut().set(a.get(1), a.get(2));
            Ok(vec![a.get(0)])
        }
        ("", "rawequal") => Ok(vec![Value::Bool(a.get(0) == a.get(1))]),
        ("", "rawlen") => match a.get(0) {
            Value::Str(s) => n(s.len() as f64),
            _ => n(a.table(0)?.borrow().len() as f64),
        },

        ("coroutine", "create") => Ok(vec![Value::Thread(l.thread(a.func(0)?))]),
        ("coroutine", "wrap") => Ok(vec![Value::Wrap(l.thread(a.func(0)?))]),
        ("coroutine", "status") => match a.get(0) {
            Value::Thread(t) => Ok(vec![Value::str(l.status(&t))]),
            _ => a.wrong(0, "coroutine"),
        },
        ("coroutine", "isyieldable") => Ok(vec![Value::Bool(l.may_yield())]),

        ("table", "insert") => {
            let t = a.table(0)?;
            let mut t = t.borrow_mut();
            let len = t.len();
            l.room -= 24;
            if a.0.len() < 3 {
                let v = a.get(1);
                if !v.is_nil() {
                    t.set(Value::Num(len as f64 + 1.0), v);
                }
                return Ok(vec![]);
            }
            let i = a.int(1)?;
            if i < 1 || i > len as i64 + 1 {
                return Err("argument 2 is outside the list".into());
            }
            l.fuel -= len as i64 / 8;
            let v = a.get(2);
            if i as usize == len + 1 {
                t.set(Value::Num(i as f64), v);
            } else if !v.is_nil() {
                let last = t.list[len - 1].clone();
                t.list.insert(i as usize - 1, v);
                t.list.pop();
                t.set(Value::Num(len as f64 + 1.0), last);
            }
            Ok(vec![])
        }
        ("table", "remove") => {
            let t = a.table(0)?;
            let mut t = t.borrow_mut();
            let len = t.len();
            let i = a.int_or(1, len as i64)?;
            l.fuel -= len as i64 / 8;
            if i < 1 || i > len as i64 {
                return Ok(vec![Value::Nil]);
            }
            let v = t.list.remove(i as usize - 1);
            while matches!(t.list.last(), Some(Value::Nil)) {
                t.list.pop();
            }
            Ok(vec![v])
        }
        ("table", "concat") => {
            let t = a.table(0)?;
            let sep = if a.has(1) { a.text(1)? } else { "".into() };
            let t = t.borrow();
            let (i, j) = (a.int_or(2, 1)?, a.int_or(3, t.len() as i64)?);
            let mut s = String::new();
            for k in i..=j {
                if k > i {
                    s.push_str(&sep);
                }
                match t.get(&Value::Num(k as f64)) {
                    v @ (Value::Str(_) | Value::Num(_)) => s.push_str(&v.show()),
                    v => {
                        return Err(
                            format!("item {k} of the list is a {}, not words", v.kind()).into()
                        )
                    }
                }
                if s.len() > 1 << 20 {
                    return Err("that string is too long".into());
                }
            }
            Ok(vec![l.string(&s)])
        }
        ("table", "sort") => {
            let t = a.table(0)?;
            let by = if a.has(1) { Some(a.func(1)?) } else { None };
            let v = t.borrow().list.clone();
            let v = sorted(l, h, v, &by)?;
            let mut t = t.borrow_mut();
            for (i, x) in v.into_iter().enumerate() {
                t.set(Value::Num(i as f64 + 1.0), x);
            }
            Ok(vec![])
        }

        ("string", "len") => n(a.text(0)?.len() as f64),
        ("string", "sub") => {
            let s = a.text(0)?;
            let (i, j) = (
                at(a.int_or(1, 1)?, s.len()).max(1),
                at(a.int_or(2, -1)?, s.len()).min(s.len() as i64),
            );
            Ok(vec![if i > j {
                Value::str("")
            } else {
                let t = bytes(&s.as_bytes()[i as usize - 1..j as usize]).into_owned();
                l.string(&t)
            }])
        }
        ("string", "upper") => Ok(vec![l.string(&a.text(0)?.to_uppercase())]),
        ("string", "lower") => Ok(vec![l.string(&a.text(0)?.to_lowercase())]),
        ("string", "reverse") => {
            let s: String = a.text(0)?.chars().rev().collect();
            Ok(vec![l.string(&s)])
        }
        ("string", "rep") => {
            let (s, k) = (a.text(0)?, a.int(1)?.max(0) as usize);
            let sep = if a.has(2) { a.text(2)? } else { "".into() };
            if (s.len() + sep.len()).saturating_mul(k) > 1 << 20 {
                return Err("that string is too long".into());
            }
            let r = vec![&*s; k].join(&sep);
            Ok(vec![l.string(&r)])
        }
        ("string", "byte") => {
            let s = a.text(0)?;
            let i = a.int_or(1, 1)?;
            let j = a.int_or(2, i)?;
            let (i, j) = (at(i, s.len()).max(1), at(j, s.len()).min(s.len() as i64));
            Ok((i..=j)
                .take(1000)
                .map(|k| Value::Num(s.as_bytes()[k as usize - 1] as f64))
                .collect())
        }
        ("string", "char") => {
            let mut b = vec![];
            for i in 0..a.0.len() {
                b.push(a.int(i)?.clamp(0, 255) as u8);
            }
            Ok(vec![l.string(&bytes(&b))])
        }
        ("string", "format") => {
            let s = format(l, h, &a)?;
            Ok(vec![l.string(&s)])
        }
        ("string", "find" | "match") => {
            let (s, p) = (a.text(0)?, a.text(1)?);
            let from = at(a.int_or(2, 1)?, s.len()).max(1) as usize - 1;
            if from > s.len() {
                return Ok(vec![Value::Nil]);
            }
            let find = name == "find";
            if find && (a.get(3).truthy() || !p.bytes().any(|c| b"^$*+?.([%-".contains(&c))) {
                l.fuel -= s.len() as i64 / 16;
                return Ok(match pat::plain(&s.as_bytes()[from..], p.as_bytes()) {
                    Some(k) => vec![
                        Value::Num((from + k + 1) as f64),
                        Value::Num((from + k + p.len()) as f64),
                    ],
                    None => vec![Value::Nil],
                });
            }
            let Some((i, j, caps)) = pat::search(&s, &p, from, &mut l.fuel)? else {
                return Ok(vec![Value::Nil]);
            };
            let mut v = vec![];
            if find {
                v = vec![Value::Num(i as f64 + 1.0), Value::Num(j as f64)];
                v.extend(caps);
            } else if caps.is_empty() {
                v.push(Value::str(&bytes(&s.as_bytes()[i..j])));
            } else {
                v = caps;
            }
            Ok(v)
        }
        ("string", "gsub") => gsub(l, h, &a),

        ("math", "abs") => n(a.num(0)?.abs()),
        ("math", "ceil") => n(a.num(0)?.ceil()),
        ("math", "floor") => n(a.num(0)?.floor()),
        ("math", "sqrt") => n(a.num(0)?.sqrt()),
        ("math", "sin") => n(a.num(0)?.sin()),
        ("math", "cos") => n(a.num(0)?.cos()),
        ("math", "tan") => n(a.num(0)?.tan()),
        ("math", "exp") => n(a.num(0)?.exp()),
        ("math", "atan") => n(a.num(0)?.atan2(if a.has(1) { a.num(1)? } else { 1.0 })),
        ("math", "log") => {
            let x = a.num(0)?.ln();
            n(if a.has(1) { x / a.num(1)?.ln() } else { x })
        }
        ("math", "max" | "min") => {
            let mut m = a.num(0)?;
            for i in 1..a.0.len() {
                let x = a.num(i)?;
                if (x > m) == (name == "max") && x != m {
                    m = x;
                }
            }
            n(m)
        }
        ("math", "fmod") => n(a.num(0)? % a.num(1)?),
        ("math", "modf") => {
            let x = a.num(0)?;
            Ok(vec![Value::Num(x.trunc()), Value::Num(x.fract())])
        }
        ("math", "random") => {
            let r = l.random();
            if !a.has(0) {
                return n(r);
            }
            let (lo, hi) = if a.has(1) {
                (a.int(0)?, a.int(1)?)
            } else {
                (1, a.int(0)?)
            };
            if hi < lo {
                return Err("there is nothing between those to choose from".into());
            }
            n((lo as f64 + (r * (hi - lo + 1) as f64).floor()).min(hi as f64))
        }
        _ => Err("there is no such function".into()),
    }
}

/// Merge sort, so that a script's odd idea of order does no harm.
fn sorted(l: &mut Lua, h: &mut dyn Host, mut v: Vec<Value>, by: &Option<Value>) -> Res<Vec<Value>> {
    if v.len() < 2 {
        return Ok(v);
    }
    let b = v.split_off(v.len() / 2);
    let a = sorted(l, h, v, by)?;
    let b = sorted(l, h, b, by)?;
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut a, mut b) = (a.into_iter().peekable(), b.into_iter().peekable());
    while let (Some(x), Some(y)) = (a.peek(), b.peek()) {
        l.fuel -= 2;
        // the second goes first only if it is less
        let less = match by {
            Some(f) => {
                let r = l.ask(h, f.clone(), vec![y.clone(), x.clone()])?;
                r.first().is_some_and(|v| v.truthy())
            }
            None => l.less(h, y, x, false)?.truthy(),
        };
        out.extend(if less { b.next() } else { a.next() });
    }
    out.extend(a);
    out.extend(b);
    Ok(out)
}

fn gsub(l: &mut Lua, h: &mut dyn Host, a: &Args) -> Res<Vec<Value>> {
    let (s, p) = (a.text(0)?, a.text(1)?);
    let by = a.get(2);
    if !matches!(by, Value::Str(_) | Value::Num(_) | Value::Table(_)) && !by.callable() {
        return a.wrong(2, "string, a table or a function");
    }
    let max = a.int_or(3, i64::MAX)?;
    let b = s.as_bytes();
    let mut out: Vec<u8> = vec![];
    let (mut i, mut count) = (0, 0);
    while count < max {
        let Some((x, y, caps)) = pat::search(&s, &p, i, &mut l.fuel)? else {
            break;
        };
        out.extend(&b[i..x]);
        let whole = Value::str(&bytes(&b[x..y]));
        let first = caps.first().cloned().unwrap_or(whole.clone());
        let r = match &by {
            Value::Table(_) => l.index(h, &by, &first)?,
            f if f.callable() => {
                let args = if caps.is_empty() {
                    vec![whole.clone()]
                } else {
                    caps
                };
                let r = l.ask(h, by.clone(), args)?;
                r.into_iter().next().unwrap_or_default()
            }
            t => {
                let t = t.show();
                let mut r = String::new();
                let mut c = t.chars();
                while let Some(ch) = c.next() {
                    if ch != '%' {
                        r.push(ch);
                        continue;
                    }
                    match c.next() {
                        Some('0') => r.push_str(&whole.show()),
                        Some('1') => r.push_str(&first.show()),
                        Some(d @ '2'..='9') => match caps.get(d as usize - '1' as usize) {
                            Some(v) => r.push_str(&v.show()),
                            None => return Err("there is no such capture".into()),
                        },
                        Some('%') => r.push('%'),
                        _ => return Err("a '%' in what is put in wants a digit after it".into()),
                    }
                }
                Value::str(&r)
            }
        };
        match r {
            Value::Nil | Value::Bool(false) => out.extend(&b[x..y]),
            v @ (Value::Str(_) | Value::Num(_)) => out.extend(v.show().as_bytes()),
            v => return Err(format!("a {} cannot be put into a string", v.kind()).into()),
        }
        count += 1;
        if out.len() > 1 << 20 {
            return Err("that string is too long".into());
        }
        if y > x {
            i = y;
        } else {
            // (nothing matched here: on by one)
            if y < b.len() {
                out.push(b[y]);
            }
            i = y + 1;
        }
        if i > b.len() || p.starts_with('^') {
            break;
        }
    }
    if i < b.len() {
        out.extend(&b[i..]);
    }
    let r = l.string(&bytes(&out));
    Ok(vec![r, Value::Num(count as f64)])
}

/// `%g`: the shorter of plain and with an exponent, to `p` figures.
pub(super) fn fmt_g(x: f64, p: usize) -> String {
    if x == 0.0 {
        return "0".into();
    }
    let p = p.max(1);
    let e = format!("{:.*e}", p - 1, x);
    let (m, x10) = e.split_once('e').unwrap_or((&e, "0"));
    let x10: i32 = x10.parse().unwrap_or(0);
    let trim = |s: &str| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if x10 < -4 || x10 >= p as i32 {
        let sign = if x10 < 0 { '-' } else { '+' };
        format!("{}e{sign}{:02}", trim(m), x10.abs())
    } else {
        trim(&format!("{:.*}", (p as i32 - 1 - x10).max(0) as usize, x))
    }
}

fn format(l: &mut Lua, h: &mut dyn Host, a: &Args) -> Res<String> {
    let f = a.text(0)?;
    let mut out = String::new();
    let mut c = f.chars().peekable();
    let mut i = 0;
    while let Some(ch) = c.next() {
        if ch != '%' {
            out.push(ch);
            continue;
        }
        if c.peek() == Some(&'%') {
            c.next();
            out.push('%');
            continue;
        }
        let (mut left, mut zero, mut plus) = (false, false, false);
        while let Some(x @ ('-' | '0' | '+' | ' ' | '#')) = c.peek().copied() {
            left |= x == '-';
            zero |= x == '0';
            plus |= x == '+';
            c.next();
        }
        let num = |c: &mut std::iter::Peekable<std::str::Chars>| {
            let mut n = 0;
            while let Some(d) = c.peek().and_then(|d| d.to_digit(10)) {
                n = (n * 10 + d as usize).min(99);
                c.next();
            }
            n
        };
        let wide = num(&mut c);
        let prec = if c.peek() == Some(&'.') {
            c.next();
            Some(num(&mut c))
        } else {
            None
        };
        i += 1;
        let sign = |s: String, x: f64| if plus && x >= 0.0 { format!("+{s}") } else { s };
        let (s, number) = match c.next() {
            Some('d' | 'i' | 'u') => {
                let x = a.num(i)?.floor();
                (sign(format!("{}", x as i64), x), true)
            }
            Some('f' | 'F') => {
                let x = a.num(i)?;
                (sign(format!("{:.*}", prec.unwrap_or(6), x), x), true)
            }
            Some('g' | 'G' | 'e') => {
                let x = a.num(i)?;
                (sign(fmt_g(x, prec.unwrap_or(6)), x), true)
            }
            Some('x') => (format!("{:x}", a.int(i)?), true),
            Some('X') => (format!("{:X}", a.int(i)?), true),
            Some('c') => (bytes(&[a.int(i)? as u8]).into_owned(), false),
            Some('q') => (format!("{:?}", a.text(i)?), false),
            Some('s') => {
                if a.0.len() <= i {
                    return a.wrong(i, "value");
                }
                let s = l.show(h, &a.get(i))?;
                (
                    match prec {
                        Some(p) => s.chars().take(p).collect(),
                        None => s,
                    },
                    false,
                )
            }
            _ => return Err("there is no such format after a '%'".into()),
        };
        let pad = wide.saturating_sub(s.chars().count());
        if left {
            out.push_str(&s);
            out.extend(std::iter::repeat_n(' ', pad));
        } else if zero && number {
            let (sg, d) = match s.strip_prefix(['-', '+']) {
                Some(d) => (&s[..1], d),
                None => ("", &s[..]),
            };
            out.push_str(sg);
            out.extend(std::iter::repeat_n('0', pad));
            out.push_str(d);
        } else {
            out.extend(std::iter::repeat_n(' ', pad));
            out.push_str(&s);
        }
    }
    Ok(out)
}
