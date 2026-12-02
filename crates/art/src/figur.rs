//! Neues Figurenmodell (2.12., Redesign): Menschen als 3D-Rig mit natürlichen Proportionen – Kopf mit
//! Augen, Brauen, Nase, Mund, Ohren; Haare, Bärte, Hüte; Kleidung in Schichten (Hemd, Mantel mit
//! Revers, Knöpfen, Kragen und Schößen, Gürtel mit Schnalle, Schärpe, Schürze, Robe, Lumpen), Hände,
//! Stiefel mit Stulpen, Waffen (Säbel, Dolch, Dreizack, Hammer, Degen, Pistole), Laterne.
//! Varianten: Skelett, Ertrunkene (bleich, Tang, leuchtende Augen). Gelenke werden je Animation
//! gestellt (Stehen, Gehen, Hieb, Rolle, Treffer, Tod, Zauber, Trinken, Sitzen, Schießen) und in HD
//! (4 Feinpixel je Weltpixel, 2 Texel je Weltpixel) mit Tuschkontur gerendert.

use crate::canvas::Canvas;
use crate::chars::Look;
use crate::rig::*;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> V3 {
    [x, y, z]
}

/// Gelenkstellung einer Figur (Bogenmaß; Vorwärts = +y, Arm/Bein 0 = hängt senkrecht)
#[derive(Clone, Copy, Default)]
struct P3 {
    bob: f32,
    hip: [f32; 2],
    knee: [f32; 2],
    sh: [f32; 2],
    out: [f32; 2],
    el: [f32; 2],
    lean: f32,
    twist: f32,
    head: f32,
    weapon: bool,
    w_rel: f32,
    sit: bool,
    lie: bool,
    roll: f32,
    cast: f32,
    drink: bool,
    shoot: i32,
}

/// Pose je Animation und Bild (Index 0 = rechte Seite der Figur, 1 = linke)
fn pose(anim: &str, f: usize) -> P3 {
    let base = P3 { weapon: true, sh: [0.22, 0.08], el: [0.55, 0.25], out: [0.08, 0.1], w_rel: 0.9, ..Default::default() };
    match anim {
        "idle" => {
            let b = [0.0, 0.25, 0.5, 0.25][f % 4];
            P3 { bob: b * 0.6, sh: [0.22 + b * 0.04, 0.08 + b * 0.05], ..base }
        }
        "walk" => {
            let ph = f as f32 / 6.0 * TAU;
            let s = ph.sin();
            let k = |o: f32| (-(ph + o).sin()).max(0.0) * 0.8;
            P3 {
                bob: (ph * 2.0).cos().abs() * 0.7,
                hip: [s * 0.5, -s * 0.5],
                knee: [k(0.5), k(0.5 + PI)],
                sh: [0.25 - s * 0.25, 0.08 + s * 0.45],
                el: [0.6, 0.3 + s.max(0.0) * 0.3],
                lean: 0.06,
                ..base
            }
        }
        "atk" => {
            let i = f.min(4);
            P3 {
                sh: [[2.7, 2.2, 1.3, 0.6, 0.45][i], [0.4, 0.35, -0.15, -0.25, 0.05][i]],
                out: [[0.25, 0.2, 0.05, -0.15, 0.0][i], 0.15],
                el: [[1.1, 0.6, 0.1, 0.15, 0.45][i], 0.4],
                hip: [[0.0, 0.1, 0.35, 0.4, 0.2][i], [-0.1, -0.15, -0.3, -0.35, -0.15][i]],
                knee: [[0.1, 0.15, 0.45, 0.5, 0.25][i], [0.05, 0.1, 0.2, 0.2, 0.1][i]],
                lean: [-0.12, 0.0, 0.18, 0.24, 0.08][i],
                twist: [0.35, 0.18, -0.22, -0.38, -0.15][i],
                w_rel: [0.2, 0.3, 0.2, 0.2, 0.4][i],
                ..base
            }
        }
        "hurt" => P3 { lean: -0.3, head: -0.3, sh: [0.7, 0.7], out: [0.5, 0.5], el: [0.8, 0.8], bob: -0.6, ..base },
        "dead" => P3 { lie: true, weapon: false, sh: [0.3, 1.2], out: [0.9, 0.7], el: [0.3, 0.6], hip: [0.2, -0.1], ..base },
        "roll" => P3 { roll: f as f32 / 5.0 * TAU, weapon: false, hip: [1.6, 1.6], knee: [2.2, 2.2], sh: [1.2, 1.2], el: [1.5, 1.5], lean: 0.6, ..base },
        "cast" => P3 { weapon: false, sh: [1.45, 1.45], out: [-0.25, -0.25], el: [0.3, 0.3], cast: f as f32 + 1.0, lean: -0.05, ..base },
        "drink" => P3 { weapon: false, sh: [0.15, [0.8, 1.9, 2.4][f.min(2)]], el: [0.4, [1.6, 2.2, 2.45][f.min(2)]], head: if f == 2 { -0.25 } else { 0.0 }, drink: true, ..base },
        "sit" => P3 { sit: true, weapon: false, hip: [1.5, 1.45], knee: [1.5, 1.45], sh: [0.75, 0.7], el: [0.9, 0.95], ..base },
        "shoot" => P3 { weapon: false, sh: [1.55, 0.2], el: [0.05, 0.4], shoot: f as i32 + 1, ..base },
        _ => base,
    }
}

