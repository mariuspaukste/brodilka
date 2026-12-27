//! The books of Ardun (`src/books/ardun.txt`): the old kingdom's history as
//! five libraries have it, three books in each and no two agreeing. Tap a
//! library's shelves, or ask its librarian, and choose one; each opens on its
//! plate (`bake/plates.rs`). What has been read through is kept with the
//! character, and a quest can ask after it (`read "kings"`).
use super::*;
use std::sync::OnceLock;

pub struct Book {
    pub id: &'static str,
    lib: &'static str,
    pub title: &'static str,
    pub by: &'static str,
    pub pages: Vec<&'static str>,
}
pub fn books() -> &'static [Book] {
    static BOOKS: OnceLock<Vec<Book>> = OnceLock::new();
    BOOKS.get_or_init(|| {
        // (and, on the Lotus Isle, the tales that they tell there: at the end,
        // so that those of Ardun keep their numbers)
        let all = [
            include_str!("../books/ardun.txt"),
            include_str!("../books/lotus.txt"),
        ];
        (all.iter().flat_map(|a| a.split("\n= ").skip(1)))
            .filter_map(|b| {
                let (head, text) = b.split_once('\n')?;
                let mut h = head.split('|').map(str::trim);
                Some(Book {
                    id: h.next()?,
                    lib: h.next()?,
                    title: h.next()?,
                    by: h.next()?,
                    pages: text.split("\n---\n").map(str::trim).collect(),
                })
            })
            .collect()
    })
}
/// The quest whose end puts the ninth king back in the school-book.
const NINTH: &str = "the ninth king";
const AMENDED: &str = "Ninth was Ederic, who was twenty, and went down to mind the door; and is minding it.\n\nTenth was King Wymond his brother, who began the new count, so that Ederic should know how long it had been.\n\n(This leaf is new, and has been pasted in. The paste is still a little wet.)";

