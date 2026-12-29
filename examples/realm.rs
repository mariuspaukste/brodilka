//! Dev tool: what the towns do in a hundred days, and how much of it one hears
//! and might take a hand in, in each part of the world: `realm [days] [seeds]`.
use brodilka::economy::{polity::*, *};
fn main() {
    let a: Vec<usize> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let (days, seeds) = (*a.first().unwrap_or(&2000), *a.get(1).unwrap_or(&4));
    println!(
        "{:>8} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} | news a day, and the most",
        "region", "war", "shut", "held", "fever", "case", "calm"
    );
    let mut lines: std::collections::BTreeMap<String, u32> = Default::default();
    for n in 0..REGIONS {
        let (mut on, mut news, mut most, mut calm) = ([0u32; 5], 0, 0, 0);
        for seed in 0..seeds {
            let mut e = Economy::new(0);
            e.seed = seed as u32 * 77 + 5;
            for day in 1..=days as i64 {
                let told: Vec<_> = e.run_to(day).into_iter().filter(|t| t.0 == n).collect();
                news += told.len();
                most = most.max(told.len());
                for t in &told {
                    let k: String =
                        t.1.chars()
                            .rev()
                            .take(26)
                            .collect::<Vec<_>>()
                            .into_iter()
                            .rev()
                            .collect();
                    *lines.entry(k).or_default() += 1;
                }
                let v: Vec<usize> = (0..TOWNS)
                    .filter(|&t| there(t) && region_of(t) == n)
                    .collect();
                let is = [
                    v.iter().any(|&t| e.war_of(t).is_some()),
                    v.iter()
                        .any(|&t| e.neighbours(t).iter().any(|&o| e.tie(t, o) == EMBARGO)),
                    v.iter().any(|&t| e.lord_of(t).is_some()),
                    v.iter().any(|&t| e.ill(t) > 0.0),
                    e.case().is_some_and(|c| region_of(c.origin) == n),
                ];
                for (k, b) in is.iter().enumerate() {
                    on[k] += *b as u32;
                }
                calm += !is.iter().any(|b| *b) as u32;
            }
        }
        let all = (days * seeds) as f32;
        let p = |v: u32| format!("{:5.0}%", v as f32 * 100.0 / all);
        println!(
            "{n:>8} {} {} {} {} {} {} | {:.1}, {most}",
            p(on[0]),
            p(on[1]),
            p(on[2]),
            p(on[3]),
            p(on[4]),
            p(calm),
            news as f32 / all
        );
    }
    let mut v: Vec<_> = lines.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    let (mut cases, mut more, mut some, mut worst) = (0, 0, 0, 1.0f32);
    for seed in 0..seeds {
        let mut e = Economy::new(0);
        e.seed = seed as u32 * 31 + 9;
        for day in 1..=(days * 4) as i64 {
            let had = e.case().cloned();
            e.run_to(day);
            for t in (0..TOWNS).filter(|&t| there(t)) {
                worst = worst.min(e.towns[t].people);
            }
            if let Some(c) = had.filter(|c| {
                e.case()
                    .is_none_or(|n| (n.origin, n.day) != (c.origin, c.day))
            }) {
                cases += 1;
                more += c.spread.len();
                some += !c.spread.is_empty() as usize;
            }
        }
    }
    println!(
        "{cases} cases: {some} went farther, to {:.1} towns each; fewest people {worst:.2}",
        more as f32 / some.max(1) as f32
    );
    println!("heard most often:");
    for (s, n) in v.iter().take(14) {
        println!("{n:6} ...{s}");
    }
}
