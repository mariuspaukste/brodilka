use super::*;

/// Run a script and have what it returns, shown.
fn run(s: &str) -> Result<String, String> {
    let mut l = Lua::new(7);
    let f = l.load(s)?;
    let mut co = l.start(f);
    match l.resume(&mut Nobody, &mut co, vec![])? {
        Out::Done(v) => Ok(v.iter().map(|v| v.show()).collect::<Vec<_>>().join(" ")),
        Out::Wait(_) => Err("waits".into()),
    }
}
#[track_caller]
fn is(s: &str, want: &str) {
    assert_eq!(run(s).as_deref(), Ok(want), "{s}");
}
#[track_caller]
fn fails(s: &str, want: &str) {
    let e = run(s).expect_err(s);
    assert!(e.contains(want), "{s}\n  gave: {e}\n  not:  {want}");
}

#[test]
fn numbers_and_strings() {
    is(
        "return 1+2*3^2, 7//2, -7//2, -7%3, 7%-3, 2^-1, 1/4",
        "19 3 -4 2 -2 0.5 0.25",
    );
    is(
        "return -2^2, not nil == true, 1 .. 2, 'a'..'b'..'c'",
        "-4 true 12 abc",
    );
    is(
        "return 10/2, 1e3, 0xff, .5, 3 % math.huge, 1e100",
        "5 1000 255 0.5 3 1e+100",
    );
    is(
        "return '10'+5, 1 < 2, 'a' < 'b', 2 <= 2, 1 ~= 1, 'x' == 'x'",
        "15 true true true false true",
    );
    is(
        r#"return 'a\n\65\x42\u{43}\z   d', #'héy', [[
long]], [==[a]]b]==]"#,
        "a\nABCd 4 long a]]b",
    );
    is(
        "return 0.1+0.2, 100000000000000, 1/3, -0.0 == 0",
        "0.3 100000000000000 0.33333333333333 true",
    );
    is(
        "return 1 and 2, nil and 1, nil or 'x', false or nil, 1 or error('no')",
        "2 nil x nil 1",
    );
    is("--[[ a\n comment ]] return 1 -- and\n --[==[ x ]==]", "1");
}
#[test]
fn locals_loops_and_blocks() {
    is(
        "local a, b, c = 1, 2 local a = a + 1 do local b = 9 a = a + b end return a, b, c",
        "11 2 nil",
    );
    is(
        "local s = 0 for i = 1, 10 do if i == 5 then break end s = s + i end return s",
        "10",
    );
    is(
        "local s = '' for i = 10, 1, -3 do s = s .. i .. ' ' end return s",
        "10 7 4 1 ",
    );
    is(
        "local n = 0 while true do n = n + 1 local x = n if x > 6 then break end end return n",
        "7",
    );
    is(
        "local n = 0 repeat local done = n >= 3 n = n + 1 until done return n",
        "4",
    );
    is("for i = 3, 1 do error('no') end local t = {} for i = 1, 3 do for j = 1, 3 do if j == 2 then break end t[#t+1] = i*10+j end end return #t, t[3]", "3 31");
    is("local a, b, c = (function() return 1, 2, 3 end)() local d = (function() return 1, 2 end)(), 5 return a+b+c, d", "6 1");
    is(
        "local t = {1, 2} local i = 1 i, t[i] = i + 1, 20 return i, t[1], t[2]",
        "2 20 2",
    );
    is("local a, b = 1, 2 a, b = b, a return a, b", "2 1");
    is(
        "local t = {{}, {}} t[1].x, t[2].y, z = 1, 2, 3 return t[1].x, t[2].y, z",
        "1 2 3",
    );
    is(
        "if false then return 1 elseif nil then return 2 else return 3 end",
        "3",
    );
}
#[test]
fn functions_and_closures() {
    is(
        "local function f(n) if n < 2 then return n end return f(n-1) + f(n-2) end return f(15)",
        "610",
    );
    is("local function c() local n = 0 return function() n = n + 1 return n end end local a, b = c(), c() a() a() return a(), b()", "3 1");
    is("local f = {} for i = 1, 3 do f[i] = function() i = i + 10 return i end end return f[1](), f[1](), f[2]()", "11 21 12");
    is("local function f(...) local a, b = ... return select('#', ...), a, b, ... end return f(5, nil, 7)", "3 5 nil 5 nil 7");
    is(
        "local function f(...) return {...} end return #f(1, 2, 3), (f(4))[1]",
        "3 4",
    );
    is("local o = {n = 1} function o:add(k) self.n = self.n + k return self end return o:add(2):add(3).n", "6");
    is("local a = {b = {}} function a.b.c(x) return x end function a.b:d() return self == a.b end return a.b.c(1), a.b:d()", "1 true");
    is("return (function(a, b) return b, a end)(1)", "nil 1");
    is("local function up() local x = 1 local function g() local function h() x = x + 1 return x end return h end return g()(), x end return up()", "2 2");
    is(
        "local x = 1 local function f() return x end x = 5 return f()",
        "5",
    );
    is("return ('x'):rep(3), #'abc', ('%d'):format(3.0)", "xxx 3 3");
}
#[test]
fn tables_and_what_goes_through_them() {
    is("local t = {1, 2, nil, 4, x = 5, ['y z'] = 6, [10] = 7} return #t >= 2, t.x, t['y z'], t[10]", "true 5 6 7");
    is(
        "local t = {} for i = 1, 100 do t[i] = i end t[#t] = nil return #t",
        "99",
    );
    is("local s = '' for k, v in pairs({a = 1, b = 2, 9, 8}) do s = s .. k .. v .. ' ' end return s", "19 28 a1 b2 ");
    is(
        "local t = {a = 1, b = 2, c = 3} for k in pairs(t) do t[k] = nil end return next(t)",
        "nil",
    );
    is(
        "local s = 0 for i, v in ipairs({1, 2, nil, 4}) do s = s + v end return s",
        "3",
    );
    is("local t = {3, 1, 2} table.sort(t) table.insert(t, 9) table.insert(t, 1, 0) return table.concat(t, ','), table.remove(t), table.remove(t, 1), #t", "0,1,2,3,9 9 0 3");
    is(
        "local t = {5, 2, 8} table.sort(t, function(a, b) return a > b end) return unpack(t)",
        "8 5 2",
    );
    is(
        "local t = {[3] = 'c', [2] = 'b'} t[1] = 'a' return #t, table.concat(t)",
        "3 abc",
    );
    is("local t = {[1.0] = 'x'} return t[1], t[2^0]", "x x");
    is(
        "return #{(function() return 1, 2, 3 end)()}, #{(function() return 1, 2, 3 end)(), 5}",
        "3 2",
    );
}
#[test]
fn metatables() {
    is("local V = {} V.__index = V V.__add = function(a, b) return setmetatable({x = a.x + b.x}, V) end V.__tostring = function(v) return 'V' .. v.x end V.__eq = function(a, b) return a.x == b.x end V.__lt = function(a, b) return a.x < b.x end function V.new(x) return setmetatable({x = x}, V) end function V:twice() return self.x * 2 end local a, b = V.new(1), V.new(2) return tostring(a + b), a == V.new(1), a < b, b:twice(), a ~= b", "V3 true true 4 true");
    is("local t = setmetatable({}, {__index = function(t, k) return k .. '!' end, __newindex = function(t, k, v) rawset(t, k, v * 2) end, __call = function(self, a) return a + 1 end}) t.x = 4 return t.hey, t.x, t(1)", "hey! 8 2");
}
#[test]
fn threads_stop_and_go_on() {
    is("local co = coroutine.create(function(a) local b = coroutine.yield(a + 1) local c = coroutine.yield(b * 2) return 'end', c end) local r = {} for _, v in ipairs({1, 10, 'x', 0}) do local ok, x, y = coroutine.resume(co, v) r[#r+1] = tostring(ok) .. ':' .. tostring(x) end return table.concat(r, ' '), coroutine.status(co)", "true:2 true:20 true:end false:that coroutine is over dead");
    is("local g = coroutine.wrap(function() for i = 1, 3 do coroutine.yield(i) end end) local s = 0 for i in g do s = s + i end return s", "6");
    is("local co = coroutine.wrap(function() local ok, e = pcall(function() coroutine.yield(1) error('bad') end) coroutine.yield(e) return 'over' end) return co(), co(), co()", "1 line 1: bad over");
    is("local co = coroutine.create(function() error({code = 5}) end) local ok, e = coroutine.resume(co) return ok, e.code", "false 5");
    fails("coroutine.yield(1)", "not in a coroutine");
}
#[test]
fn errors_are_told_with_their_line() {
    fails(
        "local x = {}\nlocal y = x.z.w",
        "line 2: 'z' is nil, so it has no '.w'",
    );
    fails("\n\nfoo(1)", "line 3: there is no function 'foo'");
    fails("return 1 + {}", "line 1: cannot reckon with a table");
    fails("return {} .. 'x'", "cannot join a table");
    fails("return 1 < 'x'", "cannot tell the greater");
    fails("error('oh dear')", "line 1: oh dear");
    fails(
        "if x then\nreturn 1",
        "line 2: 'end' (for the 'if' on line 1) was looked for, not the end of the script",
    );
    fails("x = = 1", "line 1: a value was looked for, not '='");
    fails("say 'hi' there", "line 1");
    fails("x = \u{201c}hi\u{201d}", "curled quotation mark");
    fails("local s = 'abc", "never closed");
    fails("for i in 5 do end", "goes through pairs");
    fails(
        "local function f() return f() + 1 end f()",
        "calls within calls",
    );
    fails("goto x", "no 'goto'");
    is("local ok, e = pcall(error, 'x') local ok2, e2 = pcall(function() local a = nil; return a.b end) return ok, e, ok2, e2", "false x false line 1: this is nil, so it has no '.b'");
    is(
        "return pcall(function(...) return ... end, 1, 2)",
        "true 1 2",
    );
    is(
        "return select(2, pcall(pcall)), (pcall(pcall, error, 1))",
        "argument 1 should be a function, not nothing true",
    );
}
#[test]
fn nothing_runs_for_ever() {
    fails("while true do end", "ran too long");
    fails(
        "while true do pcall(function() while true do end end) end",
        "ran too long",
    );
    fails("local s = 'x' while true do s = s .. s end", "too long");
    fails(
        "local t = {} while true do t[#t+1] = {('x'):rep(1000)} end",
        "too much memory",
    );
    fails(
        "return ('a'):rep(60):find(('a?'):rep(60) .. ('a'):rep(60))",
        "it ran too long",
    );
    fails("local t = setmetatable({}, {}) getmetatable(t).__index = function(t, k) return t[k] end return t.x", "calls within calls");
    fails(
        "coroutine.wrap(function() while true do end end)()",
        "ran too long",
    );
    let deep = "(".repeat(5000);
    fails(&format!("return {deep}1"), "nested too deep");
}
#[test]
fn patterns() {
    is(
        "return ('hello world'):find('o w'), ('hello'):find('l+'), ('a.b'):find('.', 1, true)",
        "5 3 2 2",
    );
    is(
        "return ('key = val'):match('^(%w+)%s*=%s*(%w+)$')",
        "key val",
    );
    is("return ('  trim  '):match('^%s*(.-)%s*$') .. '|', ('f(a(b)c)d'):match('%b()'), ('2026-12-22'):match('(%d+)-(%d+)')", "trim| (a(b)c) 2026 12");
    is("return ('hello'):gsub('l', 'L'), (('abc'):gsub('%w', '%0%0')), (('$x $y'):gsub('%$(%w)', {x = 1})), (('ab'):gsub('', '-'))", "heLLo aabbcc 1 $y -a-b-");
    is("return (('one two'):gsub('(%w+) (%w+)', '%2 %1')), (('abc'):gsub('.', function(c) return c:upper() .. '.' end))", "two one A.B.C.");
    is("local s = '' for w in ('one, two,three'):gmatch('[^,%s]+') do s = s .. w .. ';' end return s", "one;two;three;");
    is("return ('THE (quick) fox'):find('%((%a+)%)')", "5 11 quick");
    is("return string.format('%5.2f|%-5s|%05d|%s|%x|%%|%q|%g|%+d', 3.14159, 'ab', 42, nil, 255, 'q', 0.1, 5)", " 3.14|ab   |00042|nil|ff|%|\"q\"|0.1|+5");
    is("return ('x'):byte(), string.char(72, 105), ('Abc'):upper(), ('abc'):sub(-2), ('abc'):sub(2, 10), ('abc'):reverse()", "120 Hi ABC bc bc cba");
    is("return tonumber('12'), tonumber('x'), tonumber('ff', 16), tonumber(' 5 '), tonumber(''), tonumber('1e1')", "12 nil 255 5 nil 10");
    is("local t = {} for i = 1, 200 do t[math.random(3)] = true end return #t, math.max(1, 5, 3), math.min(2, 1), math.floor(-1.5)", "3 5 1 -2");
}

