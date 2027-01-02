//! Dev tool: dump the draw commands of a few chosen views, for checking art.
//! cargo run --release --example shot -- OUTDIR "name x y zoom [floor] [hour]" ...
//! (x, y in tiles; with `-` for x and y, the view is of the town's start)
use std::fs;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or("/tmp/shot".into());
    fs::create_dir_all(&dir).unwrap();
    // SHOT_SIZE=w,h,pix: a screen that size in CSS pixels, each art pixel
    // `pix` of them wide (an iPad on its side: 1149,670,3.5)
    let size: Vec<f32> = std::env::var("SHOT_SIZE").map_or(vec![390.0, 780.0, 4.0 / 3.0], |v| {
        v.split(',').map(|x| x.parse().unwrap()).collect()
    });
    let (w, h) = (size[0], size[1] / brodilka::bake::ASPECT);
    let mut g = brodilka::game::Game::new(1997);
    g.w = w;
    g.h = h;
    g.pix = size[2];
    // SHOT_CHUNKS: the ground cached in chunks, as the game draws it
    g.ground.enabled = std::env::var("SHOT_CHUNKS").is_ok();
    // SHOT_NOROOFS: roofs drawn live, not from the roof cache
    g.ground.roof_cache = std::env::var("SHOT_NOROOFS").is_err();
    g.apply_zoom();
    let texs = brodilka::tex::textures();
    let mut meta = String::from("[");
    for (i, t) in texs.iter().enumerate() {
        fs::write(format!("{dir}/tex{i}.rgba"), &t.rgba).unwrap();
        meta.push_str(&format!(
            "{}[{},{}]",
            if i > 0 { "," } else { "" },
            t.w,
            t.h
        ));
    }
    meta.push(']');
    fs::write(format!("{dir}/tex.json"), meta).unwrap();
    fs::write(
        format!("{dir}/size.json"),
        format!("[{},{},{}]", size[0], size[1], size[2]),
    )
    .unwrap();
    fs::write(format!("{dir}/pal.bin"), brodilka::tex::palette()).unwrap();
    let _ = fs::remove_file(format!("{dir}/atlases.txt"));
    if let Ok(v) = std::env::var("LEVELS") {
        let p: Vec<i32> = v.split(',').map(|s| s.parse().unwrap()).collect();
        for y in p[1] - 5..p[1] + 5 {
            let mut row = String::new();
            for x in p[0] - 5..p[0] + 5 {
                let c = g.map.corners(x, y);
                row.push_str(&format!(
                    " {}{}{}",
                    g.map.level(x, y),
                    if g.map.is_ramp(x, y) { 'r' } else { '.' },
                    if c.iter().any(|&k| k != c[0]) {
                        '*'
                    } else {
                        ' '
                    }
                ));
            }
            eprintln!("{y}:{row}");
        }
    }
    if std::env::var("LIST").is_ok() {
        for (name, x, y) in &g.map.pois {
            eprintln!("poi {name} {x} {y}");
        }
        for b in &g.map.buildings {
            eprintln!(
                "bld {} {} {}x{} style {} vendor {} floors {}",
                b.x,
                b.y,
                b.w,
                b.h,
                b.style,
                b.vendor,
                b.floors.len()
            );
        }
    }
    eprintln!(
        "town {:?} city {:?} start {:?}",
        g.map.town, g.map.city, g.map.start
    );
    // SHOT_PEDDLER: the bone-peddler two steps east of the start
    let peddler = std::env::var("SHOT_PEDDLER").is_ok();
    // SHOT_BLOOD: tonight the moon rises red
    g.dev.blood = std::env::var("SHOT_BLOOD").is_ok();
    let class = std::env::var("SHOT_CLASS").unwrap_or("warrior".into());
    g.create("Marius", false, 0, &class, [0, 0, 0]);
    for _ in 0..10 {
        g.update(1.0 / 30.0);
    }
    // SHOT_CHEST=x,y: a dug-up treasure chest there
    if let Ok(v) = std::env::var("SHOT_CHEST") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        let id = g.nid();
        g.corpses.push(brodilka::game::Corpse {
            id,
            x: n[0],
            y: n[1],
            name: brodilka::game::treasure::CHEST.into(),
            items: vec![],
            gold: 100,
            t: 900.0,
            player: false,
            size: 1.0,
            color: 0x6a4628ff,
            look: None,
            dir8: 3,
            age: 10.0,
        });
    }
    // SHOT_HOUSE=x,y: a player's house raised on the nearest fitting ground
    if let Ok(v) = std::env::var("SHOT_HOUSE") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        let mut best = None;
        'find: for r in 0..90 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if g.map.house_fits(n[0] + dx, n[1] + dy) {
                        best = Some((n[0] + dx, n[1] + dy));
                        break 'find;
                    }
                }
            }
        }
        if let Some((bx, by)) = best {
            g.map.raise_house(bx, by);
            eprintln!("house at {bx},{by}");
        }
    }
    if std::env::var("SHOT_UNDER").is_ok() {
        let (hx, hy) = g.map.under_hatch;
        eprintln!("under hatch at {hx},{hy}");
    }
    // SHOT_SHEAR: every other sheep shorn; prints where one stands
    if std::env::var("SHOT_SHEAR").is_ok() {
        let sheep: Vec<(u32, i32, i32)> = g
            .ents
            .iter()
            .filter(|e| matches!(e.k, brodilka::game::EK::Mon(m) if brodilka::data::MONS[m].id == "sheep"))
            .map(|e| (e.id, e.x as i32, e.y as i32))
            .collect();
        for (k, s) in sheep.iter().enumerate() {
            if k % 2 == 0 {
                g.shorn.push((s.0, 600.0));
            }
        }
        if let Some(s) = sheep.first() {
            eprintln!("sheep at {},{}", s.1, s.2);
        }
    }
    // SHOT_SERPENT=x,y: a sea serpent in the water at x, y
    if let Ok(v) = std::env::var("SHOT_SERPENT") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        let mi = brodilka::data::mon_idx("seaserpent");
        let id = g.nid();
        let mut e =
            brodilka::game::Ent::new(id, brodilka::game::EK::Mon(mi), "s".into(), n[0], n[1], 100);
        e.dir8 = n.get(2).copied().unwrap_or(3) as u8;
        g.ents.push(e);
    }
    // SHOT_TREE=x,y[,dir]: a walking tree standing at x, y
    if let Ok(v) = std::env::var("SHOT_TREE") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        let mi = brodilka::data::mon_idx("walkingtree");
        let id = g.nid();
        let mut e = brodilka::game::Ent::new(
            id,
            brodilka::game::EK::Mon(mi),
            "Oldbark".into(),
            n[0],
            n[1],
            220,
        );
        e.home = (n[0], n[1]);
        e.dir8 = n.get(2).copied().unwrap_or(3) as u8;
        e.look = n.get(3).copied().unwrap_or(0) as u32;
        g.ents.push(e);
    }
    // SHOT_WEATHER=clear|fog|rain|storm|snow
    if let Ok(v) = std::env::var("SHOT_WEATHER") {
        use brodilka::game::sky::Weather;
        g.force_weather = Some(match v.as_str() {
            "rain" => Weather::Rain,
            "storm" => Weather::Storm,
            "snow" => Weather::Snow,
            "clear" => Weather::Clear,
            _ => Weather::Fog,
        });
    }
    if std::env::var("SHOT_HIDDEN").is_ok() {
        g.pl.hidden = true;
    }
    if std::env::var("SHOT_SAIL").is_ok() {
        g.pl.sailing = true;
    }
    if std::env::var("SHOT_WAR").is_ok() {
        g.pl.war = true;
    }
    // SHOT_TALES=x,y: the cellar's hatch open, and the dacoits camped at x, y
    if let Ok(v) = std::env::var("SHOT_TALES") {
        let n: Vec<i32> = v.split(',').map(|x| x.parse().unwrap()).collect();
        g.quests.cellar = 1;
        g.quests.dacoits = 1;
        g.quests.camp = (n[0], n[1]);
        g.ents[0].x = n[0] as f32;
        g.ents[0].y = (n[1] + 5) as f32;
        g.update(1.0 / 30.0);
    }
    // SHOT_FX=kind: that spell effect in flight beside the player (kept
    // still: frames are drawn without updating the game)
    let fx: Option<u8> = std::env::var("SHOT_FX").ok().map(|v| v.parse().unwrap());
    for spec in args {
        let f: Vec<&str> = spec.split_whitespace().collect();
        let name = f[0];
        let (x, y) = if f[1] == "-" {
            g.map.start
        } else {
            (f[1].parse().unwrap(), f[2].parse().unwrap())
        };
        g.zoom_mul = f.get(3).map(|s| s.parse().unwrap()).unwrap_or(1.0);
        let fl: u8 = f.get(4).map(|s| s.parse().unwrap()).unwrap_or(0);
        if let Some(hr) = f.get(5) {
            g.time = 480.0 * hr.parse::<f32>().unwrap();
        }
        // SHOT_SEASON=spring|summer|autumn|winter: the next such season
        if let Ok(s) = std::env::var("SHOT_SEASON") {
            g.console(&format!("season {s}"));
        }
        // SHOT_HALL=town,house,move,ill: that house ruling that town (0 to 3),
        // its council settled on that (`council::MOVES`), and so many in a
        // hundred down with a fever, and (if one likes) at war with that town; prints what stands where
        if let Ok(v) = std::env::var("SHOT_HALL") {
            use brodilka::economy::{council::Seat, fever::FEVER};
            let n: Vec<usize> = v.split(',').map(|x| x.parse().unwrap()).collect();
            let e = &mut g.sim.economy;
            e.polity.halls[n[0]].rules = n[1];
            e.seats[n[0]] = Seat {
                on: n[2],
                until: 1 << 40,
                advised: false,
            };
            if n[3] > 0 {
                e.begin((FEVER, n[0], n[0]), 0);
                e.fevers[n[0]].ill = n[3] as f32 / 100.0;
            }
            // (a fifth: at war with that town, and full of refugees)
            if let Some(&b) = n.get(4) {
                let (a, since) = (n[0], e.day - 20);
                e.polity.strife.shelter[a] = e.day + 9;
                let score = 0.3;
                let w = brodilka::economy::war::War { a, b, score, since };
                e.polity.strife.wars.push(w);
            }
            let (x, y) = g.map.city_mid(n[0]);
            (g.ents[0].x, g.ents[0].y) = (x as f32, y as f32);
            g.halls_dress();
            // (SHOT_CASE: and whoever knows where the fever came from: `mystery.rs`)
            if std::env::var("SHOT_CASE").is_ok() {
                g.ui_cmd(&format!("case:ask:{}", n[0]));
                g.win = brodilka::game::Win::None;
            }
            for h in &g.halls.ents {
                let e = g.ents.iter().find(|e| e.id == h.0).unwrap();
                eprintln!("{:?} at {} {}", h.1, e.x, e.y);
            }
        }
        // SHOT_FLASH: the clock set to the next flash of a storm's lightning
        if std::env::var("SHOT_FLASH").is_ok() {
            let mut t = g.clock;
            while g.sheet_flash(t) <= 0.0 && t < g.clock + 600.0 {
                t += 0.002;
            }
            g.clock = t;
        }
        g.apply_zoom();
        {
            let p = &mut g.ents[0];
            p.x = x as f32;
            p.y = y as f32;
            p.fl = fl;
            p.path.clear();
        }
        // SHOT_ILL=0.4: a fever in every town, as bad as that
        if let Ok(v) = std::env::var("SHOT_ILL") {
            let ill: f32 = v.parse().unwrap();
            for t in 0..brodilka::economy::TOWNS {
                let e = &mut g.sim.economy;
                e.begin((brodilka::economy::fever::FEVER, t, t), 0);
                e.fevers[t].ill = ill;
            }
            (0..40).for_each(|_| g.update(0.05));
        }
        // SHOT_DO="fates rival join;…": lines for the console, and then
        // SHOT_SECS (40) seconds of play, to see what comes of them
        if let Ok(v) = std::env::var("SHOT_DO") {
            g.dev.god = true;
            // (nothing else is to come by in the meantime)
            g.spawners.iter_mut().for_each(|s| s.t = 1e9);
            g.ents.retain(|e| !matches!(e.k, brodilka::game::EK::Mon(_)));
            g.update(0.05);
            for c in v.split(';') {
                eprintln!("{c}: {}", g.console(c));
            }
            let n: f32 = std::env::var("SHOT_SECS").map_or(40.0, |n| n.parse().unwrap());
            for _ in 0..(n * 20.0) as i32 {
                g.update(0.05);
            }
            for j in g.journal.iter().rev().take(6) {
                eprintln!("  {}", j.1);
            }
            for e in g.ents.iter().filter(|e| e.dist(x as f32, y as f32) < 15.0) {
                eprintln!("  {} at {:.0} {:.0}: {}", e.name, e.x, e.y, e.say.text);
            }
        }
        // SHOT_HERD: an elephant herd gathered on the ground beside the
        // player, one at its meal (prints where the herds are)
        if std::env::var("SHOT_HERD").is_ok() {
            eprintln!("herds at {:?}", g.map.herds);
            let herd: Vec<usize> = (0..g.ents.len())
                .filter(|&i| matches!(g.ents[i].k, brodilka::game::EK::Mon(m) if brodilka::data::MONS[m].id == "elephant"))
                .collect();
            let sp = herd.first().map(|&i| g.ents[i].spawner);
            let spots = [
                (2.5, 0.0, 3u8),
                (0.0, 3.0, 1),
                (3.5, 3.5, 2),
                (-1.5, 4.5, 5),
            ];
            let herd: Vec<usize> = herd
                .into_iter()
                .filter(|&i| Some(g.ents[i].spawner) == sp)
                .collect();
            for (k, &i) in herd.iter().enumerate() {
                let (dx, dy, d) = spots[k % spots.len()];
                let e = &mut g.ents[i];
                e.x = x as f32 + dx;
                e.y = y as f32 + dy;
                e.path.clear();
                e.dir8 = d;
                e.anim.vdir = d;
                e.busy_t = if k == 1 { 10.0 } else { 0.0 };
            }
        }
        // SHOT_ELEPHANT: the player bought a war elephant and sits on its neck
        if std::env::var("SHOT_ELEPHANT").is_ok() && !g.pl.riding {
            g.pl.gold = 10000;
            if g.buy_elephant(2400) {
                if let Some(i) = g.my_horse() {
                    let (px, py) = (g.ents[0].x, g.ents[0].y);
                    g.ents[i].x = px;
                    g.ents[i].y = py;
                    g.mount(i);
                }
            }
            let d: u8 = std::env::var("SHOT_ELEPHANT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3);
            g.ents[0].dir8 = d;
            g.ents[0].anim.vdir = d;
        }
        // SHOT_DRIVE=model,heading[,secs[,steer]]: the player at the controls
        // of a steam carriage standing there, heading so (radians), and
        // driven on secs with the steam full on, steering that far off
        if let Ok(v) = std::env::var("SHOT_DRIVE") {
            let n: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect();
            g.dev.god = true;
            let id = g.spawn_car(n[0] as usize).unwrap();
            let k = g.garage.find(id).unwrap();
            let z = g.car_ground(x as f32, y as f32);
            {
                let c = &mut g.garage.cars[k];
                c.x = x as f32;
                c.y = y as f32;
                c.z = z;
                c.th = n[1];
            }
            g.ents[0].x = x as f32;
            g.ents[0].y = y as f32 + 1.0;
            g.board(id);
            if n.len() > 2 {
                let steer = n.get(3).copied().unwrap_or(0.0);
                for _ in 0..(n[2] * 60.0) as usize {
                    let th = g.garage.cars[g.garage.find(id).unwrap()].th;
                    g.garage.intent.want = Some((th + steer, 1.0));
                    g.update(1.0 / 60.0);
                }
            }
            g.shake = 0.0;
        }
        g.snap_camera();
        // SHOT_BLAST=x,y,secs: the powder keg nearest x, y in the Powder Yard
        // goes off, and the view is taken secs after
        if let Ok(v) = std::env::var("SHOT_BLAST") {
            use brodilka::game::blast::BK;
            let n: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect();
            g.set_out_yard();
            if let Some(k) = g.blast.bodies.iter().position(|b| {
                b.k == BK::Powder && (b.p[0] - n[0]).abs() < 0.8 && (b.p[1] - n[1]).abs() < 0.8
            }) {
                g.blast.bodies[k].fuse = 0.01;
                g.blast.bodies[k].asleep = false;
            }
            for _ in 0..(n[2] * 60.0) as usize {
                g.update(1.0 / 60.0);
            }
            let p = &mut g.ents[0];
            p.x = x as f32;
            p.y = y as f32;
            g.shake = 0.0;
            g.snap_camera();
        }
        // SHOT_KINDLE: a crate, a keg and a log, caught alight, by the view
        if std::env::var("SHOT_KINDLE").is_ok() {
            use brodilka::game::blast::{Body, BK};
            g.force_weather = Some(brodilka::game::sky::Weather::Clear);
            for (k, dx) in [(BK::Crate, 0), (BK::Keg, 1), (BK::Log, 2)] {
                let (tx, ty) = (x + dx - 1, y - 2);
                let mut b = Body::new(0, k, [tx as f32, ty as f32, 0.0]);
                b.p[2] = g.map.surface(tx, ty) + b.ext()[2];
                b.asleep = true;
                b.burnt = 0.5 + dx as f32 * 2.0;
                g.blast.add_body(b);
            }
            for _ in 0..30 {
                g.update(1.0 / 30.0);
            }
        }
        // SHOT_FIRE=secs: the house nearest the view set alight, the view
        // taken secs after
        if let Ok(v) = std::env::var("SHOT_FIRE") {
            let secs: f32 = v.parse().unwrap();
            g.force_weather = Some(brodilka::game::sky::Weather::Clear);
            let b = g
                .map
                .buildings
                .iter()
                .filter(|b| b.part_of.is_none() && b.w >= 6)
                .min_by_key(|b| (b.x + b.w / 2 - x).abs() + (b.y + b.h / 2 - y).abs())
                .map(|b| (b.x + b.w / 2, b.y + b.h / 2))
                .unwrap();
            g.ignite(b.0, b.1, false);
            g.blaze.brigade_t = f32::MAX;
            eprintln!("fire at {b:?}");
            for _ in 0..(secs * 30.0) as usize {
                g.update(1.0 / 30.0);
            }
            // SHOT_SCAFFOLD: and then the masons come
            if std::env::var("SHOT_SCAFFOLD").is_ok() {
                g.time += brodilka::game::rebuild::SCAFFOLD_AT;
            }
            let p = &mut g.ents[0];
            p.x = x as f32;
            p.y = y as f32;
            p.path.clear();
            g.snap_camera();
        }
        // SHOT_STRIKE=dx,dy,secs: lightning strikes that far from the view's
        // middle, the view taken secs after; SHOT_HAIL=secs: it hails that long
        if let Ok(v) = std::env::var("SHOT_STRIKE") {
            let n: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect();
            g.strike_at(x + n[0] as i32, y + n[1] as i32);
            for _ in 0..(n[2] * 60.0) as usize {
                g.update(1.0 / 60.0);
            }
            g.storm.strikes.iter_mut().for_each(|s| s.t = n[2]);
            g.shake = 0.0;
            g.snap_camera();
        }
        if let Ok(v) = std::env::var("SHOT_HAIL") {
            g.dev.hail = true;
            g.dev.god = true;
            for _ in 0..(v.parse::<f32>().unwrap() * 60.0) as usize {
                g.update(1.0 / 60.0);
            }
            g.snap_camera();
        }
        // SHOT_TORNADO=dx,secs: a tornado comes down dx tiles west of the
        // view's middle and heads east through it; the view taken secs after
        if let Ok(v) = std::env::var("SHOT_TORNADO") {
            let n: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect();
            g.dev.god = true;
            g.twisters.list.push(brodilka::game::twister::Twister {
                x: x as f32 - n[0],
                y: y as f32 - 1.0,
                vx: 2.2,
                vy: 0.0,
                t: 6.0,
                life: 120.0,
                core: 1.6,
                reach: 6.4,
                seed: 7,
                devil: false,
            });
            for _ in 0..(n[1] * 60.0) as usize {
                g.update(1.0 / 60.0);
            }
            let (fx, fy) = g
                .twisters
                .list
                .first()
                .map_or((x as f32, y as f32), |t| (t.x, t.y));
            let p = &mut g.ents[0];
            p.x = fx + 3.0;
            p.y = fy + 4.0;
            p.path.clear();
            g.shake = 0.0;
            g.snap_camera();
        }
        // SHOT_CARRY: a keg set beside the player and lifted overhead
        if std::env::var("SHOT_CARRY").is_ok() {
            use brodilka::game::blast::{Body, BK};
            g.pl.str_ = 80;
            let mut b = Body::new(0, BK::Keg, [x as f32 + 0.8, y as f32, 0.0]);
            b.p[2] = g.map.surface(x + 1, y) + b.ext()[2];
            let id = g.blast.add_body(b);
            g.lift(id);
            for _ in 0..20 {
                g.update(1.0 / 60.0);
            }
            g.snap_camera();
        }
        // SHOT_QUAKE=secs: an earthquake about the view, taken secs in
        if let Ok(v) = std::env::var("SHOT_QUAKE") {
            g.dev.god = true;
            g.start_quake(x as f32 + 1.0, y as f32, 1.5);
            for _ in 0..(v.parse::<f32>().unwrap() * 60.0) as usize {
                g.update(1.0 / 60.0);
            }
            let p = &mut g.ents[0];
            p.x = x as f32;
            p.y = y as f32;
            g.shake = 0.0;
            g.snap_camera();
        }
        // SHOT_DEVIL: a dust devil beside the view; SHOT_WAKE: a boat's wake
        // trailing off behind the player
        if std::env::var("SHOT_DEVIL").is_ok() {
            g.twisters.list.push(brodilka::game::twister::Twister {
                x: x as f32 - 2.0,
                y: y as f32 - 2.0,
                vx: 0.5,
                vy: 0.0,
                t: 6.0,
                life: 60.0,
                core: 0.5,
                reach: 2.5,
                seed: 3,
                devil: true,
            });
            for _ in 0..120 {
                g.update(1.0 / 60.0);
            }
            g.snap_camera();
        }
        if std::env::var("SHOT_WAKE").is_ok() {
            for k in 0..18 {
                let a = k as f32 * 0.14;
                g.blast
                    .wake
                    .push([x as f32 - a * 2.2, y as f32 - a * 0.6, a]);
            }
        }
        // SHOT_BOOM=dx,dy,secs: a keg's blast that far from the view's middle
        if let Ok(v) = std::env::var("SHOT_BOOM") {
            let n: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect();
            g.dev.god = true;
            let (bx, by) = (x as f32 + n[0], y as f32 + n[1]);
            let z = g.map.surface(bx as i32, by as i32) + 0.4;
            g.boom([bx, by, z], 1.0, false, true);
            for _ in 0..(n[2] * 60.0) as usize {
                g.update(1.0 / 60.0);
            }
            let p = &mut g.ents[0];
            p.x = x as f32;
            p.y = y as f32;
            g.shake = 0.0;
            g.snap_camera();
        }
        // SHOT_JUMP=dir,secs: the player leaps that way, the view taken secs in
        if let Ok(v) = std::env::var("SHOT_JUMP") {
            let n: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect();
            g.ents[0].dir8 = n[0] as u8;
            g.jump();
            for _ in 0..(n[1] * 60.0) as usize {
                g.update(1.0 / 60.0);
            }
            g.snap_camera();
        }
        if peddler && g.peddler().is_none() {
            let (x, y) = g.ents[0].tile();
            let id = g.nid();
            let mut e = brodilka::game::Ent::new(
                id,
                brodilka::game::EK::Npc(brodilka::data::V_PEDDLER),
                "Mother Hesk the bone-peddler".into(),
                x + 1,
                y + 1,
                500,
            );
            e.look = 7;
            g.ents.push(e);
        }
        if let Some(kind) = fx {
            let (px, py) = (g.ents[0].x, g.ents[0].y);
            g.fx.push(brodilka::game::Fx {
                kind,
                x0: px - 3.0,
                y0: py - 1.0,
                x1: px + 2.0,
                y1: py + 1.0,
                tgt: 0,
                t: 0.25,
                dur: 0.6,
                dmg: 0,
                by_player: false,
            });
        }
        g.sprites.budget = 100000;
        g.sprites.bake_ms = f64::INFINITY;
        while g.near_cars() {
            g.bake_cars(f64::INFINITY);
        }
        // with the ground cache on, chunks and roofs are drawn into the
        // host's canvases a few frames on: the dump holds every frame's
        // commands, one after another, so the last frame finds them
        let mut all = brodilka::render::Canvas::default();
        let frames = if g.ground.enabled { 16 } else { 4 };
        // SHOT_SEE: a moment goes by first, so the circle of transparency
        // (`render/see.rs`) has opened where something covers the player
        // (kept in the dump too, with the chunks they draw)
        if std::env::var("SHOT_SEE").is_ok() {
            for _ in 0..12 {
                g.render();
                if g.ground.enabled {
                    all.append_shifted(&g.cmds, 0.0, 0.0);
                }
                g.clock += 0.05;
            }
        }
        for _ in 0..frames {
        // SHOT_PAN: the view so far to the left still (a crow on its way)
        if let Ok(v) = std::env::var("SHOT_PAN") {
            g.camx -= v.parse::<f32>().unwrap();
        }
            g.render();
            if g.ground.enabled {
                all.append_shifted(&g.cmds, 0.0, 0.0);
            }
        }
        if g.ground.enabled {
            g.cmds = all;
        }
        while let Some((id, a)) = g.sprites.pending.pop_front() {
            fs::write(format!("{dir}/atlas{id}.rgba"), &a.rgba).unwrap();
            // an atlas may come twice (its first direction, then whole):
            // the later one stands
            let old = fs::read_to_string(format!("{dir}/atlases.txt")).unwrap_or_default();
            let mut list: String = old
                .lines()
                .filter(|l| l.split(' ').next() != Some(&id.to_string()))
                .map(|l| format!("{l}\n"))
                .collect();
            list.push_str(&format!("{id} {} {}\n", a.w, a.h));
            fs::write(format!("{dir}/atlases.txt"), list).unwrap();
        }
        let b: Vec<u8> = g.cmds.cmd.iter().flat_map(|u| u.to_le_bytes()).collect();
        fs::write(format!("{dir}/{name}.hud"), g.hud_json()).unwrap();
        fs::write(format!("{dir}/{name}.cmd"), b).unwrap();
        fs::write(format!("{dir}/{name}.str"), &g.cmds.strs).unwrap();
    }
}
