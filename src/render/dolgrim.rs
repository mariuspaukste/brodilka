//! Drawing what is Dolgrim's alone (`world/dolgrim.rs`): the shafts of grey
//! daylight that fall into its halls from windows cut high in the mountain.
use super::*;

impl Game {
    /// A shaft of daylight: a pale beam slanting down out of the dark above
    /// onto a pool of light on the floor, dust turning slowly in it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn light_shaft(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        sx: f32,
        sy: f32,
        z: f32,
        t: f32,
        lights: &mut Vec<(f32, f32, f32, u32)>,
    ) {
        let beam = 0xc8d8f0ffu32;
        let top = sy - 420.0 * z;
        let lean = 70.0 * z;
        c.outline(0, 0.0);
        // the beam, fading in layers, widest at the floor
        for (k, a) in [(0.0f32, 0.07f32), (0.35, 0.07), (0.65, 0.08)] {
            let w = (1.0 - k) * 34.0 * z;
            c.alpha(a);
            c.fill(beam);
            c.poly(&[
                (sx - lean - w * 0.45, top),
                (sx - lean + w * 0.45, top),
                (sx + w, sy),
                (sx - w, sy),
            ]);
        }
        // its pool on the floor
        c.alpha(0.16);
        c.ell(sx, sy, 34.0 * z, 17.0 * z);
        c.alpha(0.1);
        c.ell(sx, sy, 22.0 * z, 11.0 * z);
        // dust, drifting down through it
        c.alpha(0.5);
        c.fill(0xe8f0ffff);
        for k in 0..7 {
            let kf = k as f32;
            let f = ((t * 0.05 + kf * 0.137 + (x * 7 + y * 3) as f32 * 0.01) % 1.0 + 1.0) % 1.0;
            let wob = (t * 0.7 + kf * 2.1).sin() * 6.0 * z;
            let px = sx - lean * (1.0 - f) + wob;
            let py = top + (sy - top) * f;
            c.rect(px, py, self.pix.max(z), self.pix.max(z));
        }
        c.alpha(1.0);
        c.outline(INK, self.pix.max(z));
        lights.push((sx, sy - 10.0 * z, 320.0, 0xb8c8e8ff));
    }
}
