//! Dev tool: paint the tellers' portraits and write the sheet as raw RGBA.
//! cargo run --release --example faces_sheet -- OUT.rgba  (prints "w h")
fn main() {
    let out = std::env::args().nth(1).unwrap_or("/tmp/faces.rgba".into());
    let (rgba, w, h) = brodilka::bake::faces::bake_faces();
    std::fs::write(&out, &rgba).unwrap();
    println!("{w} {h}");
}
