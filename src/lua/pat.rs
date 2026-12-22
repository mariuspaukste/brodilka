//! Lua's patterns: `%a+`, `(%d+)`, `[^,]*` and the like. Each step taken is
//! paid for, so one that tries for ever is stopped with the script.
use super::{Oops, Res, Value};

/// a pair's end not found yet, and a capture of a place
const OPEN: isize = -1;
const PLACE: isize = -2;

struct Match<'a> {
    s: &'a [u8],
    p: &'a [u8],
    caps: Vec<(usize, isize)>,
    fuel: &'a mut i64,
    deep: usize,
}

pub fn plain(s: &[u8], p: &[u8]) -> Option<usize> {
    if p.is_empty() {
        return Some(0);
    }
    s.windows(p.len()).position(|w| w == p)
}

/// The first match from `from` on: where it begins and ends, and what its
/// brackets caught.
#[allow(clippy::type_complexity)]
pub fn search(
    s: &str,
    p: &str,
    from: usize,
    fuel: &mut i64,
) -> Res<Option<(usize, usize, Vec<Value>)>> {
    let anchor = p.starts_with('^');
    let mut m = Match {
        s: s.as_bytes(),
        p: &p.as_bytes()[anchor as usize..],
        caps: vec![],
        fuel,
        deep: 0,
    };
    for i in from..=s.len() {
        m.caps.clear();
        if let Some(e) = m.at(i, 0)? {
            let caps = (m.caps.iter())
                .map(|&(a, n)| match n {
                    PLACE => Ok(Value::Num(a as f64 + 1.0)),
                    OPEN => Err(Oops::new("a '(' in the pattern is never closed")),
                    n => Ok(Value::str(&String::from_utf8_lossy(
                        &m.s[a..a + n as usize],
                    ))),
                })
                .collect::<Res<_>>()?;
            return Ok(Some((i, e, caps)));
        }
        if anchor {
            break;
        }
    }
    Ok(None)
}

fn class(c: u8, cl: u8) -> bool {
    let y = match cl.to_ascii_lowercase() {
        b'a' => c.is_ascii_alphabetic(),
        b'd' => c.is_ascii_digit(),
        b'l' => c.is_ascii_lowercase(),
        b's' => c.is_ascii_whitespace() || c == 11,
        b'u' => c.is_ascii_uppercase(),
        b'w' => c.is_ascii_alphanumeric(),
        b'x' => c.is_ascii_hexdigit(),
        b'p' => c.is_ascii_punctuation(),
        b'c' => c.is_ascii_control(),
        b'g' => c.is_ascii_graphic(),
        _ => return cl == c,
    };
    y != cl.is_ascii_uppercase()
}