impl Game {
    /// Which library (x, y) is in, if it is in one.
    pub(super) fn library_at(&self, x: i32, y: i32) -> Option<&'static str> {
        let here = |b: &&crate::world::Building| {
            b.vendor == V_LIBRARIAN
                && (b.x..b.x + b.w).contains(&x)
                && (b.y..b.y + b.h).contains(&y)
        };
        self.map.buildings.iter().find(here)?;
        Some(match self.map.realm(x, y) {
            crate::world::R_CHINA => "china",
            crate::world::R_VELA => "vela",
            crate::world::R_ISLES => "lotus",
            _ if y > 240 => "surya",
            _ if x > 140 => "vale",
            _ => "records",
        })
    }
    /// The shelves of the library the player stands in.
    pub(crate) fn open_shelf(&mut self) {
        if self.pl.ghost {
            self.msg("Thy fingers pass through the spines.", C_SYS);
            return;
        }
        let (x, y) = self.ents[0].tile();
        let near = (-2..=2).flat_map(|r| [(x + r, y), (x, y + r)]);
        let Some(lib) = near.into_iter().find_map(|(x, y)| self.library_at(x, y)) else {
            self.msg("Thou art too far from the shelves.", C_WARN);
            return;
        };
        self.cancel_activity();
        self.win = Win::Shelf(lib);
        self.touch_ui();
    }
    /// Turn to page `p` of book `k`, on the shelf before the player.
    pub(crate) fn turn_to(&mut self, k: usize, p: usize) {
        let lib = match self.win {
            Win::Shelf(l) | Win::Book(l, ..) => l,
            _ => return,
        };
        let Some(b) = books().get(k).filter(|b| b.lib == lib) else {
            return;
        };
        let p = p.min(b.pages.len() - 1);
        self.win = Win::Book(lib, k, p);
        if p + 1 == b.pages.len() && self.pl.read & 1 << k == 0 {
            self.pl.read |= 1 << k;
            self.pl.fame += 5;
            let ardun = |b: &&Book| b.lib != "lotus";
            let all = books().iter().filter(ardun).count();
            if b.lib != "lotus" && self.pl.read & ((1 << all) - 1) == (1 << all) - 1 {
                self.msg("Thou hast read every book there is about Ardun.", C_GOOD);
                self.pl.fame += 100;
            }
        }
        self.touch_ui();
    }
    pub(super) fn has_read(&self, id: &str) -> Option<bool> {
        let k = books().iter().position(|b| b.id == id)?;
        Some(self.pl.read & 1 << k != 0)
    }
    /// The books read, by name, for the save.
    pub(crate) fn read_line(&self) -> String {
        let have = |(k, _): &(usize, &Book)| self.pl.read & 1 << k != 0;
        let ids: Vec<&str> = (books().iter().enumerate())
            .filter(have)
            .map(|(_, b)| b.id)
            .collect();
        ids.join(",")
    }
    pub(crate) fn read_of(line: &str) -> u32 {
        (books().iter().enumerate())
            .filter(|(_, b)| line.split(',').any(|l| l == b.id))
            .fold(0, |m, (k, _)| m | 1 << k)
    }
    /// The books of `lib`: number, book, whether it has been read.
    pub(crate) fn shelf(&self, lib: &'static str) -> Vec<(usize, &'static Book, bool)> {
        (books().iter().enumerate())
            .filter(|(_, b)| b.lib == lib)
            .map(|(k, b)| (k, b, self.pl.read & 1 << k != 0))
            .collect()
    }
    /// A page as it stands now, and the plate over it.
    pub(crate) fn page(&self, k: usize, p: usize) -> (&'static str, Option<&'static str>) {
        let b = &books()[k];
        let amended = b.id == "kings" && self.tale_is_done(NINTH);
        let text = match (amended, p) {
            (true, 2) => AMENDED,
            (true, 3) => "QUESTIONS.\n\n1. What did Queen Sunniva plant?\n2. Why did Queen Edlin lose?\n3. How many kings are there before King Wymond? Say the last of them out loud.\n\n(The Master of the School begs to say that he is very sorry.)",
            _ => b.pages[p],
        };
        let plate = if amended { "kings+" } else { b.id };
        (text, (p == 0).then_some(plate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_library_has_its_own_books_and_each_its_plate() {
        let bs = books();
        assert_eq!(bs.len(), 18);
        let mut looks = std::collections::HashSet::new();
        for b in bs {
            assert!(b.pages.len() >= 3, "{}", b.id);
            for p in &b.pages {
                assert!((60..900).contains(&p.len()), "{}: {}", b.id, p.len());
            }
            let px = crate::bake::plates::plate(b.id).expect(b.id);
            assert_eq!(
                px.len(),
                crate::bake::plates::W * crate::bake::plates::H * 4
            );
            assert!(looks.insert(px), "{}", b.id);
        }
        for seed in [640, 1997] {
            let mut g = Game::new(seed);
            g.create("Player", false, 0, "warrior", [0, 0, 0]);
            let mut seen = std::collections::HashSet::new();
            let libs: Vec<_> = (g.map.buildings.iter())
                .filter(|b| b.vendor == V_LIBRARIAN)
                .map(|b| (b.x, b.y, b.w, b.h))
                .collect();
            for (x, y, w, h) in libs {
                let lib = g.library_at(x + 1, y + 1).unwrap();
                seen.insert(lib);
                assert_eq!(g.shelf(lib).len(), 3, "{lib}");
                // a shelf that can be walked up to, and opens
                let s = (y..y + h)
                    .flat_map(|y| (x..x + w).map(move |x| (x, y)))
                    .find(|&(sx, sy)| {
                        g.map.obj(sx, sy) == O_SHELF
                            && g.map
                                .find_path_as(x + 3, y + h - 1, sx, sy, 1, PERSON)
                                .is_some()
                    });
                assert!(s.is_some(), "{seed} {lib}");
            }
            assert_eq!(seen.len(), 6, "{seed}: {seen:?}");
        }
    }

    #[test]
    fn a_shelf_is_tapped_a_book_read_and_the_reading_kept() {
        let mut g = Game::new(640);
        g.create("Player", false, 0, "warrior", [0, 0, 0]);
        g.spawners.clear();
        g.ents.retain(|e| !matches!(e.k, EK::Mon(_)));
        // the House of Records: its long shelf, from the floor before it
        assert_eq!(g.map.obj(92, 94), O_SHELF);
        (g.ents[0].x, g.ents[0].y) = (92.0, 95.0);
        g.ents[0].path.clear();
        g.snap_camera();
        g.win = Win::None;
        let (px, py) = g.scr_h(92.0, 94.0, g.map.surface(92, 94));
        g.tap(px, py - 6.0 * g.zoom);
        for _ in 0..40 {
            g.update(0.05);
        }
        assert_eq!(g.win, Win::Shelf("records"), "{:?}", g.journal.back());
        assert!(g.ui_json().contains("Day-book of the North Gate"));
        assert!(!g.ui_json().contains("Letters Not Sent"));
        g.ui_cmd("book:7:0"); // (another library's)
        assert_eq!(g.win, Win::Shelf("records"));
        g.ui_cmd("book:0:0");
        assert!(g.ui_json().contains("\"plate\":\"kings\""));
        assert_eq!(g.has_read("kings"), Some(false));
        for p in 1..4 {
            g.ui_cmd(&format!("book:0:{p}"));
        }
        assert_eq!(g.has_read("kings"), Some(true));
        let s = g.save();
        let mut h = Game::new(640);
        assert!(h.load(&s));
        assert_eq!(
            (h.has_read("kings"), h.has_read("howes")),
            (Some(true), Some(false))
        );
        assert_eq!(h.has_read("no such"), None);
    }
}
