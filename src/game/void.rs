//! The moongates and the Ethereal Void (`world/void.rs` makes it).
//!
//! - **The gates** come in pairs (`Map::gates`; `world/realms.rs` sets
//!   those between the realms of the land): step into one and you come out
//!   beside the other, on horseback or on foot, alive or a ghost. The ring of
//!   standing stones east of the town that leads into the Void opens only at
//!   night, and so do the tropics' and the desert's gates into it; by day
//!   the stones stand silent. Every other gate never closes. The Isle of the
//!   Gate in the Void is the crossroads: a gate there to every realm.
//! - **Only the player's realm is seen**: `seen` and `view_realm` keep the
//!   renderer, the radar and the map to it.
//! - **In the Void** there is no weather and no day: a cold violet starlight
//!   all the while. Coming to an isle is told in the journal.
//!
//! Nothing here is saved but where the player stands.
use super::*;

/// the light of the Void: how dark, and its colour (as `daylight`)
pub const VOID_LIGHT: (f32, u32) = (0.38, 0x3a1868ff);

impl Game {
    /// Is the player out in the Ethereal Void?
    pub fn in_void(&self) -> bool {
        let (x, y) = self.ents[0].tile();
        self.map.in_void(x, y)
    }

    /// Is the moongate at `gates[k]` open? The gates on the land that lead
    /// into the Void (the ring of stones by the town, and those in the
    /// tropics and the desert) open only at night; every other gate, the
    /// Void's own and those between the realms of the land, never closes.
    pub fn gate_open(&self, k: usize) -> bool {
        let (gx, gy) = self.map.gates[k];
        let into_void = !self.map.in_void(gx, gy) && self.map.gate_leads_to(k) == R_VOID;
        !into_void || self.daylight().0 > 0.3
    }

    /// The realm the player stands in: only it is drawn and mapped.
    pub fn view_realm(&self) -> u8 {
        let (x, y) = self.ents[0].tile();
        self.map.realm(x, y)
    }

    /// Is tile (x, y) on the map and in the player's realm, so drawn?
    pub fn seen(&self, x: i32, y: i32) -> bool {
        inb(x, y) && self.map.realm(x, y) == self.view_realm()
    }

    /// The light the player sees by: the hour's on the land, starlight in
    /// the Void.
    pub fn view_light(&self) -> (f32, u32) {
        if let Some(l) = self.under_light() {
            l
        } else if self.in_void() {
            VOID_LIGHT
        } else {
            self.eclipsed(self.daylight())
        }
    }

    pub(super) fn void_tick(&mut self) {
        let (x, y) = self.ents[0].tile();
        // a new realm: the radar and the map show it, and only it
        if self.map.realm(x, y) != self.mini_realm {
            self.build_minimap();
            self.mini_ver += 1;
        }
        // the isles, by name, as you come to them
        let isle = if self.map.in_void(x, y) {
            self.map.isle_at(x, y)
        } else {
            None
        };
        if isle != self.isle_seen {
            if let Some(k) = isle {
                let name = self.map.isles[k].name;
                self.msg(&format!("You come to {name}."), C_LORE);
            }
            self.isle_seen = isle;
        }
        // into a gate: wait till they stand in it
        let at = (self.ents[0].fl == 0)
            .then(|| self.map.gates.iter().position(|&g| g == (x, y)))
            .flatten();
        let Some(k) = at else {
            self.gate_seen = false;
            return;
        };
        let p = &self.ents[0];
        if p.dist(x as f32, y as f32) > 0.3 {
            return;
        }
        if !self.gate_open(k) {
            if !self.gate_seen {
                self.msg(
                    "The stones stand silent. Their gate opens only under the night sky.",
                    C_SYS,
                );
                self.gate_seen = true;
            }
            return;
        }
        self.through_gate(k);
    }

    /// Carry the player through the gate at `gates[k]` to its pair, and set
    /// them down beside it.
    pub fn through_gate(&mut self, k: usize) {
        let (gx, gy) = self.map.gates[k ^ 1];
        let out = [
            (0, 1),
            (1, 0),
            (-1, 0),
            (0, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ]
        .into_iter()
        .map(|(dx, dy)| (gx + dx, gy + dy))
        .find(|&(x, y)| self.map.passable(x, y) && !self.occupied(x, y, 0))
        .unwrap_or((gx, gy + 1));
        self.cancel_activity();
        self.sfx_me(sfx::S_GATE);
        self.fold_boat();
        let followers: Vec<usize> = self
            .pets()
            .into_iter()
            .filter(|&i| self.ents[i].pet == pets::P_FOLLOW)
            .collect();
        let p = &mut self.ents[0];
        let from = (p.x, p.y);
        p.x = out.0 as f32;
        p.y = out.1 as f32;
        p.path.clear();
        p.combat.target = 0;
        self.pl.chase = false;
        self.pl.pending = Pending::None;
        self.snap_camera();
        // followers go through at the player's heel
        for i in followers {
            self.heel(i);
        }
        for (x, y) in [from, (out.0 as f32, out.1 as f32)] {
            self.fx.push(Fx {
                kind: FX_RES,
                x0: x,
                y0: y,
                x1: x,
                y1: y,
                tgt: 0,
                t: 0.0,
                dur: 1.2,
                dmg: 0,
                by_player: true,
            });
        }
        self.isle_seen = None;
        self.gate_seen = true;
        let to = self.map.gate_leads_to(k);
        if to == R_VOID {
            self.msg(
                "The gate takes you. You stand among the stars, in the Ethereal Void.",
                C_LORE,
            );
        } else {
            let name = crate::pack::t(REALM_NAMES[to as usize]);
            self.msg(
                &format!("The gate takes you, and sets you down in {name}."),
                C_LORE,
            );
        }
        if self.mini_realm != to {
            self.build_minimap();
            self.mini_ver += 1;
        }
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::DAY;

    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 30.0) as i32 {
            g.update(1.0 / 30.0);
        }
    }

