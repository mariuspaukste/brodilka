//! The sky: the light of the hour, the weather, and the gloom under trees.
//!
//! - **Time of day**: a day is `sim::DAY` seconds in six periods. Morning to
//!   afternoon are lit as before; dusk reddens and darkens into night, when
//!   only lamps, fires and magic give light, and dawn brings it back, rosy.
//! - **Weather** changes twice a day and follows the season: showers and
//!   storms in spring and autumn, a few in summer, fog and snow in winter.
//!   It fades in and out, has its own word in the HUD, and is told in the
//!   journal when it turns. Under a roof none of it falls.
//! - **Forest**: under a thick canopy the light dims and grows green, with
//!   sun (or moon) coming through in patches.
//!
//! All of it follows from the game time and the map, so nothing is saved.
use super::*;
use crate::sim::{Sim, DAY};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Weather {
    Clear,
    Rain,
    Storm,
    Fog,
    Snow,
}

impl Weather {
    pub fn word(self) -> &'static str {
        match self {
            Weather::Clear => "",
            Weather::Rain => "rain",
            Weather::Storm => "storm",
            Weather::Fog => "fog",
            Weather::Snow => "snow",
        }
    }
    fn news(self) -> &'static str {
        match self {
            Weather::Clear => "The weather clears.",
            Weather::Rain => "Rain begins to fall.",
            Weather::Storm => "Thunder rolls over the hills: a storm is coming.",
            Weather::Fog => "A fog comes down.",
            Weather::Snow => "Snow begins to fall.",
        }
    }
}

/// seconds each spell of weather lasts: half a day
const SPELL: f32 = DAY / 2.0;
/// days from one new moon to the next
pub const MOON_DAYS: i64 = 8;

