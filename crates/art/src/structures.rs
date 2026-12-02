//! Bauwerke der Glutwacht (dunkle Piratenfestung im Stil eines Feuerbandschreins) und
//! Requisiten der See – alle als Rig in Schrägprojektion (passend zum Kachelraster).
//! Fußpunkt jeder Requisite = Vorderkante am Boden (bzw. Mitte bei Türmen).

use crate::props::PropArt;
use crate::rig::*;
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------ Materialien
struct Mats {
    brick: u16,
    brick_d: u16,
    trim: u16,
    slate: u16,
    iron: u16,
    wood: u16,
    cloth: u16,
    gold: u16,
    fire: u16,
    ember: u16,
    soot: u16,
}
fn mats(r: &mut Rig) -> Mats {
    Mats {
        brick: r.mat(mat(0x302B34).pat(Pat::Bricks(6.0)).spec(10)),
        brick_d: r.mat(mat(0x24202A).pat(Pat::Bricks(5.0))),
        trim: r.mat(mat(0x4A4350).pat(Pat::Grain).spec(20)),
        slate: r.mat(mat(0x22202C).pat(Pat::Scales(4.0)).spec(40)),
        iron: r.mat(mat(0x26262C).spec(170)),
        wood: r.mat(mat(0x3A2616).pat(Pat::Grain)),
        cloth: r.mat(mat(0x5A1418).pat(Pat::Stripes(9.0))),
        gold: r.mat(mat(0xC9A04A).spec(220).bias(0.1)),
        fire: r.mat(mat(0xFF8A2A).glow(2.0).bias(0.45).soft()),
        ember: r.mat(mat(0xC2341E).glow(1.1).bias(0.15)),
        soot: r.mat(mat(0x141216).soft()),
    }
}

fn flame(r: &mut Rig, m: &Mats, p: V3, s: f32) {
    r.ball(p, 2.6 * s, m.ember);
    r.ball(add(p, v(0.0, 0.0, 2.6 * s)), 2.2 * s, m.fire);
    r.spike(add(p, v(0.0, 0.0, 3.0 * s)), add(p, v(0.4, 0.0, 8.0 * s)), 1.8 * s, m.fire);
}

/// Wandfackel: Halter und Flamme an einer Fläche (Front = +y).
fn sconce(r: &mut Rig, m: &Mats, p: V3) {
    r.tube(&[p, add(p, v(0.0, 3.0, 2.0))], 0.8, 0.8, m.iron);
    r.ell(add(p, v(0.0, 3.4, 2.6)), v(1.8, 1.8, 1.0), m.iron);
    flame(r, m, add(p, v(0.0, 3.4, 3.4)), 0.9);
}

/// Banner mit goldenem Säbel-und-Flamme-Zeichen (hängt an einer Fläche bei y = `y`).
fn banner(r: &mut Rig, m: &Mats, x: f32, y: f32, z0: f32, z1: f32, w: f32) {
    let a = v(x - w, y, z1);
    let b = v(x + w, y, z1);
    let c = v(x + w * 0.9, y + 0.6, z0 + 4.0);
    let d = v(x - w * 0.9, y + 0.6, z0 + 4.0);
    r.quad(a, b, c, d, m.cloth);
    // Zipfel unten
    r.tri(d, c, v(x, y + 0.8, z0), m.cloth);
    r.tube(&[v(x - w - 1.5, y, z1), v(x + w + 1.5, y, z1)], 0.8, 0.8, m.iron);
    // Säbel und Flamme
    let zm = (z0 + z1) * 0.5;
    for k in 0..9 {
        r.dot(v(x - 3.0 + k as f32 * 0.7, y + 0.9, zm + 5.0 - k as f32 * 1.1), 0xD8C080, 0.0, 1);
    }
    r.dot(v(x, y + 0.9, zm + 7.0), 0xF07A2A, 1.4, 2);
}

/// Comic/Tusche (2.12.): gesetzt, während `src/art.rs` die HD-Fassungen fürs Startgebiet baut (Kneipenmöbel,
/// Spinnennetze, Kokons) – `prop` rendert dann vierfach fein mit flachen Stufen und Tuschkontur
pub static HD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn prop(name: &str, r: &Rig, w: i32, h: i32, foot: i32) -> PropArt {
    if HD.load(std::sync::atomic::Ordering::Relaxed) {
        // mit Rand ringsum (der Atlas beschneidet ihn), damit nichts am Bildrand abgeschnitten wird
        let mg = 24;
        let c = crate::hd::finish_ink(&crate::rig::render_oblique_hd_style(r, 0.0, w + 2 * mg, h + 2 * mg, foot + mg, 4, true), 2);
        let k = crate::hd::K;
        return PropArt::new(name, c, (w / 2 + mg) * k, (h + mg - foot) * k).hd(k);
    }
    let c = render_oblique(r, 0.0, w, h, foot);
    PropArt::new(name, c, w / 2, h - foot)
}

// ================================================================= Festung

/// Runder Turm mit Zinnen, Kegeldach, Schießscharten, Fackel und Fahne. `r0` = Radius.
pub fn tower(name: &str, r0: f32, hgt: f32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    r.cyl(v(0.0, 0.0, 0.0), r0 + 3.0, r0 + 3.0, 10.0, m.trim);
    r.cyl(v(0.0, 0.0, 10.0), r0, r0, hgt - 10.0, m.brick);
    for z in [hgt * 0.45, hgt - 4.0] {
        r.cyl(v(0.0, 0.0, z), r0 + 1.2, r0 + 1.2, 3.0, m.trim);
    }
    // Zinnen
    let n = (r0 * 0.4) as i32;
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let (cx, cy) = (a.cos() * (r0 - 1.5), a.sin() * (r0 - 1.5));
        r.cube(v(cx, cy, hgt + 4.0), v(3.0, 3.0, 4.0), m.brick_d);
    }
    // Kegeldach in Stufen
    r.part();
    let steps = 11;
    for k in 0..steps {
        let t = k as f32 / steps as f32;
        let rr = (r0 - 2.0) * (1.0 - t) + 1.0;
        r.cyl(v(0.0, 0.0, hgt + 2.0 + k as f32 * r0 * 0.22), rr, rr, r0 * 0.22 + 0.5, m.slate);
    }
    let top = hgt + 2.0 + steps as f32 * r0 * 0.22;
    r.tube(&[v(0.0, 0.0, top), v(0.0, 0.0, top + 16.0)], 0.9, 0.7, m.iron);
    r.quad(v(0.0, 0.0, top + 16.0), v(13.0, 0.0, top + 15.0), v(12.0, 0.0, top + 9.0), v(0.0, 0.0, top + 10.0), m.cloth);
    // Schießscharten mit Glut und eine Fackel vorn
    r.part();
    for (a, z) in [(-0.4f32, hgt * 0.3), (0.35, hgt * 0.62), (-0.1, hgt * 0.8), (0.6, hgt * 0.2)] {
        let ang = PI * 0.5 + a;
        let p = v(ang.cos() * (r0 + 0.3), ang.sin() * (r0 + 0.3), z);
        r.cube(p, v(1.2, 0.8, 4.0), m.soot);
        r.dot(add(p, v(0.0, 0.8, 0.0)), 0xF0A050, 1.2, 1);
    }
    sconce(&mut r, &m, v(0.0, r0, hgt * 0.22));
    banner(&mut r, &m, 0.0, r0 + 0.5, hgt * 0.42, hgt * 0.42 + 30.0, 7.0);
    // Risse und Ruß
    for i in 0..18 {
        let a = PI * 0.15 + (i as f32 * 0.37) % 1.0 * PI * 0.7;
        r.dot(v(a.cos() * (r0 + 0.2), a.sin() * (r0 + 0.2), 14.0 + (i * 17 % 90) as f32 * hgt / 100.0), 0x141216, 0.0, 1);
    }
    let (w, h) = ((r0 * 2.0 + 30.0) as i32, (top + 30.0 + r0 + 10.0) as i32);
    prop(name, &r, w, h, (r0 + 6.0) as i32).shadow(r0 + 6.0, r0 * 0.4).circle(r0 - 2.0).light(0.0, -(hgt * 0.22), hgt * 0.22, 120.0, [1.2, 0.55, 0.22], 0.25)
}

/// Mauerstück Ost-West, 128 px lang (Front = Süden), mit Zinnen, Strebepfeilern, Banner, Fackeln.
pub fn wall_h(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let hgt = 92.0;
    r.part();
    r.cube(v(0.0, -12.0, 5.0), v(64.5, 13.0, 5.0), m.trim);
    r.cube(v(0.0, -12.0, hgt * 0.5), v(64.0, 12.0, hgt * 0.5), m.brick);
    r.cube(v(0.0, -12.0, hgt - 1.0), v(64.6, 12.6, 1.5), m.trim);
    // Zinnen vorn und hinten
    let mut x = -60.0;
    while x <= 60.0 {
        r.cube(v(x, -2.5, hgt + 5.0), v(4.0, 2.5, 5.0), m.brick_d);
        r.cube(v(x + 6.0, -21.5, hgt + 3.0), v(3.0, 2.0, 3.0), m.brick_d);
        x += 12.0;
    }
    // Strebepfeiler
    for bx in [-44.0f32, 44.0] {
        r.cube(v(bx, 3.0, 26.0), v(6.0, 4.0, 26.0), m.brick_d);
        r.cube_rot(v(bx, 1.0, 55.0), v(6.0, 3.0, 6.0), 0.6, 0.0, m.trim);
    }
    r.part();
    if seed % 2 == 0 {
        banner(&mut r, &m, 0.0, 0.6, 30.0, 82.0, 11.0);
    } else {
        // Torbogen-Nische mit Kerzen
        r.cube(v(0.0, -0.2, 20.0), v(10.0, 0.6, 20.0), m.soot);
        for k in 0..5 {
            let p = v(-6.0 + k as f32 * 3.0, 1.0, 2.0 + (k % 2) as f32 * 2.0);
            r.cyl(p, 0.8, 0.8, 4.0 + (k % 3) as f32, m.trim);
            r.dot(add(p, v(0.0, 0.0, 6.0 + (k % 3) as f32)), 0xFFC86A, 1.6, 1);
        }
    }
    for sx in [-24.0f32, 24.0] {
        sconce(&mut r, &m, v(sx, 0.2, 48.0));
    }
    // Ruß und Risse
    for i in 0..40 {
        let x = -62.0 + ((i * 37 + seed * 11) % 124) as f32;
        let z = 6.0 + ((i * 23 + seed * 7) % 80) as f32;
        r.dot(v(x, 0.4, z), if i % 3 == 0 { 0x3E2E2A } else { 0x141216 }, 0.0, 1);
    }
    prop(&format!("fortWall{seed}"), &r, 150, 150, 8).shadow(66.0, 8.0).boxc(64.0, 24.0).light(0.0, -50.0, 50.0, 140.0, [1.1, 0.5, 0.2], 0.3)
}

/// Fallgitter des Galgentors im Prolog (29.11.): schwerer Holzsturz mit Eisenbändern und Schädel,
/// eiserne Gitterstäbe mit Querriegeln in der 100 px breiten Lücke zwischen zwei Tortürmen.
pub fn portcullis() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let hgt = 76.0;
    r.part();
    r.cube(v(0.0, -2.0, hgt + 5.0), v(56.0, 6.0, 6.0), m.wood);
    for bx in [-42.0f32, -14.0, 14.0, 42.0] {
        r.cube(v(bx, 4.2, hgt + 5.0), v(2.2, 0.6, 6.4), m.iron);
    }
    r.ball(v(0.0, 5.0, hgt + 4.0), 4.0, m.trim);
    r.part();
    let mut x = -45.0;
    while x <= 45.5 {
        r.cube(v(x, 0.0, hgt * 0.5), v(1.5, 1.5, hgt * 0.5), m.iron);
        x += 9.0;
    }
    for z in [12.0f32, 34.0, 56.0] {
        r.cube(v(0.0, 1.2, z), v(48.0, 1.3, 1.9), m.iron);
    }
    // Rost und Tang an den unteren Stäben
    for i in 0..18 {
        let x = -44.0 + ((i * 29) % 88) as f32;
        let z = 2.0 + ((i * 17) % 20) as f32;
        r.dot(v(x, 1.8, z), if i % 2 == 0 { 0x5A3A22 } else { 0x2E3A26 }, 0.0, 1);
    }
    prop("galgentor", &r, 130, 110, 8).shadow(52.0, 6.0).boxc(50.0, 10.0)
}

/// Mauerstück Nord-Süd, 128 px lang (Fußpunkt = Südende).
pub fn wall_v() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let hgt = 92.0;
    r.part();
    r.cube(v(0.0, -64.0, 5.0), v(13.0, 64.5, 5.0), m.trim);
    r.cube(v(0.0, -64.0, hgt * 0.5), v(12.0, 64.0, hgt * 0.5), m.brick);
    r.cube(v(0.0, -64.0, hgt - 1.0), v(12.6, 64.6, 1.5), m.trim);
    let mut y = -122.0;
    while y <= -4.0 {
        r.cube(v(-9.5, y, hgt + 5.0), v(2.5, 4.0, 5.0), m.brick_d);
        r.cube(v(9.5, y + 6.0, hgt + 5.0), v(2.5, 4.0, 5.0), m.brick_d);
        y += 12.0;
    }
    sconce(&mut r, &m, v(0.0, 0.2, 48.0));
    prop("fortWallV", &r, 40, 260, 8).shadow(14.0, 4.0).boxc(13.0, 128.0)
}