struct Mats {
    skin: u16,
    skin_d: u16,
    hair: u16,
    coat: u16,
    coat_d: u16,
    lapel: u16,
    shirt: u16,
    pants: u16,
    boot: u16,
    belt: u16,
    gold: u16,
    steel: u16,
    wood: u16,
    eye_w: u16,
    dark: u16,
    band: u16,
    hat: u16,
    apron: u16,
    sash: u16,
    bone: u16,
    weed: u16,
    cast: u16,
}

fn shade_hex(c: u32, f: f32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 255) as f32 * f).clamp(0.0, 255.0) as u32) << s;
    ch(16) | ch(8) | ch(0)
}

fn mats(r: &mut Rig, l: &Look) -> Mats {
    let skin = if l.skeleton { 0xD8CFB8 } else { l.skin };
    Mats {
        skin: r.mat(mat(skin).spec(if l.drowned { 70 } else { 28 })),
        skin_d: r.mat(mat(shade_hex(skin, 0.72))),
        hair: r.mat(mat(l.hair_col).pat(Pat::Fur(1.2)).spec(40)),
        coat: r.mat(mat(l.coat).pat(Pat::Grain).spec(18)),
        coat_d: r.mat(mat(shade_hex(l.coat, 0.7)).pat(Pat::Grain)),
        lapel: r.mat(mat(shade_hex(l.coat, 1.25)).spec(24)),
        shirt: r.mat(mat(if l.shirt != 0 { l.shirt } else { 0xD8CCB4 }).pat(Pat::Grain)),
        pants: r.mat(mat(l.pants).pat(Pat::Grain).spec(14)),
        boot: r.mat(mat(0x2A1E16).spec(90)),
        belt: r.mat(mat(0x3A2416).spec(70)),
        gold: r.mat(mat(0xC8A048).spec(200)),
        steel: r.mat(mat(0xB8C0C8).spec(230)),
        wood: r.mat(mat(0x5A3E26).pat(Pat::Grain)),
        eye_w: r.mat(mat(if l.drowned || l.skeleton { 0x141016 } else { 0xEDE6DA }).spec(120)),
        dark: r.mat(mat(0x141016)),
        band: r.mat(mat(l.band_col).spec(30)),
        hat: r.mat(mat(l.hat_col).pat(Pat::Grain).spec(30)),
        apron: r.mat(mat(0xD8D0BC).pat(Pat::Grain)),
        sash: r.mat(mat(l.sash.unwrap_or(0x8A2A22)).pat(Pat::Stripes(2.0)).spec(40)),
        bone: r.mat(mat(0xD8CFB8).spec(40)),
        weed: r.mat(mat(0x2E5A3A).pat(Pat::Spots(1.5))),
        cast: r.mat(mat(l.cast_col).glow(1.8).bias(0.4).soft()),
    }
}

