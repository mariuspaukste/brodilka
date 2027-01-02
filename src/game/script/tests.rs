use super::*;
use crate::game::scene::Hold;
use crate::world::plan::{Info, Plan, PlanFolk};

/// A world with Marta and Odo in it, near where the player begins, and
/// these quests.
fn game(quests: Vec<PlanQuest>) -> Game {
    let g = Game::new(1997);
    let (x, y) = g.map.start;
    let at = |g: &Game, dx: i32| {
        (0..12)
            .find_map(|d| {
                let p = (x + dx, y + d);
                (g.map.passable(p.0, p.1) && g.map.building_at(p.0, p.1).is_none()).then_some(p)
            })
            .expect("somewhere to stand")
    };
    let (a, b) = (at(&g, 2), at(&g, -3));
    let folk = |n: &str, (x, y): (i32, i32)| PlanFolk {
        who: format!("npc:{V_FOLK}"),
        x,
        y,
        fl: 0,
        info: Info {
            name: n.into(),
            says: vec![format!("I am {n}.")],
            ..Info::default()
        },
    };
    let p = Plan {
        folk: vec![folk("Marta", a), folk("Odo", b)],
        quests,
        ..Plan::default()
    };
    studio::hand_plan(&p.text(), true);
    let mut g = Game::new(1997);
    studio::hand_plan("", true);
    g.create("Tess", false, 0, "warrior", [0, 0, 0]);
    g.spawners.clear();
    g.ents
        .retain(|e| !matches!(e.k, EK::Mon(_) | EK::Npc(V_GUARD)));
    run(&mut g, 0.2);
    g
}
fn lua(s: &str) -> Vec<PlanQuest> {
    vec![PlanQuest {
        id: 1,
        title: "A Test".into(),
        form: vec![],
        lua: s.into(),
    }]
}
fn form(l: &[&str]) -> Vec<PlanQuest> {
    vec![PlanQuest {
        id: 1,
        title: "The Miller's Cat".into(),
        form: l.iter().map(|s| s.to_string()).collect(),
        lua: String::new(),
    }]
}
fn run(g: &mut Game, secs: f32) {
    for _ in 0..(secs / 0.05).ceil() as i32 {
        g.ents[0].hp = g.ents[0].mhp;
        g.update(0.05);
    }
}
fn talk(g: &mut Game, name: &str) -> Vec<String> {
    let i = g.person(name).unwrap();
    let (x, y, id) = (g.ents[i].x, g.ents[i].y, g.ents[i].id);
    (g.ents[0].x, g.ents[0].y) = (x + 1.0, y);
    g.ents[0].path.clear();
    g.arrive(Pending::Talk(id));
    assert_eq!(g.win, Win::Ctx(id));
    let i = g.person(name).unwrap();
    g.tale_topics(i).into_iter().map(|t| t.0).collect()
}
/// Choose the answer that has these words; what is said then.
fn say(g: &mut Game, words: &str) -> String {
    let Win::Ctx(who) = g.win else {
        panic!("no one is spoken to, for {words}: {:?}", g.tales.log);
    };
    let i = g.find(who).unwrap();
    let list = match g.tale_window(who) {
        Some(w) => w.1,
        None => g.tale_topics(i),
    };
    let c = list.iter().find(|l| l.0.contains(words));
    let c = c
        .unwrap_or_else(|| panic!("'{words}' is not among {list:?}"))
        .1
        .clone();
    g.ui_cmd(&c);
    g.tale_window(who).map_or(String::new(), |w| w.0.join("\n"))
}
/// Take leave, if anything is still being said.
fn bye(g: &mut Game) {
    if matches!(g.win, Win::Ctx(_)) {
        say(g, "Farewell");
    }
}
#[track_caller]
fn well(g: &Game) {
    let wrong: Vec<_> = g.tales.log.iter().filter(|l| l.starts_with('!')).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}
fn slay(g: &mut Game, name: &str) {
    let i = (1..g.ents.len())
        .find(|&i| g.ents[i].name == name && !g.ents[i].dead && matches!(g.ents[i].k, EK::Mon(_)))
        .unwrap_or_else(|| panic!("there is no {name}"));
    g.damage(i, 9999, true);
    run(g, 0.1);
}
fn again(g: &Game, quests: Vec<PlanQuest>) -> Game {
    let mut h = game(quests);
    assert!(h.load(&g.save()));
    h.spawners.clear();
    run(&mut h, 0.2);
    h
}

