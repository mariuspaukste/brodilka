//! The fields, as the year turns.
//!
//! A field of grain is drawn as a mass standing up from its furrows, lit on
//! top, its sides showing only at the field's edge, rows running across it
//! and ears speckled over it, leaning a little in the wind. Through the
//! year it goes from bare ploughed earth to shoots, to green, to gold, to
//! stooks of sheaves on the stubble and back to the plough: wheat and
//! barley (barley paler and a little earlier), flax with its blue flowers
//! in June, cabbages in their rows. In the tropics the seasons are the
//! rains: sugarcane stands tall the year round and is cut in the dry
//! winter, maize sends up its tassels in autumn, and rice grows green out
//! of flooded paddies.

use super::*;

/// How a field stands now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Growth {
    Bare,
    /// how far grown, 0 to 1, and how ripe (0 green to 1 gold)
    Up(f32, f32),
    /// in flower (flax)
    Flower,
    /// cut, the sheaves stooked on the stubble
    Stooks,
    Stubble,
}

/// What a crop looks like on a day of the year (`month` 1 to 12, `frac`
/// how far through it).
pub(super) fn growth(crop: u8, month: i32, frac: f32) -> Growth {
    use Growth::*;
    let m = month as f32 + frac - 1.0; // 0.0 = the start of the year
    let ramp = |a: f32, b: f32| ((m - a) / (b - a)).clamp(0.0, 1.0);
    match crop {
        CROP_WHEAT | CROP_BARLEY => {
            // barley comes on a few weeks ahead of wheat
            let e = if crop == CROP_BARLEY { 0.4 } else { 0.0 };
            if m < 2.0 - e || m >= 10.3 {
                Bare
            } else if m < 6.0 - e {
                Up(ramp(2.0 - e, 5.2 - e).max(0.08), 0.0)
            } else if m < 8.0 - e {
                Up(1.0, ramp(6.0 - e, 7.6 - e))
            } else if m < 9.0 - e {
                Stooks
            } else {
                Stubble
            }
        }
        CROP_FLAX => {
            if !(3.0..9.5).contains(&m) {
                Bare
            } else if m < 5.0 {
                Up(ramp(3.0, 5.0).max(0.08), 0.0)
            } else if m < 6.5 {
                Flower
            } else if m < 8.0 {
                Up(0.9, ramp(6.5, 7.8))
            } else if m < 8.8 {
                Stooks
            } else {
                Stubble
            }
        }
        CROP_CABBAGE => {
            if (2.3..10.5).contains(&m) {
                Up(ramp(2.3, 6.0).max(0.15), 0.0)
            } else {
                Bare
            }
        }
        // the tropics: cane stands all year, cut in the dry winter
        CROP_CANE => {
            if m < 1.5 {
                Stubble
            } else {
                Up(ramp(1.5, 7.0).max(0.15), 0.0)
            }
        }
        CROP_MAIZE => {
            if !(4.0..11.0).contains(&m) {
                Bare
            } else if m < 9.0 {
                Up(ramp(4.0, 7.5).max(0.1), ramp(8.0, 9.0))
            } else {
                Up(1.0, 1.0)
            }
        }
        // rice: planted out with the rains, golden by the end of autumn
        _ => {
            if m < 5.0 {
                Bare
            } else if m < 10.5 {
                Up(ramp(5.0, 8.0).max(0.15), ramp(9.0, 10.5))
            } else {
                Stubble
            }
        }
    }
}

