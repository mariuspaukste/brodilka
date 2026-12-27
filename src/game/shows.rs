//! What goes on in the streets of the warm lands, whether or not anybody
//! is watching:
//!
//! - a half-century of the **legion** marches between Roma and Ostia behind
//!   its eagle, and back;
//! - in the **Colosseum** two men fight, all day, to a crowd that knows
//!   better than either of them;
//! - at evening the great temple of **Kanakpur** sends its elephant down to
//!   the water with drums and lamps;
//! - in **Shabwa** the water-carriers go from the cistern to the oasis road
//!   and home again;
//! - and in **Velaquara**, from noon until the small hours, three dancers in
//!   plumes, or in veils, or barefoot with flowers in their hair, turn about,
//!   keep the stage of the Scarlet Parrot, to a drum and a lute;
//! - and before the great temple of **Kanakpur** and in the south
//!   square of **Suryagarh** three more, in pleated silk, with a hundred bells on each
//!   foot, from the morning until late; and by the ghats of Kanakpur, in the
//!   Hall of Mirrors, two acts more;
//! - and in **Amberwood**, from noon until the stars go in, the elves' own,
//!   in the Hall of the Evening Star.
//!
//! The dancers may be given something, and asked for a dance
//! (`shows/patron.rs`).
//!
//! Once a month, on the night of the full moon, all of Kanakpur is down at the
//! river (`feast.rs`).
//!
//! They are there while the player is near and are not saved. Like the
//! caravans' people they keep their own places (`Game::in_show`).
use super::*;
use crate::bake::warm as art;
use crate::economy::{OSTIA, ROMA};

pub mod patron;
pub use patron::HOUSES;

const SEEN: f32 = 30.0;
const UNSEEN: f32 = 40.0;
/// tiles a second
const MARCH: f32 = 1.5;
/// the middle of the Colosseum
const RING: (i32, i32) = (74, 691);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Legion,
    Games,
    Temple,
    Water,
    Revue,
    Kanakpur,
    Suryagarh,
    Mirrors,
    Star,
    Feast,
}
const ALL: [What; 10] = [
    What::Legion,
    What::Games,
    What::Temple,
    What::Water,
    What::Revue,
    What::Kanakpur,
    What::Suryagarh,
    What::Mirrors,
    What::Star,
    What::Feast,
];

