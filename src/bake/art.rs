//! The pictures drawn in the build studio (`world/plan.rs`, `PlanArt`),
//! each a grid of the game's own palette colours, laid out in one atlas for
//! the host as the baked things are.
//!
//! The game's own art stays in code, small models baked to pixels; these are
//! for what is quicker drawn by hand. They too are only text: rows of
//! palette numbers in the plan.
use super::{Atlas, COLS};
use crate::world::plan::{PlanArt, ART_MAX};

/// Where the picture in slot `k` lies in the atlas.
pub fn slot(k: usize) -> (usize, usize) {
    ((k % COLS) * ART_MAX, (k / COLS) * ART_MAX)
}

/// Every picture, one to a slot, in the order given.
pub fn bake_art(arts: &[PlanArt]) -> Atlas {
    let n = arts.len().max(1);
    let (w, h) = (n.min(COLS) * ART_MAX, n.div_ceil(COLS) * ART_MAX);
    let mut rgba = vec![0u8; w * h * 4];
    let pal = crate::tex::palette();
    for (k, a) in arts.iter().enumerate() {
        let (ox, oy) = slot(k);
        for (i, p) in a.px.iter().enumerate() {
            let Some(c) = p else {
                continue;
            };
            let at = ((oy + i / a.w) * w + ox + i % a.w) * 4;
            let c = *c as usize * 3;
            rgba[at..at + 3].copy_from_slice(&pal[c..c + 3]);
            rgba[at + 3] = 255;
        }
    }
    Atlas {
        w,
        h,
        fw: ART_MAX,
        fh: ART_MAX,
        rgba,
    }
}
