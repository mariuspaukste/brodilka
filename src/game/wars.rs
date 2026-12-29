//! What one may do when two towns are at war (`economy/war.rs`), or when one has
//! shut the other out. All of it is asked for on the town's own page:
//!
//! - **Carry terms** from the one to the other, and be heard there or not.
//! - **Ride with** one of them. Then its enemies are to be met on the road between
//!   the two, once a day; and beating them wins ground.
//! - **Smuggle** a crate past the guards: it is well paid at the other end, by the
//!   well; and any guard who comes near and sees one may want to look into it.
//!   They do not see whoever is hidden (`hiding.rs`).
//! - **Spy**: be by the well of the enemy, unseen, long enough to count; and come
//!   back and tell.
//! - And in a town that has an enemy there are three **strangers**. One of them is
//!   a spy. The other two have looked at the banners (`halls.rs`).
//!
//! What one has undertaken is in the economy's own line of the save; the
//! soldiers on the road are not saved.
use super::*;
use crate::economy::polity::{EMBARGO, WAR};
use crate::economy::war::{Errand, Task};
use crate::economy::{by_water, name, region_of, TOWNS};
use crate::ui::Row;

/// what a crate costs to take, and what it brings
const CRATE: i64 = 80;
const CRATE_PAY: i64 = 280;
/// for a fight won, for terms taken, and for what a spy tells
const FIGHT_PAY: i64 = 150;
const PEACE_PAY: i64 = 350;
const SPY_PAY: i64 = 180;
/// what each is worth in the war
const FIGHT_WON: f32 = 0.2;
const SPY_WON: f32 = 0.12;
/// how near the middle of a town one must come to hand something over
const WELL: f32 = 14.0;
/// how near a guard must be to want to look into a crate
const NOSE: f32 = 3.5;
/// how often he does, each time one looks (0.8 s); how many times one looks
/// before he is there; and how far he will follow
const EYES: f32 = 0.35;
const GRACE: i32 = 5;
const REACH: f32 = 7.0;
/// men who have stood in the road since the morning are not at their best
const WEARY: f32 = 0.55;
/// how long till the next of them are up
const BREATH: f32 = 6.0;
const SEEN: f32 = 28.0;
const UNSEEN: f32 = 44.0;

/// The soldiers on the road.
#[derive(Default)]
pub struct Field {
    pub at: Option<(i32, i32)>,
    of: Option<(usize, usize)>,
    pub foes: Vec<u32>,
    /// and how many are still to come
    pub more: usize,
    /// the guard who has seen the crate, and how long he takes to come
    pub eyed: Option<(u32, i32)>,
    wait: f32,
}