/// Seetor der Glutwacht in der Ebene der äußeren Mauerfront (Fußpunkt = Wasserlinie in der Mitte
/// der Einfahrt): zwei Pfeiler stehen im Wasser und reichen bis zur Mauerkrone (vier Ebenen,
/// 384 px), dazwischen ein Spitzbogen über die ganze Einfahrt (288 px), hochgezogenes Fallgitter,
/// Zinnen, Banner, Wandfackeln, nasser Algensaum und Eisenringe an den Pfeilern.
pub fn sea_gate() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let wet = r.mat(mat(0x1A2420).pat(Pat::Bricks(6.0)).spec(120));
    let moss = r.mat(mat(0x2A3624).soft());
    // halbe lichte Weite, Pfeilerbreite, Tiefe, Höhe der Mauerkrone
    let (hw, pw, dep, top) = (146.0f32, 20.0f32, 12.0f32, 384.0f32);
    let pc = hw + pw;
    // Spitzbogen aus zwei Kreisbögen (Radius 0,75 × lichte Weite), Kämpfer bei 150 px
    let (spring, rad) = (150.0f32, hw * 2.0 * 0.75);
    let off = rad - hw;
    let apex = spring + (rad * rad - off * off).sqrt();
    let arch_w = |z: f32| -> f32 {
        if z <= spring {
            hw
        } else if z >= apex {
            0.0
        } else {
            (-off + (rad * rad - (z - spring) * (z - spring)).sqrt()).max(0.0)
        }
    };
    r.part();
    for sx in [-1.0f32, 1.0] {
        let x = sx * pc;
        // Pfeiler mit Sockel, Gesimsen und Strebestufen
        r.cube(v(x, -dep, top * 0.5), v(pw, dep, top * 0.5), m.brick);
        r.cube(v(x, -dep + 2.0, 16.0), v(pw + 5.0, dep + 3.0, 16.0), m.trim);
        r.cube(v(x, 0.6, 12.0), v(pw + 5.4, 0.8, 12.0), wet);
        for z in [64.0f32, 150.0, 260.0] {
            r.cube(v(x, -dep + 1.0, z), v(pw + 2.0, dep + 2.0, 2.6), m.trim);
        }
        // Eisenring mit Kette, Fackel und Banner
        r.tube(&[v(x - 6.0, 2.0, 46.0), v(x, 4.0, 40.0), v(x + 6.0, 2.0, 46.0)], 1.1, 1.1, m.iron);
        for k in 0..6 {
            r.ell(v(x + sx * -3.0, 2.6, 38.0 - k as f32 * 4.2), v(1.4, 1.0, 2.2), m.iron);
        }
        sconce(&mut r, &m, v(x, 0.2, 196.0));
        banner(&mut r, &m, x, 0.8, 222.0, 330.0, 13.0);
        // Algen und Moos laufen am Fuß hinab
        for k in 0..7 {
            let xx = x - pw + 3.0 + k as f32 * 6.0;
            r.cube(v(xx, 0.3, 30.0 + (k % 3) as f32 * 6.0), v(1.0, 0.5, 8.0 + (k % 2) as f32 * 5.0), moss);
        }
    }
    // Bogenzwickel bis zur Krone in waagrechten Lagen
    let mut z = spring;
    while z < top {
        let w = arch_w(z + 1.5);
        if w < hw - 0.5 {
            if w <= 0.5 {
                r.cube(v(0.0, -dep, z + 1.6), v(hw + 0.5, dep, 1.7), m.brick);
            } else {
                for sx in [-1.0f32, 1.0] {
                    let c = (w + hw) * 0.5 + 0.25;
                    r.cube(v(sx * c, -dep, z + 1.6), v((hw - w) * 0.5 + 0.5, dep, 1.7), m.brick);
                }
            }
        }
        z += 3.0;
    }
    // Keilsteine entlang der Bogenlaibung
    let mut zz = spring + 2.0;
    while zz < apex - 1.0 {
        let w = arch_w(zz);
        for sx in [-1.0f32, 1.0] {
            r.cube(v(sx * (w + 3.0), 1.0, zz), v(3.6, 1.0, 1.9), m.trim);
        }
        zz += 3.0;
    }
    r.cube(v(0.0, 1.6, apex + 4.0), v(6.0, 1.6, 8.0), m.trim);
    // Wappen über dem Scheitel: Säbel im Feuer
    r.ell(v(0.0, 3.0, apex + 16.0), v(8.0, 0.8, 9.0), m.gold);
    r.dot(v(0.0, 4.0, apex + 16.0), 0xF07A2A, 1.6, 2);
    r.tube(&[v(-5.0, 3.8, apex + 11.0), v(5.0, 3.8, apex + 21.0)], 0.7, 0.7, m.iron);
    // Fallgitter, hochgezogen: nur die unteren Stäbe und Spitzen hängen unter dem Bogen
    let zb = apex - 46.0;
    let wb = arch_w(zb) - 6.0;
    let mut x = -wb;
    while x <= wb + 0.1 {
        let ztop = spring + (rad * rad - (x.abs() + off) * (x.abs() + off)).max(0.0).sqrt();
        r.tube(&[v(x, -dep + 4.0, zb), v(x, -dep + 4.0, ztop)], 1.0, 1.0, m.iron);
        r.spike(v(x, -dep + 4.0, zb), v(x, -dep + 4.0, zb - 6.0), 1.2, m.iron);
        x += 10.0;
    }
    for zh in [zb + 8.0, zb + 22.0] {
        let w = arch_w(zh) - 4.0;
        r.tube(&[v(-w, -dep + 3.0, zh), v(w, -dep + 3.0, zh)], 0.9, 0.9, m.iron);
    }
    // Krone: Gesims und Zinnen über die ganze Breite
    r.cube(v(0.0, -dep, top + 4.0), v(pc + pw + 2.0, dep + 1.5, 4.0), m.trim);
    let mut x = -(pc + pw) + 6.0;
    while x <= pc + pw - 5.0 {
        r.cube(v(x, -3.0, top + 16.0), v(5.5, 3.0, 8.0), m.brick_d);
        r.cube(v(x, -3.0, top + 24.6), v(6.0, 3.4, 0.9), m.trim);
        x += 17.0;
    }
    // Ruß, Risse und Salzränder
    for i in 0..90 {
        let x = -(pc + pw) + ((i * 37) % ((pc + pw) * 2.0) as i32) as f32;
        let z = 8.0 + ((i * 53) % 370) as f32;
        if x.abs() < arch_w(z) + 1.0 {
            continue;
        }
        r.dot(v(x, 0.4, z), if i % 4 == 0 { 0x3A4A44 } else { 0x141216 }, 0.0, 1);
    }
    prop("seaGate", &r, ((pc + pw) * 2.0) as i32 + 24, 460, 12).light(0.0, 0.0, 300.0, 220.0, [1.1, 0.55, 0.22], 0.2)
}

/// Höhe des Brückendecks über dem Wasser (Glocke: an den Enden flach, in der Mitte `h`).
pub fn bridge_z(u: f32, h: f32) -> f32 {
    h * (1.0 + (u.clamp(-1.0, 1.0) * PI).cos()) * 0.5
}

/// Hohe, stützenlose Steinbrücke über das Hafenbecken der Glutwacht (West–Ost, Länge 2 × `half`,
/// Deckbreite 2 × `hw`, Scheitel `h` über dem Wasser). Ein einziger flacher Bogen aus Keilsteinen
/// trägt das Deck; Brüstungen mit Pfosten und Laternen, Ketten und Ranken hängen unter dem Bogen,
/// an den Enden schwere Brückenköpfe mit Feuerschalen. Fußpunkt = Mitte der Südkante (Wasserhöhe).
pub fn hub_bridge(half: f32, h: f32, hw: f32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let pave = r.mat(mat(0x3C3640).pat(Pat::Scales(5.0)).spec(25));
    let moss = r.mat(mat(0x26321F).soft());
    let vine = r.mat(mat(0x1E2A1A).soft());
    let glass = r.mat(mat(0xFFC86A).glow(1.6).bias(0.4).soft());
    let yc = -hw;
    let z = |x: f32| bridge_z(x / half, h);
    // Bogenstärke: am Scheitel schlank, zu den Enden hin mächtiger
    let th = |x: f32| 13.0 + 16.0 * (x / half).abs().powf(1.6);
    r.part();
    // in geneigten Abschnitten (Quader längs der Steigung), damit Deck und Brüstung glatt laufen
    let seg = 12.0;
    let nseg = (2.0 * half / seg).round() as i32;
    for k in 0..nseg {
        let xa = -half + k as f32 * seg;
        let xb = xa + seg;
        let (za, zb) = (z(xa), z(xb));
        let xm = (xa + xb) * 0.5;
        let zm = (za + zb) * 0.5;
        let f = v(xb - xa, 0.0, zb - za);
        let hl = seg * 0.5 + 0.6;
        let t = th(xm);
        r.cube_dir(v(xm, yc, zm - 2.0), f, v(hw - 3.0, hl, 2.0), pave);
        r.cube_dir(v(xm, yc, zm - 4.0 - t * 0.5), f, v(hw - 5.0, hl, t * 0.5), m.brick);
        // Fugen der Keilsteine an der Südseite
        r.cube(v(xa, -4.6, za - 4.0 - t * 0.5), v(0.5, 0.6, t * 0.5), m.soot);
        for sy in [-1.0f32, 1.0] {
            let yy = yc + sy * (hw - 2.5);
            r.cube_dir(v(xm, yy, zm + 5.5), f, v(2.5, hl, 5.5), m.brick_d);
            r.cube_dir(v(xm, yy, zm + 11.6), f, v(3.0, hl + 0.1, 0.9), m.trim);
            r.cube_dir(v(xm, yc + sy * (hw - 4.0), zm - 4.6), f, v(1.4, hl + 0.1, 1.2), m.trim);
        }
    }
    // Pfosten mit Laternen über der Brüstung, Moos auf den Decksteinen
    let n = 8;
    for k in 0..=n {
        let x = -half + 2.0 * half * k as f32 / n as f32;
        let zt = z(x);
        for sy in [-1.0f32, 1.0] {
            let yy = yc + sy * (hw - 2.5);
            r.cube(v(x, yy, zt + 9.0), v(4.0, 3.6, 9.0), m.brick);
            r.cube(v(x, yy, zt + 18.6), v(4.8, 4.4, 1.0), m.trim);
            if k % 2 == 1 {
                r.tube(&[v(x, yy, zt + 19.0), v(x, yy, zt + 25.0)], 0.7, 0.7, m.iron);
                r.ell(v(x, yy, zt + 28.0), v(2.4, 2.4, 3.2), glass);
                r.cube(v(x, yy, zt + 32.0), v(3.0, 3.0, 0.8), m.iron);
            }
        }
    }
    for k in 0..26 {
        let x = -half + 30.0 + ((k * 197) % ((2.0 * half - 60.0) as i32)) as f32;
        r.ell(v(x, -2.0, z(x) + 12.4), v(4.0 + (k % 3) as f32, 1.6, 0.8), moss);
    }
    // Ketten und Ranken hängen unter dem Bogen
    for k in 0..14 {
        let x = -half * 0.8 + half * 1.6 * k as f32 / 13.0;
        let zb = z(x) - 4.0 - th(x);
        let len = 10.0 + ((k * 7) % 5) as f32 * 6.0;
        if zb - len < 6.0 {
            continue;
        }
        if k % 3 == 0 {
            let mut zz = zb;
            while zz > zb - len {
                r.ell(v(x, -6.0, zz), v(1.2, 0.9, 1.9), m.iron);
                zz -= 3.4;
            }
        } else {
            r.tube(&[v(x, -5.0, zb), v(x + 1.5, -5.0, zb - len * 0.5), v(x - 1.0, -5.0, zb - len)], 0.9, 0.5, vine);
        }
    }
    // Brückenköpfe: mächtige Pfeiler mit Feuerschalen an beiden Enden
    for sx in [-1.0f32, 1.0] {
        let x = sx * (half - 10.0);
        for sy in [-1.0f32, 1.0] {
            let yy = yc + sy * (hw + 4.0);
            r.cube(v(x, yy, 22.0), v(9.0, 7.0, 22.0), m.brick);
            r.cube(v(x, yy, 45.0), v(10.5, 8.5, 1.6), m.trim);
            r.cyl(v(x, yy, 46.5), 6.0, 6.0, 4.0, m.iron);
            flame(&mut r, &m, v(x, yy, 51.0), 1.5);
        }
    }
    let w = (2.0 * half) as i32 + 48;
    let hgt = (h + 2.0 * hw + 60.0) as i32;
    prop("hubBridge", &r, w, hgt, 10)
}

/// Schreinbau im Norden des Hofes: Fassade mit Portal, Rosette, Strebepfeilern und Dach.
pub fn keep() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let (hw, d, hgt) = (124.0, 70.0, 120.0);
    r.part();
    r.cube(v(0.0, -d * 0.5, 6.0), v(hw + 2.0, d * 0.5 + 2.0, 6.0), m.trim);
    r.cube(v(0.0, -d * 0.5, hgt * 0.5), v(hw, d * 0.5, hgt * 0.5), m.brick);
    r.cube(v(0.0, -d * 0.5, hgt), v(hw + 2.0, d * 0.5 + 2.0, 2.0), m.trim);
    // Satteldach als gestufte Lagen
    r.part();
    for k in 0..12 {
        let t = k as f32 / 12.0;
        let depth = (d * 0.5 + 4.0) * (1.0 - t);
        r.cube(v(0.0, -d * 0.5, hgt + 3.0 + k as f32 * 4.0), v(hw - 4.0, depth.max(1.5), 2.2), m.slate);
    }
    // eingestürzte Dachecke mit Sparren
    for k in 0..5 {
        r.tube(&[v(hw - 30.0 + k as f32 * 6.0, -d * 0.5, hgt + 40.0), v(hw - 26.0 + k as f32 * 6.0, -4.0, hgt + 4.0)], 1.2, 1.0, m.wood);
    }
    // Strebepfeiler mit Fialen
    r.part();
    for bx in [-hw + 6.0, -hw * 0.45, hw * 0.45, hw - 6.0] {
        r.cube(v(bx, 6.0, 40.0), v(8.0, 6.0, 40.0), m.brick_d);
        r.cube(v(bx, 4.0, 86.0), v(6.0, 4.0, 8.0), m.brick_d);
        r.spike(v(bx, 4.0, 94.0), v(bx, 4.0, 116.0), 4.5, m.trim);
    }
    // Portal: Stufen, Spitzbogentür mit Glut dahinter
    r.part();
    for k in 0..4 {
        r.cube(v(0.0, 4.0 + k as f32 * 4.0, 2.0 + (3 - k) as f32 * 2.5), v(30.0 - k as f32 * 3.0, 2.0, 1.4 + (3 - k) as f32 * 2.5), m.trim);
    }
    r.cube(v(0.0, 0.4, 28.0), v(16.0, 0.8, 24.0), m.soot);
    for i in 0..9 {
        let a = PI * (i as f32 / 8.0);
        r.cube(v(a.cos() * 18.0, 0.8, 50.0 + a.sin() * 10.0), v(2.4, 1.0, 2.4), m.trim);
    }
    for k in 0..6 {
        r.dot(v(-10.0 + k as f32 * 4.0, 1.4, 6.0 + (k % 2) as f32 * 3.0), 0xF07A2A, 1.4, 2);
    }
    for k in 0..4 {
        r.tube(&[v(-14.0 + k as f32 * 9.0, 1.2, 4.0), v(-14.0 + k as f32 * 9.0, 1.2, 50.0)], 0.7, 0.7, m.iron);
    }
    // Rosette (leuchtend) mit Speichen
    r.ell(v(0.0, 0.6, 86.0), v(15.0, 1.0, 15.0), m.trim);
    let rose = r.mat(mat(0xD8542A).glow(1.2).bias(0.25));
    r.ell(v(0.0, 1.0, 86.0), v(12.0, 1.0, 12.0), rose);
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        r.tube(&[v(0.0, 1.6, 86.0), v(a.cos() * 12.0, 1.6, 86.0 + a.sin() * 12.0)], 0.7, 0.7, m.iron);
    }
    // Spitzbogenfenster
    for wx in [-80.0f32, -50.0, 50.0, 80.0] {
        r.cube(v(wx, 0.4, 62.0), v(6.0, 0.8, 16.0), m.soot);
        r.dot(v(wx, 1.4, 58.0), 0xF0A050, 1.2, 2);
        r.dot(v(wx, 1.4, 66.0), 0xF0A050, 1.0, 2);
    }
    banner(&mut r, &m, -64.0, 0.8, 20.0, 76.0, 10.0);
    banner(&mut r, &m, 64.0, 0.8, 20.0, 76.0, 10.0);
    for sx in [-30.0f32, 30.0] {
        sconce(&mut r, &m, v(sx, 0.4, 40.0));
    }
    // Ruß, Moos und Risse
    for i in 0..120 {
        let x = -hw + ((i * 53) % (hw as i32 * 2)) as f32;
        let z = 4.0 + ((i * 29) % 110) as f32;
        r.dot(v(x, 0.5, z), if i % 4 == 0 { 0x2A3A26 } else { 0x141216 }, 0.0, 1);
    }
    prop("fortKeep", &r, 280, 290, 26).shadow(120.0, 14.0).boxc(122.0, 70.0).light(0.0, -30.0, 30.0, 160.0, [1.2, 0.5, 0.2], 0.2)
}

