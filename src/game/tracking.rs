//! Tracking, as in Ultima Online: the player reads the ground for the
//! creatures about them. The Tracking window lists what they find, nearest
//! first, each with which way it lies and how far; the skill decides how far
//! they can read and how much they notice (a hidden or a small creature is
//! harder to find). It rises with use. Tapping a row points a marker on the
//! ground the way to go.
use super::*;

impl Game {
    /// How the player reckons a fight with creature `i` would go, from its
    /// strength against theirs: an easy kill, a fair fight, dangerous, deadly.
    pub fn threat_word(&self, i: usize) -> &'static str {
        let Some(d) = self.ents[i].mon() else {
            return "";
        };
        if d.passive || d.domestic {
            return "harmless";
        }
        // the player's chance to hit and the blows each side lands, roughly
        let wd = self.pl.weapon_def();
        let bonus = self.player_attack_bonus(wd.skill);
        let hit = ((21 + bonus - Self::mon_ac(d)) as f32 / 20.0).clamp(0.05, 0.95);
        let mine = hit * ((wd.dmg.0 + wd.dmg.1) as f32 / 2.0) * (0.5 + self.pl.sk(TACTICS) / 100.0)
            / wd.speed.max(0.5);
        // a mage fights with spells: the best attack in their book
        let mag = self.pl.skills[MAGERY];
        let spells = SPELLS
            .iter()
            .enumerate()
            .filter(|(k, sp)| sp.hostile && self.pl.spells & (1 << k) != 0)
            .map(|(_, sp)| {
                let ok = ((mag - CIRCLE_MIN[sp.circle] + 200) as f32 / 400.0).clamp(0.0, 1.0);
                (sp.amt.0 + sp.amt.1) as f32 / 2.0 * (0.7 + mag as f32 / 1000.0 * 0.6) * ok / 2.5
            })
            .fold(0.0f32, f32::max);
        let mine = mine.max(spells);
        let theirs = ((d.dmg.0 + d.dmg.1) as f32 / 2.0) * 0.6 / d.speed.max(0.5)
            * if d.breath || !d.caster.is_empty() {
                1.6
            } else {
                1.0
            };
        // seconds each needs to bring the other down
        let me_down = self.ents[0].mhp as f32 / theirs.max(0.1);
        let it_down = self.ents[i].hp.max(1) as f32 / mine.max(0.1);
        match me_down / it_down {
            r if r > 4.0 => "an easy kill",
            r if r > 1.6 => "a fair fight",
            r if r > 0.7 => "dangerous",
            _ => "deadly",
        }
    }

    /// How far (in tiles) the player can read the ground.
    pub fn track_range(&self) -> f32 {
        12.0 + self.pl.skills[TRACKING] as f32 / 25.0
    }

    /// Read the ground: the creatures found, nearest first, as (entity
    /// index, distance).
    pub(crate) fn track(&mut self) -> Vec<(usize, f32)> {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let range = self.track_range();
        let sk = self.pl.skills[TRACKING];
        let mut found = vec![];
        for i in 1..self.ents.len() {
            let e = &self.ents[i];
            let EK::Mon(m) = e.k else {
                continue;
            };
            let d = e.dist(px, py);
            if e.dead || e.pet != 0 || e.tame() != 0 || d > range || !self.ent_visible(e) {
                continue;
            }
            let def = &MONS[m];
            // near and big creatures are easy to read; far and small ones
            // want skill
            let ease = 0.55 + sk as f32 / 1500.0 + (def.size - 1.0) * 0.2 - d / range * 0.4;
            if self.rng.chance(ease.clamp(0.1, 0.98)) {
                found.push((i, d));
            }
        }
        found.sort_by(|a, b| a.1.total_cmp(&b.1));
        self.gain(TRACKING, !found.is_empty());
        found
    }

    /// The Track command: read the ground and open the window.
    pub(crate) fn start_tracking(&mut self) {
        if self.pl.ghost {
            return;
        }
        let found = self.track();
        self.pl.tracked = found
            .iter()
            .map(|&(i, _)| self.ents[i].id)
            .take(12)
            .collect();
        if found.is_empty() {
            self.msg("You see no signs of any creature about.", C_SYS);
        }
        self.win = Win::Track;
        self.touch_ui();
    }

    /// A tracked creature picked: mark the way toward it.
    pub(crate) fn follow_track(&mut self, id: u32) {
        let Some(i) = self.find(id) else {
            self.msg("The trail has gone cold.", C_WARN);
            return;
        };
        let (x, y) = self.ents[i].tile();
        let nm = self.ents[i].name.clone();
        self.dest = Some((x, y));
        let dir = self.compass_to((x, y));
        self.msg(&format!("The trail of {nm} leads {dir}."), C_SYS);
        self.win = Win::None;
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_tells_what_is_about() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "ranger", [0, 0, 0]);
        g.pl.skills[TRACKING] = 1000;
        let (x, y) = g.ents[0].tile();
        let id = g.nid();
        g.ents.push(Ent::new(
            id,
            EK::Mon(mon_idx("wolf")),
            "a wolf".into(),
            x + 6,
            y,
            30,
        ));
        let mut seen = false;
        for _ in 0..5 {
            g.start_tracking();
            seen |= g.pl.tracked.contains(&id);
        }
        assert!(seen, "a master tracker finds the wolf");
        assert_eq!(g.win, Win::Track);
        assert!(g.ui_json().contains("east"));
        let h = g.hud_json();
        assert!(
            h.contains("\"track\":true") && h.contains("\"hide\":"),
            "{h}"
        );
        let w = g.find(id).unwrap();
        assert!(!g.threat_word(w).is_empty());
        let did = g.nid();
        g.ents.push(Ent::new(
            did,
            EK::Mon(mon_idx("dragon")),
            "a dragon".into(),
            x + 9,
            y,
            650,
        ));
        let dr = g.ents.len() - 1;
        assert_eq!(g.threat_word(dr), "deadly", "a beginner and a dragon");
        g.follow_track(id);
        assert_eq!(g.dest, Some((x + 6, y)));
    }
}
