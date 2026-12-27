//! **The mammoth**: how one is come by, and what she is good for.
//!
//! They are not sold. Ulfa Long-Rope minds the clan's outside Hargath's gate
//! (`world/march.rs`), and the clan's youngest has gone down the road after
//! a butterfly: he is under the Ribs, and there are bone hounds about him.
//! Whoever comes near him he follows, and stops if he is left behind. Walk
//! him home, and his mother makes up her mind.
//!
//! She is a steed as a war elephant is (`mahout.rs`; `Steed::mammoth`), and
//! slower still. But:
//! - she takes a great load on her back, at any provisioner's of a town that
//!   trades: two and a half caravans' worth, to be sold wherever one rides
//!   her (`Win::Back`);
//! - wolves and jackals have heard about her, and go another way;
//! - she can **stamp** (the kick, from her neck): whatever stands close is
//!   thrown off its feet.
//!
//! One rides one beast at a time: Ulfa keeps the other, and changes them.
use super::*;
use crate::economy::good_of;
use crate::world::march::{HERD, MAM_POST};
use vans::Van;

/// `Ent::tame` of the calf (1 is the player's own beast, 2 somebody else's)
pub const CALF: u8 = 3;
/// what goes on her back, in units of the economy's goods
pub const BACK: f32 = 20.0;
/// how much faster than a man on foot
pub const RIDE: f32 = 1.12;
/// how near the wolves will come; how far a stamp is felt, and how often
const SHY: f32 = 9.0;
const STAMP_R: f32 = 2.5;
const STAMP_CD: f32 = 7.0;
/// how far behind one may leave the calf before he sits down
const LOST: f32 = 13.0;
const C_ULFA: u32 = 0xe8d0a8ff;
pub const NAMES: [&str; 8] = [
    "Breadloaf",
    "Old Snow",
    "Hearthstone",
    "Thunder-Under",
    "Soft Tuesday",
    "Haystack",
    "Mountain's Niece",
    "Porridge",
];

#[derive(Default)]
pub struct Mam {
    /// 0 nothing yet, 1 the calf is looked for, 2 he is home and she is won
    pub stage: u8,
    /// the calf has seen the player; the hounds have been
    pub met: bool,
    pub hounds: bool,
    pub calf: (i32, i32),
    /// the beast that Ulfa has in her keeping
    pub kept: Option<Steed>,
    /// what is on her back
    pub back: Vec<(usize, u32)>,
    stamp: f32,
}

fn steed_line(s: &Steed) -> String {
    let kind = match (s.mammoth, s.elephant) {
        (true, _) => 2,
        (_, true) => 1,
        _ => 0,
    };
    format!("{kind},{},{}", s.coat, s.name.replace([',', ';'], " "))
}
fn steed_from(s: &str) -> Option<Steed> {
    let mut it = s.splitn(3, ',');
    let kind: u8 = it.next()?.parse().ok()?;
    let coat = it.next()?.parse::<u8>().ok()? % HORSE_COATS.len() as u8;
    let name: String = it.next()?.trim().chars().take(20).collect();
    (!name.is_empty()).then_some(Steed {
        name,
        coat,
        elephant: kind > 0,
        mammoth: kind == 2,
    })
}

impl Game {
    pub fn on_mammoth(&self) -> bool {
        self.pl.horse.as_ref().is_some_and(|h| h.mammoth)
    }
    /// Where the player's mammoth is, ridden or not.
    fn mammoth_at(&self) -> Option<(f32, f32)> {
        if !self.on_mammoth() {
            return None;
        }
        let i = if self.pl.riding { 0 } else { self.my_horse()? };
        Some((self.ents[i].x, self.ents[i].y))
    }
    /// Is she by, to be loaded?
    pub fn mammoth_by(&self) -> bool {
        self.mammoth_at()
            .is_some_and(|(x, y)| self.ents[0].dist(x, y) < 14.0)
    }