/// Kohlebecken auf Dreibein (Glutwacht-Feuerstelle).
pub fn brazier() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    for i in 0..3 {
        let a = i as f32 / 3.0 * TAU + 0.5;
        r.tube(&[v(a.cos() * 7.0, a.sin() * 5.0, 0.0), v(a.cos() * 3.0, a.sin() * 2.0, 18.0)], 1.2, 1.0, m.iron);
    }
    r.clip(f32::MIN, 24.0);
    r.ell(v(0.0, 0.0, 22.0), v(8.0, 8.0, 5.0), m.iron);
    r.noclip();
    r.ell(v(0.0, 0.0, 23.5), v(6.8, 6.8, 0.8), m.ember);
    for (x, y) in [(-2.5f32, 0.0f32), (2.0, 1.0), (0.0, -2.0)] {
        flame(&mut r, &m, v(x, y, 24.0), 1.1);
    }
    prop("brazier", &r, 40, 64, 6).shadow(9.0, 3.0).circle(7.0).light(0.0, -26.0, 30.0, 150.0, [1.5, 0.65, 0.25], 0.35)
}

/// Schwertgrab: Steinhaufen mit schräg steckendem Säbel.
pub fn sword_grave(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let stone = r.mat(mat(0x3A363E).pat(Pat::Grain));
    r.part();
    for i in 0..7 {
        let a = i as f32 * 2.4 + seed as f32;
        r.ell(v(a.cos() * 5.0, a.sin() * 3.5, 2.0 + (i % 3) as f32), v(3.6, 3.0, 2.6), stone);
    }
    r.part();
    let tilt = 0.25 + seed as f32 * 0.1;
    r.cube_rot(v(1.0, 0.0, 14.0), v(0.9, 0.35, 11.0), 0.0, 0.0, m.trim);
    r.cube_rot(v(1.0 + tilt * 6.0, 0.0, 26.0), v(4.0, 0.8, 0.8), 0.0, 0.0, m.gold);
    r.tube(&[v(1.0 + tilt * 6.0, 0.0, 26.5), v(1.0 + tilt * 7.0, 0.0, 31.0)], 0.9, 0.8, m.wood);
    r.dot(v(1.0, 0.6, 8.0), 0xF07A2A, 1.0, 1);
    prop(&format!("swordGrave{seed}"), &r, 30, 44, 6).shadow(8.0, 3.0).circle(5.0)
}

/// Kerzengruppe auf einer Steinplatte.
pub fn candles(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let wax = r.mat(mat(0xD8CCB0).spec(60));
    r.cube(v(0.0, -2.0, 1.0), v(9.0, 5.0, 1.0), m.trim);
    for i in 0..6 {
        let a = i as f32 * 1.9 + seed as f32;
        let p = v(a.cos() * 6.0, -2.0 + a.sin() * 3.0, 2.0);
        let hh = 3.0 + ((i * 7 + seed) % 5) as f32;
        r.cyl(p, 0.9, 0.9, hh, wax);
        r.dot(add(p, v(0.0, 0.0, hh + 1.0)), 0xFFD27A, 1.8, 1);
    }
    prop(&format!("candles{seed}"), &r, 28, 24, 4).light(0.0, -6.0, 8.0, 50.0, [1.2, 0.8, 0.4], 0.3)
}

/// Verhüllte Statue mit Laterne auf einem Sockel.
pub fn hooded_statue() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let st = r.mat(mat(0x4A4652).pat(Pat::Grain).spec(30));
    r.part();
    r.cube(v(0.0, -6.0, 6.0), v(12.0, 9.0, 6.0), m.trim);
    r.part();
    r.cyl(v(0.0, -6.0, 12.0), 8.0, 6.0, 30.0, st);
    r.ell(v(0.0, -6.0, 42.0), v(7.5, 6.0, 9.0), st);
    r.ell(v(0.0, -5.0, 52.0), v(5.0, 5.0, 6.0), st);
    r.ell(v(0.0, -2.5, 51.0), v(3.0, 2.0, 3.6), m.soot);
    r.tube(&[v(6.0, -4.0, 42.0), v(10.0, -1.0, 34.0)], 2.4, 2.0, st);
    r.tube(&[v(10.0, 0.0, 34.0), v(10.0, 0.0, 28.0)], 0.5, 0.5, m.iron);
    let lamp = r.mat(mat(0xFFB04A).glow(1.8).bias(0.4));
    r.cube(v(10.0, 0.0, 25.0), v(2.2, 2.2, 3.0), lamp);
    prop("hoodedStatue", &r, 44, 84, 8).shadow(13.0, 4.0).circle(10.0).light(10.0, -25.0, 25.0, 100.0, [1.3, 0.8, 0.35], 0.15)
}

/// Sündenstatue der Glutwacht: ein riesiger, kniender Büßer in Kapuze, in Ketten gelegt, der eine
/// Opferschale mit Glut vor sich hält; unter der Kapuze glühen zwei rote Augen. Auf dem gestuften
/// Sockel brennen Kerzen, Perlen liegen als Opfergaben in der Schale.
pub fn sin_statue() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let st = r.mat(mat(0x3E3A44).pat(Pat::Grain).spec(25));
    let st_d = r.mat(mat(0x2A2730).pat(Pat::Grain).spec(15));
    let moss = r.mat(mat(0x26321F).soft());
    let eye = r.mat(mat(0xFF3A20).glow(2.4).bias(0.5));
    let ember = r.mat(mat(0xE04A1E).glow(1.6).bias(0.3));
    let pearl = r.mat(mat(0xE8E2D2).spec(240).bias(0.2));
    let wax = r.mat(mat(0xD8CCAA).soft());
    let flame_m = r.mat(mat(0xFFB04A).glow(2.0).bias(0.45).soft());
    // gestufter Sockel mit Inschriftband
    r.part();
    r.cube(v(0.0, -12.0, 5.0), v(34.0, 22.0, 5.0), m.brick_d);
    r.cube(v(0.0, -14.0, 13.0), v(29.0, 18.0, 3.5), m.trim);
    r.cube(v(0.0, 4.2, 9.0), v(20.0, 0.6, 2.2), m.soot);
    for k in 0..9 {
        r.dot(v(-16.0 + k as f32 * 4.0, 4.9, 9.0), 0x8A2A1E, 0.6, 1);
    }
    // Kerzen an den vorderen Ecken
    for (x, y, hgt) in [(-26.0f32, 4.0f32, 9.0f32), (-21.0, 7.0, 6.0), (24.0, 5.0, 8.0), (28.0, 0.0, 5.0)] {
        r.cyl(v(x, y, 10.0), 1.3, 1.3, hgt, wax);
        r.ball(v(x, y, 11.5 + hgt), 1.1, flame_m);
    }
    // kniender Leib in schwerer Kutte
    r.part();
    r.ell(v(0.0, -16.0, 34.0), v(17.0, 14.0, 18.0), st);
    r.ell(v(0.0, -10.0, 22.0), v(19.0, 15.0, 9.0), st);
    // Falten der Kutte
    for k in 0..5 {
        let x = -12.0 + k as f32 * 6.0;
        r.tube(&[v(x, -1.0, 44.0), v(x * 1.2, 1.5, 20.0)], 1.2, 1.6, st_d);
    }
    // Schultern und gesenkter Kopf unter der Kapuze
    r.ell(v(0.0, -14.0, 52.0), v(15.0, 11.0, 9.0), st);
    r.ell(v(0.0, -8.0, 62.0), v(9.5, 9.0, 10.0), st);
    r.ell(v(0.0, -2.2, 60.0), v(6.0, 3.0, 6.5), m.soot);
    for sx in [-2.4f32, 2.4] {
        r.ball(v(sx, -0.4, 61.0), 1.1, eye);
    }
    // Arme halten die Opferschale vor dem Leib
    for sx in [-1.0f32, 1.0] {
        r.tube(&[v(sx * 13.0, -12.0, 50.0), v(sx * 14.0, -4.0, 38.0), v(sx * 8.0, 4.0, 34.0)], 4.2, 3.4, st);
    }
    r.cyl(v(0.0, 6.0, 29.0), 11.0, 7.0, 5.0, m.iron);
    r.ell(v(0.0, 6.0, 34.0), v(9.0, 5.5, 1.2), ember);
    for k in 0..6 {
        let a = k as f32 * 1.1;
        r.ball(v(a.cos() * 5.0, 6.0 + a.sin() * 3.0, 35.0), 1.2, pearl);
    }
    // Ketten über Brust und Arme, an Ringen im Sockel
    for (a, b, c) in [(v(-16.0, -6.0, 50.0), v(0.0, 2.0, 42.0), v(17.0, -6.0, 48.0)), (v(-20.0, -2.0, 30.0), v(-24.0, 2.0, 18.0), v(-26.0, 2.0, 12.0)), (v(19.0, -2.0, 28.0), v(24.0, 3.0, 18.0), v(27.0, 1.0, 12.0))] {
        let pts: Vec<V3> = (0..=12).map(|k| {
            let t = k as f32 / 12.0;
            let ab = lerp3(a, b, t);
            let bc = lerp3(b, c, t);
            lerp3(ab, bc, t)
        }).collect();
        for (k, p) in pts.iter().enumerate() {
            if k % 1 == 0 {
                r.ell(*p, v(1.5, 1.2, 1.5), m.iron);
            }
        }
    }
    // Moos und Risse im Stein
    r.ell(v(-10.0, -1.5, 40.0), v(5.0, 1.0, 3.0), moss);
    r.ell(v(12.0, -3.0, 56.0), v(4.0, 1.0, 2.5), moss);
    for i in 0..30 {
        let x = -16.0 + ((i * 37) % 32) as f32;
        let z = 18.0 + ((i * 23) % 44) as f32;
        r.dot(v(x, 0.6, z), 0x141216, 0.0, 1);
    }
    // imposant: anderthalbmal so groß wie gebaut
    r.scale(1.5);
    prop("sinStatue", &r, 138, 168, 18).shadow(48.0, 10.0).boxc(45.0, 26.0).light(0.0, 6.0, 60.0, 200.0, [1.6, 0.5, 0.22], 0.25)
}

/// Hoher Bannermast.
pub fn banner_pole() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cube(v(0.0, 0.0, 2.0), v(4.0, 4.0, 2.0), m.trim);
    r.tube(&[v(0.0, 0.0, 2.0), v(0.0, 0.0, 96.0)], 1.2, 0.9, m.wood);
    r.ball(v(0.0, 0.0, 97.0), 1.8, m.gold);
    banner(&mut r, &m, 0.0, 1.4, 34.0, 90.0, 9.0);
    prop("bannerPole", &r, 30, 112, 6).shadow(5.0, 2.0).circle(4.0)
}

/// Leerer Liegeplatz für ein Wrack: Pfähle mit Kette und Laternenboje.
pub fn berth() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.water = Some(-0.5);
    for (x, y) in [(-16.0f32, -4.0f32), (16.0, 4.0)] {
        r.cyl(v(x, y, -4.0), 2.4, 2.4, 22.0, m.wood);
        r.cyl(v(x, y, 18.0), 2.8, 2.8, 1.5, m.iron);
    }
    let pts: Vec<V3> = (0..=10).map(|k| {
        let t = k as f32 / 10.0;
        v(-16.0 + t * 32.0, -4.0 + t * 8.0, 15.0 - (t * PI).sin() * 7.0)
    }).collect();
    r.tube(&pts, 0.7, 0.7, m.iron);
    let buoy = r.mat(mat(0x8A2A22).pat(Pat::Stripes(3.0)));
    r.ell(v(0.0, 10.0, 2.0), v(4.0, 4.0, 4.0), buoy);
    r.tube(&[v(0.0, 10.0, 5.0), v(0.0, 10.0, 12.0)], 0.6, 0.6, m.iron);
    let lamp = r.mat(mat(0xFFB04A).glow(1.8).bias(0.4));
    r.ball(v(0.0, 10.0, 13.0), 1.6, lamp);
    prop("berth", &r, 60, 60, 16).light(0.0, -12.0, 14.0, 80.0, [1.2, 0.7, 0.3], 0.2)
}

/// Wrack eines besiegten Bossschiffes: gekippt, halb gesunken, Masten gebrochen (für den See).
pub fn wreck(el: &str) -> PropArt {
    let mut r = crate::ships::ship_rig(el);
    r.rotate(1, 0.3, v(0.0, 0.0, 0.0));
    r.rotate(0, -0.08, v(0.0, 0.0, 0.0));
    r.shift(v(0.0, 0.0, -9.0));
    r.dim(0.72);
    r.water = Some(0.0);
    r.scale(0.95);
    let c = render_oblique(&r, PI + 0.9, 230, 230, 60);
    PropArt::new(&format!("wreck_{el}"), c, 115, 170).light(0.0, -60.0, 50.0, 160.0, el_light(el), 0.1)
}

fn el_light(el: &str) -> [f32; 3] {
    match el {
        "fire" => [1.4, 0.5, 0.2],
        "ice" => [0.5, 0.9, 1.4],
        "wind" => [0.9, 1.0, 1.3],
        _ => [0.5, 1.2, 0.4],
    }
}

// ================================================================= See

/// Hohe Felsnadel im Meer (mit Moos, Vogelkot, Höhlen).
pub fn sea_stack(seed: i32, dark: bool) -> PropArt {
    let mut r = Rig::new();
    r.water = Some(-0.5);
    let rock = r.mat(mat(if dark { 0x2A2E36 } else { 0x4A4C54 }).pat(Pat::Bricks(9.0)).spec(20));
    let rock2 = r.mat(mat(if dark { 0x22262C } else { 0x3C3E46 }).pat(Pat::Grain));
    let moss = r.mat(mat(0x2E4A2E).pat(Pat::Fur(1.5)));
    let guano = r.mat(mat(0xD8D4C8));
    let hgt = 110.0 + (seed % 3) as f32 * 30.0;
    r.part();
    let n = 9;
    for k in 0..n {
        let t = k as f32 / n as f32;
        let rr = 26.0 * (1.0 - t * 0.55) + ((k * 7 + seed) % 5) as f32;
        let ox = ((k as f32 * 1.7 + seed as f32).sin()) * 4.0;
        let oy = ((k as f32 * 1.1 + seed as f32).cos()) * 3.0;
        r.cyl(v(ox, oy, t * hgt - 6.0), rr, rr * 0.8, hgt / n as f32 + 6.0, if k % 2 == 0 { rock } else { rock2 });
        // Felsbrocken brechen die Silhouette
        for j in 0..4 {
            let a = j as f32 * 1.6 + k as f32 * 0.9 + seed as f32;
            let br = rr * (0.35 + ((j + k) % 3) as f32 * 0.1);
            r.ell(v(ox + a.cos() * rr * 0.8, oy + a.sin() * rr * 0.6, t * hgt + br * 0.4), v(br, br * 0.8, br * 0.9), if j % 2 == 0 { rock2 } else { rock });
        }
    }
    // Kopf mit Moos und Vogelkot
    r.ell(v(0.0, 0.0, hgt + 2.0), v(14.0, 11.0, 6.0), moss);
    for i in 0..10 {
        let a = i as f32 * 2.3;
        r.dot(v(a.cos() * 10.0, a.sin() * 8.0 + 6.0, hgt - 6.0 - (i * 13 % 40) as f32), 0xE8E4D8, 0.0, 1);
    }
    r.ell(v(4.0, 6.0, hgt - 2.0), v(6.0, 3.0, 3.0), guano);
    // Höhlenmund an der Wasserlinie
    let cave = r.mat(mat(0x0C0C10).soft());
    r.ell(v(-6.0, 20.5, 6.0), v(6.0, 2.0, 5.0), cave);
    // Gischtrand
    let foam = r.mat(mat(0xE8F4F4).soft().bias(0.3));
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU;
        r.ell(v(a.cos() * 29.0, a.sin() * 23.0, 0.3), v(4.0, 3.0, 0.8), foam);
    }
    prop(&format!("seaStack{seed}{}", if dark { "d" } else { "" }), &r, 90, (hgt + 80.0) as i32, 40).shadow(30.0, 10.0).circle(24.0)
}

