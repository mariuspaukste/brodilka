//! War elephants: the mahout in Suryagarh's elephant yard, the Raja's
//! tuskers standing there in their war-cloth, and the one the player may
//! buy and ride (`bake/elephant.rs` draws a rider on its neck).
//!
//! A ridden elephant is the player's steed as a horse is (`Steed`), kept in
//! the same ways: it follows when left, and the mahout's boy fetches it. It
//! goes slower than a horse at the gallop, but it is not easily thrown: a
//! blow must be twice as heavy to unseat its rider, and it does not stumble
//! in the dark. The mahout takes a horse in part payment.
use super::*;

/// what the Raja's stables give for a horse, against an elephant's price
pub const HORSE_TRADE: i64 = 250;
/// how much faster than a man on foot a rider goes: a horse, an elephant
pub const ELEPHANT_RIDE: f32 = 1.25;

impl Game {
    /// Is the player's steed an elephant?
    pub fn on_elephant(&self) -> bool {
        self.pl.horse.as_ref().is_some_and(|h| h.elephant)
    }

    /// What the player calls their steed: "horse" or "elephant".
    pub fn steed_word(&self) -> &'static str {
        if self.on_mammoth() {
            "mammoth"
        } else if self.on_elephant() {
            "elephant"
        } else {
            "horse"
        }
    }

    /// The one who keeps the player's steed and can fetch it: the
    /// stablemaster's lad, or the mahout's boy.
    pub fn steed_keeper(&self) -> usize {
        if self.on_elephant() {
            V_MAHOUT
        } else {
            V_STABLE
        }
    }

    /// Put a steed of the player's (or, `tame` 2, of the Raja's) in the
    /// world: a horse, or an elephant in its war-cloth. Returns its index.
    pub fn spawn_steed(&mut self, x: i32, y: i32, st: &Steed) -> usize {
        if !st.elephant {
            return self.spawn_horse(x, y, &st.name, st.coat);
        }
        let kind = if st.mammoth { "mammoth" } else { "elephant" };
        self.spawn_tusker_of(kind, x, y, &st.name, 1)
    }

    /// A tame tusker at (x, y): the player's (`tame` 1) or the Raja's (2).
    pub fn spawn_tusker(&mut self, x: i32, y: i32, name: &str, tame: u8) -> usize {
        self.spawn_tusker_of("elephant", x, y, name, tame)
    }
    pub(super) fn spawn_tusker_of(
        &mut self,
        kind: &str,
        x: i32,
        y: i32,
        name: &str,
        tame: u8,
    ) -> usize {
        let id = self.nid();
        let mi = mon_idx(kind);
        let mut e = Ent::new(id, EK::Mon(mi), name.to_string(), x, y, MONS[mi].hp);
        e.horse = Some(Horse { tame, coat: 0 });
        // a bull (`elephant::kind_of`)
        e.look = self.rng.next_u32() & !3;
        e.home = (x, y);
        e.ai_t = self.rng.f() * 2.0;
        self.ents.push(e);
        self.ents.len() - 1
    }

    /// Is this one of the tame tuskers, the player's or the Raja's?
    pub fn is_tusker(&self, i: usize) -> bool {
        self.ents[i].tame() != 0
            && matches!(self.ents[i].k, EK::Mon(m) if matches!(MONS[m].id, "elephant" | "mammoth"))
    }

    /// The mahout sells a tusker: a horse, if the player has one, goes to
    /// the Raja's stables in part payment. Returns whether it was bought.
    pub fn buy_elephant(&mut self, price: i64) -> bool {
        if self.on_elephant() {
            let m = if self.on_mammoth() {
                "The mahout looks at thy mammoth, and at his elephants, and shakes his head."
            } else {
                "Thou hast an elephant already. One is as much as any man can feed."
            };
            self.msg(m, C_WARN);
            return false;
        }
        if self.pl.riding {
            self.msg("Get down from thy horse first.", C_WARN);
            return false;
        }
        let trade = self.pl.horse.is_some();
        let cost = if trade {
            (price - HORSE_TRADE).max(0)
        } else {
            price
        };
        if self.pl.gold < cost {
            self.msg("Thou canst not afford that.", C_WARN);
            return false;
        }
        self.pl.gold -= cost;
        if let Some(old) = self.pl.horse.take() {
            if let Some(i) = self.my_horse() {
                self.ents.remove(i);
            }
            self.msg(
                &format!(
                    "The mahout's boy leads {} away to the Raja's stables, in part payment.",
                    old.name
                ),
                C_SYS,
            );
        }
        self.msg(&format!("You buy a war elephant for {cost} gold."), C_GOLD);
        self.sfx_me(sfx::S_COIN);
        let name =
            ELEPHANT_NAMES[self.rng.range(0, ELEPHANT_NAMES.len() as i32 - 1) as usize].to_string();
        let st = Steed {
            name: name.clone(),
            coat: 0,
            elephant: true,
            mammoth: false,
        };
        self.pl.horse = Some(st.clone());
        let (px, py) = self.ents[0].tile();
        let (x, y) = self.map.nearest_open(px + 1, py + 1, 3).unwrap_or((px, py));
        self.spawn_steed(x, y, &st);
        self.msg(
            &format!(
                "The mahout leads out {name}, in the Raja's red. Tap thy elephant to climb up; tap thyself to get down."
            ),
            C_GOOD,
        );
        true
    }

    /// The Raja's tuskers in Suryagarh's elephant yard.
    pub(super) fn raise_pilkhana(&mut self) {
        let yard = self.map.pilkhana.clone();
        for (k, (x, y)) in yard.into_iter().enumerate() {
            let (x, y) = self.map.nearest_open(x, y, 2).unwrap_or((x, y));
            let name = format!("{} of the Raja's stables", ELEPHANT_NAMES[(k + 3) % 8]);
            let i = self.spawn_tusker(x, y, &name, 2);
            self.ents[i].dir8 = (k as u8 * 4 + 1) % 8;
            self.ents[i].anim.vdir = self.ents[i].dir8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game with the player by the mahout, with gold to spend.
    fn by_the_mahout() -> Game {
        let mut g = Game::new(1997);
        g.create("Rider", false, 0, "warrior", [0, 0, 0]);
        let i = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_MAHOUT))
            .expect("no mahout");
        let (x, y) = g.ents[i].tile();
        g.ents[0].x = x as f32 + 1.0;
        g.ents[0].y = y as f32;
        g.pl.gold = 5000;
        g.update(1.0 / 30.0);
        g
    }

    #[test]
    fn suryagarh_has_a_mahout_and_the_rajas_tuskers() {
        let g = by_the_mahout();
        let raja: Vec<&Ent> = g
            .ents
            .iter()
            .filter(|e| e.tame() == 2 && matches!(e.k, EK::Mon(m) if MONS[m].id == "elephant"))
            .collect();
        assert_eq!(raja.len(), 2);
        for e in raja {
            let (x, y) = e.tile();
            assert!(g.map.in_raj(x, y), "{} at {x},{y}", e.name);
        }
        assert_eq!(VENDORS[V_MAHOUT].sells, &["elephant"]);
    }

    #[test]
    fn buy_ride_and_get_down_from_a_war_elephant() {
        let mut g = by_the_mahout();
        // a horse is taken in part payment
        g.lead_out_horse(0);
        let gold = g.pl.gold;
        let price = ITEMS[item_idx("elephant")].price as i64;
        assert!(g.buy_elephant(price));
        assert_eq!(g.pl.gold, gold - (price - HORSE_TRADE));
        assert!(g.on_elephant());
        assert!(!g.ents.iter().any(|e| g.is_horse_ent(e) && e.tame() == 1));
        let i = g.my_horse().expect("no elephant led out");
        assert!(g.is_tusker(i));
        // up onto its neck
        let (x, y) = g.ents[i].tile();
        g.ents[0].x = x as f32 + 1.0;
        g.ents[0].y = y as f32;
        g.mount(i);
        assert!(g.pl.riding);
        let look = g.look_for(0).unwrap();
        assert!(look.on_elephant && look.mount != 0);
        // a blow that would throw a horseman does not throw it
        let mhp = g.ents[0].mhp;
        for _ in 0..20 {
            g.pl.steady_t = 0.0;
            g.ents[0].hp = mhp;
            g.damage_player_for_test(mhp * 25 / 100);
        }
        assert!(g.pl.riding, "thrown from an elephant by a middling blow");
        // and down again: it stands where the rider was
        g.dismount();
        assert!(!g.pl.riding);
        let i = g.my_horse().unwrap();
        assert!(g.is_tusker(i));
        // only one
        assert!(!g.buy_elephant(price));
    }

    #[test]
    fn a_war_elephant_is_saved_and_loaded() {
        let mut g = by_the_mahout();
        let price = ITEMS[item_idx("elephant")].price as i64;
        assert!(g.buy_elephant(price));
        let i = g.my_horse().unwrap();
        g.mount(i);
        let s = g.save();
        let mut h = Game::new(1997);
        h.load(&s);
        assert!(h.pl.riding && h.on_elephant());
        assert_eq!(h.pl.horse, g.pl.horse);
        g.dismount();
        let s = g.save();
        let mut h = Game::new(1997);
        h.load(&s);
        assert!(!h.pl.riding && h.on_elephant());
        let i = h.my_horse().expect("the elephant is not where it was left");
        assert!(h.is_tusker(i));
    }
}
