//! Dev tool: bake a creature's whole atlas and write it as raw RGBA.
//! cargo run --release --example creature_sheet -- OUT.rgba BODY COLOR SCALE
//! (BODY as in `bake::Body`, e.g. Dragon; COLOR hex RRGGBBAA; prints
//! "w h fw fh")
use brodilka::bake::{bake, Body, Look};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let out = a.first().cloned().unwrap_or("/tmp/creature.rgba".into());
    let body = match a.get(1).map(|s| s.as_str()).unwrap_or("Dragon") {
        "Wolf" => Body::Wolf,
        "Spider" => Body::Spider,
        "Horse" => Body::Horse,
        "Slime" => Body::Slime,
        "Bat" => Body::Bat,
        "Crab" => Body::Crab,
        "Rat" => Body::Rat,
        "Tiger" => Body::Tiger,
        "Tree" => Body::Tree,
        _ => Body::Dragon,
    };
    let color =
        u32::from_str_radix(a.get(2).map(|s| s.as_str()).unwrap_or("a03018ff"), 16).unwrap();
    let scale: u16 = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(100);
    let mut look = Look::creature(body, color, scale);
    // a walking tree's leaves, moss and shape (`bake/treefolk.rs`): LEAVES
    // (hex, 0 for bare) and SHAPE after the scale
    if body == Body::Tree {
        look.hair = a
            .get(4)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .unwrap_or(0x2e4520ff);
        look.beard = 0x4e6a28ff;
        look.bulk = a.get(5).map(|s| s.parse().unwrap()).unwrap_or(0);
    }
    let at = bake(&look);
    std::fs::write(&out, &at.rgba).unwrap();
    println!("{} {} {} {}", at.w, at.h, at.fw, at.fh);
}