/// Niedrige Klippen knapp über dem Wasser.
pub fn sea_rocks(seed: i32) -> PropArt {
    let mut r = Rig::new();
    r.water = Some(-0.5);
    let rock = r.mat(mat(0x42444C).pat(Pat::Grain).spec(30));
    let weed = r.mat(mat(0x2A4A30).pat(Pat::Fur(1.2)));
    for i in 0..6 {
        let a = i as f32 * 2.1 + seed as f32;
        let rr = 8.0 + (i % 3) as f32 * 4.0;
        r.ell(v(a.cos() * 14.0, a.sin() * 9.0, 2.0), v(rr, rr * 0.8, rr * 0.7), rock);
        r.ell(v(a.cos() * 14.0, a.sin() * 9.0 + 2.0, 0.5), v(rr * 0.9, rr * 0.7, 1.5), weed);
    }
    prop(&format!("seaRocks{seed}"), &r, 70, 50, 18).shadow(26.0, 8.0).circle(18.0)
}

/// Eisberg aus Kristallblöcken.
pub fn iceberg(seed: i32) -> PropArt {
    let mut r = Rig::new();
    r.water = Some(-0.5);
    let ice = r.mat(mat(0xBEE4F2).spec(240).bias(0.1));
    let ice2 = r.mat(mat(0x7AB8D2).spec(200));
    let snow = r.mat(mat(0xF4FAFC).bias(0.15));
    for i in 0..9 {
        let a = i as f32 * 1.7 + seed as f32;
        let hh = 20.0 + ((i * 11 + seed * 3) % 40) as f32;
        let p = v(a.cos() * 16.0, a.sin() * 10.0, hh * 0.45);
        r.cube_rot(p, v(7.0 + (i % 3) as f32 * 3.0, 6.0, hh * 0.5), (i as f32 * 0.3).sin() * 0.2, a, if i % 3 == 0 { ice2 } else { ice });
        r.ell(add(p, v(0.0, 0.0, hh * 0.5)), v(7.0, 5.0, 2.0), snow);
    }
    prop(&format!("iceberg{seed}"), &r, 90, 110, 26).shadow(32.0, 9.0).circle(26.0)
}

/// Treibende Eisscholle (begehbar nicht, flach).
pub fn ice_floe(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let ice = r.mat(mat(0xD8EEF6).spec(160).bias(0.1));
    let edge = r.mat(mat(0x8AC0D4));
    let rx = 22.0 + (seed % 3) as f32 * 6.0;
    r.cyl(v(0.0, 0.0, -1.0), rx + 1.0, rx * 0.7 + 1.0, 2.0, edge);
    r.cyl(v(0.0, 0.0, 0.5), rx, rx * 0.7, 2.0, ice);
    for i in 0..5 {
        let a = i as f32 * 1.3 + seed as f32;
        r.dot(v(a.cos() * rx * 0.6, a.sin() * rx * 0.4, 2.6), 0xA8D4E4, 0.0, 1);
    }
    prop(&format!("iceFloe{seed}"), &r, 80, 50, 22)
}

/// Lavaspitze: schwarzer Fels mit glühenden Rissen.
pub fn lava_spire(seed: i32) -> PropArt {
    let mut r = Rig::new();
    r.water = Some(-0.5);
    let rock = r.mat(mat(0x1E1618).pat(Pat::Grain).spec(30));
    let lava = r.mat(mat(0xF06A22).glow(1.6).bias(0.3));
    let hgt = 60.0 + (seed % 3) as f32 * 20.0;
    for k in 0..6 {
        let t = k as f32 / 6.0;
        let rr = 18.0 * (1.0 - t * 0.7);
        r.cyl(v(((k + seed) as f32).sin() * 3.0, 0.0, t * hgt - 4.0), rr, rr * 0.8, hgt / 6.0 + 4.0, rock);
        for j in 0..4 {
            let a = j as f32 * 1.7 + k as f32 + seed as f32;
            let br = rr * 0.45;
            r.ell(v(a.cos() * rr * 0.8, a.sin() * rr * 0.6, t * hgt + br * 0.3), v(br, br * 0.8, br * 1.1), rock);
        }
    }
    for i in 0..18 {
        let a = i as f32 * 2.2 + seed as f32;
        let z = (i as f32 / 18.0) * hgt * 0.9;
        let rr = 18.0 * (1.0 - z / hgt * 0.7);
        r.dot(v(a.cos() * rr, a.sin() * rr * 0.8 + 1.0, z), 0xF07A2A, 1.8, 2);
    }
    r.ell(v(0.0, 0.0, 0.0), v(22.0, 16.0, 1.0), lava);
    prop(&format!("lavaSpire{seed}"), &r, 70, (hgt + 50.0) as i32, 26).shadow(20.0, 6.0).circle(16.0).light(0.0, -10.0, 10.0, 120.0, [1.6, 0.5, 0.15], 0.3)
}

/// Brennendes, halb gesunkenes Schiff.
pub fn burning_wreck(seed: i32) -> PropArt {
    let mut r = crate::ships::ship_rig("player");
    r.rotate(1, if seed % 2 == 0 { 0.38 } else { -0.32 }, v(0.0, 0.0, 0.0));
    r.rotate(0, 0.12, v(0.0, 0.0, 0.0));
    r.shift(v(0.0, 0.0, -8.0));
    r.dim(0.55);
    r.water = Some(0.0);
    let fire = r.mat(mat(0xFF8A2A).glow(2.0).bias(0.45).soft());
    let ember = r.mat(mat(0xC2341E).glow(1.2).bias(0.15));
    for i in 0..12 {
        let y = -30.0 + i as f32 * 6.0;
        let x = ((i * 7 + seed) % 5) as f32 * 2.0 - 4.0;
        let z = 8.0 + ((i * 3) % 4) as f32 * 3.0;
        r.ball(v(x, y, z), 3.0, ember);
        r.spike(v(x, y, z + 2.0), v(x + 0.5, y, z + 9.0 + (i % 3) as f32 * 3.0), 2.4, fire);
    }
    let c = render_oblique(&r, 1.1 + seed as f32 * 1.3, 190, 200, 56);
    let mut pa = PropArt::new(&format!("burningWreck{seed}"), c, 95, 144).shadow(0.0, 0.0).circle(34.0).light(0.0, -30.0, 30.0, 220.0, [1.8, 0.7, 0.25], 0.4);
    // hohe Flammen, im Spiel an mehreren Stellen des Rumpfs
    for f in 0..6 {
        pa.frames.push(wreck_flame(f));
    }
    pa
}

/// Flammenbild für brennende Wracks: drei züngelnde Zungen, unten breit und dunkelrot.
fn wreck_flame(f: i32) -> crate::canvas::Canvas {
    use crate::color::pick;
    use crate::noise::h01;
    let (w, h) = (36, 58);
    let mut c = crate::canvas::Canvas::new(w, h);
    let p = crate::props::p6(&[0x4A0C06, 0x8A1E0C, 0xC23C14, 0xE8681E, 0xF6A23C, 0xFFDC8A]);
    let cx = w as f32 / 2.0;
    let tongues = [(-8.0f32, 0.62f32, 0.0f32), (0.0, 1.0, 1.3), (8.0, 0.7, 2.6)];
    for y in 0..h {
        for x in 0..w {
            let t = 1.0 - y as f32 / h as f32;
            let mut best = 0.0f32;
            for (ox, ht, ph) in tongues {
                let tt = t / ht;
                if tt > 1.0 {
                    continue;
                }
                let wob = ((y as f32 * 0.32 + f as f32 * 1.05 + ph).sin() * 2.2 + (y as f32 * 0.8 - f as f32 * 1.9 + ph).sin() * 0.9) * tt;
                let half = 9.0 * (1.0 - tt).powf(0.7) + 1.0;
                let dx = (x as f32 + 0.5 - cx - ox * (1.0 - tt * 0.5) - wob).abs();
                if dx < half {
                    best = best.max((1.0 - dx / half) * (1.0 - tt * 0.6));
                }
            }
            if best <= 0.0 {
                continue;
            }
            // ausgefranste Spitzen
            if t > 0.4 && h01(x / 2, (y + f * 5) / 3, 31) < (t - 0.4) * 0.9 {
                continue;
            }
            let v = (best * 0.85 + (1.0 - t) * 0.2).clamp(0.0, 1.0);
            c.lit(x, y, pick(&p, v), 0.35 + v * 0.6);
        }
    }
    c
}

/// Korallenturm mit leuchtenden Spitzen.
pub fn coral_spire(seed: i32) -> PropArt {
    let mut r = Rig::new();
    r.water = Some(-0.5);
    let cols = [0xD86A5A, 0xE8A04A, 0xB84A8A, 0x5AB8A8];
    let c0 = r.mat(mat(cols[(seed % 4) as usize]).spec(60));
    let c1 = r.mat(mat(cols[((seed + 1) % 4) as usize]).spec(60));
    let tip = r.mat(mat(0x9AFF6A).glow(1.2).bias(0.3));
    r.ell(v(0.0, 0.0, 2.0), v(16.0, 12.0, 6.0), c0);
    for i in 0..9 {
        let a = i as f32 * 2.0 + seed as f32;
        let h = 30.0 + ((i * 13 + seed * 7) % 40) as f32;
        let b = v(a.cos() * 8.0, a.sin() * 6.0, 4.0);
        let m = add(b, v(a.cos() * 6.0, a.sin() * 3.0, h * 0.5));
        let t = add(b, v(a.cos() * 10.0 + (a * 2.0).sin() * 4.0, a.sin() * 5.0, h));
        r.curve(&[b, m, t], 3.6, 1.4, if i % 2 == 0 { c0 } else { c1 });
        r.ball(t, 1.8, tip);
    }
    prop(&format!("coralSpire{seed}"), &r, 70, 110, 22).shadow(18.0, 6.0).circle(14.0).light(0.0, -40.0, 40.0, 80.0, [0.5, 1.2, 0.5], 0.1)
}

/// Riesentang, der aus dem Wasser ragt (schwankt im Spiel).
pub fn kelp_tall(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let k0 = r.mat(mat(0x2E5A2E).pat(Pat::Stripes(4.0)));
    let k1 = r.mat(mat(0x4A7A36));
    let bulb = r.mat(mat(0x8AA84A).spec(80));
    for i in 0..5 {
        let a = i as f32 * 1.3 + seed as f32;
        let h = 40.0 + ((i * 11 + seed * 5) % 30) as f32;
        let b = v(a.cos() * 5.0, a.sin() * 3.0, 0.0);
        let pts = [b, add(b, v(3.0, 0.0, h * 0.35)), add(b, v(-2.0, 0.0, h * 0.7)), add(b, v(2.0, 0.0, h))];
        r.curve(&pts, 2.6, 1.0, if i % 2 == 0 { k0 } else { k1 });
        r.ball(pts[3], 1.8, bulb);
        // Blätter
        for j in 1..4 {
            let p = lerp3(pts[0], pts[3], j as f32 / 4.0);
            r.tri(p, add(p, v(6.0, 0.0, 3.0)), add(p, v(3.0, 0.0, 8.0)), k1);
        }
    }
    let mut pa = prop(&format!("kelpTall{seed}"), &r, 50, 90, 6);
    pa.sway = 30;
    pa
}

/// Boje mit Glocke und Laterne.
pub fn buoy() -> PropArt {
    let mut r = Rig::new();
    r.water = Some(-0.5);
    let red = r.mat(mat(0x9A2A22).pat(Pat::Stripes(4.0)).spec(80));
    let iron = r.mat(mat(0x26262C).spec(170));
    let brass = r.mat(mat(0xB08A3A).spec(220));
    let lamp = r.mat(mat(0xFFB04A).glow(1.8).bias(0.4));
    r.ell(v(0.0, 0.0, 2.0), v(6.0, 6.0, 5.0), red);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU;
        r.tube(&[v(a.cos() * 3.0, a.sin() * 3.0, 6.0), v(0.0, 0.0, 18.0)], 0.6, 0.6, iron);
    }
    r.ell(v(0.0, 0.0, 12.0), v(2.4, 2.4, 3.0), brass);
    r.ball(v(0.0, 0.0, 19.5), 1.8, lamp);
    prop("buoy", &r, 30, 44, 10).light(0.0, -18.0, 18.0, 90.0, [1.3, 0.8, 0.35], 0.2)
}

/// Mast eines versunkenen Schiffes ragt schräg aus dem Wasser.
pub fn sunk_mast(seed: i32) -> PropArt {
    let mut r = Rig::new();
    r.water = Some(-0.5);
    let wood = r.mat(mat(0x3A2616).pat(Pat::Grain));
    let sail = r.mat(mat(0x9A8E78).pat(Pat::Spots(4.0)));
    let rope = r.mat(mat(0x2A2018).soft());
    let lean = if seed % 2 == 0 { 0.35 } else { -0.3 };
    let top = v(lean * 50.0, 0.0, 80.0);
    r.tube(&[v(0.0, 0.0, -2.0), top], 2.2, 1.4, wood);
    let yz = 56.0;
    let y0 = v(lean * yz * 0.62 - 18.0, 0.0, yz);
    let y1 = v(lean * yz * 0.62 + 18.0, 0.0, yz - 4.0);
    r.tube(&[y0, y1], 1.1, 1.1, wood);
    r.quad(y0, y1, add(y1, v(-2.0, 1.0, -22.0)), add(y0, v(6.0, 1.0, -16.0)), sail);
    r.ell(add(top, v(-lean * 8.0, 0.0, -10.0)), v(4.0, 4.0, 1.6), wood);
    r.tube(&[top, v(-20.0, 4.0, 0.0)], 0.4, 0.4, rope);
    prop(&format!("sunkMast{seed}"), &r, 110, 120, 16).circle(6.0)
}

// ================================================================= Werft des Schiffsmeisters

