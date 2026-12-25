//! The walking trees of the old woods (`world/treefolk.rs` plants them).
//!
//! Tree-folk as tall as an oak, slow of foot and slower of speech. They are
//! friendly to everyone who walks the woods, **unless they are orcs**: an
//! orc that comes within sight of one is hunted down and beaten into the
//! leaf-mould, and orcs struck by one turn on it. A warband marching past
//! an old wood may not get through it.
//!
//! They talk as they always have, unhurried, humming and booming between
//! their words: tap one at peace to hear it (it knows when orcs are about,
//! when it is winter and it is half asleep, when you have just hit it),
//! and they mutter to themselves as you pass.
//!
//! Strike one and it will fight you back, but trees forgive, slowly: walk
//! well away and it lets the matter drop. Felling one costs karma and
//! weakens no site of the wild (`data::gentle_wild`); another one wakes in
//! the wood, in time.
use super::*;

/// the monster id of a walking tree
pub const TREE: &str = "walkingtree";
/// how far a walking tree sees an orc
const SEE_ORC: f32 = 10.0;
/// how far from home it will follow a fight
const LEASH: f32 = 18.0;
/// how far off it gives up on a player who struck it
const FORGIVE: f32 = 13.0;
/// the colour of its words: moss in the sun
pub const C_TREE: u32 = 0xc8d898ff;

/// The names the tree-folk go by (the short ones, that a two-legs can say).
const NAMES: [&str; 12] = [
    "Oldbark",
    "Mossbeard",
    "Deeproot",
    "Greyleaf",
    "Barkmantle",
    "Longstride",
    "Fernbrow",
    "Stillsap",
    "Thornhallow",
    "Rainbough",
    "Lichenhand",
    "Hollowheart",
];

/// The name of the walking tree with look `look`.
pub fn tree_name(look: u32) -> &'static str {
    NAMES[(look >> 3) as usize % NAMES.len()]
}

pub fn is_orc(id: &str) -> bool {
    matches!(id, "orc" | "orcarcher" | "orclord")
}

/// What one says to whoever stops to listen, on a quiet day.
const MUSINGS: [&str; 12] = [
    "Hoom... hm. You walk so quickly, little two-legs. Where are you hurrying to that will not still be there tomorrow?",
    "Hm. Hoom. You have no bark and no roots. And yet you are no orc. Then you may walk under my boughs.",
    "Slowly, slowly. Nothing worth the saying is said in a hurry. Hrum.",
    "I was a sapling when the stones of the castle were still in the hill. Hm. Or was it the hill before that one...",
    "The wind told me you were coming. Hoom. Some while ago. Last spring, perhaps.",
    "Take your logs from the dead and the fallen, little one, never from the young. Hrm. The young are slow to forget.",
    "Hrumm... I had a thought this morning. I shall finish it by the next moon, if nothing hurries me.",
    "Water, and earth, and light. Hoom. And no axes. That is all a tree has ever asked.",
    "Do you know how long a year is, two-legs? No. Hm. You have not stood through enough of them.",
    "Hoom, hm, hoom. The beeches are gossiping again. They never say anything in less than a season.",
    "There were more of us once. Hrm. Many went to sleep and did not wake, and now they only stand. Hoom.",
    "Sit a while, if you like. Hm. A day or two. There is no hurry in the wood.",
];
/// ...under the stars
const NIGHT: [&str; 3] = [
    "Hm. The stars are out. They are slower than I am, and older. I like them. Hoom.",
    "Hoooom. A good dark. The owls are about, and the roots drink deep at night.",
    "Go softly, little one. Hrm. Not everything in the wood at night is a tree.",
];
/// ...half asleep in the winter
const WINTER: [&str; 3] = [
    "Hooom... so cold... I am nearly... asleep... Come back... in the spring...",
    "Hm... snow on my boughs... sap gone slow... hoom...",
    "Zzzhoom... what? Oh. A two-legs. Hm. Is it spring? No... hoooom...",
];
/// ...when orcs are about
const WARNING: [&str; 3] = [
    "Hrum! Orcs. I smell their fires and their axes. Stand well away from them, small one.",
    "Burnt bark and broken boughs. Hoom. The orc-folk are near. They will not leave, hm, unless they are made to.",
    "Hrrm. Orcs on the wind. Keep behind me, little two-legs, and keep your head down.",
];
/// ...going for an orc
const WAR: [&str; 5] = [
    "Hrraum! Axe-bearers! Root and branch, I will break you!",
    "Hoom! Orc! You have cut your last sapling!",
    "Burners! Hewers! Hrrum, hroom!",
    "Down, orc! Under the leaf-mould with you!",
    "HOOM! I remember every tree you felled!",
];
/// ...over a slain orc
const FELLED: [&str; 3] = [
    "Hroom. One fewer.",
    "That was for the birches. Hm.",
    "Hoom. Lie still now, and feed the roots.",
];
/// ...struck by the player
const STRUCK: [&str; 3] = [
    "Hrrm?! You have cut me, little one. That was very hasty.",
    "HOOM! Bark is slow to mend, two-legs. You will be sorry for that.",
    "Hrum! So you are an axe-friend after all.",
];
/// ...still angry, tapped
const SORE: [&str; 2] = [
    "Go away, axe-friend. Hrum. I have not finished being angry.",
    "Hoom. Talk? After that? Hm. Not this century.",
];
/// ...letting it drop
const FORGIVEN: [&str; 2] = [
    "Hm. Gone. Well. I shall forget that, in a hundred years or so.",
    "Hoom. Hasty little thing. Let it go, let it go...",
];

