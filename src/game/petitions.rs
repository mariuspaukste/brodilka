//! The stories of founded towns. When a town has its market place
//! (`growth.rs`) it has somebody to speak for it, and two families who do
//! not see eye to eye; and five tales, one leading to the next, are told
//! there. They are quests in Lua like the studio's own (`script.rs`), out of
//! `stories/`, with this town's names, neighbours, robbers and places put
//! in. How they end matters to the town: its luck turns on them.
use super::growth::Work;
use super::*;
use crate::economy::{self, FOUNDED, TOWNS};
use crate::world::plan::PlanQuest;

/// the tales' numbers begin here, ten for each founded town (the plan's own
/// are far below)
const FIRST: u16 = 20_000;
const PER: u16 = 10;

/// Where a town's tales happen, chosen once and kept: by the road the camp
/// and the wreck, off it where the trail goes, the stone between two
/// neighbours, the far-off light; and the town at the road's other end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sites {
    pub town: usize,
    pub other: usize,
    pub at: [(i32, i32); 5],
}

/// How a land speaks of things (by `bake::towns::LOOKS`).
struct Ways {
    /// that one, two neighbours and a carter, for four towns
    folk: [[&'static str; 4]; 4],
    robber: &'static str,
    chief: &'static str,
    beast: &'static str,
    beasts: &'static str,
    gift: &'static str,
    prize: &'static str,
}
const WAYS: [Ways; 5] = [
    Ways {
        folk: [
            ["Headman Qiu Dahai", "Auntie Fang", "Old Geng", "Carter Mo"],
            ["Headwoman Bai Lian", "Tofu Wu", "Widow Shen", "Carter Xie"],
            ["Headman Tang Wen", "Potter Luo", "Mother Hua", "Carter Pan"],
            [
                "Headwoman Gao Min",
                "Fisher Deng",
                "Granny Yao",
                "Carter Jin",
            ],
        ],
        robber: "bandit",
        chief: "brigand",
        beast: "wolf",
        beasts: "wolves",
        gift: "tea",
        prize: "jian",
    },
    Ways {
        folk: [
            [
                "Reeve Aldith",
                "Wat Ashdown",
                "Joan Tilley",
                "Hob the Carter",
            ],
            [
                "Reeve Osbert",
                "Maud Fenwick",
                "Dickon Rudge",
                "Perkin the Carter",
            ],
            [
                "Reeve Hawise",
                "Simkin Yarrow",
                "Alys Bracken",
                "Jankin the Carter",
            ],
            [
                "Reeve Godric",
                "Emma Thwaite",
                "Rafe Holloway",
                "Colin the Carter",
            ],
        ],
        robber: "bandit",
        chief: "brigand",
        beast: "wolf",
        beasts: "wolves",
        gift: "wine",
        prize: "mythrilsword",
    },
    Ways {
        folk: [
            [
                "Headwoman Devaki",
                "Govind the Weaver",
                "Lakshmi Bai",
                "Chotu the Carter",
            ],
            [
                "Headman Raghu Rao",
                "Meena the Potter",
                "Old Hari",
                "Bhola the Carter",
            ],
            [
                "Headwoman Savitri",
                "Kesav the Oilman",
                "Parvati Amma",
                "Munna the Carter",
            ],
            [
                "Headman Balaji",
                "Radha the Dyer",
                "Uncle Ganpat",
                "Lallu the Carter",
            ],
        ],
        robber: "dacoit",
        chief: "brigand",
        beast: "jackal",
        beasts: "jackals",
        gift: "pepper",
        prize: "pearl",
    },
    Ways {
        folk: [
            [
                "Elder Nuri",
                "Umm Salma",
                "Harith the Smith",
                "Faraj the Carter",
            ],
            [
                "Elder Zubayda",
                "Yunus the Baker",
                "Umm Rashid",
                "Sabir the Carter",
            ],
            [
                "Elder Idris",
                "Halima of the Well",
                "Old Mansur",
                "Jabir the Carter",
            ],
            [
                "Elder Rabia",
                "Tariq the Tanner",
                "Umm Khalid",
                "Nasir the Carter",
            ],
        ],
        robber: "dacoit",
        chief: "brigand",
        beast: "jackal",
        beasts: "jackals",
        gift: "frankincense",
        prize: "starcloak",
    },
    Ways {
        folk: [
            [
                "Aedile Cassia",
                "Publius Naso",
                "Fulvia the Fuller",
                "Rufus the Carter",
            ],
            [
                "Aedile Varro",
                "Septima the Baker",
                "Old Crispus",
                "Felix the Carter",
            ],
            [
                "Aedile Domitia",
                "Quintus Pera",
                "Livilla the Dyer",
                "Bassus the Carter",
            ],
            [
                "Aedile Marcellus",
                "Tertia the Cook",
                "Gaius Dento",
                "Celer the Carter",
            ],
        ],
        robber: "bandit",
        chief: "brigand",
        beast: "wolf",
        beasts: "wolves",
        gift: "amphora",
        prize: "diamond",
    },
];

/// The tales in their order: what each is called, its text, and when the
/// head of the town has it on their mind.
const TALES: [(&str, &str, &str); 5] = [
    (
        "{TOWN}: One in Ten",
        include_str!("stories/toll.lua"),
        "true",
    ),
    (
        "{TOWN}: The Blue Cart",
        include_str!("stories/cart.lua"),
        "done \"{T1}\" and day() > (kept(\"{T1}\", \"day\") or 0)",
    ),
    (
        "{TOWN}: The Stone That Walked",
        include_str!("stories/wall.lua"),
        "false",
    ),
    (
        "{TOWN}: The Other Light",
        include_str!("stories/light.lua"),
        "select(2, _town({SLOT})) and done \"{T3}\" and day() > (kept(\"{T3}\", \"day\") or 0)",
    ),
    (
        "{TOWN}: The Day of the Stake",
        include_str!("stories/day.lua"),
        "done \"{T4}\" and day() > (kept(\"{T4}\", \"day\") or 0)",
    ),
];
/// The one who has something on their mind calls out to the player.
const CALL: &str = r#"
every(4, function()
  if begun() or done() or keep.called or not near(person("{REEVE}"):spot(), 9) then return end
  if {WHEN} then
    keep.called = true
    person("{REEVE}"):say "A word with thee, when thou hast one to spare."
  end
end)
"#;

fn ways(t: usize) -> &'static Ways {
    &WAYS[crate::bake::towns::LOOKS[economy::land_of(t)]]
}
/// The names of a founded town's people: who speaks for it, two neighbours,
/// and a carter.
pub fn folk_of(t: usize) -> [&'static str; 4] {
    ways(t).folk[t - FOUNDED]
}

impl Game {
    /// The tales of town `t`, as its places are.
    fn tales_of(&self, s: &Sites, square: (i32, i32)) -> Vec<PlanQuest> {
        use crate::bake::towns::{LOOKS, TOWN_NAMES, T_MARK, T_MARKET};
        let t = s.town;
        let w = ways(t);
        let look = LOOKS[economy::land_of(t)];
        let town = cap(&economy::name(t)).replace(['"', '\\'], "");
        let title = |k: usize| TALES[k].0.replace("{TOWN}", &town);
        let at = |p: (i32, i32)| format!("spot({}, {})", p.0, p.1);
        let [reeve, a, b, carter] = folk_of(t);
        // (what the head of a town is called: as in the name)
        let head = reeve.split(' ').next().unwrap_or("reeve").to_lowercase();
        let mut put: Vec<(&str, String)> = vec![
            ("TOWN", town.clone()),
            ("OTHER", economy::name(s.other)),
            ("REEVE", reeve.into()),
            ("A", a.into()),
            ("B", b.into()),
            ("CARTER", carter.into()),
            ("ROBBER", w.robber.into()),
            ("CHIEF", w.chief.into()),
            ("BEAST", w.beast.into()),
            ("BEASTS", w.beasts.into()),
            ("DARK", "skeleton".into()),
            ("GIFT", w.gift.into()),
            ("PRIZE", w.prize.into()),
            ("MARKET", TOWN_NAMES[T_MARKET + look].to_lowercase()),
            ("MARK", TOWN_NAMES[T_MARK + look].to_lowercase()),
            ("SLOT", (t - FOUNDED).to_string()),
            ("SQUARE", at(square)),
        ];
        for (n, p) in ["CAMP", "WRECK", "HIDE", "STONE", "FAR"].iter().zip(s.at) {
            put.push((n, at(p)));
        }
        let names = ["T1", "T2", "T3", "T4", "T5"];
        put.extend(names.iter().enumerate().map(|(k, n)| (*n, title(k))));
        (0..TALES.len())
            .map(|k| {
                let mut lua = format!("{}{}", TALES[k].1, CALL.replace("{WHEN}", TALES[k].2));
                lua = lua.replace("he reeve", &format!("he {head}"));
                for (n, v) in &put {
                    lua = lua.replace(&format!("{{{n}}}"), v);
                }
                PlanQuest {
                    id: FIRST + (t - FOUNDED) as u16 * PER + k as u16,
                    title: title(k),
                    form: vec![],
                    lua,
                }
            })
            .collect()
    }