/// Helling mit einem Schiff im Bau: Kiel auf Pallen, Spanten wie Rippen, unten erste Planken,
/// Gerüst mit Laufbohlen, Bug- und Achtersteven.
pub fn slipway() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let fresh = r.mat(mat(0x8A6440).pat(Pat::Grain));
    let plank = r.mat(mat(0x6A4A2E).pat(Pat::Planks(2.4)));
    let tar = r.mat(mat(0x1E1814).pat(Pat::Grain).spec(60));
    // Rampe aus Bohlen
    r.cube(v(0.0, 0.0, 1.5), v(84.0, 26.0, 1.5), plank);
    for k in 0..7 {
        let x = -66.0 + k as f32 * 22.0;
        r.cube(v(x, 0.0, 5.0), v(3.0, 8.0, 3.0), m.wood);
    }
    // Kiel, Steven
    r.tube(&[v(-70.0, 0.0, 9.0), v(70.0, 0.0, 9.0)], 2.6, 2.6, tar);
    r.curve(&[v(68.0, 0.0, 9.0), v(80.0, 0.0, 20.0), v(84.0, 0.0, 44.0)], 2.4, 1.8, fresh);
    r.curve(&[v(-70.0, 0.0, 9.0), v(-74.0, 0.0, 26.0), v(-72.0, 0.0, 40.0)], 2.4, 2.0, fresh);
    // Spanten
    for i in 0..11 {
        let x = -60.0 + i as f32 * 12.0;
        let k = (1.0 - (x / 72.0).powi(2)).max(0.1).sqrt();
        let w = 24.0 * k;
        for side in [-1.0f32, 1.0] {
            r.curve(&[v(x, 0.0, 9.0), v(x, side * w * 0.8, 14.0), v(x, side * w, 26.0), v(x, side * w * 0.96, 40.0)], 1.5, 1.2, fresh);
        }
    }
    // erste Plankengänge unten
    for row in 0..3 {
        let z = 13.0 + row as f32 * 4.5;
        for side in [-1.0f32, 1.0] {
            let pts: Vec<V3> = (0..=12).map(|j| {
                let x = -58.0 + j as f32 * 10.0;
                let k = (1.0 - (x / 72.0).powi(2)).max(0.1).sqrt();
                let w = 24.0 * k * (0.82 + row as f32 * 0.07);
                v(x, side * w, z)
            }).collect();
            r.tube(&pts, 1.6, 1.6, plank);
        }
    }
    // Gerüst mit Laufbohlen
    for x in [-56.0f32, -20.0, 16.0, 52.0] {
        for side in [-1.0f32, 1.0] {
            r.cyl(v(x, side * 32.0, 0.0), 1.3, 1.3, 44.0, m.wood);
        }
        r.tube(&[v(x, -32.0, 30.0), v(x, 32.0, 30.0)], 0.9, 0.9, m.wood);
    }
    for side in [-1.0f32, 1.0] {
        r.cube(v(-2.0, side * 32.0, 30.0), v(60.0, 3.0, 0.8), plank);
    }
    // Leiter
    r.tube(&[v(60.0, 34.0, 0.0), v(56.0, 34.0, 30.0)], 0.8, 0.8, m.wood);
    r.tube(&[v(64.0, 34.0, 0.0), v(60.0, 34.0, 30.0)], 0.8, 0.8, m.wood);
    prop("slipway", &r, 200, 150, 40).shadow(80.0, 10.0).boxc(78.0, 22.0)
}

/// Ladekran: Mast mit schrägem Ausleger, Seil, hängende Kiste, Gegengewicht, Laterne.
pub fn crane() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let rope = r.mat(mat(0x6A5434).soft());
    let lamp = r.mat(mat(0xFFC060).glow(2.0).bias(0.45));
    r.cube(v(0.0, 0.0, 3.0), v(9.0, 9.0, 3.0), m.trim);
    r.cyl(v(0.0, 0.0, 6.0), 3.0, 3.0, 84.0, m.wood);
    r.tube(&[v(0.0, 0.0, 70.0), v(44.0, 0.0, 96.0)], 2.0, 1.4, m.wood);
    r.tube(&[v(0.0, 0.0, 88.0), v(44.0, 0.0, 96.0)], 0.6, 0.6, rope);
    r.tube(&[v(0.0, 0.0, 74.0), v(-16.0, 0.0, 80.0)], 1.6, 1.6, m.wood);
    r.cube(v(-16.0, 0.0, 74.0), v(4.0, 4.0, 5.0), m.iron);
    r.tube(&[v(44.0, 0.0, 95.0), v(44.0, 0.0, 44.0)], 0.6, 0.6, rope);
    r.cube(v(44.0, 0.0, 36.0), v(8.0, 8.0, 7.0), m.wood);
    r.cube(v(44.0, 0.0, 43.5), v(8.4, 8.4, 0.6), m.iron);
    r.tube(&[v(0.0, 3.0, 60.0), v(0.0, 8.0, 62.0)], 0.5, 0.5, m.iron);
    r.ball(v(0.0, 9.0, 59.0), 2.2, lamp);
    prop("crane", &r, 120, 140, 20).shadow(14.0, 5.0).circle(9.0).light(0.0, -60.0, 60.0, 180.0, [1.6, 1.0, 0.5], 0.15)
}

/// Taurolle.
pub fn rope_coil() -> PropArt {
    let mut r = Rig::new();
    let rope = r.mat(mat(0x8A7048).pat(Pat::Stripes(1.2)));
    for k in 0..4 {
        let z = 1.5 + k as f32 * 2.4;
        let rad = 9.0 - k as f32 * 1.2;
        let pts: Vec<V3> = (0..=24).map(|j| {
            let a = j as f32 / 24.0 * std::f32::consts::TAU;
            v(a.cos() * rad, a.sin() * rad, z)
        }).collect();
        r.tube(&pts, 1.4, 1.4, rope);
    }
    prop("ropeCoil", &r, 32, 30, 8).shadow(10.0, 3.0)
}

// ================================================================= Glutwacht als runde Hafenfestung

/// Zinnenbrüstung auf der Ringmauer: 64 px breites Stück mit drei Zinnen, Moos und Ruß.
pub fn battlement(seed: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let moss = r.mat(mat(0x2E3A28).soft());
    r.part();
    r.cube(v(0.0, -3.0, 7.0), v(32.0, 4.0, 7.0), m.brick);
    r.cube(v(0.0, -3.0, 14.5), v(32.6, 4.6, 1.2), m.trim);
    for k in 0..3 {
        let x = -21.0 + k as f32 * 21.0;
        let h = 9.0 - ((seed as i32 + k) % 3) as f32 * 1.5;
        r.cube(v(x, -3.0, 15.5 + h * 0.5), v(6.5, 3.6, h * 0.5), m.brick_d);
        r.cube(v(x, -3.0, 15.6 + h), v(7.0, 4.0, 0.9), m.trim);
    }
    for i in 0..10 {
        let x = -30.0 + ((i * 13 + seed as i32 * 7) % 60) as f32;
        r.dot(v(x, 1.2, 2.0 + ((i * 5) % 9) as f32), if i % 3 == 0 { 0x2A3A26 } else { 0x141216 }, 0.0, 1);
    }
    r.ell(v(-26.0 + (seed % 3) as f32 * 20.0, 0.8, 3.0), v(6.0, 1.0, 2.5), moss);
    prop(&format!("battlement{seed}"), &r, 72, 56, 6).shadow(30.0, 4.0).boxc(31.0, 5.0)
}

/// Gebrochener Schiffsmast als Ruinensäule: Mastfuß in Steinsockel, zerfetztes Segel, Rah,
/// Wanten, hängende Laterne (glimmt).
pub fn mast_pillar(seed: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let sail = r.mat(mat(0x6A5E4A).pat(Pat::Stripes(7.0)).soft());
    let rope = r.mat(mat(0x5A4A32));
    let lamp = r.mat(mat(0xFFB45A).glow(1.8).bias(0.4).soft());
    let hgt = 150.0 - (seed % 3) as f32 * 18.0;
    r.part();
    // Sockel aus Quadern
    r.cube(v(0.0, -6.0, 6.0), v(12.0, 9.0, 6.0), m.trim);
    r.cube(v(0.0, -6.0, 13.0), v(10.0, 7.5, 1.4), m.brick_d);
    // Mast, leicht schief, oben gesplittert
    let lean = if seed % 2 == 0 { 4.0 } else { -5.0 };
    r.tube(&[v(0.0, -6.0, 12.0), v(lean * 0.5, -6.0, hgt * 0.55), v(lean, -6.0, hgt)], 5.0, 3.6, m.wood);
    for k in 0..5 {
        let a = k as f32 * 1.3;
        r.spike(v(lean, -6.0, hgt - 2.0), v(lean + a.cos() * 3.0, -6.0 + a.sin() * 2.0, hgt + 6.0 + (k % 2) as f32 * 4.0), 1.4, m.wood);
    }
    // Eisenbänder
    for z in [30.0f32, 62.0, 94.0] {
        r.cyl(v(lean * z / hgt, -6.0, z), 5.4, 5.4, 2.0, m.iron);
    }
    // Rah mit zerfetztem Segel
    let rz = hgt * 0.68;
    r.tube(&[v(-30.0 + lean * 0.6, -4.0, rz + 4.0), v(28.0 + lean * 0.6, -4.0, rz - 4.0)], 1.8, 1.4, m.wood);
    let (a, b) = (v(-26.0, -3.0, rz + 2.0), v(22.0, -3.0, rz - 3.0));
    r.quad(a, b, v(16.0, -2.0, rz - 34.0), v(-12.0, -2.0, rz - 40.0), sail);
    r.tri(v(-12.0, -2.0, rz - 40.0), v(16.0, -2.0, rz - 34.0), v(2.0, -1.6, rz - 52.0), sail);
    // Wanten zum Sockel
    for sx in [-12.0f32, 12.0] {
        r.tube(&[v(lean * 0.8, -6.0, hgt * 0.8), v(sx, -2.0, 12.0)], 0.5, 0.5, rope);
    }
    // Laterne an der Rah
    r.tube(&[v(20.0, -4.0, rz - 3.0), v(20.0, -4.0, rz - 14.0)], 0.4, 0.4, m.iron);
    r.cube(v(20.0, -4.0, rz - 18.0), v(3.0, 3.0, 4.0), m.iron);
    r.ell(v(20.0, -2.6, rz - 18.0), v(2.2, 1.0, 3.0), lamp);
    prop(&format!("mastPillar{seed}"), &r, 80, 200, 10)
        .shadow(18.0, 6.0)
        .circle(11.0)
        .light(20.0, -2.0, hgt * 0.68 - 18.0, 110.0, [1.3, 0.8, 0.4], 0.25)
}

/// Kielbogen: die Rippen eines gestrandeten Rumpfs, als Torbogen über einem Weg (keine Kollision
/// in der Mitte; die Füße kollidieren nicht, damit man hindurchgehen kann).
pub fn hull_arch() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let bone = r.mat(mat(0x5A4630).pat(Pat::Grain));
    r.part();
    // Kiel oben als Firstbalken
    r.tube(&[v(-6.0, -40.0, 104.0), v(0.0, -20.0, 108.0), v(6.0, 0.0, 104.0)], 4.0, 3.4, m.wood);
    for k in 0..5 {
        let y = -36.0 + k as f32 * 8.0;
        let w = 54.0 - (k as f32 - 2.0).abs() * 4.0;
        for s in [-1.0f32, 1.0] {
            r.tube(&[v(0.0, y, 106.0), v(s * w * 0.55, y, 92.0), v(s * w * 0.95, y, 52.0), v(s * w, y, 6.0)], 2.6, 2.0, bone);
        }
    }
    // Planken-Reste und Eisennägel
    for k in 0..6 {
        let s = if k % 2 == 0 { -1.0 } else { 1.0 };
        let z = 30.0 + k as f32 * 9.0;
        r.cube(v(s * 50.0, -20.0 + (k % 3) as f32 * 6.0, z), v(2.0, 7.0, 3.0), m.wood);
    }
    for k in 0..8 {
        r.dot(v(-44.0 + k as f32 * 12.0, 0.8, 60.0 + (k % 3) as f32 * 14.0), 0x2A2A30, 0.0, 1);
    }
    // Laterne am First
    r.tube(&[v(0.0, -2.0, 104.0), v(0.0, -2.0, 92.0)], 0.4, 0.4, m.iron);
    r.ell(v(0.0, -2.0, 88.0), v(3.0, 3.0, 4.0), m.fire);
    prop("hullArch", &r, 140, 150, 8).light(0.0, -2.0, 88.0, 120.0, [1.2, 0.7, 0.35], 0.3)
}

/// Kettenpfahl: Eisenpfahl mit hängenden Ketten und Haken (Hafen, Richtstätte).
pub fn chain_post() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    r.cyl(v(0.0, 0.0, 0.0), 4.0, 4.0, 6.0, m.trim);
    r.tube(&[v(0.0, 0.0, 4.0), v(0.0, 0.0, 58.0)], 2.0, 1.6, m.iron);
    r.tube(&[v(-10.0, 0.0, 56.0), v(10.0, 0.0, 56.0)], 1.2, 1.2, m.iron);
    for s in [-1.0f32, 1.0] {
        let mut pts = vec![];
        for k in 0..9 {
            let t = k as f32 / 8.0;
            pts.push(v(s * 10.0 + s * (t * 3.0).sin() * 2.0, 0.6, 56.0 - t * 34.0 + (t * PI).sin() * 3.0));
        }
        r.tube(&pts, 0.9, 0.9, m.iron);
        r.spike(v(s * 10.0, 0.6, 22.0), v(s * 12.0, 0.6, 16.0), 1.2, m.iron);
    }
    prop("chainPost", &r, 40, 80, 6).shadow(6.0, 3.0).circle(5.0)
}

// ================================================================= Prolog: der Wrackzwinger

/// Hohe Zwingermauer (Ost-West, 128 px lang): nasses, bemoostes Mauerwerk mit Strebepfeilern,
/// Ketten, Spinnweben in den Ecken und Rankenspuren.
pub fn high_wall(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let moss = r.mat(mat(0x26342A).pat(Pat::Spots(3.0)).soft());
    let silk = r.mat(mat(0xC8CCC4).soft().bias(0.2));
    let hgt = 176.0;
    r.part();
    r.cube(v(0.0, -14.0, 6.0), v(64.5, 15.0, 6.0), m.trim);
    r.cube(v(0.0, -14.0, hgt * 0.5), v(64.0, 14.0, hgt * 0.5), m.brick);
    r.cube(v(0.0, -14.0, hgt - 1.0), v(64.8, 14.8, 1.6), m.trim);
    // Zinnen
    let mut x = -58.0;
    while x <= 58.0 {
        r.cube(v(x, -3.0, hgt + 6.0), v(4.5, 3.0, 6.0), m.brick_d);
        x += 14.5;
    }
    // Strebepfeiler, Gesims auf halber Höhe
    for bx in [-46.0f32, 46.0] {
        r.cube(v(bx, 3.0, 50.0), v(7.0, 5.0, 50.0), m.brick_d);
        r.cube_rot(v(bx, 1.0, 104.0), v(7.0, 3.5, 7.0), 0.6, 0.0, m.trim);
    }
    r.cube(v(0.0, 0.4, 92.0), v(64.6, 1.2, 1.8), m.trim);
    // Ketten mit Haken
    for cx in [-22.0f32, 20.0] {
        let mut pts = vec![];
        for k in 0..10 {
            let t = k as f32 / 9.0;
            pts.push(v(cx + (t * 5.0).sin() * 2.0, 1.2, 150.0 - t * 70.0));
        }
        r.tube(&pts, 0.9, 0.9, m.iron);
        r.spike(v(cx, 1.2, 80.0), v(cx + 2.0, 1.2, 74.0), 1.3, m.iron);
    }
    // Moos und Wasserspuren unten
    for k in 0..7 {
        let x = -56.0 + k as f32 * 18.0 + (seed * 5 % 7) as f32;
        r.ell(v(x, 0.8, 8.0 + (k % 3) as f32 * 6.0), v(7.0, 1.0, 4.0), moss);
    }
    // Spinnweben in den Ecken (Seide)
    for s in [-1.0f32, 1.0] {
        let c = v(s * 62.0, 1.4, hgt - 4.0);
        for k in 0..6 {
            let a = k as f32 / 5.0 * PI * 0.5;
            r.tube(&[c, add(c, v(-s * a.cos() * 30.0, 0.0, -a.sin() * 30.0))], 0.35, 0.35, silk);
        }
        for ring in 1..4 {
            let rr = ring as f32 * 9.0;
            let mut pts = vec![];
            for k in 0..6 {
                let a = k as f32 / 5.0 * PI * 0.5;
                pts.push(add(c, v(-s * a.cos() * rr, 0.0, -a.sin() * rr)));
            }
            r.tube(&pts, 0.3, 0.3, silk);
        }
    }
    for i in 0..60 {
        let x = -62.0 + ((i * 41 + seed * 13) % 124) as f32;
        let z = 8.0 + ((i * 29 + seed * 7) % 160) as f32;
        r.dot(v(x, 0.6, z), if i % 3 == 0 { 0x2A3A26 } else { 0x141216 }, 0.0, 1);
    }
    // jede zweite Mauer trägt eine Wandfackel: Lichtinseln entlang der Mauer
    if seed % 2 == 0 {
        sconce(&mut r, &m, v(0.0, 0.4, 58.0));
    }
    let pa = prop(&format!("highWall{seed}"), &r, 150, 240, 10).shadow(66.0, 9.0).boxc(64.0, 26.0);
    if seed % 2 == 0 {
        pa.light(0.0, -2.0, 64.0, 170.0, [1.2, 0.6, 0.28], 0.25)
    } else {
        pa
    }
}