/// Gliedrichtung: Neigung `p` nach vorn (0 = senkrecht nach unten), Abspreizen `o` zur Seite `side`
fn limb_dir(p: f32, o: f32, side: f32) -> V3 {
    let (sp, cp) = p.sin_cos();
    let (so, co) = o.sin_cos();
    norm(v(side * so * cp.abs().max(0.3), sp * co, -cp * co))
}

/// Eine Figur als Rig (Maße in Weltpixeln bei `s` = 1; Fuß im Ursprung, Blick nach +y)
fn build(l: &Look, a: &P3, s: f32) -> Rig {
    let mut r = Rig::new();
    let m = mats(&mut r, l);
    let heavy = l.body == 1;
    let wide = if heavy { 1.2 } else if l.female { 0.9 } else { 1.0 };
    let bones = l.skeleton;
    // Höhen
    let z_hip = if a.sit { 10.0 } else { 19.0 } + a.bob;
    let thigh = 8.6;
    let shin = 8.4;
    // Rumpf-Transformation: Neigung um die Hüfte, Drehung um die Hochachse
    let piv = v(0.0, 0.0, z_hip);
    let tf = |p: V3| -> V3 {
        let q = sub(p, piv);
        let (sl, cl) = a.lean.sin_cos();
        let q = v(q[0], q[1] * cl + q[2] * sl, -q[1] * sl + q[2] * cl);
        let (st, ct) = a.twist.sin_cos();
        let q = v(q[0] * ct - q[1] * st, q[0] * st + q[1] * ct, q[2]);
        add(q, piv)
    };
    // ---------------- Beine
    for (i, side) in [(0usize, -1.0f32), (1, 1.0)] {
        let hip = v(side * 2.3 * wide, 0.0, z_hip);
        let d1 = limb_dir(a.hip[i], 0.03, side);
        let knee = add(hip, mulv(d1, thigh));
        let d2 = limb_dir(a.hip[i] - a.knee[i], 0.02, side);
        let ankle = add(knee, mulv(d2, shin));
        let leg_r = if bones { 0.75 } else { 1.85 * wide };
        let mm = if bones { m.bone } else { m.pants };
        r.tube(&[hip, knee], leg_r, leg_r * 0.85, mm);
        r.tube(&[knee, ankle], leg_r * 0.85, leg_r * 0.7, mm);
        if bones {
            r.ball(knee, 1.1, m.bone);
        }
        // Stiefel mit Stulpe und Sohle, Fuß nach vorn
        let toe = add(ankle, v(0.0, 3.2, -0.6));
        r.tube(&[add(ankle, v(0.0, -0.8, 0.4)), toe], 1.5, 1.25, if bones { m.bone } else { m.boot });
        if !bones {
            let cuff = add(knee, mulv(d2, shin * 0.45));
            r.tube(&[cuff, add(cuff, mulv(d2, 1.6))], 2.05 * wide, 1.95 * wide, m.boot);
            r.tube(&[add(ankle, v(0.0, -0.9, -0.9)), add(toe, v(0.0, 0.3, -0.3))], 1.45, 1.3, m.dark);
        }
    }
    // ---------------- Becken, Rumpf
    let z_w = z_hip + 3.5;
    let z_ch = z_hip + 8.6;
    let z_sh = z_hip + 11.8;
    if bones {
        r.ell(tf(v(0.0, 0.0, z_hip + 0.6)), v(3.2, 2.0, 1.6), m.bone);
        r.tube(&[tf(v(0.0, -0.8, z_hip)), tf(v(0.0, -1.0, z_sh))], 0.8, 0.8, m.bone);
        for k in 0..5 {
            let z = z_w + 2.0 + k as f32 * 1.4;
            let w = 3.6 - (k as f32 - 2.0).abs() * 0.4;
            r.tube(&[tf(v(-w, -0.4, z)), tf(v(-w * 0.6, 1.8, z + 0.3)), tf(v(0.0, 2.3, z + 0.4)), tf(v(w * 0.6, 1.8, z + 0.3)), tf(v(w, -0.4, z))], 0.45, 0.45, m.bone);
        }
    } else {
        r.ell(tf(v(0.0, 0.0, z_hip + 0.8)), v(4.0 * wide, 2.7 * wide, 2.6), m.pants);
        r.ell(tf(v(0.0, 0.0, z_ch)), v(4.6 * wide, 3.1 * wide, 5.4), m.shirt);
    }
    let coat = !bones || l.coat != 0x3A2E2A || l.hat == 4;
    if coat && !(bones && l.rags && l.hat != 4) {
        // Mantel: Rumpf, Revers, Knopfleiste, Kragen, Schöße (hinten und seitlich, vorn offen)
        r.ell(tf(v(0.0, -0.3, z_ch)), v(4.9 * wide, 3.2 * wide, 5.8), m.coat);
        if !l.robe {
            r.ell(tf(v(0.0, 2.6 * wide, z_ch + 1.0)), v(1.6, 0.8, 4.0), m.shirt);
        }
        for sx in [-1.0f32, 1.0] {
            r.quad(tf(v(sx * 0.9, 3.1 * wide, z_sh - 1.0)), tf(v(sx * 3.2, 2.6 * wide, z_sh - 0.6)), tf(v(sx * 1.8, 3.0 * wide, z_ch - 1.6)), tf(v(sx * 0.4, 3.2 * wide, z_ch)), m.lapel);
        }
        for k in 0..3 {
            r.dot(tf(v(1.4, 3.25 * wide, z_ch - 2.0 - k as f32 * 1.6)), 0xC8A048, 0.0, 1);
        }
        r.tube(&[tf(v(-3.0, -0.8, z_sh + 0.4)), tf(v(0.0, -1.8, z_sh + 1.2)), tf(v(3.0, -0.8, z_sh + 0.4))], 1.0, 1.0, m.coat_d);
        let hem = if l.robe { 1.5 } else if l.female && !l.apron { 6.0 } else { 9.5 };
        let hem = if a.sit { z_hip - 1.5 } else { hem };
        // Schöße als glatte, flache Ellipsoide: hinten breit, seitlich schmal (vorn offen)
        let mid = (z_w + hem) * 0.5;
        let hz = (z_w - hem) * 0.5 + 0.6;
        r.ell(tf(v(0.0, -1.7, mid)), v(4.4 * wide, 1.7, hz), m.coat);
        for sx in [-1.0f32, 1.0] {
            r.ell(tf(v(sx * 3.7 * wide, -0.3, mid)), v(1.5, 2.6 * wide, hz), m.coat);
        }
        if l.robe {
            let rz = (z_w - 1.5) * 0.5;
            r.ell(v(0.0, 0.1, 1.5 + rz), v(5.2 * wide, 4.0 * wide, rz + 0.8), m.coat);
        }
        if l.rags {
            for k in 0..6 {
                let ang = k as f32 / 6.0 * TAU;
                let p = v(ang.cos() * 4.9 * wide, ang.sin() * 3.0 - 0.6, hem + 0.6);
                r.spike(p, add(p, v(0.0, 0.0, -2.2 - (k % 2) as f32 * 1.2)), 1.0, m.coat_d);
            }
        }
    }
    if l.apron {
        r.quad(tf(v(-3.4, 3.4, z_w + 0.4)), tf(v(3.4, 3.4, z_w + 0.4)), v(3.8, 4.0, z_hip - 9.0), v(-3.8, 4.0, z_hip - 9.0), m.apron);
    }
    if !bones {
        // Gürtel mit Schnalle
        r.cyl(tf(v(0.0, 0.0, z_w - 0.6)), 4.75 * wide, 3.2 * wide, 1.3, m.belt);
        r.cube(tf(v(0.0, 3.25 * wide, z_w)), v(0.9, 0.3, 0.7), m.gold);
    }
    if l.sash.is_some() {
        r.tube(&[tf(v(-4.0, 2.4, z_sh - 0.6)), tf(v(0.0, 3.3, z_ch)), tf(v(3.8, 2.6, z_w))], 0.9, 0.9, m.sash);
    }
    if l.drowned {
        for sx in [-1.0f32, 1.0] {
            r.tube(&[tf(v(sx * 3.6, 0.6, z_sh + 0.4)), tf(v(sx * 4.6, 1.8, z_ch)), tf(v(sx * 4.2, 2.6, z_w - 1.0))], 0.6, 0.35, m.weed);
        }
        for k in 0..4 {
            r.dot(tf(v(-2.4 + k as f32 * 1.6, 3.0, z_ch + 1.6 - (k % 2) as f32)), 0x8A9A8A, 0.0, 1);
        }
    }
    // ---------------- Arme, Hände, Waffe
    let mut hands = [v(0.0, 0.0, 0.0); 2];
    let mut fore = [v(0.0, 0.0, -1.0); 2];
    for (i, side) in [(0usize, -1.0f32), (1, 1.0)] {
        let shp = tf(v(side * 5.0 * wide, 0.0, z_sh - 0.6));
        let d1 = limb_dir(a.sh[i] + a.lean, a.out[i] + 0.12, side);
        let elb = add(shp, mulv(d1, 6.4));
        let d2 = limb_dir(a.sh[i] + a.lean + a.el[i], a.out[i] * 0.6 + 0.06, side);
        let wr = add(elb, mulv(d2, 5.9));
        let (ar, mm) = if bones { (0.6, m.bone) } else { (1.45 * wide, if coat { m.coat } else { m.shirt }) };
        r.ball(shp, ar * 1.25, mm);
        r.tube(&[shp, elb], ar, ar * 0.9, mm);
        r.tube(&[elb, wr], ar * 0.9, ar * 0.75, mm);
        if !bones && coat {
            r.tube(&[add(wr, mulv(d2, -1.4)), wr], ar * 1.05, ar * 1.05, m.lapel);
        }
        let hand = add(wr, mulv(d2, 1.2));
        r.ell(hand, v(1.15, 1.0, 1.3), if bones { m.bone } else { m.skin });
        hands[i] = hand;
        fore[i] = d2;
    }
    if a.weapon {
        if let Some(w) = l.weapon {
            weapon(&mut r, &m, w, hands[0], fore[0], a.w_rel, l.weapon_scale.max(1.0));
            if l.dual {
                weapon(&mut r, &m, w, hands[1], fore[1], a.w_rel, l.weapon_scale.max(1.0));
            }
        }
    }
    if let Some(col) = l.hold_lantern {
        let lm = r.mat(mat(col).glow(1.6).bias(0.4).soft());
        let p = add(hands[1], v(0.0, 0.6, -2.4));
        r.tube(&[hands[1], add(p, v(0.0, 0.0, 2.0))], 0.25, 0.25, m.dark);
        r.cube(p, v(1.4, 1.4, 1.8), lm);
        r.cube(add(p, v(0.0, 0.0, 2.0)), v(1.6, 1.6, 0.3), m.dark);
    }
    if a.drink {
        r.cyl(add(hands[1], v(0.0, 0.8, -0.5)), 0.9, 0.9, 3.4, m.weed);
    }
    if a.shoot > 0 {
        let d = fore[0];
        r.tube(&[hands[0], add(hands[0], mulv(d, 4.6))], 0.6, 0.55, m.dark);
        r.tube(&[hands[0], add(hands[0], v(0.0, -0.6, -1.8))], 0.6, 0.6, m.wood);
        if a.shoot == 2 {
            let fl = r.mat(mat(0xFFD070).glow(2.0).bias(0.5).soft());
            r.ell(add(hands[0], mulv(d, 6.4)), v(1.6, 1.6, 1.6), fl);
        }
    }
    if a.cast > 0.0 {
        let c = mulv(add(hands[0], hands[1]), 0.5);
        r.ball(add(c, v(0.0, 1.2, 0.0)), 0.8 + a.cast * 0.6, m.cast);
    }
    // ---------------- Hals und Kopf
    let z_head = z_sh + 4.5;
    let neck_top = tf(v(0.0, 0.2, z_head - 3.0));
    r.tube(&[tf(v(0.0, 0.0, z_sh)), neck_top], if bones { 0.6 } else { 1.3 }, if bones { 0.6 } else { 1.25 }, if bones { m.bone } else { m.skin });
    let hp = |p: V3| -> V3 {
        // Kopf neigt um den Hals
        let q = sub(p, v(0.0, 0.0, z_head - 3.0));
        let (sh, ch) = a.head.sin_cos();
        let q = v(q[0], q[1] * ch + q[2] * sh, -q[1] * sh + q[2] * ch);
        tf(add(q, v(0.0, 0.0, z_head - 3.0)))
    };
    let hc = hp(v(0.0, 0.3, z_head));
    if bones {
        r.ell(hc, v(3.1, 3.2, 3.5), m.bone);
        r.ell(hp(v(0.0, 1.8, z_head - 2.6)), v(2.0, 1.5, 1.1), m.bone);
        for sx in [-1.0f32, 1.0] {
            r.ell(hp(v(sx * 1.25, 2.85, z_head + 0.2)), v(0.95, 0.6, 1.0), m.dark);
            if l.eye_col != 0 {
                let gm = r.mat(mat(l.eye_col).glow(0.9).bias(0.3).soft());
                r.ell(hp(v(sx * 1.25, 3.1, z_head + 0.2)), v(0.32, 0.12, 0.32), gm);
            }
        }
        r.tri(hp(v(-0.4, 3.3, z_head - 0.8)), hp(v(0.4, 3.3, z_head - 0.8)), hp(v(0.0, 3.45, z_head - 0.1)), m.dark);
        for k in 0..5 {
            r.dot(hp(v(-1.2 + k as f32 * 0.6, 3.05, z_head - 2.2)), 0xE8E0CC, 0.0, 1);
        }
    } else {
        r.ell(hc, v(3.0 * if l.female { 0.95 } else { 1.0 }, 3.0, 3.6), m.skin);
        r.ell(hp(v(0.0, 1.4, z_head - 1.9)), v(2.1, 1.7, 1.4), m.skin);
        for sx in [-1.0f32, 1.0] {
            r.ell(hp(v(sx * 2.95, 0.2, z_head)), v(0.5, 0.8, 1.0), m.skin_d);
            // Augen: Weiß, Iris, Lid und Braue
            let ep = hp(v(sx * 1.15, 2.75, z_head + 0.35));
            r.ell(ep, v(0.62, 0.3, 0.42), m.eye_w);
            // Iris als kleines Ellipsoid (Punkte würden im Feinraster zu groß)
            let iris = if l.drowned { r.mat(mat(l.eye_col).glow(0.7).bias(0.3).soft()) } else { r.mat(mat(if l.eye_col != 0 { l.eye_col } else { 0x3A2A1E }).spec(160)) };
            r.ell(add(ep, v(0.0, 0.26, 0.0)), v(0.3, 0.1, 0.32), iris);
            r.tube(&[hp(v(sx * 0.5, 2.85, z_head + 1.05)), hp(v(sx * 1.85, 2.6, z_head + 1.25))], 0.28, 0.24, m.hair);
        }
        if l.drowned {
            for sx in [-1.0f32, 1.0] {
                r.ell(hp(v(sx * 1.15, 2.55, z_head + 0.15)), v(0.95, 0.4, 0.75), m.skin_d);
            }
        }
        r.ell(hp(v(0.0, 3.2, z_head - 0.2)), v(0.55, 0.6, 0.8), m.skin);
        r.tube(&[hp(v(-0.75, 2.9, z_head - 1.35)), hp(v(0.75, 2.9, z_head - 1.35))], 0.2, 0.2, m.dark);
        if l.patch {
            r.ell(hp(v(-1.15, 2.95, z_head + 0.35)), v(0.8, 0.3, 0.75), m.dark);
            r.tube(&[hp(v(-3.0, 0.0, z_head + 1.2)), hp(v(-1.15, 3.0, z_head + 0.6)), hp(v(1.6, 2.4, z_head + 1.8))], 0.18, 0.18, m.dark);
        }
        // Haare
        if l.hair > 0 || l.female {
            r.ell(hp(v(0.0, -0.3, z_head + 0.9)), v(3.25, 3.2, 3.2), m.hair);
            r.ell(hp(v(0.0, 2.1, z_head + 2.2)), v(2.6, 1.2, 1.0), m.hair);
            if l.hair >= 2 || l.female {
                r.tube(&[hp(v(0.0, -2.4, z_head + 0.5)), hp(v(0.0, -2.8, z_head - 4.0)), v(0.0, -3.0, z_sh - 3.0)], 2.3, 1.6, m.hair);
                for sx in [-1.0f32, 1.0] {
                    r.tube(&[hp(v(sx * 2.7, 0.6, z_head + 0.4)), hp(v(sx * 2.9, 0.4, z_head - 3.2))], 0.9, 0.6, m.hair);
                }
            }
            if l.hair == 3 {
                r.ball(hp(v(0.0, -2.6, z_head + 2.6)), 1.6, m.hair);
            }
        }
        if l.beard > 0 {
            r.ell(hp(v(0.0, 1.9, z_head - 2.4)), v(2.4, 1.6, 1.8 + l.beard as f32 * 0.4), m.hair);
            r.tube(&[hp(v(-1.4, 3.0, z_head - 1.1)), hp(v(0.0, 3.25, z_head - 0.9)), hp(v(1.4, 3.0, z_head - 1.1))], 0.38, 0.38, m.hair);
        }
    }
    // ---------------- Hüte
    let top = hp(v(0.0, 0.0, z_head + 2.9));
    match l.hat {
        1 => {
            // Dreispitz: Krempe in drei hochgeschlagenen Ecken, Krone, Band
            r.ell(top, v(5.6, 5.2, 0.7), m.hat);
            r.ell(add(top, v(0.0, -0.2, 1.4)), v(3.3, 3.2, 1.9), m.hat);
            r.cyl(add(top, v(0.0, -0.2, 0.3)), 3.35, 3.25, 0.7, m.band);
            for k in 0..3 {
                let ang = PI * 0.5 + k as f32 * TAU / 3.0;
                let p = add(top, v(ang.cos() * 4.6, ang.sin() * 4.2, 0.9));
                r.ell(p, v(1.8, 1.8, 1.1), m.hat);
            }
        }
        2 => {
            // Kopftuch mit Knoten und Bändern
            r.ell(add(top, v(0.0, -0.3, -0.8)), v(3.35, 3.3, 2.0), m.band);
            r.ball(hp(v(0.0, -3.2, z_head + 1.4)), 0.9, m.band);
            r.tube(&[hp(v(0.0, -3.4, z_head + 1.2)), hp(v(-0.6, -4.2, z_head - 1.6))], 0.5, 0.3, m.band);
            r.tube(&[hp(v(0.0, -3.4, z_head + 1.2)), hp(v(0.8, -4.0, z_head - 2.0))], 0.5, 0.3, m.band);
        }
        3 => {
            // Kapuze
            r.ell(add(top, v(0.0, -0.6, -1.2)), v(3.9, 3.9, 3.6), m.coat);
            r.ell(hp(v(0.0, 2.8, z_head + 0.3)), v(2.6, 0.6, 2.8), m.dark);
        }
        4 => {
            // Zweispitz des Kapitäns mit Goldborte und Feder
            r.ell(add(top, v(0.0, 0.0, 1.2)), v(7.4, 2.6, 2.4), m.hat);
            r.ell(add(top, v(0.0, 0.0, 0.2)), v(7.6, 2.8, 0.6), m.band);
            r.ell(add(top, v(0.0, 0.0, 2.2)), v(3.2, 2.4, 1.6), m.hat);
            r.curve(&[add(top, v(-2.0, 0.6, 3.0)), add(top, v(-5.0, -1.0, 5.6)), add(top, v(-8.0, -2.4, 6.0))], 0.8, 0.3, m.apron);
        }
        _ => {}
    }
    // ---------------- Liegen, Rollen
    if a.lie {
        r.rotate(1, PI * 0.5, v(0.0, 0.0, 0.0));
        r.shift(v(-12.0, 0.0, 3.2));
        let blood = r.mat(mat(0x5A1018).spec(150));
        r.ell(v(-4.0, 3.0, 0.1), v(10.0, 5.0, 0.2), blood);
    }
    if a.roll != 0.0 {
        r.shift(v(0.0, 0.0, -6.0));
        r.rotate(0, a.roll, v(0.0, 0.0, 7.0));
    }
    if (s - 1.0).abs() > 1e-3 {
        r.scale(s);
    }
    r
}