/// a game that asks and waits
struct Asks(Vec<String>);
impl Host for Asks {
    fn call(&mut self, _: &mut Lua, f: u16, a: Args) -> Res<Reply> {
        if f == HOST + 1 {
            return Ok(Reply::Wait(a.0));
        }
        self.0.push(a.text(0)?.to_string());
        Ok(Reply::Vals(vec![]))
    }
}
#[test]
fn the_game_can_stop_a_script_and_go_on_with_it() {
    let mut l = Lua::new(1);
    l.globals.borrow_mut().sets("ask", Value::Native(HOST + 1));
    let f = l
        .load("local function q() return ask('who?') .. '!' end local n = 0 for i = 1, 2 do n = n + #q() end print(n) return pcall(ask, 'last')")
        .unwrap();
    let mut h = Asks(vec![]);
    let mut co = l.start(f);
    for answer in ["", "ab", "cde"] {
        let Ok(Out::Wait(v)) = l.resume(&mut h, &mut co, vec![Value::str(answer)]) else {
            panic!("it did not wait");
        };
        assert_eq!(v.len(), 1);
        assert!(l.tidy(&[&co], &[]));
    }
    assert_eq!(h.0, ["7"]);
    let Ok(Out::Done(v)) = l.resume(&mut h, &mut co, vec![Value::Num(5.0)]) else {
        panic!("it did not end");
    };
    assert_eq!(
        v.iter().map(|v| v.show()).collect::<Vec<_>>(),
        ["true", "5"]
    );
}
#[test]
fn what_nothing_reaches_is_let_go() {
    let mut l = Lua::new(1);
    let f = l
        .load("kept = {} for i = 1, 3000 do local a, b = {}, {} a.b = b b.a = a local function r() return r end end kept.x = {1, 2}")
        .unwrap();
    let mut co = l.start(f);
    assert!(l.resume(&mut Nobody, &mut co, vec![]).is_ok());
    assert!(l.tabs.len() > 6000 && l.cells.len() >= 3000);
    l.tidy(&[], &[]);
    assert!(
        l.tabs.len() < 60 && l.cells.len() < 10,
        "{} {}",
        l.tabs.len(),
        l.cells.len()
    );
    let f = l.load("return kept.x[2], ('a b'):gmatch('%a')()").unwrap();
    let mut co = l.start(f);
    let Ok(Out::Done(v)) = l.resume(&mut Nobody, &mut co, vec![]) else {
        panic!()
    };
    assert_eq!(v[0].show() + &v[1].show(), "2a");
}
/// Broken text gives an error, never a panic.
#[test]
fn scrambled_scripts_do_no_harm() {
    let src = "local t = {1, x = 2, [3] = 'a'} for i, v in pairs(t) do if v == 2 then t[i] = function(...) return ..., #t end elseif not v then break end end while #t < 5 do t[#t + 1] = (t.x or 0) .. 'b' end repeat local q = -1 ^ 2 until q return t:x(1)";
    let words: Vec<&str> = src.split(' ').collect();
    let mut r = crate::rng::Rng::new(5);
    for _ in 0..3000 {
        let mut w = words.clone();
        for _ in 0..3 {
            let (a, b) = (
                r.next_u32() as usize % w.len(),
                r.next_u32() as usize % w.len(),
            );
            if r.next_u32() % 2 == 0 {
                w.swap(a, b);
            } else {
                w.remove(a);
            }
        }
        let _ = run(&w.join(" "));
    }
}
