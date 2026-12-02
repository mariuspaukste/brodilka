//! Asterhal, the city of the star-folk: an isle of the Ethereal Void apart
//! from the others, joined to them by no starway, only by a moongate of its
//! own on the Isle of the Gate.
//!
//! The star-folk are tall and pale, silver-haired and robed in the blue of
//! the deep sky. Their halls are of the same pale stone as the elves', set
//! round a plaza with an orrery and a fountain that runs with starlight;
//! there are a starwright for scrolls and reagents, a healer, a provisioner
//! and an inn, wardens at the gate and townsfolk about the plaza. Nothing
//! hunts there.
//!
//! It is made after the rest of the Void, from its own stream of chance, so
//! a seed's world is otherwise as it always was.

use super::*;

/// Asterhal's isle: centre and half-widths
const CITY: (i32, i32) = (17, 464);
const RX: i32 = 15;
const RY: i32 = 14;
/// where its gate stands on the Isle of the Gate, from the isle's middle
/// (clear of the starways, with a short way of its own out to it)
const HUB_AT: (i32, i32) = (-7, -6);

impl Map {
    /// In Asterhal (its isle).
    pub fn in_astra(&self, x: i32, y: i32) -> bool {
        let (x0, y0, x1, y1) = self.astra;
        x1 > x0 && x >= x0 && y >= y0 && x < x1 && y < y1
    }