#[test]
fn a_conversation_goes_its_ways() {
    let q = lua(r#"
local marta = person "Marta"
marta:topic("Ask of the cat", function()
  say("My cat is gone, " .. player().name .. ".")
  local n, words = choose("I'll find him", "Not today")
  if n == 2 then say("So be it.") return end
  journal "Find the cat."
  stage(1)
  keep.answer = words
  say "Bless thee!"
  if choose { "Where was he last?", "Farewell" } == 1 then
    say "By the well."
  end
end)
marta:topic(function() return stage() == 1 and "Of the cat again" end, function() say "Hast thou him?" end)
"#);
    let mut g = game(q.clone());
    well(&g);
    assert_eq!(talk(&mut g, "marta"), ["Ask of the cat"]);
    assert_eq!(say(&mut g, "Ask"), "My cat is gone, Tess.");
    assert_eq!(say(&mut g, "Not today"), "So be it.");
    assert!(g.tale_book().is_empty());
    say(&mut g, "something else");
    say(&mut g, "Ask");
    assert_eq!(say(&mut g, "find him"), "Bless thee!");
    assert_eq!(say(&mut g, "Where"), "By the well.");
    assert_eq!(
        g.tale_book(),
        [("A Test".into(), "Find the cat.".into(), false)]
    );
    assert!(g.tale_rows().iter().any(|r| r.0 == "A Test"));
    say(&mut g, "Farewell");
    assert_eq!(g.win, Win::None);
    assert_eq!(talk(&mut g, "Marta").len(), 2);
    well(&g);
    // walking off in the midst of it ends it, and it can be begun again
    say(&mut g, "cat again");
    g.ents[0].x += 30.0;
    run(&mut g, 0.2);
    assert!(g.tales.talk.is_none());
    // and it is all there after a save
    let mut h = again(&g, q);
    assert_eq!(h.tale_book(), g.tale_book());
    assert_eq!(talk(&mut h, "Marta").len(), 2);
    assert_eq!(h.lua_console("1 + 1"), "2");
    let l = h.tales.list[0].lua.as_ref().unwrap();
    let Value::Table(k) = l.globals.borrow().gets("keep") else {
        panic!()
    };
    assert_eq!(k.borrow().gets("answer").show(), "I'll find him");
}

#[test]
fn a_quest_is_played_from_its_form() {
    // (away from the town: its guards would do the work)
    let g0 = game(vec![]);
    let (x, y) = g0.map.start;
    let p = |d: i32| {
        let p = g0.map.nearest_open(x + d, y + 45, 9).unwrap();
        format!("{} {}", p.0, p.1)
    };
    let (camp, well_, end) = (p(6), p(-8), p(16));
    let step = [
        format!("step slay|orc|3|{camp}|Grak's band|"),
        format!("step slay|orc|1|{camp}|Grak himself|"),
        "step slay|rat|2||| ".to_string(),
        format!("step find|Marta's locket|{well_}|"),
        format!("step go|{end}|It is very quiet here.|Go to the \"quiet\" place."),
        format!("step use|{camp}|The lever creaks.|"),
        "step talk|Odo|\"I saw him too.\"|".to_string(),
        "step bring|bread|2|Odo|\"I was hungry.\"|".to_string(),
        "step bring|Marta's locket|1|||".to_string(),
    ];
    let mut l = vec![
        "giver Marta",
        "hello \"Help me!\"",
        "accept Aye",
        "refuse Nay",
        "thanks \"My locket!\"",
        "gold 120",
        "fame 10",
        "item healpotion 2",
        "end Marta has her locket again.",
    ];
    l.extend(step.iter().map(|s| s.as_str()));
    let q = form(&l);
    let made = super::form::lua(&q[0].title, &q[0].form).unwrap();
    assert_eq!(check(&made), "", "{made}");
    let mut g = game(q.clone());
    well(&g);
    assert_eq!(talk(&mut g, "Odo"), [""; 0]);
    assert_eq!(talk(&mut g, "Marta"), ["Ask what troubles Marta"]);
    assert_eq!(say(&mut g, "Ask"), "\"Help me!\"");
    say(&mut g, "Aye");
    let now = |g: &Game| g.tale_book()[0].1.clone();
    assert_eq!(now(&g), "Slay Grak's band.");
    assert_eq!(g.tale_places().len(), 1);
    let orc = MONS[mon_idx("orc")].name;
    slay(&mut g, orc);
    // two are left, after a save as well
    let mut g = again(&g, q.clone());
    assert_eq!(g.ents.iter().filter(|e| e.name == orc).count(), 2);
    slay(&mut g, orc);
    slay(&mut g, orc);
    assert_eq!(now(&g), "Slay Grak himself.");
    slay(&mut g, "Grak himself");
    let rats = now(&g);
    assert!(rats.starts_with("Slay 2 "), "{rats}");
    for n in 0..2 {
        assert_eq!(g.tales.kept[&1].stage, 3);
        let i = g.ents[0].tile();
        g.tale_mon_for_test("rat", i);
        slay(&mut g, MONS[mon_idx("rat")].name);
        if n == 0 {
            assert!(now(&g).ends_with("(1 of 2)"), "{}", now(&g));
        }
    }
    assert_eq!(now(&g), "Find Marta's locket.");
    assert_eq!(g.tales.lying().count(), 1);
    let put = |g: &mut Game, s: &str| {
        let (x, y) = s.split_once(' ').unwrap();
        (g.ents[0].x, g.ents[0].y) = (x.parse().unwrap(), y.parse().unwrap());
        g.ents[0].path.clear();
        run(g, 1.2);
    };
    put(&mut g, &well_);
    assert_eq!(
        g.tales.carried().next(),
        Some(("Marta's locket", "The Miller's Cat"))
    );
    assert_eq!(now(&g), "Go to the \"quiet\" place.");
    put(&mut g, &end);
    assert_eq!(now(&g), "See to the thing marked on the map.");
    let (x, y) = camp.split_once(' ').unwrap();
    g.arrive(Pending::Use(x.parse().unwrap(), y.parse().unwrap()));
    assert_eq!(now(&g), "Speak with Odo.");
    assert_eq!(talk(&mut g, "Odo"), ["The Miller's Cat"]);
    assert_eq!(say(&mut g, "Cat"), "\"I saw him too.\"");
    say(&mut g, "something else");
    let had = g.pl.count(item_idx("bread"));
    g.pl.take(item_idx("bread"), had);
    assert!(say(&mut g, "Cat").contains("still want 2"));
    g.pl.add(Item::new(item_idx("bread"), 2));
    say(&mut g, "something else");
    assert_eq!(say(&mut g, "Cat"), "\"I was hungry.\"");
    assert_eq!(g.pl.count(item_idx("bread")), 0);
    let gold = g.pl.gold;
    assert_eq!(talk(&mut g, "Marta"), ["The Miller's Cat"]);
    assert!(say(&mut g, "Cat").ends_with("\"My locket!\""));
    assert_eq!(g.pl.gold, gold + 120);
    assert!(g.pl.count(item_idx("healpotion")) >= 2);
    assert_eq!(
        g.tale_book()[0],
        (
            "The Miller's Cat".into(),
            "Marta has her locket again.".into(),
            true
        )
    );
    assert_eq!(talk(&mut g, "Marta"), [""; 0]);
    assert!(g.tales.carried().next().is_none());
    well(&g);
    let mut h = again(&g, q);
    assert!(h.tale_book()[0].2);
    assert_eq!(talk(&mut h, "Marta"), [""; 0]);
}

#[test]
fn the_form_says_what_it_lacks() {
    let f = |l: &[&str]| super::form::lua("X", &form(l)[0].form).unwrap_err();
    assert!(f(&[]).contains("someone to give it"));
    assert!(f(&["giver Marta"]).contains("a step"));
    assert!(f(&["giver Marta", "step slay|nonsense|1||"]).contains("Step 1"));
    assert!(f(&["giver Marta", "step slay|orc|1||", "step find|x||"]).contains("Step 2"));
    assert!(f(&["giver Marta", "step go||"]).contains("where"));
    let mut l = vec![
        "giver Marta".to_string(),
        "step talk|Odo|hi|".into(),
        "step bring|bread|1|Odo||".into(),
    ];
    super::form::renamed(&mut l, "Odo", "Ned");
    assert_eq!(l[1..], ["step talk|Ned|hi|", "step bring|bread|1|Ned||"]);
}

#[test]
fn things_come_about() {
    let mut g = game(lua(r#"
local here = player()
local far = spot(here.x + 6, here.y + 45)
n = 0
on.reach(far, 3, function() n = n + 1 tell("reached " .. n) end)
after(1, function() tell "after" wait(1) tell "waited" end)
every(0.5, function() keep.ticks = (keep.ticks or 0) + 1 end)
on.hour(20, function() tell "eight" end)
on.found("a key", function(w) tell("found " .. w) end)
on.slain("The Beast", function(m, tag) tell(m .. "/" .. tag) end)
foes("wolf", 1, far, "The Beast")
lay("a key", spot(here.x - 5, here.y))
if not begun() then give("gold", 5) end
"#));
    well(&g);
    let said = |g: &Game, s: &str| g.journal.iter().filter(|j| j.1 == s).count();
    run(&mut g, 1.2);
    assert_eq!((said(&g, "after"), said(&g, "waited")), (1, 0));
    run(&mut g, 1.2);
    assert_eq!(said(&g, "waited"), 1);
    let (x, y) = (g.ents[0].x, g.ents[0].y);
    slay(&mut g, "The Beast");
    assert_eq!(said(&g, "wolf/The Beast"), 1);
    for k in 1..=2 {
        (g.ents[0].x, g.ents[0].y) = (x + 6.0, y + 45.0);
        run(&mut g, 0.3);
        assert_eq!(said(&g, &format!("reached {k}")), 1);
        (g.ents[0].x, g.ents[0].y) = (x - 5.0, y);
        run(&mut g, 0.3);
    }
    assert_eq!(said(&g, "found a key"), 1);
    g.time = crate::sim::DAY * (1.0 + 13.9 / 24.0);
    run(&mut g, 0.1);
    g.time = crate::sim::DAY * (1.0 + 14.2 / 24.0);
    run(&mut g, 0.5);
    assert_eq!((g.clock_hour() as i32, said(&g, "eight")), (20, 1));
    well(&g);
    assert!(
        g.tale_lines()[0].contains("n,ticks,"),
        "{:?}",
        g.tale_lines()
    );
}

#[test]
fn a_faulty_quest_says_so_and_harms_nothing() {
    let mut q = lua("local marta = person \"Marta\"\nmarta:topic(function() return nosuch.x end, function() end)\nmarta:topic(\"Loop\", function() while true do end end)\nmarta:topic(\"Fine\", function() say \"well\" end)\nevery(1, function() foes(\"dragonfly\", 1, spot(1, 1)) end)");
    q.push(PlanQuest {
        id: 2,
        title: "Broken".into(),
        form: vec![],
        lua: "if then".into(),
    });
    q.push(PlanQuest {
        id: 3,
        title: "Nobody".into(),
        form: vec![],
        lua: "person 'Hugo'".into(),
    });
    let mut g = game(q);
    let has = |g: &Game, s: &str| g.tales.log.iter().any(|l| l.contains(s));
    assert!(has(&g, "Broken: line 1"));
    assert!(has(&g, "no one called 'Hugo'"));
    assert_eq!(talk(&mut g, "Marta"), ["Loop", "Fine"]);
    assert!(has(&g, "line 2: 'nosuch' is nil"));
    say(&mut g, "Loop");
    assert!(has(&g, "line 3: it ran too long"));
    talk(&mut g, "Marta");
    assert_eq!(say(&mut g, "Fine"), "well");
    run(&mut g, 2.5);
    // told once, not each second
    assert_eq!(
        g.tales
            .log
            .iter()
            .filter(|l| l.contains("dragonfly"))
            .count(),
        1
    );
    assert!(g.console("quest").contains("Broken: not begun"));
    assert!(g.console("quest log").contains("Hugo"));
    assert_eq!(
        check("local x = 1\nsya(\"hi\")\nfoo = 2 print(foo)"),
        "line 2: there is nothing called 'sya'"
    );
    assert!(check("if then").starts_with("line 1"));
}

#[test]
fn folk_keep_their_day() {
    let mut g = game(vec![]);
    let i = g.person("Marta").unwrap();
    let (x, y) = g.ents[i].tile();
    let to = g.map.nearest_open(x + 7, y + 3, 4).unwrap();
    let set = |g: &mut Game, day: Vec<(u8, i32, i32)>| {
        g.studio_enter().unwrap();
        let i = g.person("Marta").unwrap();
        let id = g.ents[i].id;
        let mut p = Plan::parse(&g.studio_text(false)).0;
        p.folk.retain(|f| f.info.name == "Marta");
        p.folk[0].info.day = day;
        p.quests.clear();
        let line = p
            .text()
            .lines()
            .find(|l| l.starts_with("folk"))
            .unwrap()
            .to_string();
        assert!(g.studio_take(&format!("person {id}\n{line}")));
        g.studio_leave(false);
    };
    set(&mut g, vec![(8, x, y), (18, to.0, to.1)]);
    // evening: she walks there, and is not taken off at once
    g.time = crate::sim::DAY * (1.0 + 13.0 / 24.0);
    let far = |g: &Game, p: (i32, i32)| {
        let t = g.ents[g.person("Marta").unwrap()].tile();
        (t.0 - p.0).abs().max((t.1 - p.1).abs())
    };
    run(&mut g, 0.3);
    assert!(far(&g, to) > 2);
    run(&mut g, 25.0);
    assert!(far(&g, to) <= 3, "{}", far(&g, to));
    // and by morning, the player being far off, is home again
    let (px, py) = (g.ents[0].x, g.ents[0].y);
    let away = g.map.nearest_open(x + 60, y + 60, 30).unwrap();
    (g.ents[0].x, g.ents[0].y) = (away.0 as f32, away.1 as f32);
    g.time = crate::sim::DAY * (2.0 + 4.0 / 24.0);
    run(&mut g, 12.0);
    assert!(far(&g, (x, y)) <= 3, "{}", far(&g, (x, y)));
    (g.ents[0].x, g.ents[0].y) = (px, py);
    // a quest may send her somewhere else
    g.lua_console(&format!("person('Marta'):go({}, {})", to.0, to.1));
    run(&mut g, 25.0);
    assert!(far(&g, to) <= 3, "{}", far(&g, to));
    // she says her own words, and the plan keeps all of it
    let own: Vec<String> = (g.ents.iter())
        .filter(|e| e.name == "Marta" && e.say.t > 0.0)
        .map(|e| e.say.text.clone())
        .collect();
    assert!(own.iter().all(|s| s == "I am Marta."), "{own:?}");
    assert!(g.studio_text(false).contains("| Marta | 8 "));
}

#[test]
fn someone_of_the_lands_own_is_made_someone() {
    let mut g = game(form(&["giver Marta", "step talk|Odo|hm|"]));
    let i = (1..g.ents.len())
        .find(|&i| g.ents[i].k == EK::Npc(V_HEALER) && g.ents[i].fl == 0)
        .unwrap();
    let ((x, y), id) = (g.ents[i].home, g.ents[i].id);
    g.studio_enter().unwrap();
    let n = g.ents.len();
    let line = format!("person {id}\nfolk npc:{V_HEALER} {x} {y} 0 | Sister Agnes |  | \"Peace.\"");
    assert!(g.studio_take(&line));
    assert_eq!(g.ents.iter().filter(|e| !e.dead).count(), n);
    let k = g.person("Sister Agnes").unwrap();
    assert_eq!(g.ents[k].k, EK::Npc(V_HEALER));
    // no two of a name; and a quest's form goes by the new one
    let m = g.person("Marta").unwrap();
    let (id, (x, y)) = (g.ents[m].id, g.ents[m].home);
    assert!(!g.studio_take(&format!("person {id}\nfolk npc:0 {x} {y} 0 | Odo | ")));
    assert!(g.studio_take(&format!("person {id}\nfolk npc:0 {x} {y} 0 | Old Marta | ")));
    assert!(g.quest_text(1).contains("giver Old Marta"));
    assert!(g.people().iter().any(|p| p.0 == "Sister Agnes"));
    g.studio_cmd("undo");
    g.studio_cmd("undo");
    assert!(g.person("Sister Agnes").is_none() && g.person("Marta").is_some());
    // quests are kept, taken away, and undone
    assert!(g.studio_take("quest 7 Another\nlua print(1)"));
    assert_eq!(g.quest_text(7), "quest 7 Another\nlua print(1)\n");
    g.studio_cmd("unquest:7");
    assert_eq!(g.quest_text(7), "");
    g.studio_cmd("undo");
    g.studio_leave(false);
    run(&mut g, 0.2);
    assert!(g.console("quest log").contains("Another: 1"));
    well(&g);
}

#[test]
fn a_quest_changes_the_land_and_is_touched() {
    let (x, y) = Game::new(1997).map.start;
    let q = lua(
        &r#"
local at = spot(AT)
if stage() == 0 then clear(at) end
if stage() == 0 then ground("grass", at) build("Fountain", spot(at.x, at.y + 6)) build("Oak", at) end
on.use(at, function()
  if stage() == 0 then stage(1) clear(at) ground("Paving", at, spot(at.x + 1, at.y)) tell "It falls." end
end)
"#
        .replace("AT", &format!("{}, {}", x + 3, y + 4)),
    );
    let mut g = game(q.clone());
    well(&g);
    let at = (x + 3, y + 4);
    assert_ne!(g.map.obj(at.0, at.1), O_NONE);
    assert_eq!(g.map.obj(at.0 - 1, at.1 + 5), O_FOUNTAIN);
    let plain = {
        let mut h = Game::new(1997);
        h.create("Tess", false, 0, "warrior", [0, 0, 0]);
        h.map.cell(idx(at.0, at.1))
    };
    // tapped, it is walked to and falls
    (g.w, g.h) = (800.0, 600.0);
    g.apply_zoom();
    g.snap_camera();
    let (sx, sy) = g.scr_h(at.0 as f32, at.1 as f32, g.map.surface(at.0, at.1));
    assert_eq!(g.quest_use_at(sx, sy - 10.0), Some(at));
    g.tap(sx, sy - 10.0);
    run(&mut g, 6.0);
    assert!(
        g.journal.iter().any(|j| j.1 == "It falls."),
        "{:?}",
        g.ents[0].tile()
    );
    assert_eq!(
        (g.map.obj(at.0, at.1), g.map.tile(at.0, at.1)),
        (O_NONE, T_COBBLE)
    );
    // it is so after a save, is not in the studio, and is again after it
    let mut h = again(&g, q);
    assert_eq!(h.map.tile(at.0 + 1, at.1), T_COBBLE);
    h.studio_enter().unwrap();
    assert_eq!(h.map.cell(idx(at.0, at.1)), plain);
    assert!(!h.studio_text(false).contains("row"));
    h.studio_leave(false);
    run(&mut h, 0.1);
    assert_eq!(h.map.tile(at.0 + 1, at.1), T_COBBLE);
    // begun again, the land is as it was before
    h.console("quest reset");
    run(&mut h, 0.1);
    assert_ne!(h.map.obj(at.0, at.1), O_NONE);
    well(&h);
    assert!(check("build(\"Oak\", spot(1, 2))").is_empty());
}

#[test]
fn someone_sells_their_own_wares() {
    let mut g = game(vec![]);
    let i = g.person("Odo").unwrap();
    let (id, (x, y)) = (g.ents[i].id, g.ents[i].home);
    let look = g.ents[i].look;
    g.studio_enter().unwrap();
    assert!(g.studio_take(&format!("person {id}\nfolk npc:{V_FOLK} {x} {y} 0 | Odo |  | $face 2 | $sells bread,nosuch,healpotion")));
    g.studio_leave(false);
    let i = g.person("Odo").unwrap();
    assert_eq!(g.wares(i), ["bread", "healpotion"]);
    assert_ne!(g.ents[i].look, look);
    talk(&mut g, "Odo");
    g.pl.gold = 100;
    let had = g.pl.count(item_idx("bread"));
    let id = g.ents[g.person("Odo").unwrap()].id;
    g.ui_cmd(&format!("vendor:{id}:buy"));
    g.ui_cmd("buy:bread:1");
    assert_eq!(g.pl.count(item_idx("bread")), had + 1);
}

const SCENE: &str = r#"
local marta, odo = person "Marta", person "Odo"
local from = marta:spot()
local to = spot(TO)
on.use(to, function()
  stage(1)
  scene(function()
    camera(to)
    marta:walk(to)
    marta:face(odo)
    marta:say "Look, Odo."
    odo:act "strike"
    if choose("Stay", "Go") == 2 then hero:walk(to) end
    fade(1, 0.5)
    ground("Paving", to)
    fade(0, 0.5)
    wait(1)
    camera()
    marta:back()
    keep.seen = true
  end)
end)
"#;

#[test]
fn a_scene_is_watched_or_skipped() {
    let g0 = Game::new(1997);
    let (x, y) = g0.map.start;
    let to = g0.map.nearest_open(x + 8, y + 5, 5).unwrap();
    let q = lua(&SCENE.replace("TO", &format!("{}, {}", to.0, to.1)));
    let hold = |g: &Game| g.scene.as_ref().map(|s| s.hold.clone());
    for skip in [false, true] {
        let mut g = game(q.clone());
        well(&g);
        (g.w, g.h) = (800.0, 600.0);
        g.quest_use(to.0, to.1);
        run(&mut g, 0.05);
        assert!(g.in_scene());
        well(&g);
        // nothing else can be done, nor can the player be hurt
        g.ui_cmd("open:pack");
        assert_eq!(g.win, Win::None);
        let hp = g.ents[0].hp;
        g.damage(0, 50, false);
        assert_eq!(g.ents[0].hp, hp);
        let mut said = false;
        let mut secs = 0.0;
        if skip {
            g.ui_cmd("scene:skip");
        }
        while !matches!(hold(&g), Some(Hold::Choice(_))) {
            run(&mut g, 0.1);
            secs += 0.1;
            said |= g.scene_json().contains("Look, Odo.");
            assert!(secs < 60.0, "{:?}", hold(&g));
        }
        assert_eq!((said, secs > 3.0), (!skip, !skip), "{secs}");
        let far = |g: &Game, i: usize| {
            let t = g.ents[i].tile();
            (t.0 - to.0).abs().max((t.1 - to.1).abs())
        };
        let m = g.person("Marta").unwrap();
        assert!(far(&g, m) <= 1);
        assert!(g.scene_json().contains("\"Stay\",\"Go\""));
        g.ui_cmd("scene:pick:1");
        if skip {
            g.ui_cmd("scene:skip");
        }
        run(&mut g, if skip { 0.3 } else { 14.0 });
        assert!(!g.in_scene(), "{:?}", hold(&g));
        assert!(far(&g, 0) <= 2);
        assert_eq!(g.map.tile(to.0, to.1), T_COBBLE);
        run(&mut g, 2.0);
        assert_eq!(g.scene_shade, 0.0);
        assert!(g.tale_lines()[0].contains("b,seen,1"));
        well(&g);
    }
    // one that goes wrong, or never ends, lets the player go
    let mut g = game(lua("n = 0 scene(function() while true do wait(0.1) n = n + 1 end end) scene(function() camera(spot(1, 1)) end) scene(function() fade(1) error('no') end)"));
    run(&mut g, 1.0);
    assert!(g.in_scene());
    g.ui_cmd("scene:skip");
    run(&mut g, 8.0);
    assert!(!g.in_scene() && g.scene_shade == 0.0);
    let wrong = |s: &str| g.tales.log.iter().any(|l| l.contains(s));
    assert!(wrong("so far from the player") && wrong("no"));
}

#[test]
fn a_figure_can_be_looked_at_before_it_is_kept() {
    let g = game(vec![]);
    let at = |n: u8| {
        g.studio_figure(&format!(
            "folk npc:{V_FOLK} 100 100 0 | Marta |  | $face {n}"
        ))
        .unwrap()
    };
    let (w, h, a) = at(0);
    assert_eq!(a.len(), w * h * 4);
    assert!(a.chunks(4).filter(|p| p[3] > 0).count() > 100);
    assert!((1..6).any(|n| at(n).2 != a));
    assert!(g.studio_figure("folk mon:orc 100 100 0").is_none());
}

/// The quests the game comes with, in both of its worlds.
fn shipped(seed: u32) -> Game {
    let bad = studio::hand_plan(include_str!("../../../web/studio/plan.txt"), false);
    assert_eq!(bad, "");
    let mut g = Game::new(seed);
    studio::hand_plan("", false);
    g.create("Tess", false, 0, "warrior", [0, 0, 0]);
    g.spawners.clear();
    g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
    run(&mut g, 0.2);
    well(&g);
    g
}
fn stand(g: &mut Game, x: i32, y: i32) {
    (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
    g.ents[0].path.clear();
    run(g, 0.7);
}
/// Watch a scene out, giving these answers.
#[track_caller]
fn watch(g: &mut Game, answers: &[&str]) {
    let mut a = answers.iter();
    run(g, 0.2);
    well(g);
    assert!(
        g.in_scene(),
        "no scene: {answers:?}, {:?}",
        g.journal.back()
    );
    for _ in 0..200 {
        match g.scene.as_ref().map(|s| s.hold.clone()) {
            None => break,
            Some(Hold::Choice(v)) => {
                let want = a.next().unwrap_or_else(|| panic!("an answer: {v:?}"));
                let n = v.iter().position(|w| w.contains(want));
                g.ui_cmd(&format!(
                    "scene:pick:{}",
                    n.unwrap_or_else(|| panic!("{want}: {v:?}"))
                ));
            }
            _ => g.ui_cmd("scene:skip"),
        }
        run(g, 0.1);
    }
    well(g);
    let left = a.next();
    assert!(
        !g.in_scene() && left.is_none(),
        "{:?}, {left:?} not asked",
        g.scene.as_ref().map(|s| s.hold.clone())
    );
    well(g);
}

#[test]
fn the_shipped_quests_stand_in_both_worlds() {
    for seed in [1997, 640] {
        let g = shipped(seed);
        let p = Plan::parse(include_str!("../../../web/studio/plan.txt")).0;
        assert_eq!((p.quests.len(), p.folk.len()), (39, 155));
        // (nothing built hides a moongate)
        for &(x, y) in &g.map.gates {
            assert_eq!(g.map.obj(x, y), O_MOONGATE, "{seed}: the gate at {x}, {y}");
            assert!(g.map.reach[idx(x, y)]);
        }
        for q in &p.quests {
            assert_eq!(check(&script_of(q).unwrap()), "", "{}", q.title);
        }
        let open = |x: i32, y: i32, who: &str| {
            assert!(
                g.map.passable(x, y) && g.map.reach[idx(x, y)],
                "{seed}: {who} at {x}, {y}"
            );
            assert!(
                g.map.building_at(x, y).is_none(),
                "{seed}: {who} at {x}, {y}"
            );
        };
        for f in &p.folk {
            assert!(g.person(&f.info.name).is_some());
            // (within one or other of the houses of dancers)
            if [
                "Tio Baltasar",
                "the Manager",
                "Chhotu",
                "Tamsil",
                "Ithwen who mends",
                "Borin at the back",
                // (and one in the keep at Duskhold)
                "Piers, who copies",
            ]
            .contains(&&*f.info.name)
                // (or behind their own counter)
                || f.who == format!("npc:{V_ALCHEMIST}")
            {
                assert!(g.map.passable(f.x, f.y));
                continue;
            }
            open(f.x, f.y, &f.info.name);
            for d in &f.info.day {
                open(d.1, d.2, &f.info.name);
            }
        }
        for (x, y) in [
            (208, 205),
            (210, 206),
            (209, 201),
            (232, 148),
            (211, 200),
            (200, 273),
            (200, 261),
            (219, 273),
            (226, 273),
            (227, 272),
            (222, 272),
            (216, 260),
            (121, 833),
            (112, 834),
            (107, 837),
            (23, 868),
            (166, 817),
            (153, 784),
            (20, 867),
            (23, 875),
            (117, 833),
            // the bakery, the Moonwell, the Glass Oasis
            (98, 79),
            (98, 80),
            (99, 88),
            (211, 84),
            (211, 85),
            (211, 86),
            (211, 90),
            (211, 364),
            (211, 374),
            (203, 371),
            (219, 359),
            (211, 376),
            (206, 372),
            (208, 373),
            (205, 374),
            (210, 372),
            // the Whale's Shore
            (203, 383),
            (204, 384),
            (206, 384),
            // China
            (125, 1004),
            (124, 1017),
            (196, 1116),
            (196, 1114),
            (211, 1117),
            (89, 1061),
            (30, 930),
        ] {
            open(x, y, "a place in a quest");
        }
    }
}

#[test]
fn the_letter_and_the_lamp_are_played() {
    let mut g = shipped(1997);
    talk(&mut g, "Pip Farrow");
    say(&mut g, "Ask");
    say(&mut g, "Give me the letter");
    stand(&mut g, 153, 784);
    assert!(g.journal.iter().any(|j| j.1.contains("A bell tolls")));
    talk(&mut g, "Inspector Quitéria");
    let gold = g.pl.gold;
    assert!(say(&mut g, "A Letter").contains("With whose feet"));
    say(&mut g, "Farewell");
    watch(&mut g, &[]);
    assert_eq!((g.tales.how(1), g.pl.gold), (2, gold + 60));

    talk(&mut g, "Old Jacinta");
    say(&mut g, "Ask");
    say(&mut g, "I will fetch");
    for _ in 0..3 {
        slay(&mut g, MONS[mon_idx("crab")].name);
    }
    stand(&mut g, 23, 875);
    watch(&mut g, &[]);
    talk(&mut g, "Old Jacinta");
    assert!(say(&mut g, "The Lamp").contains("matches"));
    assert_eq!(g.tales.how(3), 2);
}

/// Take up the case of the drowned man, and find out so much.
fn case(clues: &[&str]) -> Game {
    let mut g = shipped(1997);
    talk(&mut g, "Inspector Quitéria");
    say(&mut g, "Ask about the crowd");
    say(&mut g, "Tell me");
    assert!(say(&mut g, "Speak of something").is_empty());
    let ask = |g: &mut Game, who: &str, about: &str, qs: &[&str]| {
        talk(g, who);
        say(g, about);
        for q in qs {
            say(g, q);
        }
        say(g, "That is all");
    };
    for c in clues {
        match *c {
            "ground" => {
                stand(&mut g, 121, 833);
                stand(&mut g, 112, 834);
            }
            "widow" => ask(&mut g, "Dona Beatriz", "husband", &["Where wast"]),
            "lute" => ask(
                &mut g,
                "Tito Reis",
                "feast",
                &["Did Caio", "Didst thou see"],
            ),
            "pupil" => ask(&mut g, "Caio Brandão", "master", &["the quarrel"]),
            "ferry" => {
                ask(&mut g, "Nilza the ferrywoman", "crossed", &["Mirror Basin"]);
                stand(&mut g, 107, 837);
            }
            _ => ask(
                &mut g,
                "Doctor Amaro Luz",
                "Valério",
                &["How did he", "Who told thee"],
            ),
        }
    }
    well(&g);
    talk(&mut g, "Inspector Quitéria");
    say(&mut g, "The drowned man");
    g
}
const WHOLE: [&str; 6] = ["ground", "widow", "lute", "pupil", "ferry", "doctor"];

#[test]
fn the_herons_mask_is_solved() {
    let mut g = case(&WHOLE);
    assert!(say(&mut g, "so far").contains("held under"));
    // those who did not do it are talked of, and let be
    for (who, why) in [("Beatriz", "draught"), ("Caio", "singing")] {
        say(&mut g, "I know who");
        assert!(say(&mut g, who).contains(why));
    }
    say(&mut g, "I know who");
    say(&mut g, "Doctor");
    say(&mut g, "The green wax");
    assert!(say(&mut g, "The mask").contains("will not hold"));
    say(&mut g, "I know who");
    say(&mut g, "Doctor");
    say(&mut g, "The mask");
    assert!(say(&mut g, "held under").contains("That will do"));
    say(&mut g, "Farewell");
    watch(&mut g, &[]);
    let k = &g.tales.kept[&2];
    assert_eq!((k.stage, k.mark.as_ref().unwrap().1), (2, 23));
    // out of sight, until he is found
    let d = g.person("Doctor Amaro Luz").unwrap();
    assert!(g.tales.away.contains(&g.ents[d].id));
    let line = g.save();

    // every clue in hand, he gives himself up
    stand(&mut g, 21, 872);
    watch(&mut g, &["I know all of it"]);
    talk(&mut g, "Inspector Quitéria");
    say(&mut g, "It is over");
    let gold = g.pl.gold;
    say(&mut g, "Lay the Glass");
    assert_eq!((g.tales.how(2), g.pl.gold), (2, gold + 600));
    assert!(g.tales.carried().all(|c| c.0 != "the Glass Orchid"));

    // or fights; or is let go
    for (answer, how) in [("thyself", 1), ("thy life worth", 2)] {
        let mut h = shipped(1997);
        assert!(h.load(&line));
        h.spawners.clear();
        run(&mut h, 0.2);
        well(&h);
        stand(&mut h, 21, 872);
        watch(&mut h, &[answer]);
        assert_eq!(h.tales.how(2), how);
        if how == 1 {
            slay(&mut h, "Doctor Amaro Luz");
            assert_eq!(h.tales.kept[&2].stage, 3);
            talk(&mut h, "Inspector Quitéria");
            say(&mut h, "It is over");
            say(&mut h, "not found");
            assert!(h.pl.count(item_idx("diamond")) >= 3);
            assert_eq!(h.tales.how(2), 2);
        }
        well(&h);
    }
}

#[test]
fn the_herons_mask_is_got_wrong() {
    // nothing known: nobody can be shown to have done it, or not
    let mut g = case(&["ground"]);
    say(&mut g, "I know who");
    say(&mut g, "Doctor");
    say(&mut g, "The green wax");
    assert!(say(&mut g, "nothing more").contains("will not hold"));
    say(&mut g, "I know who");
    say(&mut g, "Caio");
    assert!(say(&mut g, "I am sure").contains("takes ship"));
    assert_eq!(g.tales.how(2), 2);
    let c = g.person("Caio Brandão").unwrap();
    assert!(g.tales.away.contains(&g.ents[c].id));
    talk(&mut g, "Inspector Quitéria");
    assert!(say(&mut g, "affair").contains("sleep no better"));
    // the ferrywoman wants to know which hour, and a slip must be caught
    let mut g = case(&["ferry", "doctor"]);
    assert_eq!(g.tales.how(2), 1);
    assert!(!say(&mut g, "so far").contains("passenger"));
    well(&g);
}

fn dusk(g: &mut Game, on: bool) {
    let h = if on { 21.0 } else { 9.0 };
    g.time = crate::sim::DAY * (3.0 + (h - 6.0) / 24.0);
    run(g, 0.1);
}

#[test]
fn the_tree_that_forgot_is_played() {
    let upto = || {
        let mut g = shipped(640);
        dusk(&mut g, false);
        talk(&mut g, "Nimlothiel");
        say(&mut g, "leaves fall");
        say(&mut g, "Who has");
        talk(&mut g, "Istiriel");
        assert!(say(&mut g, "first verse").contains("By day"));
        say(&mut g, "I will wait");
        run(&mut g, 0.1);
        watch(&mut g, &[]);
        assert!(g.clock_hour() >= 21.0);
        talk(&mut g, "Istiriel");
        say(&mut g, "first verse");
        assert!(say(&mut g, "shadow").contains("Think on it"));
        talk(&mut g, "Istiriel");
        say(&mut g, "first verse");
        assert!(say(&mut g, "My name").contains("last to hear"));
        talk(&mut g, "Telemmar");
        say(&mut g, "second verse");
        stand(&mut g, 232, 148);
        talk(&mut g, "Telemmar");
        assert!(say(&mut g, "feather").contains("before the Root"));
        say(&mut g, "Follow her");
        assert_eq!(g.tales.kept[&4].stage, 2);
        well(&g);
        g
    };
    let (bough, root, star) = ((208, 205), (210, 206), (209, 201));
    let touch = |g: &mut Game, (x, y): (i32, i32)| {
        assert_eq!(g.map.obj(x, y), O_PROP);
        g.quest_use(x, y);
        run(g, 0.05);
    };
    for (answer, how) in [
        ("Take mine", "own"),
        ("Take hers", "tree"),
        ("Nothing here", "slain"),
    ] {
        let mut g = upto();
        stand(&mut g, 207, 203);
        // out of order it falls silent, and is begun again
        for p in [bough, star, root, star] {
            touch(&mut g, p);
        }
        assert_eq!(g.tales.kept[&4].stage, 2);
        for p in [bough, root, star] {
            touch(&mut g, p);
        }
        watch(&mut g, &[answer]);
        if how == "slain" {
            assert_eq!(g.tales.how(4), 1);
            slay(&mut g, "the Nameless");
        }
        assert_eq!(g.tales.how(4), 2);
        assert!(g
            .tale_lines()
            .iter()
            .any(|l| l.contains(&format!("w,ending,{how}"))));
        let t = g.person("Telemmar").unwrap();
        assert!(g.tales.away.contains(&g.ents[t].id));
        talk(&mut g, "Nimlothiel");
        assert!(!say(&mut g, "Speak of the tree").is_empty());
        well(&g);
    }
}

#[test]
fn the_tenth_fathom_is_played() {
    // whether the pages are read through, and what is said on the pier
    // and after it
    for (read, on_pier, after, gone) in [
        ("Read on", "How deep", "He gave me this", false),
        ("Read on", "Come home", "He is there", true),
        ("Fold it", "What did she call", "He is dead", true),
        ("Fold it", "burn them", "He is dead", true),
    ] {
        let mut g = shipped(640);
        dusk(&mut g, false);
        let e = g.person("Edmund Venn").unwrap();
        assert!(g.tales.away.contains(&g.ents[e].id));
        talk(&mut g, "Isaura Venn");
        say(&mut g, "waiting for someone");
        say(&mut g, "I will ask");
        stand(&mut g, 200, 261);
        watch(&mut g, &[read]);
        stand(&mut g, 200, 273);
        watch(&mut g, &[read]);
        stand(&mut g, 219, 273);
        watch(&mut g, &[]);
        // by day there is only water
        stand(&mut g, 226, 273);
        watch(&mut g, &["Wait for"]);
        run(&mut g, 0.7);
        watch(&mut g, &[on_pier]);
        if on_pier == "burn them" {
            for _ in 0..3 {
                slay(&mut g, MONS[mon_idx("deepone")].name);
            }
        }
        assert_eq!(g.tales.kept[&5].stage, 2, "{on_pier}");
        assert!(g
            .tales
            .away
            .contains(&g.ents[g.person("Edmund Venn").unwrap()].id));
        talk(&mut g, "Isaura Venn");
        say(&mut g, "Speak of thy brother");
        assert!(!say(&mut g, after).is_empty());
        assert_eq!(g.tales.how(5), 2);
        let i = g.person("Isaura Venn").unwrap();
        assert_eq!(g.tales.away.contains(&g.ents[i].id), gone);
        well(&g);
    }
}

#[test]
fn the_loaf_on_the_sill_is_played() {
    for (word, how) in [("Which war", "rest"), ("Carry on", "watch")] {
        let mut g = shipped(1997);
        dusk(&mut g, false);
        let hidden = |g: &Game| {
            let i = g.person("Corporal Wat Harrow").unwrap();
            g.tales.away.contains(&g.ents[i].id)
        };
        assert!(hidden(&g));
        talk(&mut g, "Marta Oatley");
        say(&mut g, "that sill");
        assert!(say(&mut g, "sit up").contains("poker"));
        say(&mut g, "Farewell");
        stand(&mut g, 97, 79);
        watch(&mut g, &["Sit down"]);
        run(&mut g, 0.7);
        watch(&mut g, &["A friend"]);
        assert!(g.clock_hour() >= 22.0);
        assert_eq!(g.tales.kept[&6].stage, 2);
        talk(&mut g, "Marta Oatley");
        assert!(say(&mut g, "The thief").contains("dead soldier"));
        talk(&mut g, "Corporal Wat Harrow");
        assert!(say(&mut g, "rations").contains("Warm"));
        say(&mut g, word);
        if how == "rest" {
            say(&mut g, "Thou art relieved");
            run(&mut g, 0.1);
            watch(&mut g, &[]);
        }
        assert_eq!(g.tales.how(6), 2, "{how}");
        assert_eq!(hidden(&g), how == "rest");
        assert!(g.pl.count(item_idx("waybread")) >= 2);
        // by day there is nobody
        dusk(&mut g, false);
        run(&mut g, 2.5);
        assert!(hidden(&g));
        dusk(&mut g, true);
        run(&mut g, 2.5);
        assert_eq!(hidden(&g), how == "rest");
        talk(&mut g, "Marta Oatley");
        assert!(!say(&mut g, "Speak of the corporal").is_empty());
        well(&g);
    }
}

#[test]
fn the_moon_that_does_not_look_up_is_played() {
    for (word, how, prize) in [
        ("wait with thee", "dawn", "moonblade"),
        ("Come home now", "home", "moonpetal"),
        ("Stay", "free", "starglass"),
    ] {
        let mut g = shipped(640);
        dusk(&mut g, true);
        let silme = |g: &Game| {
            let i = g.person("Silme").unwrap();
            !g.tales.away.contains(&g.ents[i].id)
        };
        assert!(!silme(&g));
        talk(&mut g, "Ailinel");
        say(&mut g, "watch the water");
        say(&mut g, "Reflections");
        say(&mut g, "Farewell");
        for (x, y) in [(211, 76), (211, 86)] {
            assert!(matches!(g.map.obj(x, y), O_PROP | O_PROP_SOFT));
            g.quest_use(x, y);
            watch(&mut g, &[]);
        }
        talk(&mut g, "Ailinel");
        say(&mut g, "reflection");
        say(&mut g, "Has anyone asked");
        assert!(silme(&g));
        talk(&mut g, "Silme");
        say(&mut g, "left thy well");
        say(&mut g, word);
        if how == "dawn" {
            run(&mut g, 0.1);
            watch(&mut g, &[]);
            assert!((7.0..9.0).contains(&g.clock_hour()));
        }
        if how != "free" {
            assert!(!silme(&g));
            assert_eq!(g.map.obj(211, 80), O_NONE);
            stand(&mut g, 211, 84);
            watch(&mut g, &[]);
            slay(&mut g, "the dark in the well");
            watch(&mut g, &[]);
            assert_eq!(
                g.map.cell(idx(211, 80)).res as usize,
                crate::bake::P_MOONWATER
            );
        }
        assert_eq!((g.tales.how(7), silme(&g)), (2, how == "free"));
        assert!(g.pl.count(item_idx(prize)) > 0);
        for (who, ask) in [
            ("Ailinel", "Speak of the well"),
            ("Silme", "How is the world"),
        ] {
            if who == "Ailinel" || how == "free" {
                talk(&mut g, who);
                assert!(!say(&mut g, ask).is_empty());
            }
        }
        well(&g);
    }
}

#[test]
fn a_star_by_appointment_is_played() {
    for (word, how, prize) in [
        ("Give it", "hers", "starcloak"),
        ("Plant it", "tree", "rosetea"),
        ("Keep it", "kept", "starglass"),
    ] {
        let mut g = shipped(1997);
        dusk(&mut g, false);
        g.quest_use(211, 363);
        run(&mut g, 0.1);
        assert!(!g.in_scene());
        talk(&mut g, "Zaynab al-Rasad");
        say(&mut g, "What is that machine");
        say(&mut g, "blow away");
        say(&mut g, "Farewell");
        // guessed at, it wakes what is under the sand
        g.quest_use(211, 363);
        watch(&mut g, &["Guess", "The lion", "Seven", "Dawn"]);
        assert_eq!(g.tales.kept[&8].stage, 1);
        for (x, y) in [(203, 371), (219, 359), (211, 376)] {
            stand(&mut g, x, y);
            watch(&mut g, &[]);
        }
        talk(&mut g, "Idris");
        assert!(say(&mut g, "About those leaves").contains("Eight"));
        say(&mut g, "Farewell");
        g.quest_use(211, 363);
        watch(&mut g, &["The scorpion", "Seven", "Midnight", word]);
        assert_eq!(g.tales.how(8), 2, "{how}");
        assert!(g.pl.count(item_idx(prize)) > 0);
        assert_eq!(
            g.map.cell(idx(206, 372)).res as usize,
            crate::bake::P_SPIRE + 1
        );
        talk(&mut g, "Zaynab al-Rasad");
        assert!(!say(&mut g, "Speak of the star").is_empty());
        well(&g);
    }
}

#[test]
fn the_tide_that_would_not_turn_is_played() {
    // how the two before it ended, what is done with the pearl
    for (moon, star, word, prize) in [
        ("dawn", "hers", "Give it to the sea", "trident"),
        ("home", "tree", "Give it to Maryam", "coconut"),
        ("free", "kept", "Keep it", "pearl"),
    ] {
        let mut g = shipped(1997);
        dusk(&mut g, false);
        // not before those are over
        talk(&mut g, "Maryam bint Salim");
        assert!(say(&mut g, "these bones").contains("all of a piece"));
        say(&mut g, "Farewell");
        assert_eq!(g.tales.how(9), 0);
        for (id, how) in [(7, moon), (8, star)] {
            let k = g.tales.kept.entry(id).or_default();
            (k.begun, k.done) = (true, true);
            k.vals = vec![("ending".into(), Plain::Str(how.into()))];
        }
        g.tales.list.clear();
        g.tales_begin();
        run(&mut g, 0.2);
        talk(&mut g, "Maryam bint Salim");
        say(&mut g, "these bones");
        say(&mut g, "speak to them both");
        say(&mut g, "Farewell");
        talk(&mut g, "Zaynab al-Rasad");
        assert!(say(&mut g, "tide due").contains("manners"));
        say(&mut g, "Farewell");
        if moon == "free" {
            talk(&mut g, "Silme");
            say(&mut g, "The sea has asked");
            say(&mut g, "Only go first");
            say(&mut g, "Farewell");
        } else {
            talk(&mut g, "Ailinel");
            assert!(say(&mut g, "speak with the moon").contains("After dark"));
            say(&mut g, "Farewell");
            stand(&mut g, 211, 84);
            watch(&mut g, &["Wait for the dark"]);
            run(&mut g, 1.6);
            watch(&mut g, if moon == "home" { &["I am sorry"] } else { &[] });
        }
        assert_eq!(g.tales.kept[&9].stage, 2, "{moon}");
        talk(&mut g, "Maryam bint Salim");
        assert!(say(&mut g, "The tide").contains("Crabs"));
        say(&mut g, "Farewell");
        // the water's edge does nothing till they are gone
        stand(&mut g, 204, 384);
        assert!(!g.in_scene());
        stand(&mut g, 205, 379);
        for _ in 0..3 {
            slay(&mut g, MONS[mon_idx("crab")].name);
        }
        stand(&mut g, 204, 384);
        watch(&mut g, &[word]);
        assert_eq!(g.tales.how(9), 2, "{moon}");
        assert!(g.pl.count(item_idx(prize)) > 0);
        let at = |g: &Game, x: i32, y: i32| g.map.cell(idx(x, y));
        assert_eq!(at(&g, 205, 389).res as usize, crate::bake::P_MOONWATER);
        // and the whale of light has gone
        for (x, y) in [(203, 387), (204, 389), (206, 390), (208, 392)] {
            assert_eq!(at(&g, x, y).o, O_NONE);
        }
        talk(&mut g, "Maryam bint Salim");
        assert!(!say(&mut g, "Speak of the tide").is_empty());
        well(&g);
    }
}

#[test]
fn the_eight_legged_essay_is_played() {
    for (word, q, how) in [
        ("Expose him", None, "law"),
        ("Say nothing", None, "all"),
        ("Set a new question", Some("river"), "new"),
    ] {
        let mut g = shipped(640);
        dusk(&mut g, false);
        talk(&mut g, "Master Wei Zheng");
        say(&mut g, "hall sealed");
        say(&mut g, "I will find out");
        say(&mut g, "Farewell");
        stand(&mut g, 125, 1004);
        watch(&mut g, &[]);
        talk(&mut g, "Mistress Bao");
        assert!(say(&mut g, "said in the market").contains("noodles"));
        say(&mut g, "Farewell");
        talk(&mut g, "Fang the copyist");
        say(&mut g, "fair copy");
        say(&mut g, "Farewell");
        talk(&mut g, "Mistress Bao");
        assert!(say(&mut g, "Who drinks flowers").contains("bad handwriting"));
        say(&mut g, "Farewell");
        talk(&mut g, "Sergeant Luo");
        say(&mut g, "locked room");
        say(&mut g, "Farewell");
        talk(&mut g, "Master Wei Zheng");
        say(&mut g, "stolen paper");
        assert!(say(&mut g, "It was Sergeant Luo").contains("own name"));
        talk(&mut g, "Master Wei Zheng");
        say(&mut g, "stolen paper");
        say(&mut g, "It was thee");
        run(&mut g, 0.1);
        let a: Vec<&str> = [word].into_iter().chain(q).collect();
        watch(&mut g, &a);
        assert_eq!(g.tales.how(10), 2, "{how}");
        assert_eq!(g.pl.count(item_idx("jian")) > 0, how == "new");
        talk(&mut g, "Master Wei Zheng");
        assert!(!say(&mut g, "How did they do").is_empty());
        well(&g);
    }
}

#[test]
fn the_weavers_reflection_is_played() {
    for (who, words, how) in [
        ("Bai Lian", ["What I saw", "Tell him"], "told"),
        ("Bai Lian", ["What I saw", "Drink this"], "seen"),
        ("Bai Lian", ["What I saw", "Go back"], "monk"),
        ("Brother Fa Zhen", ["The demon", "A white serpent"], "monk"),
    ] {
        let mut g = shipped(1997);
        dusk(&mut g, false);
        talk(&mut g, "Brother Fa Zhen");
        say(&mut g, "watching for");
        say(&mut g, "I will look");
        say(&mut g, "Farewell");
        stand(&mut g, 196, 1116);
        watch(&mut g, &["Wait for the moon"]);
        run(&mut g, 1.6);
        watch(&mut g, &[]);
        talk(&mut g, who);
        say(&mut g, words[0]);
        say(&mut g, words[1]);
        bye(&mut g);
        run(&mut g, 0.1);
        if words[1] != "Go back" {
            watch(&mut g, &[]);
        }
        assert_eq!(g.tales.how(11), 2, "{words:?}");
        let i = g.person("Bai Lian").unwrap();
        assert_eq!(
            g.tales.away.contains(&g.ents[i].id),
            how == "monk",
            "{words:?}"
        );
        talk(&mut g, "Xu Wen");
        assert!(!say(&mut g, "How is thy wife").is_empty());
        well(&g);
    }
}

#[test]
fn the_cold_kiln_is_played() {
    for (word, how) in [
        ("western sands", "sand"),
        ("Let it hatch", "stay"),
        ("Build the fire", "burnt"),
    ] {
        let mut g = shipped(640);
        dusk(&mut g, false);
        talk(&mut g, "Potter Tong Mei");
        say(&mut g, "not lit");
        say(&mut g, "I will look");
        assert_eq!(g.map.obj(85, 1059), O_PROP);
        g.quest_use(85, 1059);
        watch(&mut g, &[]);
        talk(&mut g, "Potter Tong Mei");
        assert!(say(&mut g, "The kiln").contains("BAKING"));
        say(&mut g, word);
        bye(&mut g);
        run(&mut g, 0.1);
        if how == "sand" {
            stand(&mut g, 30, 930);
        }
        watch(&mut g, &[]);
        assert_eq!(g.tales.how(12), 2, "{how}");
        assert!(g.pl.count(item_idx("porcelain")) > 0);
        talk(&mut g, "Potter Tong Mei");
        assert!(!say(&mut g, "How does it burn").is_empty());
        well(&g);
    }
}

#[test]
fn a_hold_half_empty_is_filled() {
    let mut g = shipped(1997);
    dusk(&mut g, false);
    talk(&mut g, "Captain Zheng Da");
    say(&mut g, "Ask");
    say(&mut g, "I will fill");
    let gold = g.pl.gold;
    for (it, n) in [("silk", 2), ("porcelain", 2), ("tea", 4)] {
        g.pl.add(Item::new(item_idx(it), n));
        talk(&mut g, "Captain Zheng Da");
        assert!(!say(&mut g, "A Hold Half Empty").is_empty(), "{it}");
        assert_eq!(g.pl.count(item_idx(it)), 0);
    }
    assert_eq!((g.tales.how(13), g.pl.gold), (2, gold + 760));
    // and there is a living in it
    let cost: i64 = [("silk", 2), ("porcelain", 2), ("tea", 4)]
        .iter()
        .map(|&(i, n)| ITEMS[item_idx(i)].price as i64 * n)
        .sum();
    assert!(cost < 500, "{cost}");
}

// ------------------------------------------------- the tales of founded towns

/// A founded town at (x, y), grown up, its tales begun.
fn grown_town(x: i32, y: i32) -> Game {
    use crate::economy::{FOUNDED, GROWN_MOST};
    studio::hand_plan("", true);
    let mut g = Game::new(640);
    g.create("Tess", false, 0, "warrior", [0, 0, 0]);
    g.studio_cmd("enter");
    g.studio_cmd(&format!("look:{x}:{y}"));
    g.studio_cmd(&format!("trade:found:{x}:{y}:Far"));
    assert!(crate::economy::there(FOUNDED), "{x} {y}");
    g.studio_cmd("leave");
    g.sim.economy.growth[0].size = GROWN_MOST;
    for _ in 0..30 {
        g.growth_tick(3.1);
    }
    g.spawners.clear();
    g.ents
        .retain(|e| !matches!(e.k, EK::Mon(_) | EK::Npc(V_GUARD)));
    g.dev_tp(x, y);
    run(&mut g, 0.2);
    assert!(g.tales.town_has(20_000), "{:?}", g.growth.works);
    well(&g);
    g
}
/// The next morning; and tonight.
fn morrow(g: &mut Game) {
    g.time = ((g.time / crate::sim::DAY).floor() + 1.1) * crate::sim::DAY;
    g.sim.economy.growth[0].size = 10;
    run(g, 0.1);
}
fn tonight(g: &mut Game) {
    g.time = ((g.time / crate::sim::DAY).floor() + 0.63) * crate::sim::DAY;
    run(g, 0.1);
}
fn over(g: &Game, k: u16, with: &str) {
    let q = &g.tales.kept[&(20_000 + k)];
    assert!(q.done, "{k}: {q:?}");
    assert!(q.journal.contains(with), "{k}: {}", q.journal);
}
fn fell(g: &mut Game) {
    for _ in 0..12 {
        let Some(i) =
            (1..g.ents.len()).find(|&i| g.ents[i].spawner == QUEST_FOE && !g.ents[i].dead)
        else {
            break;
        };
        g.damage(i, 9999, true);
        run(g, 0.1);
    }
}

#[test]
fn a_founded_towns_tales_are_played_in_every_land() {
    for (x, y) in [(133, 160), (43, 1060), (142, 241), (124, 376), (34, 628)] {
        let mut g = grown_town(x, y);
        let [reeve, a, b, carter] = crate::game::petitions::folk_of(crate::economy::FOUNDED);
        let at = g.growth.sites[0].at;
        println!("{reeve}: {:?}", g.growth.sites[0]);
        // the first, by the kind way
        assert!(talk(&mut g, reeve).iter().any(|t| t.contains("the matter")));
        say(&mut g, "the matter");
        say(&mut g, "go and look");
        bye(&mut g);
        stand(&mut g, at[0].0, at[0].1);
        watch(&mut g, &["Whose spades"]);
        talk(&mut g, reeve);
        say(&mut g, "The men on the road");
        say(&mut g, "Give me the purse");
        bye(&mut g);
        stand(&mut g, at[0].0 + 12, at[0].1);
        stand(&mut g, at[0].0, at[0].1);
        watch(&mut g, &["Count them"]);
        talk(&mut g, reeve);
        say(&mut g, "The men on the road");
        bye(&mut g);
        over(&g, 0, "have been paid");
        // nothing more that day
        assert!(!talk(&mut g, reeve)
            .iter()
            .any(|t| t.contains("watching the road")));
        morrow(&mut g);
        talk(&mut g, reeve);
        say(&mut g, "watching the road");
        say(&mut g, "What was he carrying");
        say(&mut g, "find him");
        bye(&mut g);
        stand(&mut g, at[1].0, at[1].1);
        watch(&mut g, &[]);
        fell(&mut g);
        stand(&mut g, at[2].0, at[2].1);
        run(&mut g, 3.2);
        watch(&mut g, &["What is in the crate", "Take him"]);
        // (kept, and gone on with another day)
        let (plan, save) = (g.studio_text(false), g.save());
        studio::hand_plan(&plan, true);
        let mut g = Game::new(640);
        assert!(g.load(&save));
        g.spawners.clear();
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        for _ in 0..4 {
            g.growth_tick(3.1);
        }
        run(&mut g, 0.3);
        talk(&mut g, reeve);
        say(&mut g, "The cart");
        say(&mut g, "Who paid");
        bye(&mut g);
        watch(&mut g, &[]);
        over(&g, 1, carter);
        // the stone
        morrow(&mut g);
        talk(&mut g, a);
        say(&mut g, "mud to the elbows");
        bye(&mut g);
        talk(&mut g, b);
        say(&mut g, "The boundary stone");
        bye(&mut g);
        tonight(&mut g);
        stand(&mut g, at[3].0 + 1, at[3].1 + 1);
        run(&mut g, 1.2);
        watch(&mut g, &["Say nothing"]);
        talk(&mut g, reeve);
        say(&mut g, "who moves the stone");
        say(&mut g, "your children");
        bye(&mut g);
        watch(&mut g, &[]);
        over(&g, 2, "bench");
        // the light
        morrow(&mut g);
        talk(&mut g, reeve);
        say(&mut g, "Thou art not looking");
        say(&mut g, "go and see");
        bye(&mut g);
        tonight(&mut g);
        stand(&mut g, at[4].0, at[4].1);
        run(&mut g, 1.2);
        fell(&mut g);
        run(&mut g, 1.2);
        watch(&mut g, &["They are safe"]);
        talk(&mut g, reeve);
        say(&mut g, "The other light");
        bye(&mut g);
        over(&g, 3, "answered");
        // and the day
        morrow(&mut g);
        talk(&mut g, reeve);
        say(&mut g, "whispering");
        bye(&mut g);
        watch(&mut g, &["To Far"]);
        over(&g, 4, "the day that thou didst come");
        well(&g);
        assert_eq!(g.map.obj(at[3].0, at[3].1), O_NONE);
    }
    studio::hand_plan("", true);
    let _ = Game::new(640);
}

#[test]
fn a_founded_towns_tales_may_go_ill() {
    let mut g = grown_town(133, 160);
    let [reeve, a, ..] = crate::game::petitions::folk_of(crate::economy::FOUNDED);
    let at = g.growth.sites[0].at;
    talk(&mut g, reeve);
    say(&mut g, "the matter");
    say(&mut g, "go and look");
    bye(&mut g);
    stand(&mut g, at[0].0, at[0].1);
    watch(&mut g, &["drive you off"]);
    fell(&mut g);
    talk(&mut g, reeve);
    say(&mut g, "The men on the road");
    bye(&mut g);
    over(&g, 0, "is clear");
    morrow(&mut g);
    talk(&mut g, reeve);
    say(&mut g, "watching the road");
    say(&mut g, "find him");
    bye(&mut g);
    stand(&mut g, at[1].0, at[1].1);
    watch(&mut g, &[]);
    fell(&mut g);
    stand(&mut g, at[2].0, at[2].1);
    run(&mut g, 3.2);
    watch(&mut g, &["Take the crate"]);
    talk(&mut g, reeve);
    say(&mut g, "The cart");
    say(&mut g, "Let us hear");
    watch(&mut g, &[]);
    bye(&mut g);
    over(&g, 1, "as far as he could");
    morrow(&mut g);
    talk(&mut g, a);
    say(&mut g, "mud to the elbows");
    bye(&mut g);
    tonight(&mut g);
    stand(&mut g, at[3].0 + 1, at[3].1 + 1);
    run(&mut g, 1.2);
    watch(&mut g, &["Good evening"]);
    let luck = g.sim.economy.growth[0].luck;
    talk(&mut g, reeve);
    say(&mut g, "who moves the stone");
    say(&mut g, &format!("It is {a}"));
    bye(&mut g);
    over(&g, 2, "It was wrong");
    assert!(g.sim.economy.growth[0].luck < luck);
    well(&g);
    // the town given up, its tales go with it
    g.studio_cmd("enter");
    g.studio_cmd(&format!("trade:unfound:{}", crate::economy::FOUNDED));
    g.studio_cmd("leave");
    g.growth_tick(3.1);
    assert!(!g.tales.town_has(20_000) && !g.tales.kept.contains_key(&20_000));
    studio::hand_plan("", true);
    let _ = Game::new(640);
}

/// The Ninth King as far as the lamp, with the books it asks for read.
fn lamp(seed: u32, more: &[&str]) -> Game {
    let mut g = shipped(seed);
    let ids = |l: &str| Game::read_of(l);
    talk(&mut g, "Ysolde Penhallow");
    assert!(say(&mut g, "counted that").contains("Listen"));
    say(&mut g, "I will find out");
    assert_eq!(g.tales.kept[&14].stage, 1);
    talk(&mut g, "Ysolde Penhallow");
    assert!(say(&mut g, "The school-book").contains("Right to the end"));
    g.pl.read = ids("kings,daybook");
    talk(&mut g, "Ysolde Penhallow");
    assert!(say(&mut g, "The school-book").contains("rest of him"));
    let mark = |g: &Game| g.tales.kept[&14].mark.clone().unwrap().0;
    assert!(mark(&g).contains("Starfall"));
    g.pl.read |= ids("courtesy,door,promises");
    run(&mut g, 4.2);
    assert_eq!(mark(&g), "Ysolde Penhallow");
    g.pl.read |= ids(&more.join(","));
    talk(&mut g, "Ysolde Penhallow");
    assert!(say(&mut g, "The ninth king").contains("Be sure of the name"));
    bye(&mut g);
    assert_eq!(g.tales.kept[&14].stage, 3);
    g
}
fn howe(g: &mut Game) {
    tonight(g);
    g.spawners.clear();
    g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
    stand(g, 40, 40);
    run(g, 1.2);
    stand(g, 123, 29);
    run(g, 1.2);
}

#[test]
fn the_ninth_king_is_named_and_answered() {
    for (seed, last, with, done) in [
        (
            640,
            "put back in the school-book",
            "there are ten of them",
            "said",
        ),
        (1997, "I will come myself", "beginning of a path", "kept"),
        (640, "I will mind the door", "one night off", "night"),
    ] {
        let mut g = lamp(seed, &["letters"]);
        // a wrong name brings something up
        howe(&mut g);
        watch(&mut g, &["Say: Edmer"]);
        assert_eq!(g.tales.kept[&14].stage, 4);
        fell(&mut g);
        howe(&mut g);
        watch(&mut g, &["Say: Ederic", "so late", "Maerwyn", last]);
        well(&g);
        assert_eq!(g.tales.kept[&14].stage, 5);
        assert_eq!(g.sim.sites[1].id, "orcs");
        assert!(g.sim.sites[1].strength <= 41.0);
        talk(&mut g, "Ysolde Penhallow");
        say(&mut g, "I have spoken with him");
        bye(&mut g);
        let q = &g.tales.kept[&14];
        assert!(q.done && q.journal.contains(with), "{done}: {}", q.journal);
        assert!(g.sim.sites[0].base <= 20.0);
        // the school-book has him in it, now
        assert!(g.page(0, 2).0.contains("Ninth was Ederic"));
        assert_eq!(g.page(0, 0).1, Some("kings+"));
        // the howes are as quiet after loading; and he likes to be told things
        let line = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&line));
        run(&mut h, 0.3);
        assert!(h.sim.sites[0].base <= 20.0);
        for _ in 0..3 {
            morrow(&mut h);
        }
        howe(&mut h);
        watch(&mut h, &["price of wool"]);
        well(&h);
        talk(&mut h, "Ysolde Penhallow");
        assert!(say(&mut h, "school-book").len() > 60);
        well(&h);
    }
}

#[test]
fn the_stone_in_her_shoe_is_played_to_its_three_ends() {
    for (seed, last, with, how) in [
        (
            1997,
            vec!["Leave the wall be"],
            "round by the front",
            "front",
        ),
        (
            640,
            vec!["Go through, and stand"],
            "two to mind the door",
            "door",
        ),
        (
            640,
            vec!["none of its own", "which it likes"],
            "is called Yes",
            "dog",
        ),
        (
            1997,
            vec!["none of its own", "Thursday"],
            "is called Thursday",
            "dog",
        ),
    ] {
        let mut g = shipped(seed);
        let topics = talk(&mut g, "Ysolde Penhallow");
        assert!(!topics.iter().any(|t| t.contains("sister")), "{topics:?}");
        g.ui_cmd("close");
        let k = g.tales.kept.entry(14).or_default();
        (k.begun, k.done, k.stage) = (true, true, 5);
        g.pl.read = Game::read_of("tables");
        talk(&mut g, "Ysolde Penhallow");
        assert!(say(&mut g, "He had a sister").contains("Thursday"));
        say(&mut g, "somebody must tell her");
        bye(&mut g);
        howe(&mut g);
        watch(&mut g, &[]);
        assert_eq!(g.tales.kept[&15].stage, 2);
        // the orc at the edge of the camp, and the way in
        talk(&mut g, "Grashka the ganger");
        assert!(!g.truce);
        assert!(say(&mut g, "I must see the Witch").contains("creak"));
        say(&mut g, "Run");
        bye(&mut g);
        assert!(g.truce);
        run(&mut g, 1.2);
        assert_ne!(g.map.obj(40, 126), O_NONE);
        // the wrong thing said, and then the right one
        stand(&mut g, 42, 126);
        run(&mut g, 1.2);
        watch(&mut g, &["A nail"]);
        stand(&mut g, 44, 119);
        run(&mut g, 1.2);
        stand(&mut g, 42, 126);
        run(&mut g, 1.2);
        let mut a = vec!["never any stone"];
        a.extend(last);
        watch(&mut g, &a);
        let line = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&line));
        for g in [&mut g, &mut h] {
            run(g, 0.4);
            well(g);
            let q = &g.tales.kept[&15];
            assert!(q.done && q.journal.contains(with), "{how}: {}", q.journal);
            assert!(g.truce && g.sim.sites[1].strength <= 24.1);
            let seen = |g: &Game, n: &str| {
                let i = g.person(n).unwrap();
                !g.tales.away.contains(&g.ents[i].id)
            };
            assert_eq!(seen(g, "Maerwyn"), how != "door");
            assert_eq!(seen(g, "Ederic"), how == "dog");
            assert_eq!(seen(g, "the black dog"), how == "dog");
            if how != "door" {
                talk(g, "Maerwyn");
                assert!(say(g, "How is he").len() > 60);
                bye(g);
            }
            if how == "dog" {
                talk(g, "the black dog");
                assert!(say(g, "Good ").contains("leans on thee"));
                bye(g);
            }
            talk(g, "Ysolde Penhallow");
            assert!(say(g, "And his sister").len() > 60);
            bye(g);
        }
    }
}

