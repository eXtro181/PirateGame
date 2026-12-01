//! La Isla Alegre und La Isla Oscura (Startgebiet nach der Karte des Nutzers, 30.11.): Stadtmauer
//! in vier Richtungen (nahtlos gereiht), Haupttor mit zwei Türmen, Flussbögen mit Wassergitter,
//! der rot-weiße Leuchtturm von Alegre, der dunkle Leuchtturm von Oscura, Hütten mit roten
//! Ziegeldächern, kleine Segelboote und die Bohlen der Brücke und der runden Plattform über dem
//! Schlund (flach; die Brücke liegt genau schräg von Südwest nach Nordost).

use crate::canvas as sw_canvas;
use crate::props::PropArt;
use crate::rig::*;
use std::f32::consts::{FRAC_PI_4, TAU};

/// Mauerstücke West–Ost bzw. schräg und Nord–Süd (Länge), Dicke und Höhe der Mauer (px; die Welt
/// reiht die Stücke mit denselben Werten)
pub const WALL_LEN_H: f32 = 64.0;
pub const WALL_LEN_S: f32 = 32.0;
pub const WALL_THICK: f32 = 20.0;
pub const WALL_H: f32 = 54.0;
/// lichte Weite des Haupttors, Länge eines Flussbogens (px)
pub const GATE_W: f32 = 100.0;
pub const ARCH_LEN: f32 = 128.0;
/// Breite der Brücke über dem Schlund, Länge eines Bohlenstücks, Radius der Plattform (px)
pub const DECK_W: f32 = 80.0;
pub const DECK_STEP: f32 = 32.0;
pub const PLAT_R: f32 = 190.0;

struct M {
    stone: u16,
    stone_d: u16,
    cap: u16,
    vine: u16,
    wood: u16,
    plank: u16,
    plank2: u16,
    iron: u16,
    glass: u16,
    glass_d: u16,
    soot: u16,
    cloth: u16,
    tile: u16,
}

fn mats(r: &mut Rig) -> M {
    M {
        stone: r.mat(mat(0x6A6256).pat(Pat::Bricks(7.0)).spec(12)),
        stone_d: r.mat(mat(0x48423A).pat(Pat::Bricks(6.0))),
        cap: r.mat(mat(0x7A7264).pat(Pat::Grain).spec(18)),
        vine: r.mat(mat(0x2E4424).pat(Pat::Spots(2.0))),
        wood: r.mat(mat(0x3E2A1A).pat(Pat::Grain)),
        plank: r.mat(mat(0x5A4430).pat(Pat::Grain).spec(15)),
        plank2: r.mat(mat(0x4C3826).pat(Pat::Grain).spec(15)),
        iron: r.mat(mat(0x26262C).spec(170)),
        glass: r.mat(mat(0xF0B860).glow(1.4).bias(0.35).soft()),
        glass_d: r.mat(mat(0x1E242C).spec(120)),
        soot: r.mat(mat(0x141010).soft()),
        cloth: r.mat(mat(0x8A2420).pat(Pat::Stripes(6.0))),
        tile: r.mat(mat(0x8A3424).pat(Pat::Scales(4.0)).spec(30)),
    }
}

/// Feinpixel je Weltpixel beim HD-Rendern (4 Abtastpunkte je Texel im Atlas)
const SS: i32 = 4;

/// HD-Bild eines Rigs (Gierwinkel `yaw`): fein gerendert, auf 2 Texel je Weltpixel verkleinert;
/// `contour` = dünne Kontur (nahtlos gereihte Stücke ohne)
fn hd_render(r: &Rig, yaw: f32, w: i32, h: i32, foot: i32, contour: f32) -> sw_canvas::Canvas {
    hd_render_ss(r, yaw, w, h, foot, contour, SS)
}
fn hd_render_ss(r: &Rig, yaw: f32, w: i32, h: i32, foot: i32, contour: f32, ss: i32) -> sw_canvas::Canvas {
    // Comic/Tusche (1.12.): flache Stufen, Tuschkontur außen (gereihte Stücke ohne)
    let c = render_oblique_hd_style(r, yaw, w, h, foot, ss, true);
    if contour > 0.0 {
        crate::hd::finish_ink(&c, ss / crate::hd::K)
    } else {
        crate::hd::finish(&c, ss / crate::hd::K, 0.0)
    }
}

/// Requisite in HD; Anker in Texeln (2 je Weltpixel)
fn prop(name: &str, r: &Rig, w: i32, h: i32, foot: i32) -> PropArt {
    let tiled = name.starts_with("townWall") || name.starts_with("deck");
    let c = hd_render(r, 0.0, w, h, foot, if tiled { 0.0 } else { 0.6 });
    let k = crate::hd::K;
    PropArt::new(name, c, w / 2 * k, (h - foot) * k).hd(k)
}