impl Game {
    /// Is entity `i` a walking tree?
    pub fn is_tree(&self, i: usize) -> bool {
        matches!(self.ents[i].k, EK::Mon(m) if MONS[m].id == TREE)
    }

    fn tree_say(&mut self, i: usize, lines: &[&str]) {
        let line = *self.rng.pick(lines);
        self.ents[i].talk(line, C_TREE);
        // not to speak again for a while, unless spoken to
        self.ents[i].busy_t = 30.0 + self.rng.f() * 40.0;
    }

    /// The nearest orc within `r` of walking tree `i`.
    fn orc_near(&self, i: usize, r: f32) -> Option<usize> {
        let (x, y) = (self.ents[i].x, self.ents[i].y);
        (1..self.ents.len())
            .filter(|&j| {
                let e = &self.ents[j];
                !e.dead
                    && e.pet == 0
                    && e.fl == self.ents[i].fl
                    && matches!(e.k, EK::Mon(m) if is_orc(MONS[m].id))
                    && e.dist(x, y) < r
            })
            .min_by(|&a, &b| self.ents[a].dist(x, y).total_cmp(&self.ents[b].dist(x, y)))
    }

    /// Tapped at peace: it speaks, slowly.
    pub(super) fn tree_hail(&mut self, i: usize) {
        let me = self.ents[0].id;
        let e = &self.ents[i];
        if e.combat.provoked && e.combat.target == me {
            return self.tree_say(i, &SORE);
        }
        let (x, y) = e.tile();
        if self.orc_near(i, 18.0).is_some() {
            return self.tree_say(i, &WARNING);
        }
        if self.season_at(x, y) == Some(3) {
            return self.tree_say(i, &WINTER);
        }
        let nm = self.ents[i].name.clone();
        // the first time: its name, as much of it as a two-legs can hold
        if self.ents[i].calm_t <= 0.0 {
            self.ents[i].calm_t = 600.0;
            let line = format!(
                "Hoom... hm. I am {nm}, as near as your short tongue can hold it. My whole name would take till dusk to say."
            );
            self.ents[i].talk(&line, C_TREE);
            self.ents[i].busy_t = 40.0;
            return;
        }
        if self.daylight().0 > 0.3 && self.rng.chance(0.5) {
            return self.tree_say(i, &NIGHT);
        }
        self.tree_say(i, &MUSINGS);
    }

