//! The Library of Velaquara: a shophouse on Lantern Quay beside the mage's,
//! its shelves full, and before the librarian an easel with one of its
//! pictures on it (`O_EASEL`). Tap the easel and the host puts the
//! library's pictures up over the world (web/library: each a painting made
//! in code, `tools/art/`, in the game's own colours), to be looked through
//! one by one. Leave and you are back in the room.
use super::*;

impl Game {
    /// Stand before the easel and look through the library's pictures.
    pub(super) fn open_library(&mut self) {
        if self.pl.ghost {
            self.msg("The pictures are dim to thine eyes.", C_SYS);
            return;
        }
        self.cancel_activity();
        self.win = Win::Library;
        self.msg("The librarian shows thee the library's pictures.", C_SYS);
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::vela::{VELA_Y0, VELA_Y1};

    #[test]
    fn velaquara_has_a_library_with_an_easel_that_shows_its_pictures() {
        let mut g = Game::new(1997);
        g.create("Player", false, 0, "warrior", [0, 0, 0]);
        // one library in the city, its easel inside before the librarian
        let libs: Vec<(i32, i32)> = g
            .map
            .buildings
            .iter()
            .filter(|b| b.vendor == V_LIBRARIAN && (VELA_Y0..VELA_Y1).contains(&b.y))
            .map(|b| (b.x, b.y))
            .collect();
        assert_eq!(libs.len(), 1, "{libs:?}");
        let (bx, by) = libs[0];
        let (tx, ty) = (bx + 3, by + 3);
        assert_eq!(g.map.obj(tx, ty), O_EASEL);
        assert!(g.map.pois.iter().any(|p| p.0 == "Library of Velaquara"));
        // marked on the big map with its icon, the town's shops with theirs
        assert_eq!(crate::poi_icon("Library of Velaquara"), Some("\u{1f4da}"));
        assert_eq!(crate::shop_icon(V_LIBRARIAN, 0), Some("\u{1f4da}"));
        assert!(g
            .map
            .buildings
            .iter()
            .filter(|b| matches!(b.vendor, V_SMITH | V_MAGE | V_HEALER | V_BANKER | V_BARKEEP))
            .all(|b| crate::shop_icon(b.vendor, b.style).is_some()));
        // and it can be walked up to from the city's door
        let (dx, dy) = (bx + 3, by + 6);
        assert!(g.map.find_path_as(dx, dy, tx, ty, 1, PERSON).is_some());
        // tap it from beside it: the pictures go up
        g.ents[0].x = tx as f32;
        g.ents[0].y = (ty + 1) as f32;
        g.ents[0].path.clear();
        g.snap_camera();
        g.win = Win::None;
        let (px, py) = g.scr_h(tx as f32, ty as f32, g.map.surface(tx, ty));
        g.tap(px, py - 6.0 * g.zoom);
        for _ in 0..60 {
            g.update(1.0 / 30.0);
        }
        assert_eq!(g.win, Win::Library, "{:?}", g.journal.back());
        assert!(g.ui_json().contains("\"library\""));
        g.ui_cmd("close");
        assert_eq!(g.win, Win::None);
    }
}