/// Laterne an einem Haken: Bügel, Gehäuse, Flamme
fn lantern(r: &mut Rig, m: &M, p: V3) {
    r.tube(&[add(p, v(0.0, 0.0, 6.0)), p], 0.4, 0.4, m.iron);
    r.cube(add(p, v(0.0, 0.0, -3.0)), v(2.4, 2.4, 3.2), m.iron);
    r.ell(add(p, v(0.0, 0.6, -3.0)), v(1.9, 1.9, 2.6), m.glass);
}

/// Pseudozufall 0..1 aus zwei Zahlen (für Moos, Ranken, Risse)
fn hz(i: i32, s: i32) -> f32 {
    crate::noise::h01(i, s, 29)
}

/// Mauer West–Ost der Länge `len` (Mitte im Ursprung): Sockel, Mauerkörper, Abdeckplatte, Zinnen
/// beidseits im 16-px-Raster (so schließen Stücke nahtlos an), Moos am Fuß, Ranken
fn wall_body(r: &mut Rig, m: &M, len: f32, seed: i32) {
    let (hl, ht) = (len * 0.5, WALL_THICK * 0.5);
    r.part();
    r.cube(v(0.0, 0.0, 4.0), v(hl + 0.5, ht + 2.5, 4.0), m.stone_d);
    r.cube(v(0.0, 0.0, WALL_H * 0.5), v(hl + 0.5, ht, WALL_H * 0.5), m.stone);
    r.cube(v(0.0, 0.0, WALL_H + 1.5), v(hl + 0.5, ht + 1.2, 1.5), m.cap);
    let n = (len / 16.0).round() as i32;
    for k in 0..n {
        let x = -hl + 8.0 + k as f32 * 16.0;
        for sy in [-1.0f32, 1.0] {
            r.cube(v(x, sy * (ht - 2.2), WALL_H + 7.0), v(4.6, 2.2, 4.0), m.cap);
        }
    }
    for i in 0..(len as i32 / 3) {
        let (fx, fz) = (hz(i, seed), hz(i, seed + 7));
        for sy in [-1.0f32, 1.0] {
            r.dot(v(-hl + len * fx, sy * (ht + 0.6), 3.0 + 18.0 * fz * fz), if i % 3 == 0 { 0x46542E } else { 0x2C3822 }, 0.0, 1);
        }
    }
    // eine Ranke je Stück, mal auf der einen, mal auf der anderen Seite
    let x = -hl + len * (0.2 + 0.6 * hz(seed, 3));
    let sy = if seed % 2 == 0 { 1.0 } else { -1.0 };
    let y = sy * (ht + 0.8);
    r.curve(&[v(x, y, 1.0), v(x + 3.0, y, 14.0), v(x - 2.0, y, 28.0), v(x + 2.0, y, 40.0)], 1.1, 0.6, m.vine);
}

/// Stück der Stadtmauer: k = 0 West–Ost (64 px), 1 schräg „\“ (45°), 2 Nord–Süd, 3 schräg „/“
/// (je 32 px). Fußpunkt = Südkante der Mittellinie + halbe Dicke (Sortierung vor der Mauer).
pub fn town_wall(k: u32) -> PropArt {
    let len = if k == 0 { WALL_LEN_H } else { WALL_LEN_S };
    let mut r = Rig::new();
    let m = mats(&mut r);
    wall_body(&mut r, &m, len, k as i32 * 5 + 1);
    if k > 0 {
        r.rotate(2, k as f32 * FRAC_PI_4, v(0.0, 0.0, 0.0));
    }
    r.shift(v(0.0, -WALL_THICK * 0.5, 0.0));
    let (w, h, foot) = if k == 0 { (84, 104, 8) } else { (64, 126, 18) };
    prop(&format!("townWall{k}"), &r, w, h, foot)
}

