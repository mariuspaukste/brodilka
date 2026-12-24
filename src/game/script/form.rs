//! A quest filled in on a form, for those who would rather not write Lua:
//! someone asks for something, it is done a step at a time, and they give a
//! reward. The form is kept as lines of a key and its words, and the script
//! is made from them here, so whoever wants more of a quest can go on from
//! there by hand.
//!
//! ```text
//! giver <name>
//! hello <what they ask>       accept, refuse <the player's answers>
//! meanwhile <what they say while it is not done>
//! step slay|<creature>|<how many>|<x> <y>|<name>|<journal>
//! step find|<thing>|<x> <y>|<journal>
//! step go|<x> <y>|<what is told there>|<journal>
//! step use|<x> <y>|<what is told when it is touched>|<journal>
//! step talk|<name>|<what they say>|<journal>
//! step bring|<item>|<how many>|<name>|<what they say>|<journal>
//! thanks <what the giver says at the end>      end <the journal's last word>
//! step scene|<x> <y>|<name>: <words> // <words> // ...|<journal>
//! gold, fame, karma <n>       item <id> <n>
//! close yes                   it ends with its last step, not back at the giver
//! ```
//!
//! (`slay` with no place counts any of them slain, wherever they are; `bring`
//! with no name is to the giver.)
use std::fmt::Write;

#[derive(Default)]
struct Step {
    kind: String,
    f: Vec<String>,
}
impl Step {
    fn get(&self, i: usize) -> &str {
        self.f.get(i).map_or("", |s| s.trim())
    }
    fn n(&self, i: usize) -> i64 {
        self.get(i).parse().unwrap_or(1).clamp(1, 1000)
    }
    fn at(&self, i: usize) -> Option<(i32, i32)> {
        let (x, y) = self.get(i).split_once(' ')?;
        Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
    }
}

/// Words as Lua writes them.
fn q(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                o.push('\\');
                o.push(c);
            }
            '\n' | '\r' => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
fn or<'a>(s: &'a str, d: &'a str) -> &'a str {
    if s.trim().is_empty() {
        d
    } else {
        s.trim()
    }
}

/// Does this read as somebody's name? (Whether there is anyone of it is found
/// out when the quest is begun.)
fn is_someone(s: &str) -> bool {
    s.chars().next().is_some_and(char::is_uppercase) && s.split_whitespace().count() <= 5
}

/// The word for an item or creature, to be read in a sentence.
fn item_name(s: &str) -> String {
    super::item_of(s).map_or(s.to_string(), |i| super::ITEMS[i].name.to_lowercase())
}
fn mon_name(s: &str, n: i64) -> String {
    let name = super::mon_of(s).map_or(s, |m| super::MONS[m].name);
    if n == 1 {
        return name.to_string();
    }
    let bare = ["a ", "an ", "the "]
        .iter()
        .find_map(|a| name.strip_prefix(a))
        .unwrap_or(name);
    format!("{n} {}", super::plural(bare))
}

