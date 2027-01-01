//! A quest handed to somebody else (`web/studio.js` sends it as a link or a
//! file): the quest, the people of the studio's who have a part in it, and
//! the pictures it sets up, as lines of a plan under a heading of its own.
//!
//! ```text
//! brodilka quest 1
//! folk npc:4 150 122 0 | Marta | | Good day.
//! quest 7 Marta's Cat
//! lua ...
//! ```
//!
//! Whoever is handed one is told what it is before anything is changed. Of
//! their own nothing is lost by it: the quest gets a number that is free,
//! somebody of a name that is there already keeps their place, and a plan
//! that builds or razes is no quest, and is turned away.
use super::*;
use crate::ui::esc;
use script::script_of;

/// the first line of one
const HEAD: &str = "brodilka quest 1";
/// how long one may be, and how many people and pictures it may bring
const MOST: usize = 400_000;
const FOLK: usize = 40;
const ARTS: usize = 20;
/// the numbers such quests are given: past those the studio counts up from
/// one, and short of the founded towns' (`petitions.rs`)
const FIRST: u16 = 1000;
const ROOM: u16 = 9000;

/// Is this name written in the script, as a name is: between quotes?
fn names(script: &str, name: &str) -> bool {
    let n = name.trim().to_lowercase();
    let q = n.replace('\\', "\\\\").replace('"', "\\\"");
    !n.is_empty()
        && [format!("\"{q}\""), format!("'{n}'"), format!("[[{n}]]")]
            .iter()
            .any(|s| script.contains(s.as_str()))
}
fn same_spot(a: &PlanFolk, b: &PlanFolk) -> bool {
    (&a.who, a.x, a.y, a.fl) == (&b.who, b.x, b.y, b.fl)
}
/// Was `g`, sent away, sent away for `f` to be there?
fn in_place_of(f: &PlanFolk, g: &PlanFolk) -> bool {
    same_spot(f, g) || (!g.info.name.is_empty() && g.info.name == f.info.name)
}
fn alike(a: &PlanQuest, b: &PlanQuest) -> bool {
    (&a.title, &a.form, a.lua.trim_end()) == (&b.title, &b.form, b.lua.trim_end())
}

/// What was handed over, read, and found to be a quest and nothing else.
fn read(text: &str) -> Result<(PlanQuest, Plan), String> {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    let (head, rest) = text.split_once('\n').unwrap_or((text, ""));
    if head.trim() != HEAD {
        return Err("That is not a quest.".into());
    }
    if rest.len() > MOST {
        return Err("That quest is too long.".into());
    }
    let (mut p, bad) = Plan::parse(rest);
    if !bad.is_empty() {
        return Err("That quest cannot be read whole: a part of it was lost, or it is of a newer game than this.".into());
    }
    let (Some(q), true) = (p.quests.pop(), p.quests.is_empty()) else {
        return Err("There is not one quest in it.".into());
    };
    let only = Plan {
        folk: std::mem::take(&mut p.folk),
        gone: std::mem::take(&mut p.gone),
        art: std::mem::take(&mut p.art),
        ..Plan::default()
    };
    let someone = |f: &PlanFolk| f.who.starts_with("npc:");
    let fair = p.is_empty()
        && !q.title.is_empty()
        && only.folk.len() <= FOLK
        && only.art.len() <= ARTS
        && only.folk.iter().all(|f| someone(f) && !f.info.name.is_empty())
        // (none is sent away but for one who comes)
        && only.gone.iter().all(|g| someone(g) && only.folk.iter().any(|f| in_place_of(f, g)));
    if !fair {
        return Err("There is more in it than a quest and its people. It was not taken.".into());
    }
    Ok((q, only))
}