/// Haupttor der Stadtmauer (in der Südmauer): zwei Türme mit roten Zeltdächern, Schießscharten und
/// Laternen, dazwischen der Torbogen mit Zinnen und dem Banner von Stillwasser. Das Fallgitter
/// (`galgentor`) steht eigens in der 100 px weiten Lücke. Fußpunkt = Mitte der Turmvorderkante.
pub fn town_gate() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let g = GATE_W * 0.5;
    let (tw, td, th) = (22.0, 20.0, 110.0);
    for sx in [-1.0f32, 1.0] {
        r.part();
        let x = sx * (g + tw);
        r.cube(v(x, 0.0, 5.0), v(tw + 2.0, td + 2.0, 5.0), m.stone_d);
        r.cube(v(x, 0.0, th * 0.5), v(tw, td, th * 0.5), m.stone);
        r.cube(v(x, 0.0, th + 2.0), v(tw + 2.0, td + 2.0, 2.0), m.cap);
        for z in [44.0f32, 78.0] {
            r.cube(v(x, td + 0.5, z), v(1.6, 0.6, 6.0), m.soot);
        }
        // Zeltdach mit roten Ziegeln
        let (z0, z1) = (th + 4.0, th + 42.0);
        let (a, b) = (tw + 5.0, td + 5.0);
        let c = [v(x - a, -b, z0), v(x + a, -b, z0), v(x + a, b, z0), v(x - a, b, z0)];
        let top = v(x, 0.0, z1);
        for i in 0..4 {
            r.tri(c[i], c[(i + 1) % 4], top, m.tile);
        }
        r.spike(top, add(top, v(0.0, 0.0, 10.0)), 1.2, m.iron);
        lantern(&mut r, &m, v(x - sx * (tw - 7.0), td + 3.0, 62.0));
        for i in 0..14 {
            r.dot(v(x - tw + 2.0 * tw * hz(i, 31), td + 0.6, 3.0 + 22.0 * hz(i, 37).powi(2)), if i % 3 == 0 { 0x46542E } else { 0x2C3822 }, 0.0, 1);
        }
    }
    // Torbogen: Sturz mit Zinnen, gestufte Wölbung
    r.part();
    let ht = WALL_THICK * 0.5 + 2.0;
    r.cube(v(0.0, 0.0, 88.0), v(g + 2.0, ht, 10.0), m.stone);
    for sx in [-1.0f32, 1.0] {
        r.cube(v(sx * (g - 5.0), 0.0, 75.0), v(5.0, ht - 1.0, 4.0), m.stone);
        r.cube(v(sx * (g - 1.5), 0.0, 66.0), v(1.6, ht - 1.0, 6.0), m.stone);
    }
    for k in 0..6 {
        let x = -g + 8.5 + k as f32 * 16.6;
        for sy in [-1.0f32, 1.0] {
            r.cube(v(x, sy * (ht - 2.4), 102.0), v(4.6, 2.4, 4.0), m.cap);
        }
    }
    // Banner von Stillwasser: rot mit goldener Muschel
    r.cube(v(0.0, ht + 1.2, 84.0), v(10.0, 0.8, 13.0), m.cloth);
    r.dot(v(0.0, ht + 2.4, 87.0), 0xD8B060, 0.3, 3);
    r.shift(v(0.0, -(td + 2.0), 0.0));
    prop("townGate", &r, 240, 228, 10).shadow(110.0, 14.0)
}

/// Flussbogen in der Stadtmauer: zwei kräftige Pfeiler, darüber der Sturz mit Zinnen, im Bogen ein
/// eisernes Wassergitter bis unter die Wasserlinie. k = 0 West–Ost (Nordmauer), 1 schräg „\“
/// (Südwestmauer). Länge `ARCH_LEN`, Fußpunkt wie bei den Mauerstücken.
pub fn river_arch(k: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let (hl, ht, o) = (ARCH_LEN * 0.5, WALL_THICK * 0.5, 40.0);
    r.part();
    for sx in [-1.0f32, 1.0] {
        let (xc, hx) = (sx * (o + hl) * 0.5, (hl - o) * 0.5 + 0.5);
        r.cube(v(xc, 0.0, 5.0), v(hx + 2.0, ht + 5.0, 5.0), m.stone_d);
        r.cube(v(xc, 0.0, (WALL_H + 10.0) * 0.5), v(hx, ht + 3.0, (WALL_H + 10.0) * 0.5), m.stone);
        r.cube(v(xc, 0.0, WALL_H + 11.5), v(hx + 1.0, ht + 4.0, 1.5), m.cap);
        for sy in [-1.0f32, 1.0] {
            r.cube(v(xc, sy * (ht + 1.0), WALL_H + 17.0), v(hx - 2.0, 2.2, 4.0), m.cap);
        }
    }
    // Sturz und Wölbung
    r.cube(v(0.0, 0.0, WALL_H - 4.0), v(o + 0.5, ht, 10.0), m.stone);
    r.cube(v(0.0, 0.0, WALL_H + 7.5), v(o + 0.5, ht + 1.0, 1.5), m.cap);
    for (dx, z, hz_) in [(o - 4.0, WALL_H - 18.0, 4.0), (o - 1.5, WALL_H - 26.0, 4.0)] {
        for sx in [-1.0f32, 1.0] {
            r.cube(v(sx * dx, 0.0, z), v(if dx > o - 2.0 { 1.6 } else { 4.0 }, ht - 1.0, hz_), m.stone);
        }
    }
    let n = (2.0 * o / 16.0).round() as i32;
    for k2 in 0..n {
        let x = -o + 8.0 + k2 as f32 * 16.0;
        for sy in [-1.0f32, 1.0] {
            r.cube(v(x, sy * (ht - 2.2), WALL_H + 13.0), v(4.6, 2.2, 4.0), m.cap);
        }
    }
    // Wassergitter
    r.part();
    let mut x = -o + 5.0;
    while x < o - 3.0 {
        r.cube(v(x, 0.0, (WALL_H - 30.0 - 8.0) * 0.5), v(1.2, 1.2, (WALL_H - 30.0 + 8.0) * 0.5), m.iron);
        x += 8.5;
    }
    for z in [4.0f32, 16.0] {
        r.cube(v(0.0, 1.0, z), v(o - 2.0, 1.0, 1.4), m.iron);
    }
    for i in 0..10 {
        r.dot(v(-o + 2.0 * o * hz(i, 41), 1.8, 1.0 + 6.0 * hz(i, 43)), if i % 2 == 0 { 0x5A3A22 } else { 0x2E3A26 }, 0.0, 1);
    }
    if k > 0 {
        r.rotate(2, FRAC_PI_4, v(0.0, 0.0, 0.0));
    }
    r.shift(v(0.0, -WALL_THICK * 0.5, 0.0));
    let (w, h, foot) = if k == 0 { (160, 120, 12) } else { (150, 212, 58) };
    prop(&format!("riverArch{k}"), &r, w, h, foot)
}

