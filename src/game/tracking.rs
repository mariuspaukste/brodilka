//! Tracking, as in Ultima Online: the player reads the ground for the
//! creatures about them. The Tracking window lists what they find, nearest
//! first, each with which way it lies and how far; the skill decides how far
//! they can read and how much they notice (a hidden or a small creature is
//! harder to find). It rises with use. Tapping a row points a marker on the
//! ground the way to go.
use super::*;

impl Game {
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
        g.follow_track(id);
        assert_eq!(g.dest, Some((x + 6, y)));
    }
}