/// Hohe Zwingermauer (Nord-Süd, 128 px lang; Fußpunkt = Südende).
pub fn high_wall_v() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let hgt = 176.0;
    r.part();
    r.cube(v(0.0, -64.0, 6.0), v(15.0, 64.5, 6.0), m.trim);
    r.cube(v(0.0, -64.0, hgt * 0.5), v(14.0, 64.0, hgt * 0.5), m.brick);
    r.cube(v(0.0, -64.0, hgt - 1.0), v(14.8, 64.8, 1.6), m.trim);
    let mut y = -122.0;
    while y <= -4.0 {
        r.cube(v(-10.5, y, hgt + 6.0), v(3.0, 4.5, 6.0), m.brick_d);
        y += 14.0;
    }
    r.cube(v(15.2, -64.0, 92.0), v(1.2, 64.6, 1.8), m.trim);
    prop("highWallV", &r, 44, 330, 10).shadow(16.0, 4.0).boxc(15.0, 128.0)
}

/// Riesiges Spinnennetz zwischen zwei Pfählen bzw. Trümmern (flach im Bild, Seide glänzt).
pub fn spider_web(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let silk = r.mat(mat(0xD8DCD2).soft().bias(0.3).spec(90));
    let (w, h) = (54.0 + (seed % 2) as f32 * 14.0, 70.0);
    r.part();
    for s in [-1.0f32, 1.0] {
        r.tube(&[v(s * w, 0.0, 0.0), v(s * (w - 4.0), 0.0, h + 8.0)], 2.2, 1.6, m.wood);
    }
    let c = v(0.0, 0.0, h * 0.58);
    let spokes = 12;
    let mut ends = vec![];
    for k in 0..spokes {
        let a = k as f32 / spokes as f32 * TAU + seed as f32 * 0.3;
        let e = v((a.cos() * w * 0.95).clamp(-w + 3.0, w - 3.0), 0.0, (c[2] + a.sin() * h * 0.55).clamp(3.0, h + 4.0));
        r.tube(&[c, e], 0.32, 0.32, silk);
        ends.push(e);
    }
    for ring in 1..7 {
        let t = ring as f32 / 7.0;
        let mut pts = vec![];
        for e in ends.iter().chain(ends.first()) {
            pts.push(lerp3(c, *e, t + ((ring * 3 + seed) % 4) as f32 * 0.01));
        }
        r.tube(&pts, 0.28, 0.28, silk);
    }
    // eingesponnene Beute im Netz
    r.ell(v(w * 0.3, 0.6, h * 0.7), v(5.0, 3.0, 9.0), silk);
    prop(&format!("spiderWeb{seed}"), &r, (w * 2.0) as i32 + 16, 100, 6).shadow(w, 3.0)
}

/// Netz der Meeresspinne, flach am Boden klebend (Draufsicht wie der Boden): unregelmäßige
/// Speichen, durchhängende Fangspirale, zerrissene Randfäden und glänzende Klebetropfen.
/// Ursprung in der Mitte.
pub fn web_ground(seed: i32) -> crate::canvas::Canvas {
    let mut r = Rig::new();
    let silk = r.mat(mat(0xE4E6DC).soft().bias(0.35).spec(120));
    let old = r.mat(mat(0xB8BAAE).soft().bias(0.2).spec(60));
    let drop = r.mat(mat(0xD6F0E6).spec(255).bias(0.3));
    let h = |k: i32| (((k * 7919 + seed * 104_729) % 1000 + 1000) % 1000) as f32 / 1000.0;
    r.part();
    let (rx, ry) = (31.0, 22.0);
    let c = v(0.0, 0.0, 0.5);
    let spokes = 11;
    let mut ends = vec![];
    for k in 0..spokes {
        let a = k as f32 / spokes as f32 * TAU + seed as f32 * 0.37 + (h(k) - 0.5) * 0.3;
        let l = 0.78 + 0.22 * h(k + 40);
        let e = v(a.cos() * rx * l, a.sin() * ry * l, 0.3);
        r.tube(&[c, e], 0.45, 0.4, if k % 4 == 3 { old } else { silk });
        // Haltefaden über den Rand hinaus
        if h(k + 80) > 0.45 {
            let f = v(a.cos() * rx * (l + 0.22), a.sin() * ry * (l + 0.22), 0.2);
            r.tube(&[e, f], 0.36, 0.3, old);
        }
        ends.push(e);
    }
    // Fangspirale: zwischen den Speichen leicht zur Mitte durchhängend, einzelne Stücke zerrissen
    for ring in 1..7 {
        let t = ring as f32 / 7.0;
        let mut pts = vec![];
        for k in 0..=spokes {
            let e0 = ends[(k % spokes) as usize];
            let e1 = ends[((k + 1) % spokes) as usize];
            pts.push(lerp3(c, e0, t));
            if k < spokes {
                let m = lerp3(lerp3(c, e0, t), lerp3(c, e1, t), 0.5);
                pts.push(lerp3(m, c, 0.07));
            }
        }
        // in Stücken ziehen, damit Risse entstehen
        let mut seg = vec![];
        for (i, p) in pts.iter().enumerate() {
            seg.push(*p);
            let torn = h(ring * 31 + i as i32) > 0.9;
            if (torn || i == pts.len() - 1) && seg.len() > 1 {
                r.tube(&seg, 0.4, 0.4, if ring % 3 == 0 { old } else { silk });
                seg.clear();
            }
            if torn {
                seg.clear();
            }
        }
    }
    // Klebetropfen auf den Fäden
    for k in 0..16 {
        let e = ends[((k * 5) % spokes) as usize];
        let p = lerp3(c, e, 0.2 + 0.75 * h(k + 200));
        r.ell(p, v(0.8, 0.8, 0.7), drop);
    }
    // Knoten in der Mitte
    r.ell(v(0.0, 0.0, 0.8), v(2.6, 2.0, 1.0), silk);
    crate::rig::render_oblique(&r, 0.0, 76, 56, 28)
}

/// Fliegendes, aufgefaltetes Netz (senkrecht zur Kamera): Speichen, Spirale und schwere
/// Klebeklumpen an den Enden. Ursprung in der Mitte.
pub fn web_net() -> crate::canvas::Canvas {
    let mut r = Rig::new();
    let silk = r.mat(mat(0xE8EAE0).soft().bias(0.4).spec(120));
    let blob = r.mat(mat(0xD2D6C8).pat(Pat::Stripes(1.4)).soft().bias(0.25).spec(80));
    r.part();
    let c = v(0.0, 0.0, 0.0);
    let n = 10;
    let mut ends = vec![];
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU + 0.2;
        let l = if k % 2 == 0 { 21.0 } else { 18.5 };
        let e = v(a.cos() * l, 0.0, a.sin() * l);
        r.tube(&[c, e], 0.5, 0.45, silk);
        r.ell(e, v(1.6, 1.4, 1.6), blob);
        ends.push(e);
    }
    for ring in 1..5 {
        let t = ring as f32 / 5.0;
        let mut pts = vec![];
        for k in 0..=n {
            pts.push(lerp3(c, ends[k % n], t));
        }
        r.tube(&pts, 0.42, 0.42, silk);
    }
    r.ell(c, v(3.2, 2.6, 3.2), blob);
    crate::rig::render_oblique(&r, 0.0, 52, 52, 26)
}

/// Netzklumpen (kurz nach dem Ausspeien): fest gewickelte Seidenkugel mit losen Fäden.
pub fn web_ball() -> crate::canvas::Canvas {
    let mut r = Rig::new();
    let silk = r.mat(mat(0xDCDED2).pat(Pat::Stripes(1.2)).soft().bias(0.3).spec(90));
    let wet = r.mat(mat(0xC4DCD2).spec(230).bias(0.2));
    r.part();
    r.ell(v(0.0, 0.0, 0.0), v(5.0, 4.6, 4.8), silk);
    r.ell(v(-1.5, 1.0, 1.6), v(1.6, 1.0, 1.2), wet);
    for k in 0..6 {
        let a = k as f32 * 1.05;
        r.tube(&[v(a.cos() * 4.0, 0.0, a.sin() * 4.0), v(a.cos() * 7.5, 0.4, a.sin() * 7.0 - 1.5)], 0.4, 0.3, silk);
    }
    crate::rig::render_oblique(&r, 0.0, 22, 22, 11)
}

/// Kokon: eingesponnener Ertrunkener (liegend) bzw. eingesponnenes Fass (stehend).
pub fn cocoon(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let silk = r.mat(mat(0xBCC0B4).pat(Pat::Stripes(2.5)).soft().bias(0.15));
    let dark = r.mat(mat(0x5A584E).soft());
    r.part();
    if seed % 2 == 0 {
        r.ell_rot(v(0.0, 0.0, 6.0), v(18.0, 7.0, 6.5), 0.0, 0.25, silk);
        r.ell(v(-16.0, 0.0, 7.0), v(6.0, 6.0, 6.0), silk);
        r.ell(v(-18.0, 2.0, 8.0), v(2.5, 1.0, 2.0), dark);
    } else {
        r.ell(v(0.0, 0.0, 16.0), v(11.0, 10.0, 16.0), silk);
        r.ell(v(0.0, 0.0, 33.0), v(6.0, 6.0, 4.0), silk);
    }
    for k in 0..5 {
        let a = k as f32 * 1.7;
        r.tube(&[v(a.cos() * 12.0, a.sin() * 6.0, 2.0), v(a.cos() * 22.0, a.sin() * 12.0, 0.0)], 0.3, 0.3, silk);
    }
    prop(&format!("cocoon{seed}"), &r, 64, 56, 8).shadow(16.0, 5.0).circle(10.0)
}

/// Eingesponnene Leiche des Spielers (Prolog-Niederlage): dicht umwickelter Leib mit schräg
/// laufenden Seidenbändern, nassen, glänzenden Speichelflecken, durchsickerndem Blut, losen
/// Fäden am Boden und einer bleichen Hand, die aus der Hülle ragt; unter der Seide zeichnet sich
/// das Gesicht ab. `vertical`: Kopf nach Norden (liegt so im Sarg), sonst Kopf nach Osten
/// (wie die liegende Figur). Ursprung: senkrecht am Fußende, waagrecht in der Mitte.
pub fn wrapped_body(vertical: bool) -> crate::canvas::Canvas {
    let mut r = Rig::new();
    let silk = r.mat(mat(0xB9B4A0).pat(Pat::Stripes(1.6)).soft().bias(0.08));
    let band = r.mat(mat(0x8C866E).pat(Pat::Stripes(1.1)).spec(30));
    let wet = r.mat(mat(0xA6C2A0).spec(230).bias(0.1));
    let rot_ = r.mat(mat(0x4E4634).soft());
    let blood = r.mat(mat(0x441410).spec(70));
    let skin = r.mat(mat(0x8C9282).spec(40));
    // Körperkoordinaten: u längs vom Fuß (0) zum Scheitel (46), w quer, z hoch
    let at = |u: f32, w: f32, z: f32| -> V3 { if vertical { v(w, -u, z) } else { v(u - 23.0, w, z) } };
    let rad = |ru: f32, rw: f32, rz: f32| -> V3 { if vertical { v(rw, ru, rz) } else { v(ru, rw, rz) } };
    // Querschnitt (halbe Breite, halbe Höhe) längs des Leibs
    let prof: [(f32, f32, f32); 9] = [(0.0, 3.5, 2.2), (4.0, 5.0, 3.0), (12.0, 6.4, 3.8), (21.0, 7.8, 4.3), (29.0, 8.8, 5.0), (34.0, 9.6, 4.6), (37.5, 4.2, 3.1), (41.5, 5.0, 4.2), (46.0, 2.0, 1.9)];
    let body_r = |u: f32| -> (f32, f32) {
        let u = u.clamp(0.0, 46.0);
        for k in 1..prof.len() {
            let (u1, w1, z1) = prof[k];
            if u <= u1 {
                let (u0, w0, z0) = prof[k - 1];
                let t = (u - u0) / (u1 - u0).max(0.01);
                return (w0 + (w1 - w0) * t, z0 + (z1 - z0) * t);
            }
        }
        (2.0, 2.2)
    };
    r.part();
    for &(u, ru, rw, rz) in &[(4.0f32, 5.0f32, 5.0f32, 3.0f32), (12.0, 10.0, 6.4, 3.8), (21.0, 7.0, 7.8, 4.3), (29.0, 9.0, 8.8, 5.0), (34.0, 4.0, 9.6, 4.6), (37.5, 2.6, 4.2, 3.1), (41.5, 4.6, 5.0, 4.2)] {
        r.ell(at(u, 0.0, rz), rad(ru, rw, rz), silk);
    }
    // schräg laufende Wickelbänder über die sichtbare Oberseite
    for k in 0..15 {
        let u0 = 1.0 + k as f32 * 3.0;
        let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
        let mut pts = vec![];
        for j in 0..=8 {
            let th = -PI / 2.0 + j as f32 / 8.0 * PI;
            let u = u0 + dir * (j as f32 / 8.0 - 0.5) * 3.2;
            let (rw, rz) = body_r(u);
            pts.push(at(u, rw * th.sin() * 1.05, rz + rz * th.cos() * 1.06));
        }
        r.tube(&pts, 0.55, 0.55, band);
    }
    // lose Fäden, flach am Boden verklebt (schräg längs des Leibs, nicht quer wie Beine)
    for k in 0..5 {
        let u = 5.0 + k as f32 * 8.5;
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (rw, _) = body_r(u);
        r.tube(&[at(u, side * rw * 0.95, 0.8), at(u + 4.0, side * (rw + 1.6), 0.1), at(u + 8.0 + (k % 3) as f32, side * (rw + 2.4), 0.0)], 0.22, 0.16, band);
    }
    // nasse Speichelflecken, Verwesung, durchsickerndes Blut
    for &(u, w) in &[(31.0f32, -3.0f32), (22.0, 4.0), (9.0, -2.0), (40.0, 2.0)] {
        let (_, rz) = body_r(u);
        r.ell(at(u, w, rz * 2.0 - 0.6), rad(2.6, 2.0, 0.7), wet);
    }
    for &(u, w) in &[(17.0f32, -4.5f32), (26.0, 5.5)] {
        let (_, rz) = body_r(u);
        r.ell(at(u, w, rz * 1.7), rad(2.4, 1.8, 0.8), rot_);
    }
    let (_, cz) = body_r(28.0);
    r.ell(at(28.0, 1.5, cz * 2.0 - 0.4), rad(3.4, 2.6, 0.8), blood);
    // bleiche Hand, die aus der Hülle ragt und kraftlos längs am Leib liegt
    let (rw, rz) = body_r(20.0);
    let palm = at(18.5, -(rw + 0.6), rz * 0.9);
    r.ell(palm, rad(2.4, 1.6, 1.1), skin);
    for f in 0..4 {
        let fw = -(rw + 0.2) - f as f32 * 0.7;
        r.tube(&[at(16.8, fw, rz * 0.8), at(14.6, fw - 0.2, rz * 0.5), at(13.4, fw, 0.6)], 0.4, 0.28, skin);
    }
    // Gesicht unter der Seide: Augenhöhlen und offener Mund
    let (_, hz) = body_r(41.5);
    for w in [-1.8f32, 1.8] {
        r.dot(at(42.6, w, hz * 2.0 - 0.2), 0x2E2A22, 0.0, 1);
    }
    r.dot(at(39.8, 0.0, hz * 2.0 - 0.6), 0x241E18, 0.0, 1);
    if vertical {
        crate::rig::render_oblique(&r, 0.0, 36, 66, 8)
    } else {
        crate::rig::render_oblique(&r, 0.0, 64, 40, 14)
    }
}