    /// The clan's herd in its yard, as things stand: one fewer when the
    /// player is out with her, and the calf where he should be.
    pub(crate) fn settle_herd(&mut self) {
        let is = |e: &Ent| matches!(e.k, EK::Mon(m) if MONS[m].id == "mammoth");
        self.ents
            .retain(|e| e.tame() != CALF && !(e.tame() == 2 && is(e)));
        let out = self.mam.stage == 2 && !self.mam.kept.as_ref().is_some_and(|s| s.mammoth);
        for (k, &(x, y)) in HERD.iter().enumerate().skip(out as usize) {
            let (x, y) = self.map.nearest_open(x, y, 3).unwrap_or((x, y));
            let name = ["the calf's mother", "a mammoth of the clan", "his aunt"][k % 3];
            let i = self.spawn_tusker_of("mammoth", x, y, name, 2);
            self.ents[i].dir8 = (k as u8 * 3 + 2) % 8;
            self.ents[i].anim.vdir = self.ents[i].dir8;
        }
        let at = match self.mam.stage {
            0 => return,
            1 => self.mam.calf,
            _ => (HERD[1].0 - 2, HERD[1].1 + 1),
        };
        let (x, y) = self.map.nearest_open(at.0, at.1, 4).unwrap_or(at);
        self.spawn_tusker_of("mammoth", x, y, "the calf", CALF);
    }
    fn calf(&self) -> Option<usize> {
        self.ents.iter().position(|e| e.tame() == CALF)
    }
    /// Under the Ribs, a few steps off the road.
    fn calf_spot(&self) -> (i32, i32) {
        let x = 149;
        let y = (1736..1766)
            .find(|&y| self.map.road[crate::world::idx(x, y)])
            .unwrap_or(1750);
        (self.map.nearest_open(x, y + 2, 5)).unwrap_or((x, y))
    }

    pub fn mam_asks(&self, i: usize) -> Vec<(String, String)> {
        let e = &self.ents[i];
        if !matches!(e.k, EK::Npc(V_RAJA)) || e.home != MAM_POST || self.pl.ghost {
            return vec![];
        }
        let ask = |l: &str, c: &str| (l.to_string(), format!("mam:{c}:{}", e.id));
        match self.mam.stage {
            0 => vec![
                ask("May I ride one?", "why"),
                ask("I will find the calf", "seek"),
            ],
            1 => vec![ask("Where was the calf seen?", "where")],
            _ if self.pl.riding => vec![ask("What can she do?", "what")],
            _ => {
                let mut v = vec![];
                if self.on_mammoth() {
                    v.push(ask("Fetch my mammoth", "fetch"));
                    v.push(match &self.mam.kept {
                        Some(s) => ask(&format!("Change her for {}", s.name), "swap"),
                        None => ask("Keep her here for me", "swap"),
                    });
                } else {
                    v.push(ask("Bring out my mammoth", "swap"));
                }
                v.push(ask("What can she do?", "what"));
                v
            }
        }
    }
    pub(crate) fn mam_cmd(&mut self, what: &str, id: u32) {
        let Some(i) = self.find(id) else { return };
        let cmd = format!("mam:{what}:{id}");
        if !self.mam_asks(i).iter().any(|a| a.1 == cmd)
            || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > 5.0
        {
            return;
        }
        self.win = Win::None;
        self.touch_ui();
        let line = match what {
            "why" => "Thou dost not choose. SHE does. And she is not looking at anybody today: her calf went down the road after a butterfly, and is not back. Bring him home, and see what she thinks of thee.",
            "seek" => {
                self.mam.stage = 1;
                self.mam.calf = self.calf_spot();
                self.settle_herd();
                self.msg(
                    "The clan's calf has strayed. Take the road east, past the inn at the Jaw, to where it goes under the Ribs. Walk him home to Hargath's gate.",
                    C_LORE,
                );
                "East along the road, past the Jaw, as far as the Ribs. He is brown, and he is about so high, and he is afraid of nothing, which is the trouble. There are bone hounds. Do not run on the way home; he sits down."
            }
            "where" => "Under the Ribs, on the road from the Jaw to Zhurr. He will follow anybody. That is how we lost him.",
            "what" => "Carry. Any trader in a market town will load her, and she takes more than two wagons. Wolves go round her. And if something stands too close, kick from her neck: she stamps. Hold on when she does.",
            "fetch" => {
                self.fetch_horse();
                "There. She was only behind the hill. She likes to be asked."
            }
            _ => {
                self.change_steeds();
                if self.on_mammoth() {
                    "Here she is. She has been told about thee. She has made up her own mind."
                } else {
                    "She may stay as long as she likes. Nobody was going to tell her otherwise."
                }
            }
        };
        if let Some(i) = self.find(id) {
            self.ents[i].talk(line, C_ULFA);
        }
    }
    /// The one that Ulfa keeps for the one that the player has.
    fn change_steeds(&mut self) {
        if self.pl.riding || self.pl.driving.is_some() {
            return;
        }
        if let Some(j) = self.my_horse() {
            self.ents.remove(j);
        }
        std::mem::swap(&mut self.pl.horse, &mut self.mam.kept);
        self.settle_herd();
        if self.pl.horse.is_some() {
            self.fetch_horse();
        }
    }