/// Turm aus geschichteten Zylindern von Radius `r0` (unten) nach `r1` (oben), `n` Ringe
fn tower(r: &mut Rig, z0: f32, z1: f32, r0: f32, r1: f32, n: usize, mat_of: impl Fn(usize) -> u16) {
    for k in 0..n {
        let (za, zb) = (z0 + (z1 - z0) * k as f32 / n as f32, z0 + (z1 - z0) * (k + 1) as f32 / n as f32);
        let ra = r0 + (r1 - r0) * (k as f32 + 0.5) / n as f32;
        r.cyl(v(0.0, 0.0, za), ra, ra, zb - za + 0.3, mat_of(k));
    }
}

/// Der rot-weiß geringelte Leuchtturm von La Isla Alegre auf der Ostspitze: Bruchsteinsockel mit
/// Tür, verjüngter Turm in acht Ringen, Fenster, Galerie mit Geländer, verglaster Laternenraum
/// (hell), rote Kegelhaube mit Wetterfahne. Fußpunkt = Mitte des Sockels.
pub fn lighthouse_rw() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let white = r.mat(mat(0xB8B2A4).pat(Pat::Bricks(8.0)).spec(20));
    let red = r.mat(mat(0x9A2A22).pat(Pat::Bricks(8.0)).spec(20));
    let lamp = r.mat(mat(0xFFE6A8).glow(2.6).bias(0.5).soft());
    r.part();
    r.cyl(v(0.0, 0.0, 0.0), 34.0, 34.0, 16.0, m.stone_d);
    r.cyl(v(0.0, 0.0, 16.0), 36.0, 36.0, 3.0, m.cap);
    r.cube(v(0.0, 34.0, 9.0), v(8.0, 1.2, 9.0), m.soot);
    r.cube(v(0.0, 34.6, 8.5), v(6.5, 1.0, 8.5), m.plank);
    let (z0, z1, r0, r1) = (19.0, 214.0, 26.0, 17.0);
    r.part();
    tower(&mut r, z0, z1, r0, r1, 8, |k| if k % 2 == 0 { white } else { red });
    for z in [62.0f32, 112.0, 162.0] {
        let rad = r0 + (r1 - r0) * (z - z0) / (z1 - z0);
        r.cube(v(0.0, rad - 0.5, z), v(3.0, 1.0, 5.5), m.glass_d);
        r.cube(v(0.0, rad, z - 6.5), v(4.0, 1.2, 1.0), m.cap);
    }
    // Galerie mit Geländer, Laternenraum, Haube
    r.part();
    r.cyl(v(0.0, 0.0, z1), r1 + 8.0, r1 + 8.0, 3.0, m.iron);
    for k in 0..20 {
        let a = k as f32 * TAU / 20.0;
        r.cube(v(a.cos() * (r1 + 7.0), a.sin() * (r1 + 7.0), z1 + 7.0), v(0.6, 0.6, 4.0), m.iron);
    }
    let ring: Vec<V3> = (0..=24).map(|k| {
        let a = k as f32 * TAU / 24.0;
        v(a.cos() * (r1 + 7.0), a.sin() * (r1 + 7.0), z1 + 11.0)
    }).collect();
    r.tube(&ring, 0.7, 0.7, m.iron);
    r.cyl(v(0.0, 0.0, z1 + 3.0), r1 - 5.0, r1 - 5.0, 22.0, lamp);
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0 + 0.3;
        r.cube(v(a.cos() * (r1 - 5.0), a.sin() * (r1 - 5.0), z1 + 14.0), v(0.9, 0.9, 11.0), m.iron);
    }
    r.cyl(v(0.0, 0.0, z1 + 25.0), r1 - 2.0, r1 - 2.0, 3.0, red);
    r.spike(v(0.0, 0.0, z1 + 28.0), v(0.0, 0.0, z1 + 50.0), r1 - 4.0, red);
    r.spike(v(0.0, 0.0, z1 + 48.0), v(0.0, 0.0, z1 + 62.0), 1.0, m.iron);
    r.cube(v(3.0, 0.0, z1 + 58.0), v(4.0, 0.4, 1.6), m.iron);
    for i in 0..30 {
        r.dot(v(-24.0 + 48.0 * hz(i, 51), 26.0 + 2.0 * hz(i, 52), 20.0 + 20.0 * hz(i, 53).powi(2)), if i % 3 == 0 { 0x46542E } else { 0x3A3428 }, 0.0, 1);
    }
    prop("lighthouseRW", &r, 120, 340, 42)
        .shadow(36.0, 12.0)
        .circle(30.0)
        .light(0.0, 0.0, z1 + 16.0, 900.0, [2.2, 1.7, 1.0], 0.05)
        .overhead(250)
}