#[test]
fn the_orcs_let_one_by_who_is_told_to_pass() {
    for truce in [false, true] {
        let mut g = shipped(640);
        g.truce = truce;
        let orc = MONS.iter().position(|m| m.id == "orc").unwrap();
        let id = g.nid();
        let e = Ent::new(id, EK::Mon(orc), "an orc".into(), 34, 120, 55);
        g.ents.push(e);
        stand(&mut g, 36, 121);
        run(&mut g, 8.0);
        let o = g.ents.iter().find(|e| e.id == id).unwrap();
        assert_eq!(o.combat.target == 0, truce);
    }
}

#[test]
fn the_short_noon_is_played_to_its_three_ends() {
    for (seed, how) in [(640, "drums"), (1997, "play"), (1997, "shut")] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        // what is built there stands clear, and can be walked to
        stand(&mut g, 128, 279);
        run(&mut g, 1.0);
        for (x, y) in [(126, 266), (114, 283)] {
            assert_ne!(g.map.obj(x, y), O_NONE);
            assert!(
                g.map.find_path_as(128, 279, x, y, 2, PERSON).is_some(),
                "{x} {y}"
            );
        }
        talk(&mut g, "Revati Joshi");
        assert!(say(&mut g, "What dost thou measure").contains("four minutes"));
        say(&mut g, "three shadows");
        bye(&mut g);
        for (x, y) in [(126, 269), (138, 296), (114, 297)] {
            // (one in the morning, and it is waited for)
            dusk(&mut g, false);
            stand(&mut g, x, y);
            run(&mut g, 1.2);
            watch(&mut g, &["Wait here"]);
        }
        talk(&mut g, "Revati Joshi");
        assert!(say(&mut g, "three shadows").contains("due north"));
        assert!(say(&mut g, "great temple").contains("EAST"));
        talk(&mut g, "Revati Joshi");
        say(&mut g, "three shadows");
        assert!(say(&mut g, "dry stepwell").contains("ow"));
        bye(&mut g);
        assert_eq!(g.tales.kept[&16].stage, 2);
        g.pl.read = if how == "play" {
            Game::read_of("well")
        } else {
            0
        };
        stand(&mut g, 116, 283);
        run(&mut g, 1.2);
        let end = match how {
            "drums" => {
                watch(&mut g, &["nobody knew"]);
                talk(&mut g, "Revati Joshi");
                say(&mut g, "surprise");
                assert!(say(&mut g, "Loud").contains("strikes out one line"));
                bye(&mut g);
                talk(&mut g, "Govind the drummer");
                assert!(say(&mut g, "big drum").contains("dust"));
                bye(&mut g);
                stand(&mut g, 138, 296);
                run(&mut g, 1.2);
                watch(&mut g, &[]);
                "one line gone"
            }
            "play" => {
                watch(&mut g, &["Under the stones"]);
                talk(&mut g, "Old Mohan the player");
                say(&mut g, "found thee a Well");
                bye(&mut g);
                stand(&mut g, 138, 296);
                run(&mut g, 1.2);
                watch(&mut g, &["Wait. It is"]);
                "every noon since"
            }
            _ => {
                watch(&mut g, &["Give back"]);
                "only the stone"
            }
        };
        let q = &g.tales.kept[&16];
        assert!(q.done && q.journal.contains(end), "{how}: {}", q.journal);
        for who in ["Revati Joshi", "Govind the drummer", "Old Mohan the player"] {
            let t = talk(&mut g, who);
            assert!(say(&mut g, &t[0]).len() > 40);
            bye(&mut g);
        }
        // and the sun goes out again, some day or other, for those who chose it
        g.eclipse = (0.0, 0.0);
        let mut seen = false;
        for _ in 0..60 {
            morrow(&mut g);
            g.time = ((g.time / crate::sim::DAY).floor() + 0.26) * crate::sim::DAY;
            run(&mut g, 1.2);
            seen |= g.eclipse.1 > 0.0;
        }
        assert_eq!(seen, how == "drums");
        well(&g);
    }
}

