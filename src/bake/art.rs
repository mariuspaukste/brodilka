//! The pictures drawn in the build studio (`world/plan.rs`, `PlanArt`),
//! each a grid of the game's own palette colours, laid out in one atlas for
//! the host as the baked things are.
//!
//! The game's own art stays in code, small models baked to pixels; these are
//! for what is quicker drawn by hand. They too are only text: rows of
//! palette numbers in the plan.
use super::Atlas;
use crate::world::plan::PlanArt;

/// how wide the atlas is, and how tall it may grow
const WIDE: usize = 2048;
const TALL: usize = 4096;

/// Where each frame of each picture lies in the atlas, side by side in rows
/// as tall as their tallest, and how tall it all is. One there is no room
/// for has no place, and is not drawn.
pub fn lay_out(arts: &[PlanArt]) -> (Vec<Vec<(u32, u32)>>, usize) {
    // the tall ones first, so little is wasted
    let mut order: Vec<usize> = (0..arts.len()).collect();
    order.sort_by_key(|&k| std::cmp::Reverse(arts[k].h));
    let mut at = vec![vec![]; arts.len()];
    let (mut x, mut y, mut row) = (0, 0, 0);
    for k in order {
        let a = &arts[k];
        for _ in 0..a.frames {
            if x + a.w > WIDE {
                (x, y, row) = (0, y + row, 0);
            }
            if y + a.h > TALL {
                at[k].clear();
                break;
            }
            at[k].push((x as u32, y as u32));
            x += a.w;
            row = row.max(a.h);
        }
    }
    (at, y + row)
}

/// Every picture, every frame, where `lay_out` has it.
pub fn bake_art(arts: &[PlanArt], at: &[Vec<(u32, u32)>], h: usize) -> Atlas {
    let (w, h) = (WIDE, h.max(1));
    let mut rgba = vec![0u8; w * h * 4];
    let pal = crate::tex::palette();
    for (a, at) in arts.iter().zip(at) {
        for (px, &(ox, oy)) in a.px.chunks(a.w * a.h).zip(at) {
            for (i, p) in px.iter().enumerate() {
                let Some(c) = p else {
                    continue;
                };
                let q = ((oy as usize + i / a.w) * w + ox as usize + i % a.w) * 4;
                let c = *c as usize * 3;
                rgba[q..q + 3].copy_from_slice(&pal[c..c + 3]);
                rgba[q + 3] = 255;
            }
        }
    }
    Atlas {
        w,
        h,
        fw: w,
        fh: h,
        rgba,
    }
}

/// The light a picture gives, if it does: the colour of its brightest
/// pixels, as bright as they can be.
pub fn glow_of(a: &PlanArt) -> Option<u32> {
    if !a.glow {
        return None;
    }
    let pal = crate::tex::palette();
    let mut px: Vec<[u32; 3]> =
        a.px.iter()
            .flatten()
            .map(|&c| [0, 1, 2].map(|j| pal[c as usize * 3 + j] as u32))
            .collect();
    px.sort_by_key(|c| std::cmp::Reverse(c[0] * 3 + c[1] * 5 + c[2] * 2));
    px.truncate((px.len() / 6).max(1));
    let sum = [0, 1, 2].map(|j| px.iter().map(|c| c[j]).sum::<u32>());
    let top = sum.into_iter().max().filter(|&m| m > 0)?;
    let [r, g, b] = sum.map(|c| c * 255 / top);
    Some(r << 24 | g << 16 | b << 8 | 255)
}