    /// Now and then (`growth_tick`): a town with a market place, and all its
    /// people about, has its tales; one that is no more has none.
    pub(super) fn petitions_tick(&mut self) {
        if self.scene.is_some() || self.win != Win::None {
            return;
        }
        for t in FOUNDED..TOWNS {
            let first = FIRST + (t - FOUNDED) as u16 * PER;
            let told = self.tales.town_has(first);
            let square = (self.growth.works.iter())
                .find(|w| w.town == t && w.what == 0)
                .map(|w: &Work| (w.x, w.y));
            let Some(square) = square else {
                if told {
                    self.tales.town_drop(first, PER);
                }
                self.growth.sites.retain(|s| s.town != t);
                continue;
            };
            if told {
                continue;
            }
            let have = self.growth.sites.iter().find(|s| s.town == t).copied();
            let Some(s) = have.or_else(|| self.sites_for(t, square)) else {
                continue;
            };
            if have.is_none() {
                // (a new town in an old one's place: its tales are not told)
                for k in 0..PER {
                    self.tales.forget(first + k);
                }
                self.growth.sites.push(s);
            }
            let here = folk_of(t)[..3].iter().all(|n| self.named(n).is_some());
            if here {
                let v = self.tales_of(&s, square);
                self.tales.town_hand(v);
                return;
            }
        }
    }

