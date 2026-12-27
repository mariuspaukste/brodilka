//! The Sundered Sea (`world/isles.rs`): how its people dress. Tar and stripes
//! in Port Sorrow, silk on the Lotus Isle, one grey in Reckoning; and those
//! who are sent out from the two thrones (`game/thrones.rs`), and she who
//! comes by herself (`game/moss.rs`).
use super::*;
use crate::powers::LOTUS;
use crate::world::isles as w;

const BROWN: [u32; 5] = [0xa8744cff, 0x8c5c3cff, 0xc08c60ff, 0x744830ff, 0xb48058ff];
const ANY: [u32; 6] = [
    0xe0b490ff, 0xa06c48ff, 0xc89870ff, 0x6c442cff, 0xe8c4a4ff, 0x8c5c3cff,
];

fn plain(l: &mut Look) {
    (l.hat, l.helm, l.furs, l.hood, l.shield) = (0, 0, 0, 0, 0);
    (l.turban, l.sash, l.beard) = (0, 0, 0);
    (l.metal_body, l.lantern, l.robe, l.basket, l.skirt) = (false, false, false, false, false);
    l.weapon = Weapon::None;
    (l.bulk, l.scale) = (4, 100);
}
pub(super) fn isle_look(l: &mut Look, v: usize, o: u32, home: (i32, i32)) {
    let q = |k: u32| (o.wrapping_mul(0x9e37_79b9).rotate_left(k * 5) >> 8) % 1000;
    let pick = |k: u32, a: &[u32]| a[(q(k) % a.len() as u32) as usize];
    plain(l);
    l.female = o % 2 == 0;
    let part = match home {
        (_, 1912..) => 3,
        (..78, _) => 2,
        (160.., _) => 1,
        _ => 0,
    };
    match part {
        1 => {
            const SILK: [u32; 7] = [
                0x2c9c90ff, 0xe06c8cff, 0xe8a03cff, 0xf0e8dcff, 0x5c6cc0ff, 0xc83c50ff, 0x7cb048ff,
            ];
            l.skin = pick(1, &BROWN);
            l.hair = 0x1c1416ff;
            l.long_hair = l.female;
            l.body = SILK[(o / 2) as usize % 7];
            l.legs = if l.female { l.body } else { 0xf0e8dcff };
            l.sash = 0xe8b84cff;
            l.robe = l.female;
            l.turban = if !l.female && q(4) % 2 == 0 {
                pick(6, &SILK)
            } else {
                0
            };
            l.beard = if !l.female && q(5) % 3 == 0 {
                l.hair
            } else {
                0
            };
            l.boots = 0x8c5c38ff;
        }
        2 => {
            // (one grey for everybody, and a white collar)
            l.skin = pick(1, &ANY);
            l.hair = [0x34302eff, 0x5c5650ff, 0x2a2426ff][q(3) as usize % 3];
            l.long_hair = false;
            l.body = [0x74787cff, 0x686c72ff][q(4) as usize % 2];
            l.legs = 0x4c5056ff;
            l.sash = 0xd8d8d0ff;
            l.robe = q(5) % 2 == 0;
            l.boots = 0x24242aff;
        }
        3 => {
            const SUN: [u32; 5] = [0xd8c8a0ff, 0x7ca0a4ff, 0xc88c5cff, 0x9cac6cff, 0xe0d8c4ff];
            l.skin = pick(1, &ANY);
            l.hair = pick(3, &[0x5c3c20ff, 0xb08c50ff, 0x2c2018ff, 0xc8c0b4ff]);
            l.long_hair = l.female;
            l.body = SUN[(o / 2) as usize % 5];
            l.legs = pick(5, &SUN);
            l.sash = pick(6, &[0xa8482cff, 0x3c6c70ff]);
            l.hat = if q(7) % 2 == 0 { 0xd8bc78ff } else { 0 };
            l.boots = 0x8c6844ff;
        }
        _ => {
            const TAR: [u32; 7] = [
                0x7c2c2cff, 0x2c3c54ff, 0xc8bca4ff, 0x3c5c4cff, 0x8c6430ff, 0x4c3448ff, 0xa85c30ff,
            ];
            l.skin = pick(1, &ANY);
            l.hair = pick(3, &[0x1c1814ff, 0x7c3c1cff, 0x5c4c3cff, 0xb49048ff]);
            l.long_hair = l.female || q(4) % 3 == 0;
            l.beard = if l.female || q(5) % 2 == 0 { 0 } else { l.hair };
            l.body = TAR[(o / 2) as usize % 7];
            l.legs = [0x3c342cff, 0x54483cff, 0x2c3444ff][q(6) as usize % 3];
            l.sash = pick(7, &[0xb82c28ff, 0xd8a838ff, 0x2c7c74ff]);
            l.turban = if q(8) % 5 < 2 {
                pick(9, &[0xb82c28ff, 0x24242cff, 0xd8a838ff])
            } else {
                0
            };
            l.boots = 0x241c18ff;
            l.bulk = (q(11) % 12) as u8;
            if l.turban != 0 {
                l.long_hair = false;
            }
        }
    }
    if v == V_GUARD {
        (l.turban, l.hat, l.robe) = (0, 0, false);
        l.bulk = 14;
        match part {
            1 => {
                (l.metal_body, l.helm, l.body) = (true, 0xe0b048ff, 0xe8dcc0ff);
                (l.weapon, l.shield) = (Weapon::Halberd, 0);
            }
            2 => {
                (l.metal_body, l.helm, l.body) = (true, 0x60646cff, 0x585c64ff);
                l.weapon = Weapon::Halberd;
            }
            _ => (l.weapon, l.turban) = (Weapon::Sword, 0x24242cff),
        }
    }
    if v == V_RAJA {
        plain(l);
        match home {
            // teal, and gold at the hem; marigolds are too small to see
            w::EMPRESS_POST => {
                (l.female, l.long_hair, l.robe) = (true, true, true);
                (l.skin, l.hair) = (0xe4b48cff, 0x18141aff);
                (l.body, l.legs, l.sash) = (0x2c9c90ff, 0x2c9c90ff, 0xf0b850ff);
                (l.boots, l.scale) = (0xe0b048ff, 103);
            }
            w::VANTH_POST => {
                (l.female, l.long_hair, l.robe) = (false, false, true);
                (l.skin, l.hair) = (0xdcc4b0ff, 0x8c8c90ff);
                (l.body, l.legs, l.sash) = (0x34363eff, 0x24262cff, 0xb8bcc0ff);
                (l.boots, l.scale, l.bulk) = (0x18181cff, 106, 0);
            }
            w::FATHOM_POST => {
                (l.female, l.long_hair) = (true, true);
                (l.skin, l.hair, l.hat) = (0xb07c54ff, 0xa83c1cff, 0x20202aff);
                (l.body, l.legs, l.sash) = (0x7c1c28ff, 0x2c2830ff, 0xe0b048ff);
                (l.boots, l.weapon, l.bulk, l.scale) = (0x1c1614ff, Weapon::Sword, 8, 104);
            }
            w::FENCE_POST => {
                l.female = false;
                (l.skin, l.hair, l.beard) = (0xe0b490ff, 0x5c4c3cff, 0x5c4c3cff);
                (l.body, l.legs, l.sash) = (0x8c7430ff, 0x4c3c2cff, 0x5c2c50ff);
                (l.hat, l.boots, l.bulk, l.scale) = (0x4c3c2cff, 0x2c2018ff, 26, 95);
            }
            _ => {
                (l.female, l.long_hair, l.robe) = (true, true, true);
                (l.skin, l.hair) = (0xc89870ff, 0xd8d4ccff);
                (l.body, l.legs, l.sash) = (0x6c8c70ff, 0x54705cff, 0xd8c8a0ff);
                (l.hat, l.boots, l.scale) = (0xd8bc78ff, 0x8c6844ff, 94);
            }
        }
    }
}
/// Whoever stands by a flag in a town's square, for the one or the other.
pub(super) fn envoy_look(l: &mut Look, side: u8, o: u32) {
    plain(l);
    l.robe = true;
    if side == LOTUS {
        l.female = o == 12;
        (l.skin, l.hair, l.long_hair) = (0x9c6844ff, 0x1c1416ff, l.female);
        l.body = if l.female { 0xf0e8dcff } else { 0xe8a03cff };
        (l.legs, l.sash, l.boots) = (l.body, 0xe06c8cff, 0x8c5c38ff);
    } else {
        l.female = false;
        (l.skin, l.hair, l.long_hair) = (0xd8bca4ff, 0x4c4844ff, false);
        l.body = if o == 4 { 0x34363eff } else { 0x74787cff };
        (l.legs, l.sash, l.boots) = (0x34363eff, 0xd8d8d0ff, 0x18181cff);
    }
}
/// Moss-green, a great many pockets, and a straw hat with a hole in it.
pub(super) fn moss_look(l: &mut Look) {
    plain(l);
    (l.female, l.long_hair, l.robe) = (true, true, true);
    (l.skin, l.hair) = (0xc08c64ff, 0xe4e0d8ff);
    (l.body, l.legs, l.sash) = (0x5c7440ff, 0x4c5c34ff, 0x8c4c6cff);
    (l.hat, l.boots, l.bulk, l.scale) = (0xc8a458ff, 0x5c4028ff, 12, 92);
}