/// Der dunkle Leuchtturm von La Isla Oscura auf der Nordwestspitze: Felssockel, verjüngter Turm
/// aus schwarzem Basalt mit Rissen und Guano, die Galerie zur Hälfte weggebrochen, im Laternenraum
/// ein kaltes, grünliches Glimmen. Fußpunkt = Mitte des Sockels.
pub fn lighthouse_dark() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let bas = r.mat(mat(0x2E2C34).pat(Pat::Bricks(7.0)).spec(10));
    let bas2 = r.mat(mat(0x26242C).pat(Pat::Bricks(6.0)));
    let rock = r.mat(mat(0x302E34).pat(Pat::Spots(4.0)).spec(8));
    let cold = r.mat(mat(0x8AD8C0).glow(1.2).bias(0.3).soft());
    r.part();
    for (x, y, rx, ry, rz) in [(-18.0f32, 10.0f32, 20.0f32, 14.0f32, 12.0f32), (16.0, 14.0, 18.0, 12.0, 10.0), (0.0, -14.0, 24.0, 14.0, 13.0), (24.0, -6.0, 12.0, 10.0, 8.0)] {
        r.ell(v(x, y, 2.0), v(rx, ry, rz), rock);
    }
    r.cyl(v(0.0, 0.0, 6.0), 31.0, 31.0, 10.0, bas2);
    let (z0, z1, r0, r1) = (16.0, 196.0, 28.0, 19.0);
    r.part();
    tower(&mut r, z0, z1, r0, r1, 6, |k| if k % 2 == 0 { bas } else { bas2 });
    r.cube(v(0.0, r0 - 0.4, 30.0), v(7.0, 1.2, 12.0), m.soot);
    for z in [80.0f32, 140.0] {
        let rad = r0 + (r1 - r0) * (z - z0) / (z1 - z0);
        r.cube(v(-4.0, rad - 0.5, z), v(2.6, 1.0, 5.0), m.soot);
    }
    // Risse, Guano, Flechten
    for i in 0..70 {
        let z = z0 + (z1 - z0) * hz(i, 61);
        let rad = r0 + (r1 - r0) * (z - z0) / (z1 - z0);
        let a = 0.6 + 1.9 * hz(i, 62);
        let col = match i % 5 {
            0 | 1 => 0x0C0A0E,
            2 => 0xA8A498,
            3 => 0x4A5640,
            _ => 0x1A181E,
        };
        r.dot(v(a.cos() * (rad + 0.3), a.sin() * (rad + 0.3), z), col, 0.0, 1);
    }
    // Galerie (zur Hälfte weggebrochen), Laternenraum, Haube mit Loch
    r.part();
    r.cyl(v(0.0, 0.0, z1), r1 + 7.0, r1 + 7.0, 3.0, m.iron);
    for k in 0..18 {
        if (5..11).contains(&k) {
            continue;
        }
        let a = k as f32 * TAU / 18.0;
        r.cube(v(a.cos() * (r1 + 6.0), a.sin() * (r1 + 6.0), z1 + 7.0), v(0.6, 0.6, 4.0 - (k % 3) as f32), m.iron);
    }
    r.cyl(v(0.0, 0.0, z1 + 3.0), r1 - 5.0, r1 - 5.0, 20.0, cold);
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0 + 0.2;
        r.cube(v(a.cos() * (r1 - 5.0), a.sin() * (r1 - 5.0), z1 + 13.0), v(1.0, 1.0, 10.0), bas);
    }
    r.cyl(v(0.0, 0.0, z1 + 23.0), r1 - 2.0, r1 - 2.0, 3.0, bas2);
    r.spike(v(0.0, 0.0, z1 + 26.0), v(1.0, 0.0, z1 + 44.0), r1 - 4.0, bas2);
    r.ell(v(5.0, 6.0, z1 + 31.0), v(5.0, 3.0, 4.0), m.soot);
    prop("lighthouseDark", &r, 120, 300, 42)
        .shadow(36.0, 12.0)
        .circle(30.0)
        .light(0.0, 0.0, z1 + 14.0, 380.0, [0.45, 0.95, 0.85], 0.25)
        .overhead(230)
}

