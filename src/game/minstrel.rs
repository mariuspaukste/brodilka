//! The players of the pubs and inns. A minstrel keeps a place by the
//! hearth: while anyone is there to hear, they rest a while, strike up a
//! tune on the lute, then stand and give a verse, a line at a time, over the
//! heads of the drinkers. Asked, they give one at once.
//!
//! The verses are the minstrels' own, of the places and tales of the land.
use super::*;

/// A verse: its title, and its lines as spoken.
pub struct Verse {
    pub title: &'static str,
    pub lines: &'static [&'static str],
}

pub const VERSES: &[Verse] = &[
    Verse {
        title: "The Lantern on the Moor",
        lines: &[
            "Light a lantern, leave it burning,",
            "set it where the moor-road bends:",
            "some who walk there are returning,",
            "some are not, and none are friends.",
        ],
    },
    Verse {
        title: "At Hollowmere",
        lines: &[
            "At Hollowmere the stones lean in",
            "to hear the sleepers say",
            "the thing the dead are always saying:",
            "not yet. Not yet. Not today.",
        ],
    },
    Verse {
        title: "The Smith's Daughter",
        lines: &[
            "She hammered out a ring of gold,",
            "she hammered out a blade.",
            "The ring she gave a soldier lad;",
            "the blade she kept, and stayed.",
            "He rode up to the fells, and fell,",
            "and still she keeps the blade.",
        ],
    },
    Verse {
        title: "The Oldest Mine",
        lines: &[
            "Deep, deep the dwarf-folk dug",
            "for silver and for shine,",
            "and woke a thing that would not sleep",
            "below the oldest mine.",
            "So sing it soft, and sing it low,",
            "and mind the oldest mine.",
        ],
    },
    Verse {
        title: "The Salt Road",
        lines: &[
            "The sea gives fish, the sea gives salt,",
            "the sea gives back the drowned.",
            "In Saltgrave they will pray to it",
            "and kneel without a sound.",
            "Go round, my love, by the long hill road;",
            "go round, go round, go round.",
        ],
    },
    Verse {
        title: "The Weaver of Asterhal",
        lines: &[
            "Beyond the gate where the moon wears thin",
            "the islands float on night,",
            "and a woman there spins the dark to thread",
            "and weaves the thread to light.",
        ],
    },
    Verse {
        title: "A Song for the Long Night",
        lines: &[
            "Fill the cup: the night is long,",
            "the orcs are on the fell,",
            "the roof is sound, the ale is strong,",
            "the fire is burning well.",
            "And if the dead should knock tonight,",
            "why, let them knock as well!",
        ],
    },
    Verse {
        title: "The Watchman",
        lines: &[
            "The watchman walks the wall at dark.",
            "He counts the stars, and then",
            "he counts the fires upon the hills,",
            "and counts the stars again.",
        ],
    },
    Verse {
        title: "Twelve Went Down to Dolgrim",
        lines: &[
            "Twelve went down to Dolgrim",
            "with torches and with song.",
            "The torches lasted half a day;",
            "the song was not so long.",
            "One came back from Dolgrim,",
            "and never sang again.",
        ],
    },
    Verse {
        title: "Gloamhold",
        lines: &[
            "There is no cellar at Gloamhold,",
            "the castlefolk will say,",
            "and smile, and smile, and smile at thee,",
            "until thou go away.",
        ],
    },
];

/// the colour a verse is spoken in
pub const C_VERSE: u32 = 0xecd49cff;
/// how near the player must be for a minstrel to play
const AUDIENCE: f32 = 9.0;
/// seconds of lute before a verse
const TUNE: f32 = 7.0;
/// the pause between one line and the next
const BREATH: f32 = 0.7;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Turn {
    /// resting: seconds till the next tune
    Rest(f32),
    /// playing: seconds left, seconds till the next phrase
    Tune(f32, f32),
    /// giving a verse: which, which line, and the pause after it
    Verse(usize, usize, f32),
}

/// One minstrel's evening, by their entity id.
#[derive(Clone, Copy, Debug)]
pub struct Minstrel {
    pub id: u32,
    pub turn: Turn,
    /// the verse they will give next
    pub next: usize,
}

impl Game {
    fn minstrel_of(&mut self, i: usize) -> usize {
        let id = self.ents[i].id;
        if let Some(k) = self.minstrels.iter().position(|m| m.id == id) {
            return k;
        }
        let first = 3.0 + self.rng.f() * 5.0;
        self.minstrels.push(Minstrel {
            id,
            turn: Turn::Rest(first),
            next: id as usize % VERSES.len(),
        });
        self.minstrels.len() - 1
    }

    /// Is this one in the middle of a verse?
    pub fn reciting(&self, id: u32) -> bool {
        self.minstrels
            .iter()
            .any(|m| m.id == id && matches!(m.turn, Turn::Verse(..)))
    }

