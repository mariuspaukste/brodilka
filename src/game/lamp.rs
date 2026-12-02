//! The lantern: a thing carried, not a glow about the player.
//!
//! A lantern bought from a provisioner (or given with the starting kit) is lit
//! at dusk and put out at dawn, and it burns lamp oil while it is lit: a full
//! lantern lasts about a night, then it is filled again from a flask in the
//! pack. With no flask left it gutters out, and the player walks the night in
//! the dark with only their eyes grown used to it. It may also be shuttered by
//! hand (used from the pack) and lit again the same way.
use super::*;

/// seconds of burning in one flask of oil: a little more than a night
pub const FLASK: f32 = 240.0;
/// how dark it must be before the lantern is lit
const DUSK: f32 = 0.15;

impl Game {
    fn lantern_id() -> usize {
        static ID: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *ID.get_or_init(|| item_idx("lantern"))
    }
    fn oil_id() -> usize {
        static ID: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *ID.get_or_init(|| item_idx("oil"))
    }

    /// Whether the player has a lantern about them.
    pub fn has_lantern(&self) -> bool {
        self.pl.count(Self::lantern_id()) > 0
    }

    /// Is it dark enough for a lantern?
    fn lamp_hour(&self) -> bool {
        self.daylight().0 > DUSK || self.in_under()
    }

    /// Whether the player's lantern burns now.
    pub fn lamp_lit(&self) -> bool {
        !self.pl.ghost
            && self.lamp_hour()
            && !self.pl.lamp_off
            && (self.pl.lamp_fuel > 0.0 || self.pl.starlamp)
            && self.has_lantern()
    }

    /// Burn the oil while it is lit, fill it again from the pack when it runs
    /// dry, and say so at nightfall if there is no light to be had.
    pub(crate) fn lamp_tick(&mut self, dt: f32) {
        if !self.lamp_hour() || self.pl.ghost {
            self.pl.lamp_told = false;
            return;
        }
        if !self.has_lantern() {
            if !self.pl.lamp_told {
                self.pl.lamp_told = true;
                self.msg(
                    "Night falls. Without a lantern thou canst scarce see thy hand before thee.",
                    C_WARN,
                );
            }
            return;
        }
        if self.pl.lamp_off || self.pl.starlamp {
            return;
        }
        if self.pl.lamp_fuel > 0.0 {
            self.pl.lamp_fuel = (self.pl.lamp_fuel - dt).max(0.0);
            if self.pl.lamp_fuel > 0.0 {
                return;
            }
        }
        // dry: fill it from a flask, if there is one
        if self.pl.take(Self::oil_id(), 1) {
            self.pl.lamp_fuel = FLASK;
            let left = self.pl.count(Self::oil_id());
            self.msg(
                &match left {
                    0 => "You fill thy lantern with thy last flask of oil.".to_string(),
                    1 => "You fill thy lantern with oil. One flask is left.".to_string(),
                    n => format!("You fill thy lantern with oil. {n} flasks are left."),
                },
                C_SYS,
            );
            self.touch_ui();
        } else if !self.pl.lamp_told {
            self.pl.lamp_told = true;
            self.msg(
                "Thy lantern gutters and dies. Thou hast no oil left to fill it.",
                C_WARN,
            );
        }
    }

    /// Hours of light left: what is in the lantern and the flasks in the
    /// pack (none for a starlit lantern: it never runs dry).
    pub fn lamp_hours(&self) -> Option<i32> {
        if self.pl.starlamp {
            return None;
        }
        let secs = self.pl.lamp_fuel + self.pl.count(Self::oil_id()) as f32 * FLASK;
        Some((secs / (crate::sim::DAY / 24.0)).round() as i32)
    }

    /// The lantern from the bar (or O): shutter it or open it, or say there
    /// is none.
    pub(crate) fn lamp_button(&mut self) {
        if self.pl.ghost {
            self.msg("A ghost carries no lantern.", C_SYS);
        } else if self.has_lantern() {
            self.toggle_lamp();
        } else {
            self.msg("Thou hast no lantern. A provisioner sells them.", C_WARN);
        }
    }