/// Hütte mit rotem Ziegeldach (vier Varianten): Bruchsteinsockel, getünchte Wände mit Eckbalken,
/// Tür, Fenster (manche erleuchtet), Satteldach West–Ost mit Überstand und Firstziegeln,
/// Schornstein links (dort steigt der Rauch auf). Fußpunkt = Mitte der Vorderwand.
pub fn cottage(vv: u32) -> PropArt {
    let i = vv as usize % 4;
    let (hx, hy, wh, rh) = [(44.0f32, 30.0f32, 38.0f32, 30.0f32), (52.0, 32.0, 42.0, 34.0), (38.0, 28.0, 36.0, 28.0), (48.0, 34.0, 40.0, 32.0)][i];
    let mut r = Rig::new();
    let m = mats(&mut r);
    let wall = r.mat(mat([0x9A8E78, 0x8A7A62, 0x7E766A, 0xA09078][i]).pat(Pat::Bricks(9.0)).spec(8));
    let roof = r.mat(mat([0x8A2E22, 0x6E3424, 0x7A2A1E, 0x94442A][i]).pat(Pat::Scales(4.0)).spec(30));
    let ridge = r.mat(mat([0x5A1E16, 0x4A2218, 0x521C14, 0x62301E][i]).spec(30));
    r.part();
    r.cube(v(0.0, 0.0, 3.0), v(hx + 2.0, hy + 2.0, 3.0), m.stone_d);
    r.cube(v(0.0, 0.0, wh * 0.5), v(hx, hy, wh * 0.5), wall);
    for sx in [-1.0f32, 1.0] {
        r.cube(v(sx * (hx - 1.5), hy + 0.3, wh * 0.5), v(1.8, 0.8, wh * 0.5), m.wood);
    }
    r.cube(v(0.0, hy + 0.3, wh - 1.5), v(hx, 0.8, 1.6), m.wood);
    let dx = [-14.0f32, 10.0, 0.0, -18.0][i];
    r.cube(v(dx, hy + 0.6, 13.5), v(7.5, 0.8, 13.5), m.soot);
    r.cube(v(dx, hy + 1.0, 12.5), v(6.0, 0.8, 12.5), m.plank);
    r.dot(v(dx + 4.0, hy + 1.8, 11.0), 0xC9A04A, 0.0, 1);
    for (k, wx) in [dx + 24.0, dx - 24.0].into_iter().enumerate() {
        if wx.abs() > hx - 9.0 {
            continue;
        }
        let lit = (k + i) % 2 == 0;
        r.cube(v(wx, hy + 0.6, 24.0), v(5.2, 0.8, 5.8), m.soot);
        r.cube(v(wx, hy + 0.9, 24.0), v(3.8, 0.8, 4.4), if lit { m.glass } else { m.glass_d });
        r.cube(v(wx, hy + 1.4, 17.5), v(6.4, 1.8, 1.0), m.wood);
        // Blumenkasten unter dem Fenster
        for f in 0..4 {
            r.dot(v(wx - 4.5 + f as f32 * 3.0, hy + 3.0, 19.5), [0xB83A2E, 0xD8B040, 0xB83A2E, 0x8A3A8A][(f + i) % 4], 0.0, 1);
        }
    }
    // Satteldach
    let (o, z0, z1) = (6.0, wh - 1.0, wh + rh);
    r.part();
    r.quad(v(-hx - o, hy + o, z0 - 3.0), v(hx + o, hy + o, z0 - 3.0), v(hx + o, 0.0, z1), v(-hx - o, 0.0, z1), roof);
    r.quad(v(-hx - o, -hy - o, z0 - 3.0), v(-hx - o, 0.0, z1), v(hx + o, 0.0, z1), v(hx + o, -hy - o, z0 - 3.0), roof);
    r.tube(&[v(-hx - o, 0.0, z1 + 0.5), v(hx + o, 0.0, z1 + 0.5)], 1.8, 1.8, ridge);
    for sx in [-1.0f32, 1.0] {
        r.tube(&[v(sx * (hx + o), hy + o, z0 - 3.0), v(sx * (hx + o), 0.0, z1)], 1.0, 1.0, m.wood);
    }
    // Schornstein links (wie der Rauch in der Welt)
    let cx = -hx * 0.45;
    r.cube(v(cx, -hy * 0.3, z1 - 2.0), v(5.0, 5.0, 14.0), m.stone);
    r.cube(v(cx, -hy * 0.3, z1 + 12.5), v(6.2, 6.2, 1.5), m.cap);
    r.cube(v(cx, -hy * 0.3, z1 + 14.2), v(3.6, 3.6, 0.4), m.soot);
    // Fass an der Ecke
    r.cyl(v(hx - 4.0, hy + 8.0, 0.0), 5.0, 5.0, 11.0, m.plank2);
    r.cyl(v(hx - 4.0, hy + 8.0, 3.0), 5.4, 5.4, 1.2, m.iron);
    r.cyl(v(hx - 4.0, hy + 8.0, 8.0), 5.4, 5.4, 1.2, m.iron);
    r.shift(v(0.0, -hy - 2.0, 0.0));
    let (w, h) = ((2.0 * (hx + o) + 24.0) as i32, (2.0 * hy + z1 + 40.0) as i32 + 12);
    prop(&format!("cottage{vv}"), &r, w, h, 14)
        .shadow(hx + 4.0, 10.0)
        .boxc(hx - 2.0, 2.0 * hy)
        .overhead(h - 14 - wh as i32 + 4)
        .light(0.0, -10.0, 20.0, 90.0, [1.6, 1.0, 0.45], 0.1)
}