#[test]
fn an_eclipse_comes_and_goes_and_lamps_are_lit_in_it() {
    let mut g = shipped(640);
    dusk(&mut g, false);
    assert!(!g.lamps_lit());
    g.eclipse.1 = 20.0;
    run(&mut g, 8.0);
    assert!(g.eclipse.0 == 1.0 && g.lamps_lit() && g.daylight().0 == 0.0);
    run(&mut g, 14.0);
    assert!(g.eclipse == (0.0, 0.0) && !g.lamps_lit());
}

#[test]
fn the_twelfth_game_is_finished_in_three_ways() {
    for (seed, last, with) in [
        (640, "Queen to g7", "Queen Edlin won it"),
        (1997, "Queen takes the rook", "nobody lost"),
        (640, "Queen to g3", "has lost it, beautifully"),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        stand(&mut g, 196, 79);
        run(&mut g, 1.0);
        assert_ne!(g.map.obj(197, 76), O_NONE);
        talk(&mut g, "Faelar of the watch");
        assert!(say(&mut g, "What dost thou guard").contains("not over"));
        bye(&mut g);
        talk(&mut g, "Aelindra");
        assert!(say(&mut g, "Whose move").contains("She was letting me"));
        say(&mut g, "I will find her move");
        bye(&mut g);
        // Liriel's two, with a wrong one between
        talk(&mut g, "Liriel");
        say(&mut g, "ivory queen");
        bye(&mut g);
        watch(&mut g, &["Rook to e8", "Knight to e6"]);
        assert!(!g.tales.carried().any(|c| c.0 == "the ivory queen"));
        talk(&mut g, "Liriel");
        say(&mut g, "ivory queen");
        bye(&mut g);
        watch(&mut g, &["Knight to f7"]);
        assert!(g.map.reach[idx(172, 88)]);
        stand(&mut g, 172, 88);
        run(&mut g, 1.2);
        assert!(g.tales.carried().any(|c| c.0 == "the ivory queen"));
        g.pl.read = Game::read_of("courtesy");
        stand(&mut g, 177, 85);
        run(&mut g, 1.5);
        assert_eq!(g.tales.kept[&17].stage, 2);
        talk(&mut g, "Aelindra");
        say(&mut g, "play her side");
        bye(&mut g);
        watch(&mut g, &[last]);
        let q = &g.tales.kept[&17];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        assert!(g.tales.carried().next().is_none());
        // and a game a day, for as long as anyone likes
        for first in [
            "Rook to h7",
            "Queen to e6",
            "Rook to h3",
            "a knight",
            "on f7",
            "Rook to e8",
            "Knight to f7",
        ] {
            morrow(&mut g);
            g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
            talk(&mut g, "Aelindra");
            say(&mut g, "Shall we have a game");
            bye(&mut g);
            watch(&mut g, &[first]);
            talk(&mut g, "Aelindra");
            assert!(say(&mut g, "Shall we have a game").contains("Tomorrow"));
            bye(&mut g);
        }
        for who in ["Liriel", "Faelar of the watch"] {
            let t = talk(&mut g, who);
            assert!(say(&mut g, &t[0]).len() > 40);
            bye(&mut g);
        }
        well(&g);
    }
    use crate::bake::plates::known;
    assert!(known("board:7k/7p/7P/3r2Q1/8/8/5PPP/6K1"));
    assert!(!known("board:7k/7p/7P/3r2Q1/8/8/5PPP") && !known("board:9/8/8/8/8/8/8/x7"));
}

#[test]
fn eight_horses_pull_and_the_bowls_hold() {
    for (seed, last, with) in [
        (640, "Let Anna try", "with one finger"),
        (1997, "Leave it as it is", "nobody has opened them"),
        (640, "There is a black dog", "found a good home"),
    ] {
        let mut g = shipped(seed);
        let gone = |g: &Game, n: &str| g.tales.away.contains(&g.ents[g.person(n).unwrap()].id);
        if last.contains("dog") {
            let k = g.tales.kept.entry(15).or_default();
            (k.begun, k.done) = (true, true);
            let k = g.tales.at(15).unwrap();
            let keep = g.tales.list[k]
                .lua
                .as_ref()
                .unwrap()
                .globals
                .borrow()
                .gets("keep");
            let Value::Table(keep) = keep else { panic!() };
            keep.borrow_mut().sets("ending", Value::str("dog"));
        }
        dusk(&mut g, false);
        stand(&mut g, 213, 125);
        run(&mut g, 1.0);
        assert_ne!(g.map.obj(215, 127), O_NONE);
        assert!(gone(&g, "Bruno") && gone(&g, "the grey"));
        talk(&mut g, "Burgomaster Gereke");
        assert!(say(&mut g, "What are the bowls").contains("eight horses"));
        assert!(say(&mut g, "What holds them").contains("leaning on us"));
        say(&mut g, "Yes. I should");
        bye(&mut g);
        talk(&mut g, "Canon Albrecht");
        say(&mut g, "about a candle");
        assert!(say(&mut g, "grandmother").contains("leak"));
        talk(&mut g, "Canon Albrecht");
        say(&mut g, "about a candle");
        assert!(say(&mut g, "where is the harm").contains("pound of wax"));
        bye(&mut g);
        for (order, answer) in [
            ("Max, Grete", "wall down"),
            ("Lise, Max", "Hollowbrook"),
            ("Max, Lise, Grete", "NOTICE"),
        ] {
            talk(&mut g, "Brandt the carter");
            say(&mut g, "they bite");
            assert!(say(&mut g, order).contains(answer), "{order}");
            bye(&mut g);
        }
        assert_eq!(g.tales.kept[&18].stage, 2);
        talk(&mut g, "Burgomaster Gereke");
        say(&mut g, "I have the wax");
        bye(&mut g);
        if seed == 640 {
            watch(&mut g, &["The great rivet", "It breathes"]);
        } else {
            watch(&mut g, &["Where the pipe"]);
        }
        talk(&mut g, "Burgomaster Gereke");
        say(&mut g, "It is time");
        say(&mut g, "Send for the horses");
        bye(&mut g);
        watch(&mut g, &[last]);
        let q = &g.tales.kept[&18];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        assert!(!gone(&g, "Bruno"));
        let there: Vec<_> = (g.ents.iter())
            .filter(|e| {
                e.guise.is_some()
                    && (205.0..226.0).contains(&e.x)
                    && e.y < 300.0
                    && !e.name.contains("dog")
            })
            .collect();
        assert_eq!(there.len(), 8);
        for who in [
            "Burgomaster Gereke",
            "Canon Albrecht",
            "Brandt the carter",
            "Little Anna",
        ] {
            let t = talk(&mut g, who);
            assert!(say(&mut g, &t[0]).len() > 40);
            bye(&mut g);
        }
        // put away by night, and out again on the fifth day
        tonight(&mut g);
        run(&mut g, 2.2);
        assert!(gone(&g, "Bruno"));
        let day = (g.time / crate::sim::DAY).floor() as i64;
        g.time = ((day / 5 + 1) * 5) as f32 * crate::sim::DAY + 0.26 * crate::sim::DAY;
        stand(&mut g, 213, 125);
        run(&mut g, 9.0);
        assert!(!gone(&g, "Bruno"));
        assert!(g
            .journal
            .iter()
            .any(|l| l.1.contains("Eight horses give it up")));
        well(&g);
    }
}