    /// Whom it fights: an orc it has seen, or the player who struck it.
    fn tree_foe(&mut self, i: usize) -> Option<usize> {
        let me = self.ents[0].id;
        let (hx, hy) = self.ents[i].home;
        if self.ents[i].dist(hx as f32, hy as f32) > LEASH {
            return None;
        }
        if let Some(j) = self.find(self.ents[i].combat.target) {
            let alive = !self.ents[j].dead;
            let orc = matches!(self.ents[j].k, EK::Mon(m) if is_orc(MONS[m].id));
            if alive && orc && self.ents[i].dist(self.ents[j].x, self.ents[j].y) < LEASH {
                return Some(j);
            }
            if j == 0 && self.ents[i].combat.provoked {
                let pd = self.ents[i].dist(self.ents[0].x, self.ents[0].y);
                if !self.pl.ghost && pd < FORGIVE {
                    // an orc close by matters more than a grudge
                    if let Some(o) = self.orc_near(i, 3.0) {
                        return Some(o);
                    }
                    return Some(0);
                }
                // walked away (or died): let it drop
                self.ents[i].combat.provoked = false;
                self.ents[i].combat.target = 0;
                if !self.pl.ghost && pd < 20.0 {
                    self.tree_say(i, &FORGIVEN);
                }
                return None;
            }
        }
        if self.ents[i].combat.target == me && self.ents[i].combat.provoked {
            return Some(0);
        }
        self.ents[i].combat.target = 0;
        // look about for orcs now and then
        if self.ents[i].notice_t > 0.0 {
            return None;
        }
        self.ents[i].notice_t = 0.6;
        let o = self.orc_near(i, SEE_ORC)?;
        self.ents[i].combat.target = self.ents[o].id;
        self.sfx_at(sfx::S_GROAN, i);
        self.tree_say(i, &WAR);
        Some(o)
    }

    /// A walking tree's turn: fight an orc (or whoever struck it), else
    /// stroll about its wood muttering.
    pub(super) fn tree_tick(&mut self, i: usize, mi: usize, dt: f32) {
        let d = &MONS[mi];
        self.move_ent(i, d.mv, dt);
        {
            let e = &mut self.ents[i];
            e.running = false;
            e.combat.swing = (e.combat.swing - dt).max(0.0);
            e.ai_t -= dt;
            e.notice_t -= dt;
            e.busy_t -= dt;
            e.calm_t -= dt;
            e.regen_t += dt;
            if e.regen_t > 3.0 {
                e.regen_t = 0.0;
                e.hp = (e.hp + d.regen).min(e.mhp);
            }
        }
        if self.ents[i].down_t > 0.0 {
            self.ents[i].path.truncate(1);
            return;
        }
        // the first blow from the player: a word about it
        let me = self.ents[0].id;
        if self.ents[i].combat.provoked
            && self.ents[i].combat.target == me
            && self.ents[i].wait_t >= 0.0
        {
            self.ents[i].wait_t = -1.0;
            let line = *self.rng.pick(&STRUCK);
            self.ents[i].talk(line, C_TREE);
            self.ents[i].busy_t = 20.0;
        }
        if !self.ents[i].combat.provoked {
            self.ents[i].wait_t = self.ents[i].wait_t.max(0.0);
        }
        if let Some(j) = self.tree_foe(i) {
            self.tree_fight(i, j);
            return;
        }
        // home again after a fight
        let (hx, hy) = self.ents[i].home;
        if self.ents[i].dist(hx as f32, hy as f32) > 9.0 {
            if self.ents[i].path.is_empty() {
                if let Some(s) = self.greedy_step(i, hx as f32, hy as f32, false) {
                    self.ents[i].path.push(s);
                } else if self.ents[i].ai_t <= 0.0 {
                    self.ents[i].ai_t = 1.5;
                    if let Some(mut p) = self.plan_around(i, (hx, hy), 1) {
                        p.truncate(6);
                        self.ents[i].path = p;
                    }
                }
            }
            return;
        }
        // muttering to itself as the player passes
        let pd = self.ents[i].dist(self.ents[0].x, self.ents[0].y);
        if pd < 6.0 && !self.pl.ghost && self.ents[i].busy_t <= 0.0 && self.rng.chance(dt * 0.15) {
            let (x, y) = self.ents[i].tile();
            if self.season_at(x, y) == Some(3) {
                self.ents[i].talk("*creaks in its sleep* Hooooom...", C_TREE);
                self.ents[i].busy_t = 40.0;
            } else {
                let line = *self.rng.pick(&[
                    "Hoom, hm, hoom...",
                    "Hrum... hrumm...",
                    "*creaks* Hm.",
                    "Hoom. A two-legs. Hm. Not an orc. Good.",
                    "*a slow rustle of leaves*",
                ]);
                self.ents[i].talk(line, C_TREE);
                self.ents[i].busy_t = 25.0 + self.rng.f() * 30.0;
            }
            if self.rng.chance(0.5) {
                self.sfx_at(sfx::S_CREAK, i);
            }
        }
        // a tree stands still a good deal more than it walks
        if self.ents[i].ai_t <= 0.0 && self.ents[i].path.is_empty() && self.rng.chance(0.6) {
            self.ents[i].ai_t = 3.0 + self.rng.f() * 6.0;
            return;
        }
        self.wander(i);
    }