/// Kleines Fischerboot am Steg (zwei Varianten: Segel aufgetucht bzw. gesetzt), Bug nach Osten:
/// hoher Plankenrumpf mit Bordwand und Steven, Duchten, Mast, Baum, Tauwerk; Variante 1 mit
/// rostrotem Gaffelsegel. Fußpunkt = Mitte auf der Wasserlinie.
pub fn sailboat(vv: u32) -> PropArt {
    let i = vv as usize % 2;
    let mut r = Rig::new();
    let m = mats(&mut r);
    let hull = r.mat(mat([0x3A2A1C, 0x2E3438][i]).pat(Pat::Planks(3.0)).spec(25));
    let band = r.mat(mat([0x8A6A3A, 0x7A2A22][i]).spec(30));
    let sail = r.mat(mat([0xA89E86, 0x8A4A30][i]).pat(Pat::Stripes(9.0)).bias(0.05));
    let rope = r.mat(mat(0x8A7650).pat(Pat::Stripes(3.0)));
    r.part();
    r.clip(-6.0, 12.0);
    r.ell(v(0.0, 0.0, 1.0), v(36.0, 12.0, 14.0), hull);
    r.noclip();
    // Bordwand oben mit Farbband, Deck, Duchten, Steven
    let gun: Vec<V3> = (0..=24).map(|k| {
        let a = k as f32 * TAU / 24.0;
        v(a.cos() * 34.5, a.sin() * 11.0, 11.6)
    }).collect();
    r.tube(&gun, 1.4, 1.4, band);
    r.ell(v(0.0, 0.0, 10.0), v(33.0, 10.0, 0.8), m.plank2);
    for x in [-16.0f32, 0.0, 14.0] {
        r.cube(v(x, 0.0, 11.0), v(2.0, 9.5, 0.7), m.plank);
    }
    r.tube(&[v(33.0, 0.0, 6.0), v(38.0, 0.0, 16.0)], 1.6, 1.0, m.wood);
    r.cube(v(-35.0, 0.0, 9.0), v(1.6, 3.0, 6.0), m.wood);
    // Mast, Baum, Segel
    r.part();
    r.tube(&[v(8.0, 0.0, 10.0), v(8.0, 0.0, 84.0)], 1.4, 1.0, m.wood);
    r.tube(&[v(8.0, 0.0, 20.0), v(-28.0, 0.0, 18.0)], 0.9, 0.9, m.wood);
    if i == 0 {
        // aufgetucht: Tuchrolle auf dem Baum, Zeisinge
        r.tube(&[v(6.0, 0.0, 22.5), v(-26.0, 0.0, 20.5)], 2.6, 2.0, sail);
        for x in [-20.0f32, -10.0, 0.0] {
            r.cube(v(x, 0.0, 22.0), v(0.6, 2.9, 2.9), rope);
        }
    } else {
        // Gaffelsegel zwischen Baum und Gaffel
        r.tube(&[v(8.0, 0.0, 70.0), v(-20.0, 0.0, 80.0)], 0.8, 0.8, m.wood);
        r.quad(v(7.0, 0.8, 22.0), v(7.0, 0.8, 68.0), v(-19.0, 0.8, 77.0), v(-26.0, 0.8, 21.0), sail);
    }
    r.tube(&[v(8.0, 0.0, 82.0), v(38.0, 0.0, 15.0)], 0.4, 0.4, rope);
    r.tube(&[v(8.0, 0.0, 82.0), v(-34.0, 0.0, 10.0)], 0.4, 0.4, rope);
    r.cube(v(-24.0, 0.0, 12.5), v(4.0, 3.5, 2.0), rope);
    r.water = Some(-0.5);
    prop(&format!("sailboat{vv}"), &r, 100, 130, 24)
}