impl Game {
    /// Quest `id`, to be handed to somebody.
    pub fn give_quest(&self, id: u16) -> Result<String, String> {
        let list = self.quest_list();
        let q = list.iter().find(|q| q.0.id == id).map(|q| q.0);
        let q = q.ok_or("There is no such quest.")?;
        let script = script_of(q)?.to_lowercase();
        let st = &self.studio;
        let folk: Vec<PlanFolk> = (st.set_down.iter().map(|s| &s.0))
            .filter(|f| f.who.starts_with("npc:") && names(&script, &f.info.name))
            // (those who come with the game are there already)
            .filter(|f| !st.base.folk.contains(f))
            .cloned()
            .collect();
        let gone = (st.meta.gone.iter())
            .filter(|g| g.who.starts_with("npc:") && folk.iter().any(|f| in_place_of(f, g)))
            .cloned()
            .collect();
        let art = (st.my_art.iter())
            .filter(|a| names(&script, &a.name))
            .cloned()
            .collect();
        let p = Plan {
            folk,
            gone,
            art,
            quests: vec![q.clone()],
            ..Plan::default()
        };
        let text = p.text();
        let text = text.split_once('\n').map_or("", |t| t.1);
        let all = format!("{HEAD}\n{text}");
        // (never one that would not be taken)
        read(&all).map(|_| all)
    }

    fn here(&self, name: &str) -> bool {
        let n = name.to_lowercase();
        (self.studio.set_down.iter()).any(|s| s.0.info.name.to_lowercase() == n)
    }

    /// What somebody is being handed, JSON: its title, who comes with it
    /// (and whether one of that name is here already), what is wrong with
    /// it, and whether it is here: 2, the very same; 1, another of the
    /// player's own by that title.
    pub fn gift_json(&self, text: &str) -> String {
        let (q, p) = match read(text) {
            Ok(v) => v,
            Err(e) => return format!("{{\"ok\":false,\"why\":{}}}", esc(&e)),
        };
        let bad = script_of(&q).map_or_else(|e| e, |s| script::check(&s));
        let list = self.quest_list();
        let here = if list.iter().any(|o| alike(o.0, &q)) {
            2
        } else {
            list.iter().any(|o| o.1 && o.0.title == q.title) as u8
        };
        let people: Vec<String> = (p.folk.iter())
            .map(|f| format!("[{},{}]", esc(&f.info.name), self.here(&f.info.name)))
            .collect();
        format!(
            "{{\"ok\":true,\"title\":{},\"lua\":{},\"bad\":{},\"here\":{here},\"art\":{},\"people\":[{}]}}",
            esc(&q.title),
            q.form.is_empty(),
            esc(&bad),
            p.art.len(),
            people.join(",")
        )
    }

    /// Somebody's place in a world that may be built otherwise: where they
    /// were, or the nearest open ground.
    fn room_for(&self, f: &PlanFolk) -> PlanFolk {
        let open = |x: i32, y: i32| {
            if self.map.passable(x, y) {
                return (x, y);
            }
            self.map.nearest_open(x, y, 8).unwrap_or((x, y))
        };
        let up = f.fl > 0 && self.map.building_at(f.x, f.y).is_some();
        if up {
            return f.clone();
        }
        let (x, y) = open(f.x, f.y);
        PlanFolk {
            who: f.who.clone(),
            x,
            y,
            fl: 0,
            info: day_at(&f.info, |(x, y)| Some(open(x, y))),
        }
    }