impl Game {
    fn at_well(&self, t: usize) -> bool {
        let (x, y) = self.map.city_mid(t);
        self.trade_town() == Some(t) && self.ents[0].dist(x as f32, y as f32) < WELL
    }
    /// What one may undertake in town `t`, or has to do there.
    pub(super) fn war_rows(&self, t: usize) -> Vec<Row> {
        let e = &self.sim.economy;
        let s = e.strife();
        let mut v = vec![];
        let here = self.trade_town() == Some(t) && !self.pl.ghost;
        let foe = e.war_of(t).map(|w| w.foe(t));
        if let Some(w) = e.war_of(t) {
            let mut r = Row::new("⚔️", &format!("War with {}", name(w.foe(t))), "How it goes");
            r.bar = (w.goes(t) + 1.0) / 2.0;
            v.push(r);
        }
        if let Some(l) = e.lord_of(t) {
            let mut r = Row::new(
                "⛓️",
                &format!("Held by {}", name(l)),
                "How near they are to rising",
            );
            r.bar = s.unrest[t];
            v.push(r.btn("Open", &format!("city:{l}")));
        }
        if !here {
            return v;
        }
        if let Some(x) = s.errand {
            let (what, sub, cmd) = match x.task {
                Task::Terms if x.to == t => (
                    format!("Read them the terms of {}", name(x.from)),
                    "They may be taken, or not",
                    Some(("Read", "deliver")),
                ),
                Task::Crate if x.to == t => (
                    "Hand over the crate, by the well".into(),
                    "Keep away from the guards",
                    Some(("Hand over", "deliver")),
                ),
                Task::Spy if x.to == t && !x.seen => (
                    "Count their spears, by the well".into(),
                    "Hidden, if thou canst; by night it is easier",
                    Some(("Count", "deliver")),
                ),
                Task::Spy if x.from == t && x.seen => (
                    format!("Tell them how many there are in {}", name(x.to)),
                    "",
                    Some(("Tell", "deliver")),
                ),
                _ => (self.errand_line(x), "", None),
            };
            let r = Row::new("📜", &what, sub);
            v.push(match cmd {
                Some((l, c)) => r.btn(l, &format!("feud:{c}:{t}")),
                None => r.btn("Give it up", &format!("feud:drop:{t}")),
            });
        }
        if let Some(f) = foe {
            let sworn = s.side == Some((t, f));
            if sworn {
                let sub = if by_water(t, f) {
                    "There is water between them: they do not meet on the road"
                } else if s.fought >= e.day {
                    "They have been beaten for today"
                } else {
                    "Their men are on the road between the two towns"
                };
                v.push(
                    Row::new("🚩", &format!("Thou ridest with {}", name(t)), sub)
                        .btn("Leave them", &format!("feud:leave:{t}")),
                );
            } else if s.side.is_none() && !by_water(t, f) {
                v.push(
                    Row::new(
                        "🚩",
                        &format!("Ride with them against {}", name(f)),
                        "There is pay for every fight that is won",
                    )
                    .btn("Swear", &format!("feud:swear:{t}")),
                );
            }
        }
        if s.errand.is_none() && s.asked >= e.day {
            if foe.is_some() {
                let sub = "There will be something more to do tomorrow";
                v.push(Row::new("📜", "Thou hast done enough for one day", sub));
            }
        } else if s.errand.is_none() {
            if let Some(f) = foe {
                v.push(
                    Row::new(
                        "🕊️",
                        &format!("Carry their terms to {}", name(f)),
                        &format!("If it is peace, {PEACE_PAY} gold"),
                    )
                    .btn("Take them", &format!("feud:terms:{t}:{f}")),
                );
                v.push(
                    Row::new(
                        "👁️",
                        &format!("See how strong they are in {}", name(f)),
                        &format!("{SPY_PAY} gold, for whoever comes back"),
                    )
                    .btn("Go", &format!("feud:spy:{t}:{f}")),
                );
            }
            for o in e.neighbours(t) {
                if matches!(e.tie(t, o), EMBARGO | WAR) {
                    v.push(
                        Row::new(
                            "📦",
                            &format!("A crate for {}, that nobody has seen", name(o)),
                            &format!("{CRATE} gold down; {CRATE_PAY} by the well there"),
                        )
                        .btn("Take it", &format!("feud:crate:{t}:{o}")),
                    );
                }
            }
        }
        v
    }
    fn errand_line(&self, x: Errand) -> String {
        match x.task {
            Task::Terms => format!(
                "The terms of {}, for the council of {}",
                name(x.from),
                name(x.to)
            ),
            Task::Crate => format!(
                "A crate out of {}, for the well at {}",
                name(x.from),
                name(x.to)
            ),
            Task::Spy if x.seen => format!(
                "What thou hast seen in {}, to be told in {}",
                name(x.to),
                name(x.from)
            ),
            Task::Spy => format!("To see how strong they are in {}", name(x.to)),
        }
    }
    /// For the Chronicle: what one has undertaken, and where they are to be met.
    pub(super) fn war_marks(&self) -> Vec<(&'static str, String, (f32, f32))> {
        let s = self.sim.economy.strife();
        let mut v = vec![];
        if let Some(x) = s.errand {
            let t = if x.seen { x.from } else { x.to };
            let (px, py) = self.ents[0].tile();
            let (x1, y1) = self.map.city_mid(t);
            if self.map.trade_region(px, py) == Some(region_of(t)) {
                v.push(("📜", self.errand_line(x), (x1 as f32, y1 as f32)));
            }
        }
        if let (Some((a, b)), Some(p)) = (s.side, self.field.at) {
            if s.fought < self.sim.economy.day {
                v.push((
                    "⚔️",
                    format!("The men of {}, on the road to {}", name(b), name(a)),
                    (p.0 as f32, p.1 as f32),
                ));
            }
        }
        v
    }