    pub(super) fn mammoth_tick(&mut self, dt: f32) {
        self.mam.stamp = (self.mam.stamp - dt).max(0.0);
        if self.mam.stage != 1 || self.pl.ghost {
            return;
        }
        let Some(i) = self.calf() else { return };
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let pd = self.ents[i].dist(px, py);
        if pd > 40.0 {
            return;
        }
        let (x, y) = self.ents[i].tile();
        self.mam.calf = (x, y);
        if !self.mam.hounds && pd < 9.0 {
            self.mam.hounds = true;
            let pid = self.ents[0].id;
            for (dx, dy) in [(3, 1), (-1, 3), (2, -3)] {
                let (hx, hy) = self.map.nearest_open(x + dx, y + dy, 3).unwrap_or((x, y));
                let (id, m) = (self.nid(), mon_idx("bonehound"));
                let mut e = Ent::new(id, EK::Mon(m), MONS[m].name.into(), hx, hy, MONS[m].hp);
                e.spawner = script::QUEST_FOE;
                e.look = self.rng.next_u32();
                e.combat.target = pid;
                self.ents.push(e);
            }
            self.msg(
                "A small mammoth, in the road, and bone hounds all round it. It is trying to make friends with them.",
                C_WARN,
            );
        }
        if self.mam.met && pd > LOST {
            self.mam.met = false;
            self.ents[i].home = (x, y);
            self.ents[i].path.clear();
            self.ents[i].talk("*sits down*", C_ULFA);
            self.msg(
                "The calf has sat down in the road. Go back for him.",
                C_WARN,
            );
        } else if !self.mam.met && pd < 3.2 {
            self.mam.met = true;
            self.ents[i].talk("*toots*", C_ULFA);
            self.sfx_at(sfx::S_TRUMPET, i);
            self.msg(
                "The calf puts its trunk in your pocket, finds nothing, and decides to come with you. West, to Hargath.",
                C_GOOD,
            );
        }
        let home = |x: f32, y: f32| (x - MAM_POST.0 as f32).hypot(y - MAM_POST.1 as f32);
        if home(self.ents[i].x, self.ents[i].y) < 8.0 && home(px, py) < 12.0 {
            self.calf_is_home();
        }
    }
    fn calf_is_home(&mut self) {
        self.mam.stage = 2;
        let name = NAMES[self.rng.range(0, NAMES.len() as i32 - 1) as usize];
        self.mam.kept = Some(Steed {
            name: name.into(),
            coat: 0,
            elephant: true,
            mammoth: true,
        });
        self.pl.fame = (self.pl.fame + 200).min(15000);
        self.sfx_me(sfx::S_GAIN);
        self.settle_herd();
        self.msg(
            &format!(
                "The calf is home. His mother looks him over, and then she looks you over. Her name is {name}, and she is coming with you."
            ),
            C_GOOD,
        );
        let free = self.pl.horse.is_none() && !self.pl.riding && self.pl.driving.is_none();
        if free {
            self.change_steeds();
            self.msg(
                "Tap her to climb up; tap thyself to get down. From her neck, a kick is a stamp.",
                C_LORE,
            );
        } else {
            self.msg(
                "Get down, and ask Ulfa to bring her out. Ulfa will keep thy other beast.",
                C_LORE,
            );
        }
        let ulfa = (self.ents.iter()).position(|e| matches!(e.k, EK::Npc(_)) && e.home == MAM_POST);
        if let Some(u) = ulfa {
            self.ents[u].talk(
                "THERE he is. Look at the state of him. Look at thee!",
                C_ULFA,
            );
        }
        self.touch_ui();
        self.hud_ver += 1;
    }
    /// Does he come along?
    pub(super) fn calf_follows(&self, i: usize) -> bool {
        self.ents[i].tame() == CALF && self.mam.stage == 1 && self.mam.met
    }

