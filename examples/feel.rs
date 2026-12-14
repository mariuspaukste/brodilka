//! Dev tool: how smooth walking is.
//! cargo run --release --example feel
//! Walks the player east (held key) out in the open at 30 and at 60 frames
//! a second and reports: how even the steps are from frame to frame (the
//! spread of ground covered per frame, as a share of the mean), and how
//! much the player shivers on screen (distinct art-pixel offsets of the
//! player from the snapped camera, while walking).
use brodilka::game::Game;
use brodilka::world::*;

fn main() {
    pack_chase();
    tap_walk();
    for fps in [30.0f32, 60.0] {
        let mut g = Game::new(1997);
        g.w = 390.0;
        g.h = 650.0;
        g.pix = 4.0 / 3.0;
        g.apply_zoom();
        g.create("Feel", false, 0, "warrior", [0, 0, 0]);
        // open ground with room to walk east (screen right: tile +x -y)
        let (sx, sy) = (0..N)
            .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
            .filter(|&(_, y)| y < 200 && y > 50)
            .find(|&(x, y)| {
                (0..16).all(|k| {
                    [(0, 0), (1, 0), (0, -1)].iter().all(|&(ox, oy)| {
                        let (tx, ty) = (x + k + ox, y - k + oy);
                        inb(tx, ty)
                            && g.map.passable(tx, ty)
                            && !g.map.in_wood(tx, ty)
                            && g.map.level(tx, ty) == g.map.level(x, y)
                            && g.map.building_at(tx, ty).is_none()
                    })
                })
            })
            .expect("open ground");
        g.ents[0].x = sx as f32;
        g.ents[0].y = sy as f32;
        g.snap_camera();
        let dt = 1.0 / fps;
        g.keys = 2; // east
        let (mut steps, mut offs) = (
            vec![],
            std::collections::BTreeMap::<(i32, i32), usize>::new(),
        );
        let mut last = (g.ents[0].x, g.ents[0].y);
        let mut tiles = vec![g.ents[0].tile()];
        for f in 0..(fps as usize * 10) {
            g.update(dt);
            let p = (g.ents[0].x, g.ents[0].y);
            let d = ((p.0 - last.0).powi(2) + (p.1 - last.1).powi(2)).sqrt();
            last = p;
            if tiles.last() != Some(&g.ents[0].tile()) && tiles.len() < 12 {
                tiles.push(g.ents[0].tile());
            }
            if f > 10 && d > 0.0 {
                steps.push(d);
            }
            // the player's art-pixel offset from the snapped camera, as drawn
            let a = g.zoom / g.pix;
            let (hw, hh) = (g.w / (2.0 * g.pix), g.h / (2.0 * g.pix));
            let cx = ((g.camx * a).round() - hw.round() + hw) / a;
            let cy = ((g.camy * a).round() - hh.round() + hh) / a;
            let (ix, iy) = (
                (p.0 - p.1) * 32.0,
                (p.0 + p.1) * 16.0 - g.ents[0].anim.vz * brodilka::render::LH,
            );
            let ox = (((ix - cx) * a + hw) as f32).round() as i32;
            let oy = (((iy - cy) * a + hh) as f32).round() as i32;
            if f > 10 {
                *offs.entry((ox, oy)).or_default() += 1;
            }
        }
        let n = steps.len() as f32;
        let mean = steps.iter().sum::<f32>() / n;
        let sd = (steps.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / n).sqrt();
        let min = steps.iter().cloned().fold(f32::MAX, f32::min);
        println!(
            "{fps} fps: {:.2} tiles/s, per-frame step spread {:.1}% (min {:.0}% of mean), screen offsets of the player: {}",
            mean * fps,
            100.0 * sd / mean,
            100.0 * min / mean,
            offs.len()
        );
        println!("  tiles: {:?}", tiles);
    }
}