    pub(crate) fn war_cmd(&mut self, what: &str, t: usize, o: usize) {
        if self.trade_town() != Some(t) || self.pl.ghost {
            self.msg("That must be done in the town.", C_WARN);
            return;
        }
        let day = self.sim.economy.day;
        let foe = self.sim.economy.war_of(t).map(|w| w.foe(t));
        let s = self.sim.economy.strife();
        let free = s.errand.is_none() && s.asked < day;
        let errand = |task| {
            Some(Errand {
                task,
                from: t,
                to: o,
                day,
                seen: false,
            })
        };
        match what {
            "swear" if self.sim.economy.strife().side.is_none() => {
                let Some(f) = foe else { return };
                self.sim.economy.polity.strife.side = Some((t, f));
                self.sim.economy.regard(f, -0.1);
                self.field = Field::default();
                self.msg(
                    &format!("Thou ridest with {} now. The men of {} are on the road between the two: the Chronicle knows where.", name(t), name(f)),
                    C_GOOD,
                );
            }
            "leave" => {
                self.sim.economy.polity.strife.side = None;
                self.field_clear();
                self.msg(
                    "Thou hast laid down their colours. Nobody says anything.",
                    C_SYS,
                );
            }
            "terms" if free && foe == Some(o) => {
                self.sim.economy.polity.strife.asked = day;
                self.sim.economy.polity.strife.errand = errand(Task::Terms);
                self.msg(
                    &format!(
                        "They give thee a letter, with four seals. It is for the council of {}.",
                        name(o)
                    ),
                    C_GOOD,
                );
            }
            "spy" if free && foe == Some(o) => {
                self.sim.economy.polity.strife.asked = day;
                self.sim.economy.polity.strife.errand = errand(Task::Spy);
                self.msg(
                    &format!(
                        "\"Go to the well in {}. Count. Do not write it down.\"",
                        name(o)
                    ),
                    C_GOOD,
                );
            }
            "crate" if free && o < TOWNS && matches!(self.sim.economy.tie(t, o), EMBARGO | WAR) => {
                if self.pl.gold < CRATE {
                    self.msg("Thou hast not so much gold.", C_WARN);
                    return;
                }
                self.pl.gold -= CRATE;
                self.sfx_me(sfx::S_COIN);
                self.sim.economy.polity.strife.asked = day;
                self.sim.economy.polity.strife.errand = errand(Task::Crate);
                self.msg(
                    &format!("It is a small crate, and it does not rattle. \"The well, in {}. If a guard comes near thee, be somebody else.\"", name(o)),
                    C_GOOD,
                );
            }
            "drop" => {
                self.sim.economy.polity.strife.errand = None;
                self.msg("Let somebody else do it, then.", C_SYS);
            }
            "deliver" => self.errand_done(t),
            _ => return,
        }
        self.touch_ui();
    }
    fn errand_done(&mut self, t: usize) {
        let Some(x) = self.sim.economy.strife().errand else {
            return;
        };
        let day = self.sim.economy.day;
        match x.task {
            Task::Terms if x.to == t => {
                self.sim.economy.polity.strife.errand = None;
                let lot = self.rng.f();
                match self.sim.economy.hears_terms(t, lot) {
                    Some(s) => {
                        self.pl.gold += PEACE_PAY;
                        self.pl.karma = (self.pl.karma + 400).min(15000);
                        self.pl.fame += 200;
                        self.sim.economy.regard(t, 0.15);
                        self.sim.economy.regard(x.from, 0.15);
                        self.sfx_me(sfx::S_COIN);
                        self.msg(&s.1, C_LORE);
                        self.msg(&format!("Both towns pay for the letter: {PEACE_PAY} gold."), C_GOLD);
                    }
                    None => self.msg(
                        "They read it; and read it again, aloud, in a voice. The answer is no. Thou mayest try again, when they are more tired.",
                        C_WARN,
                    ),
                }
            }
            Task::Crate if x.to == t => {
                if !self.at_well(t) {
                    self.msg("Not here. By the well, in the middle of the town.", C_WARN);
                    return;
                }
                self.sim.economy.polity.strife.errand = None;
                // (what is in it is wanted there: whatever is dearest)
                let e = &mut self.sim.economy;
                let g = (0..crate::economy::GOODS)
                    .filter(|&g| crate::economy::deals(t, g))
                    .max_by(|&a, &b| e.scarcity(t, a).total_cmp(&e.scarcity(t, b)))
                    .unwrap_or(0);
                e.towns[t].store[g] += 1.0;
                self.pl.gold += CRATE_PAY;
                self.pl.fame += 30;
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    &format!("Somebody whom thou hast not seen has it already, and there are {CRATE_PAY} gold in thy hand. It was {}.", crate::economy::GOOD_NAMES[g]),
                    C_GOLD,
                );
            }
            Task::Spy if x.to == t && !x.seen => {
                if !self.at_well(t) {
                    self.msg("Not from here. By the well one can see the yard.", C_WARN);
                    return;
                }
                let night = self.lamps_lit();
                let safe = if self.pl.hidden { 0.92 } else { 0.35 } + if night { 0.2 } else { 0.0 };
                if self.rng.f() < safe {
                    if let Some(e) = &mut self.sim.economy.polity.strife.errand {
                        e.seen = true;
                    }
                    self.gain(crate::data::HIDING, true);
                    self.msg(
                        &format!(
                            "Forty, and a cart; and the cook has a pike. Now back to {}.",
                            name(x.from)
                        ),
                        C_GOOD,
                    );
                } else {
                    self.sim.economy.polity.strife.errand = None;
                    self.sim.economy.regard(t, -0.15);
                    let fine = self.pl.gold.min(100);
                    self.pl.gold -= fine;
                    self.reveal("");
                    self.msg(
                        &format!("\"And what art thou counting?\" They take {fine} gold, and thy hat, and walk thee to the gate."),
                        C_WARN,
                    );
                }
            }
            Task::Spy if x.from == t && x.seen => {
                self.sim.economy.polity.strife.errand = None;
                self.pl.gold += SPY_PAY;
                self.pl.fame += 60;
                self.sim.economy.regard(t, 0.08);
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    &format!(
                        "They move small stones about on a table, and give thee {SPY_PAY} gold."
                    ),
                    C_GOLD,
                );
                if let Some(s) = self.sim.economy.push_war(t, SPY_WON) {
                    self.msg(&s.1, C_LORE);
                }
            }
            _ => {}
        }
        let _ = day;
        self.touch_ui();
    }

    /// One of the strangers is given up to the guard (`halls.rs`): was it he?
    pub(super) fn spy_named(&mut self, t: usize, he: bool) {
        self.sim.economy.polity.strife.caught[t] = self.sim.economy.day;
        self.win = Win::None;
        if he {
            self.pl.gold += 150;
            self.pl.fame += 60;
            self.sim.economy.regard(t, 0.1);
            self.sfx_me(sfx::S_COIN);
            self.msg("He has a map in his boot, and it is a good one. The town gives thee 150 gold. The other two have remembered that they are wanted at home.", C_GOLD);
            if let Some(s) = self.sim.economy.push_war(t, SPY_WON) {
                self.msg(&s.1, C_LORE);
            }
        } else {
            self.pl.karma -= 80;
            self.sim.economy.regard(t, -0.08);
            self.msg("They turn out his pockets. It is a list of cheeses. By the time they have done, one of the other two is gone.", C_WARN);
        }
        self.touch_ui();
    }

    fn field_clear(&mut self) {
        let gone = std::mem::take(&mut self.field.foes);
        self.despawn(&gone);
    }
    pub(super) fn wars_tick(&mut self, dt: f32) {
        self.answers_tick();
        self.field.wait -= dt;
        if self.field.wait > 0.0 {
            return;
        }
        self.field.wait = 0.8;
        self.crate_seen();
        let s = self.sim.economy.strife();
        let (side, fought, day) = (s.side, s.fought, self.sim.economy.day);
        if side != self.field.of {
            self.field_clear();
            self.field.of = side;
            self.field.at = None;
            if let Some((a, b)) = side.filter(|x| !by_water(x.0, x.1)) {
                let road = self.goods_road((a, b, 0));
                let n = road.len();
                let open = |g: &Game, (x, y): (i32, i32), far: i32| {
                    inb(x, y)
                        && g.map.passable(x, y)
                        && g.map.obj(x, y) == 0
                        && g.map.building_at(x, y).is_none()
                        && !g.near_guarded((x, y), far)
                };
                let on = |far: i32| {
                    (n / 5..n * 4 / 5)
                        .filter(|&k| open(self, road[k], far))
                        .min_by_key(|&k| k.abs_diff(n / 2))
                        .map(|k| road[k])
                };
                // (where the guards walk all of a road, as by Thornmere, they
                // meet in the fields beside it)
                let by = || {
                    (4..40i32).step_by(2).find_map(|r| {
                        (n / 5..n * 4 / 5)
                            .step_by(3)
                            .flat_map(|k| {
                                let (x, y) = road[k];
                                [(r, 0), (-r, 0), (0, r), (0, -r)].map(|d| (x + d.0, y + d.1))
                            })
                            .find(|&(x, y)| open(self, (x, y), 3) && self.map.reach[idx(x, y)])
                    })
                };
                self.field.at = on(8).or_else(|| on(4)).or_else(by);
            }
        }
        let (Some((a, b)), Some(at)) = (side, self.field.at) else {
            return;
        };
        let away = self.ents[0].dist(at.0 as f32, at.1 as f32);
        if !self.field.foes.is_empty() {
            let left = (self.field.foes.iter())
                .filter(|&&id| self.alive(id).is_some())
                .count();
            if left == 0 && self.field.more > 0 {
                // (two at a time, and a breath in between)
                self.field.foes.clear();
                self.field.wait = BREATH;
                self.field_men(at, b);
            } else if left == 0 {
                self.field.foes.clear();
                self.sim.economy.polity.strife.fought = day;
                self.pl.gold += FIGHT_PAY;
                self.pl.fame += 120;
                self.sim.economy.regard(a, 0.06);
                self.sfx_me(sfx::S_COIN);
                self.msg(
                    &format!(
                        "The road is {}'s, for today. They send thee {FIGHT_PAY} gold.",
                        name(a)
                    ),
                    C_GOLD,
                );
                if let Some(s) = self.sim.economy.push_war(a, FIGHT_WON) {
                    self.msg(&s.1, C_LORE);
                }
                self.touch_ui();
            } else if away > UNSEEN {
                self.field_clear();
            }
        } else if away < SEEN && fought < day && !self.pl.ghost {
            // (no more of them than one can hope to stand up to)
            self.field.more = match self.pl.total_skill() / crate::data::N_SKILLS as i32 {
                ..=350 => 2,
                351..=550 => 3,
                _ => 4,
            };
            self.field_men(at, b);
            if !self.field.foes.is_empty() {
                self.msg(&format!("The men of {} are on the road!", name(b)), C_WARN);
            }
        }
    }
    /// The next two of them.
    fn field_men(&mut self, at: (i32, i32), b: usize) {
        let kind = mon_idx(match region_of(b) {
            0 | 1 => "bandit",
            2 => "dacoit",
            _ => "nomad",
        });
        let called = format!("a man of {}", name(b));
        for _ in 0..self.field.more.min(2) {
            self.field.more -= 1;
            if let Some(p) = self.free_near(at, 0, 4) {
                let id = self.nid();
                let mut e = Ent::new(id, EK::Mon(kind), called.clone(), p.0, p.1, MONS[kind].hp);
                e.hp = (e.mhp as f32 * WEARY) as i32;
                e.home = at;
                self.ents.push(e);
                self.field.foes.push(id);
            }
        }
    }
    /// A guard near by may want to look into what one carries. He says so first;
    /// and whoever is not there any more when he comes is not looked into.
    fn crate_seen(&mut self) {
        let Some(x) = (self.sim.economy.strife().errand).filter(|x| x.task == Task::Crate) else {
            self.field.eyed = None;
            return;
        };
        if self.trade_town() != Some(x.to) || self.pl.hidden || self.pl.ghost {
            self.field.eyed = None;
            return;
        }
        let near = |g: &Game, r: f32, who: Option<u32>| {
            (1..g.ents.len()).find(|&i| {
                let e = &g.ents[i];
                e.k == EK::Npc(V_GUARD)
                    && !e.dead
                    && who.is_none_or(|id| id == e.id)
                    && e.fl == g.ents[0].fl
                    && e.dist(g.ents[0].x, g.ents[0].y) < r
            })
        };
        let Some((id, left)) = self.field.eyed else {
            let Some(i) = near(self, NOSE, None).filter(|_| self.rng.f() < EYES) else {
                return;
            };
            self.field.eyed = Some((self.ents[i].id, GRACE));
            self.ents[i].talk("Thou, with the crate! Wait there.", 0xffffffff);
            self.msg(
                "A guard has seen the crate, and is coming over. Get away from him!",
                C_WARN,
            );
            return;
        };
        if left > 0 {
            self.field.eyed = Some((id, left - 1));
            return;
        }
        // (and once he has lost one he does not look again at once)
        if left < 0 {
            self.field.eyed = Some((id, left + 1)).filter(|_| left < -1);
            return;
        }
        let Some(i) = near(self, REACH, Some(id)) else {
            self.field.eyed = Some((id, -12));
            self.msg("He has lost sight of thee.", C_GOOD);
            return;
        };
        self.field.eyed = None;
        self.ents[i].talk("And what is in it?", 0xffffffff);
        self.sim.economy.polity.strife.errand = None;
        self.sim.economy.regard(x.to, -0.1);
        let fine = self.pl.gold.min(80);
        self.pl.gold -= fine;
        self.msg(
            &format!("They have the crate, and {fine} gold for having had to look into it."),
            C_WARN,
        );
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::polity::ENVOYS;
    use crate::economy::{Economy, KARAK, TOWN, VILLAGE};

    fn at(g: &mut Game, t: usize) {
        let (x, y) = g.map.city_mid(t);
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
        g.ents[0].path.clear();
    }
    fn war() -> Game {
        let mut g = Game::new(1997);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.pl.gold = 1000;
        for s in g.spawners.iter_mut() {
            s.t = 1e9;
        }
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        g.sim
            .economy
            .polity
            .strife
            .wars
            .push(crate::economy::war::War {
                a: TOWN,
                b: VILLAGE,
                score: 0.0,
                since: g.sim.economy.day - 30,
            });
        at(&mut g, TOWN);
        g.update(1.0 / 30.0);
        g
    }
    fn score(e: &Economy) -> f32 {
        e.war_of(TOWN).map_or(9.0, |w| w.goes(TOWN))
    }
    /// The button on a town's page whose command begins so.
    fn press(g: &mut Game, t: usize, what: &str) {
        let c = (g.city_window(t).unwrap().rows.iter())
            .flat_map(|r| r.btns.clone())
            .map(|b| b.1)
            .find(|c| c.starts_with(what))
            .unwrap_or_else(|| panic!("no {what} in {}", name(t)));
        g.ui_cmd(&c);
    }

    #[test]
    fn one_rides_with_a_side_and_wins_it_ground() {
        let mut g = war();
        press(&mut g, TOWN, "feud:swear");
        assert_eq!(g.sim.economy.strife().side, Some((TOWN, VILLAGE)));
        g.wars_tick(1.0);
        let p = g.field.at.expect("a place on the road");
        assert!(g.war_marks().iter().any(|m| m.0 == "⚔️"));
        (g.ents[0].x, g.ents[0].y) = (p.0 as f32 + 5.0, p.1 as f32);
        g.wars_tick(1.0);
        let gold = g.pl.gold;
        let mut fell = 0;
        while !g.field.foes.is_empty() {
            assert!(g.field.foes.len() <= 2);
            for id in g.field.foes.clone() {
                let i = g.alive(id).unwrap();
                g.kill_mon(i, true);
                fell += 1;
            }
            g.wars_tick(10.0);
        }
        assert!((2..=4).contains(&fell));
        assert!(g.pl.gold >= gold + FIGHT_PAY && (score(&g.sim.economy) - FIGHT_WON).abs() < 1e-3);
        g.wars_tick(1.0);
        assert!(g.field.foes.is_empty(), "once a day");
        // and when the war is over nobody is there
        g.sim.economy.make_peace(TOWN);
        g.wars_tick(1.0);
        assert!(g.field.at.is_none() && g.war_marks().is_empty());
    }

    #[test]
    fn there_is_a_field_between_any_two_that_can_meet() {
        let mut g = war();
        for a in 0..crate::economy::FOUNDED {
            for b in g.sim.economy.neighbours(a) {
                if a < b && !by_water(a, b) {
                    g.sim.economy.polity.strife.side = Some((a, b));
                    g.wars_tick(1.0);
                    let p = g.field.at;
                    assert!(p.is_some(), "{} and {}", name(a), name(b));
                    assert!(
                        !g.near_guarded(p.unwrap(), 2),
                        "{} and {}",
                        name(a),
                        name(b)
                    );
                }
            }
        }
    }

    #[test]
    fn terms_are_carried_and_at_last_they_are_taken() {
        let mut g = war();
        let mut tries = 0;
        while g.sim.economy.war_of(TOWN).is_some() {
            at(&mut g, TOWN);
            g.sim.economy.polity.strife.asked = -99;
            press(&mut g, TOWN, "feud:terms");
            assert_eq!(g.war_marks()[0].0, "📜");
            at(&mut g, VILLAGE);
            press(&mut g, VILLAGE, "feud:deliver");
            tries += 1;
            assert!(tries < 30 && g.sim.economy.strife().errand.is_none());
        }
        assert!(g.pl.gold >= 1000 + PEACE_PAY);
        assert_eq!(ENVOYS[g.sim.economy.tie(TOWN, VILLAGE)], "nothing");
    }

    #[test]
    fn a_crate_goes_past_the_guards_or_does_not() {
        for caught in [false, true] {
            let mut g = war();
            press(&mut g, TOWN, "feud:crate");
            assert_eq!(g.pl.gold, 1000 - CRATE);
            at(&mut g, VILLAGE);
            g.ents.retain(|e| e.k != EK::Npc(V_GUARD));
            let id = g.nid();
            let (x, y) = g.ents[0].tile();
            g.ents.push(Ent::new(
                id,
                EK::Npc(V_GUARD),
                "a guard".into(),
                x + 2,
                y,
                100,
            ));
            g.pl.hidden = !caught;
            for _ in 0..40 {
                g.crate_seen();
            }
            assert_eq!(g.sim.economy.strife().errand.is_none(), caught);
            if caught {
                // but whoever goes when he is called is not there to be caught
                g.sim.economy.polity.strife.asked = -99;
                at(&mut g, TOWN);
                press(&mut g, TOWN, "feud:crate");
                at(&mut g, VILLAGE);
                while g.field.eyed.is_none() {
                    g.crate_seen();
                }
                let (x, y) = (g.ents[0].x, g.ents[0].y);
                g.ents[0].x -= 9.0;
                for _ in 0..8 {
                    g.crate_seen();
                }
                (g.ents[0].x, g.ents[0].y) = (x, y);
                assert!(g.sim.economy.strife().errand.is_some());
            }
            if !caught {
                press(&mut g, VILLAGE, "feud:deliver");
                assert_eq!(g.pl.gold, 1000 - CRATE + CRATE_PAY);
            }
        }
    }

    #[test]
    fn one_counts_their_spears_and_comes_back() {
        let mut g = war();
        let mut told = false;
        for _ in 0..20 {
            at(&mut g, TOWN);
            g.sim.economy.polity.strife.asked = -99;
            press(&mut g, TOWN, "feud:spy");
            // (and once a day is enough)
            assert!(g.sim.economy.strife().asked == g.sim.economy.day);
            at(&mut g, VILLAGE);
            g.pl.hidden = true;
            press(&mut g, VILLAGE, "feud:deliver");
            if g.sim.economy.strife().errand.is_some_and(|e| e.seen) {
                at(&mut g, TOWN);
                press(&mut g, TOWN, "feud:deliver");
                told = true;
                break;
            }
        }
        assert!(told && score(&g.sim.economy) > 0.1);
        // a town that is at peace with everybody asks nothing of one
        at(&mut g, KARAK);
        assert!(g.war_rows(KARAK).is_empty());
    }
}
