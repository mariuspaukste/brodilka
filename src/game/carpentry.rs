//! Carpentry, as in Ultima Online: with a saw (from the provisioner) a
//! woodworker turns logs into furniture, and furnishes their own house with
//! it. Use a piece of furniture from the pack inside the house and it is
//! set down on the floor beside you; the carpentry window can take it all
//! up again. The skill decides whether the wood is shaped or spoilt, and it
//! rises with the work. Placed furniture is saved with the house.
use super::*;

/// (item, what it stands as, logs, the skill ×10 where it starts)
pub const JOINERY: &[(&str, u8, u32, i32)] = &[
    ("f_stool", O_STOOL, 3, 0),
    ("f_chair", O_CHAIR, 5, 100),
    ("f_table", O_TABLE, 8, 200),
    ("f_shelf", O_SHELF, 10, 300),
    ("f_dresser", O_DRESSER, 12, 400),
    ("f_desk", O_DESK, 12, 500),
    ("f_wardrobe", O_WARDROBE, 14, 550),
    ("f_rack", O_RACK, 10, 650),
];

impl Game {
    pub fn joinery_chance(&self, min: i32) -> f32 {
        ((self.pl.skills[CARPENTRY] - min + 350) as f32 / 500.0).clamp(0.0, 0.97)
    }

    pub(crate) fn join(&mut self, id: &str) {
        let Some(&(what, _, logs, min)) = JOINERY.iter().find(|j| j.0 == id) else {
            return;
        };
        if self.pl.count(item_idx("saw")) == 0 {
            self.msg("Thou needest a saw.", C_WARN);
            return;
        }
        let log = item_idx("logs");
        if self.pl.count(log) < logs {
            self.msg(&format!("That wants {logs} logs."), C_WARN);
            return;
        }
        let chance = self.joinery_chance(min);
        if chance <= 0.0 {
            self.msg("Thou hast no idea how to make that.", C_WARN);
            return;
        }
        self.pl.take(log, logs);
        self.gain(CARPENTRY, chance < 0.95);
        self.sfx_me(sfx::S_CHOP);
        if self.rng.chance(chance) {
            self.pl.add(Item::new(item_idx(what), 1));
            self.msg(
                &format!("You make a {}.", ITEMS[item_idx(what)].name),
                C_GOOD,
            );
        } else {
            self.msg("The wood splits. Thou hast spoilt it.", C_WARN);
        }
        self.touch_ui();
    }

    /// A piece of furniture used from the pack: set it down beside the
    /// player in their own house.
    pub(crate) fn set_down(&mut self, id: &str) {
        let Some(&(_, o, _, _)) = JOINERY.iter().find(|j| j.0 == id) else {
            return;
        };
        let Some(home) = self.pl.house else {
            self.msg("Thou hast no house to furnish.", C_WARN);
            return;
        };
        if !self.in_own_house() {
            self.msg("Set it down inside thine own house.", C_WARN);
            return;
        }
        let (px, py) = self.ents[0].tile();
        // the floor about the player, inside, clear, and not by the door
        let face = DIRS[self.ents[0].dir8 as usize % 8];
        let mut spots: Vec<(i32, i32)> = vec![(px + face.0, py + face.1)];
        spots.extend(DIRS.iter().map(|d| (px + d.0, py + d.1)));
        // (never in a doorway's way)
        let spot = spots.into_iter().find(|&(x, y)| {
            self.map.in_house(home, x, y)
                && !DIRS
                    .iter()
                    .any(|d| self.map.obj(x + d.0, y + d.1) == O_DOOR)
                && self.map.obj(x, y) == O_NONE
                && !self.occupied(x, y, 0)
        });
        let Some((x, y)) = spot else {
            self.msg("There is no room for it here.", C_WARN);
            return;
        };
        if !self.pl.take(item_idx(id), 1) {
            return;
        }
        self.put_furniture(x, y, o);
        self.pl.furniture.push((x, y, o));
        self.msg(
            &format!("You set down the {}.", ITEMS[item_idx(id)].name),
            C_SYS,
        );
        self.touch_ui();
    }