    /// The lantern used from the pack: shutter it, or open it again.
    pub(crate) fn toggle_lamp(&mut self) {
        self.pl.lamp_off = !self.pl.lamp_off;
        self.sfx_me(super::sfx::S_CLICK);
        let hours = (self.pl.lamp_fuel / (crate::sim::DAY / 24.0)).round() as i32;
        let line = if self.pl.lamp_off {
            "You shutter thy lantern.".to_string()
        } else if self.pl.starlamp {
            "Starlight wells up behind the glass again.".to_string()
        } else if self.pl.lamp_fuel <= 0.0 && self.pl.count(Self::oil_id()) == 0 {
            "Thy lantern is dry. A provisioner sells lamp oil.".to_string()
        } else if self.lamp_hour() {
            self.pl.lamp_told = false;
            "You open thy lantern's shutter.".to_string()
        } else {
            format!("Thy lantern shall be lit at dusk. It holds oil for about {hours} hours.")
        };
        self.msg(&line, C_SYS);
        self.touch_ui();
    }

    /// A flask of oil used from the pack: fill the lantern.
    pub(crate) fn pour_oil(&mut self) {
        if !self.has_lantern() {
            self.msg("Thou hast no lantern to fill.", C_WARN);
            return;
        }
        if self.pl.starlamp {
            self.msg("Thy lantern burns with starlight. It wants no oil.", C_SYS);
            return;
        }
        if self.pl.lamp_fuel > FLASK * 0.75 {
            self.msg("Thy lantern is near full already.", C_SYS);
            return;
        }
        self.pl.take(Self::oil_id(), 1);
        self.pl.lamp_fuel = FLASK;
        self.pl.lamp_told = false;
        self.msg("You fill thy lantern with oil.", C_SYS);
        self.touch_ui();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_night(g: &mut Game) {
        g.time = crate::sim::DAY * 0.75;
    }

    #[test]
    fn the_lantern_burns_oil_and_goes_out_without_it() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "warrior", [0, 0, 0]);
        assert!(g.has_lantern(), "everyone sets out with a lantern");
        at_night(&mut g);
        assert!(g.lamp_lit());
        let flasks = g.pl.count(item_idx("oil"));
        assert!(flasks >= 1);
        // a night's burning empties it, and it is filled from the pack
        for _ in 0..(FLASK as i32 + 2) {
            g.lamp_tick(1.0);
        }
        assert!(g.lamp_lit());
        assert_eq!(g.pl.count(item_idx("oil")), flasks - 1);
        // with no oil left it dies
        let oil = item_idx("oil");
        let n = g.pl.count(oil);
        g.pl.take(oil, n);
        for _ in 0..(FLASK as i32 + 2) {
            g.lamp_tick(1.0);
        }
        assert!(!g.lamp_lit());
        // a flask brings it back
        g.pl.add(Item::new(oil, 1));
        g.pour_oil();
        assert!(g.lamp_lit());
        // shuttered, it gives no light and burns nothing
        g.toggle_lamp();
        assert!(!g.lamp_lit());
        let f = g.pl.lamp_fuel;
        g.lamp_tick(10.0);
        assert_eq!(g.pl.lamp_fuel, f);
        g.toggle_lamp();
        assert!(g.lamp_lit());
        // by day it is not lit
        g.time = crate::sim::DAY * 0.25;
        assert!(!g.lamp_lit());
    }

    #[test]
    fn an_old_save_is_given_a_lantern() {
        let mut g = Game::new(1997);
        g.create("Wren", false, 0, "mage", [0, 0, 0]);
        let s = g.save();
        let old: String = s
            .lines()
            .filter(|l| !l.starts_with("lamp="))
            .map(|l| {
                if let Some(p) = l.strip_prefix("pack=") {
                    let keep: Vec<&str> = p
                        .split(';')
                        .filter(|i| !i.starts_with("lantern*") && !i.starts_with("oil*"))
                        .collect();
                    format!("pack={}\n", keep.join(";"))
                } else {
                    format!("{l}\n")
                }
            })
            .collect();
        let mut h = Game::new(1997);
        assert!(h.load(&old));
        assert!(h.has_lantern());
        at_night(&mut h);
        assert!(h.lamp_lit());
        // and a new save keeps the lantern's state
        h.pl.lamp_off = true;
        h.pl.lamp_fuel = 33.0;
        let s2 = h.save();
        let mut k = Game::new(1997);
        assert!(k.load(&s2));
        assert!(k.pl.lamp_off);
        assert!((k.pl.lamp_fuel - 33.0).abs() < 1.0);
    }
}