/// The script a form makes, or what it lacks yet.
pub fn lua(title: &str, form: &[String]) -> Result<String, String> {
    let get = |k: &str| {
        (form.iter())
            .find_map(|l| l.strip_prefix(k)?.strip_prefix(' '))
            .map_or("", |s| s.trim())
    };
    let steps: Vec<Step> = (form.iter())
        .filter_map(|l| l.strip_prefix("step "))
        .map(|l| {
            let mut f = l.split('|').map(String::from);
            Step {
                kind: f.next().unwrap_or_default().trim().to_string(),
                f: f.collect(),
            }
        })
        .collect();
    let giver = get("giver");
    if giver.is_empty() {
        return Err("It wants someone to give it: choose who.".into());
    }
    if steps.is_empty() {
        return Err("It wants a step at least: something to be done.".into());
    }
    let last = steps.len();
    let there = get("close") == "yes";
    let mut s = String::new();
    let _ = writeln!(s, "-- {title}: as the form has it");
    // (the first of what is said, for the list of quests)
    let hello = get("hello").trim_matches('"');
    let end = (hello.match_indices(['.', '?', '!']).map(|m| m.0 + 1)).find(|&n| n > 60);
    let first = &hello[..end.unwrap_or(hello.len())];
    let _ = writeln!(s, "about({}, {}, {})", q(giver), q(get("place")), q(first));
    let _ = writeln!(s, "local giver = person({})", q(giver));
    let mut folk: Vec<&str> = vec![];
    for (i, st) in steps.iter().enumerate() {
        let who = match st.kind.as_str() {
            "talk" => st.get(0),
            "bring" => st.get(2),
            _ => "",
        };
        if st.kind == "talk" && who.is_empty() {
            return Err(format!("Step {}: choose whom to speak with.", i + 1));
        }
        if !who.is_empty() && !who.eq_ignore_ascii_case(giver) && !folk.contains(&who) {
            folk.push(who);
        }
    }
    let var = |who: &str| match folk.iter().position(|f| *f == who) {
        Some(k) => format!("friend{}", k + 1),
        None => "giver".into(),
    };
    for f in &folk {
        let _ = writeln!(s, "local {} = person({})", var(f), q(f));
    }

    // what each step sets up as it begins
    s.push_str("\nlocal go_on, reward\n");
    let mut plays = String::new();
    for (i, st) in steps.iter().enumerate().filter(|(_, s)| s.kind == "scene") {
        let n = i + 1;
        let _ = writeln!(
            s,
            "\n-- what is seen in step {n}\nlocal function scene_{n}()\n  scene(function()"
        );
        if let Some((x, y)) = st.at(0) {
            let _ = writeln!(s, "    camera(spot({x}, {y}))");
        }
        let mut any = false;
        for l in st
            .get(1)
            .split("//")
            .map(str::trim)
            .filter(|l| !l.is_empty())
        {
            any = true;
            let said = l.split_once(':').map(|(a, b)| (a.trim(), b.trim()));
            match said {
                Some((who, w)) if who.eq_ignore_ascii_case("hero") => {
                    let _ = writeln!(s, "    hero:say({})", q(w));
                }
                // (a name is short; a colon may be only a colon)
                Some((who, w)) if who.len() <= 40 && is_someone(who) => {
                    let _ = writeln!(s, "    person({}):say({})", q(who), q(w));
                }
                _ => {
                    let _ = writeln!(s, "    say({})", q(l));
                }
            }
        }
        if !any && st.at(0).is_none() {
            return Err(format!(
                "Step {n}: say where the scene is, or what is said in it."
            ));
        }
        let _ = writeln!(s, "    camera()\n    go_on({})\n  end)\nend", n + 1);
        // (broken off by leaving the game, it is shown again)
        let _ = writeln!(plays, "\nif stage() == {n} then scene_{n}() end");
    }
    s.push_str("\n-- begin step n\nfunction go_on(n)\n  stage(n)\n");
    let mut after = String::new();
    // (what is brought to the giver is given as the quest is ended)
    let mut talks: Vec<(String, String)> = vec![];
    for (i, st) in steps.iter().enumerate() {
        let n = i + 1;
        let to = q(or(
            if st.kind == "slay" || st.kind == "find" {
                st.get(0)
            } else {
                ""
            },
            "the place",
        ));
        let _ = writeln!(
            s,
            "  {} n == {n} then",
            if i == 0 { "if" } else { "elseif" }
        );
        let mark = |s: &mut String, at: Option<(i32, i32)>, what: &str| {
            if let Some((x, y)) = at {
                let _ = writeln!(s, "    mark({what}, spot({x}, {y}))");
            } else {
                s.push_str("    unmark()\n");
            }
        };
        match st.kind.as_str() {
            "slay" => {
                let (what, k, at) = (st.get(0), st.n(1), st.at(2));
                if super::mon_of(what).is_none() {
                    return Err(format!("Step {n}: choose what is to be slain."));
                }
                let k = if at.is_some() { k.min(30) } else { k };
                let name = or(st.get(3), "");
                let auto = if name.is_empty() {
                    format!("Slay {}.", mon_name(what, k))
                } else {
                    format!("Slay {name}.")
                };
                let j = or(st.get(4), &auto).to_string();
                if let Some((x, y)) = at {
                    let tag = if name.is_empty() { what } else { name };
                    let _ = writeln!(s, "    journal({})", q(&j));
                    let _ = writeln!(s, "    foes({}, {k}, spot({x}, {y}), {})", q(what), q(tag));
                    let shown = if name.is_empty() {
                        mon_name(what, 1)
                    } else {
                        name.to_string()
                    };
                    mark(&mut s, at, &q(&shown));
                    let _ = writeln!(
                        after,
                        "\non.slain({0}, function()\n  if stage() == {n} and foes_left({0}) == 0 then go_on({1}) end\nend)",
                        q(tag),
                        n + 1
                    );
                } else {
                    let _ = writeln!(s, "    keep.slain = 0\n    journal({})", q(&j));
                    mark(&mut s, None, "");
                    let _ = writeln!(
                        after,
                        "\non.slain({}, function()\n  if stage() ~= {n} then return end\n  keep.slain = (keep.slain or 0) + 1\n  if keep.slain >= {k} then go_on({}) else journal({} .. \" (\" .. keep.slain .. \" of {k})\") end\nend)",
                        q(what),
                        n + 1,
                        q(&j)
                    );
                }
            }
            "find" => {
                let (what, at) = (st.get(0), st.at(1));
                let (false, Some((x, y))) = (what.is_empty(), at) else {
                    return Err(format!(
                        "Step {n}: say what is to be found, and where it lies."
                    ));
                };
                let auto = format!("Find {what}.");
                let _ = writeln!(s, "    journal({})", q(or(st.get(2), &auto)));
                let _ = writeln!(s, "    lay({}, spot({x}, {y}))", q(what));
                mark(&mut s, at, &to);
                let _ = writeln!(
                    after,
                    "\non.found({}, function()\n  if stage() == {n} then go_on({}) end\nend)",
                    q(what),
                    n + 1
                );
            }
            "go" => {
                let Some((x, y)) = st.at(0) else {
                    return Err(format!("Step {n}: choose where to go."));
                };
                let _ = writeln!(
                    s,
                    "    journal({})",
                    q(or(st.get(2), "Go to the place marked on the map."))
                );
                mark(&mut s, Some((x, y)), "title()");
                let tell = match st.get(1) {
                    "" => String::new(),
                    t => format!("\n    tell({})", q(t)),
                };
                let _ = writeln!(
                    after,
                    "\nevery(0.5, function()\n  if stage() == {n} and near(spot({x}, {y}), 4) then{tell}\n    go_on({})\n  end\nend)",
                    n + 1
                );
            }
            "use" => {
                let Some((x, y)) = st.at(0) else {
                    return Err(format!("Step {n}: choose what is to be touched."));
                };
                let _ = writeln!(
                    s,
                    "    journal({})",
                    q(or(st.get(2), "See to the thing marked on the map."))
                );
                mark(&mut s, Some((x, y)), "title()");
                let _ = writeln!(
                    after,
                    "\non.use(spot({x}, {y}), function()\n  if stage() == {n} then\n    tell({})\n    go_on({})\n  end\nend)",
                    q(or(st.get(1), "It is done.")),
                    n + 1
                );
            }
            "scene" => {
                if !st.get(2).is_empty() {
                    let _ = writeln!(s, "    journal({})", q(st.get(2)));
                }
                let _ = writeln!(s, "    scene_{n}()");
            }
            "talk" => {
                let who = st.get(0);
                let auto = format!("Speak with {who}.");
                let _ = writeln!(s, "    journal({})", q(or(st.get(2), &auto)));
                let _ = writeln!(s, "    mark({}, {}:spot())", q(who), var(who));
                talks.push((
                    var(who),
                    format!(
                        "  if stage() == {n} then\n    say({})\n    go_on({})\n",
                        q(or(
                            st.get(1),
                            "\"So that is how it stands. Tell them I have heard thee.\""
                        )),
                        n + 1
                    ),
                ));
            }
            "bring" => {
                let (what, k, who) = (st.get(0), st.n(1), or(st.get(2), giver));
                if what.is_empty() {
                    return Err(format!("Step {n}: choose what is to be brought."));
                }
                let many = if k == 1 {
                    item_name(what)
                } else {
                    format!("{k} {}", super::plural(&item_name(what)))
                };
                let auto = format!("Bring {who} {many}.");
                let _ = writeln!(s, "    journal({})", q(or(st.get(4), &auto)));
                let _ = writeln!(s, "    mark({}, {}:spot())", q(who), var(who));
                talks.push((
                    var(who),
                    format!(
                        "  if stage() == {n} then\n    if take({}, {k}) then\n      say({})\n      go_on({})\n    else\n      say({})\n    end\n",
                        q(what),
                        q(or(st.get(3), "\"The very thing. My thanks.\"")),
                        n + 1,
                        q(&format!("\"I still want {many}.\""))
                    ),
                ));
            }
            _ => return Err(format!("Step {n}: choose what it is.")),
        }
    }
    if there {
        s.push_str("  else\n    reward()\n  end\nend\n");
    } else {
        let _ = writeln!(
            s,
            "  else\n    journal({})\n    mark({}, giver:spot())\n  end\nend",
            q(&format!("It is done. Go back to {giver}.")),
            q(giver)
        );
    }

    // the end
    s.push_str("\nfunction reward()\n");
    if !there {
        let _ = writeln!(
            s,
            "  say({})",
            q(or(
                get("thanks"),
                "\"I knew I could trust thee. Take this, with my thanks.\""
            ))
        );
    } else if !get("thanks").is_empty() {
        let _ = writeln!(s, "  tell({})", q(get("thanks")));
    }
    for l in form.iter().filter_map(|l| l.strip_prefix("item ")) {
        let (id, n) = l.trim().rsplit_once(' ').unwrap_or((l.trim(), "1"));
        if !id.is_empty() {
            let _ = writeln!(
                s,
                "  give({}, {})",
                q(id),
                n.parse::<i64>().unwrap_or(1).clamp(1, 1000)
            );
        }
    }
    let num = |k: &str| get(k).parse::<i64>().unwrap_or(0);
    for (k, call) in [
        ("gold", "give(\"gold\", N)"),
        ("fame", "fame(N)"),
        ("karma", "karma(N)"),
    ] {
        let n = num(k);
        if n != 0 && !(k == "gold" && n < 0) {
            let _ = writeln!(s, "  {}", call.replace('N', &n.to_string()));
        }
    }
    let _ = writeln!(
        s,
        "  finish({})\nend",
        q(or(get("end"), "It is done, and thou hast thy reward."))
    );

    // the giver
    let ask = format!("Ask what troubles {giver}");
    let _ = writeln!(
        s,
        "\ngiver:topic(function()\n  if done() then return nil end\n  return begun() and title() or {}\nend, function()\n  if not begun() then\n    say({})\n    if choose({}, {}) == 1 then go_on(1) end\n    return\n  end",
        q(&ask),
        q(or(get("hello"), "\"Wilt thou help me?\"")),
        q(or(get("accept"), "I will see to it.")),
        q(or(get("refuse"), "Not now."))
    );
    for (_, t) in talks.iter().filter(|t| t.0 == "giver") {
        let _ = writeln!(s, "{t}    if stage() <= {last} then return end\n  end");
    }
    let _ = writeln!(
        s,
        "  if stage() > {last} and not done() then reward() else say({}) end\nend)",
        q(or(get("meanwhile"), "\"Is it done? I count on thee.\""))
    );
    for (k, _) in folk.iter().enumerate() {
        let me = format!("friend{}", k + 1);
        let mine: Vec<&String> = talks.iter().filter(|t| t.0 == me).map(|t| &t.1).collect();
        let at: Vec<String> = (steps.iter().enumerate())
            .filter(|(_, st)| {
                let who = if st.kind == "talk" {
                    st.get(0)
                } else {
                    st.get(2)
                };
                matches!(st.kind.as_str(), "talk" | "bring") && who == folk[k]
            })
            .map(|(i, _)| format!("stage() == {}", i + 1))
            .collect();
        let _ = writeln!(
            s,
            "\n{me}:topic(function()\n  return not done() and ({}) and title()\nend, function()",
            at.join(" or ")
        );
        for t in mine {
            let _ = writeln!(s, "{t}    return\n  end");
        }
        s.push_str("end)\n");
    }
    s.push_str(&after);
    s.push_str(&plays);
    Ok(s)
}