fn mix(slot: i64) -> f32 {
    let mut h = (slot as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5eed_c0de;
    h ^= h >> 29;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 32;
    (h % 10_000) as f32 / 10_000.0
}

impl Game {
    /// The sun goes out by degrees, is gone a while, and comes back.
    pub(super) fn eclipse_tick(&mut self, dt: f32) {
        let (k, left) = &mut self.eclipse;
        if *k == 0.0 && *left <= 0.0 {
            return;
        }
        *left = (*left - dt).max(0.0);
        // (it begins to come back in time to be whole again at the end)
        *k = if *left > 5.0 {
            (*k + dt / 5.0).min(1.0)
        } else {
            (*k - dt / 5.0).max(0.0)
        };
    }
    /// The daylight as an eclipse leaves it: a thin violet dusk.
    pub(super) fn eclipsed(&self, (dark, tint): (f32, u32)) -> (f32, u32) {
        let k = self.eclipse.0;
        let k = k * k * (3.0 - 2.0 * k) * 0.5;
        if k <= dark {
            return (dark, tint);
        }
        let c = 0x1a1238ff;
        (
            k,
            if dark > 0.0 {
                crate::render::mix(tint, c, 0.5)
            } else {
                c
            },
        )
    }

    /// How dark it is from the hour, 0 (day) to about 0.65 (deep night), and
    /// the colour the light takes.
    pub fn daylight(&self) -> (f32, u32) {
        // (the build studio may be worked in by noon's light at any hour)
        let f = if self.studio.bright() {
            0.25
        } else {
            (self.time / DAY).fract()
        };
        let ease = |a: f32| 0.5 - 0.5 * (a.clamp(0.0, 1.0) * std::f32::consts::PI).cos();
        const NIGHT: f32 = 0.52;
        // under the red moon the dark is the colour of old blood
        let red = self.blood_moon_day();
        let night = if red {
            bloodmoon::BLOOD_NIGHT
        } else {
            0x0a1230ff
        };
        // the light's colour through dusk and dawn, eased from key to key so
        // it never jumps: gold, then red, then the blue of the night (or,
        // under the red moon, old blood); and back through blue to rose
        let keys = |a: f32, k: &[(f32, u32)]| -> u32 {
            let a = a.clamp(0.0, 1.0);
            for w in k.windows(2) {
                let ((a0, c0), (a1, c1)) = (w[0], w[1]);
                if a <= a1 {
                    return crate::render::mix(c0, c1, ease((a - a0) / (a1 - a0)));
                }
            }
            k[k.len() - 1].1
        };
        match f {
            // morning, midday, afternoon
            f if f < 0.5 => (0.0, 0),
            // dusk: the light reddens, then goes
            f if f < 4.0 / 6.0 => {
                let a = (f - 0.5) * 6.0;
                let late = if red { 0x3a0a14ff } else { 0x101830ff };
                (
                    NIGHT * ease(a),
                    keys(
                        a,
                        &[
                            (0.0, 0xc0702aff),
                            (0.35, 0xa04018ff),
                            (0.7, late),
                            (1.0, night),
                        ],
                    ),
                )
            }
            // night
            f if f < 5.0 / 6.0 => (NIGHT, night),
            // dawn: blue, then rosy, then day
            f => {
                let a = (f - 5.0 / 6.0) * 6.0;
                let early = if red { 0x2a0c18ff } else { 0x182040ff };
                (
                    NIGHT * (1.0 - ease(a)),
                    keys(
                        a,
                        &[
                            (0.0, night),
                            (0.3, early),
                            (0.7, 0xc06048ff),
                            (1.0, 0xd09058ff),
                        ],
                    ),
                )
            }
        }
    }

    /// The golden hour: a warm light low across the land at the end of the
    /// afternoon (easing into the dusk) and in the first of the morning
    /// (easing out of the dawn), 0..1; less under cloud.
    pub fn golden_hour(&self) -> f32 {
        let f = (self.time / DAY).fract();
        let tri = |f: f32, a: f32, m: f32, b: f32| {
            if f <= a || f >= b {
                0.0
            } else if f < m {
                (f - a) / (m - a)
            } else {
                (b - f) / (b - m)
            }
        };
        let evening = tri(f, 0.38, 0.5, 0.6);
        let morning = tri((f + 0.5).fract(), 0.42, 0.5, 0.57);
        evening.max(morning) * (1.0 - self.sun_veil())
    }

    /// The rose of the dawn: a pink light before the gold of the morning,
    /// 0..1; less under cloud.
    pub fn dawn_rose(&self) -> f32 {
        let f = (self.time / DAY).fract();
        let k = if f <= 0.88 || f >= 0.985 {
            0.0
        } else if f < 0.935 {
            (f - 0.88) / 0.055
        } else {
            (0.985 - f) / 0.05
        };
        k * (1.0 - self.sun_veil())
    }

    /// The moon's light tonight, 0 (new, or hidden) to 1 (full in a clear
    /// sky): it waxes and wanes over `MOON_DAYS`, cloud hides it, and none
    /// of it reaches under the ground or into the Void.
    pub fn moonlight(&self) -> f32 {
        if self.below() || self.in_void() {
            return 0.0;
        }
        self.moon_phase() * (1.0 - self.moon_veil())
    }

    /// How full the moon is, 0 (new) to 1 (full).
    pub fn moon_phase(&self) -> f32 {
        if self.dev.feast {
            return 1.0;
        }
        let day = Sim::day(self.time).rem_euclid(MOON_DAYS) as f32;
        0.5 - 0.5 * (day / MOON_DAYS as f32 * std::f32::consts::TAU).cos()
    }

    /// How much the weather hides the moon, 0..1.
    fn moon_veil(&self) -> f32 {
        let (w, k) = self.weather();
        let veil = match w {
            Weather::Clear => 0.0,
            Weather::Snow => 0.6,
            Weather::Rain => 0.8,
            Weather::Fog | Weather::Storm => 0.95,
        };
        veil * k
    }

    /// How much the weather hides the low sun's colour, 0..1.
    fn sun_veil(&self) -> f32 {
        let (w, k) = self.weather();
        let veil = match w {
            Weather::Clear => 0.0,
            Weather::Snow | Weather::Rain => 0.6,
            Weather::Fog | Weather::Storm => 0.85,
        };
        veil * k
    }

    fn weather_of(&self, slot: i64) -> Weather {
        let (x, y) = self.ents[0].tile();
        // no weather in the Ethereal Void, nor under the ground
        if self.map.in_void(x, y) || self.map.below(x, y) {
            return Weather::Clear;
        }
        // a storm breaks over the tropics while R'lyeh stands
        if self.sim.awake > 0.0 && self.map.tropic(x, y) {
            return Weather::Storm;
        }
        // the desert is dry: clear skies, now and then a haze of dust
        if self.map.in_desert(x, y) {
            let day = (slot as f32 * SPELL / DAY).floor() as i64;
            let _ = day;
            return if mix(slot) < 0.1 {
                Weather::Fog
            } else {
                Weather::Clear
            };
        }
        // (Velaquara has the tropics' weather: the rains, never snow)
        let vela = matches!(self.map.realm(x, y), R_VELA | crate::world::R_NYANZA);
        // Hrimland's is snow, or it is clear and bitter; in summer, less snow
        if self.map.in_norse(x, y) {
            let day = (slot as f32 * SPELL / DAY).floor() as i64;
            let snow = if self.sim.season(day) == "summer" {
                0.1
            } else {
                0.32
            };
            return match mix(slot) {
                h if h < snow => Weather::Snow,
                h if h < snow + 0.08 => Weather::Fog,
                _ => Weather::Clear,
            };
        }
        let w = self.weather_at(slot, self.map.tropic(x, y) || vela);
        // the empires have no seasons on the ground: their winters are wet
        if w == Weather::Snow && matches!(self.map.realm(x, y), R_ROME | R_CHINA | R_VELA) {
            return Weather::Rain;
        }
        w
    }

    /// The weather in one spell, north or in the tropics. The tropics never
    /// see snow: their winter is dry and hazy, the summer brings the monsoon.
    fn weather_at(&self, slot: i64, tropic: bool) -> Weather {
        let day = (slot as f32 * SPELL / DAY).floor() as i64;
        let h = mix(slot);
        if tropic {
            return match self.sim.season(day) {
                "summer" => match h {
                    h if h < 0.4 => Weather::Rain,
                    h if h < 0.6 => Weather::Storm,
                    _ => Weather::Clear,
                },
                "winter" => match h {
                    h if h < 0.2 => Weather::Fog,
                    _ => Weather::Clear,
                },
                "autumn" => match h {
                    h if h < 0.25 => Weather::Rain,
                    h if h < 0.32 => Weather::Storm,
                    _ => Weather::Clear,
                },
                _ => match h {
                    h if h < 0.08 => Weather::Storm,
                    h if h < 0.14 => Weather::Rain,
                    _ => Weather::Clear,
                },
            };
        }
        match self.sim.season(day) {
            "winter" => match h {
                h if h < 0.35 => Weather::Snow,
                h if h < 0.5 => Weather::Fog,
                _ => Weather::Clear,
            },
            "summer" => match h {
                h if h < 0.15 => Weather::Rain,
                h if h < 0.23 => Weather::Storm,
                _ => Weather::Clear,
            },
            "autumn" => match h {
                h if h < 0.3 => Weather::Rain,
                h if h < 0.4 => Weather::Storm,
                h if h < 0.55 => Weather::Fog,
                _ => Weather::Clear,
            },
            _ => match h {
                h if h < 0.3 => Weather::Rain,
                h if h < 0.38 => Weather::Storm,
                h if h < 0.48 => Weather::Fog,
                _ => Weather::Clear,
            },
        }
    }

    /// The weather now, and how far it has come in (0..1): it fades in at
    /// the start of its spell and out at the end, unless the next is the same.
    pub fn weather(&self) -> (Weather, f32) {
        if self.studio.bright() {
            return (Weather::Clear, 0.0);
        }
        if let Some(w) = self.force_weather {
            return (w, 1.0);
        }
        if let Some(w) = self.trouble_sky() {
            return w;
        }
        let slot = (self.time / SPELL).floor() as i64;
        let f = (self.time / SPELL).fract();
        let w = self.weather_of(slot);
        if w == Weather::Clear {
            return (w, 0.0);
        }
        let fade = 0.12;
        let mut k: f32 = 1.0;
        if self.weather_of(slot - 1) != w {
            k = k.min(f / fade);
        }
        if self.weather_of(slot + 1) != w {
            k = k.min((1.0 - f) / fade);
        }
        (w, k.clamp(0.0, 1.0))
    }

    /// How thick the canopy is over a tile, 0..1, from the trees around it.
    pub fn canopy(&self, x: i32, y: i32) -> f32 {
        let mut n = 0;
        for dy in -3..=3 {
            for dx in -3..=3 {
                if matches!(self.map.obj(x + dx, y + dy), O_TREE | O_BIGTREE) {
                    n += 1;
                }
            }
        }
        ((n as f32 / 49.0 - 0.18) / 0.32).clamp(0.0, 1.0)
    }

    /// Ease the forest's gloom and tell the journal when the weather turns.
    pub(super) fn sky_tick(&mut self, dt: f32) {
        let (x, y) = self.ents[0].tile();
        let target = if self.map.building_at(x, y).is_some() {
            0.0
        } else {
            self.canopy(x, y)
        };
        self.forest_view += (target - self.forest_view) * (dt * 1.2).min(1.0);
        let (w, k) = self.weather();
        let now = if k > 0.5 { w } else { Weather::Clear };
        let code = now as u8;
        if code != self.weather_seen {
            if self.weather_seen != u8::MAX && self.created {
                self.msg(now.news(), C_LORE);
            }
            self.weather_seen = code;
            self.hud_ver += 1;
        }
        let _ = Sim::day(self.time);
    }

    /// The word for the weather in the HUD, if any.
    pub fn weather_word(&self) -> &'static str {
        let (w, k) = self.weather();
        if k > 0.5 {
            w.word()
        } else {
            ""
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The light at an hour: its colour, the stronger the darker it is, and
    /// how dark (what `render::night_layer` works from).
    fn wash(g: &Game) -> [f32; 4] {
        let (dark, tint) = g.daylight();
        let a = if g.blood_moon_day() {
            (dark * 1.5).min(0.72)
        } else {
            dark * 0.35
        };
        let ch = |s: u32| ((tint >> s) & 255) as f32 * a;
        [ch(24), ch(16), ch(8), dark * 255.0]
    }

    #[test]
    fn the_light_never_jumps_through_dusk_and_dawn() {
        let mut g = Game::new(1997);
        g.create("Lumen", false, 0, "warrior", [0, 0, 0]);
        let day = Sim::day(g.time);
        let red = day + (bloodmoon::BLOOD_EVERY - 1 - day.rem_euclid(bloodmoon::BLOOD_EVERY));
        for d in [red - 1, red] {
            let mut last: Option<[f32; 4]> = None;
            for k in 0..=4000 {
                g.time = d as f32 * DAY + k as f32 / 4000.0 * DAY * 0.9999;
                let w = wash(&g);
                if let Some(l) = last {
                    for c in 0..4 {
                        assert!(
                            (w[c] - l[c]).abs() < 2.0,
                            "day {d} (red {}), hour {:.4}: {l:?} -> {w:?}",
                            d == red,
                            k as f32 / 4000.0
                        );
                    }
                }
                last = Some(w);
            }
        }
        // still the night's own colour at the dead of the night
        g.time = red as f32 * DAY + 0.75 * DAY;
        assert_eq!(g.daylight().1, bloodmoon::BLOOD_NIGHT);
        // and the golden hour comes before the dusk and after the dawn
        g.force_weather = Some(Weather::Clear);
        g.time = (red + 1) as f32 * DAY + 0.48 * DAY;
        assert!(g.golden_hour() > 0.5);
        g.time = (red + 1) as f32 * DAY + 0.01 * DAY;
        assert!(g.golden_hour() > 0.5);
        g.time = (red + 1) as f32 * DAY + 0.25 * DAY;
        assert_eq!(g.golden_hour(), 0.0);
        // and the rose before the gold of the morning
        g.time = (red + 1) as f32 * DAY + 0.935 * DAY;
        assert!(g.dawn_rose() > 0.9);
        g.time = (red + 1) as f32 * DAY + 0.5 * DAY;
        assert_eq!(g.dawn_rose(), 0.0);
        // the moon waxes and wanes, and cloud hides it
        let phases: Vec<f32> = (0..MOON_DAYS)
            .map(|d| {
                g.time = (d as f32 + 0.75) * DAY;
                g.moon_phase()
            })
            .collect();
        assert!(
            phases[0] < 0.01 && phases[(MOON_DAYS / 2) as usize] > 0.99,
            "{phases:?}"
        );
        g.time = (MOON_DAYS / 2) as f32 * DAY + 0.75 * DAY;
        assert!(g.moonlight() > 0.99);
        g.force_weather = Some(Weather::Storm);
        assert!(g.moonlight() < 0.1);
    }
}
