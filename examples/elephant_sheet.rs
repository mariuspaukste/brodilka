//! Dev tool: bake an elephant (0 a bull, 1 a cow, 2 a calf) and write its
//! atlas as raw RGBA.
//! cargo run --release --example elephant_sheet -- OUT.rgba KIND  (prints "w h fw fh")
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let out = a.first().cloned().unwrap_or("/tmp/elephant.rgba".into());
    let kind: u32 = a.get(1).map(|s| s.parse().unwrap()).unwrap_or(0);
    let at = brodilka::bake::bake(&brodilka::render::elephant_look(kind));
    std::fs::write(&out, &at.rgba).unwrap();
    println!("{} {} {} {}", at.w, at.h, at.fw, at.fh);
}