    /// A minstrel's turn: rest, play, recite, as long as someone is near.
    pub(crate) fn minstrel_tick(&mut self, i: usize, dt: f32) {
        let k = self.minstrel_of(i);
        let near = self.ents[i].fl == self.ents[0].fl
            && self.ents[i].dist(self.ents[0].x, self.ents[0].y) < AUDIENCE;
        let turn = match self.minstrels[k].turn {
            // with no one to hear, a verse is finished, but no new one begun
            Turn::Rest(t) if !near => Turn::Rest(t.max(2.0)),
            Turn::Tune(..) if !near => Turn::Rest(4.0),
            Turn::Rest(t) if t - dt > 0.0 => Turn::Rest(t - dt),
            Turn::Rest(_) => {
                self.sfx_at(sfx::S_LUTE, i);
                Turn::Tune(TUNE, music::TUNE_T)
            }
            Turn::Tune(t, phrase) if t - dt > 0.0 => {
                let phrase = phrase - dt;
                if phrase <= 0.0 {
                    self.sfx_at(sfx::S_LUTE, i);
                    Turn::Tune(t - dt, music::TUNE_T)
                } else {
                    Turn::Tune(t - dt, phrase)
                }
            }
            Turn::Tune(..) => self.begin_verse(i, k),
            Turn::Verse(v, line, pause) => {
                if self.ents[i].say.t > 0.0 {
                    Turn::Verse(v, line, BREATH)
                } else if pause - dt > 0.0 {
                    Turn::Verse(v, line, pause - dt)
                } else if line + 1 < VERSES[v].lines.len() {
                    self.ents[i].talk(VERSES[v].lines[line + 1], C_VERSE);
                    Turn::Verse(v, line + 1, BREATH)
                } else {
                    Turn::Rest(24.0 + self.rng.f() * 16.0)
                }
            }
        };
        self.minstrels[k].turn = turn;
    }

    /// Stand and give the next verse: its title to the journal, its first
    /// line aloud.
    fn begin_verse(&mut self, i: usize, k: usize) -> Turn {
        let v = self.minstrels[k].next;
        self.minstrels[k].next = (v + 1) % VERSES.len();
        let name = self.ents[i].name.clone();
        self.msg(
            &format!("{} gives a verse: \"{}\".", cap(&name), VERSES[v].title),
            C_LORE,
        );
        self.ents[i].talk(VERSES[v].lines[0], C_VERSE);
        Turn::Verse(v, 0, BREATH)
    }

    /// Asked for a verse: given at once, unless one is under way.
    pub(crate) fn ask_verse(&mut self) {
        let (px, py) = (self.ents[0].x, self.ents[0].y);
        let Some(i) = self
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_MINSTREL) && !e.dead && e.dist(px, py) < TALK_REACH)
        else {
            return;
        };
        let k = self.minstrel_of(i);
        if matches!(self.minstrels[k].turn, Turn::Verse(..)) {
            self.msg("Hush: a verse is under way.", C_SYS);
            return;
        }
        // the talk window steps aside, so the verse can be heard
        self.win = Win::None;
        self.sfx_at(sfx::S_LUTE, i);
        let t = self.begin_verse(i, k);
        self.minstrels[k].turn = t;
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        g
    }
    fn run(g: &mut Game, secs: f32) {
        for _ in 0..(secs * 10.0) as i32 {
            g.update(0.1);
        }
    }
    fn beside(g: &mut Game, i: usize) {
        let (x, y) = g.ents[i].tile();
        g.ents[0].x = x as f32;
        g.ents[0].y = y as f32 + 1.0;
        g.ents[0].fl = g.ents[i].fl;
        g.ents[0].path.clear();
    }

    #[test]
    fn every_pub_and_inn_has_a_minstrel_by_the_hearth() {
        let g = game();
        for b in &g.map.buildings {
            let inn = b.vendor == V_PROV && b.style == 2;
            if b.vendor != V_BARKEEP && !inn {
                continue;
            }
            if b.w != 8 || b.h != 6 {
                continue; // burrows and halls are built otherwise
            }
            assert!(
                g.ents.iter().any(|e| e.k == EK::Npc(V_MINSTREL)
                    && e.tile().0 > b.x
                    && e.tile().0 < b.x + b.w
                    && e.tile().1 > b.y
                    && e.tile().1 < b.y + b.h),
                "no minstrel in the house at {},{}",
                b.x,
                b.y
            );
        }
    }

    #[test]
    fn a_minstrel_plays_then_gives_a_whole_verse() {
        let mut g = game();
        let i = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_MINSTREL))
            .expect("a minstrel");
        let id = g.ents[i].id;
        beside(&mut g, i);
        let mut heard: Vec<String> = vec![];
        for _ in 0..900 {
            g.update(0.1);
            let Some(i) = g.find(id) else { break };
            let s = &g.ents[i].say;
            if s.t > 0.0 && s.col == C_VERSE && heard.last() != Some(&s.text) {
                heard.push(s.text.clone());
            }
            if heard.len() >= 4 && !g.reciting(id) {
                break;
            }
        }
        let v = VERSES
            .iter()
            .find(|v| v.lines[0] == heard[0])
            .expect("a verse of the book");
        assert_eq!(heard, v.lines, "every line, in order");
        assert!(g.journal.iter().any(|(_, t, _)| t.contains(v.title)));
    }

    #[test]
    fn asked_a_minstrel_gives_a_verse_at_once_and_alone_they_rest() {
        let mut g = game();
        let i = g
            .ents
            .iter()
            .position(|e| e.k == EK::Npc(V_MINSTREL))
            .unwrap();
        let id = g.ents[i].id;
        // no one about: no verse, however long
        g.ents[0].x = g.ents[i].x + 30.0;
        run(&mut g, 30.0);
        assert!(!g.reciting(id));
        assert!(!g
            .journal
            .iter()
            .any(|(_, t, _)| t.contains("gives a verse")));
        // walk up, ask
        let i = g.find(id).unwrap();
        beside(&mut g, i);
        g.arrive(Pending::Talk(id));
        assert_eq!(g.win, Win::Ctx(id));
        g.quest_cmd("verse");
        assert!(g.reciting(id));
        assert_eq!(g.win, Win::None);
        let i = g.find(id).unwrap();
        assert_eq!(g.ents[i].say.col, C_VERSE);
    }
}