/// Waffe in der Hand `h` entlang des Unterarms `d`, um `rel` nach oben gekippt
fn weapon(r: &mut Rig, m: &Mats, w: &str, h: V3, d: V3, rel: f32, k: f32) {
    // Klingenrichtung: aus der Faust heraus, vom Unterarm nach oben gedreht (um die Querachse)
    let up = norm(cross(cross(d, v(0.0, 0.0, 1.0)), d));
    let bd = norm(add(mulv(d, rel.cos()), mulv(up, -rel.sin())));
    let at = |t: f32| add(h, mulv(bd, t * k));
    match w {
        "trident" => {
            r.tube(&[at(-10.0), at(22.0)], 0.6, 0.55, m.wood);
            let side = norm(cross(bd, v(0.0, 1.0, 0.0)));
            for o in [-1.6f32, 0.0, 1.6] {
                let b = add(at(21.0), mulv(side, o));
                r.spike(b, add(b, mulv(bd, 4.4 * k)), 0.45, m.steel);
            }
            r.tube(&[add(at(21.0), mulv(side, -1.7)), add(at(21.0), mulv(side, 1.7))], 0.4, 0.4, m.steel);
        }
        "hammer" => {
            r.tube(&[at(-2.0), at(14.0)], 0.7, 0.7, m.wood);
            r.cube_dir(at(14.0), cross(bd, v(0.0, 0.0, 1.0)), v(1.6, 3.0, 1.6), m.steel);
        }
        "dagger" => {
            r.cube_dir(at(0.6), cross(bd, v(0.0, 0.0, 1.0)), v(0.3, 1.6, 0.4), m.gold);
            r.spike(at(0.8), at(8.0), 0.6, m.steel);
        }
        "rapier" => {
            r.tube(&[at(-0.6), at(0.8)], 1.3, 1.3, m.gold);
            r.spike(at(0.8), at(18.0), 0.35, m.steel);
        }
        _ => {
            // Säbel: leicht gebogene Klinge, Korb, Griff
            let side = norm(cross(bd, v(0.0, 0.0, 1.0)));
            r.tube(&[at(-1.6), at(0.4)], 0.5, 0.5, m.belt);
            r.tube(&[add(at(0.5), mulv(side, -1.4)), add(at(0.5), mulv(side, 1.4))], 0.35, 0.35, m.gold);
            r.curve(&[at(0.6), add(at(7.0), mulv(up, -0.5)), add(at(13.0), mulv(up, -1.4))], 0.75, 0.25, m.steel);
        }
    }
}

/// Bildgröße (Weltpixel) für eine Figur der Größe `s` mit Waffe
fn size(l: &Look, s: f32) -> (i32, i32, i32) {
    let reach = if l.weapon == Some("trident") { 30.0 } else { 22.0 } * l.weapon_scale.max(1.0);
    let w = ((44.0 + reach * 2.0) * s) as i32;
    let h = ((76.0 + reach) * s) as i32;
    let foot = (26.0 * s) as i32;
    (w, h, foot)
}

/// HD-Bild einer Figur (2 Texel je Weltpixel) und ihr Fußpunkt in Texeln
pub fn frame_hd(l: &Look, dir: &str, anim: &str, f: usize, s: f32) -> (Canvas, i32, i32) {
    let a = pose(anim, f);
    let r = build(l, &a, s);
    let (w, h, foot) = size(l, s);
    let yaw = if anim == "dead" { 0.0 } else { dir_yaw(dir) };
    let c = render_yaw_hd_style(&r, yaw, w, h, foot, 4, false);
    let c = crate::hd::finish_ink(&c, 2);
    let k = crate::hd::K;
    (c, w / 2 * k, (h - foot) * k)
}