/// Someone in the forms has a new name.
pub fn renamed(form: &mut [String], was: &str, now: &str) {
    for l in form {
        if l.starts_with("step scene|") {
            *l = l.replace(&format!("{was}:"), &format!("{now}:"));
        } else if l.strip_prefix("giver ").is_some_and(|n| n.trim() == was) {
            *l = format!("giver {now}");
        } else if let Some(rest) = l.strip_prefix("step ") {
            let mut f: Vec<&str> = rest.split('|').collect();
            let at = match f[0].trim() {
                "talk" => 1,
                "bring" => 3,
                _ => continue,
            };
            if f.get(at).is_some_and(|n| n.trim() == was) {
                f[at] = now;
                *l = format!("step {}", f.join("|"));
            }
        }
    }
}

/// For the studio's panel. `what` 0: what is wrong with this script; 1:
/// with this quest's form (as the plan has it); 2: the script it makes.
pub fn look(text: &str, what: u32) -> String {
    if what == 0 {
        return super::check(text);
    }
    let (p, _) = crate::world::plan::Plan::parse(text);
    let Some(quest) = p.quests.first() else {
        return "This is not a quest.".into();
    };
    match lua(&quest.title, &quest.form) {
        Err(e) if what == 1 => e,
        Err(e) => format!("-- {e}\n"),
        Ok(s) if what == 1 => super::check(&s),
        Ok(s) => s,
    }
}