#[test]
fn the_moon_is_led_to_the_cellar_of_hours() {
    for (seed, last, with) in [
        (640, "Take only what is hers", "asks three times"),
        (1997, "Draw the corks", "Nobody is late"),
        (640, "Which of these are thine", "an hour of his own"),
    ] {
        let mut g = shipped(seed);
        g.pl.read = Game::read_of("letters");
        dusk(&mut g, false);
        stand(&mut g, 148, 817);
        run(&mut g, 1.0);
        assert_ne!(g.map.obj(145, 813), O_NONE);
        talk(&mut g, "Inês the lamplighter");
        assert!(say(&mut g, "carry that ladder").contains("nineteen on Monday"));
        say(&mut g, "I will speak");
        bye(&mut g);
        talk(&mut g, "Senhor Quando");
        assert!(say(&mut g, "fifty years").contains("not at all ashamed"));
        assert!(say(&mut g, "Maerwyn").contains("not HIM"));
        bye(&mut g);
        assert_eq!(g.tales.kept[&19].stage, 2);
        // by day it is only a mirror
        stand(&mut g, 152, 834);
        run(&mut g, 1.2);
        watch(&mut g, &["Wait here"]);
        stand(&mut g, 140, 834);
        run(&mut g, 1.2);
        stand(&mut g, 152, 834);
        run(&mut g, 1.2);
        // the first room, thrown away and then done; the others
        let mut a = vec![
            "Turn B",
            "Turn B",
            "Turn B",
            "Turn B",
            "Try again",
            "Turn A",
            "Turn C",
        ];
        a.extend(["Turn D", "Turn E", "Turn F"]);
        a.extend(THIRD);
        a.push(last);
        watch(&mut g, &a);
        let q = &g.tales.kept[&19];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        talk(&mut g, "Senhor Quando");
        say(&mut g, "an hour to spare");
        say(&mut g, "On to midnight");
        bye(&mut g);
        watch(&mut g, &[]);
        assert!(
            g.clock_hour() < 1.0 || g.clock_hour() > 23.5,
            "{}",
            g.clock_hour()
        );
        talk(&mut g, "Inês the lamplighter");
        assert!(say(&mut g, "How is the time").len() > 60);
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    assert!(known("mirrors:0:.a.*/..b.") && plate("mirrors:0:.a.*/..b.").is_some());
    assert!(!known("mirrors:3:.a.*/..b.") && !known("mirrors:0:.a.*/..b") && !known("mirrors:0"));
}
/// How the third room is done.
const THIRD: [&str; 4] = ["Turn B", "Turn C", "Turn D", "Turn F"];

#[test]
fn a_lamp_and_a_cloth_show_who_she_was() {
    for (seed, last, with) in [
        (640, "Hold his sleeve", "has seen his wife"),
        (1997, "Let him go round", "eleven socks"),
        (640, "Give him the rods", "The Eleventh Sock"),
    ] {
        let mut g = shipped(seed);
        if seed == 1997 {
            g.pl.read = Game::read_of("rubbing");
        }
        dusk(&mut g, false);
        stand(&mut g, 114, 1021);
        run(&mut g, 1.0);
        assert_ne!(g.map.obj(111, 1019), O_NONE);
        talk(&mut g, "Old Shen the shadow-player");
        say(&mut g, "What is played");
        say(&mut g, "Somebody will know");
        bye(&mut g);
        // as he says that she was: by day one has to wait for dark
        talk(&mut g, "Old Shen the shadow-player");
        assert!(say(&mut g, "upon the cloth").contains("By DAY"));
        say(&mut g, "Wait for dark");
        bye(&mut g);
        watch(&mut g, &[]);
        run(&mut g, 0.6);
        watch(&mut g, &["three gold pins", "like a spear", "One hand"]);
        assert!(!g.tales.kept[&20].done);
        talk(&mut g, "Meng Yu the schoolmistress");
        assert!(say(&mut g, "wear her hair").contains("Out they came"));
        bye(&mut g);
        talk(&mut g, "Auntie Pang the cook");
        assert!(say(&mut g, "cook to the Mengs").contains("On the STEP"));
        bye(&mut g);
        talk(&mut g, "Night-watchman Dou");
        assert!(say(&mut g, "the Mengs' gate").contains("kitten"));
        bye(&mut g);
        talk(&mut g, "General Meng");
        say(&mut g, "about thy wife");
        assert!(say(&mut g, "take with thee").contains("odd one"));
        bye(&mut g);
        assert!(g.tales.kept[&20].journal.contains("put her together"));
        for a in [
            &["down her back", "on the step", "kitten"][..],
            &["down her back", "on the step", "sock", last],
        ] {
            talk(&mut g, "Old Shen the shadow-player");
            say(&mut g, "upon the cloth");
            bye(&mut g);
            watch(&mut g, a);
        }
        let q = &g.tales.kept[&20];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("General Meng", "A fine night"),
            ("Meng Yu the schoolmistress", "been to the play"),
            ("Auntie Pang the cook", "in the pot"),
            ("Night-watchman Dou", "the hour"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 60);
            bye(&mut g);
        }
        talk(&mut g, "Old Shen the shadow-player");
        say(&mut g, "Light the lamp");
        bye(&mut g);
        watch(&mut g, &["kerchief", "Bending", "fan"]);
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    assert!(known("shadow:1--") && plate("shadow:213").is_some());
    assert!(!known("shadow:3--") && !known("shadow:11") && !known("shadow:114"));
}

#[test]
fn the_parrot_says_the_other_half() {
    for (seed, how, with) in [
        (640, "wait for the stamp", "read it from the stage"),
        (1997, "Fetch the nine", "in shawls"),
        (640, "The Manager ought", "who told them"),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        stand(&mut g, 152, 846);
        talk(&mut g, "the Manager");
        assert!(say(&mut g, "Pretty bird").contains("BISHOP"));
        bye(&mut g);
        talk(&mut g, "Florinda the understudy");
        say(&mut g, "not dancing");
        assert!(say(&mut g, "nobody in the room").contains("Eleven years"));
        bye(&mut g);
        for (who, what) in [
            ("Tio Baltasar", "behind the stage"),
            ("Senhor Falcão", "selling the house"),
            ("Dona Zulmira", "About a hatbox"),
        ] {
            talk(&mut g, who);
            assert!(
                say(&mut g, what).contains("beginning of something"),
                "{who}"
            );
            bye(&mut g);
        }
        for (first, rest) in [
            ("Who took", "BISHOP"),
            ("Eleven years", "HATBOX"),
            ("third stair", "creaks"),
            ("Sign here", "GIRLS"),
            ("box is light", "until midnight"),
        ] {
            talk(&mut g, "the Manager");
            say(&mut g, "Begin a sentence");
            assert!(say(&mut g, first).contains(rest));
            bye(&mut g);
        }
        for (who, stage) in [
            ("Tio Baltasar went", 1),
            ("Falcão has it", 1),
            ("Dona Zulmira took", 2),
        ] {
            talk(&mut g, "Florinda the understudy");
            say(&mut g, "About the hatbox");
            say(&mut g, who);
            bye(&mut g);
            assert_eq!(g.tales.kept[&21].stage, stage);
        }
        talk(&mut g, "Dona Zulmira");
        say(&mut g, "who signed");
        say(&mut g, how);
        bye(&mut g);
        watch(
            &mut g,
            if how.contains("Manager") {
                &["Eleven years"]
            } else {
                &[]
            },
        );
        run(&mut g, 1.2);
        let q = &g.tales.kept[&21];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("Florinda the understudy", "Hast thou danced"),
            ("Dona Zulmira", "How is the house"),
            ("Senhor Falcão", "How is business"),
            ("the Manager", "Good evening"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 60);
            bye(&mut g);
        }
        well(&g);
    }
}

#[test]
fn the_hands_are_read_and_answered() {
    for (seed, how, with) in [
        (640, "Fetch Kamala", "two pairs of hands"),
        (1997, "Say it again, for her", "no talent whatever"),
        (640, "Tie the bells", "stop rowing"),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        stand(&mut g, 145, 269);
        talk(&mut g, "Kamala the dancer");
        say(&mut g, "standing in the doorway");
        say(&mut g, "no other way");
        bye(&mut g);
        for who in [
            "Phulmati the garland-seller",
            "Govind the drummer",
            "Nandu the boatman",
        ] {
            talk(&mut g, who);
            say(&mut g, "What is this sign");
            bye(&mut g);
            watch(&mut g, &[]);
        }
        talk(&mut g, "Savitri Amma");
        say(&mut g, "thou art saying");
        say(&mut g, "Sit with her");
        bye(&mut g);
        watch(&mut g, &[]);
        run(&mut g, 0.6);
        watch(
            &mut g,
            &[
                "Go home",
                "Run away",
                "finished",
                "Say it again",
                "moon is up",
                "Little doe",
                "A flower",
                "Say it again",
                "moon is up",
                "Little doe",
                "Come out",
            ],
        );
        assert_eq!(g.tales.kept[&22].stage, 2);
        talk(&mut g, "Kamala the dancer");
        assert!(say(&mut g, "Savitri Amma").contains("'the door'"));
        bye(&mut g);
        talk(&mut g, "Savitri Amma");
        say(&mut g, "(Answer her)");
        bye(&mut g);
        run(&mut g, 0.6);
        watch(
            &mut g,
            &[
                "The bee",
                "The river",
                "The lotus",
                "Try again",
                "The flag",
                "The deer",
                "The lotus",
                how,
            ],
        );
        let q = &g.tales.kept[&22];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("Savitri Amma", "Greet her"),
            ("Kamala the dancer", "say today"),
            ("Phulmati the garland-seller", "How is trade"),
            ("Nandu the boatman", "How is the river"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 60);
            bye(&mut g);
        }
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    assert!(known("hands:a-f") && plate("hands:bde").is_some());
    assert!(!known("hands:abg") && !known("hands:ab"));
}

/// The One Who Stepped Down, to its three ends; and what then stands upon
/// the stone.
#[test]
fn the_one_who_stepped_down_is_found() {
    use crate::bake::P_EMPTY;
    let stands = |g: &Game, x: i32, y: i32| g.map.cell(idx(x, y)).res as usize + 256 - P_EMPTY;
    for (seed, how, with, left, yard) in [
        (640, "Put her back", "catching", 1, 4),
        (1997, "Carve Noor", "libel", 2, 1),
        (640, "Put a mirror", "whoever stops before it", 3, 1),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        stand(&mut g, 126, 299);
        assert_eq!((stands(&g, 117, 297), stands(&g, 157, 292)), (0, 5));
        talk(&mut g, "Mallappa the stone-cutter");
        assert!(say(&mut g, "under the shawl").contains("My aunt"));
        bye(&mut g);
        talk(&mut g, "Begum Noor");
        say(&mut g, "nobody on it");
        say(&mut g, "I will find her");
        bye(&mut g);
        // the river first, or the foot
        let river = |g: &mut Game| {
            talk(g, "Nandu the boatman");
            say(g, "Who went upon the river");
            bye(g);
            watch(g, &[]);
        };
        if seed == 1997 {
            river(&mut g);
        }
        stand(&mut g, 117, 298);
        g.arrive(Pending::Use(117, 297));
        watch(&mut g, &[]);
        talk(&mut g, "Chhotu");
        assert!(say(&mut g, "left foot").contains("eyelashes"));
        bye(&mut g);
        if seed != 1997 {
            river(&mut g);
        }
        assert_eq!(g.tales.kept[&23].stage, 2);
        talk(&mut g, "Mallappa the stone-cutter");
        say(&mut g, "not thine aunt");
        say(&mut g, "ask Begum Noor");
        bye(&mut g);
        for (who, what) in [
            ("Govind the drummer", "Where did she look"),
            ("Phulmati the garland-seller", "What had she in her hand"),
            ("Savitri Amma", "Ask her about Noor"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 60);
            bye(&mut g);
        }
        talk(&mut g, "Mallappa the stone-cutter");
        say(&mut g, "I know how she looked");
        bye(&mut g);
        watch(
            &mut g,
            &[
                "Straight",
                "Solemn",
                "A lotus",
                "Begin again",
                "Aside",
                "Laughing",
                "A lamp",
                "Begin again",
                "Aside",
                "Trying",
                "A mirror",
                "Begin again",
                "Down",
                "Trying",
                "A lamp",
                "Begin again",
                "Aside",
                "Trying",
                "A lamp",
            ],
        );
        assert_eq!(g.tales.kept[&23].stage, 3);
        assert_eq!(stands(&g, 157, 292), 1);
        talk(&mut g, "Begum Noor");
        say(&mut g, "I have found her");
        bye(&mut g);
        watch(&mut g, &[how]);
        let q = &g.tales.kept[&23];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        assert_eq!((stands(&g, 117, 297), stands(&g, 157, 292)), (left, yard));
        for (who, what) in [
            ("Begum Noor", "And Mallappa"),
            ("Mallappa the stone-cutter", "What art thou making"),
            ("Chhotu", "How is trade"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 60);
            bye(&mut g);
        }
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in [
        "the left foot",
        "the aunt",
        "as she is now",
        "the tenth dancer",
        "face:a-c",
    ] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    assert!(!known("face:abd") && !known("face:ab"));
}

/// The Fourth Was Laughing: the four pieces in any order, the dance by
/// night, and its three ends.
#[test]
fn the_fourth_was_laughing_is_played() {
    use crate::bake::P_REVUE4;
    for (seed, how, with, hung, seat) in [
        (
            640,
            "kept thy place",
            "the barrel",
            4,
            Some(("Old Linnet", (201, 212))),
        ),
        (
            1997,
            "shown Pippa",
            "hardly changed",
            2,
            Some(("Pippa", (203, 210))),
        ),
        (640, "a moment yet", "only be a moment", 2, None),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        let wall = |g: &Game| g.map.cell(idx(190, 210)).res as usize + 256 - P_REVUE4;
        assert_eq!(wall(&g), 2);
        talk(&mut g, "Aunt Mirewen");
        say(&mut g, "there were four");
        say(&mut g, "somebody were to find her");
        bye(&mut g);
        let mut all = [
            ("Tamsil", "fourth cup"),
            ("Ithwen who mends", "mend most"),
            ("Borin at the back", "until he wakes"),
            ("Caelion the painter", "four of them"),
        ];
        if seed == 1997 {
            all.reverse();
        }
        for (who, what) in all {
            assert_eq!(g.tales.kept[&31].stage, 1);
            talk(&mut g, who);
            say(&mut g, what);
            bye(&mut g);
            if who == "Tamsil" {
                watch(&mut g, &[]);
            }
        }
        assert_eq!(g.tales.kept[&31].stage, 2);
        // by day the lake is full of sky
        talk(&mut g, "Caelion the painter");
        assert!(say(&mut g, "the fourth part").contains("full of sky"));
        say(&mut g, "wait here");
        bye(&mut g);
        run(&mut g, 0.5);
        if g.in_scene() {
            watch(&mut g, &[]);
        }
        assert!(g.clock_hour() >= 20.0 || g.clock_hour() < 5.0);
        talk(&mut g, "Caelion the painter");
        say(&mut g, "the fourth part");
        bye(&mut g);
        watch(
            &mut g,
            &[
                "hand",
                "hand",
                "Leap",
                "Turn",
                "Once more",
                "hand",
                "Turn",
                "under",
                "Leap",
                "How long",
            ],
        );
        assert_eq!(g.tales.kept[&31].stage, 3);
        talk(&mut g, "Old Linnet");
        say(&mut g, "only be a moment");
        bye(&mut g);
        watch(&mut g, &["laughing at", how]);
        talk(&mut g, "Old Linnet");
        assert!(say(&mut g, "say to them").len() > 60);
        bye(&mut g);
        talk(&mut g, "Aunt Mirewen");
        say(&mut g, "about Linnet");
        bye(&mut g);
        watch(&mut g, &[]);
        let q = &g.tales.kept[&31];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        assert_eq!(wall(&g), hung);
        for (who, what) in [
            ("Aunt Mirewen", "And the fourth"),
            ("Tamsil", "Four cups"),
            ("Ithwen who mends", "How are the dresses"),
            ("Borin at the back", "Sit down by him"),
            ("Caelion the painter", "What art thou painting"),
            ("Pippa", "dancing"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 30, "{who}");
            bye(&mut g);
        }
        // at dusk she is upon the stage; and not in her seat as well
        g.time = ((g.time / crate::sim::DAY).floor() + 1.5) * crate::sim::DAY;
        stand(&mut g, 197, 211);
        run(&mut g, 3.0);
        let two = |g: &Game, who: &str| {
            let of = |e: &&Ent| e.name == who && !g.tales.away.contains(&e.id);
            g.ents
                .iter()
                .filter(of)
                .map(|e| (e.y < 209.5, e.id))
                .collect::<Vec<_>>()
        };
        match seat {
            Some((who, at)) => {
                let v = two(&g, who);
                assert!(v.len() == 1 && v[0].0, "{who}: {v:?}");
                let pic = g.show_prop(v[0].1).unwrap();
                assert!(pic >> 8 == 6 && matches!(pic & 255, 70 | 71 | 255), "{pic}");
                assert!(g.dance_talk(v[0].1).is_some());
                stand(&mut g, 100, 90);
                assert_eq!(two(&g, who).len(), 1);
                // (or a step from it, as anybody may be from their place)
                let i = g.find(two(&g, who)[0].1).unwrap();
                let d = g.ents[i].dist(at.0 as f32, at.1 as f32);
                assert!(d < 3.0, "back in her seat: {d}");
            }
            None => assert_eq!(g.shows.iter().map(|s| s.cast.len()).max(), Some(10)),
        }
        // (before they begin, she is in the Hall like anybody else)
        g.time = (g.time / crate::sim::DAY).floor() * crate::sim::DAY + crate::sim::DAY * 1.08;
        // whoever has come is there, and again when the game is taken up
        if let Some((who, at)) = seat {
            let there = |g: &mut Game| {
                stand(g, 197, 212);
                run(g, 3.0);
                let i = g.person(who).unwrap();
                let (x, y) = g.ents[i].tile();
                assert!(
                    (x - at.0).abs() + (y - at.1).abs() <= 3,
                    "{who} at {x}, {y}"
                );
            };
            there(&mut g);
            let save = g.save();
            let mut h = shipped(seed);
            assert!(h.load(&save));
            run(&mut h, 0.3);
            there(&mut h);
            assert_eq!(wall(&h), hung);
            well(&h);
        }
        well(&g);
    }
    // and one can see what comes of it without playing it
    let mut g = shipped(640);
    assert!(g
        .console("quest end the fourth was laughing never")
        .contains("pippa"));
    let r = g.console("quest end the fourth was laughing pippa");
    assert!(r.contains("has ended"), "{r}");
    g.time = (g.time / crate::sim::DAY).floor() * crate::sim::DAY + crate::sim::DAY * 1.5;
    stand(&mut g, 197, 211);
    run(&mut g, 3.0);
    assert!(g.shows.iter().any(|s| s.cast.len() == 11));
    well(&g);
    use crate::bake::plates::{known, plate};
    for p in [
        "steps:h-u-",
        "four cups",
        "the fourth",
        "the barrel",
        "all four of them",
        "the same laugh",
        "by the brook",
    ] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    assert!(!known("steps:htu") && !known("steps:htux"));
}

/// The One With No Name On It: only when the tree is up; and its three ends.
#[test]
fn the_one_with_no_name_on_it_is_given() {
    for (seed, how, with) in [
        (640, "Write his name", "one of the letters backwards"),
        (1997, "Let us ALL", "forty-one of them"),
        (640, "read out the names", "a blank card at the bottom"),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        talk(&mut g, "Little Nan");
        assert!(say(&mut g, "in the box").contains("The star"));
        bye(&mut g);
        assert!(!g.console("festival midwinter").starts_with('!'));
        run(&mut g, 1.5);
        assert!(g.fair.is_some());
        talk(&mut g, "Little Nan");
        say(&mut g, "the matter");
        say(&mut g, "Grandfather Hollin");
        bye(&mut g);
        talk(&mut g, "Widow Thimble");
        assert!(say(&mut g, "parcels under").contains("arms"));
        bye(&mut g);
        talk(&mut g, "Osgood the lamplighter");
        assert!(say(&mut g, "parcels under").contains("blowing"));
        bye(&mut g);
        talk(&mut g, "Little Nan");
        say(&mut g, "Let me see");
        bye(&mut g);
        watch(
            &mut g,
            &["long", "little", "soft", "round", "brown", "will do"],
        );
        talk(&mut g, "Little Nan");
        say(&mut g, "I know whose");
        say(&mut g, "Put the tags on");
        bye(&mut g);
        watch(
            &mut g,
            &[
                "Joan",
                "Hob",
                "Maud",
                "Perkin",
                "Take the tags",
                "Joan",
                "Maud",
                "Hob",
                "Perkin",
                "Take the tags",
                "Joan",
                "Maud",
                "Perkin",
                "Hob",
            ],
        );
        assert_eq!(g.tales.kept[&24].stage, 2);
        talk(&mut g, "Osgood the lamplighter");
        assert!(say(&mut g, "brown parcel").contains("What brown parcel"));
        bye(&mut g);
        talk(&mut g, "Widow Thimble");
        assert!(say(&mut g, "holly on it").contains("farthings"));
        say(&mut g, "twelve years ago");
        bye(&mut g);
        talk(&mut g, "Osgood the lamplighter");
        say(&mut g, "Twelve years ago");
        bye(&mut g);
        watch(&mut g, &["(Look at the string"]);
        assert_eq!(g.tales.kept[&24].stage, 3);
        talk(&mut g, "Little Nan");
        say(&mut g, "who the brown one is for");
        bye(&mut g);
        run(&mut g, 0.6);
        watch(&mut g, &[how]);
        let q = &g.tales.kept[&24];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("Little Nan", "And the brown one"),
            ("Widow Thimble", "with holly"),
            ("Osgood the lamplighter", "A fine night"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 60);
            bye(&mut g);
        }
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in [
        "the brown one",
        "the mittens",
        "forty-one parcels",
        "who reads the names",
        "tags:jm--",
    ] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    assert!(!known("tags:abc-") && !known("tags:jhp"));
}

#[test]
fn hush_is_said_to_what_is_under_the_ice() {
    for (seed, how, with) in [
        (640, vec!["Say it once more"], "boots in their hands"),
        (
            1997,
            vec!["Ask it what", "She went south"],
            "doing the tune by turns",
        ),
        (640, vec!["Fetch the others"], "eleven verses"),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        talk(&mut g, "Hallgerd the net-mender");
        assert!(say(&mut g, "in the net").contains("a sheet"));
        assert!(say(&mut g, "What else").contains("DOWN"));
        bye(&mut g);
        for (who, ask, then, word) in [
            (
                "Orm of the night gate",
                "Hast thou slept",
                "And what woke",
                "AGAIN",
            ),
            ("Tosti", "yawn", "I have not slept", "LITTLE"),
            ("Bergljot the brewster", "up early", "Has anything", "HUSH"),
        ] {
            talk(&mut g, who);
            say(&mut g, ask);
            assert!(say(&mut g, then).contains(word), "{who}");
            bye(&mut g);
        }
        assert_eq!(g.tales.kept[&25].stage, 2);
        // by day there is only a gull
        stand(&mut g, 109, 1206);
        assert!(!g.in_scene());
        stand(&mut g, 125, 1206);
        dusk(&mut g, true);
        stand(&mut g, 109, 1206);
        watch(&mut g, &["Go back"]);
        assert_eq!(g.tales.kept[&25].stage, 3);
        // they can be told that it was not only they
        if how[0].contains("others") {
            for who in [
                "Hallgerd the net-mender",
                "Orm of the night gate",
                "Tosti",
                "Bergljot the brewster",
            ] {
                talk(&mut g, who);
                let t = say(
                    &mut g,
                    if who.starts_with("Hall") {
                        "All four"
                    } else {
                        "not only thee"
                    },
                );
                assert!(t.len() > 80, "{who}");
                bye(&mut g);
            }
            dusk(&mut g, true);
        }
        stand(&mut g, 125, 1206);
        stand(&mut g, 109, 1206);
        let mut a = vec![
            "Say the words",
            "Tosti",
            "Berg",
            "Orm",
            "own",
            "Hall",
            "Try it again",
        ];
        a.extend(["Berg", "own", "Tosti", "Hall", "Orm", "Try it again"]);
        a.extend(["Berg", "Tosti", "own", "Hall", "Orm"]);
        a.extend(how);
        watch(&mut g, &a);
        let q = &g.tales.kept[&25];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("Hallgerd the net-mender", "Is it quiet"),
            ("Orm of the night gate", "A quiet watch"),
            ("Tosti", "Dost thou sleep"),
            ("Bergljot the brewster", "How is the ale"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40);
            bye(&mut g);
        }
        well(&g);
    }
}

