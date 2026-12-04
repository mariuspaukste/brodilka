//! Snow on the roofs in the North's winter: over the slopes of the houses'
//! hipped roofs, the chapel's and the abbey's slate, Gloamhold's keep and
//! the cones of the castles' turrets, with a ragged strip of tiles left bare
//! along each eave where it has slid, the courses showing faintly through
//! it, snowy ridges and chimney caps, and icicles hanging from the eaves
//! that face the street.

use super::*;

/// snow on a roof, in the light (shaded by each slope's own light)
pub(super) const ROOF_SNOW: u32 = 0xc6cad6ff;
/// an icicle: clear ice against the dark under the eaves
const ICE: u32 = 0xb8c8dcd8;

fn lerp(p: (f32, f32), q: (f32, f32), t: f32) -> (f32, f32) {
    (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)
}

impl Game {
    /// Does snow lie on the roofs at this tile? Only in the North's winter.
    pub(super) fn snowy(&self, x: i32, y: i32) -> bool {
        self.season_at(x, y) == Some(3)
    }

    /// Snow over one slope of a roof. `pts` are its eave's left and right
    /// ends, then the ridge's right and left (the same point twice for a
    /// hip's triangular end); `k` is the slope's light. All but a ragged
    /// strip along the eave lies under snow; `icicles` hang from the eave of
    /// a slope facing the street. `under` is the roof's own colour, showing
    /// through where the snow lies thin.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn snow_slope(
        &self,
        c: &mut Canvas,
        pts: &[(f32, f32); 4],
        k: f32,
        seed: i32,
        z: f32,
        icicles: bool,
        under: u32,
    ) {
        let ink = self.pix.max(z);
        // a point on the slope: `s` along the eave, `f` up toward the ridge
        let at = |s: f32, f: f32| lerp(lerp(pts[0], pts[1], s), lerp(pts[3], pts[2], s), f);
        let len = ((pts[1].0 - pts[0].0).powi(2) + (pts[1].1 - pts[0].1).powi(2)).sqrt();
        let m = ((len / (4.0 * z)).ceil() as i32).clamp(2, 80);
        // the snow's lower edge: lumpy, a long slow wave with small bites
        let edge: Vec<(f32, f32)> = (0..=m)
            .map(|j| {
                let s = j as f32 / m as f32;
                let f = 0.1 + (s * 5.3 + seed as f32 * 0.7).sin() * 0.04 + h2(seed, j, 61) * 0.07;
                at(s, f)
            })
            .collect();
        let mut cover = edge.clone();
        cover.push(pts[2]);
        cover.push(pts[3]);
        c.outline(0, 0.0);
        c.fill(shade(ROOF_SNOW, k));
        c.poly(&cover);
        // the courses beneath show as ridges in it, each with a lit crest
        for r in 1..7 {
            let f = 0.12 + r as f32 / 7.0 * 0.85;
            let (a, b) = (at(0.0, f), at(1.0, f));
            c.stroke(with_a(shade(ROOF_SNOW, k * 0.7), 0.6), ink);
            c.line(a.0, a.1, b.0, b.1);
            c.stroke(with_a(shade(ROOF_SNOW, (k * 1.12).min(1.2)), 0.5), ink);
            c.line(a.0, a.1 - ink, b.0, b.1 - ink);
        }
        // where it lies thin the roof shows through, in small dark patches
        let area = len / z;
        let n = (area / 9.0) as i32;
        for i in 0..n {
            let (s, f) = (0.05 + h2(seed, i, 63) * 0.9, 0.2 + h2(seed, i, 64) * 0.7);
            let p = at(s, f);
            c.fill(with_a(shade(under, k), 0.7));
            let w = (1.5 + h2(seed, i, 65) * 2.5) * z;
            c.rect(p.0 - w, p.1, w * 2.0, ink.max(1.2 * z));
        }
        // its edge: a shadow under the lip, and the lip lit
        c.stroke(with_a(0x0a0c14ff, 0.4), ink);
        for w in edge.windows(2) {
            c.line(w[0].0, w[0].1 + ink, w[1].0, w[1].1 + ink);
        }
        c.stroke(shade(ROOF_SNOW, (k * 1.15).min(1.2)), ink);
        for w in edge.windows(2) {
            c.line(w[0].0, w[0].1, w[1].0, w[1].1);
        }
        if icicles {
            let n = ((len / (5.0 * z)) as i32).max(1);
            c.fill(ICE);
            for j in 0..n {
                let hv = h2(seed, j, 67);
                if hv > 0.6 {
                    continue;
                }
                let p = lerp(pts[0], pts[1], (j as f32 + 0.5) / n as f32);
                let l = (2.0 + hv * 11.0) * z;
                c.poly(&[(p.0 - 0.9 * z, p.1), (p.0 + 0.9 * z, p.1), (p.0, p.1 + l)]);
            }
        }
        c.outline(INK, ink);
    }

    /// Snow along a roof's ridge from `a` to `b`.
    pub(super) fn snow_ridge(&self, c: &mut Canvas, a: (f32, f32), b: (f32, f32), z: f32) {
        let ink = self.pix.max(z);
        c.stroke(shade(ROOF_SNOW, 0.95), 2.5 * ink);
        c.line(a.0, a.1 - 0.5 * z, b.0, b.1 - 0.5 * z);
    }

    /// Snow on a cone of slate, `base` its eave ring (n + 1 points, from the
    /// left round the front to the right) and `apex` its point: a steep
    /// roof, so it holds snow only on its upper part, thinly.
    pub(super) fn snow_cone(
        &self,
        c: &mut Canvas,
        base: &[(f32, f32)],
        apex: (f32, f32),
        seed: i32,
    ) {
        let n = base.len().saturating_sub(1);
        if n == 0 {
            return;
        }
        let f: Vec<f32> = (0..=n)
            .map(|i| 0.3 + h2(seed, i as i32, 71) * 0.18)
            .collect();
        c.outline(0, 0.0);
        for i in 0..n {
            let a = std::f32::consts::PI * (i as f32 + 0.5) / n as f32;
            let lit = ((a - std::f32::consts::PI * 0.2) / std::f32::consts::PI).clamp(0.0, 1.0);
            c.fill(shade(ROOF_SNOW, 0.62 + lit * 0.4));
            c.poly(&[
                lerp(base[i], apex, f[i]),
                lerp(base[i + 1], apex, f[i + 1]),
                apex,
            ]);
        }
    }
}
