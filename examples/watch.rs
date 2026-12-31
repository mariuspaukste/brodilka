//! Dev tool: look on for a while as the crow does (`src/game/crow.rs`), and say
//! what there was to be seen, and what a frame of it costs.
//!
//!     cargo run --release --example watch -- [SEED] [MINUTES] [TOWN|else] [fast]
use brodilka::game::Game;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed = a.first().and_then(|s| s.parse().ok()).unwrap_or(640);
    let mins: f32 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(5.0);
    let town = a.get(2).map_or("else", |s| s.as_str());
    let mut g = Game::new(seed);
    g.create("Watcher", false, 0, "warrior", [0, 0, 0]);
    let run = |g: &mut Game, secs: f32, tell: bool| {
        let (mut was, mut spent, mut worst) = (String::new(), 0.0, 0.0f32);
        let n = (secs / 0.05) as i32;
        for k in 0..n {
            let t = Instant::now();
            g.update(0.05);
            let ms = t.elapsed().as_secs_f32() * 1e3;
            spent += ms;
            worst = worst.max(ms);
            if let Some(c) = g.crow.as_ref().filter(|_| tell) {
                let now = format!("{} | {} | {}", c.title, c.now, c.know);
                if now != was {
                    println!("{:6.1}  {now}", k as f32 * 0.05);
                    was = now;
                }
            }
            if tell && town == "else" && k % 1800 == 1799 {
                g.ui_cmd("crow:else");
            }
        }
        println!("a frame: {:.3} ms, {worst:.1} at worst", spent / n as f32);
    };
    run(&mut g, 60.0, false);
    println!("{}", g.console(&format!("crow {}", if town == "else" { "up" } else { town })));
    if a.iter().any(|x| x == "fast") {
        g.ui_cmd("crow:fast");
    }
    run(&mut g, mins * 60.0, true);
    println!("{}", g.console("doings"));
}