#[test]
fn who_is_it_is_answered() {
    for (seed, how, with) in [
        (640, vec!["shall be put right"], "round behind"),
        (
            1997,
            vec!["cut it thyself", "Orm clapped"],
            "an old spelling",
        ),
        (640, vec!["(Stand aside"], "changed the rule"),
    ] {
        let mut g = shipped(seed);
        let out = |g: &Game| {
            let n = "the one at the gate";
            g.person(n)
                .is_some_and(|i| !g.tales.away.contains(&g.ents[i].id))
        };
        dusk(&mut g, true);
        run(&mut g, 1.5);
        assert!(!out(&g), "he is not looked for yet");
        talk(&mut g, "Orm of the night gate");
        say(&mut g, "that knocks");
        assert!(say(&mut g, "Then thou knowest").contains("CALLS"));
        bye(&mut g);
        run(&mut g, 1.5);
        talk(&mut g, "the one at the gate");
        say(&mut g, "Good evening");
        bye(&mut g);
        run(&mut g, 0.6);
        watch(&mut g, &["Why dost thou"]);
        assert_eq!(g.tales.kept[&26].stage, 2);
        dusk(&mut g, false);
        // the stone says nothing to one who has not asked
        stand(&mut g, 148, 1202);
        watch(&mut g, &[]);
        talk(&mut g, "Ragnfrid Ketilsdottir");
        assert!(say(&mut g, "About the stone").contains("began to clap"));
        assert!(say(&mut g, "What was his name").contains("Not for a year"));
        bye(&mut g);
        talk(&mut g, "Ivar One-Verse");
        assert!(say(&mut g, "his song").contains("One-Eyed"));
        bye(&mut g);
        talk(&mut g, "Toki the rune-cutter");
        assert!(say(&mut g, "The stone").contains("It is very deep"));
        bye(&mut g);
        stand(&mut g, 148, 1206);
        stand(&mut g, 148, 1202);
        watch(
            &mut g,
            &[
                "THOR", "...RIM", "Go along", "THOR", "GIR", "Go along", "MOTH", "THIRM",
                "Go along", "THOR", "GRIM",
            ],
        );
        assert_eq!(g.tales.kept[&26].stage, 3);
        talk(&mut g, "Toki the rune-cutter");
        assert!(say(&mut g, "cut it again").contains("his hands"));
        bye(&mut g);
        if how[0].contains("aside") {
            talk(&mut g, "Ragnfrid Ketilsdottir");
            say(&mut g, "at the gate");
            assert!(say(&mut g, "What didst thou call").contains("shawl"));
            bye(&mut g);
        }
        dusk(&mut g, true);
        run(&mut g, 1.5);
        talk(&mut g, "the one at the gate");
        say(&mut g, "I know who");
        bye(&mut g);
        run(&mut g, 0.6);
        watch(&mut g, &how);
        let q = &g.tales.kept[&26];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("Orm of the night gate", "Does anybody knock"),
            ("Ragnfrid Ketilsdottir", "How is it"),
            ("Ivar One-Verse", "second verse"),
            ("Toki the rune-cutter", "The stone"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40);
            bye(&mut g);
        }
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in [
        "under the ice",
        "the eye",
        "the town sings",
        "in the snow",
        "two cups",
        "runes:qorgrim",
    ] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    assert!(!known("runes:abcdefg") && !known("runes:qor"));
}

#[test]
fn out_by_a_grain_is_weighed() {
    for (seed, how, with) in [
        (640, "aloud", "holding the door"),
        (1997, "say nothing", "going round again"),
        (640, "never been weighed", "the first in three thousand"),
    ] {
        let mut g = shipped(seed);
        talk(&mut g, "Nadim the guide");
        say(&mut g, "a way in");
        assert!(say(&mut g, "never been in").contains("NEXT, PLEASE"));
        bye(&mut g);
        // in at the doorway, by walking into it
        stand(&mut g, 143, 1358);
        assert!(g.map.in_tomb(g.ents[0].x as i32, g.ents[0].y as i32));
        talk(&mut g, "the king");
        assert!(say(&mut g, "not next").contains("no hurry"));
        bye(&mut g);
        talk(&mut g, "Teti");
        assert!(say(&mut g, "I am next").contains("Three thousand"));
        say(&mut g, "Who else");
        bye(&mut g);
        run(&mut g, 0.6);
        // three and three; one and one; and it cannot get away
        watch(&mut g, &["Three in", "One in"]);
        assert_eq!(g.tales.kept[&27].stage, 3);
        if how.contains("never") {
            talk(&mut g, "Teti");
            assert!(say(&mut g, "who weighs thee").contains("I am staff"));
            bye(&mut g);
        }
        talk(&mut g, "the king");
        say(&mut g, "a mark");
        say(&mut g, "Art thou ready");
        bye(&mut g);
        run(&mut g, 0.6);
        watch(&mut g, &[how]);
        let q = &g.tales.kept[&27];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("Nadim the guide", "How is the trade"),
            if how.contains("never") {
                ("the king", "the work suit")
            } else {
                ("Teti", "going faster")
            },
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40);
            bye(&mut g);
        }
        well(&g);
    }
    // whichever it is, on whatever day: two weighings are enough
    for d in 0..9 {
        let mut g = shipped(640);
        g.time = crate::sim::DAY * (d as f32 + 0.2);
        talk(&mut g, "Nadim the guide");
        say(&mut g, "a way in");
        say(&mut g, "on the step");
        bye(&mut g);
        talk(&mut g, "Teti");
        say(&mut g, "I am next");
        say(&mut g, "Let us see");
        bye(&mut g);
        run(&mut g, 0.6);
        watch(&mut g, &["Three in", "One in"]);
        assert_eq!(g.tales.kept[&27].stage, 3, "day {d}");
    }
}

#[test]
fn short_weight_is_made_up() {
    for (seed, how, with) in [
        (640, "to the Sultana", "Assayer of Salt"),
        (1997, "Shut the window", "bad party"),
        (640, "", "sent out of Zafaran"),
    ] {
        let mut g = shipped(seed);
        dusk(&mut g, false);
        talk(&mut g, "Ibn Sahl the weigher");
        say(&mut g, "three times");
        say(&mut g, "Whom dost");
        bye(&mut g);
        if how.is_empty() {
            talk(&mut g, "Ibn Sahl the weigher");
            say(&mut g, "who it is");
            say(&mut g, "It is Jalil");
            say(&mut g, "All the same");
            bye(&mut g);
            run(&mut g, 0.7);
            watch(&mut g, &[]);
        } else {
            // the wrong ones are answered
            for (w, a) in [
                ("Umm Rashida", "HEAVY"),
                ("Hamdan", "count the sacks"),
                ("Duchess", "a little more than that"),
            ] {
                talk(&mut g, "Ibn Sahl the weigher");
                say(&mut g, "who it is");
                assert!(say(&mut g, w).contains(a), "{w}");
                bye(&mut g);
            }
            talk(&mut g, "Jalil of the Three Shops");
            say(&mut g, "to be weigher");
            assert!(say(&mut g, "are they thine").contains("LACQUER"));
            bye(&mut g);
            talk(&mut g, "Hamdan of the weighing-house");
            say(&mut g, "Who comes");
            assert!(say(&mut g, "no other way").contains("WET"));
            bye(&mut g);
            assert_eq!(g.tales.kept[&28].stage, 1);
            talk(&mut g, "Umm Rashida the gatherer");
            say(&mut g, "damp");
            assert!(say(&mut g, "Didst thou").contains("SPRING"));
            bye(&mut g);
            assert_eq!(g.tales.kept[&28].stage, 2);
            talk(&mut g, "Duchess");
            say(&mut g, "Tuesday");
            assert!(say(&mut g, "salt").contains("a bun"));
            bye(&mut g);
            dusk(&mut g, true);
            stand(&mut g, 50, 1366);
            watch(&mut g, &[]);
            talk(&mut g, "Ibn Sahl the weigher");
            say(&mut g, "who it is");
            say(&mut g, "It is Duchess");
            bye(&mut g);
            run(&mut g, 0.7);
            watch(&mut g, &[how]);
        }
        let q = &g.tales.kept[&28];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        let ibn = if how.is_empty() {
            "What became"
        } else {
            "a pound?"
        };
        let duc = if how.is_empty() {
            "on thy lip"
        } else {
            "Good day"
        };
        for (who, what) in [
            ("Ibn Sahl the weigher", ibn),
            ("Umm Rashida the gatherer", "the gathering"),
            ("Hamdan of the weighing-house", "quiet night"),
            ("Duchess", duc),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40);
            bye(&mut g);
        }
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in ["scales:l", "scales:r", "scales:e", "the broom", "the trial"] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    assert!(!known("scales:x"));
}

#[test]
fn the_door_in_the_tower_is_not_one() {
    fn turn(g: &mut Game, (x, y): (i32, i32), to: &str) {
        g.arrive(Pending::Use(x, y));
        watch(g, &[to]);
    }
    for (seed, how, with) in [
        (640, "from where I began", "a grey stone"),
        (1997, "whoever is next", "a lamp in it"),
        (640, "her mother's", "a white pebble"),
    ] {
        let mut g = shipped(seed);
        talk(&mut g, "Rudo the sweeper");
        say(&mut g, "sweep round it");
        assert!(say(&mut g, "the king say").contains("elbows"));
        bye(&mut g);
        talk(&mut g, "Rudo the sweeper");
        assert!(say(&mut g, "the birds again").contains("waiting to be let in"));
        bye(&mut g);
        for (who, what, then, said) in [
            (
                "Dom Baltasar Pimentel",
                "found out",
                "ask them",
                "the desert",
            ),
            ("Chenjerai the carver", "look at", "A fish", "the next"),
            ("Sekai", "playing", "come from", "over the GRASS"),
        ] {
            talk(&mut g, who);
            say(&mut g, what);
            assert!(say(&mut g, then).contains(said), "{who}");
            bye(&mut g);
        }
        let tower = (216, 1504);
        g.arrive(Pending::Use(tower.0, tower.1));
        watch(&mut g, &[]);
        turn(&mut g, (204, 1507), "West");
        turn(&mut g, (208, 1507), "North");
        turn(&mut g, (212, 1507), "Leave it");
        turn(&mut g, (212, 1507), "East");
        turn(&mut g, (215, 1507), "South");
        turn(&mut g, (214, 1499), "West");
        g.arrive(Pending::Use(tower.0, tower.1));
        watch(&mut g, &[]);
        assert_eq!(g.tales.kept[&29].stage, 1);
        turn(&mut g, (217, 1501), "South");
        run(&mut g, 0.6);
        watch(&mut g, &[]);
        assert_eq!(g.tales.kept[&29].stage, 2);
        talk(&mut g, "Rudo the sweeper");
        say(&mut g, "What is it");
        if how.contains("mother") {
            assert!(say(&mut g, "thy mother's").contains("a SHOE"));
        } else {
            say(&mut g, "everybody who came");
        }
        bye(&mut g);
        g.arrive(Pending::Use(tower.0, tower.1));
        watch(&mut g, &["Not yet"]);
        g.arrive(Pending::Use(tower.0, tower.1));
        let name = ["Say thy name"];
        let n = how.contains("began") as usize;
        watch(&mut g, &[&[how], &name[..n]].concat());
        let q = &g.tales.kept[&29];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        for (who, what) in [
            ("Rudo the sweeper", "still no door"),
            ("Dom Baltasar Pimentel", "thou write"),
            ("Chenjerai the carver", "thou making"),
            ("Sekai", "a stone in it"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40);
            bye(&mut g);
        }
        well(&g);
    }
}