    #[test]
    fn the_moongate_opens_at_night_and_carries_you_there_and_back() {
        let mut g = Game::new(1997);
        g.create("Wanderer", false, 0, "warrior", [0, 0, 0]);
        g.ents[0].hp = 5000;
        g.ents[0].mhp = 5000;
        let (land, gate) = (g.map.gates[0], g.map.gates[1]);
        // by day the stones stand silent
        g.time = 0.2 * DAY;
        assert!(!g.gate_open(0) && g.gate_open(1));
        g.ents[0].x = land.0 as f32;
        g.ents[0].y = land.1 as f32 + 2.0;
        g.ents[0].path.clear();
        g.snap_camera();
        assert!(g.walk_to(land.0, land.1, 0));
        run(&mut g, 3.0);
        assert_eq!(g.ents[0].tile(), land);
        assert!(!g.in_void());
        assert!(g.journal.iter().any(|j| j.1.contains("stand silent")));
        // at night it opens and takes them into the Void
        g.time = 0.75 * DAY;
        assert!(g.gate_open(0));
        run(&mut g, 0.5);
        assert!(g.in_void(), "not carried across: at {:?}", g.ents[0].tile());
        let (x, y) = g.ents[0].tile();
        assert!((x - gate.0).abs() <= 1 && (y - gate.1).abs() <= 1);
        assert_eq!(g.view_light(), VOID_LIGHT);
        // no weather out here
        assert_eq!(g.weather_word(), "");
        // and back again
        assert!(g.walk_to(gate.0, gate.1, 0));
        run(&mut g, 3.0);
        assert!(!g.in_void());
        let (x, y) = g.ents[0].tile();
        assert!((x - land.0).abs() <= 1 && (y - land.1).abs() <= 1);
    }

    #[test]
    fn the_gates_between_the_realms_stand_open_by_day() {
        let mut g = Game::new(1997);
        g.create("Wanderer", false, 0, "warrior", [0, 0, 0]);
        g.ents[0].hp = 5000;
        g.ents[0].mhp = 5000;
        g.time = 0.2 * DAY;
        assert_eq!(g.view_realm(), R_NORTH);
        // the North's map shows none of the tropics
        let (kx, ky, _, _) = KANAK;
        assert_eq!(g.mini[idx(kx, ky) * 4 + 3], 0);
        assert!(!g.seen(kx, ky));
        let (north, south) = (g.map.gates[2], g.map.gates[3]);
        assert!(g.gate_open(2) && g.gate_open(3));
        g.ents[0].x = north.0 as f32;
        g.ents[0].y = north.1 as f32 + 2.0;
        g.ents[0].path.clear();
        g.snap_camera();
        assert!(g.walk_to(north.0, north.1, 0));
        run(&mut g, 3.0);
        assert_eq!(g.view_realm(), R_TROPICS, "at {:?}", g.ents[0].tile());
        let (x, y) = g.ents[0].tile();
        assert!((x - south.0).abs() <= 1 && (y - south.1).abs() <= 1);
        assert!(g.journal.iter().any(|j| j.1.contains("the Tropics")));
        // now the map is the tropics', and the town is unseen
        let (sx, sy) = g.map.start;
        assert_eq!(g.mini_realm, R_TROPICS);
        assert_eq!(g.mini[idx(sx, sy) * 4 + 3], 0);
        assert!(g.mini[idx(kx, ky) * 4 + 3] > 0);
        assert!(g.seen(kx, ky) && !g.seen(sx, sy));
        // nobody in the North is drawn
        assert!((1..g.ents.len()).all(|i| {
            let (ex, ey) = g.ents[i].tile();
            g.map.realm(ex, ey) == R_TROPICS || !g.ent_visible(&g.ents[i])
        }));
    }

    #[test]
    fn the_void_has_its_dwellers_and_they_count_for_no_site() {
        let mut g = Game::new(42);
        g.create("Wanderer", false, 0, "warrior", [0, 0, 0]);
        let void: Vec<usize> = (1..g.ents.len())
            .filter(|&i| {
                let (x, y) = g.ents[i].tile();
                // (Asterhal's people aside)
                g.map.in_void(x, y) && !g.map.in_astra(x, y)
            })
            .collect();
        assert!(void.len() >= 10, "{}", void.len());
        for &i in &void {
            let EK::Mon(m) = g.ents[i].k else {
                panic!("not a monster")
            };
            assert!(of_the_void(MONS[m].id));
        }
        let before = g.sim.sites.iter().map(|s| s.strength).collect::<Vec<_>>();
        let i = void[0];
        let hp = g.ents[i].hp;
        g.damage(i, hp + 1, true);
        let after = g.sim.sites.iter().map(|s| s.strength).collect::<Vec<_>>();
        assert_eq!(before, after);
    }
}