    /// What has heard about mammoths goes the other way. True when it does.
    pub(super) fn shies(&mut self, i: usize, id: &str, mv: f32, dt: f32) -> bool {
        // (and on the day of a race everything else has gone as well)
        let gone = self.race.heat.is_some()
            && matches!(
                id,
                "bonehound" | "marchbear" | "mammoth" | "claysoldier" | "orc"
            );
        if !(gone || matches!(id, "wolf" | "jackal"))
            || self.ents[i].down_t > 0.0
            || self.ents[i].spawner == script::QUEST_FOE
        {
            return false;
        }
        let Some((x, y)) = self.mammoth_at() else {
            return false;
        };
        let d = self.ents[i].dist(x, y);
        if d > SHY {
            return false;
        }
        if self.ents[i].path.is_empty() {
            match self.greedy_step(i, x, y, true) {
                Some(s) => self.ents[i].path.push(s),
                // (with its back to a rock it is a wolf again)
                None if d < 2.0 => return false,
                None => {}
            }
        }
        let e = &mut self.ents[i];
        if e.combat.target != 0 {
            e.talk("*whines*", 0xc8c8c0ff);
        }
        (e.combat.target, e.combat.provoked) = (0, false);
        e.running = true;
        self.move_ent(i, mv * 1.3, dt);
        true
    }

    /// From her neck: a foot goes down.
    pub(super) fn stamp(&mut self) {
        if self.mam.stamp > 0.0 {
            self.msg("She will stamp when she is ready.", C_SYS);
            self.pl.kick_cd = 1.0;
            return;
        }
        self.mam.stamp = STAMP_CD;
        self.pl.kick_cd = 1.4;
        self.shake = 1.0;
        self.sfx_me(sfx::S_STOMP);
        self.sfx_me(sfx::S_THUD);
        let (x, y) = (self.ents[0].x, self.ents[0].y);
        self.float(x, y, "*STAMP*", 0xffd890ff);
        let near: Vec<u32> = (self.ents.iter().skip(1))
            .filter(|e| {
                !e.dead
                    && matches!(e.k, EK::Mon(m) if !MONS[m].domestic && !MONS[m].passive)
                    && (e.tame(), e.pet) == (0, 0)
                    && e.fl == self.ents[0].fl
                    && e.dist(x, y) <= STAMP_R
            })
            .map(|e| e.id)
            .collect();
        self.race_shaken();
        for id in near {
            let Some(i) = self.find(id) else { continue };
            let floored = self.knockable(i);
            let dmg = self.rng.range(10, 20);
            self.damage(i, dmg, true);
            if let Some(i) = self.find(id).filter(|&i| floored && !self.ents[i].dead) {
                self.knock_down(i, 2.2);
            }
        }
    }

