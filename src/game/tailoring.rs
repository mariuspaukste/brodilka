//! Tailoring, as in Ultima Online. Scissors shear the farms' sheep for
//! wool (a sheep grows its fleece back in a while); with a sewing kit the
//! wool is spun into cloth, and cloth is cut into bandages or sewn into
//! robes. The skill decides whether the work comes out or is spoilt, and it
//! rises with the work. So the sheep feed the healer and dress the mage.
use super::*;

/// (what is made, how many, from what, how much of it, the skill ×10 where it starts)
pub const SEW: &[(&str, u32, &str, u32, i32)] = &[
    ("cloth", 1, "wool", 2, 0),
    ("bandage", 8, "cloth", 1, 0),
    ("robe", 1, "cloth", 8, 200),
];

/// Seconds before a shorn sheep has its fleece again.
pub const REGROW: f32 = 600.0;

impl Game {
    pub fn sew_chance(&self, min: i32) -> f32 {
        ((self.pl.skills[TAILORING] - min + 350) as f32 / 500.0).clamp(0.0, 0.98)
    }

    /// Scissors from the pack: shear the nearest sheep with a fleece.
    pub(crate) fn shear(&mut self) {
        if self.pl.ghost {
            return;
        }
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let sheep = self
            .ents
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                !e.dead
                    && matches!(e.k, EK::Mon(m) if MONS[m].id == "sheep")
                    && e.dist(px, py) <= 2.5
            })
            .min_by(|a, b| a.1.dist(px, py).total_cmp(&b.1.dist(px, py)))
            .map(|(i, e)| (i, e.id));
        let Some((i, id)) = sheep else {
            self.msg("There is no sheep near enough to shear.", C_WARN);
            return;
        };
        if self.shorn.iter().any(|s| s.0 == id) {
            self.msg("That sheep has already been shorn.", C_WARN);
            return;
        }
        self.shorn.push((id, REGROW));
        let n = 2 + self.rng.range(0, 2) as u32;
        self.pl.add(Item::new(item_idx("wool"), n));
        self.gain(TAILORING, self.pl.skills[TAILORING] < 300);
        self.ents[i].talk("*baa!*", 0xd8d0b8ff);
        self.msg(&format!("You shear the sheep and get {n} wool."), C_GOOD);
        self.touch_ui();
    }

    pub fn is_shorn(&self, id: u32) -> bool {
        self.shorn.iter().any(|s| s.0 == id)
    }

    pub(crate) fn fleece_tick(&mut self, dt: f32) {
        for s in self.shorn.iter_mut() {
            s.1 -= dt;
        }
        self.shorn.retain(|s| s.1 > 0.0);
    }

    /// Make one batch at the sewing kit.
    pub(crate) fn sew(&mut self, id: &str) {
        let Some(&(what, n, from, need, min)) = SEW.iter().find(|f| f.0 == id) else {
            return;
        };
        if self.pl.count(item_idx("sewingkit")) == 0 {
            self.msg("Thou needest a sewing kit.", C_WARN);
            return;
        }
        let src = item_idx(from);
        if self.pl.count(src) < need {
            self.msg(&format!("That wants {need} {}.", ITEMS[src].name), C_WARN);
            return;
        }
        let chance = self.sew_chance(min);
        if chance <= 0.0 {
            self.msg("Thou hast no idea how to make that.", C_WARN);
            return;
        }
        self.pl.take(src, need);
        self.gain(TAILORING, chance < 0.95);
        if self.rng.chance(chance) {
            let mut it = Item::new(item_idx(what), n);
            it.exc = n == 1 && what == "robe" && self.rng.chance(self.pl.sk(TAILORING) / 400.0);
            let fine = if it.exc { "fine " } else { "" };
            let label = if n > 1 {
                format!("{n} {}s", ITEMS[item_idx(what)].name)
            } else {
                format!("a {fine}{}", ITEMS[item_idx(what)].name)
            };
            self.pl.add(it);
            self.msg(&format!("You make {label}."), C_GOOD);
        } else {
            self.msg("The thread tangles. Thou hast spoilt it.", C_WARN);
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheep_to_robes() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        let (i, _) = g
            .ents
            .iter()
            .enumerate()
            .find(|(_, e)| matches!(e.k, EK::Mon(m) if MONS[m].id == "sheep"))
            .map(|(i, e)| (i, e.id))
            .expect("a sheep on some farm");
        let (sx, sy) = (g.ents[i].x, g.ents[i].y);
        g.ents[0].x = sx + 1.0;
        g.ents[0].y = sy;
        g.pl.add(Item::new(item_idx("scissors"), 1));
        g.shear();
        let w = g.pl.count(item_idx("wool"));
        assert!(w >= 2);
        // (the nearest sheep is shorn: another of the flock may stand nearer)
        let id = g.shorn.last().map(|s| s.0).expect("a sheep shorn");
        assert!(g.is_shorn(id));
        g.shear();
        assert_eq!(g.pl.count(item_idx("wool")), w, "no second fleece");
        g.fleece_tick(REGROW + 1.0);
        assert!(!g.is_shorn(id), "the fleece grows back");
        // wool to cloth to a robe and bandages
        g.pl.add(Item::new(item_idx("sewingkit"), 1));
        g.pl.add(Item::new(item_idx("wool"), 60));
        for _ in 0..30 {
            g.sew("cloth");
        }
        assert!(g.pl.count(item_idx("cloth")) >= 12);
        assert!(g.pl.skills[TAILORING] > 0);
        g.pl.skills[TAILORING] = 600;
        let b0 = g.pl.count(item_idx("bandage"));
        g.sew("bandage");
        let r0 = g.pl.count(item_idx("robe"));
        g.sew("robe");
        assert!(g.pl.count(item_idx("bandage")) > b0 || g.pl.count(item_idx("robe")) > r0);
    }
}