    /// Take it: as another quest, or `instead` of the player's own of that
    /// title.
    pub fn take_gift(&mut self, text: &str, instead: bool) -> Res {
        let (mut q, p) = read(text)?;
        let list = self.quest_list();
        let own = (list.iter()).find(|o| instead && o.1 && o.0.title == q.title);
        let taken: BTreeSet<u16> = list.iter().map(|o| o.0.id).collect();
        q.id = match own {
            Some(o) => o.0.id,
            None if list.len() >= crate::world::plan::QUEST_N => {
                return Err("There is room for two hundred quests, and all are taken.".into())
            }
            None => {
                // (by its title: a character who had one by another number
                // is not taken to be half through this one)
                let h =
                    (q.title.bytes()).fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
                (0..ROOM)
                    .map(|k| FIRST + ((h % ROOM as u32) as u16 + k) % ROOM)
                    .find(|id| !taken.contains(id))
                    .ok_or("There is no room for it.")?
            }
        };
        let fresh = !taken.contains(&q.id);
        let come: Vec<&PlanFolk> = (p.folk.iter())
            .filter(|f| !self.here(&f.info.name))
            .collect();
        let away: Vec<PlanFolk> = (p.gone.iter())
            .filter(|g| come.iter().any(|f| in_place_of(f, g)))
            .cloned()
            .collect();
        let come: Vec<PlanFolk> = come.into_iter().map(|f| self.room_for(f)).collect();
        // the pictures: under numbers that are free, one of a name
        let mut arts = vec![];
        for mut a in p.art {
            let had = self.studio.arts.iter().chain(&arts);
            if had.clone().any(|o| o.name == a.name) {
                continue;
            }
            let free =
                (1..crate::world::plan::ART_N as u8).find(|n| had.clone().all(|o| o.id != *n));
            a.id = free.ok_or("There is no room for the pictures that come with it.")?;
            arts.push(a);
        }
        if fresh {
            self.tales.forget(q.id);
        }
        self.change((0, 0, 0, 0), |g| {
            let m = &mut g.studio.meta;
            m.quests.retain(|o| o.id != q.id);
            m.quests.push(q);
            m.folk.extend(come);
            for g in away {
                if !m.gone.contains(&g) {
                    m.gone.push(g);
                }
            }
            Ok(())
        })?;
        if !arts.is_empty() {
            self.studio.my_art.extend(arts);
            self.studio.saved += 1;
            self.sync_arts();
        }
        self.touch_ui();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare() -> Game {
        hand_plan("", true);
        Game::new(1997)
    }
    fn made(mut g: Game) -> Game {
        g.create("Mason", false, 0, "warrior", [0, 0, 0]);
        g.console("studio");
        assert!(g.studio.on);
        g
    }
    /// someone of the land's own, made over under a name of the studio's
    fn someone(g: &mut Game, skip: usize, name: &str) -> (i32, i32) {
        let i = (1..g.ents.len())
            .filter(|&i| {
                matches!(g.ents[i].k, EK::Npc(_)) && g.ents[i].fl == 0 && g.info(i).is_none()
            })
            .nth(skip)
            .unwrap();
        let mut f = g.word_for(i).unwrap();
        f.info.name = name.into();
        f.info.says = vec!["Good day.".into()];
        let at = (f.x, f.y);
        let id = g.ents[i].id;
        let p = Plan {
            folk: vec![f],
            ..Plan::default()
        };
        assert!(g.studio_take(&format!("person {id}\n{}", p.text())));
        at
    }
    const CAT: &str = "quest 3 Orsolya's Cat\nform giver Orsolya\nform hello My cat is gone.\nform step talk|Bertil Quick|I saw him.|Ask Bertil.\n";

    #[test]
    fn a_quest_goes_to_another_world_with_its_people() {
        let mut g = made(bare());
        let at = someone(&mut g, 3, "Orsolya");
        someone(&mut g, 9, "Bertil Quick");
        someone(&mut g, 14, "Not In It");
        assert!(g.studio_take(CAT));
        let text = g.give_quest(3).unwrap();
        assert!(text.starts_with(HEAD));
        assert!(text.contains("Orsolya") && text.contains("Bertil Quick"));
        assert!(!text.contains("Not In It"), "{text}");
        // one who looks first, and then takes it
        let mut h = made(bare());
        let n = h.ents.iter().filter(|e| !e.dead).count();
        let j = h.gift_json(&text);
        assert!(
            j.contains("\"here\":0")
                && j.contains("[\"Orsolya\",false]")
                && j.contains("\"bad\":\"\""),
            "{j}"
        );
        assert!(h.studio_text(false).lines().count() <= 1, "looked only");
        h.take_gift(&text, false).unwrap();
        let i = h.person("Orsolya").unwrap();
        assert_eq!(h.ents[i].tile(), at);
        assert!(h.person("Bertil Quick").is_some());
        // (each came in place of the one they were)
        assert_eq!(h.ents.iter().filter(|e| !e.dead).count(), n);
        let q = h.studio.meta.quests[0].clone();
        assert!((FIRST..FIRST + ROOM).contains(&q.id) && q.title == "Orsolya's Cat");
        // it is there when the world is made again, and can be handed on
        hand_plan(&h.studio_text(false), true);
        let k = Game::new(1997);
        hand_plan("", true);
        assert!(k.person("Orsolya").is_some());
        assert!(k
            .gift_json(&k.give_quest(q.id).unwrap())
            .contains("\"here\":2"));
        // and undone it is as it was
        h.studio_cmd("undo");
        assert!(h.studio.meta.quests.is_empty() && h.person("Orsolya").is_none());
    }

    #[test]
    fn what_is_here_already_stays() {
        let mut g = made(bare());
        someone(&mut g, 3, "Orsolya");
        someone(&mut g, 9, "Bertil Quick");
        g.studio_take(CAT);
        let text = g.give_quest(3).unwrap();
        let mut h = made(bare());
        let own = someone(&mut h, 20, "Orsolya");
        h.studio_take("quest 1 Orsolya's Cat\nlua journal \"Mine.\"\n");
        let j = h.gift_json(&text);
        assert!(
            j.contains("\"here\":1") && j.contains("[\"Orsolya\",true]"),
            "{j}"
        );
        h.take_gift(&text, false).unwrap();
        assert_eq!(h.studio.meta.quests.len(), 2);
        assert_eq!(h.ents[h.person("Orsolya").unwrap()].tile(), own);
        assert_eq!(
            h.studio
                .set_down
                .iter()
                .filter(|s| s.0.info.name == "Orsolya")
                .count(),
            1
        );
        // or in the place of one's own
        h.studio_cmd("undo");
        h.take_gift(&text, true).unwrap();
        assert_eq!(h.studio.meta.quests.len(), 1);
        assert!(h.quest_text(1).contains("form giver Orsolya"));
    }

    #[test]
    fn it_can_be_taken_before_there_is_a_character_and_is_played() {
        let mut g = made(bare());
        someone(&mut g, 3, "Orsolya");
        g.studio_take(
            "quest 1 A Trial\nlua local o = person 'Orsolya'\nlua journal(\"Of \" .. o.name)\n",
        );
        let text = g.give_quest(1).unwrap();
        let mut h = bare();
        h.take_gift(&text, false).unwrap();
        h.create("Later", false, 0, "warrior", [0, 0, 0]);
        for _ in 0..40 {
            h.update(0.05);
        }
        assert!(
            h.console("quest").contains("A Trial: under way"),
            "{}",
            h.console("quest")
        );
    }

    #[test]
    fn a_picture_goes_with_the_quest_that_sets_it_up() {
        let mut g = made(bare());
        g.studio_take("art 1 2 1 0 solid A spark\npx ff..\n");
        g.studio_take("art 2 2 1 0 solid Another\npx ff..\n");
        g.studio_take("quest 1 Sparks\nlua build(\"A spark\", spot(150, 122))\n");
        let text = g.give_quest(1).unwrap();
        assert!(text.contains("A spark\npx") && !text.contains("Another"));
        let mut h = made(bare());
        h.studio_take("art 1 2 1 0 solid Mine\npx ff..\n");
        h.take_gift(&text, false).unwrap();
        let names: Vec<(u8, String)> = (h.studio.my_art.iter())
            .map(|a| (a.id, a.name.clone()))
            .collect();
        assert!(
            names.contains(&(1, "Mine".into()))
                && names.iter().any(|a| a.0 != 1 && a.1 == "A spark")
        );
    }

    #[test]
    fn what_is_more_than_a_quest_is_turned_away() {
        let mut g = made(bare());
        let was = g.studio_text(false);
        for bad in [
            "",
            "plan 1\nquest 1 A\nlua x = 1\n",
            "brodilka quest 1\n",
            "brodilka quest 1\nquest 1 A\nlua x = 1\nquest 2 B\nlua x = 1\n",
            "brodilka quest 1\nquest 1 A\nlua x = 1\nraze 10 10 5 5\n",
            "brodilka quest 1\nrow 5 5 2.0.0.1.0.9.0\nquest 1 A\nlua x = 1\n",
            "brodilka quest 1\ntrade make town grain = 60\nquest 1 A\nlua x = 1\n",
            "brodilka quest 1\nfolk den:12:dragon 150 122 0\nquest 1 A\nlua x = 1\n",
            "brodilka quest 1\ngone npc:4 150 122 0\nquest 1 A\nlua x = 1\n",
            "brodilka quest 1\nquest 1 A\nlua x = 1\nwhat is this\n",
        ] {
            assert!(g.gift_json(bad).starts_with("{\"ok\":false"), "{bad}");
            assert!(g.take_gift(bad, false).is_err(), "{bad}");
        }
        assert_eq!(g.studio_text(false), was);
        // one with a mistake in it says so, and is for the player to judge
        let j = g.gift_json("brodilka quest 1\nquest 1 A\nlua x = = 1\n");
        assert!(j.contains("\"bad\":\"line 1"), "{j}");
    }
}