    /// Her back as a wagon, to be loaded like one.
    pub fn mammoth_van(&self, town: usize) -> Van {
        Van {
            id: 0,
            town,
            to: town,
            guard: false,
            load: self.mam.back.clone(),
            trip: None,
            last: 0,
        }
    }
    pub(crate) fn back_cmd(&mut self, town: usize, op: &str, a: &str, n: i64) {
        self.touch_ui();
        if !self.mammoth_by() {
            self.msg("Thy mammoth is not here.", C_WARN);
            return;
        }
        if op != "sell" {
            let mut v = self.mammoth_van(town);
            self.cart(&mut v, town, op, a, n.clamp(1, 999) as u32);
            self.mam.back = v.load;
            return;
        }
        let load = std::mem::take(&mut self.mam.back);
        let (gold, sold, kept) = self.sell_load(town, load);
        self.mam.back = kept;
        if sold.is_empty() {
            self.msg("Nobody here has a use for any of it.", C_WARN);
            return;
        }
        self.pl.gold += gold;
        self.sfx_me(sfx::S_COIN);
        self.msg(
            &format!(
                "Off her back, and sold for {gold} gold: {}.",
                vans::listed(&sold)
            ),
            C_GOLD,
        );
    }
    /// Of the towns that trade with this one, where ten of a thing fetch
    /// the most.
    pub fn best_for(&self, town: usize, ix: usize) -> Option<(usize, i64)> {
        (vans::ways_from(town).into_iter())
            .map(|t| (t, self.fetches_in(t, ix, 10)))
            .filter(|b| b.1 > 0)
            .max_by_key(|b| b.1)
    }

    pub fn mam_line(&self) -> String {
        let m = &self.mam;
        let load: Vec<String> = (m.back.iter())
            .map(|&(ix, n)| format!("{}:{n}", ITEMS[ix].id))
            .collect();
        format!(
            "{};{},{};{};{};{}",
            m.stage,
            m.calf.0,
            m.calf.1,
            m.hounds as u8,
            m.kept.as_ref().map(steed_line).unwrap_or_default(),
            load.join(",")
        )
    }
    pub fn mam_from(s: &str) -> Mam {
        let v: Vec<&str> = s.split(';').collect();
        let [stage, calf, hounds, kept, load] = v[..] else {
            return Mam::default();
        };
        let at = calf.split_once(',');
        let at = at.and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
        let mut m = Mam {
            stage: stage.parse::<u8>().unwrap_or(0).min(2),
            hounds: hounds == "1",
            calf: at.unwrap_or((0, 0)),
            kept: steed_from(kept),
            ..Mam::default()
        };
        for l in load.split(',') {
            let Some((id, n)) = l.split_once(':') else {
                continue;
            };
            if let (Some(ix), Ok(n @ 1..=999)) = (try_item_idx(id), n.parse::<u32>()) {
                if good_of(&ITEMS[ix]).is_some() {
                    m.back.push((ix, n));
                }
            }
        }
        m
    }
    /// `mammoth`: she is thine; `mammoth calf`: to where he is.
    pub(super) fn mammoth_console(&mut self, a: &str) -> String {
        if a == "calf" && self.mam.stage == 2 {
            return "! he is home already".into();
        }
        if a == "calf" {
            (self.mam.stage, self.mam.hounds, self.mam.met) = (1, false, false);
            self.mam.calf = self.calf_spot();
            self.settle_herd();
            let (x, y) = self.mam.calf;
            self.dev_tp(x - 7, y);
            return "the calf is a little way to the east; walk him home to Hargath's gate".into();
        }
        if self.pl.riding {
            self.dismount();
        }
        if !self.on_mammoth() {
            if self.mam.stage < 2 {
                self.calf_is_home();
            }
            if !self.on_mammoth() {
                self.change_steeds();
            }
        } else {
            self.fetch_horse();
        }
        "tap her to climb up; F or the kick is a stamp; a provisioner will load her".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{HARG, REDWARE, TOWN};
    use crate::world::march::HARGATH;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Rider", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        g.dev_tp(MAM_POST.0, MAM_POST.1 + 1);
        g.update(1.0 / 30.0);
        g
    }
    fn ulfa(g: &Game) -> u32 {
        (g.ents.iter())
            .find(|e| e.home == MAM_POST && matches!(e.k, EK::Npc(V_RAJA)))
            .expect("no Ulfa")
            .id
    }
    fn ask(g: &mut Game, what: &str) {
        let id = ulfa(g);
        let (x, y) = g.ents[g.find(id).unwrap()].tile();
        (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32 + 1.0);
        g.ents[0].path.clear();
        g.ui_cmd(&format!("mam:{what}:{id}"));
    }

