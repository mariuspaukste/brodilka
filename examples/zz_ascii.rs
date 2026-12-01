use brodilka::world::*;
fn main() {
    let a: Vec<i32> = std::env::args()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let st = a.get(5).copied().unwrap_or(1);
    let m = generate(a.get(4).copied().unwrap_or(1997) as u32);
    for y in (a[1]..a[3]).step_by(st as usize) {
        let mut s = format!("{y:3} ");
        for x in (a[0]..a[2]).step_by(st as usize) {
            let i = idx(x, y);
            let c = if m.realm(x, y) != 1 {
                ' '
            } else if m.bld[i] != 0 {
                '#'
            } else if m.t[i] == T_WATER {
                '~'
            } else if m.t[i] == T_MOUNT {
                '^'
            } else if m.road[i] {
                '='
            } else if m.o[i] == O_WALL {
                'W'
            } else if m.lv[i] > 0 {
                (b'0' + m.lv[i]) as char
            } else {
                '.'
            };
            s.push(c);
        }
        println!("{s}");
    }
    if st > 1 {
        for p in &m.pois {
            if p.2 >= 200 && p.2 < 340 {
                println!("{:?}", p);
            }
        }
        println!("raj {:?} groves {:?} gates {:?}", m.raj, m.groves, m.gates);
    }
}
