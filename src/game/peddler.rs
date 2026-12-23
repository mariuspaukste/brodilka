//! The bone-peddler: a hooded figure with a lantern and a pack that clicks,
//! met on the roads of the wild by night.
//!
//! - **Where**: out on a road at night, away from the towns, now and then a
//!   lantern comes bobbing along it. One a night at most; gone at dawn, or
//!   when you leave the road far behind.
//! - **Wares**: grave dust (scattered on yourself, the dead do not smell you
//!   until dawn: the night sends none of them, and graves you rob seldom
//!   wake); a bane-lure (burnt, it calls your Nemesis to you, wherever you
//!   are); bloodmoss and nightshade; cure potions. He buys gems, and the
//!   skull of your bane.
use super::*;
use crate::sim::Sim;

/// Chance a night on the road brings him (checked once a night).
const MEET: f32 = 0.5;
/// He goes when the player is this far off.
const GONE_R: f32 = 35.0;

impl Game {
    /// The peddler in the world, if he is about.
    pub fn peddler(&self) -> Option<usize> {
        self.ents
            .iter()
            .position(|e| !e.dead && e.k == EK::Npc(V_PEDDLER))
    }

    /// Each frame: he comes along the road by night, and goes at dawn.
    pub(super) fn peddler_tick(&mut self) {
        if let Some(i) = self.peddler() {
            let gone =
                !self.evening() || self.ents[i].dist(self.ents[0].x, self.ents[0].y) > GONE_R;
            if gone {
                self.ents[i].dead = true;
                if self.win == Win::Ctx(self.ents[i].id) {
                    self.win = Win::None;
                }
            }
            return;
        }
        let day = Sim::day(self.time);
        if !self.exposed() || self.peddler_night == day || !self.evening() {
            return;
        }
        let (px, py) = self.ents[0].tile();
        if !self.map.road[idx(px, py)] {
            return;
        }
        self.peddler_night = day;
        if !self.rng.chance(MEET) {
            return;
        }
        // somewhere along the road ahead
        let spot = (0..80).find_map(|_| {
            let a = self.rng.f() * std::f32::consts::TAU;
            let d = self.rng.range(7, 11) as f32;
            let (x, y) = (
                px + (a.cos() * d).round() as i32,
                py + (a.sin() * d).round() as i32,
            );
            (inb(x, y)
                && self.map.road[idx(x, y)]
                && self.map.passable(x, y)
                && !self.map.homely(x, y))
            .then_some((x, y))
        });
        let Some((x, y)) = spot else { return };
        let id = self.nid();
        let vd = &VENDORS[V_PEDDLER];
        let name = format!("{} {}", self.rng.pick(vd.names), vd.title);
        let mut e = Ent::new(id, EK::Npc(V_PEDDLER), name, x, y, 500);
        e.look = self.rng.next_u32();
        e.ai_t = 2.0;
        self.ents.push(e);
        self.msg(
            "A lantern comes bobbing along the road in the dark: a hooded figure, bent under a pack that clicks like bones.",
            C_LORE,
        );
    }

    /// Grave dust used: the dead don't smell the player till dawn.
    pub(crate) fn use_grave_dust(&mut self) {
        if !self.pl.take(item_idx("gravedust"), 1) {
            return;
        }
        self.pl.dust_day = Some(Sim::day(self.time));
        self.msg(
            "Thou scatterest the grey dust over thy head and shoulders. It smells of the box. The dead will not know thee from their own until dawn.",
            C_SYS,
        );
        self.touch_ui();
    }

    /// Under grave dust tonight?
    pub fn dusted(&self) -> bool {
        self.pl.dust_day == Some(Sim::day(self.time)) && self.evening()
    }

    /// A bane-lure burnt: the Nemesis comes.
    pub(crate) fn burn_lure(&mut self) {
        if !self.pl.take(item_idx("banelure"), 1) {
            return;
        }
        let Some(name) = self.nemesis.as_ref().map(|n| n.name.clone()) else {
            self.msg(
                "The lure smoulders and stinks, and nothing answers. Nothing hunts thee by name.",
                C_SYS,
            );
            self.touch_ui();
            return;
        };
        if self.nemesis_ent().is_some() {
            self.msg(&format!("{name} is near already."), C_WARN);
            self.touch_ui();
            return;
        }
        let (x, y) = self.ents[0].tile();
        self.nemesis_summon(x, y);
        self.msg(
            &format!("The lure burns with a greasy smoke that drifts against the wind. Somewhere, {name} lifts its head. It is coming."),
            C_WARN,
        );
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    #[test]
    fn the_peddler_walks_the_night_road_and_his_wares_work() {
        let mut g = Game::new(1997);
        g.create("Crow", false, 0, "woodsman", [0, 0, 0]);
        // a road out in the wild, at night
        let at = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(_, y)| y < 200)
            .find(|&(x, y)| {
                g.map.road[idx(x, y)]
                    && g.map.passable(x, y)
                    && !g.map.homely(x, y)
                    && !g.map.guarded(x, y)
                    && g.map.outdoors(x, y)
            })
            .expect("a road");
        g.ents[0].x = at.0 as f32;
        g.ents[0].y = at.1 as f32;
        let mut met = false;
        for n in 0..12 {
            g.time = ((Sim::day(g.time) + 1) as f32 + 0.7) * DAY;
            let _ = n;
            g.peddler_tick();
            if g.peddler().is_some() {
                met = true;
                break;
            }
        }
        assert!(met, "met on the road some night");
        let i = g.peddler().unwrap();
        assert_eq!(g.wares(i)[0], "gravedust");
        // gone at dawn
        g.time = (Sim::day(g.time) as f32 + 0.1) * DAY;
        g.peddler_tick();
        assert!(g.peddler().is_none());
        // grave dust keeps the dead off for the night
        g.time = (Sim::day(g.time) as f32 + 0.7) * DAY;
        g.pl.add(Item::new(item_idx("gravedust"), 1));
        g.use_grave_dust();
        assert!(g.dusted());
        assert!((0..500).all(|_| g.pick_peril() != night::Peril::Dead));
        // a lure with no bane does nothing; with one, it comes
        g.pl.add(Item::new(item_idx("banelure"), 2));
        g.burn_lure();
        assert!(g.nemesis_ent().is_none());
        g.nemesis = Some(nemesis::Nemesis {
            mon: mon_idx("wolf"),
            name: "Gorak Red-Maw".into(),
            level: 1,
            gold: 0,
            haunt: (5, 5),
            traits: 0,
            hunt_t: 240.0,
            warned: false,
            sated: 0.0,
        });
        g.burn_lure();
        assert!(g.nemesis_ent().is_some());
    }
}
