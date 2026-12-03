//! Dev tool: the whole map's minimap colours as raw RGBA (W x H).
//! cargo run --release --example minimap -- OUT.rgba
fn main() {
    let out = std::env::args().nth(1).unwrap_or("/tmp/mini.rgba".into());
    let g = brodilka::game::Game::new(1997);
    let n = (brodilka::world::W * brodilka::world::H) as usize;
    let b: Vec<u8> = (0..n).flat_map(|i| g.mini_px(i)).collect();
    std::fs::write(&out, b).unwrap();
    println!("{} {}", brodilka::world::W, brodilka::world::H);
}