// ================================================================= Truhe

/// Schatztruhe als 3D-Modell: Plankenkorpus, gewölbter Deckel, Eisenbänder mit Nieten, Eckbeschläge,
/// Messingschloss mit Schlüsselloch. Offen: Deckel nach hinten geklappt, darin glimmende Münzen und Steine.
pub fn chest_rig(open: bool) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let wood = r.mat(mat(0x4A2A16).pat(Pat::Planks(3.2)).spec(12));
    let wood_d = r.mat(mat(0x2E1A10).pat(Pat::Planks(3.2)));
    let band = r.mat(mat(0x2C2A30).pat(Pat::Rivets(3.0)).spec(160));
    let brass = r.mat(mat(0xB88A3A).spec(230).bias(0.12));
    let inner = r.mat(mat(0x120C0A).soft());
    let coin = r.mat(mat(0xE0B04A).spec(240).bias(0.25).glow(0.35));
    let (hx, hy, hz) = (15.5f32, 9.0f32, 7.5f32);
    r.part();
    // Korpus mit Sockelleiste
    r.cube(v(0.0, 0.0, hz), v(hx, hy, hz), wood);
    r.cube(v(0.0, 0.0, 0.9), v(hx + 0.6, hy + 0.6, 0.9), wood_d);
    // Eisenbänder um den Korpus
    for bx in [-9.8f32, 9.8] {
        r.cube(v(bx, 0.0, hz + 0.2), v(1.2, hy + 0.35, hz + 0.25), band);
    }
    // Eckbeschläge unten vorn und hinten
    for (cx, cy) in [(-hx, hy), (hx, hy), (-hx, -hy), (hx, -hy)] {
        r.cube(v(cx * 0.97, cy * 0.97, 1.6), v(1.4, 1.4, 1.6), m.iron);
    }
    let top = hz * 2.0;
    if open {
        // Inneres: dunkler Hohlraum, darin Münzhaufen und Edelsteine
        r.cube(v(0.0, 0.0, top - 0.6), v(hx - 1.2, hy - 1.2, 0.7), inner);
        for i in 0..14 {
            let a = i as f32 * 2.399;
            let rr = 2.0 + (i % 5) as f32 * 1.7;
            r.ell(v(a.cos() * rr * 0.9, a.sin() * rr * 0.45, top + 0.4 + (4 - (i % 5)) as f32 * 0.35), v(2.4, 1.8, 1.2), coin);
        }
        r.dot(v(-4.0, 1.0, top + 2.4), 0xE0303A, 1.2, 2);
        r.dot(v(3.5, -1.0, top + 2.2), 0x3A9AE8, 1.2, 2);
        r.dot(v(0.5, 2.5, top + 2.6), 0x4AE07A, 1.0, 1);
        r.dot(v(6.0, 1.5, top + 1.8), 0xFFF0B0, 1.6, 1);
        // Deckel hinten aufgeklappt: Innenseite zeigt nach vorn
        r.part();
        let (ly, lz) = (-hy - 1.2, top + hy * 0.85);
        r.cube_rot(v(0.0, ly, lz), v(hx, 1.3, hy * 0.95), -0.22, 0.0, wood);
        r.cube_rot(v(0.0, ly + 1.0, lz), v(hx - 1.4, 0.4, hy * 0.8), -0.22, 0.0, wood_d);
        for bx in [-9.8f32, 9.8] {
            r.cube_rot(v(bx, ly - 0.2, lz), v(1.1, 1.6, hy * 0.97), -0.22, 0.0, band);
        }
    } else {
        // gewölbter Deckel (halber liegender Zylinder) mit Bändern
        r.part();
        let mk = r.mark();
        r.clip(top, f32::MAX);
        r.cyl(v(0.0, 0.0, -hx), hy, hy, hx * 2.0, wood);
        for bx in [-9.8f32, 9.8] {
            r.cyl(v(0.0, 0.0, bx - 1.1), hy + 0.35, hy + 0.35, 2.2, band);
        }
        r.noclip();
        r.rotate_since(mk, 1, std::f32::consts::FRAC_PI_2, v(0.0, 0.0, 0.0));
        r.shift_since(mk, v(0.0, 0.0, top));
        // Schloss: Messingplatte mit Schlüsselloch und Überfall
        r.part();
        r.cube(v(0.0, hy + 0.45, top - 1.2), v(2.6, 0.5, 2.8), brass);
        r.cube(v(0.0, hy + 0.9, top + 1.6), v(1.2, 0.5, 1.6), brass);
        r.dot(v(0.0, hy + 1.0, top - 1.6), 0x0E0806, 0.0, 1);
        r.dot(v(0.0, hy + 1.0, top - 2.6), 0x0E0806, 0.0, 1);
        r.dot(v(-1.6, hy + 1.0, top + 0.4), 0xFFF0C0, 0.6, 1);
    }
    let name = if open { "chestOpen" } else { "chest" };
    prop(name, &r, 52, 50, 6).shadow(20.0, 5.0).boxc(18.0, 6.0)
}

// ================================================================= Ringmauer der Glutwacht

/// Ein Segment der Brüstung auf der runden Ringmauer: Mauerkappe mit Zinnen, `len` px lang, im
/// echten Winkel `yaw` gerendert (Bogenmaß, Bildschirm: 0 = waagrecht, im Uhrzeigersinn), damit
/// die Segmente lückenlos dem Kreis folgen. Anker = Segmentmitte.
pub fn ring_wall_seg(name: &str, len: f32, yaw: f32, seed: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let moss = r.mat(mat(0x2E3A28).soft());
    let half = len * 0.5;
    let t = 4.5;
    r.part();
    r.cube(v(0.0, 0.0, 7.0), v(half + 0.4, t, 7.0), m.brick);
    r.cube(v(0.0, 0.0, 14.5), v(half + 0.6, t + 0.6, 1.2), m.trim);
    let n = ((len / 22.0).round() as i32).max(2);
    for k in 0..n {
        let x = -half + (k as f32 + 0.5) * len / n as f32;
        let h = 9.0 - ((seed as i32 + k) % 3) as f32 * 1.3;
        r.cube(v(x, 0.0, 15.5 + h * 0.5), v(5.5, t - 0.6, h * 0.5), m.brick_d);
        r.cube(v(x, 0.0, 15.6 + h), v(6.0, t - 0.2, 0.9), m.trim);
    }
    for i in 0..((len / 8.0) as i32) {
        let x = -half + 2.0 + ((i * 13 + seed as i32 * 7) as f32 % (len - 4.0));
        r.dot(v(x, t + 0.3, 2.0 + ((i * 5) % 9) as f32), if i % 3 == 0 { 0x2A3A26 } else { 0x141216 }, 0.0, 1);
    }
    r.ell(v(-half * 0.6 + (seed % 3) as f32 * half * 0.5, t, 3.0), v(6.0, 1.0, 2.5), moss);
    // Fläche des gedrehten Segments im Bild (Schrägsicht: Grundriss 1:1, Höhe nach oben)
    let (s, c) = yaw.sin_cos();
    let wx = len * c.abs() + 2.0 * t * s.abs();
    let wy = len * s.abs() + 2.0 * t * c.abs();
    let w = (wx + 12.0).ceil() as i32;
    let foot = (wy * 0.5 + 6.0).ceil() as i32;
    let h = (wy + 34.0 + 12.0).ceil() as i32;
    let cv = render_oblique(&r, yaw, w, h, foot);
    PropArt::new(name, cv, w / 2, h - foot).shadow(len * 0.4, 3.0)
}

/// Verbindungspfeiler zwischen zwei Brüstungssegmenten: verdeckt die Stöße (rund um gleich).
pub fn ring_post() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    r.cube(v(0.0, 0.0, 12.0), v(5.6, 5.6, 12.0), m.brick_d);
    r.cube(v(0.0, 0.0, 24.6), v(6.6, 6.6, 1.4), m.trim);
    r.cube(v(0.0, 0.0, 27.5), v(4.2, 4.2, 1.6), m.brick);
    r.dot(v(-2.0, 5.8, 9.0), 0x141216, 0.0, 1);
    prop("ringPost", &r, 26, 52, 10).shadow(7.0, 3.0)
}

// ================================================================= Kneipe „Zur Letzten Flut“ (Prolog)

/// Holz, Messing, Glas und Kerzen für die Möbel der Kneipe
struct TavernMats {
    wood: u16,
    wood_d: u16,
    top: u16,
    brass: u16,
    iron: u16,
    wax: u16,
    flame: u16,
    pewter: u16,
    glass: [u16; 4],
}
fn tavern_mats(r: &mut Rig) -> TavernMats {
    TavernMats {
        wood: r.mat(mat(0x3E2616).pat(Pat::Planks(4.0)).spec(10)),
        wood_d: r.mat(mat(0x26160E).pat(Pat::Grain)),
        top: r.mat(mat(0x5A3820).pat(Pat::Grain).spec(60)),
        brass: r.mat(mat(0xB8893A).spec(230).bias(0.12)),
        iron: r.mat(mat(0x26262C).spec(160)),
        wax: r.mat(mat(0xD8CCB0).spec(50)),
        flame: r.mat(mat(0xFFB04A).glow(1.9).bias(0.45).soft()),
        pewter: r.mat(mat(0x8A8C90).spec(180)),
        glass: [
            r.mat(mat(0x2E5A2A).spec(240).bias(0.1)),
            r.mat(mat(0x6A3A14).spec(240).bias(0.1)),
            r.mat(mat(0x5A1418).spec(240).bias(0.1)),
            r.mat(mat(0x8AA0A0).spec(250).bias(0.2)),
        ],
    }
}
/// Flasche (Glas, Hals, Korken) bei p
fn bottle(r: &mut Rig, m: &TavernMats, p: V3, k: usize, hgt: f32) {
    let g = m.glass[k % 4];
    r.cyl(p, 1.6, 1.6, hgt, g);
    r.cyl(add(p, v(0.0, 0.0, hgt)), 0.7, 0.7, hgt * 0.45, g);
    r.ball(add(p, v(-0.5, 0.5, hgt * 0.55)), 0.5, m.glass[3]);
    r.cyl(add(p, v(0.0, 0.0, hgt * 1.45)), 0.8, 0.8, 0.9, m.wood_d);
}
/// Humpen aus Zinn mit Henkel
fn tankard(r: &mut Rig, m: &TavernMats, p: V3) {
    r.cyl(p, 1.9, 1.9, 3.6, m.pewter);
    r.tube(&[add(p, v(2.0, 0.0, 3.0)), add(p, v(3.2, 0.0, 2.2)), add(p, v(2.0, 0.0, 0.8))], 0.5, 0.5, m.pewter);
    r.dot(add(p, v(-0.6, 0.6, 3.8)), 0xE8D8B0, 0.0, 1);
}
/// Kerze mit Flamme
fn candle(r: &mut Rig, m: &TavernMats, p: V3, hgt: f32) {
    r.cyl(p, 0.9, 0.9, hgt, m.wax);
    r.ball(add(p, v(0.0, 0.0, hgt + 1.0)), 0.9, m.flame);
    r.dot(add(p, v(0.0, 0.0, hgt + 1.6)), 0xFFE0A0, 2.0, 1);
}

/// Langer Tresen: Bretterfront mit Leisten, Messing-Fußstange, Platte mit Humpen, Flaschen und
/// einer Kerze. Fußpunkt = Mitte der Vorderkante.
pub fn tavern_counter() -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    let (hx, hy, hz) = (100.0f32, 11.0f32, 12.0f32);
    r.part();
    r.cube(v(0.0, 0.0, hz), v(hx, hy, hz), m.wood);
    // Sockel und Leisten in der Front
    r.cube(v(0.0, hy - 0.3, 1.2), v(hx + 0.5, 0.9, 1.2), m.wood_d);
    for k in 0..9 {
        let x = -hx + 10.0 + k as f32 * (2.0 * hx - 20.0) / 8.0;
        r.cube(v(x, hy + 0.3, hz), v(1.2, 0.6, hz - 1.0), m.wood_d);
    }
    // Platte mit Überstand
    r.part();
    r.cube(v(0.0, 0.5, hz * 2.0 + 1.0), v(hx + 2.0, hy + 2.0, 1.0), m.top);
    // Messing-Fußstange
    r.tube(&[v(-hx + 2.0, hy + 4.0, 4.0), v(hx - 2.0, hy + 4.0, 4.0)], 0.9, 0.9, m.brass);
    for x in [-hx + 6.0, -30.0, 30.0, hx - 6.0] {
        r.tube(&[v(x, hy + 0.5, 4.0), v(x, hy + 4.0, 4.0)], 0.6, 0.6, m.brass);
    }
    // auf der Platte
    let zt = hz * 2.0 + 2.0;
    for (i, x) in [-78.0f32, -52.0, -20.0, 14.0, 46.0, 80.0].iter().enumerate() {
        if i % 2 == 0 {
            tankard(&mut r, &m, v(*x, 2.0 + (i as f32 * 1.7).sin() * 3.0, zt));
        } else {
            bottle(&mut r, &m, v(*x, -2.0, zt), i, 6.0);
        }
    }
    candle(&mut r, &m, v(-4.0, -4.0, zt), 4.0);
    r.ell(v(64.0, 3.0, zt + 0.4), v(4.0, 2.6, 0.5), m.pewter);
    prop("tvCounter", &r, 214, 72, 14).shadow(96.0, 8.0).boxc(100.0, 16.0).light(-4.0, -4.0, 30.0, 90.0, [1.2, 0.8, 0.4], 0.25)
}