/// A tap-walk to a spot off the eight ways: how often the figure's heading
/// on screen turns (by more than 10°) on the way, and how long it takes.
pub fn tap_walk() {
    let mut g = Game::new(1997);
    g.w = 390.0;
    g.h = 650.0;
    g.pix = 4.0 / 3.0;
    g.apply_zoom();
    g.create("Feel", false, 0, "warrior", [0, 0, 0]);
    let (sx, sy) = (0..N)
        .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
        .filter(|&(_, y)| y < 200 && y > 50)
        .find(|&(x, y)| {
            (-1..10).all(|dy| {
                (-1..12).all(|dx| {
                    let (tx, ty) = (x + dx, y + dy);
                    inb(tx, ty)
                        && g.map.passable(tx, ty)
                        && !g.map.in_wood(tx, ty)
                        && g.map.level(tx, ty) == g.map.level(x, y)
                        && g.map.building_at(tx, ty).is_none()
                        && g.map.obj(tx, ty) == O_NONE
                })
            })
        })
        .expect("an open field");
    g.ents[0].x = sx as f32;
    g.ents[0].y = sy as f32;
    // nobody about
    g.ents.truncate(1);
    g.snap_camera();
    g.walk_to(sx + 10, sy + 4, 0);
    let mut last: Option<f32> = None;
    let (mut turns, mut t) = (0, 0.0);
    let mut prev = (g.ents[0].x, g.ents[0].y);
    while !g.ents[0].path.is_empty() && t < 20.0 {
        g.update(1.0 / 60.0);
        t += 1.0 / 60.0;
        let p = (g.ents[0].x, g.ents[0].y);
        let (dx, dy) = (p.0 - prev.0, p.1 - prev.1);
        prev = p;
        if dx.abs() + dy.abs() < 1e-4 {
            continue;
        }
        // on screen
        let ang = ((dx + dy) * 16.0).atan2((dx - dy) * 32.0).to_degrees();
        if let Some(l) = last {
            let mut d = (ang - l).abs();
            if d > 180.0 {
                d = 360.0 - d;
            }
            if d > 10.0 {
                turns += 1;
            }
        }
        last = Some(ang);
    }
    println!("tap-walk 10,4 tiles off: {turns} turns on screen, {t:.2} s");
}

/// Wolves closing on a player standing in the open: the share of frames a
/// hunter stands idle while still out of reach (stop-start chasing).
pub fn pack_chase() {
    let mut g = Game::new(1997);
    g.w = 390.0;
    g.h = 650.0;
    g.pix = 4.0 / 3.0;
    g.apply_zoom();
    g.create("Feel", false, 0, "warrior", [0, 0, 0]);
    g.dev.god = true;
    let (sx, sy) = (0..N)
        .map(|i| ((i % W as usize) as i32, (i / W as usize) as i32))
        .filter(|&(_, y)| y < 200 && y > 50)
        .find(|&(x, y)| {
            (-6..7).all(|dy| {
                (-7..8).all(|dx| {
                    let (tx, ty) = (x + dx, y + dy);
                    inb(tx, ty)
                        && g.map.passable(tx, ty)
                        && !g.map.in_wood(tx, ty)
                        && g.map.level(tx, ty) == g.map.level(x, y)
                        && g.map.building_at(tx, ty).is_none()
                        && !matches!(g.map.obj(tx, ty), O_WALL | O_FENCE | O_TREE)
                })
            })
        })
        .expect("an open field");
    g.ents.truncate(1);
    g.ents[0].x = sx as f32;
    g.ents[0].y = sy as f32;
    let pid = g.ents[0].id;
    let mi = brodilka::data::mon_idx("wolf");
    for (dx, dy) in [(6, 0), (5, 3), (6, -2), (4, 5), (-6, 1)] {
        let id = g.nid();
        let mut e = brodilka::game::Ent::new(id, brodilka::game::EK::Mon(mi), "a wolf".into(), sx + dx, sy + dy, 500);
        e.combat.target = pid;
        e.combat.provoked = true;
        e.spawner = -1;
        g.ents.push(e);
    }
    let (mut idle, mut out) = (0, 0);
    let mut prev: Vec<(f32, f32)> = g.ents.iter().map(|e| (e.x, e.y)).collect();
    for _ in 0..240 {
        g.update(1.0 / 60.0);
        for (k, e) in g.ents.iter().enumerate().take(6).skip(1) {
            let d = e.dist(g.ents[0].x, g.ents[0].y);
            if d > 1.6 {
                out += 1;
                if (e.x - prev[k].0).abs() + (e.y - prev[k].1).abs() < 1e-4 {
                    idle += 1;
                }
            }
            prev[k] = (e.x, e.y);
        }
    }
    println!("pack chase: idle {:.0}% of frames out of reach", 100.0 * idle as f32 / out.max(1) as f32);
}