/// Dancers and their stage.
struct Troupe {
    /// a tile of the stage, and what is on it: no stage, no dancing
    stage: (i32, i32),
    floor: usize,
    /// from when to when (the day begins at six)
    hours: (f32, f32),
    /// which sheet they are on (`bake/revue.rs`), and the first of them there
    sheet: usize,
    first: usize,
    /// who dances in each act, and what it is called out as
    acts: &'static [(&'static str, [&'static str; 3])],
    band: [(&'static str, usize); 2],
    /// what they can be asked to tell, where there is but one act, and how
    /// it is sung
    tales: &'static [(&'static str, [&'static str; 3])],
    crowd: &'static str,
    lines: &'static [&'static str],
    /// where each of them is, and which way they look: the dancers, the
    /// band, the rest
    places: [(f32, f32, f32); 10],
}
/// beats of the drum to an act, and for changing after it
const ACT: u32 = 64;
const CHANGE: u32 = 5;
const HOUSE: Troupe = Troupe {
    stage: (152, 839),
    floor: crate::bake::P_STAGE,
    hours: (0.25, 0.875),
    sheet: 0,
    first: 0,
    acts: &[
        ("The Plumes!", ["Rosalva", "Iracema", "Celeste"]),
        ("The Silks!", ["Yasmina", "Dalva", "Samira"]),
        ("The Low Tide!", ["Marina", "Jaciara", "Luzinete"]),
    ],
    band: [
        ("Zeca the drummer", V_FOLK),
        ("Old Nonato, on the lute", V_MINSTREL),
    ],
    tales: &[],
    crowd: "a patron",
    lines: &[
        "Bravo!",
        "Again! Again!",
        "Mind thy hat, sir, I cannot see.",
        "My feet hurt only to look at them.",
        "Iracema! Over here!",
        "They say the feathers come from Orchid Hill.",
        "I like the ones with no shoes. One can tell that they mean it.",
        "How does she not tread on that veil?",
    ],
    places: [
        (150.0, 838.8, 1.0),
        (152.0, 838.8, 1.0),
        (154.0, 838.8, 1.0),
        (147.0, 840.0, 1.0),
        (157.0, 839.0, 1.0),
        (146.0, 842.0, -1.0),
        (150.0, 841.0, -1.0),
        (149.0, 842.0, -1.0),
        (156.0, 842.0, -1.0),
        (155.0, 841.0, -1.0),
    ],
};
const TEMPLE: Troupe = Troupe {
    stage: (145, 267),
    floor: crate::bake::P_DAIS,
    hours: (0.12, 0.8),
    sheet: 1,
    first: 0,
    acts: &[("", ["Kalyani", "Meenakshi", "Tara"])],
    band: [
        ("Raghunath, on the long drum", V_FOLK),
        ("Vasanta, who sings", V_MINSTREL),
    ],
    tales: &patron::TALES,
    crowd: "a pilgrim",
    lines: &[
        "Look at the hands. It is all in the hands.",
        "That was a river. No: that was somebody crossing it.",
        "Seven years, before they are let on the stone.",
        "Hush. This is where he hides the butter.",
        "One can hear if a single bell is late.",
    ],
    places: [
        (143.0, 266.6, 1.0),
        (145.0, 266.6, 1.0),
        (147.0, 266.6, 1.0),
        (141.0, 267.0, 1.0),
        (149.0, 267.0, 1.0),
        (141.0, 270.0, -1.0),
        (144.0, 270.0, -1.0),
        (145.0, 271.0, -1.0),
        (147.0, 270.0, -1.0),
        (149.0, 270.0, -1.0),
    ],
};
const SQUARE: Troupe = Troupe {
    stage: (38, 274),
    acts: &[("", ["Ambika", "Rukmini", "Leela"])],
    band: [
        ("Ustad Karim, on the drums", V_FOLK),
        ("Mohini, who sings", V_MINSTREL),
    ],
    crowd: "a townsman",
    lines: &[
        "That is the Rao, in the plain coat. He thinks that nobody knows.",
        "Wah! Wah!",
        "My sister dances. Not like that.",
        "Count it: ta ka di mi, ta ka jo nu. I am lost already.",
    ],
    places: [
        (36.0, 273.6, 1.0),
        (38.0, 273.6, 1.0),
        (40.0, 273.6, 1.0),
        (34.0, 274.0, 1.0),
        (42.0, 274.0, 1.0),
        (34.0, 276.0, -1.0),
        (36.0, 276.0, -1.0),
        (39.0, 276.0, -1.0),
        (40.0, 276.0, -1.0),
        (42.0, 276.0, -1.0),
    ],
    ..TEMPLE
};
const MIRRORS: Troupe = Troupe {
    stage: (124, 292),
    hours: (0.12, 0.92),
    first: 3,
    acts: &[
        ("The Mirrors!", ["Chandni", "Roshni", "Bijli"]),
        ("The First Rain!", ["Megha", "Saloni", "Varsha"]),
    ],
    band: [
        ("Ghulam, on the two drums", V_FOLK),
        ("Old Pandit Ravi, on the long lute", V_MINSTREL),
    ],
    tales: &[],
    crowd: "a guest",
    lines: &[
        "Wah! Wah!",
        "I counted nine turns. My wife counted eleven.",
        "Sit, sit. Thou art standing in front of a poet.",
        "One sees oneself in the skirt. I look tired.",
        "It rained, the last time that Megha did that one. It truly did.",
        "The bells and the drum are having an argument. I hope that nobody wins.",
    ],
    places: [
        (122.0, 291.8, 1.0),
        (124.0, 291.8, 1.0),
        (126.0, 291.8, 1.0),
        (119.0, 293.0, 1.0),
        (129.0, 293.0, 1.0),
        (119.0, 295.0, -1.0),
        (121.0, 294.0, -1.0),
        (126.0, 294.0, -1.0),
        (127.0, 295.0, -1.0),
        (129.0, 295.0, -1.0),
    ],
    ..TEMPLE
};
/// Where the fourth dancer's place is, at Sivaine's left hand: empty, until
/// somebody has been told of it (*The Fourth Was Laughing*).
const FOURTH: (f32, f32) = (196.0, 208.8);
const STAR: Troupe = Troupe {
    stage: (197, 209),
    floor: crate::bake::P_MOON + 6,
    hours: (0.25, 0.97),
    sheet: 2,
    acts: &[
        ("The Falling Petals!", ["Sivaine", "Ysolin", "Maruelle"]),
        ("The Evening Star!", ["Evenna", "Corisande", "Liswyn"]),
    ],
    band: [
        ("Fennimar, on the glass drum", V_FOLK),
        ("Old Halaver, at the harp", V_MINSTREL),
    ],
    tales: &[],
    crowd: "a listener",
    lines: &[
        "It was quicker, four hundred years ago. It was not better.",
        "Hush! That was a WHOLE beat.",
        "I have wept. It was here. I put a ribbon on the place.",
        "The dwarf at the back has been asleep since Tuesday.",
        "They say that the star waits, to see the end.",
        "Is that her foot, or is it a wing? No: it is a foot.",
        "I came in for a moment, out of the rain. It was another king, then.",
    ],
    places: [
        (194.0, 208.8, 1.0),
        (198.0, 208.8, 1.0),
        (200.0, 208.8, 1.0),
        (192.0, 210.0, 1.0),
        (202.0, 210.0, 1.0),
        (192.0, 212.0, -1.0),
        (194.0, 211.0, -1.0),
        (199.0, 211.0, -1.0),
        (200.0, 212.0, -1.0),
        (202.0, 212.0, -1.0),
    ],
    ..TEMPLE
};
impl What {
    fn troupe(self) -> Option<&'static Troupe> {
        match self {
            What::Revue => Some(&HOUSE),
            What::Kanakpur => Some(&TEMPLE),
            What::Suryagarh => Some(&SQUARE),
            What::Mirrors => Some(&MIRRORS),
            What::Star => Some(&STAR),
            _ => None,
        }
    }
    /// Which part of the world it is in: Velaquara, the elves' wood, or the
    /// warm lands, that are not near one another.
    fn part(self) -> usize {
        match self {
            What::Revue => 1,
            What::Star => 2,
            _ => 0,
        }
    }
}
impl Troupe {
    /// Which act the show has come to by this beat; none, while they change.
    fn act(&self, beat: u32) -> Option<usize> {
        let n = self.acts.len() as u32;
        if n > 1 && beat % (ACT + CHANGE) >= ACT {
            return None;
        }
        Some((beat / (ACT + CHANGE) % n) as usize)
    }
    /// The picture of dancer `j` in it (`render/studio.rs`).
    /// `tale`: how they step it.
    fn picture(&self, act: Option<usize>, j: usize, tale: usize) -> usize {
        // (the elves' sheet has a number of its own)
        let (page, sheet) = if self.sheet == 2 {
            (6, 0)
        } else {
            (4, self.sheet)
        };
        page << 8 | act.map_or(255, |a| sheet * 128 + tale * 16 + self.first + a * 3 + j)
    }
}

pub struct Show {
    pub what: What,
    pub road: std::rc::Rc<Vec<(i32, i32)>>,
    /// how far along it is, and which way it goes
    pub at: f32,
    dir: f32,
    /// seconds more it stands at the end
    rest: f32,
    /// who is in it, how far behind the first and how far to the side; and
    /// the picture of a thing that is carried, not a person
    pub cast: Vec<(u32, f32, f32, Option<usize>)>,
    /// which tale they have been asked for (0: none)
    tale: usize,
    /// the games: blows struck in this bout, seconds to the next; the
    /// dancers: beats of the drum
    pub(super) blows: u32,
    pub(super) next: f32,
}

impl Show {
    /// Is there dancing in it, to be seen now?
    /// Which sheet they are on, if so.
    pub fn dances(&self) -> Option<usize> {
        if self.what == What::Feast && !self.cast.is_empty() {
            return Some(1);
        }
        self.what
            .troupe()
            .filter(|_| !self.cast.is_empty())
            .map(|t| t.sheet)
    }
}

impl Game {
    /// Who has the fourth part in the elves' dance, if anybody: the girl or
    /// her grandmother, and their picture's number.
    fn fourth_due(&self) -> Option<(&'static str, usize)> {
        match self.tale_ending("The Fourth Was Laughing")?.as_str() {
            "pippa" => Some(("Pippa", 6)),
            "come" => Some(("Old Linnet", 7)),
            _ => None,
        }
    }
    /// And who is up there now.
    pub(super) fn fourth_on(&self) -> Option<&'static str> {
        let s = self.shows.iter().find(|s| s.what == What::Star)?;
        (s.cast.len() > STAR.places.len()).then(|| self.fourth_due().map(|f| f.0))?
    }
    /// She comes up, once it is her part; and does as the others do.
    fn fourth_tick(&mut self, k: usize, act: Option<usize>) {
        let n = STAR.places.len();
        let due = self.fourth_due();
        // (another ending, from the console, and it is another's part)
        if let Some(i) = self.shows[k].cast.get(n).and_then(|c| self.alive(c.0)) {
            if due.is_none_or(|d| d.0 != self.ents[i].name) {
                let id = self.ents[i].id;
                self.shows[k].cast.truncate(n);
                self.despawn(&[id]);
                self.tales_away();
            }
        }
        if let (Some((name, _)), true) = (due, self.shows[k].cast.len() == n) {
            let id = self.nid();
            let (x, y) = FOURTH;
            let mut e = Ent::new(
                id,
                EK::Npc(V_FOLK),
                name.into(),
                x as i32,
                y.round() as i32,
                400,
            );
            (e.x, e.y) = (x, y);
            e.dir8 = dir8_of(0.0, 1.0);
            (e.anim.vdir, e.anim.face, e.anim.back) = (e.dir8, -1.0, false);
            self.ents.push(e);
            self.shows[k].cast.push((id, 0.0, 0.0, None));
            self.tales_away();
        }
        if let (Some((_, who)), Some(c)) = (due, self.shows[k].cast.get_mut(n)) {
            // (her own steps: the fifth of them in `render/studio.rs`)
            c.3 = Some(6 << 8 | act.map_or(255, |_| 4 << 4 | who));
        }
    }
    pub fn in_show(&self, id: u32) -> bool {
        (self.shows.iter()).any(|s| s.cast.iter().any(|c| c.0 == id))
            || (self.fair.as_ref()).is_some_and(|f| f.cast.iter().any(|c| c.0 == id))
            || self.revel.has(id)
    }
    /// The picture of a thing that goes along in one.
    pub(super) fn show_prop(&self, id: u32) -> Option<usize> {
        (self.shows.iter())
            .flat_map(|s| &s.cast)
            .find(|c| c.0 == id)
            .and_then(|c| c.3)
            .or_else(|| self.fair.as_ref()?.cast.iter().find(|c| c.0 == id)?.1)
            .or_else(|| self.revel.prop(id))
    }

    fn show_road(&mut self, w: What) -> Vec<(i32, i32)> {
        let mut path = |a: (i32, i32), b: (i32, i32)| {
            (self.map.find_path(a.0, a.1, b.0, b.1, 1)).unwrap_or_default()
        };
        match w {
            What::Legion => self.goods_road((ROMA, OSTIA, 0)).to_vec(),
            What::Temple => path((138, 278), (138, 297)),
            What::Water => path((71, 367), (100, 361)),
            What::Games => vec![RING, (RING.0 + 1, RING.1)],
            What::Feast => vec![feast::STEPS, (feast::STEPS.0 + 1, feast::STEPS.1)],
            What::Revue | What::Kanakpur | What::Suryagarh | What::Mirrors | What::Star => {
                let (x, y) = w.troupe().unwrap().stage;
                vec![(x, y), (x, y + 1)]
            }
        }
    }
    /// Which of the painted dancers was tapped, in the room the player is in.
    pub(super) fn painting_at(&self, sx: f32, sy: f32) -> Option<usize> {
        let (px, py) = self.ents[0].tile();
        let b = &self.map.buildings[self.map.building_at(px, py)?];
        let z = self.zoom;
        let near = |v: i32, a: i32, n: i32| (v - 9).max(a)..(v + 10).min(a + n);
        for y in near(py, b.y, b.h) {
            for x in near(px, b.x, b.w) {
                let i = idx(x, y);
                let style = self.map.style[i];
                if self.map.o[i] != O_PROP_SOFT || style & 3 != 0 {
                    continue;
                }
                let page = if style & PAGE_TWO != 0 { 256 } else { 0 };
                let k = crate::bake::revue::painting_of(self.map.res[i] as usize + page);
                let Some(k) = k else {
                    continue;
                };
                let (a, c) = self.scr_h(x as f32, y as f32, self.map.surface(x, y));
                let side = if self.map.style[i] & FACE_S != 0 {
                    12.0
                } else {
                    -12.0
                };
                let up = c - sy;
                if (sx - a - side * z).abs() < 17.0 * z && up > 5.0 * z && up < 62.0 * z {
                    return Some(k);
                }
            }
        }
        None
    }

    /// Is this its hour?
    fn show_on(&self, w: What) -> bool {
        let h = self.hour();
        match w {
            What::Legion | What::Water => h < 0.55,
            What::Games => (0.04..0.52).contains(&h),
            What::Temple => (0.4..0.66).contains(&h),
            What::Feast => self.feast_now(),
            // (they are all down at the river)
            What::Kanakpur | What::Mirrors if self.feast_now() => false,
            What::Revue | What::Kanakpur | What::Suryagarh | What::Mirrors | What::Star => {
                let (a, b) = w.troupe().unwrap().hours;
                (a..b).contains(&h)
            }
        }
    }

    pub(super) fn shows_tick(&mut self, dt: f32) {
        let (px, py) = self.ents[0].tile();
        let here = self.map.realm(px, py);
        let part = match here {
            R_VELA => 1,
            R_NORTH if self.map.in_elf(px, py) => 2,
            R_ROME | R_TROPICS | R_DESERT => 0,
            _ => 3,
        };
        let other = (self.shows.first()).is_some_and(|s| s.what.part() != part);
        if other || part == 3 {
            if !self.shows.is_empty() {
                let ids: Vec<u32> = (self.shows.iter())
                    .flat_map(|s| s.cast.iter().map(|c| c.0))
                    .collect();
                self.despawn(&ids);
                self.shows.clear();
                self.tales_away();
            }
            return;
        }
        if self.shows.is_empty() {
            for what in ALL {
                if what.part() != part {
                    continue;
                }
                // (nor where the stage has been taken up in the studio)
                if let Some(t) = what.troupe() {
                    let i = idx(t.stage.0, t.stage.1);
                    let page = if self.map.style[i] & PAGE_TWO != 0 {
                        256
                    } else {
                        0
                    };
                    if self.map.o[i] != O_PROP || self.map.res[i] as usize + page != t.floor {
                        continue;
                    }
                }
                let road = self.show_road(what);
                if road.len() < 2 {
                    continue;
                }
                let at = match what {
                    What::Legion => (road.len() as f32) * self.rng.f(),
                    _ => 0.0,
                };
                self.shows.push(Show {
                    what,
                    road: std::rc::Rc::new(road),
                    at,
                    dir: 1.0,
                    rest: 3.0,
                    cast: vec![],
                    tale: 0,
                    blows: 0,
                    next: 2.0,
                });
            }
        }
        for k in 0..self.shows.len() {
            self.show_tick(k, dt);
        }
    }

    fn show_tick(&mut self, k: usize, dt: f32) {
        let on = self.show_on(self.shows[k].what);
        let s = &mut self.shows[k];
        let end = s.road.len() as f32 - 1.0;
        let mut walking = false;
        if s.rest > 0.0 {
            s.rest -= dt;
        } else if !matches!(s.what, What::Games | What::Feast) && s.what.troupe().is_none() {
            s.at += s.dir * MARCH * dt;
            walking = true;
            if s.at <= 0.0 || s.at >= end {
                s.at = s.at.clamp(0.0, end);
                s.dir = -s.dir;
                s.rest = 14.0;
            }
        }
        let (x, y) = s.road[(s.at as usize).min(s.road.len() - 1)];
        let away = self.ents[0].dist(x as f32, y as f32);
        let same =
            self.map.realm(x, y) == self.map.realm(self.ents[0].tile().0, self.ents[0].tile().1);
        let shown = !self.shows[k].cast.is_empty();
        if shown && (!on || !same || away > UNSEEN) {
            let ids: Vec<u32> = self.shows[k].cast.drain(..).map(|c| c.0).collect();
            self.despawn(&ids);
            self.tales_away();
            return;
        }
        if !shown && on && same && away < SEEN {
            self.show_cast(k);
        }
        if self.shows[k].cast.is_empty() {
            return;
        }
        if self.shows[k].what == What::Games {
            self.games_tick(k, dt);
        } else if self.shows[k].what == What::Feast {
            self.feast_tick(k, dt);
        } else if self.shows[k].what.troupe().is_some() {
            self.revue_tick(k, dt);
        } else {
            self.show_pose(k, walking, dt);
        }
    }

    fn show_cast(&mut self, k: usize) {
        let what = self.shows[k].what;
        let (x, y) = self.shows[k].road[0];
        let mut cast = vec![];
        let mut add = |g: &mut Game, name: &str, v: usize, behind: f32, side: f32, prop| {
            let id = g.nid();
            let mut e = Ent::new(id, EK::Npc(v), name.into(), x, y, 400);
            e.look = (crate::world::hash(x, cast.len() as i32, k as u32 + 9) * 4096.0) as u32;
            g.ents.push(e);
            cast.push((id, behind, side, prop));
        };
        match what {
            What::Legion => {
                add(self, "Centurion Macro", V_GUARD, 0.0, 0.0, None);
                add(
                    self,
                    "the eagle",
                    V_FOLK,
                    1.1,
                    0.0,
                    Some(3 << 8 | art::W_EAGLE),
                );
                for j in 0..8 {
                    let side = if j % 2 == 0 { -0.45 } else { 0.45 };
                    add(
                        self,
                        "a legionary",
                        V_GUARD,
                        2.3 + (j / 2) as f32 * 1.15,
                        side,
                        None,
                    );
                }
            }
            What::Temple => {
                add(self, "a priest of the water", V_HEALER, 0.0, 0.0, None);
                for (b, side) in [(1.3, -0.8), (1.3, 0.8)] {
                    add(self, "a drummer", V_FOLK, b, side, None);
                }
                for j in 0..6 {
                    let side = if j % 2 == 0 { -0.7 } else { 0.7 };
                    add(
                        self,
                        "a lamp-bearer",
                        V_FOLK,
                        5.6 + (j / 2) as f32 * 1.2,
                        side,
                        None,
                    );
                }
            }
            What::Water => {
                for j in 0..4 {
                    add(self, "a water-carrier", V_FOLK, j as f32 * 1.3, 0.0, None);
                }
            }
            What::Revue | What::Kanakpur | What::Suryagarh | What::Mirrors | What::Star => {
                let t = what.troupe().unwrap();
                (self.shows[k].blows, self.shows[k].tale) = (0, 0);
                for (j, name) in t.acts[0].1.into_iter().enumerate() {
                    add(self, name, V_FOLK, 0.0, 0.0, Some(t.picture(Some(0), j, 0)));
                }
                for (name, v) in t.band {
                    add(self, name, v, 0.0, 0.0, None);
                }
                for _ in 5..t.places.len() {
                    add(self, t.crowd, V_FOLK, 0.0, 0.0, None);
                }
            }
            What::Feast => {
                self.shows[k].blows = 0;
                for (name, v, prop, _) in feast::cast() {
                    add(self, name, v, 0.0, 0.0, prop);
                }
            }
            What::Games => {
                add(self, "Spiculus the secutor", V_GUARD, 0.0, 0.0, None);
                add(self, "Carpophorus of Thrace", V_SMITH, 0.0, 0.0, None);
                // the crowd, round the sand
                for _ in 0..16 {
                    add(self, "a spectator", V_FOLK, 0.0, 0.0, None);
                }
            }
        }
        if let Some(t) = what.troupe() {
            let ids: Vec<u32> = cast.iter().map(|c| c.0).collect();
            for (id, (x, y, dy)) in ids.into_iter().zip(t.places) {
                let i = self.alive(id).unwrap();
                let e = &mut self.ents[i];
                (e.x, e.y) = (x, y);
                e.home = e.tile();
                e.dir8 = dir8_of(0.0, dy);
                e.anim.vdir = e.dir8;
                e.anim.face = -dy;
                e.anim.back = dy < 0.0;
            }
        }
        if what == What::Feast {
            let ids: Vec<u32> = cast.iter().map(|c| c.0).collect();
            for (id, who) in ids.into_iter().zip(feast::cast()) {
                let (x, y, dy) = who.3;
                let i = self.alive(id).unwrap();
                let e = &mut self.ents[i];
                (e.x, e.y) = (x, y);
                e.home = e.tile();
                e.dir8 = dir8_of(0.0, dy);
                e.anim.vdir = e.dir8;
                e.anim.face = -dy;
                e.anim.back = dy < 0.0;
            }
        }
        if what == What::Temple {
            let i = self.spawn_tusker(x, y, "the temple's elephant", 2);
            cast.push((self.ents[i].id, 3.4, 0.0, None));
        }
        self.shows[k].cast = cast;
        if what == What::Games {
            let ids: Vec<u32> = self.shows[k].cast.iter().map(|c| c.0).collect();
            for (n, id) in ids.into_iter().enumerate() {
                let (x, y) = match n {
                    0 => (RING.0 as f32 - 0.6, RING.1 as f32),
                    1 => (RING.0 as f32 + 0.7, RING.1 as f32),
                    n => {
                        let a = (n as f32 - 1.5) / 16.0 * std::f32::consts::TAU;
                        (
                            (RING.0 as f32 + a.cos() * 6.6).round(),
                            (RING.1 as f32 + a.sin() * 4.7).round(),
                        )
                    }
                };
                let i = self.alive(id).unwrap();
                let e = &mut self.ents[i];
                (e.x, e.y) = (x, y);
                e.home = e.tile();
                let (dx, dy) = (RING.0 as f32 + 0.05 - x, RING.1 as f32 - y);
                e.dir8 = dir8_of(dx, dy);
                e.anim.vdir = e.dir8;
            }
        }
    }

    /// Everyone in their place along the road.
    fn show_pose(&mut self, k: usize, walking: bool, dt: f32) {
        let (road, at, dir) = {
            let s = &self.shows[k];
            (s.road.clone(), s.at, s.dir)
        };
        let end = road.len() as f32 - 1.0;
        let what = self.shows[k].what;
        for m in 0..self.shows[k].cast.len() {
            let (id, behind, side, _) = self.shows[k].cast[m];
            let Some(i) = self.alive(id) else { continue };
            let p = (at - behind * dir).clamp(0.0, end);
            let j = (p as usize).min(road.len() - 2);
            let (a, b, f) = (road[j], road[j + 1], p - j as f32);
            let d = ((b.0 - a.0) as f32 * dir, (b.1 - a.1) as f32 * dir);
            let l = d.0.hypot(d.1).max(0.5);
            let x = a.0 as f32 + (b.0 - a.0) as f32 * f - d.1 / l * side;
            let y = a.1 as f32 + (b.1 - a.1) as f32 * f + d.0 / l * side;
            let e = &mut self.ents[i];
            // (round the corners, and not in a jump when they turn about)
            let near = (e.x - x).hypot(e.y - y) < 9.0;
            let step = if near { (dt * 4.0).min(1.0) } else { 1.0 };
            let (mx, my) = ((x - e.x) * step, (y - e.y) * step);
            (e.x, e.y) = (e.x + mx, e.y + my);
            e.home = e.tile();
            e.path.clear();
            let gone = mx.hypot(my);
            if walking || gone > 0.4 * dt {
                e.dir8 = dir8_of(d.0, d.1);
                e.path.push((x.round() as i32, y.round() as i32));
                e.anim.walk += dt * MARCH * 3.4;
                if (d.0 - d.1).abs() > 0.01 {
                    e.anim.face = (d.0 - d.1).signum();
                }
                e.anim.back = d.0 + d.1 < 0.0;
            }
        }
        self.shows[k].next -= dt;
        if self.shows[k].next > 0.0 || !walking {
            return;
        }
        // what one hears of them
        let (gap, who, line, snd) = match what {
            What::Legion => (9.0, 0, "Sin! Dex! Sin! Dex!", Some(sfx::S_STEP_STONE)),
            What::Temple => (2.4, 1, "", Some(sfx::S_DRUM)),
            _ => (16.0, 1, "Water! Sweet water!", None),
        };
        self.shows[k].next = gap * (0.8 + 0.4 * self.rng.f());
        if let Some(i) = self.alive(self.shows[k].cast[who].0) {
            if self.ents[0].dist(self.ents[i].x, self.ents[i].y) < 16.0 {
                if !line.is_empty() {
                    self.ents[i].talk(line, 0xf0ead8ff);
                }
                if let Some(s) = snd {
                    self.sfx_at(s, i);
                }
            }
        }
    }

    /// The dancers' drum, the lute, and now and then the house; and one act
    /// after another.
    fn revue_tick(&mut self, k: usize, dt: f32) {
        self.shows[k].next -= dt;
        if self.shows[k].next > 0.0 {
            return;
        }
        let t = self.shows[k].what.troupe().unwrap();
        let beat = self.shows[k].blows;
        self.shows[k].blows = beat.wrapping_add(1);
        // (two steps of the dance to a beat of the drum)
        self.shows[k].next = 0.625;
        let near = |g: &Game, i: usize| g.ents[0].dist(g.ents[i].x, g.ents[i].y) < 11.0;
        let who = |g: &Game, m: usize| g.alive(g.shows[k].cast[m].0);
        let act = t.act(beat);
        if act != t.act(beat.wrapping_sub(1)) {
            for j in 0..3 {
                self.shows[k].cast[j].3 = Some(t.picture(act, j, 0));
                if let (Some(a), Some(i)) = (act, who(self, j)) {
                    self.ents[i].name = t.acts[a].1[j].into();
                }
            }
            if let Some(i) = who(self, 3).filter(|&i| near(self, i)) {
                match act {
                    Some(a) => self.ents[i].talk(t.acts[a].0, 0xffd870ff),
                    None => self.sfx_at(sfx::S_SHOUT, i),
                }
            }
        }
        self.tale_told(k, beat);
        if self.shows[k].what == What::Star {
            self.fourth_tick(k, act);
            // (it is part of it, now)
            let up = act.is_some() && beat % 24 == 7 && self.fourth_on() == Some("Old Linnet");
            if let Some(i) = who(self, 0).filter(|&i| up && near(self, i)) {
                let i = self.alive(self.shows[k].cast[10].0).unwrap_or(i);
                self.ents[i].talk("Oh!", 0xffd0e0ff);
            }
        }
        // (they do fall; nobody has ever found out from where)
        let (px, py) = self.ents[0].tile();
        let within = self.map.building_at(px, py) == self.map.building_at(t.stage.0, t.stage.1);
        if self.shows[k].what == What::Star && within && act == Some(0) && beat % 12 == 4 {
            if let Some(i) = who(self, beat as usize / 12 % 3).filter(|&i| near(self, i)) {
                self.spell_fx(FX_PETALS, i, i, 0, true);
            }
        }
        if let Some(i) = who(self, 3).filter(|&i| near(self, i)) {
            if beat % 8 != 7 && act.is_some() {
                self.sfx_at(sfx::S_DRUM, i);
            }
            self.ents[i].anim.ready = 1.0;
        }
        if beat % 8 == 0 && act.is_some() {
            if let Some(i) = who(self, 4).filter(|&i| near(self, i)) {
                self.sfx_at(sfx::S_LUTE, i);
            }
        }
        if beat % 24 == 20 && self.shows[k].tale == 0 {
            let m = self.rng.range(5, t.places.len() as i32 - 1) as usize;
            let line = *self.rng.pick(t.lines);
            if let Some(i) = who(self, m).filter(|&i| near(self, i)) {
                self.ents[i].talk(line, 0xf0ead8ff);
            }
        }
    }

    /// The fight in the Colosseum: blow and blow about, and one goes down.
    fn games_tick(&mut self, k: usize, dt: f32) {
        self.shows[k].next -= dt;
        if self.shows[k].next > 0.0 {
            return;
        }
        let men = [self.shows[k].cast[0].0, self.shows[k].cast[1].0];
        let (Some(a), Some(b)) = (self.alive(men[0]), self.alive(men[1])) else {
            return;
        };
        let turn = self.rng.chance(0.5);
        let (by, at) = if turn { (a, b) } else { (b, a) };
        let blows = self.shows[k].blows;
        let crowd = |g: &mut Game, lines: &[&str], n: usize| {
            for _ in 0..n {
                let m = g.rng.range(2, g.shows[k].cast.len() as i32 - 1) as usize;
                let line = *g.rng.pick(lines);
                if let Some(i) = g.alive(g.shows[k].cast[m].0) {
                    g.ents[i].talk(line, 0xf0ead8ff);
                    g.ents[i].anim.ready = 1.0;
                }
            }
        };
        if blows > 9 && self.rng.chance(0.4) {
            // down, on the sand: and what does the crowd say?
            self.ents[by].anim.atk = 1.0;
            (self.ents[at].down_t, self.ents[at].down_total) = (6.0, 6.0);
            self.sfx_at(sfx::S_THUD, at);
            self.sfx_at(sfx::S_SHOUT, at);
            crowd(
                self,
                &[
                    "Mitte! Let him go!",
                    "He fought well!",
                    "Habet! He's had it!",
                    "Iugula!",
                ],
                5,
            );
            self.shows[k].blows = 0;
            self.shows[k].next = 11.0;
            return;
        }
        self.shows[k].blows += 1;
        self.shows[k].next = 0.7 + self.rng.f() * 1.3;
        self.ents[by].anim.atk = 1.0;
        self.ents[by].anim.ready = 1.0;
        self.ents[at].anim.ready = 1.0;
        if self.rng.chance(0.3) {
            self.ents[at].anim.hurt = 1.0;
            self.sfx_at(sfx::S_HIT, at);
            crowd(
                self,
                &[
                    "Habet!",
                    "Hit him again!",
                    "Ohé!",
                    "My grandmother is quicker!",
                ],
                1,
            );
        } else {
            self.sfx_at(sfx::S_CLANG, at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: f32, p: (i32, i32)) -> Game {
        let mut g = Game::new(640);
        g.create("Sim", false, 0, "warrior", [0, 0, 0]);
        g.dev.god = true;
        (g.ents[0].x, g.ents[0].y) = (p.0 as f32, p.1 as f32);
        g.time = crate::sim::DAY * (3.0 + hour);
        g.update(1.0 / 30.0);
        g
    }
    pub(super) fn show(g: &Game, w: What) -> &Show {
        g.shows.iter().find(|s| s.what == w).expect("a show")
    }

    #[test]
    fn the_temple_goes_down_to_the_water_at_evening_and_no_other_time() {
        let mut g = at(0.45, (138, 290));
        for _ in 0..900 {
            g.update(1.0 / 30.0);
        }
        let s = show(&g, What::Temple);
        assert_eq!(s.cast.len(), 10);
        assert!(s.at > 5.0, "{}", s.at);
        let ids: Vec<u32> = s.cast.iter().map(|c| c.0).collect();
        for id in &ids {
            let e = g.ents.iter().find(|e| e.id == *id).unwrap();
            assert!(
                !e.dead && e.dist(138.0, 287.0) < 16.0,
                "{} at {:?}",
                e.name,
                e.tile()
            );
        }
        g.time = crate::sim::DAY * 4.1;
        g.update(1.0 / 30.0);
        assert!(show(&g, What::Temple).cast.is_empty());
        assert!(ids.iter().all(|&id| g.alive(id).is_none()));
    }

    #[test]
    fn they_fight_in_the_colosseum_and_one_goes_down() {
        let mut g = at(0.2, (74, 696));
        let men: Vec<u32> = show(&g, What::Games).cast[..2]
            .iter()
            .map(|c| c.0)
            .collect();
        let mut down = false;
        for _ in 0..6000 {
            g.update(1.0 / 30.0);
            down |= men
                .iter()
                .any(|&id| g.ents[g.alive(id).unwrap()].down_t > 0.0);
        }
        assert!(down);
        // everyone where they were put, on the sand
        let s = show(&g, What::Games);
        for c in &s.cast {
            let e = &g.ents[g.alive(c.0).unwrap()];
            assert_eq!(g.map.tile(e.tile().0, e.tile().1), T_SAND, "{}", e.name);
        }
    }

    #[test]
    fn the_legion_keeps_the_road() {
        let g = at(0.2, (60, 690));
        let s = show(&g, What::Legion);
        assert!(s.road.len() > 60);
        // and gone when one goes home
        let mut g = g;
        (g.ents[0].x, g.ents[0].y) = (80.0, 80.0);
        g.update(1.0 / 30.0);
        assert!(g.shows.is_empty());
    }

    #[test]
    fn they_dance_at_the_scarlet_parrot_from_noon() {
        let plan = include_str!("../../web/studio/plan.txt");
        for seed in [640, 1997] {
            assert_eq!(studio::hand_plan(plan, false), "");
            let mut g = Game::new(seed);
            studio::hand_plan("", false);
            g.create("Wren", false, 0, "warrior", [0, 0, 0]);
            let go = |g: &mut Game, hour: f32, (x, y): (i32, i32)| {
                g.time = crate::sim::DAY * (3.0 + hour);
                (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
                g.ents[0].path.clear();
                for _ in 0..20 {
                    g.update(0.1);
                }
            };
            // one can walk in at the door
            let way = g.map.find_path_as(152, 846, 152, 841, 0, PERSON);
            assert!(way.is_some_and(|w| !w.is_empty()), "{seed}: shut in");
            go(&mut g, 0.6, (152, 841));
            assert_eq!(g.shows.len(), 1);
            assert_eq!(g.shows[0].dances(), Some(0));
            let ids: Vec<u32> = g.shows[0].cast.iter().map(|c| c.0).collect();
            assert_eq!(ids.len(), HOUSE.places.len());
            for (k, id) in ids.iter().enumerate() {
                let i = g.alive(*id).unwrap();
                assert_eq!(
                    (g.ents[i].x, g.ents[i].y),
                    (HOUSE.places[k].0, HOUSE.places[k].1)
                );
                assert_eq!(g.show_prop(*id).is_some(), k < 3);
                let (x, y) = g.ents[i].tile();
                assert!(
                    k < 3 || g.map.passable(x, y),
                    "{seed}: {k} stands in something"
                );
            }
            // the paintings can be looked at
            let mut seen = [false; 7];
            for sy in 0..80 {
                for sx in 0..80 {
                    if let Some(k) =
                        g.painting_at(sx as f32 * 20.0 - 400.0, sy as f32 * 20.0 - 400.0)
                    {
                        seen[k] = true;
                    }
                }
            }
            assert_eq!(seen, [true; 7]);
            g.win = Win::Painting(1);
            assert!(g.ui_json().contains("painting:1"));
            assert!(crate::bake::plates::plate("painting:3").is_some());
            assert!(!crate::bake::plates::known("painting:15"));
            // one act after another, each with its own people
            let mut acts = std::collections::BTreeSet::new();
            for _ in 0..1500 {
                g.update(0.1);
                let i = g.alive(ids[0]).unwrap();
                acts.insert((g.show_prop(ids[0]).unwrap() & 255, g.ents[i].name.clone()));
            }
            let pics: std::collections::BTreeSet<usize> = acts.iter().map(|a| a.0).collect();
            assert_eq!(pics.into_iter().collect::<Vec<_>>(), [0, 3, 6, 255]);
            assert!(acts.iter().any(|a| *a == (3, "Yasmina".into())));
            // (the Hall of Mirrors can be walked into)
            let way = g.map.find_path_as(124, 299, 124, 294, 0, PERSON);
            assert!(
                way.is_some_and(|w| !w.is_empty()),
                "{seed}: the hall is shut"
            );
            // and in the Indian cities, on their own stone
            for (what, at) in [
                (What::Kanakpur, (145, 269)),
                (What::Suryagarh, (38, 275)),
                (What::Mirrors, (124, 294)),
            ] {
                go(&mut g, 0.5, at);
                let s = show(&g, what);
                assert_eq!((s.dances(), s.cast.len()), (Some(1), 10), "{seed} {what:?}");
                for (k, c) in s.cast.iter().enumerate() {
                    let i = g.alive(c.0).unwrap();
                    let (x, y) = g.ents[i].tile();
                    assert!(k < 3 || g.map.passable(x, y), "{seed} {what:?}: {k}");
                }
            }
            // and the elves', with four paintings
            go(&mut g, 0.6, (197, 211));
            let s = show(&g, What::Star);
            assert_eq!((s.dances(), s.cast.len()), (Some(2), 10), "{seed}");
            for (k, c) in s.cast.iter().enumerate() {
                let i = g.alive(c.0).unwrap();
                let (x, y) = g.ents[i].tile();
                assert!(k < 3 || g.map.passable(x, y), "{seed} the elves: {k}");
                assert_eq!(g.show_prop(c.0).is_some_and(|p| p >> 8 == 6), k < 3);
            }
            let mut seen = std::collections::BTreeSet::new();
            for sy in 0..80 {
                for sx in 0..80 {
                    seen.extend(g.painting_at(sx as f32 * 20.0 - 400.0, sy as f32 * 20.0 - 400.0));
                }
            }
            assert_eq!(seen.into_iter().collect::<Vec<_>>(), [10, 11, 12, 13]);
            let way = g.map.find_path_as(200, 204, 197, 211, 0, PERSON);
            assert!(
                way.is_some_and(|w| !w.is_empty()),
                "{seed}: the elves' is shut"
            );
            // in the morning they are asleep; and in Rome it is the legion
            go(&mut g, 0.1, (152, 841));
            assert_eq!(g.shows[0].dances(), None);
            go(&mut g, 0.3, (60, 676));
            assert!(g.shows.len() > 1 && g.shows.iter().all(|s| s.what != What::Revue));
        }
    }
}