/// Wandregal hinter dem Tresen: drei Bretter voller Flaschen, Humpen, ein Schädel, Kerzen.
pub fn tavern_shelf(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    let (hx, hy) = (30.0f32, 5.0f32);
    r.part();
    // Rückwand und Seiten
    r.cube(v(0.0, -hy + 0.8, 36.0), v(hx, 0.8, 36.0), m.wood_d);
    for sx in [-hx, hx] {
        r.cube(v(sx, 0.0, 36.0), v(1.4, hy, 36.0), m.wood);
    }
    let boards = [2.0f32, 24.0, 46.0, 68.0];
    for z in boards {
        r.cube(v(0.0, 0.0, z), v(hx, hy, 1.0), m.top);
    }
    r.part();
    let mut k = seed as usize * 3;
    for (bi, z) in boards[..3].iter().enumerate() {
        let mut x = -hx + 5.0;
        while x < hx - 4.0 {
            k += 1;
            let kind = (k * 7 + bi * 3 + seed as usize) % 6;
            match kind {
                0 | 1 | 2 => bottle(&mut r, &m, v(x, 0.5, z + 1.0), k, 7.0 + (k % 3) as f32 * 1.6),
                3 => tankard(&mut r, &m, v(x, 1.0, z + 1.0)),
                4 if bi == 1 => {
                    // Schädel (Andenken eines Gastes, der nicht zahlte)
                    let bone = r.mat(mat(0xD8CCB0).spec(40));
                    r.ell(v(x, 0.5, z + 5.0), v(3.2, 3.0, 3.6), bone);
                    r.dot(v(x - 1.2, 3.4, z + 5.4), 0x140C08, 0.0, 1);
                    r.dot(v(x + 1.2, 3.4, z + 5.4), 0x140C08, 0.0, 1);
                    candle(&mut r, &m, v(x, 0.5, z + 8.6), 2.0);
                }
                _ => candle(&mut r, &m, v(x, 1.0, z + 1.0), 3.0 + (k % 2) as f32),
            }
            x += 6.0 + (k % 3) as f32;
        }
    }
    prop(&format!("tvShelf{seed}"), &r, 72, 92, 6).shadow(28.0, 4.0).boxc(28.0, 6.0)
}

/// Barhocker: runder Sitz, drei Beine, Fußring.
pub fn tavern_stool() -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.5;
        r.tube(&[v(a.cos() * 5.0, a.sin() * 3.6, 0.0), v(a.cos() * 2.6, a.sin() * 1.9, 15.0)], 0.8, 0.7, m.wood_d);
    }
    let ring: Vec<V3> = (0..=16).map(|j| {
        let a = j as f32 / 16.0 * TAU;
        v(a.cos() * 3.8, a.sin() * 2.8, 6.0)
    }).collect();
    r.tube(&ring, 0.5, 0.5, m.iron);
    r.cyl(v(0.0, 0.0, 15.0), 5.5, 4.4, 2.2, m.top);
    prop("tvStool", &r, 20, 30, 6).shadow(6.0, 2.5).circle(4.0)
}

/// Stuhl mit Lehne: `back` 0 = Lehne hinten (Blick zum Betrachter), 1 = Lehne vorn, 2 = Lehne links.
pub fn tavern_chair(back: i32) -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    for (lx, ly) in [(-5.0f32, -4.0f32), (5.0, -4.0), (-5.0, 4.0), (5.0, 4.0)] {
        r.cube(v(lx, ly, 6.5), v(0.8, 0.8, 6.5), m.wood_d);
    }
    r.cube(v(0.0, 0.0, 13.6), v(6.4, 5.4, 1.0), m.top);
    let (bx, by, ex, ey) = match back {
        0 => (0.0, -4.6, 6.0, 0.8),
        1 => (0.0, 4.6, 6.0, 0.8),
        _ => (-5.6, 0.0, 0.8, 5.0),
    };
    r.part();
    r.cube(v(bx, by, 22.0), v(ex, ey, 7.5), m.wood);
    r.cube(v(bx, by, 29.6), v(ex + 0.6, ey + 0.4, 1.0), m.wood_d);
    let name = ["tvChairN", "tvChairS", "tvChairW"][back.clamp(0, 2) as usize];
    prop(name, &r, 24, 44, 8).shadow(8.0, 3.0).circle(4.0)
}

/// Runder Tisch auf einem Fuß: Humpen, Flasche, Kerze, Würfel.
pub fn tavern_round_table(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    r.cyl(v(0.0, 0.0, 0.0), 8.0, 6.0, 1.6, m.wood_d);
    r.cyl(v(0.0, 0.0, 1.6), 2.2, 2.2, 18.0, m.wood_d);
    r.part();
    r.cyl(v(0.0, 0.0, 19.6), 16.0, 12.0, 2.2, m.top);
    let zt = 21.9;
    tankard(&mut r, &m, v(-7.0, 2.0, zt));
    tankard(&mut r, &m, v(6.0, -3.0, zt));
    bottle(&mut r, &m, v(1.0, -5.0, zt), seed as usize + 1, 6.0);
    candle(&mut r, &m, v(-1.0, 3.0, zt), 3.0 + seed as f32);
    let bone = r.mat(mat(0xE8DCC0).spec(30));
    r.cube(v(9.0, 4.0, zt + 0.9), v(0.9, 0.9, 0.9), bone);
    r.cube(v(11.0, 2.6, zt + 0.9), v(0.9, 0.9, 0.9), bone);
    prop(&format!("tvTable{seed}"), &r, 40, 48, 10).shadow(15.0, 5.0).circle(12.0).light(-1.0, 3.0, 28.0, 70.0, [1.1, 0.75, 0.4], 0.3)
}

/// Kamin aus Feldstein: Feuer mit Scheiten, Kessel am Haken, Sims mit Kerzen und einem Schädel,
/// Rauchfang bis unter die Decke.
pub fn tavern_hearth() -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    let stone = r.mat(mat(0x4A4652).pat(Pat::Bricks(5.0)).spec(15));
    let soot = r.mat(mat(0x120E0E).soft());
    let ember = r.mat(mat(0xC2341E).glow(1.3).bias(0.15));
    r.part();
    // Wangen, Sturz, Rauchfang
    for sx in [-22.0f32, 22.0] {
        r.cube(v(sx, 0.0, 20.0), v(6.0, 8.0, 20.0), stone);
    }
    r.cube(v(0.0, 0.0, 44.0), v(28.0, 9.0, 4.5), stone);
    r.cube(v(0.0, -2.0, 70.0), v(20.0, 6.0, 22.0), stone);
    // Feueröffnung: Ruß, Herdplatte
    r.cube(v(0.0, -6.0, 20.0), v(16.0, 2.0, 20.0), soot);
    r.cube(v(0.0, 2.0, 1.0), v(17.0, 6.0, 1.0), stone);
    // Scheite und Glut
    r.part();
    r.cube_rot(v(-4.0, 1.0, 4.0), v(9.0, 1.8, 1.8), 0.0, 0.35, m.wood_d);
    r.cube_rot(v(4.0, 0.0, 4.4), v(9.0, 1.8, 1.8), 0.0, -0.4, m.wood_d);
    r.ell(v(0.0, 1.0, 3.6), v(8.0, 3.0, 1.4), ember);
    // Kessel am Eisenhaken
    r.tube(&[v(0.0, -4.0, 38.0), v(0.0, -1.0, 24.0)], 0.5, 0.5, m.iron);
    r.ell(v(0.0, -1.0, 18.0), v(5.0, 4.0, 4.2), m.iron);
    // Sims
    r.cube(v(0.0, 2.0, 49.5), v(30.0, 10.0, 1.0), m.top);
    candle(&mut r, &m, v(-20.0, 4.0, 50.5), 4.0);
    candle(&mut r, &m, v(18.0, 5.0, 50.5), 3.0);
    let bone = r.mat(mat(0xD8CCB0).spec(40));
    r.ell(v(-4.0, 4.0, 54.0), v(3.0, 2.8, 3.4), bone);
    r.dot(v(-5.2, 6.8, 54.4), 0x140C08, 0.0, 1);
    r.dot(v(-2.8, 6.8, 54.4), 0x140C08, 0.0, 1);
    bottle(&mut r, &m, v(8.0, 4.0, 50.5), 2, 6.0);
    prop("tvHearth", &r, 72, 108, 12).shadow(30.0, 6.0).boxc(28.0, 10.0).light(0.0, -2.0, 14.0, 190.0, [1.7, 0.85, 0.36], 0.4)
}

/// Fassgestell an der Wand: drei liegende Rumfässer mit Messinghähnen, darunter Tropfschalen.
pub fn tavern_kegs() -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    let staves = r.mat(mat(0x4A2C16).pat(Pat::Planks(2.2)).spec(15));
    // Gestell
    for sx in [-26.0f32, 26.0] {
        r.cube(v(sx, 0.0, 14.0), v(1.6, 7.0, 14.0), m.wood_d);
    }
    r.cube(v(0.0, 0.0, 12.0), v(27.0, 7.0, 1.0), m.wood_d);
    for (i, (x, z)) in [(-13.0f32, 20.0f32), (13.0, 20.0), (0.0, 34.0)].iter().enumerate() {
        r.part();
        let mk = r.mark();
        r.cyl(v(0.0, 0.0, -9.0), 7.5, 7.5, 18.0, staves);
        for bz in [-6.5f32, 6.5] {
            r.cyl(v(0.0, 0.0, bz - 0.8), 7.9, 7.9, 1.6, m.iron);
        }
        r.rotate_since(mk, 0, std::f32::consts::FRAC_PI_2, v(0.0, 0.0, 0.0));
        r.shift_since(mk, v(*x, 0.0, *z));
        // Hahn vorn
        r.tube(&[v(*x, 9.0, *z - 2.0), v(*x, 11.0, *z - 2.0), v(*x, 11.0, *z - 4.5)], 0.7, 0.6, m.brass);
        r.dot(v(*x - 2.0, 9.4, *z + 3.0), 0xE8C070, 0.0, 1);
        let _ = i;
    }
    prop("tvKegs", &r, 64, 64, 10).shadow(26.0, 5.0).boxc(26.0, 8.0)
}

/// Kronleuchter: Wagenrad aus Eisen an Ketten, mit Kerzen; hängt hoch über dem Boden.
pub fn tavern_chandelier() -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    let z0 = 74.0;
    let ring: Vec<V3> = (0..=20).map(|j| {
        let a = j as f32 / 20.0 * TAU;
        v(a.cos() * 16.0, a.sin() * 9.0, z0)
    }).collect();
    r.tube(&ring, 1.1, 1.1, m.iron);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU + 0.3;
        let p = v(a.cos() * 16.0, a.sin() * 9.0, z0 + 1.0);
        candle(&mut r, &m, p, 3.0);
        if k % 2 == 0 {
            r.tube(&[p, v(0.0, 0.0, z0 + 26.0)], 0.35, 0.35, m.iron);
        }
    }
    r.tube(&[v(0.0, 0.0, z0 + 26.0), v(0.0, 0.0, z0 + 44.0)], 0.5, 0.5, m.iron);
    prop("tvLamp", &r, 40, 130, 4).light(0.0, 0.0, 76.0, 210.0, [1.3, 0.85, 0.45], 0.2).overhead(112)
}

/// Aushangbrett mit Steckbriefen und Zetteln an der Wand.
pub fn tavern_notice() -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    let paper = r.mat(mat(0xC8B890).pat(Pat::Grain).spec(5));
    let paper_d = r.mat(mat(0xA89870).pat(Pat::Grain));
    r.part();
    r.cube(v(0.0, -1.0, 34.0), v(16.0, 1.4, 13.0), m.wood);
    r.cube(v(0.0, 0.0, 47.4), v(17.0, 2.0, 1.0), m.wood_d);
    r.part();
    r.quad(v(-13.0, 0.6, 44.0), v(-3.0, 0.6, 44.0), v(-3.0, 0.6, 30.0), v(-13.0, 0.6, 30.0), paper);
    r.quad(v(-1.0, 0.6, 43.0), v(7.0, 0.6, 43.0), v(7.0, 0.6, 33.0), v(-1.0, 0.6, 33.0), paper_d);
    r.quad(v(8.0, 0.6, 45.0), v(14.0, 0.6, 45.0), v(14.0, 0.6, 36.0), v(8.0, 0.6, 36.0), paper);
    r.quad(v(2.0, 0.6, 31.0), v(12.0, 0.6, 31.0), v(12.0, 0.6, 24.0), v(2.0, 0.6, 24.0), paper_d);
    // Steckbrief: Kopf, Schrift
    r.dot(v(-8.0, 0.9, 39.0), 0x2A1C14, 0.0, 2);
    for k in 0..3 {
        r.dot(v(-11.0 + k as f32 * 3.0, 0.9, 33.0), 0x3A2A1E, 0.0, 1);
    }
    for (x, z) in [(-8.0f32, 44.0f32), (3.0, 43.0), (11.0, 45.0), (7.0, 31.0)] {
        r.dot(v(x, 1.0, z - 0.6), 0x8A8C90, 0.0, 1);
    }
    prop("tvNotice", &r, 40, 56, 4).boxc(16.0, 4.0)
}

/// Teppich vor dem Kamin (flach; Fußpunkt an der Hinterkante, damit Figuren darauf darüber
/// gezeichnet werden).
pub fn tavern_rug() -> PropArt {
    let mut r = Rig::new();
    let cloth = r.mat(mat(0x5A1A18).pat(Pat::Stripes(5.0)).soft());
    let edge = r.mat(mat(0xA8803A).soft());
    r.quad(v(-34.0, 0.0, 0.4), v(34.0, 0.0, 0.4), v(34.0, 30.0, 0.4), v(-34.0, 30.0, 0.4), cloth);
    r.quad(v(-34.0, 0.0, 0.5), v(34.0, 0.0, 0.5), v(34.0, 2.0, 0.5), v(-34.0, 2.0, 0.5), edge);
    r.quad(v(-34.0, 28.0, 0.5), v(34.0, 28.0, 0.5), v(34.0, 30.0, 0.5), v(-34.0, 30.0, 0.5), edge);
    for k in 0..12 {
        let x = -32.0 + k as f32 * 5.8;
        r.dot(v(x, 31.0, 0.6), 0xA8803A, 0.0, 1);
        r.dot(v(x + 2.0, -1.0, 0.6), 0xA8803A, 0.0, 1);
    }
    prop("tvRug", &r, 72, 40, 36)
}

/// Tragpfosten aus dunklem Holz mit Kopfband und einer Laterne am Haken.
pub fn tavern_post() -> PropArt {
    let mut r = Rig::new();
    let m = tavern_mats(&mut r);
    r.part();
    r.cube(v(0.0, 0.0, 50.0), v(4.0, 4.0, 50.0), m.wood);
    r.cube(v(0.0, 0.0, 1.5), v(5.5, 5.5, 1.5), m.wood_d);
    r.cube_rot(v(-6.0, 0.0, 92.0), v(7.0, 1.6, 1.6), 0.0, 0.0, m.wood_d);
    // Laterne
    r.tube(&[v(3.0, 0.0, 62.0), v(8.0, 0.0, 62.0), v(8.0, 0.0, 58.0)], 0.5, 0.5, m.iron);
    r.cube(v(8.0, 0.0, 53.0), v(2.4, 2.4, 3.6), m.iron);
    r.cube(v(8.0, 0.4, 53.0), v(1.8, 2.2, 2.8), m.flame);
    prop("tvPost", &r, 28, 112, 6).shadow(5.0, 2.0).circle(4.0).light(8.0, 0.0, 53.0, 120.0, [1.3, 0.8, 0.4], 0.25)
}
