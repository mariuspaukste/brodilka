//! Dev tool: bake the tiger and write its atlas as raw RGBA.
//! cargo run --release --example tiger_sheet -- OUT.rgba  (prints "w h fw fh")
fn main() {
    let out = std::env::args().nth(1).unwrap_or("/tmp/tiger.rgba".into());
    let at = brodilka::bake::bake(&brodilka::render::tiger_look());
    std::fs::write(&out, &at.rgba).unwrap();
    println!("{} {} {} {}", at.w, at.h, at.fw, at.fh);
}