    #[test]
    fn the_calf_is_walked_home_and_his_mother_makes_up_her_mind() {
        let mut g = game();
        let herd = |g: &Game| {
            (g.ents.iter())
                .filter(|e| e.tame() == 2 && matches!(e.k, EK::Mon(m) if MONS[m].id == "mammoth"))
                .count()
        };
        assert_eq!(herd(&g), HERD.len());
        g.lead_out_horse(1);
        let horse = g.pl.horse.clone();
        ask(&mut g, "seek");
        let spot = g.mam.calf;
        assert!(spot.0 > 140 && g.calf().is_some());
        // he is saved where he is, and is there again
        let mut h = Game::new(1997);
        h.load(&g.save());
        assert_eq!((h.mam.stage, h.mam.calf), (1, spot));
        let mut g = h;
        g.dev.god = true;
        g.dev_tp(spot.0 - 2, spot.1);
        for _ in 0..30 {
            g.update(1.0 / 30.0);
        }
        assert!(g.mam.hounds && g.mam.met);
        g.ents.retain(|e| e.spawner != script::QUEST_FOE);
        // he follows on his own feet; and when left, sits down
        g.ents[0].x -= 8.0;
        let was = g.ents[g.calf().unwrap()].x;
        for _ in 0..90 {
            g.update(1.0 / 30.0);
        }
        assert!(g.ents[g.calf().unwrap()].x < was - 2.0, "he stays");
        g.dev_tp(spot.0 - 30, spot.1);
        g.update(1.0 / 30.0);
        assert!(!g.mam.met);
        // he can walk all of it
        let (cx, cy) = g.ents[g.calf().unwrap()].tile();
        assert!(
            (g.map.find_path(cx, cy, MAM_POST.0, MAM_POST.1, 3)).is_some()
                || g.map.reach[crate::world::idx(cx, cy)]
        );
        // home
        g.dev_tp(MAM_POST.0, MAM_POST.1 + 2);
        let k = g.calf().unwrap();
        (g.ents[k].x, g.ents[k].y) = (MAM_POST.0 as f32 + 3.0, MAM_POST.1 as f32 + 1.0);
        g.update(1.0 / 30.0);
        assert_eq!(g.mam.stage, 2);
        // one had a horse: Ulfa keeps it, and gives it back
        assert_eq!(g.pl.horse, horse);
        ask(&mut g, "swap");
        assert!(g.on_mammoth() && g.mam.kept == horse);
        assert_eq!(herd(&g), HERD.len() - 1);
        assert_eq!(g.ents.iter().filter(|e| e.tame() == 1).count(), 1);
        ask(&mut g, "swap");
        assert_eq!(g.pl.horse, horse);
        assert_eq!(herd(&g), HERD.len());
    }

    #[test]
    fn he_walks_all_of_it_on_his_own_feet() {
        let mut g = game();
        g.mammoth_console("calf");
        g.mam.hounds = true;
        let mut x = g.mam.calf.0;
        g.dev_tp(x - 2, g.mam.calf.1);
        while g.mam.stage == 1 && x > MAM_POST.0 {
            // (the road, a bit at a time, as one walks it)
            x -= 6;
            let y = (1700..1770).filter(|&y| g.map.road[crate::world::idx(x, y)]);
            let py = g.ents[0].tile().1;
            let y = y.min_by_key(|y| (y - py).abs()).unwrap_or(MAM_POST.1 + 2);
            assert!(g.walk_to(x, y, 1), "no way to {x},{y}");
            for _ in 0..300 {
                g.ents
                    .retain(|e| e.tame() != 0 || !matches!(e.k, EK::Mon(_)));
                g.update(1.0 / 30.0);
                if g.ents[0].path.is_empty() {
                    break;
                }
            }
            let c = g.calf().map(|i| g.ents[i].tile());
            assert!(g.mam.met, "lost him at {x}: {c:?}");
        }
        g.walk_to(MAM_POST.0, MAM_POST.1, 2);
        for _ in 0..300 {
            g.update(1.0 / 30.0);
        }
        assert_eq!(g.mam.stage, 2, "{:?}", g.ents[0].tile());
    }