    /// Somewhere open about `at`, between `r0` and `r1` tiles from it, that
    /// can be walked to and where nothing else is.
    fn open_near(&self, at: (i32, i32), r0: i32, r1: i32, wild: bool) -> Option<(i32, i32)> {
        let m = &self.map;
        let good = |x: i32, y: i32| {
            (-1..=1).all(|dy| {
                (-1..=1).all(|dx| {
                    let (a, b) = (x + dx, y + dy);
                    inb(a, b) && {
                        let i = idx(a, b);
                        matches!(m.t[i], T_GRASS | T_DIRT | T_SAND)
                            && m.passable(a, b)
                            && m.reach[i]
                            && m.building_at(a, b).is_none()
                    }
                })
            }) && m.o[idx(x, y)] == O_NONE
                && !m.road[idx(x, y)]
                && (!wild || (0..TOWNS).all(|t| !economy::there(t) || m.city_away(t, x, y) > 4))
        };
        for r in r0..=r1 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) == r && good(at.0 + dx, at.1 + dy) {
                        return Some((at.0 + dx, at.1 + dy));
                    }
                }
            }
        }
        None
    }

    fn sites_for(&mut self, t: usize, square: (i32, i32)) -> Option<Sites> {
        // (the road that carts are seen on, to the nearest there is)
        let (other, road) = vans::ways_from(t)
            .into_iter()
            .filter(|&o| economy::land_of(o) == economy::land_of(t))
            .map(|o| (o, self.goods_road((t, o, 0))))
            .filter(|(_, r)| r.len() > 12)
            .min_by_key(|(_, r)| r.len())?;
        // out of the town first, and not yet in the other
        let wild: Vec<(i32, i32)> = (road.iter().copied())
            .filter(|p| {
                self.map.city_away(t, p.0, p.1) > 6 && self.map.city_away(other, p.0, p.1) > 6
            })
            .collect();
        let along = |f: f32| {
            let v = if wild.len() > 8 { &wild } else { &*road };
            v[((v.len() as f32 * f) as usize).min(v.len() - 1)]
        };
        // (where the land is cramped they are further from where they ought
        // to be)
        let camp = self.open_near(along(0.3), 3, 40, true);
        let wreck = self.open_near(along(0.7), 1, 40, true);
        let hide = wreck.and_then(|w| self.open_near(w, 10, 40, true));
        let stone = self.open_near(square, 5, 24, false);
        let (camp, wreck, hide, stone) = (camp?, wreck?, hide?, stone?);
        let w = self.walker(0);
        let mut far = None;
        for r in [34, 30, 38, 26, 42, 22, 18] {
            for k in 0..12 {
                let a = (k as f32 + (t - FOUNDED) as f32 * 0.37) / 12.0 * std::f32::consts::TAU;
                let p = (
                    square.0 + (a.cos() * r as f32) as i32,
                    square.1 + (a.sin() * r as f32) as i32,
                );
                let land = economy::land_of(t);
                if !inb(p.0, p.1) || self.map.trade_land(p.0, p.1) != Some(land) {
                    continue;
                }
                let Some(q) = self.open_near(p, 0, 3, true) else {
                    continue;
                };
                let from = self.map.nearest_open(square.0, square.1 + 3, 5)?;
                if (self.map)
                    .find_path_as(from.0, from.1, q.0, q.1, 1, w)
                    .is_some()
                {
                    far = Some(q);
                    break;
                }
            }
            if far.is_some() {
                break;
            }
        }
        Some(Sites {
            town: t,
            other,
            at: [camp, wreck, hide, stone, far?],
        })
    }
}

impl Sites {
    pub(super) fn line(&self) -> String {
        let mut s = format!(
            "{},{}",
            economy::kept_as(self.town),
            economy::kept_as(self.other)
        );
        for (x, y) in self.at {
            s.push_str(&format!(",{x},{y}"));
        }
        s
    }
    pub(super) fn parse(v: &[i32]) -> Option<Sites> {
        let [t, o, xy @ ..] = v else {
            return None;
        };
        let mut at = [(0, 0); 5];
        if xy.len() != 10 {
            return None;
        }
        for (p, q) in at.iter_mut().zip(xy.chunks(2)) {
            *p = (q[0], q[1]);
        }
        let kept = |t: i32| economy::kept_town(t.max(0) as usize);
        let (t, o) = (kept(*t), kept(*o));
        let ok = (FOUNDED..TOWNS).contains(&t)
            && (0..TOWNS).contains(&o)
            && at.iter().all(|p| inb(p.0, p.1));
        ok.then_some(Sites {
            town: t,
            other: o,
            at,
        })
    }
}
