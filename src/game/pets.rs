//! Animal Taming, as in Ultima Online: speak softly to a wild beast for a
//! few seconds and, if the skill is enough for it, it becomes the player's.
//!
//! A tamed beast follows its master (or stays where it is bidden), fights
//! whatever the master fights and whatever comes at the master, mends
//! slowly, and goes through the moongates at their heel. Those it bites turn
//! on it; if it dies it is gone. Two may follow at once. Each beast wants a
//! certain skill (`tame_skill`): rabbits and rats are a beginner's, wolves a
//! journeyman's, tigers and spiders an expert's, and a dragon only a
//! grandmaster's, and barely. A failed attempt may anger it.
//!
//! A pet must be **fed** (fish or bread from the pack): its loyalty falls
//! slowly while it goes hungry, and a beast left unfed long enough goes back
//! to the wild. Feeding mends it too. Its master may also give it a name.
//!
//! Pets are saved with the player: their kind, name, health, loyalty and
//! bidding.
use super::*;

/// how many beasts may follow at once
pub const FOLLOWERS: usize = 2;
/// seconds of soft speaking that taming takes
const TAME_T: f32 = 3.0;
/// pet biddings, `Ent::pet`
pub const P_FOLLOW: u8 = 1;
pub const P_STAY: u8 = 2;
/// loyalty lost each second unfed: a well-fed beast lasts well over an hour
const HUNGER: f32 = 1.0 / 50.0;
/// what a meal gives
const MEAL: f32 = 35.0;

/// How a pet holds to its master, in words.
pub fn loyalty_word(l: f32) -> &'static str {
    match l {
        l if l >= 85.0 => "Wonderfully happy",
        l if l >= 60.0 => "Content",
        l if l >= 35.0 => "Hungry",
        l if l >= 15.0 => "Restless",
        _ => "On the edge of going wild",
    }
}