#[test]
fn the_lion_is_tried() {
    for (seed, how, with) in [
        (640, "open his mouth", "stumbles beautifully"),
        (1997, "stand next to me", "Not Proven"),
        (640, "a terrible lion", "seventy cows"),
    ] {
        let mut g = shipped(seed);
        let sits = |g: &Game| {
            let i = g.person("the accused").unwrap();
            !g.tales.away.contains(&g.ents[i].id)
        };
        dusk(&mut g, false);
        talk(&mut g, "Farai the herdsman");
        say(&mut g, "Only the one");
        say(&mut g, "what dost thou say");
        bye(&mut g);
        g.arrive(Pending::Use(200, 1535));
        watch(&mut g, &[]);
        talk(&mut g, "Mbuya Tsitsi");
        assert!(say(&mut g, "hear beasts").contains("the wrong lion"));
        bye(&mut g);
        run(&mut g, 1.5);
        assert!(!sits(&g), "not by day");
        if how.contains("mouth") {
            talk(&mut g, "Mbuya Tsitsi");
            say(&mut g, "the other pot");
            assert!(say(&mut g, "How long").contains("a feather"));
            bye(&mut g);
        }
        if how.contains("next to me") {
            talk(&mut g, "the eighth cow");
            say(&mut g, "the others");
            say(&mut g, "has noticed");
            bye(&mut g);
            talk(&mut g, "Farai the herdsman");
            say(&mut g, "has told me");
            say(&mut g, "say it now");
            bye(&mut g);
        }
        dusk(&mut g, true);
        run(&mut g, 1.5);
        assert!(sits(&g));
        // (he may have a step or two to go to his place)
        run(&mut g, 4.0);
        // (they are seen as what they are)
        let i = g.person("the accused").unwrap();
        // (he gets up now and then, to turn round)
        let lies = (0..100).any(|_| {
            run(&mut g, 0.1);
            g.wild_lies(&g.ents[i])
        });
        assert!(g.wild_row(&g.ents[i]).is_some() && lies);
        stand(&mut g, 190, 1538);
        watch(&mut g, &["let it stand"]);
        g.ents[0].x = 210.0;
        run(&mut g, 60.0);
        dusk(&mut g, true);
        run(&mut g, 1.2);
        stand(&mut g, 190, 1538);
        watch(&mut g, &[how]);
        let q = &g.tales.kept[&30];
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        run(&mut g, 1.5);
        assert!(!sits(&g));
        for (who, what) in [
            ("Farai the herdsman", "the cattle"),
            ("Mbuya Tsitsi", "old gentleman"),
            ("the eighth cow", "Good day"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40);
            bye(&mut g);
        }
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in [
        "bird:1w",
        "bird:5w",
        "bird:6s",
        "the birds sing",
        "the court",
        "seven and seven",
    ] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    assert!(!known("bird:7n") && !known("bird:1x"));
}

/// It Has Sat Down: three ways of coming home, by what she thinks of one.
#[test]
fn it_has_sat_down_is_played() {
    use crate::bake::P_WITCH;
    for (seed, manner, reeve, deny, with) in [
        (
            640,
            "unwell",
            "not going to tell",
            "sit down by her",
            "a peg next to that",
        ),
        (1997, "green back", "", "never anybody", "chain"),
        (
            640,
            "off the grass",
            "two until three",
            "wanted to visit",
            "somebody else's hen",
        ),
        (
            1997,
            "pardon",
            "two until three",
            "wanted to visit",
            "chain",
        ),
    ] {
        let mut g = shipped(seed);
        let q = |g: &Game| g.tales.kept[&32].clone();
        let nest = |g: &Game| g.map.cell(idx(37, 94)).res as usize + 256 - P_WITCH;
        assert_eq!(nest(&g), 13);
        let house = g.person("the house").unwrap();
        let down = |g: &Game| g.hut_down(g.ents[house].id);
        assert_eq!(down(&g), 1.0);
        let chick = g.ents[g.person("the small house").unwrap()].id;
        assert!(g.tales.away.contains(&chick));
        talk(&mut g, "Reeve Stott");
        say(&mut g, "house thine");
        say(&mut g, "speak to her");
        bye(&mut g);
        talk(&mut g, "Baba Yelka");
        assert!(g.ui_json().contains("About the house"));
        say(&mut g, "About the house");
        say(
            &mut g,
            if manner == "pardon" {
                "off the grass"
            } else {
                manner
            },
        );
        bye(&mut g);
        talk(&mut g, "the house");
        say(&mut g, "Look underneath");
        bye(&mut g);
        watch(&mut g, &[]);
        assert_eq!(q(&g).stage, 2);
        g.time = ((g.time / crate::sim::DAY).floor() + 0.5) * crate::sim::DAY;
        for _ in 0..24 {
            if (9.0..15.0).contains(&g.clock_hour()) {
                break;
            }
            g.time += crate::sim::DAY / 24.0;
        }
        talk(&mut g, "the house");
        say(&mut g, "Hold a lamp");
        say(&mut g, "Wait here");
        bye(&mut g);
        watch(&mut g, &["small", "upside", "chimney", "no door"]);
        assert_eq!(q(&g).stage, 3);
        let mut all = [
            ("Reeve Stott", "listen for"),
            ("Wilkin", "quite quiet"),
            ("Old Ned Tolley", "at night"),
            ("the house", "ear to the wall"),
        ];
        if seed == 1997 {
            all.reverse();
        }
        for (who, what) in all {
            talk(&mut g, who);
            say(&mut g, what);
            bye(&mut g);
            if who == "the house" {
                watch(&mut g, &[]);
            }
        }
        if !reeve.is_empty() {
            let had = g.pl.gold;
            talk(&mut g, "Reeve Stott");
            say(&mut g, "not be long");
            say(&mut g, reeve);
            bye(&mut g);
            assert_eq!(g.pl.gold > had, reeve.contains("two"));
        }
        if with.contains("peg") {
            g.pl.add(Item::new(item_idx("bread"), 1));
            for what in ["some bread", "always lived", "pay for that egg"] {
                talk(&mut g, "Baba Yelka");
                say(&mut g, what);
                bye(&mut g);
            }
        }
        talk(&mut g, "Baba Yelka");
        say(&mut g, "never heard");
        say(&mut g, "spoon");
        say(&mut g, "coming in");
        say(&mut g, deny);
        bye(&mut g);
        // (what she thinks is kept with the rest; and one may beg her pardon)
        let yelka = |g: &Game| g.person("Baba Yelka").unwrap();
        if manner == "pardon" {
            assert!(g.regard(yelka(&g)) <= -20);
            g.pl.gold = 500;
            let id = g.ents[yelka(&g)].id;
            for _ in 0..3 {
                g.heart_cmd(id, "pardon");
            }
            assert!(g.regard(yelka(&g)) > -20);
        }
        talk(&mut g, "Baba Yelka");
        say(&mut g, "to be done");
        say(&mut g, "come back");
        bye(&mut g);
        // not before one has been away
        talk(&mut g, "the house");
        assert!(say(&mut g, "Come home").contains("not been anywhere"));
        bye(&mut g);
        // it is all there when the game is taken up again
        let save = g.save();
        let mut g = shipped(seed);
        assert!(g.load(&save));
        run(&mut g, 0.3);
        assert_eq!((nest(&g), down(&g)), (13, 1.0));
        stand(&mut g, 33, 82);
        talk(&mut g, "the house");
        say(&mut g, "Come home");
        bye(&mut g);
        watch(
            &mut g,
            if with.contains("peg") {
                &["burglar"]
            } else {
                &[]
            },
        );
        assert!(
            q(&g).done && q(&g).journal.contains(with),
            "{}",
            q(&g).journal
        );
        assert!(!g.is_hen() && g.ents[0].guise.is_none());
        run(&mut g, 2.0);
        assert_eq!((nest(&g), down(&g)), (14, 0.0));
        assert!(!g.tales.away.contains(&chick));
        assert!(g.regard(yelka(&g)) > -20);
        for (who, what) in [
            ("Reeve Stott", "green looks well"),
            ("Baba Yelka", "two of them"),
            ("Wilkin", "small one"),
            ("Old Ned Tolley", "sleep any better"),
            ("the house", "under the eaves"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 30, "{who}");
            bye(&mut g);
        }
        // the one that a hen hatched goes after her
        if with.contains("hen") {
            stand(&mut g, 36, 96);
            run(&mut g, 14.0);
            let c = g.person("the small house").unwrap();
            assert!(g.ents[c].dist(36.0, 96.0) < 4.5, "{:?}", g.ents[c].tile());
        }
        // and so it is the next time, wherever one is
        g.console("tp 120 790");
        let save = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&save));
        run(&mut h, 0.3);
        assert_eq!((nest(&h), h.hut_down(h.ents[house].id)), (14, 0.0));
        assert!(!h.tales.away.contains(&chick));
        well(&h);
        well(&g);
    }
    use crate::bake::plates::known;
    assert!(known("egg:cwb-") && known("egg:----") && !known("egg:wcbd") && !known("egg:cwb"));
}

/// Nobody Is Steering: who has seen what, the jarl who wants an argument, the
/// two lights, and its three ends.
#[test]
fn nobody_is_steering_is_played() {
    use crate::bake::P_LOST;
    for (seed, how, boat, bird, with) in [
        (640, "come ashore", None, Some(0), "Harald is on the roof"),
        (1997, "berth", Some(3), None, "longship"),
        (640, "There are others", Some(2), None, "a puffin steering"),
    ] {
        let mut g = shipped(seed);
        let q = |g: &Game| g.tales.kept[&33].clone();
        let at = |g: &Game, x: i32, y: i32| {
            let c = g.map.cell(idx(x, y));
            (c.o != O_NONE).then(|| c.res as usize + 256 - P_LOST)
        };
        let sea = |g: &Game| (at(g, 125, 1274), at(g, 154, 1281));
        assert_eq!(sea(&g), (Some(1), Some(0)));
        stand(&mut g, 153, 1280);
        g.quest_use(154, 1281);
        talk(&mut g, "Thurid of the light");
        say(&mut g, "For whom");
        say(&mut g, "nobody seen");
        bye(&mut g);
        let mut all = [
            ("Harpooner Gro", "ever seen", true),
            ("Old Skarde at the pots", "in the dark", false),
            ("Nils, who counts them", "Harald", true),
        ];
        if seed == 1997 {
            all.reverse();
        }
        for (who, what, scene) in all {
            assert_eq!(q(&g).stage, 1);
            talk(&mut g, who);
            say(&mut g, what);
            bye(&mut g);
            if scene {
                watch(&mut g, &[]);
            }
        }
        assert_eq!(q(&g).stage, 2);
        talk(&mut g, "Thurid of the light");
        say(&mut g, "where Harald is");
        say(&mut g, "in the boat");
        say(&mut g, "behind thee");
        bye(&mut g);
        assert_eq!(q(&g).stage, 3);
        dusk(&mut g, false);
        talk(&mut g, "Vigdis, who sits with them");
        say(&mut g, "borrow a light");
        say(&mut g, "Knock");
        bye(&mut g);
        // civility gets one nowhere
        watch(
            &mut g,
            &[
                "at the back",
                "I dare say",
                "Hear them again",
                "How true",
                "Go out quietly",
            ],
        );
        assert_eq!(q(&g).stage, 3);
        talk(&mut g, "Vigdis, who sits with them");
        say(&mut g, "borrow a light");
        say(&mut g, "Knock");
        bye(&mut g);
        watch(&mut g, &["at the back", "It leaks", "Then why"]);
        assert_eq!(q(&g).stage, 4);
        assert!(q(&g).things.iter().any(|t| t.contains("light")));
        dusk(&mut g, false);
        talk(&mut g, "Thurid of the light");
        say(&mut g, "second light");
        say(&mut g, "Wait here");
        bye(&mut g);
        watch(
            &mut g,
            &[
                "left", "left", // the Bird Rock
                "left", "right", "left", "Hold", "Hold", how,
            ],
        );
        assert!(
            q(&g).done && q(&g).journal.contains(with),
            "{}",
            q(&g).journal
        );
        assert!(q(&g).things.is_empty());
        assert_eq!(sea(&g), (boat, bird));
        for (who, what) in [
            ("Thurid of the light", "How is the light"),
            ("Harpooner Gro", "seen the Sparrow"),
            ("Old Skarde at the pots", "come in to Skarvik"),
            ("Nils, who counts them", "How many"),
            ("Vigdis, who sits with them", "old jarl"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40, "{who}");
            bye(&mut g);
        }
        // the same again, taken up from the other side of the world
        g.console("tp 120 790");
        let save = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&save));
        run(&mut h, 0.3);
        assert_eq!(sea(&h), (boat, bird));
        well(&h);
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in ["lights:01", "lights:35", "lights:95"] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    assert!(!known("lights:71") && !known("lights:37") && !known("lights:3"));
}

/// Every quest, told to each of its ends, can be played again: nothing is
/// left of the first time but the endings found; wherever one is.
#[test]
fn a_quest_that_is_told_can_be_played_again() {
    let mut g = shipped(640);
    let fresh = |g: &Game| {
        let cells: Vec<Cell> = (0..N).map(|i| g.map.cell(i)).collect();
        (cells, g.tales.away.len())
    };
    let was = fresh(&g);
    let all: Vec<(u16, String, Vec<String>)> = (g.tales.list.iter())
        .map(|t| {
            let ends = t.about.ends.iter().map(|e| e.key.clone()).collect();
            (t.id, t.title.clone(), ends)
        })
        .collect();
    assert_eq!(all.len(), 39);
    for (id, title, ends) in all {
        for how in ends {
            // (this is asked for twice, and of what is told only)
            g.ui_cmd(&format!("leaf:{id}"));
            assert!(!g.ui_json().contains("Play again"), "{title}");
            g.play_again(id);
            assert!(!g.tales.kept[&id].done);
            g.console(&format!("quest end {title} {how}"));
            run(&mut g, 0.2);
            assert!(g.tales.kept[&id].done, "{title} {how}");
            g.console(if id % 2 == 0 { "tp 60 676" } else { "tp 80 90" });
            g.ui_cmd(&format!("leaf:{id}"));
            g.ui_cmd(&format!("again:{id}:yes"));
            assert!(g.tales.kept[&id].done, "it was not asked");
            assert!(g.ui_json().contains("Play again"));
            g.ui_cmd(&format!("again:{id}"));
            assert!(g.ui_json().contains("from the beginning"));
            g.ui_cmd(&format!("again:{id}:yes"));
            let k = &g.tales.kept[&id];
            assert!(!k.done && !k.begun && k.stage == 0 && k.again, "{title}");
            run(&mut g, 0.2);
            well(&g);
            let now = fresh(&g);
            assert_eq!(now.1, was.1, "{title} {how}: somebody is hidden");
            for i in 0..N {
                assert!(now.0[i] == was.0[i], "{title} {how}: tile {i}");
            }
        }
    }
}

/// One played through, and through again to another end: paid for once.
#[test]
fn played_again_it_ends_otherwise_and_pays_nothing() {
    let mut g = shipped(1997);
    let round = |g: &mut Game, n: usize| {
        dusk(g, false);
        talk(g, "Reeve Stott");
        say(g, "house thine");
        say(g, "speak to her");
        bye(g);
        talk(g, "Baba Yelka");
        say(g, "About the house");
        say(g, ["green back", "off the grass"][n]);
        bye(g);
        talk(g, "the house");
        say(g, "Look underneath");
        bye(g);
        watch(g, &[]);
        talk(g, "the house");
        say(g, "Hold a lamp");
        say(g, "Wait here");
        bye(g);
        watch(g, &["no door"]);
        for (who, what) in [
            ("Reeve Stott", "listen for"),
            ("Wilkin", "quite quiet"),
            ("Old Ned Tolley", "at night"),
            ("the house", "ear to the wall"),
        ] {
            talk(g, who);
            say(g, what);
            bye(g);
        }
        watch(g, &[]);
        talk(g, "Baba Yelka");
        say(g, "never heard");
        say(g, "coming in");
        say(g, ["never anybody", "wanted to visit"][n]);
        bye(g);
        talk(g, "Baba Yelka");
        say(g, "to be done");
        say(g, "come back");
        bye(g);
        stand(g, 33, 82);
        talk(g, "the house");
        say(g, "Come home");
        bye(g);
        watch(g, &[]);
        assert!(g.tales.kept[&32].done);
        g.tale_ending("It Has Sat Down").unwrap()
    };
    assert_eq!(round(&mut g, 0), "chain");
    let nest = |g: &Game| g.map.cell(idx(37, 94)).res as usize + 256 - crate::bake::P_WITCH;
    assert_eq!(nest(&g), 14);
    let (gold, fame, karma) = (g.pl.gold, g.pl.fame, g.pl.karma);
    assert!(gold > 0 && fame > 0);
    g.ui_cmd("leaf:32");
    g.ui_cmd("again:32");
    g.ui_cmd("again:32:yes");
    let yelka = g.person("Baba Yelka").unwrap();
    assert_eq!(g.regard(yelka), 0);
    assert_eq!(nest(&g), 13);
    // (it is kept that this is not the first time)
    let save = g.save();
    let mut h = shipped(1997);
    assert!(h.load(&save));
    run(&mut h, 0.3);
    assert!(h.tales.kept[&32].again && !h.tales.kept[&32].done);
    assert_eq!(round(&mut h, 1), "hen");
    assert_eq!((h.pl.gold, h.pl.fame, h.pl.karma), (gold, fame, karma));
    let l = h.leaf(32).unwrap();
    assert_eq!(l.ends.iter().filter(|e| e.0.is_some()).count(), 2);
    well(&h);
}

/// The First Thing He Stole: three who have a piece of it each, a passage
/// with a lantern in it, and its three ends.
#[test]
fn the_first_thing_he_stole_is_played() {
    use crate::bake::P_ROLL;
    const MENDER: &str = "The spoon-mender";
    const CAPTAIN: &str = "Captain Ashlar of the night watch";
    for (seed, how, with) in [
        (640, "Give it", "red thread"),
        (1997, "candle", "The strip is burnt"),
        (640, "pen", "under N"),
    ] {
        let mut g = shipped(seed);
        let q = |g: &Game| g.tales.kept[&34].clone();
        let at = |g: &Game, x: i32, y: i32| {
            let c = g.map.cell(idx(x, y));
            (c.o != O_NONE).then(|| (c.res as usize + 256).wrapping_sub(P_ROLL))
        };
        assert_eq!((at(&g, 82, 20), at(&g, 71, 43)), (Some(0), Some(1)));
        // (whoever is there can be come to, from the town)
        let (sx, sy) = g.map.start;
        for who in [
            MENDER,
            CAPTAIN,
            "Mother Tibb, by the well",
            "Piers, who copies",
        ] {
            let (x, y) = g.ents[g.person(who).unwrap()].home;
            assert!(
                g.map
                    .find_path_as(sx, sy, x, y, 1, crate::world::PERSON)
                    .is_some(),
                "{who}"
            );
        }
        g.quest_use(82, 20);
        g.thieves.joined = seed == 1997;
        talk(&mut g, MENDER);
        say(&mut g, "call thee");
        bye(&mut g);
        watch(&mut g, &["to take"]);
        let mut all = [
            (CAPTAIN, "Who is Nobody", "And what is thine"),
            ("Mother Tibb, by the well", "hard winter", "come back"),
            ("Piers, who copies", "everybody", "great deal"),
        ];
        if seed == 1997 {
            all.reverse();
        }
        for (who, what, then) in all {
            assert_eq!(q(&g).stage, 1);
            talk(&mut g, who);
            say(&mut g, what);
            bye(&mut g);
            watch(&mut g, &[then]);
        }
        assert_eq!(q(&g).stage, 2);
        talk(&mut g, MENDER);
        say(&mut g, "first thing");
        bye(&mut g);
        watch(
            &mut g,
            &["loaf", "child", "a name", "mason", "captain", "Thine own"],
        );
        assert_eq!(q(&g).stage, 3);
        assert!(q(&g).things.iter().any(|t| t.contains("strip")));
        talk(&mut g, "Piers, who copies");
        assert!(say(&mut g, "How late").contains("Wat"));
        bye(&mut g);
        dusk(&mut g, false);
        talk(&mut g, MENDER);
        say(&mut g, "Shall we go");
        say(&mut g, "until dark");
        bye(&mut g);
        watch(
            &mut g,
            &[
                "Go", // into the light
                "Stand", "Stand", // too slow
                "Stand", "Go", "Stand", "Go", "Stand", "Go", "Go", how,
            ],
        );
        assert!(
            q(&g).done && q(&g).journal.contains(with),
            "{}",
            q(&g).journal
        );
        assert!(q(&g).things.is_empty());
        let burnt = how == "candle";
        assert_eq!(at(&g, 71, 43).is_none(), burnt);
        g.quest_use(82, 20);
        for (who, what) in [
            (MENDER, "How is trade"),
            (CAPTAIN, "quiet night"),
            ("Mother Tibb, by the well", "boy called"),
            ("Piers, who copies", "new Roll"),
        ] {
            if who == MENDER && burnt {
                let i = g.person(who).unwrap();
                assert!(g.tales.away.contains(&g.ents[i].id));
                continue;
            }
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40, "{who}");
            bye(&mut g);
        }
        let save = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&save));
        run(&mut h, 0.3);
        assert_eq!(at(&h, 71, 43).is_none(), burnt);
        well(&h);
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in [
        "roll:p",
        "roll:2",
        "roll:b",
        "roll:n",
        "watch:3l1",
        "watch:5r4",
    ] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    for p in ["roll:x", "roll:", "watch:6l1", "watch:3x1", "watch:3l"] {
        assert!(!known(p) && plate(p).is_none(), "{p}");
    }
}

/// The One Who Said No: slips on a rack, that are done to the letter; four
/// who have a piece of it each; a road by night; and its three ends.
#[test]
fn the_one_who_said_no_is_played() {
    use crate::bake::P_CLAYMEN;
    const POTTER: &str = "Ishkeva the Potter";
    const HIM: &str = "Forty-One";
    const DUNYA: &str = "Dunya, who digs";
    const DRUSK: &str = "Quartermaster Drusk";
    for (seed, how, with, left) in [
        (640, "ring", "lay bets", (201, 1808, 3)),
        (1997, "dark yet", "come out white", (186, 1811, 2)),
        (640, "other forty", "One has a hen", (195, 1788, 4)),
    ] {
        let mut g = shipped(seed);
        let q = |g: &Game| g.tales.kept[&35].clone();
        let at = |g: &Game, x: i32, y: i32| {
            let c = g.map.cell(idx(x, y));
            (c.o != O_NONE).then(|| (c.res as usize + 256).wrapping_sub(P_CLAYMEN))
        };
        assert_eq!((at(&g, 206, 1804), at(&g, 186, 1811)), (Some(0), Some(1)));
        // (whoever is there can be come to, from the gate)
        let (sx, sy) = g.map.way_in(crate::world::R_MARCH);
        for who in [POTTER, HIM, DUNYA, DRUSK] {
            let (x, y) = g.ents[g.person(who).unwrap()].home;
            let way = g.map.find_path_as(sx, sy, x, y, 1, crate::world::PERSON);
            assert!(way.is_some(), "{who}");
        }
        let him = g.person(HIM).unwrap();
        assert!(g
            .look_for(him)
            .is_some_and(|l| l.skirt && l.eyes == 0xffa040ff));
        talk(&mut g, POTTER);
        say(&mut g, "never argue");
        bye(&mut g);
        watch(&mut g, &["What didst thou do", "I will ask"]);
        // three wrong ways to fetch water, and the right one
        talk(&mut g, POTTER);
        say(&mut g, "How are they told");
        bye(&mut g);
        watch(
            &mut g,
            &[
                "cat",
                "That is all", // he minds it
                "Take",
                "well",
                "Fill",
                "home",
                "Put",
                "That is all", // again and again
                "Fill",
                "That is all", // the well
                "Take",
                "well",
                "Fill",
                "home",
                "Put",
                "Stop",
            ],
        );
        let mut all = [
            (
                HIM,
                "the matter",
                vec!["thine arm", "told thee", "good pot"],
            ),
            (DUNYA, "clay come from", vec!["tell her"]),
            (DRUSK, "forty men for", vec!["an inn"]),
        ];
        if seed == 1997 {
            all.reverse();
        }
        for (who, what, then) in all {
            assert_eq!(q(&g).stage, 1);
            talk(&mut g, who);
            say(&mut g, what);
            bye(&mut g);
            watch(&mut g, &then);
        }
        assert_eq!(q(&g).stage, 2);
        assert!(q(&g).things.iter().any(|t| t.contains("ring")));
        talk(&mut g, POTTER);
        say(&mut g, "what is in him");
        bye(&mut g);
        watch(&mut g, &["stone", "devil", "husband"]);
        assert_eq!(q(&g).stage, 3);
        dusk(&mut g, false);
        talk(&mut g, POTTER);
        say(&mut g, "Is it time");
        say(&mut g, "until dark");
        bye(&mut g);
        watch(
            &mut g,
            &[
                "beg",
                "order",
                "stay HERE",
                "Stop",
                "Turn round",
                "Why",
                how,
            ],
        );
        assert!(
            q(&g).done && q(&g).journal.contains(with),
            "{}",
            q(&g).journal
        );
        assert!(q(&g).things.is_empty());
        assert_eq!(at(&g, left.0, left.1), Some(left.2));
        let gone = how == "dark yet";
        g.quest_use(206, 1804);
        g.quest_use(186, 1811);
        for (who, what) in [
            (HIM, "How art thou"),
            (POTTER, "the Kiln"),
            (DUNYA, "dig now"),
            (DRUSK, "the forty"),
        ] {
            if who == HIM && gone {
                let i = g.person(who).unwrap();
                assert!(g.tales.away.contains(&g.ents[i].id));
                continue;
            }
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40, "{who}");
            bye(&mut g);
        }
        let save = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&save));
        run(&mut h, 0.3);
        assert_eq!(at(&h, left.0, left.1), Some(left.2));
        well(&h);
        well(&g);
    }
    use crate::bake::plates::{known, plate};
    for p in ["orders:------", "orders:twfhps", "orders:c-----"] {
        assert!(known(p) && plate(p).is_some(), "{p}");
    }
    for p in ["orders:", "orders:twfhp", "orders:x-----"] {
        assert!(!known(p) && plate(p).is_none(), "{p}");
    }
}