    /// Close with entity `j` and pound it.
    pub(super) fn tree_fight(&mut self, i: usize, j: usize) {
        let mi = match self.ents[i].k {
            EK::Mon(m) => m,
            _ => return,
        };
        let d = &MONS[mi];
        let (fx, fy) = (self.ents[j].x, self.ents[j].y);
        let fd = self.ents[i].dist(fx, fy);
        self.face_to(i, fx, fy);
        if fd > 1.5 {
            if self.ents[i].path.is_empty() {
                if let Some(s) = self.greedy_step(i, fx, fy, false) {
                    self.ents[i].path.push(s);
                } else if self.ents[i].ai_t <= 0.0 {
                    self.ents[i].ai_t = 1.0;
                    if let Some(mut p) =
                        self.plan_around(i, (fx.round() as i32, fy.round() as i32), 1)
                    {
                        p.truncate(4);
                        self.ents[i].path = p;
                    }
                }
            }
            return;
        }
        self.ents[i].path.truncate(1);
        if self.ents[i].combat.swing > 0.0 {
            return;
        }
        self.ents[i].combat.swing = d.speed;
        self.ents[i].anim.atk = 1.0;
        self.sfx_at(sfx::S_SWING, i);
        if j == 0 {
            let roll = self.mon_attack_roll(i);
            if roll.success() {
                let mut dmg = self.rng.range(d.dmg.0, d.dmg.1);
                if roll.crit() {
                    dmg += self.rng.range(d.dmg.0, d.dmg.1);
                }
                self.damage(0, dmg, false);
            } else {
                self.float(fx, fy, "miss", 0xc0c0c0ff);
            }
            return;
        }
        let foe_skill = self.ents[j].mon().map(|m| m.skill).unwrap_or(40);
        let hit = 0.55 + (d.skill as f32 - foe_skill as f32) / 200.0;
        if !self.rng.chance(hit.clamp(0.15, 0.9)) {
            self.float(fx, fy, "miss", 0xc0c0c0ff);
            return;
        }
        let fid = self.ents[j].id;
        let dmg = self.rng.range(d.dmg.0, d.dmg.1);
        self.damage(j, dmg, false);
        match self.find(fid) {
            // the orc turns on the tree that struck it
            Some(j) if !self.ents[j].dead => {
                self.ents[j].combat.target = self.ents[i].id;
            }
            _ => {
                if self.ents[i].dist(self.ents[0].x, self.ents[0].y) < 14.0 {
                    self.tree_say(i, &FELLED);
                }
                self.ents[i].combat.target = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rowan", false, 0, "warrior", [0, 0, 0]);
        g
    }

    /// Put a creature of kind `id` at (x, y), home there.
    fn put(g: &mut Game, id: &str, x: i32, y: i32) -> usize {
        let mi = mon_idx(id);
        let d = &MONS[mi];
        let nid = g.nid();
        let mut e = Ent::new(nid, EK::Mon(mi), d.name.to_string(), x, y, d.hp);
        e.home = (x, y);
        e.spawner = -1;
        g.ents.push(e);
        g.ents.len() - 1
    }

    /// open ground in the wild, `n` tiles of it in a row eastward
    fn open_row(g: &Game, n: i32) -> (i32, i32) {
        for y in 60..200 {
            for x in 10..200 {
                if (0..n).all(|k| {
                    g.map.passable(x + k, y)
                        && !g.map.guarded(x + k, y)
                        && g.map.realm(x + k, y) == crate::world::R_NORTH
                        && g.map.building_at(x + k, y).is_none()
                }) {
                    return (x, y);
                }
            }
        }
        panic!("no open ground");
    }

    #[test]
    fn the_old_woods_have_walking_trees() {
        let g = game();
        let trees: Vec<_> = g
            .spawners
            .iter()
            .filter(|s| MONS[s.mon].id == TREE)
            .collect();
        assert!(trees.len() >= 3);
        for s in trees {
            assert!(!g.map.guarded(s.x, s.y));
            assert_eq!(g.map.realm(s.x, s.y), crate::world::R_NORTH);
        }
    }

    #[test]
    fn a_walking_tree_leaves_the_player_be_and_talks() {
        let mut g = game();
        let (x, y) = open_row(&g, 6);
        g.ents.retain(|e| e.k == EK::Player);
        // (in the winter it would only mumble in its sleep)
        g.console("season summer");
        let t = put(&mut g, TREE, x + 2, y);
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        let hp = g.ents[0].hp;
        for _ in 0..(30 * 30) {
            g.tree_tick(t, mon_idx(TREE), 1.0 / 30.0);
            g.ents[0].x = x as f32;
            g.ents[0].y = y as f32;
        }
        assert_eq!(g.ents[0].hp, hp);
        assert_eq!(g.ents[t].combat.target, 0);
        g.tree_hail(t);
        assert!(g.ents[t].say.text.contains(g.ents[t].name.as_str()));
    }

    #[test]
    fn a_walking_tree_goes_for_orcs_and_they_fight_back() {
        let mut g = game();
        let (x, y) = open_row(&g, 6);
        g.ents.retain(|e| e.k == EK::Player);
        // the player well out of the way
        g.ents[0].x = (x + 40) as f32;
        g.ents[0].y = y as f32;
        let t = put(&mut g, TREE, x, y);
        let o = put(&mut g, "orc", x + 4, y);
        let oid = g.ents[o].id;
        let tid = g.ents[t].id;
        let tree_hp = g.ents[t].hp;
        let mut fought_back = false;
        for _ in 0..(30 * 90) {
            g.update(1.0 / 30.0);
            if let Some(o) = g.find(oid) {
                fought_back |= g.ents[o].combat.target == tid;
            }
            if g.find(oid).is_none_or(|o| g.ents[o].dead) {
                break;
            }
        }
        assert!(
            g.find(oid).is_none_or(|o| g.ents[o].dead),
            "the orc still stands"
        );
        assert!(fought_back, "the orc never turned on the tree");
        let t = g.find(tid).expect("the tree fell");
        assert!(g.ents[t].hp <= tree_hp);
    }

    #[test]
    fn struck_it_fights_back_then_forgives() {
        let mut g = game();
        let (x, y) = open_row(&g, 6);
        g.ents.retain(|e| e.k == EK::Player);
        let t = put(&mut g, TREE, x + 1, y);
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32;
        g.damage(t, 5, true);
        assert!(g.ents[t].combat.provoked);
        g.tree_tick(t, mon_idx(TREE), 0.1);
        assert_eq!(g.ents[t].combat.target, g.ents[0].id);
        // walk far away: it lets it drop
        g.ents[0].x = (x + 30) as f32;
        g.tree_tick(t, mon_idx(TREE), 0.1);
        assert!(!g.ents[t].combat.provoked);
        assert_eq!(g.ents[t].combat.target, 0);
    }
}