impl Game {
    /// A crop tile.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn crop(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        crop: u8,
        z: f32,
        t: f32,
    ) {
        let day = crate::sim::Sim::day(self.time);
        let (_, month, d) = self.sim.date(day);
        let g = growth(crop, month, (d - 1) as f32 / 30.0);
        let ink = self.pix.max(z);
        let (hw, hh) = (32.0 * z, 16.0 * z);
        let rice = crop == CROP_RICE;
        c.outline(0, 0.0);
        if rice && !matches!(g, Growth::Stubble) {
            // the paddy's water over the mud
            c.fill(0x3a5a7a70);
            c.poly(&[(sx, sy - hh), (sx + hw, sy), (sx, sy + hh), (sx - hw, sy)]);
            c.fill(0xc8d8e830);
            c.poly(&[
                (sx - hw * 0.4, sy - hh * 0.4),
                (sx, sy - hh * 0.6),
                (sx + hw * 0.2, sy - hh * 0.3),
            ]);
        }
        let h1 = |x: i32, y: i32, k: i32| h2(x, y, k);
        let (grow, ripe) = match g {
            Growth::Bare => return,
            Growth::Stubble | Growth::Stooks => {
                // short pale stalks in rows
                c.stroke(0xb8a060c0, ink);
                for k in 0..6 {
                    let (u, v) = (h1(x, y, 40 + k) - 0.5, h1(x, y, 50 + k) - 0.5);
                    let (px, py) = (sx + (u - v) * hw, sy + (u + v) * hh);
                    c.line(px, py, px, py - 2.5 * z);
                }
                if g == Growth::Stooks && (x + y) % 2 == 0 {
                    // a stook: sheaves leant together in a little tent
                    let (px, py) = (sx + (h1(x, y, 7) - 0.5) * hw * 0.6, sy);
                    c.outline(INK, ink);
                    c.fill(0xc8a050ff);
                    c.poly(&[
                        (px - 6.0 * z, py + 1.0 * z),
                        (px, py + 3.0 * z),
                        (px, py - 11.0 * z),
                    ]);
                    c.fill(0xa88038ff);
                    c.poly(&[
                        (px, py + 3.0 * z),
                        (px + 6.0 * z, py + 1.0 * z),
                        (px, py - 11.0 * z),
                    ]);
                    c.fill(0xe0c068ff);
                    c.poly(&[
                        (px - 6.0 * z, py + 1.0 * z),
                        (px, py - 3.0 * z),
                        (px, py - 11.0 * z),
                    ]);
                    c.outline(0, 0.0);
                }
                return;
            }
            Growth::Flower => (1.0, 0.0),
            Growth::Up(a, r) => (a, r),
        };
        if crop == CROP_CABBAGE {
            // cabbages in rows: blue-green heads, lit on top
            let r = (2.5 + 4.5 * grow) * z;
            for k in 0..4 {
                let (u, v) = ([-0.25, 0.25, -0.25, 0.25][k], [-0.25, -0.25, 0.25, 0.25][k]);
                let (px, py) = (sx + (u - v) * hw, sy + (u + v) * hh);
                c.outline(INK, ink);
                c.fill(0x4a7a5aff);
                c.ell(px, py - r * 0.5, r, r * 0.75);
                c.outline(0, 0.0);
                c.fill(0x7aa880ff);
                c.ell(px - r * 0.25, py - r * 0.75, r * 0.55, r * 0.4);
                c.fill(0x2a4a3a80);
                c.ell(px + r * 0.3, py - r * 0.25, r * 0.5, r * 0.35);
            }
            return;
        }
        // a standing crop: its height and colours
        let tall = match crop {
            CROP_CANE => 34.0,
            CROP_MAIZE => 28.0,
            CROP_RICE => 8.0,
            CROP_FLAX => 12.0,
            CROP_BARLEY => 11.0,
            _ => 13.0,
        };
        let h = (tall * grow).max(1.5) * z;
        let (green, gold) = match crop {
            CROP_BARLEY => (0x7a9a4aff, 0xd8c078ff),
            CROP_FLAX => (0x6a8a5aff, 0x9a7a48ff),
            CROP_CANE => (0x5a8a3aff, 0x9a9a4aff),
            CROP_MAIZE => (0x5a8a32ff, 0xc89a48ff),
            CROP_RICE => (0x6aa040ff, 0xc8b058ff),
            _ => (0x6a8a3aff, 0xd0a848ff),
        };
        // each patch of the field a little its own shade
        let col = shade(mix(green, gold, ripe), 0.94 + h1(x, y, 33) * 0.12);
        // the wind leans the tops
        let lean = (t * 1.3 + x as f32 * 0.7 + y as f32 * 0.4).sin() * (0.6 + grow) * z;
        let at = |u: f32, v: f32, up: f32| {
            (
                sx + (u - v) * hw + lean * up / h.max(1.0),
                sy + (u + v) * hh - up,
            )
        };
        let same = |nx: i32, ny: i32| {
            self.map.obj(nx, ny) == O_CROP && self.map.style[idx(nx, ny)] == crop
        };
        let (l, r, top) = (-0.5f32, 0.5f32, h);
        // the sides, at the field's edges only
        c.outline(INK, ink);
        if !same(x, y + 1) {
            c.fill(shade(col, 0.62));
            c.poly(&[at(l, r, 0.0), at(r, r, 0.0), at(r, r, top), at(l, r, top)]);
        }
        if !same(x + 1, y) {
            c.fill(shade(col, 0.78));
            c.poly(&[at(r, r, 0.0), at(r, l, 0.0), at(r, l, top), at(r, r, top)]);
        }
        c.outline(0, 0.0);
        let top_q = [at(l, l, top), at(r, l, top), at(r, r, top), at(l, r, top)];
        // the top: the grain's own texture under its colour
        self.pat(c, TEX_GRASS, self.map.surface(x, y) * LH * z + top);
        c.poly(&top_q);
        c.fill(with_a(col, 0.78));
        c.poly(&top_q);
        // the rows across it, in shade
        c.stroke(shade(col, 0.7), ink);
        for v in [-0.3f32, -0.1, 0.1, 0.3] {
            let (a, b) = (at(l, v, top), at(r, v, top));
            c.line(a.0, a.1, b.0, b.1);
        }
        // ears, tassels, flowers speckled over the top
        let (speck, n) = match g {
            Growth::Flower => (0x6a8ad8ffu32, 9),
            _ if crop == CROP_MAIZE && ripe > 0.3 => (0xe0c070ff, 5),
            _ if crop == CROP_CANE => (0x8aba5aff, 6),
            _ => (shade(col, 1.25), 16),
        };
        c.fill(speck);
        for k in 0..n {
            let (u, v) = (h1(x, y, 60 + k) - 0.5, h1(x, y, 70 + k) - 0.5);
            let (px, py) = at(u * 0.9, v * 0.9, top);
            c.rect(px - 0.75 * ink, py - 1.5 * ink, 1.5 * ink, 1.5 * ink);
        }
        if crop == CROP_CANE || crop == CROP_MAIZE {
            // the tall leaves standing up out of the mass
            c.stroke(shade(col, 1.15), ink);
            for k in 0..4 {
                let (u, v) = (h1(x, y, 80 + k) - 0.5, h1(x, y, 90 + k) - 0.5);
                let (px, py) = at(u * 0.8, v * 0.8, top);
                c.line(
                    px,
                    py,
                    px + lean * 2.0 + (k as f32 - 1.5) * 2.0 * z,
                    py - 7.0 * z,
                );
            }
        }
        c.outline(INK, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fields_turn_with_the_year() {
        // wheat: bare in winter, green in May, gold in August, stooks in
        // September
        assert_eq!(growth(CROP_WHEAT, 1, 0.5), Growth::Bare);
        assert!(matches!(growth(CROP_WHEAT, 5, 0.5), Growth::Up(g, r) if g > 0.7 && r == 0.0));
        assert!(matches!(growth(CROP_WHEAT, 8, 0.6), Growth::Up(_, r) if r > 0.9));
        assert_eq!(growth(CROP_WHEAT, 9, 0.5), Growth::Stooks);
        // flax flowers in June; cabbages stand through the summer
        assert_eq!(growth(CROP_FLAX, 6, 0.2), Growth::Flower);
        assert!(matches!(growth(CROP_CABBAGE, 8, 0.5), Growth::Up(..)));
        assert_eq!(growth(CROP_CABBAGE, 12, 0.5), Growth::Bare);
        // the tropics: cane is cut in winter, rice is green in the rains
        assert_eq!(growth(CROP_CANE, 1, 0.2), Growth::Stubble);
        assert!(matches!(growth(CROP_RICE, 8, 0.0), Growth::Up(_, r) if r < 0.1));
    }
}
