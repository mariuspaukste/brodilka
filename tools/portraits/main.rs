//! Portraits, painted without the game: `tools/portraits/look.sh sujavani`.
#![allow(dead_code)]
#[path = "../../src/bake/portraits.rs"]
mod portraits;
fn main() {
    let mut a = std::env::args().skip(1);
    let to = a.next().expect("where to put them");
    let names: Vec<String> = a.collect();
    let all = portraits::PORTRAITS.map(String::from).to_vec();
    for n in if names.is_empty() { all } else { names } {
        let px = portraits::portrait(&n).unwrap_or_else(|| panic!("no portrait {n}"));
        std::fs::write(format!("{to}/{n}.rgba"), px).unwrap();
    }
}