    fn put_furniture(&mut self, x: i32, y: i32, o: u8) {
        let i = idx(x, y);
        self.map.o[i] = o;
        self.map.style[i] |= FACE_S;
        if blocks(o) {
            self.map.reach[i] = false;
        }
    }

    /// Take up all the furniture the player has set down, back into the pack.
    pub(crate) fn take_up_furniture(&mut self) {
        let placed = std::mem::take(&mut self.pl.furniture);
        if placed.is_empty() {
            self.msg("Thou hast set down no furniture.", C_SYS);
            return;
        }
        for (x, y, o) in placed {
            let i = idx(x, y);
            if self.map.o[i] == o {
                self.map.o[i] = O_NONE;
                self.map.reach[i] = true;
            }
            if let Some(j) = JOINERY.iter().find(|j| j.1 == o) {
                self.pl.add(Item::new(item_idx(j.0), 1));
            }
        }
        self.msg("You take up thy furniture and pack it away.", C_SYS);
        self.touch_ui();
    }

    /// After a load: the furniture back where it stood.
    pub(crate) fn refurnish(&mut self) {
        for (x, y, o) in self.pl.furniture.clone() {
            if inb(x, y) && self.map.obj(x, y) == O_NONE {
                self.put_furniture(x, y, o);
            }
        }
    }
}

pub fn furniture_line(f: &[(i32, i32, u8)]) -> String {
    f.iter()
        .map(|(x, y, o)| format!("{x}:{y}:{o}"))
        .collect::<Vec<_>>()
        .join(";")
}

pub fn load_furniture(v: &str) -> Vec<(i32, i32, u8)> {
    v.split(';')
        .filter_map(|p| {
            let n: Vec<i32> = p.split(':').filter_map(|x| x.parse().ok()).collect();
            (n.len() == 3 && JOINERY.iter().any(|j| j.1 as i32 == n[2]))
                .then(|| (n[0], n[1], n[2] as u8))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_house_furnished_and_saved() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "woodsman", [0, 0, 0]);
        g.pl.add(Item::new(item_idx("saw"), 1));
        g.pl.add(Item::new(item_idx("logs"), 300));
        g.pl.add(Item::new(item_idx("logs"), 900));
        // (a novice spoils a good many: keep at it till four come out, and
        // something has been learnt by it)
        for _ in 0..160 {
            if g.pl.count(item_idx("f_stool")) >= 4 && g.pl.skills[CARPENTRY] > 0 {
                break;
            }
            g.join("f_stool");
        }
        assert!(g.pl.count(item_idx("f_stool")) >= 4);
        assert!(g.pl.skills[CARPENTRY] > 0);
        // a house, and the player inside it
        g.pl.add(Item::new(item_idx("deed"), 1));
        let spot = (0..crate::world::N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(_, y)| y < 200)
            .find(|&(x, y)| g.map.house_fits(x - 4, y - crate::world::house::PLOT_H - 1))
            .expect("somewhere to build");
        g.ents[0].x = spot.0 as f32;
        g.ents[0].y = spot.1 as f32;
        g.use_deed();
        let (bx, by) = g.pl.house.unwrap();
        // in the hall, by the supper table
        g.ents[0].x = (bx + 6) as f32;
        g.ents[0].y = (by + 8) as f32;
        let n = g.pl.count(item_idx("f_stool"));
        g.set_down("f_stool");
        assert_eq!(g.pl.count(item_idx("f_stool")), n - 1);
        assert_eq!(g.pl.furniture.len(), 1);
        let (fx, fy, fo) = g.pl.furniture[0];
        assert_eq!(g.map.obj(fx, fy), fo);
        // saved, and back on load
        let s = g.save();
        let mut h = Game::new(1997);
        assert!(h.load(&s));
        assert_eq!(h.map.obj(fx, fy), O_STOOL);
        // taken up again
        g.take_up_furniture();
        assert_eq!(g.map.obj(fx, fy), O_NONE);
        assert_eq!(g.pl.count(item_idx("f_stool")), n);
    }
}