/// Bohlen der Brücke über dem Schlund: ein 32 px langes Stück, gerendert in Brückenrichtung
/// (Südwest → Nordost, genau 45°): vier Planken quer, Holme an beiden Rändern, Nägel. Die Welt
/// reiht die Stücke dicht an dicht. Fußpunkt = Mitte.
pub fn deck_plank() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let hw = DECK_W * 0.5;
    r.part();
    for k in 0..4 {
        let x = -12.0 + k as f32 * 8.0;
        let jag = ((k * 7) % 3) as f32 * 0.8;
        r.cube(v(x, 0.0, -2.0), v(3.7, hw - 3.0 + jag, 2.0), if k % 2 == 0 { m.plank } else { m.plank2 });
        for sy in [-1.0f32, 1.0] {
            r.dot(v(x, sy * (hw - 7.0), 0.1), 0x1A1612, 0.0, 1);
        }
    }
    for sy in [-1.0f32, 1.0] {
        r.cube(v(0.0, sy * (hw - 1.5), -0.8), v(16.0, 2.2, 2.4), m.wood);
    }
    let c = hd_render(&r, -FRAC_PI_4, 96, 112, 56, 0.0);
    PropArt::new("deckPlank", c, 48 * crate::hd::K, 56 * crate::hd::K).hd(crate::hd::K)
}

/// Runde Plattform über dem Schlund: Bohlenscheibe (Radius `PLAT_R`), außen ein Kranz aus Balken,
/// eiserne Ringe für die Ketten. Fußpunkt = Mitte.
pub fn deck_round() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let deck = r.mat(mat(0x54402C).pat(Pat::Deck(8.0)).spec(15));
    let rr = PLAT_R;
    r.part();
    r.cyl(v(0.0, 0.0, -6.0), rr, rr, 6.0, deck);
    let n = 64;
    let ring: Vec<V3> = (0..=n).map(|k| {
        let a = k as f32 / n as f32 * TAU;
        v(a.cos() * (rr - 3.0), a.sin() * (rr - 3.0), 0.2)
    }).collect();
    r.tube(&ring, 3.0, 3.0, m.wood);
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0 + 0.2;
        r.cyl(v(a.cos() * (rr - 12.0), a.sin() * (rr - 12.0), 0.0), 3.0, 3.0, 1.2, m.iron);
        r.dot(v(a.cos() * (rr - 12.0), a.sin() * (rr - 12.0), 1.4), 0x4A4A52, 0.0, 1);
    }
    let w = (2.0 * rr + 24.0) as i32;
    // groß und flach: direkt in Texeldichte gerendert (Überabtastung brächte hier nichts, kostete ¼ s)
    let c = hd_render_ss(&r, 0.0, w, w + 8, w / 2 + 8, 0.0, crate::hd::K);
    PropArt::new("deckRound", c, w / 2 * crate::hd::K, w / 2 * crate::hd::K).hd(crate::hd::K)
}

/// Pfosten des Geländers an Brücke und Plattform (Seil wird in der Welt gespannt)
pub fn deck_post() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let rope = r.mat(mat(0x8A7650).pat(Pat::Stripes(3.0)));
    r.cube(v(0.0, 0.0, 11.0), v(2.2, 2.2, 11.0), m.wood);
    r.cube(v(0.0, 0.0, 22.6), v(2.6, 2.6, 0.8), m.plank2);
    r.cyl(v(0.0, 0.0, 15.0), 2.8, 2.8, 2.0, rope);
    prop("deckPost", &r, 16, 36, 6)
}