    #[test]
    fn she_is_ridden_saved_and_gives_way_to_nobody() {
        let mut g = game();
        g.mammoth_console("");
        assert!(g.on_mammoth());
        let i = g.my_horse().unwrap();
        assert!(g.is_tusker(i) && g.look_for(i).unwrap().mane != 0);
        let (x, y) = g.ents[i].tile();
        (g.ents[0].x, g.ents[0].y) = (x as f32 + 1.0, y as f32);
        g.mount(i);
        assert!(g.pl.riding && g.look_for(0).unwrap().on_elephant);
        assert_eq!(g.steed_word(), "mammoth");
        g.mam.back = vec![(item_idx("furs"), 7)];
        let mut h = Game::new(1997);
        h.load(&g.save());
        assert!(h.pl.riding && h.on_mammoth());
        assert_eq!((&h.pl.horse, &h.mam.back), (&g.pl.horse, &g.mam.back));
        // out on the steppe, among wolves
        g.dev_tp(92, 1696);
        assert!(g.pl.riding);
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        let (px, py) = g.ents[0].tile();
        let mut put = |g: &mut Game, kind: &str| {
            let (id, m) = (g.nid(), mon_idx(kind));
            let mut e = Ent::new(id, EK::Mon(m), kind.into(), px + 2, py, MONS[m].hp);
            e.combat.target = g.ents[0].id;
            g.ents.push(e);
            id
        };
        let w = put(&mut g, "wolf");
        for _ in 0..90 {
            g.update(1.0 / 30.0);
        }
        let e = &g.ents[g.find(w).unwrap()];
        assert!(e.dist(px as f32, py as f32) > 4.0 && e.combat.target == 0);
        // and what does not go is stamped at
        g.ents.retain(|e| e.id != w);
        let o = put(&mut g, "orc");
        let hp = g.ents[g.find(o).unwrap()].hp;
        g.kick();
        let e = &g.ents[g.find(o).unwrap()];
        assert!(e.hp < hp && (e.dead || e.down_t > 0.0));
        assert!(g.mam.stamp > 0.0);
    }

    #[test]
    fn her_back_takes_a_load_to_market() {
        let mut g = game();
        g.mammoth_console("");
        g.pl.gold = 20_000;
        g.time = crate::sim::DAY * 3.05;
        let to_prov = |g: &mut Game, town: usize| {
            let i = (0..g.ents.len())
                .find(|&i| {
                    let (x, y) = g.ents[i].home;
                    matches!(g.ents[i].k, EK::Npc(V_PROV)) && g.map.trade_town(x, y) == Some(town)
                })
                .expect("a provisioner");
            let (x, y) = g.ents[i].tile();
            (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32 + 1.0);
            let id = g.ents[i].id;
            g.fetch_horse();
            g.ui_cmd(&format!("back:open:{id}"));
        };
        to_prov(&mut g, HARG);
        assert!(g.map.trade_town(HARGATH.0 + 5, HARGATH.1 + 5) == Some(HARG));
        g.ui_cmd("back:buy:furs:999");
        let n = g.mam.back.first().expect("nothing aboard").1;
        let v = g.mammoth_van(HARG);
        assert!(n > 5 && v.used() <= BACK + 0.01, "{n}: {}", v.used());
        assert_eq!(v.room(), BACK);
        let spent = 20_000 - g.pl.gold;
        to_prov(&mut g, TOWN);
        let gold = g.pl.gold;
        g.ui_cmd("back:sell");
        assert!(g.mam.back.is_empty());
        assert!(g.pl.gold > gold && g.pl.gold - gold > spent / 2);
        assert!(g.sim.economy.towns[TOWN].price[REDWARE] > 0.0);
        // and with nobody by, nothing is loaded
        g.pl.horse = None;
        g.ui_cmd("back:buy:bread:10");
        assert!(g.mam.back.is_empty());
    }
}