/// A name a master may give: letters, spaces and a few marks, cut short.
fn clean_name(s: &str) -> String {
    let s: String = s
        .chars()
        .filter(|c| c.is_alphabetic() || matches!(c, ' ' | '\'' | '-'))
        .take(16)
        .collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The Animal Taming (×10) a beast wants, if it can be tamed at all.
pub fn tame_skill(id: &str) -> Option<i32> {
    Some(match id {
        "rabbit" | "hen" => 0,
        "rat" | "pigeon" => 100,
        "jackal" | "crab" => 300,
        "mongbat" => 350,
        "wolf" => 450,
        "scorpion" => 550,
        "panda" => 600,
        "spider" => 650,
        "starbat" => 700,
        "tiger" => 750,
        "stalker" => 850,
        "elephant" => 900,
        "dragon" => 980,
        _ => return None,
    })
}

impl Game {
    /// The player's beasts (their indices).
    pub fn pets(&self) -> Vec<usize> {
        (1..self.ents.len())
            .filter(|&i| self.ents[i].pet > 0 && !self.ents[i].dead)
            .collect()
    }

    /// Can this one be tamed (wild, of a tameable kind, not already kept)?
    pub fn tameable(&self, i: usize) -> Option<i32> {
        let e = &self.ents[i];
        let EK::Mon(m) = e.k else {
            return None;
        };
        if e.pet > 0 || e.tame() != 0 || e.dead || e.spawner <= quests::HOLLOW_DEAD {
            return None;
        }
        tame_skill(MONS[m].id)
    }

    /// Begin taming creature `id`.
    pub(crate) fn start_tame(&mut self, id: u32) {
        let Some(i) = self.find(id) else {
            return;
        };
        let Some(need) = self.tameable(i) else {
            self.msg("That cannot be tamed.", C_WARN);
            return;
        };
        if self.pl.ghost {
            return;
        }
        if self.pets().len() >= FOLLOWERS {
            self.msg("Thou hast too many followers to tame another.", C_WARN);
            return;
        }
        if self.pl.skills[TAMING] + 250 < need {
            self.msg("Thou hast no chance of taming this creature.", C_WARN);
            return;
        }
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 4.0 {
            self.msg("Thou art too far away to tame it.", C_WARN);
            return;
        }
        self.cancel_activity();
        self.ents[0].path.clear();
        self.pl.action = Action::Tame { id, t: TAME_T };
        let nm = self.ents[i].name.clone();
        self.msg(&format!("You start to tame {nm}..."), C_SYS);
        self.win = Win::None;
        self.touch_ui();
    }

    /// Each second of taming: soft words, and at the end the trial.
    pub(crate) fn tame_tick(&mut self, id: u32, t: f32, dt: f32) {
        let Some(i) = self.find(id) else {
            self.pl.action = Action::None;
            return;
        };
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0 || self.ents[i].dead {
            self.pl.action = Action::None;
            self.msg("You have lost sight of the creature.", C_WARN);
            return;
        }
        let nt = t - dt;
        if (t.ceil() - nt.ceil()) >= 1.0 && nt > 0.0 {
            let line = *self.rng.pick(&[
                "I've always wanted a pet like you.",
                "Will you be my friend?",
                "Here, little one.",
                "Easy now, easy.",
                "I won't hurt you.",
            ]);
            self.ents[0].talk(line, 0xf0ead8ff);
        }
        if nt > 0.0 {
            self.pl.action = Action::Tame { id, t: nt };
            return;
        }
        self.pl.action = Action::None;
        let need = self.tameable(i).unwrap_or(1000);
        let sk = self.pl.skills[TAMING];
        let chance = ((sk - need) as f32 / 400.0 + 0.5).clamp(0.04, 0.95);
        // the hard ones teach the most
        self.gain(TAMING, sk < need + 200);
        let nm = self.ents[i].name.clone();
        if self.rng.chance(chance) {
            let e = &mut self.ents[i];
            e.pet = P_FOLLOW;
            e.loyal = 60.0;
            e.combat.target = 0;
            e.combat.provoked = false;
            e.calm_t = 0.0;
            e.spawner = -1;
            e.path.clear();
            self.msg(&format!("{} accepts thee as its master.", cap(&nm)), C_GOOD);
            self.sfx_at(sfx::S_HEAL, i);
        } else if self.rng.chance(0.3) {
            let pid = self.ents[0].id;
            let e = &mut self.ents[i];
            e.combat.target = pid;
            e.combat.provoked = true;
            self.msg(&format!("{} is angered by thy approach!", cap(&nm)), C_WARN);
        } else {
            self.msg(&format!("{} won't let thee near.", cap(&nm)), C_SYS);
        }
        self.touch_ui();
    }

    /// A pet's bidding from its window.
    pub(crate) fn pet_cmd(&mut self, id: u32, what: &str) {
        let Some(i) = self.find(id) else {
            return;
        };
        if self.ents[i].pet == 0 {
            return;
        }
        let nm = self.ents[i].name.clone();
        match what {
            "follow" => {
                self.ents[i].pet = P_FOLLOW;
                self.ents[i].talk("*follows*", 0xd8d0c0ff);
            }
            "stay" => {
                self.ents[i].pet = P_STAY;
                self.ents[i].home = self.ents[i].tile();
                self.ents[i].path.clear();
                self.ents[i].combat.target = 0;
                self.ents[i].talk("*stays*", 0xd8d0c0ff);
            }
            "feed" => self.feed_pet(i),
            "release" => {
                let e = &mut self.ents[i];
                e.pet = 0;
                e.home = e.tile();
                e.combat.target = 0;
                self.msg(&format!("{} goes back to the wild.", cap(&nm)), C_SYS);
                self.win = Win::None;
            }
            _ => {}
        }
        self.touch_ui();
    }

    /// Name pet `id` (the host asks the player for it).
    pub(crate) fn name_pet(&mut self, id: u32, name: &str) {
        let Some(i) = self.find(id) else {
            return;
        };
        let n = clean_name(name);
        if self.ents[i].pet == 0 || n.is_empty() {
            return;
        }
        self.ents[i].name = n.clone();
        self.ents[i].talk(&n, 0xd8d0c0ff);
        self.msg(&format!("Thy beast is now called {n}."), C_SYS);
        self.touch_ui();
    }

    /// The food in the pack a pet would eat, if any.
    pub fn pet_food(&self) -> Option<usize> {
        ["fish", "cookedfish", "bread"]
            .into_iter()
            .map(item_idx)
            .find(|&f| self.pl.count(f) > 0)
    }

    /// Feed pet `i` from the pack: loyalty and health.
    fn feed_pet(&mut self, i: usize) {
        let Some(food) = self.pet_food() else {
            self.msg("Thou hast nothing to feed it: fish or bread.", C_WARN);
            return;
        };
        if self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 3.0 {
            self.msg("It is too far away to feed.", C_WARN);
            return;
        }
        self.pl.take(food, 1);
        let nm = self.ents[i].name.clone();
        let e = &mut self.ents[i];
        e.loyal = (e.loyal + MEAL).min(100.0);
        e.hp = (e.hp + e.mhp * 3 / 10).min(e.mhp);
        e.talk("*eats*", 0xd8d0c0ff);
        self.sfx_at(sfx::S_GULP, i);
        self.msg(
            &format!("{} eats, and looks at thee gladly.", cap(&nm)),
            C_GOOD,
        );
        self.touch_ui();
    }

    /// A pet goes hungry: its loyalty falls, its master is warned, and at
    /// the last it goes back to the wild.
    fn pet_hunger(&mut self, i: usize, dt: f32) {
        let was = self.ents[i].loyal;
        let now = (was - dt * HUNGER).max(0.0);
        self.ents[i].loyal = now;
        let nm = cap(&self.ents[i].name);
        if was >= 25.0 && now < 25.0 {
            self.msg(
                &format!("{nm} looks hungry. Feed it fish or bread."),
                C_WARN,
            );
        } else if was >= 8.0 && now < 8.0 {
            self.msg(
                &format!("{nm} is restless with hunger. It will not stay with thee long."),
                C_WARN,
            );
        } else if now <= 0.0 {
            let e = &mut self.ents[i];
            e.pet = 0;
            e.home = e.tile();
            e.combat.target = 0;
            e.running = true;
            self.msg(
                &format!("{nm}, unfed and forgotten, goes back to the wild."),
                C_WARN,
            );
            self.touch_ui();
        }
    }

    /// The foe a pet should go for: what its master fights, else what comes
    /// at its master, else what it already fights.
    fn pet_foe(&self, i: usize) -> Option<usize> {
        let me = self.ents[0].id;
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let ok = |j: usize| {
            j != 0
                && j != i
                && !self.ents[j].dead
                && self.ents[j].pet == 0
                && self.ents[j].tame() == 0
                && matches!(self.ents[j].k, EK::Mon(_))
                && self.ents[j].dist(px, py) < 12.0
        };
        if self.ents[0].combat.target != 0 {
            if let Some(j) = self.find(self.ents[0].combat.target).filter(|&j| ok(j)) {
                return Some(j);
            }
        }
        if let Some(j) = (1..self.ents.len())
            .filter(|&j| ok(j) && self.ents[j].combat.target == me)
            .min_by(|&a, &b| {
                let (da, db) = (self.ents[a].dist(px, py), self.ents[b].dist(px, py));
                da.total_cmp(&db)
            })
        {
            return Some(j);
        }
        self.find(self.ents[i].combat.target).filter(|&j| ok(j))
    }

    /// A pet's turn: mend, fight, follow or stay.
    pub(crate) fn pet_tick(&mut self, i: usize, mi: usize, dt: f32) {
        let d = &MONS[mi];
        self.move_ent(i, d.mv.max(3.0) * 1.15, dt);
        {
            let e = &mut self.ents[i];
            e.combat.swing = (e.combat.swing - dt).max(0.0);
            e.ai_t -= dt;
            e.regen_t += dt;
            if e.regen_t > 3.0 {
                e.regen_t = 0.0;
                e.hp = (e.hp + 1 + d.regen).min(e.mhp);
            }
        }
        self.pet_hunger(i, dt);
        if self.ents[i].pet == 0 || self.ents[i].down_t > 0.0 {
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pd = self.ents[i].dist(px, py);
        // a follower left far behind (or in another realm) catches up
        let (tx, ty) = self.ents[i].tile();
        let (ox, oy) = self.ents[0].tile();
        if self.ents[i].pet == P_FOLLOW
            && (pd > 24.0 || self.map.realm(tx, ty) != self.map.realm(ox, oy))
        {
            self.heel(i);
            return;
        }
        let foe = if self.pl.ghost { None } else { self.pet_foe(i) };
        if let Some(j) = foe {
            let fid = self.ents[j].id;
            self.ents[i].combat.target = fid;
            let (fx, fy) = (self.ents[j].x, self.ents[j].y);
            let fd = self.ents[i].dist(fx, fy);
            self.face_to(i, fx, fy);
            if fd > 1.5 {
                if self.ents[i].path.is_empty() {
                    if let Some(s) = self.greedy_step(i, fx, fy, false) {
                        self.ents[i].path.push(s);
                    }
                }
            } else if self.ents[i].combat.swing <= 0.0 {
                self.ents[i].combat.swing = d.speed;
                self.ents[i].anim.atk = 1.0;
                self.sfx_at(sfx::S_SWING, i);
                let foe_skill = self.ents[j].mon().map(|m| m.skill).unwrap_or(40);
                let hit = 0.55 + (d.skill as f32 - foe_skill as f32) / 200.0;
                if self.rng.chance(hit.clamp(0.15, 0.9)) {
                    let dmg = self.rng.range(d.dmg.0, d.dmg.1);
                    self.damage(j, dmg, true);
                    // it turns on the beast that bit it
                    let pid = self.ents[i].id;
                    if let Some(j) = self.find(fid) {
                        if !self.ents[j].dead && self.rng.chance(0.6) {
                            self.ents[j].combat.target = pid;
                        }
                    }
                } else {
                    self.float(fx, fy, "miss", 0xc0c0c0ff);
                }
            }
            return;
        }
        self.ents[i].combat.target = 0;
        match self.ents[i].pet {
            P_FOLLOW => {
                self.ents[i].running = pd > 5.0;
                // well behind: a proper way round fences and walls, planned
                // again each second (stepping straight at the master gets it
                // caught behind them)
                if pd > 4.0 && (self.ents[i].path.is_empty() || self.ents[i].ai_t <= 0.0) {
                    self.ents[i].ai_t = 1.0;
                    // (mid-step, it finishes the step before it turns)
                    let mid = {
                        let e = &self.ents[i];
                        (e.x - e.x.round()).abs() > 0.02 || (e.y - e.y.round()).abs() > 0.02
                    };
                    if !mid {
                        if let Some(p) = self.plan_around(i, (ox, oy), 1) {
                            self.ents[i].path = p.into_iter().take(12).collect();
                        }
                    }
                } else if pd > 2.2 && self.ents[i].path.is_empty() {
                    if let Some(s) = self.greedy_step(i, px, py, false) {
                        self.ents[i].path.push(s);
                    } else if self.ents[i].ai_t <= 0.0 {
                        self.ents[i].ai_t = 1.0;
                        let (sx, sy) = self.ents[i].tile();
                        let w = self.walker(i);
                        if let Some(p) = self.map.find_path_as(sx, sy, ox, oy, 1, w) {
                            self.ents[i].path = p.into_iter().take(6).collect();
                        }
                    }
                }
            }
            _ => self.ents[i].running = false,
        }
    }

    pub(super) fn face_to(&mut self, i: usize, x: f32, y: f32) {
        let e = &mut self.ents[i];
        let sdx = (x - y) - (e.x - e.y);
        if sdx.abs() > 0.05 {
            e.anim.face = sdx.signum();
        }
        let sdy = (x + y) - (e.x + e.y);
        if sdy.abs() > 0.05 {
            e.anim.back = sdy < 0.0;
        }
        let (dx, dy) = (x - e.x, y - e.y);
        if dx.abs() + dy.abs() > 0.05 {
            e.dir8 = dir8_of(dx, dy);
        }
    }

    /// Put pet `i` at the player's heel.
    pub(crate) fn heel(&mut self, i: usize) {
        let (x, y) = self.ents[0].tile();
        let at = [
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
            (0, 1),
            (1, 0),
            (-1, 0),
            (0, -1),
        ]
        .into_iter()
        .map(|(dx, dy)| (x + dx, y + dy))
        .find(|&(x, y)| self.map.passable(x, y) && !self.occupied(x, y, i))
        .unwrap_or((x, y));
        let fl = self.ents[0].fl;
        let e = &mut self.ents[i];
        e.x = at.0 as f32;
        e.y = at.1 as f32;
        e.path.clear();
        e.fl = fl;
    }

    /// A creature whose target is a pet (or a walking tree) goes for it:
    /// chase and bite. False when its target is neither (the usual hunt goes
    /// on).
    pub(crate) fn mon_fights_pet(&mut self, i: usize, mi: usize) -> bool {
        let Some(t) = self.find(self.ents[i].combat.target) else {
            return false;
        };
        // (or a walking tree, if this is an orc it struck: `treefolk.rs`)
        if t == 0 || (self.ents[t].pet == 0 && !self.is_tree(t)) || self.ents[t].dead {
            return false;
        }
        let d = &MONS[mi];
        let (tx, ty) = (self.ents[t].x, self.ents[t].y);
        let td = self.ents[i].dist(tx, ty);
        if td > 14.0 {
            self.ents[i].combat.target = 0;
            return true;
        }
        self.face_to(i, tx, ty);
        if td > 1.5 {
            if self.ents[i].path.is_empty() {
                if let Some(s) = self.greedy_step(i, tx, ty, false) {
                    self.ents[i].path.push(s);
                }
            }
        } else if self.ents[i].combat.swing <= 0.0 {
            self.ents[i].combat.swing = d.speed;
            self.ents[i].anim.atk = 1.0;
            self.sfx_at(sfx::S_SWING, i);
            let ps = self.ents[t].mon().map(|m| m.skill).unwrap_or(40);
            let hit = 0.55 + (d.skill as f32 - ps as f32) / 200.0;
            if self.rng.chance(hit.clamp(0.15, 0.9)) {
                let dmg = self.rng.range(d.dmg.0, d.dmg.1);
                self.damage(t, dmg, false);
            } else {
                self.float(tx, ty, "miss", 0xc0c0c0ff);
            }
        }
        true
    }

    /// A pet slain: gone, with a word to its master.
    pub(crate) fn pet_died(&mut self, i: usize) {
        let nm = self.ents[i].name.clone();
        self.sfx_at(sfx::S_DIE, i);
        self.msg(&format!("{} has died.", cap(&nm)), C_WARN);
        let e = &mut self.ents[i];
        e.dead = true;
        e.pet = 0;
        e.hp = 0;
        self.touch_ui();
    }

    /// The pets for the save: "kind:hp:bidding:name" joined with '|'.
    pub fn pets_line(&self) -> String {
        self.pets()
            .into_iter()
            .filter_map(|i| {
                let e = &self.ents[i];
                let EK::Mon(m) = e.k else {
                    return None;
                };
                Some(format!(
                    "{}:{}:{}:{:.0}:{}",
                    MONS[m].id,
                    e.hp.max(1),
                    e.pet,
                    e.loyal,
                    e.name.replace([':', '|'], " ")
                ))
            })
            .collect::<Vec<_>>()
            .join("|")
    }

    /// Bring back the saved pets, at the player's heel.
    pub fn load_pets(&mut self, line: &str) {
        for p in line.split('|').filter(|s| !s.is_empty()) {
            let f: Vec<&str> = p.splitn(5, ':').collect();
            if f.len() < 4 || tame_skill(f[0]).is_none() {
                continue;
            }
            // (saves before loyalty: kind:hp:bidding:name)
            let (loyal, name) = if f.len() == 5 {
                (f[3].parse::<f32>().unwrap_or(60.0), f[4])
            } else {
                (60.0, f[3])
            };
            let mi = mon_idx(f[0]);
            let d = &MONS[mi];
            let id = self.nid();
            let (x, y) = self.ents[0].tile();
            let mut e = Ent::new(id, EK::Mon(mi), name.to_string(), x, y, d.hp);
            e.loyal = loyal.clamp(1.0, 100.0);
            e.hp = f[1].parse::<i32>().unwrap_or(d.hp).clamp(1, d.hp);
            e.pet = f[2]
                .parse::<u8>()
                .unwrap_or(P_FOLLOW)
                .clamp(P_FOLLOW, P_STAY);
            self.ents.push(e);
            let i = self.ents.len() - 1;
            self.heel(i);
            self.ents[i].home = self.ents[i].tile();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "tamer", [0, 0, 0]);
        g
    }

    #[test]
    fn bandages_mend_a_pet() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "tamer", [0, 0, 0]);
        let i = beast(&mut g, "wolf");
        g.ents[i].pet = P_FOLLOW;
        g.ents[i].loyal = 100.0;
        let (x, y) = g.ents[0].tile();
        g.ents[i].x = (x + 1) as f32;
        g.ents[i].y = y as f32;
        g.ents[i].hp = 3;
        g.pl.skills[HEALING] = 1000;
        let id = g.ents[i].id;
        for _ in 0..6 {
            g.bandage();
            for _ in 0..120 {
                g.update(0.05);
            }
        }
        let i = g.find(id).expect("the wolf");
        assert!(g.ents[i].hp > 3, "the wolf is mended");
    }

    fn beast(g: &mut Game, id: &str) -> usize {
        let mi = mon_idx(id);
        let nid = g.nid();
        let (x, y) = g.ents[0].tile();
        // open ground beside the player, off the guarded town
        let mut e = Ent::new(
            nid,
            EK::Mon(mi),
            MONS[mi].name.into(),
            x + 2,
            y,
            MONS[mi].hp,
        );
        e.home = (x + 2, y);
        g.ents.push(e);
        g.ents.len() - 1
    }

    #[test]
    fn a_wolf_is_tamed_follows_fights_and_is_saved() {
        let mut g = game();
        assert!(
            g.pl.skills[TAMING] >= 500,
            "the tamer starts with the skill"
        );
        let w = beast(&mut g, "wolf");
        let id = g.ents[w].id;
        assert_eq!(g.tameable(w), Some(450));
        // try until it takes (a good tamer, a wolf: mostly the first time)
        let mut tamed = false;
        for _ in 0..12 {
            g.ents[w].combat.target = 0;
            g.start_tame(id);
            for _ in 0..40 {
                if let Action::Tame { id, t } = g.pl.action {
                    g.tame_tick(id, t, 0.1);
                }
            }
            if g.ents[g.find(id).unwrap()].pet > 0 {
                tamed = true;
                break;
            }
        }
        assert!(tamed);
        let w = g.find(id).unwrap();
        assert_eq!(g.pets(), vec![w]);
        // it follows: the player walks off, it comes after
        let (x, _) = g.ents[0].tile();
        g.ents[0].x = (x - 8) as f32;
        let mi = match g.ents[w].k {
            EK::Mon(m) => m,
            _ => unreachable!(),
        };
        for _ in 0..200 {
            g.pet_tick(w, mi, 0.05);
        }
        assert!(
            g.ents[w].dist(g.ents[0].x, g.ents[0].y) < 4.0,
            "it came to heel"
        );
        // it goes for what the master fights
        let r = beast(&mut g, "rabbit");
        let rid = g.ents[r].id;
        g.ents[0].combat.target = rid;
        let w = g.find(id).unwrap();
        assert_eq!(g.pet_foe(w), g.find(rid));
        // fed, it mends and holds closer; named, it answers to it
        let w = g.find(id).unwrap();
        g.ents[w].hp = 1;
        let l0 = g.ents[w].loyal;
        g.pl.add(Item::new(item_idx("fish"), 1));
        g.pet_cmd(id, "feed");
        let w = g.find(id).unwrap();
        assert!(g.ents[w].loyal > l0 && g.ents[w].hp > 1);
        g.name_pet(id, "Fang: the 3rd!");
        assert_eq!(g.ents[g.find(id).unwrap()].name, "Fang the rd");
        // a pet's window offers its biddings
        g.pet_cmd(id, "stay");
        assert_eq!(g.ents[g.find(id).unwrap()].pet, P_STAY);
        // saved and brought back
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        let p = h.pets();
        assert_eq!(p.len(), 1);
        assert_eq!(h.ents[p[0]].pet, P_STAY);
        assert!(matches!(h.ents[p[0]].k, EK::Mon(m) if MONS[m].id == "wolf"));
        assert_eq!(h.ents[p[0]].name, "Fang the rd");
        assert!(h.ents[p[0]].loyal > 60.0);
        // left unfed, at last it goes wild
        let q = p[0];
        h.ents[q].loyal = 0.5;
        let mi = match h.ents[q].k {
            EK::Mon(m) => m,
            _ => unreachable!(),
        };
        h.pet_tick(q, mi, 60.0);
        assert_eq!(h.ents[q].pet, 0);
        assert!(h.pets().is_empty());
    }

    #[test]
    fn beyond_the_skill_there_is_no_chance() {
        let mut g = game();
        let d = beast(&mut g, "dragon");
        let id = g.ents[d].id;
        g.start_tame(id);
        assert!(
            matches!(g.pl.action, Action::None),
            "no chance at a dragon yet"
        );
        let o = beast(&mut g, "orc");
        assert!(g.tameable(o).is_none());
    }
}
