//! What a town has put on for a celebration (`game/decked.rs`), a tile at a
//! time.
use super::*;
use crate::game::decked::Deck;

/// how far up a swag was baked (`bake/decked.rs`), in pixels
const HUNG: f32 = 23.0;

impl Game {
    /// Is there something on this tile that is drawn with what stands there?
    pub(super) fn has_deck(&self, x: i32, y: i32) -> bool {
        (self.decked.as_ref()).is_some_and(|d| d.on.contains_key(&(x, y)))
    }
    pub(super) fn deck_tile(
        &self,
        c: &mut Canvas,
        (x, y): (i32, i32),
        in_front: bool,
        z: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let (Some(d), Some(id)) = (&self.decked, self.sprites.props) else {
            return;
        };
        let Some(all) = d.on.get(&(x, y)) else {
            return;
        };
        let (ax, ay) = bake::PROP_ANCHOR;
        let (fw, fh) = (bake::PROP_FW, bake::PROP_FH);
        let (sx, sy) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
        let (px, py) = self.ents[0].tile();
        // (the front of the house that the player is in is seen through)
        let own = self.map.building_at(px, py).map(|i| self.map.house_of(i));
        let warm = matches!(d.k, 0 | 1 | crate::game::fetes::MIDWINTER);
        c.outline(0, 0.0);
        for deck in all {
            let from = c.cmd.len();
            match *deck {
                Deck::Stand(k) => {
                    c.sprite(id, k, fw, fh, ax, ay, sx, sy, z, ((x + y) & 1) as u32);
                    if warm && k >= bake::P_DECK {
                        lights.push((sx, sy - 18.0 * z, 58.0, 0xffb860ff));
                    }
                }
                Deck::Post(k) => {
                    c.sprite(id, k, fw, fh, ax, ay, sx, sy, z, 0);
                }
                Deck::Swag(k, south, b) => {
                    if own == Some(self.map.house_of(b)) {
                        continue;
                    }
                    let h = STOREY_PX * wall_h(self.map.buildings[b].style).min(1.3) * 1.12;
                    // the foot of the wall: the near edge of the tile behind
                    let (wx, wy) = if south { (16.0, -8.0) } else { (-16.0, -8.0) };
                    let (fx, fy) = (sx + wx * z, sy + (wy - h + HUNG) * z);
                    c.sprite(id, k, fw, fh, ax, ay, fx, fy, z, south as u32);
                    if warm && (x + y) % 4 == 0 {
                        lights.push((fx, fy - 18.0 * z, 40.0, 0xffb050ff));
                    }
                }
            }
            self.veil(c, from, in_front, None, z);
        }
    }
}
