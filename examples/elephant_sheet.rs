//! Dev tool: bake an elephant and write its atlas as raw RGBA: KIND 0 a
//! bull, 1 a cow, 2 a calf, 3 a bull in the Raja's war-cloth, 4 a rider on
//! one.
//! cargo run --release --example elephant_sheet -- OUT.rgba KIND  (prints "w h fw fh")
use brodilka::bake::{Look, Weapon};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let out = a.first().cloned().unwrap_or("/tmp/elephant.rgba".into());
    let kind: u32 = a.get(1).map(|s| s.parse().unwrap()).unwrap_or(0);
    let look = match kind {
        3 => {
            let mut l = brodilka::render::elephant_look(0);
            l.tack = 2;
            l
        }
        4 => {
            let mut l = Look::human(0xd09a74ff, 0x7a2a2aff, 0x3a3028ff);
            l.role = 0;
            l.hair = 0x2a1a10ff;
            l.turban = 0xd8c8a0ff;
            l.weapon = Weapon::Sword;
            l.mount = brodilka::render::elephant_look(0).skin;
            l.on_elephant = true;
            l
        }
        k => brodilka::render::elephant_look(k),
    };
    let at = brodilka::bake::bake(&look);
    std::fs::write(&out, &at.rgba).unwrap();
    println!("{} {} {} {}", at.w, at.h, at.fw, at.fh);
}