    /// Raise Asterhal's isle and build the city on it, and set its gate and
    /// the one to it at the crossroads.
    pub(super) fn star_city(&mut self, seed: u32) {
        let (cx, cy) = CITY;
        let (x0, y0, x1, y1) = (cx - RX, cy - RY, cx + RX + 1, cy + RY + 1);
        self.astra = (x0, y0, x1, y1);
        // the isle: an oval of pale stone, its rim a little ragged
        for y in y0 - 2..y1 + 2 {
            for x in x0 - 2..x1 + 2 {
                if !inb(x, y) || y < VOID_Y0 {
                    continue;
                }
                let (dx, dy) = ((x - cx) as f32 / RX as f32, (y - cy) as f32 / RY as f32);
                let d = (dx * dx + dy * dy).sqrt();
                let edge = 1.0 + 0.12 * (fbm(x as f32 / 4.0, y as f32 / 4.0, seed ^ 0xa57e) - 0.5);
                if d <= edge {
                    self.ground_void(x, y);
                    self.o[idx(x, y)] = O_NONE;
                }
            }
        }
        // the halls: two rows either side of the plaza
        let first = self.buildings.len();
        for (bx, by, v) in [
            (cx - 13, cy - 11, V_MAGE),
            (cx + 5, cy - 11, V_HEALER),
            (cx - 13, cy + 1, V_PROV),
            (cx + 5, cy + 1, V_BARKEEP),
        ] {
            self.building(bx, by, WALL_ELVEN, v);
        }
        // the plaza: flagged, an orrery at its head, the fountain in the
        // middle, lamps at its corners, crystals growing at the rim
        for y in cy - 10..=cy + 12 {
            for x in cx - 4..=cx + 4 {
                if self.t[idx(x, y)] == T_ASTRAL {
                    self.t[idx(x, y)] = T_COBBLE;
                }
            }
        }
        self.o[idx(cx, cy - 8)] = O_ORRERY;
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            self.o[idx(cx - 1 + dx, cy - 2 + dy)] = O_FOUNTAIN;
        }
        for (dx, dy) in [(-4, -10), (4, -10), (-4, 4), (4, 4), (-4, 11), (4, 11)] {
            self.o[idx(cx + dx, cy + dy)] = O_LAMP;
        }
        for (dx, dy) in [(-3, -6), (3, -6), (-3, 2), (3, 2)] {
            self.o[idx(cx + dx, cy + dy)] = O_STATUE;
        }
        let mut rng = Rng::new(seed as u64 ^ 0xa57e_0c17);
        for _ in 0..40 {
            let a = rng.f() * std::f32::consts::TAU;
            let k = 0.82 + rng.f() * 0.12;
            let x = cx + (a.cos() * RX as f32 * k).round() as i32;
            let y = cy + (a.sin() * RY as f32 * k).round() as i32;
            if inb(x, y)
                && self.t[idx(x, y)] == T_ASTRAL
                && self.o[idx(x, y)] == O_NONE
                && self.bld_free(x, y)
                && DIRS
                    .iter()
                    .all(|&(dx, dy)| self.obj(x + dx, y + dy) == O_NONE)
            {
                self.o[idx(x, y)] = O_CRYSTAL;
                self.style[idx(x, y)] = rng.range(0, 3) as u8;
            }
        }
        // the gate home, at the foot of the plaza, and the one to it at the
        // crossroads
        let home = (cx, cy + 9);
        self.o[idx(home.0, home.1)] = O_MOONGATE;
        let (gx, gy) = (self.isles[0].x, self.isles[0].y);
        let (hx, hy) = (gx + HUB_AT.0, gy + HUB_AT.1);
        let steps = HUB_AT.0.abs().max(HUB_AT.1.abs()) * 2;
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let x = (gx as f32 + HUB_AT.0 as f32 * t).round() as i32;
            let y = (gy as f32 + HUB_AT.1 as f32 * t).round() as i32;
            for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, y) = (x + ox, y + oy);
                self.ground_void(x, y);
                if self.o[idx(x, y)] != O_MOONGATE && self.o[idx(x, y)] != O_ANKH {
                    self.o[idx(x, y)] = O_NONE;
                }
                self.reach[idx(x, y)] = true;
            }
        }
        for yy in hy - 1..=hy + 1 {
            for xx in hx - 1..=hx + 1 {
                self.ground_void(xx, yy);
                self.o[idx(xx, yy)] = O_NONE;
                self.reach[idx(xx, yy)] = true;
            }
        }
        self.o[idx(hx, hy)] = O_MOONGATE;
        self.gates.push((hx, hy));
        self.gates.push(home);
        // its people: folk about the plaza, wardens by the gate
        for (dx, dy) in [(-2, -5), (2, -4), (-2, 6), (3, 7)] {
            self.npcs.push((V_FOLK, cx + dx, cy + dy));
        }
        for dx in [-2, 2] {
            self.npcs.push((V_GUARD, cx + dx, cy + 10));
        }
        self.pois.push(("Asterhal", cx, cy));
        self.pois.push(("gate to Asterhal", hx, hy));
        self.pois.push(("gate to the crossroads", home.0, home.1));
        // set its houses' walls as the land's are, and open it all to
        // walking: it is reached only through its gate
        self.thin_walls_from(first);
        for y in y0 - 2..y1 + 2 {
            for x in x0 - 2..x1 + 2 {
                if inb(x, y) && matches!(self.t[idx(x, y)], T_ASTRAL | T_COBBLE | T_FLOOR) {
                    let i = idx(x, y);
                    self.reach[i] = !blocks(self.o[i]) || self.o[i] == O_DOOR;
                }
            }
        }
    }

    /// Not under a building.
    fn bld_free(&self, x: i32, y: i32) -> bool {
        !self
            .buildings
            .iter()
            .any(|b| x >= b.x - 1 && y >= b.y - 1 && x <= b.x + b.w && y <= b.y + b.h + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asterhal_stands_apart_and_its_gate_joins_it_to_the_crossroads() {
        let mut m = generate(1997);
        let (cx, cy) = CITY;
        assert!(m.in_astra(cx, cy) && m.in_void(cx, cy));
        // its gate pair: one at the crossroads, one at the plaza's foot
        let k = m
            .gates
            .iter()
            .position(|&g| m.in_astra(g.0, g.1))
            .expect("a gate in Asterhal");
        let other = m.gates[k ^ 1];
        assert!(
            m.isle_at(other.0, other.1) == Some(0),
            "its pair at the crossroads"
        );
        for &(x, y) in [m.gates[k], other].iter() {
            assert_eq!(m.obj(x, y), O_MOONGATE);
            assert!(m.passable(x, y));
        }
        // the crossroads' own gate home to the North reaches its gate
        let (n, a) = (m.gates[1], other);
        let w0 = Walker {
            fl: 0,
            doors: true,
            stairs: false,
            climb: false,
            sail: false,
        };
        assert!(m.find_path_as(n.0, n.1, a.0, a.1, 0, w0).is_some());
        // no starway reaches it
        for y in cy - RY - 3..=cy + RY + 3 {
            for x in [cx + RX + 3, cx + RX + 4] {
                assert_ne!(
                    m.tile(x, y),
                    T_ASTRAL,
                    "nothing joins Asterhal at ({x}, {y})"
                );
            }
        }
        // its halls, each with its keeper, and the way from the gate to
        // each door is open
        let halls: Vec<(i32, i32, i32, usize)> = m
            .buildings
            .iter()
            .filter(|b| m.in_astra(b.x, b.y))
            .map(|b| (b.x, b.y, b.h, b.vendor))
            .collect();
        assert_eq!(halls.len(), 4);
        let w = Walker {
            fl: 0,
            doors: true,
            stairs: false,
            climb: false,
            sail: false,
        };
        for (bx, by, bh, v) in halls {
            assert!(m.npcs.iter().any(|&(nv, x, y)| nv == v
                && x >= bx
                && y >= by
                && x < bx + 8
                && y < by + bh));
            let door = (bx + 3, by + bh);
            let g = m.gates[k];
            assert!(
                m.find_path_as(g.0, g.1, door.0, door.1, 1, w).is_some(),
                "a way from the gate to the hall at ({bx}, {by})"
            );
        }
    }
}
