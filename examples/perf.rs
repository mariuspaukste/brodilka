//! Dev tool: how much work a frame costs, on the Rust side.
//! cargo run --release --example perf
//! Plays a new character through the town and on a long walk, at the phone
//! size the smoke test uses, and reports the time spent in update, in render
//! (and the part of it spent baking figures), the size of the draw buffer,
//! and how many atlases were baked and evicted.
use brodilka::game::Game;
use brodilka::world::*;
use std::time::Instant;

fn pct(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() as f64 - 1.0) * p) as usize]
}

fn main() {
    let t0 = Instant::now();
    let mut g = Game::new(1997);
    eprintln!("Game::new: {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    g.w = 390.0;
    g.h = 780.0 / brodilka::bake::ASPECT;
    g.pix = 4.0 / 3.0;
    g.ground.enabled = true;
    g.apply_zoom();
    let t0 = Instant::now();
    let _ = brodilka::tex::textures();
    eprintln!("textures: {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    // the loading screen's baking, before and after the character is made
    let t0 = Instant::now();
    let mut calls = 0;
    while g.preload(40.0) > 0 {
        calls += 1;
    }
    let n0 = g.sprites.pending.len();
    eprintln!(
        "preload at boot: {:.0} ms in {calls} calls, {n0} atlases",
        t0.elapsed().as_secs_f64() * 1e3
    );
    g.create("P", false, 0, "warrior", [0, 0, 0]);
    let t0 = Instant::now();
    let mut calls = 0;
    while g.preload(40.0) > 0 {
        calls += 1;
    }
    eprintln!(
        "preload after create: {:.0} ms in {calls} calls, {} atlases",
        t0.elapsed().as_secs_f64() * 1e3,
        g.sprites.pending.len() - n0
    );
    if std::env::var("NOPRELOAD").is_ok() {
        g = Game::new(1997);
        g.w = 390.0;
        g.h = 780.0 / brodilka::bake::ASPECT;
        g.pix = 4.0 / 3.0;
        g.apply_zoom();
        g.create("P", false, 0, "warrior", [0, 0, 0]);
    }

    // PERF_AT=x,y: the walk starts there instead (Velaquara: 153,784)
    if let Ok(v) = std::env::var("PERF_AT") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        g.ents[0].x = n[0] as f32;
        g.ents[0].y = n[1] as f32;
        g.snap_camera();
    }
    // PERF_SAY=line;line: said in the console first (festival lamps)
    if let Ok(v) = std::env::var("PERF_SAY") {
        for line in v.split(';') {
            eprintln!("{}", g.console(line));
        }
        g.snap_camera();
    }
    let mut s = 0x2545F4914F6CDD1Du64;
    let mut rnd = |k: i32| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s % k as u64) as i32
    };
    let dt = 1.0 / 60.0;
    let (mut up, mut re, mut cmds) = (vec![], vec![], vec![]);
    let mut first_frames = vec![];
    let mut baked = 0;
    let mut evicted = 0;
    let mut bytes = 0usize;
    // (PERF_FRAMES: how many, for a profiler)
    let frames = std::env::var("PERF_FRAMES").map_or(60 * 90, |v| v.parse().unwrap());
    let mut slow: Vec<(f64, &str, usize)> = vec![];
    for f in 0..frames {
        if f % 600 == 0 {
            let (px, py) = g.ents[0].tile();
            for _ in 0..2000 {
                let (x, y) = (px + rnd(81) - 40, py + rnd(81) - 40);
                if inb(x, y) && g.map.passable(x, y) && g.map.reach[idx(x, y)] {
                    g.ui_cmd(&format!("goto:{x}:{y}"));
                    break;
                }
            }
        }
        g.ents[0].hp = g.ents[0].mhp;
        let a = Instant::now();
        g.update(dt);
        let b = Instant::now();
        g.render();
        let c = Instant::now();
        up.push((b - a).as_secs_f64() * 1e3);
        re.push((c - b).as_secs_f64() * 1e3);
        if f < 120 {
            first_frames.push((c - a).as_secs_f64() * 1e3);
        }
        for (t, what) in [(b - a, "update"), (c - b, "render")] {
            slow.push((t.as_secs_f64() * 1e3, what, f));
        }
        cmds.push(g.cmds.cmd.len() as f64);
        if f == 3000 {
            for (op, n, w) in histogram(&g.cmds.cmd) {
                println!("  op {op:>2}: {n:>6} ops {w:>7} words");
            }
        }
        while let Some((_, a)) = g.sprites.pending.pop_front() {
            baked += 1;
            bytes += a.rgba.len();
        }
        evicted += g.sprites.evicted.drain(..).count();
    }
    let n = frames as f64;
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    println!(
        "update  mean {:.2} ms  p50 {:.2}  p95 {:.2}  max {:.2}",
        sum(&up) / n,
        pct(&mut up.clone(), 0.5),
        pct(&mut up.clone(), 0.95),
        pct(&mut up, 1.0)
    );
    println!(
        "render  mean {:.2} ms  p50 {:.2}  p95 {:.2}  max {:.2}",
        sum(&re) / n,
        pct(&mut re.clone(), 0.5),
        pct(&mut re.clone(), 0.95),
        pct(&mut re, 1.0)
    );
    println!(
        "first 2 s: mean {:.2} ms, max {:.2} ms",
        sum(&first_frames) / first_frames.len() as f64,
        pct(&mut first_frames, 1.0)
    );
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, what, f) in slow.iter().take(8) {
        println!("  slowest: {what} {ms:.0} ms at frame {f}");
    }
    println!(
        "draw buffer words  mean {:.0}  p95 {:.0}  max {:.0}",
        sum(&cmds) / n,
        pct(&mut cmds.clone(), 0.95),
        pct(&mut cmds, 1.0)
    );
    println!(
        "atlases handed over {baked} ({:.1} MB), evicted {evicted}",
        bytes as f64 / 1e6
    );
}

/// ops in one draw buffer: (op, count, words)
pub fn histogram(u: &[u32]) -> Vec<(u32, usize, usize)> {
    let sizes = |op: u32| -> usize {
        match op {
            1 | 9 | 19 | 20 => 1,
            2 | 13 => 2,
            5 | 6 | 7 | 11 | 12 => 4,
            24 => 8,
            8 => 7,
            10 => 6,
            14 => 7,
            15 => 10,
            16 | 18 => 3,
            17 => 0,
            21 => 13,
            22 => 11,
            23 => 5,
            _ => 0,
        }
    };
    let mut h = std::collections::BTreeMap::<u32, (usize, usize)>::new();
    let mut i = 0;
    while i < u.len() {
        let op = u[i];
        i += 1;
        let n = if op == 3 || op == 4 {
            1 + u[i] as usize * 2
        } else {
            sizes(op)
        };
        i += n;
        let e = h.entry(op).or_default();
        e.0 += 1;
        e.1 += n + 1;
    }
    h.into_iter().map(|(k, (a, b))| (k, a, b)).collect()
}