impl Match<'_> {
    /// Past the single thing of the pattern at `p`.
    fn past(&self, p: usize) -> Res<usize> {
        let c = self.p[p];
        let mut q = p + 1;
        if c == b'%' {
            if q >= self.p.len() {
                return Err("a pattern cannot end in '%'".into());
            }
            return Ok(q + 1);
        }
        if c == b'[' {
            if self.p.get(q) == Some(&b'^') {
                q += 1;
            }
            let first = q;
            loop {
                match self.p.get(q) {
                    None => return Err("a '[' in the pattern is never closed".into()),
                    Some(b']') if q > first => return Ok(q + 1),
                    Some(b'%') => q += 2,
                    _ => q += 1,
                }
            }
        }
        Ok(q)
    }
    fn set(&self, c: u8, p: usize, end: usize) -> bool {
        // from the '[' to its ']'
        let mut p = p + 1;
        let not = self.p[p] == b'^';
        p += not as usize;
        while p < end - 1 {
            if self.p[p] == b'%' {
                if class(c, self.p[p + 1]) {
                    return !not;
                }
                p += 2;
            } else if p + 2 < end - 1 && self.p[p + 1] == b'-' {
                if (self.p[p]..=self.p[p + 2]).contains(&c) {
                    return !not;
                }
                p += 3;
            } else {
                if self.p[p] == c {
                    return !not;
                }
                p += 1;
            }
        }
        not
    }
    fn one(&self, i: usize, p: usize, end: usize) -> bool {
        let Some(&c) = self.s.get(i) else {
            return false;
        };
        match self.p[p] {
            b'.' => true,
            b'%' => class(c, self.p[p + 1]),
            b'[' => self.set(c, p, end),
            k => k == c,
        }
    }

    fn at(&mut self, i: usize, p: usize) -> Res<Option<usize>> {
        self.deep += 1;
        if self.deep > 180 {
            self.deep = 0;
            return Err("that pattern is too much for this string".into());
        }
        let r = self.at_(i, p);
        self.deep = self.deep.saturating_sub(1);
        r
    }
    fn at_(&mut self, mut i: usize, mut p: usize) -> Res<Option<usize>> {
        loop {
            *self.fuel -= 1;
            if *self.fuel < 0 {
                return Err(Oops::fatal("it ran too long (matching a pattern)"));
            }
            if p == self.p.len() {
                return Ok(Some(i));
            }
            match self.p[p] {
                b'(' => {
                    let place = self.p.get(p + 1) == Some(&b')');
                    self.caps.push((i, if place { PLACE } else { OPEN }));
                    let r = self.at(i, p + 1 + place as usize)?;
                    if r.is_none() {
                        self.caps.pop();
                    }
                    return Ok(r);
                }
                b')' => {
                    let Some(k) = self.caps.iter().rposition(|c| c.1 == OPEN) else {
                        return Err("a ')' in the pattern that nothing opened".into());
                    };
                    self.caps[k].1 = (i - self.caps[k].0) as isize;
                    let r = self.at(i, p + 1)?;
                    if r.is_none() {
                        self.caps[k].1 = OPEN;
                    }
                    return Ok(r);
                }
                b'$' if p + 1 == self.p.len() => {
                    return Ok((i == self.s.len()).then_some(i));
                }
                b'%' if self.p.get(p + 1) == Some(&b'b') => {
                    let (Some(&a), Some(&b)) = (self.p.get(p + 2), self.p.get(p + 3)) else {
                        return Err("'%b' wants two signs after it".into());
                    };
                    if self.s.get(i) != Some(&a) {
                        return Ok(None);
                    }
                    let (mut n, mut j) = (1, i + 1);
                    while n > 0 {
                        match self.s.get(j) {
                            None => return Ok(None),
                            Some(c) if *c == b => n -= 1,
                            Some(c) if *c == a => n += 1,
                            _ => {}
                        }
                        j += 1;
                    }
                    (i, p) = (j, p + 4);
                    continue;
                }
                b'%' if self.p.get(p + 1) == Some(&b'f') => {
                    p += 2;
                    if self.p.get(p) != Some(&b'[') {
                        return Err("'%f' wants a set after it".into());
                    }
                    let end = self.past(p)?;
                    let was = if i == 0 { 0 } else { self.s[i - 1] };
                    let now = self.s.get(i).copied().unwrap_or(0);
                    if self.set(was, p, end) || !self.set(now, p, end) {
                        return Ok(None);
                    }
                    p = end;
                    continue;
                }
                b'%' if self.p.get(p + 1).is_some_and(|c| c.is_ascii_digit()) => {
                    let k = (self.p[p + 1] - b'0') as usize;
                    let Some(&(a, n)) = self.caps.get(k.wrapping_sub(1)).filter(|c| c.1 >= 0)
                    else {
                        return Err("there is no such capture".into());
                    };
                    let t = &self.s[a..a + n as usize];
                    if !self.s[i..].starts_with(t) {
                        return Ok(None);
                    }
                    (i, p) = (i + t.len(), p + 2);
                    continue;
                }
                _ => {}
            }
            let end = self.past(p)?;
            match self.p.get(end) {
                Some(b'?') => {
                    if self.one(i, p, end) {
                        if let Some(e) = self.at(i + 1, end + 1)? {
                            return Ok(Some(e));
                        }
                    }
                    p = end + 1;
                }
                Some(q @ (b'*' | b'+')) => {
                    let mut n = 0;
                    while self.one(i + n, p, end) {
                        n += 1;
                    }
                    *self.fuel -= n as i64 / 4;
                    let low = (*q == b'+') as usize;
                    loop {
                        if n < low {
                            return Ok(None);
                        }
                        if let Some(e) = self.at(i + n, end + 1)? {
                            return Ok(Some(e));
                        }
                        if n == 0 {
                            return Ok(None);
                        }
                        n -= 1;
                    }
                }
                Some(b'-') => loop {
                    if let Some(e) = self.at(i, end + 1)? {
                        return Ok(Some(e));
                    }
                    if !self.one(i, p, end) {
                        return Ok(None);
                    }
                    i += 1;
                },
                _ => {
                    if !self.one(i, p, end) {
                        return Ok(None);
                    }
                    (i, p) = (i + 1, end);
                }
            }
        }
    }
}