/// The Hour That Was Struck Out: a clock that is an hour short, two sums, a
/// pearl; and its three ends.
#[test]
fn the_hour_that_was_struck_out_is_played() {
    use crate::world::isles as w;
    const BHANU: &str = "Old Bhanu";
    const NURSE: &str = "Kamakshi";
    const PIM: &str = "Under-clerk Pim";
    for (seed, how, with) in [
        (640, vec!["on the first line", "in the clock"], "given away"),
        (1997, vec!["Say nothing", "on the string"], "twelve pearls"),
        (
            640,
            vec!["Say nothing", "had his supper", "beside it"],
            "has had his supper",
        ),
    ] {
        let mut g = shipped(seed);
        let q = |g: &Game| g.tales.kept[&36].clone();
        for (who, dock) in [(BHANU, 1), (NURSE, 1), (PIM, 2)] {
            let (x, y) = g.ents[g.person(who).unwrap()].home;
            let (sx, sy) = w::DOCKS[dock];
            let way = g.map.find_path_as(sx, sy, x, y, 1, crate::world::PERSON);
            assert!(way.is_some(), "{who}");
        }
        talk(&mut g, BHANU);
        say(&mut g, "supper late");
        bye(&mut g);
        watch(&mut g, &["ring it anyhow"]);
        assert_eq!(q(&g).stage, 1);
        let mut order = vec![0, 1, 2];
        if seed == 1997 {
            order.reverse();
        }
        for k in order {
            match k {
                0 => {
                    g.dev_tp(w::CLOCK.0, w::CLOCK.1 + 1);
                    g.quest_use(w::CLOCK.0, w::CLOCK.1);
                    watch(&mut g, &["into the basin"]);
                }
                1 => {
                    talk(&mut g, NURSE);
                    say(&mut g, "a pearl");
                    bye(&mut g);
                    watch(&mut g, &["Nine", "Twenty-four", "Twelve"]);
                }
                _ => {
                    talk(&mut g, PIM);
                    say(&mut g, "an O and a V");
                    bye(&mut g);
                    watch(&mut g, &["Ten", "Thirty", "Fifteen", "whole time"]);
                }
            }
        }
        assert_eq!(q(&g).stage, 2);
        assert!(q(&g).things.iter().any(|t| t.contains("pearl")));
        talk(&mut g, BHANU);
        say(&mut g, "found thy hour");
        bye(&mut g);
        watch(&mut g, &how);
        assert!(
            q(&g).done && q(&g).journal.contains(with),
            "{}",
            q(&g).journal
        );
        assert!(q(&g).things.is_empty());
        g.quest_use(w::CLOCK.0, w::CLOCK.1);
        for (who, what) in [
            (BHANU, "What time"),
            (NURSE, "thy girl"),
            (PIM, "thy number"),
        ] {
            talk(&mut g, who);
            assert!(say(&mut g, what).len() > 40, "{who}");
            bye(&mut g);
        }
        well(&g);
    }
}

#[test]
fn the_man_who_drowned_twice_is_played() {
    const Q: &str = "Inspector Quit\u{e9}ria";
    const INES: &str = "Dona In\u{ea}s Pires";
    const BENTA: &str = "Old Benta of the Hives";
    const COUTO: &str = "Silvestre Couto";
    const ZE: &str = "Z\u{e9} Fundo, who digs";
    const QUIM: &str = "Quim the lamplighter";
    let q = |g: &Game| g.tales.kept[&37].clone();
    // she has nothing to say of it to one who has not seen the first
    let mut g = shipped(1997);
    let i = g.person(Q).unwrap();
    let topics = |g: &Game, i: usize| {
        let v = g.tale_topics(i);
        v.into_iter().map(|t| t.0).collect::<Vec<_>>()
    };
    assert!(!topics(&g, i).iter().any(|t| t.contains("again")));
    let begin = |seed: u32| {
        let mut g = case(&["ground"]);
        if seed != 1997 {
            g = shipped(seed);
            talk(&mut g, Q);
            say(&mut g, "Ask about the crowd");
            say(&mut g, "Tell me");
            say(&mut g, "Speak of something");
            say(&mut g, "The drowned man");
        }
        say(&mut g, "I know who");
        say(&mut g, "Caio");
        say(&mut g, "I am sure");
        assert_eq!(g.tales.how(2), 2);
        // (all of them can be come to)
        let (sx, sy) = g.ents[g.person(Q).unwrap()].home;
        for who in [INES, BENTA, COUTO, ZE, QUIM] {
            let (x, y) = g.ents[g.person(who).unwrap()].home;
            let way = (g.map).find_path_as(sx, sy, x, y, 1, crate::world::PERSON);
            assert!(way.is_some(), "{seed}: {who}");
        }
        talk(&mut g, Q);
        say(&mut g, "in the Basin again");
        bye(&mut g);
        watch(&mut g, &["THAT was he"]);
        assert_eq!(q(&g).stage, 1);
        g
    };
    let ask = |g: &mut Game, who: &str, about: &str, qs: &[&str]| {
        talk(g, who);
        say(g, about);
        for w in qs {
            say(g, w);
        }
        say(g, "That is all");
        well(g);
    };
    // two and two, whichever way round
    let lay = |g: &mut Game, a: &str, b: &str| {
        say(g, "side by side");
        say(g, a);
        say(g, b)
    };
    let hear = |g: &mut Game| {
        ask(g, INES, "husband", &["lost a finger", "of an evening"]);
        ask(
            g,
            BENTA,
            "lodger",
            &["sort of a man", "Who paid", "see the room"],
        );
        ask(
            g,
            COUTO,
            "Pires",
            &["in the box", "in the Basin", "the Hives", "rich"],
        );
        ask(g, ZE, "bury", &["Why him"]);
        ask(g, QUIM, "find him", &["go in", "Going", "bridge"]);
        stand(g, 184, 863);
        watch(g, &[]);
    };
    for (seed, how, last) in [
        (1997, "lamp", vec!["Louren\u{e7}o", "green lamp"]),
        (640, "stranger", vec!["stranger", "Yes"]),
        (1997, "violets", vec![]),
    ] {
        let mut g = begin(seed);
        hear(&mut g);
        assert!(g.tales.carried().any(|c| c.0 == "the green lamp"));
        talk(&mut g, Q);
        say(&mut g, "The man thou hast buried");
        assert!(lay(&mut g, "drew the ring", "lacks the ring").contains("when did he lose"));
        assert!(lay(&mut g, "clinked", "clinked").contains("agree"));
        assert!(lay(&mut g, "drew the ring", "hawser").contains("never saw a body"));
        say(&mut g, "what happened");
        assert!(say(&mut g, "Nobody did").contains("who fed him"));
        assert!(lay(&mut g, "light over the water", "green lamp").contains("one lamp"));
        assert!(lay(&mut g, "never set foot", "violets").contains("Like a coat"));
        assert!(lay(&mut g, "Boots", "ruffian").contains("ACROSS"));
        assert!(say(&mut g, "put together").contains("boots off"));
        say(&mut g, "what happened");
        assert!(say(&mut g, "Silvestre").contains("boots off"));
        say(&mut g, "what happened");
        say(&mut g, "Nobody did");
        bye(&mut g);
        watch(&mut g, &[]);
        assert_eq!(q(&g).stage, 2);
        let gold = g.pl.gold;
        talk(&mut g, COUTO);
        say(&mut g, "chest is empty");
        if how == "violets" {
            say(&mut g, "five hundred");
            assert_eq!(g.pl.gold, gold + 500);
        } else {
            assert!(say(&mut g, "Kinder to whom").contains("last violet"));
            talk(&mut g, INES);
            say(&mut g, "something to tell");
            bye(&mut g);
            watch(&mut g, &last);
            assert_eq!(g.pl.gold, gold + 400);
        }
        assert_eq!(g.tales.how(37), 2, "{how}");
        assert!(g.tales.carried().all(|c| c.0 != "the green lamp"));
        // and what they say of it after
        let line = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&line));
        run(&mut h, 0.3);
        for who in [Q, INES, BENTA] {
            talk(&mut h, who);
            let t = topics(&h, h.person(who).unwrap());
            let t = t.iter().find(|t| {
                ["drowned twice", "Good evening", "third floor"]
                    .iter()
                    .any(|w| t.contains(w))
            });
            assert!(!say(&mut h, t.unwrap_or_else(|| panic!("{who}"))).is_empty());
        }
        well(&h);
    }
    // or it is got wrong, by whoever has not found the boots
    let mut g = begin(1997);
    talk(&mut g, Q);
    say(&mut g, "The man thou hast buried");
    assert!(say(&mut g, "side by side").contains("one thing"));
    say(&mut g, "what happened");
    assert!(say(&mut g, "In\u{ea}s").contains("ribbon"));
    say(&mut g, "what happened");
    say(&mut g, "Silvestre");
    assert!(say(&mut g, "I am certain").contains("violet"));
    assert_eq!(g.tales.how(37), 2);
    let c = g.person(COUTO).unwrap();
    assert!(g.tales.away.contains(&g.ents[c].id));
}

/// *Good for Everything*: what eight people tasted, and what comes of it.
#[test]
fn good_for_everything_is_played() {
    const GOODY: &str = "Goody Marrable";
    const DOCTOR: &str = "Doctor Fairweather";
    const TOBIT: &str = "Tobit Crouch";
    const HOB: &str = "Hob Netherby";
    const TRADE: [&str; 7] = [
        "Balthazar Quill",
        "Doutora Violante S\u{e1}",
        "Pomponia Galla",
        "Hakima Zubaida",
        "Apothecary Shen Rulan",
        "Jabir of the Still",
        "Mama Nyokabi",
    ];
    let q = |g: &Game| g.tales.kept[&38].clone();
    let begin = |seed: u32| {
        let mut g = shipped(seed);
        let (sx, sy) = g.ents[0].tile();
        for who in [GOODY, DOCTOR, TOBIT, HOB] {
            let (x, y) = g.ents[g.person(who).unwrap()].home;
            let way = (g.map).find_path_as(sx, sy, x, y, 1, crate::world::PERSON);
            assert!(way.is_some(), "{seed}: {who}");
        }
        talk(&mut g, GOODY);
        say(&mut g, "out of the window");
        say(&mut g, "What is in it");
        bye(&mut g);
        assert_eq!(q(&g).stage, 1);
        g
    };
    let taste = |g: &mut Game, k: usize| {
        talk(g, TRADE[k]);
        assert!(!say(g, "A blue bottle").is_empty(), "{k}");
        bye(g);
        well(g);
    };
    let row = |g: &mut Game, answers: &[&str]| {
        talk(g, GOODY);
        say(g, "What is in the bottle");
        say(g, "in a row");
        watch(g, answers);
    };
    const RIGHT: [&str; 3] = ["good medicine", "all the one barrel", "Both, and neither"];
    for (seed, how, three) in [
        (1997, "whole", [0, 1, 2]),
        (640, "third", [0, 4, 3]),
        (1997, "price", [5, 6, 0]),
    ] {
        let mut g = begin(seed);
        row(&mut g, &["nothing but water"]);
        row(&mut g, &["good medicine"]);
        for k in three {
            taste(&mut g, k);
        }
        // what is not so gets one nowhere; and nothing is lost by it
        row(&mut g, &["It is poison", "No. Wait"]);
        row(&mut g, &["good medicine", "worse for each"]);
        row(&mut g, &["good medicine", "one barrel", "The Doctor"]);
        row(&mut g, &["good medicine", "one barrel", "who drives"]);
        assert_eq!(q(&g).stage, 1);
        row(&mut g, &RIGHT);
        assert_eq!(q(&g).stage, 2);
        for (who, about) in [
            (DOCTOR, "Sovereign"),
            (TOBIT, "fine barrel"),
            (HOB, "How art"),
        ] {
            talk(&mut g, who);
            assert!(!say(&mut g, about).is_empty());
            if who != HOB {
                say(&mut g, "That is all");
            }
            bye(&mut g);
        }
        let gold = g.pl.gold;
        if how == "price" {
            talk(&mut g, DOCTOR);
            say(&mut g, "Sovereign");
            say(&mut g, "It will cost thee");
            say(&mut g, "Take it");
            say(&mut g, "Take that one too");
            assert_eq!(g.pl.gold, gold + 500);
            for who in [DOCTOR, TOBIT] {
                let i = g.person(who).unwrap();
                assert!(g.tales.away.contains(&g.ents[i].id));
            }
        } else {
            if how == "whole" {
                // (or it is taken, and given back)
                talk(&mut g, DOCTOR);
                say(&mut g, "Sovereign");
                say(&mut g, "It will cost thee");
                say(&mut g, "Take it");
                say(&mut g, "Give them back");
                bye(&mut g);
                assert_eq!(g.pl.gold, gold);
            }
            talk(&mut g, GOODY);
            say(&mut g, "sit up tonight");
            say(&mut g, "go and see");
            // (it is dark, and they are there: nobody waits for them to walk)
            run(&mut g, 4.0);
            assert!(matches!(&g.scene.as_ref().unwrap().hold, Hold::Words(..)));
            watch(&mut g, &[]);
            assert_eq!(q(&g).stage, 3);
            talk(&mut g, GOODY);
            assert!(say(&mut g, "that barrel").contains("CURE POTIONS"));
            bye(&mut g);
            let cure = crate::data::item_idx("curepotion");
            g.pl.add(Item::new(cure, 3));
            let had = g.pl.count(cure);
            talk(&mut g, GOODY);
            say(&mut g, "that barrel");
            if how == "whole" {
                say(&mut g, "together");
                watch(&mut g, &["Turn over"]);
            } else {
                say(&mut g, "say nothing");
                watch(&mut g, &["find out"]);
            }
            assert_eq!(g.pl.count(cure), had - 3);
            assert_eq!(g.pl.gold, gold + 400);
        }
        assert_eq!(g.tales.how(38), 2, "{how}");
        // and what they all say of it after
        let line = g.save();
        let mut h = shipped(seed);
        assert!(h.load(&line));
        run(&mut h, 0.3);
        talk(&mut h, GOODY);
        assert!(!say(&mut h, "The blue cart").is_empty());
        bye(&mut h);
        talk(&mut h, HOB);
        assert!(!say(&mut h, "How art").is_empty());
        bye(&mut h);
        if how != "price" {
            for who in TRADE {
                talk(&mut h, who);
                assert!(!say(&mut h, "letter").is_empty(), "{who}");
                bye(&mut h);
            }
            for (who, about) in [(DOCTOR, "trade"), (TOBIT, "barrel")] {
                talk(&mut h, who);
                assert!(!say(&mut h, about).is_empty());
                bye(&mut h);
            }
        }
        well(&h);
    }
    // or somebody says a word that cannot be taken back
    let mut g = begin(640);
    let (cart, cask) = ((59, 90), (60, 92));
    assert!(g.map.obj(cart.0, cart.1) != 0 && g.map.obj(cask.0, cask.1) != 0);
    row(&mut g, &["It is poison", "Ring the bell"]);
    assert_eq!(g.tales.how(38), 2);
    assert!(g.map.obj(cart.0, cart.1) == 0 && g.map.obj(cask.0, cask.1) == 0);
    well(&g);
}

#[test]
fn the_other_bell_is_found_and_answered() {
    for (how, key, with) in [
        ("Keep her", "kept", "goes about with thee"),
        ("Hang her", "hung", "at nine"),
        ("in the steeple", "home", "People bring chairs"),
    ] {
        let mut g = shipped(640);
        dusk(&mut g, false);
        talk(&mut g, "Wenna Sallow, of Ness");
        say(&mut g, "watching");
        say(&mut g, "anybody in it");
        assert!(say(&mut g, "What became").contains("three together"));
        bye(&mut g);
        let wenna = |g: &mut Game| talk(g, "Wenna Sallow, of Ness");
        // the wrong ones: each has one thing of the three
        talk(&mut g, "Bartle the crier");
        say(&mut g, "thy bell");
        assert!(say(&mut g, "that chip").contains("MAYOR"));
        bye(&mut g);
        talk(&mut g, "Bartle the crier");
        say(&mut g, "thy bell");
        say(&mut g, "Lend it");
        bye(&mut g);
        talk(&mut g, "Jessamy Finch, who keeps geese");
        say(&mut g, "a bell on");
        assert!(say(&mut g, "hums").contains("bee"));
        bye(&mut g);
        talk(&mut g, "Jessamy Finch, who keeps geese");
        say(&mut g, "a bell on");
        say(&mut g, "borrow");
        bye(&mut g);
        for (what, a) in [("crier's", "ASKED"), ("goose", "my neck")] {
            wenna(&mut g);
            assert!(say(&mut g, &format!("brought the {what}")).contains(a));
            bye(&mut g);
        }
        // (and they can have them back)
        talk(&mut g, "Bartle the crier");
        say(&mut g, "About thy bell");
        say(&mut g, "take it back");
        bye(&mut g);
        talk(&mut g, "Master Pell, the schoolmaster");
        say(&mut g, "school bell");
        say(&mut g, "not sleeping");
        assert!(say(&mut g, "Any words").contains("AND I AM H"));
        bye(&mut g);
        talk(&mut g, "Master Pell, the schoolmaster");
        say(&mut g, "in the drawer");
        say(&mut g, "CALLED");
        bye(&mut g);
        assert_eq!(wenna(&mut g).iter().filter(|t| t.contains("brought")).count(), 2);
        say(&mut g, "the school bell");
        run(&mut g, 0.7);
        watch(&mut g, &[how]);
        let q = g.tales.kept[&39].clone();
        assert!(q.done && q.journal.contains(with), "{}", q.journal);
        assert_eq!(g.tale_ending("The Other Bell").as_deref(), Some(key));
        // it came, and it goes again
        assert!(g.hill.times == 0);
        run(&mut g, 12.0);
        assert!(g.hill.on.is_none(), "{:?}", g.hill.on);
        let bells = |g: &Game| g.pl.count(item_idx("littlebell"));
        assert_eq!(bells(&g), (key == "kept") as u32);
        if key == "kept" {
            g.pl.pack.retain(|i| i.def().id != "littlebell");
            wenna(&mut g);
            say(&mut g, "lost her");
            assert_eq!(bells(&g), 1);
            bye(&mut g);
        }
        wenna(&mut g);
        assert!(say(&mut g, "sleep now").len() > 40);
        bye(&mut g);
        talk(&mut g, "Master Pell, the schoolmaster");
        assert!(say(&mut g, "the nights").contains("GRAVE"));
        bye(&mut g);
        well(&g);
    }
}
