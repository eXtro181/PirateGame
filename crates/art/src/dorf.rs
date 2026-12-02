//! Requisiten von Stillwasser und dem Startgebiet in HD-Comic (2.12.): eigens als 3D-Modelle gebaut,
//! vierfach fein gerendert (flache Lichtstufen) und mit Tuschkontur auf 2 Texel je Weltpixel
//! verkleinert. Sie ersetzen im Startgebiet die hochgerechneten Pixelfassungen gleichen Namens
//! (Fackel, Laterne, Bank, Tisch, Kisten, Fässer, Brunnen, Anker, Netze, Wäscheleine, Poller,
//! Kanone, Flagge, Schädel, Bannpfahl, Marktstände, Gräber, Ruderboot, Feuerstelle). Größe und
//! Fußpunkt entsprechen den alten Bildern; Schatten, Kollision und Licht übernimmt `src/art.rs`.

use crate::props::PropArt;
use crate::rig::*;
use std::f32::consts::{PI, TAU};

struct M {
    wood: u16,
    wood_d: u16,
    plank: u16,
    deck: u16,
    iron: u16,
    rust: u16,
    stone: u16,
    stone_d: u16,
    moss: u16,
    rope: u16,
    bone: u16,
    eye: u16,
    earth: u16,
    glass: u16,
    ember: u16,
    water: u16,
    tile: u16,
    red: u16,
    white: u16,
    blue: u16,
    black: u16,
    tarp: u16,
    fish: u16,
    apple: u16,
    green: u16,
    net: u16,
}

fn mats(r: &mut Rig) -> M {
    M {
        wood: r.mat(mat(0x6E4C30).pat(Pat::Grain).spec(14)),
        wood_d: r.mat(mat(0x4A3220).pat(Pat::Grain)),
        plank: r.mat(mat(0x7C5C3A).pat(Pat::Planks(6.0)).spec(14)),
        deck: r.mat(mat(0x7A5A38).pat(Pat::Deck(5.0)).spec(14)),
        iron: r.mat(mat(0x2E2E36).spec(160)),
        rust: r.mat(mat(0x6A3C24).pat(Pat::Spots(2.0)).spec(40)),
        stone: r.mat(mat(0x7C766A).pat(Pat::Bricks(6.0)).spec(12)),
        stone_d: r.mat(mat(0x5E5850).pat(Pat::Grain)),
        moss: r.mat(mat(0x3E5E2C).pat(Pat::Spots(2.0))),
        rope: r.mat(mat(0x9A8258).pat(Pat::Stripes(2.0))),
        bone: r.mat(mat(0xD6CAB0).spec(30)),
        eye: r.mat(mat(0x141016)),
        earth: r.mat(mat(0x4E3C28).pat(Pat::Spots(3.0))),
        glass: r.mat(mat(0xF4C068).glow(1.5).bias(0.35).soft()),
        ember: r.mat(mat(0xF07A2A).glow(1.8).bias(0.3).soft()),
        water: r.mat(mat(0x1C3A44).spec(140)),
        tile: r.mat(mat(0x8A3A28).pat(Pat::Scales(4.0)).spec(30)),
        red: r.mat(mat(0x9A2A24).pat(Pat::Stripes(9.0))),
        white: r.mat(mat(0xD8CCB0)),
        blue: r.mat(mat(0x2E4A72).pat(Pat::Stripes(9.0))),
        black: r.mat(mat(0x1C1C22)),
        tarp: r.mat(mat(0xB89A6A).pat(Pat::Grain)),
        fish: r.mat(mat(0x9AA8B0).spec(120)),
        apple: r.mat(mat(0xB03A26).spec(60)),
        green: r.mat(mat(0x5A7A2E)),
        net: r.mat(mat(0x7A6C4E).pat(Pat::Scales(2.5))),
    }
}

/// HD-Comic-Bild eines Rigs: 4 Feinpixel je Weltpixel, flache Stufen, Tuschkontur, 2 Texel je Weltpixel.
/// Leinwand `w` × `h` Weltpixel, Fuß `foot` über der Unterkante, Anker in der Mitte.
/// Rand ringsum (Weltpixel) beim Rendern: was vor dem Fuß oder seitlich übersteht, wird nicht abgeschnitten
/// (der Atlas beschneidet leere Ränder wieder)
const MARGIN: i32 = 24;

fn prop(name: &str, r: &Rig, w: i32, h: i32, foot: i32) -> PropArt {
    let c = render_oblique_hd_style(r, 0.0, w + 2 * MARGIN, h + 2 * MARGIN, foot + MARGIN, 4, true);
    let c = crate::hd::finish_ink(&c, 2);
    let k = crate::hd::K;
    PropArt::new(name, c, (w / 2 + MARGIN) * k, (h + MARGIN - foot) * k).hd(k)
}

fn v(x: f32, y: f32, z: f32) -> V3 {
    [x, y, z]
}

/// Fackel: Holzstiel mit Eisenbund, Feuerschale mit Glut (die Flamme zeichnet das Spiel darüber)
fn torch() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cyl(v(0.0, 0.0, 0.0), 1.8, 1.8, 36.0, m.wood_d);
    for z in [8.0, 30.0] {
        r.cyl(v(0.0, 0.0, z), 2.1, 2.1, 1.4, m.iron);
    }
    r.cyl(v(0.0, 0.0, 35.0), 3.6, 3.6, 3.2, m.iron);
    r.ell(v(0.0, 0.0, 38.4), v(2.8, 2.8, 1.2), m.ember);
    prop("torch", &r, 16, 48, 2)
}

/// Straßenlaterne: Steinsockel, Eisenpfahl mit Zierring, Laternenhaus mit warmem Glas
fn lamppost() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cube(v(0.0, 0.0, 2.5), v(5.0, 5.0, 2.5), m.stone);
    r.cyl(v(0.0, 0.0, 5.0), 1.7, 1.7, 46.0, m.iron);
    r.cyl(v(0.0, 0.0, 14.0), 2.6, 2.6, 1.6, m.iron);
    r.cube(v(0.0, 0.0, 51.5), v(4.4, 4.4, 0.8), m.iron);
    r.cube(v(0.0, 0.0, 56.0), v(3.4, 3.4, 4.0), m.glass);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        r.cube(v(sx * 3.6, sy * 3.6, 56.0), v(0.5, 0.5, 4.2), m.iron);
    }
    r.tube(&[v(-4.6, 0.0, 60.2), v(0.0, 0.0, 64.5), v(4.6, 0.0, 60.2)], 0.9, 0.9, m.iron);
    r.ell(v(0.0, 0.0, 64.6), v(1.2, 1.2, 1.4), m.iron);
    prop("lamppost", &r, 26, 72, 3)
}

/// Bank aus Bohlen mit Rückenlehne
fn bench() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cube(v(0.0, 0.0, 9.0), v(24.0, 5.0, 1.4), m.deck);
    for x in [-19.0, 19.0] {
        for y in [-3.4, 3.4] {
            r.cube(v(x, y, 4.0), v(1.3, 1.3, 4.0), m.wood_d);
        }
        r.cube(v(x, -4.6, 15.0), v(1.2, 1.0, 6.0), m.wood_d);
    }
    r.cube(v(0.0, -4.6, 18.0), v(23.0, 0.9, 2.4), m.plank);
    prop("bench", &r, 56, 30, 3)
}

/// Wirtshaustisch mit Krug, Teller und Kerze
fn table() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cube(v(0.0, 0.0, 14.0), v(27.0, 12.0, 1.6), m.deck);
    for x in [-22.0, 22.0] {
        for y in [-8.0, 8.0] {
            r.cube(v(x, y, 6.5), v(1.6, 1.6, 6.5), m.wood_d);
        }
    }
    r.cyl(v(-12.0, 2.0, 15.6), 3.0, 3.0, 6.0, m.rust);
    r.cyl(v(-12.0, 2.0, 21.4), 3.2, 3.2, 0.8, m.white);
    r.cyl(v(6.0, 3.0, 15.6), 6.0, 4.5, 0.8, m.white);
    r.ell(v(6.0, 3.0, 16.8), v(3.4, 2.2, 1.0), m.fish);
    r.cyl(v(18.0, -4.0, 15.6), 1.4, 1.4, 6.0, m.white);
    r.ell(v(18.0, -4.0, 22.6), v(0.9, 0.9, 1.6), m.ember);
    prop("table", &r, 64, 46, 3)
}

/// Eine Kiste mit Rahmenleisten und Querstrebe
fn crate_box(r: &mut Rig, m: &M, c: V3, s: f32) {
    r.cube(c, v(s, s, s), m.plank);
    // Deckel aus Brettern (das Bohlenmuster läuft sonst nur über die Seiten)
    r.cube(v(c[0], c[1], c[2] + s - 0.3), v(s - 0.4, s - 0.4, 0.5), m.deck);
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        r.cube(v(c[0] + sx * (s - 0.7), c[1] + s - 0.4, c[2] + sz * (s - 0.7)), v(0.9, 0.7, 0.9), m.wood_d);
        r.cube(v(c[0] + sx * (s - 0.7), c[1], c[2] + s - 0.4), v(0.9, s, 0.6), m.wood_d);
    }
    r.cube(v(c[0], c[1] + s - 0.3, c[2] + s - 0.8), v(s, 0.6, 0.8), m.wood_d);
    r.cube(v(c[0], c[1] + s - 0.3, c[2] - s + 0.8), v(s, 0.6, 0.8), m.wood_d);
    r.cube_rot(v(c[0], c[1] + s - 0.2, c[2]), v(s * 1.25, 0.6, 0.8), 0.0, 0.0, m.wood_d);
}

/// Kistenstapel: zwei unten, eine oben, ein Sack daneben
fn crates() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    crate_box(&mut r, &m, v(-10.0, -2.0, 9.0), 9.0);
    crate_box(&mut r, &m, v(9.0, 1.0, 8.0), 8.0);
    crate_box(&mut r, &m, v(-5.0, -3.0, 25.0), 7.0);
    r.ell(v(18.0, 8.0, 5.0), v(5.0, 4.0, 5.5), m.tarp);
    r.tube(&[v(16.5, 8.0, 10.0), v(19.0, 8.5, 12.0)], 1.0, 0.6, m.rope);
    prop("crates", &r, 52, 52, 3)
}

/// Ein Fass mit zwei Eisenreifen, bauchig
fn barrel(r: &mut Rig, m: &M, c: V3, h: f32, rad: f32) {
    let n = 6;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let bulge = 1.0 + 0.12 * (t * PI).sin();
        r.cyl(v(c[0], c[1], c[2] + t * h * 0.84), rad * bulge, rad * bulge, h / n as f32 + 0.6, m.wood);
    }
    for z in [0.18, 0.78] {
        r.cyl(v(c[0], c[1], c[2] + z * h), rad * 1.12, rad * 1.12, 1.3, m.iron);
    }
    r.cyl(v(c[0], c[1], c[2] + h - 0.6), rad * 0.95, rad * 0.95, 0.7, m.wood_d);
}

/// Fässer: drei stehend, eins liegend davor
fn barrels() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    barrel(&mut r, &m, v(-12.0, -4.0, 0.0), 18.0, 7.0);
    barrel(&mut r, &m, v(4.0, -6.0, 0.0), 18.0, 7.0);
    barrel(&mut r, &m, v(-4.0, 4.0, 0.0), 16.0, 6.5);
    // liegendes Fass als Röhre mit Reifen
    r.tube(&[v(10.0, 9.0, 5.5), v(24.0, 9.0, 5.5)], 5.5, 5.5, m.wood);
    for x in [12.5, 21.5] {
        r.tube(&[v(x, 9.0, 5.5), v(x + 1.2, 9.0, 5.5)], 6.0, 6.0, m.iron);
    }
    prop("barrels", &r, 56, 48, 2)
}

/// Brunnen: gemauerter Ring, dunkles Wasser, zwei Pfosten, Ziegeldach, Kurbel, Eimer am Seil
fn well() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cyl(v(0.0, 0.0, 0.0), 21.0, 17.0, 14.0, m.stone);
    r.cyl(v(0.0, 0.0, 14.0), 22.0, 18.0, 2.0, m.stone_d);
    r.cyl(v(0.0, 0.0, 14.2), 16.5, 12.5, 2.2, m.water);
    for x in [-19.0, 19.0] {
        r.cube(v(x, 0.0, 30.0), v(1.6, 1.6, 15.0), m.wood_d);
    }
    // Satteldach
    r.quad(v(-25.0, -10.0, 44.0), v(25.0, -10.0, 44.0), v(25.0, 0.0, 54.0), v(-25.0, 0.0, 54.0), m.tile);
    r.quad(v(-25.0, 10.0, 44.0), v(25.0, 10.0, 44.0), v(25.0, 0.0, 54.0), v(-25.0, 0.0, 54.0), m.tile);
    r.tube(&[v(-25.5, 0.0, 54.2), v(25.5, 0.0, 54.2)], 1.0, 1.0, m.wood_d);
    // Welle mit Kurbel, Seil, Eimer
    r.tube(&[v(-19.0, 0.0, 38.0), v(19.0, 0.0, 38.0)], 1.6, 1.6, m.wood);
    r.cyl(v(-3.0, 0.0, 36.4), 2.4, 2.4, 3.2, m.rope);
    r.tube(&[v(19.5, 0.0, 38.0), v(23.0, 0.0, 38.0), v(23.0, 3.0, 34.0)], 0.7, 0.7, m.iron);
    r.tube(&[v(-3.0, 0.0, 36.0), v(-3.0, 0.0, 24.0)], 0.4, 0.4, m.rope);
    r.cyl(v(-3.0, 0.0, 19.0), 3.0, 3.0, 5.0, m.wood);
    r.cyl(v(-3.0, 0.0, 22.2), 3.3, 3.3, 0.8, m.iron);
    r.ell(v(14.0, 12.0, 3.0), v(3.0, 2.0, 3.0), m.moss);
    prop("well", &r, 64, 80, 4)
}

/// Schiffsanker, schräg gegen einen Stein gelehnt, mit Tauwerk
fn anchor_deco() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.ell(v(6.0, -4.0, 4.0), v(9.0, 6.0, 5.0), m.stone_d);
    // Schaft, Ring, Stock, Arme, Flunken
    r.tube(&[v(-4.0, 2.0, 2.0), v(0.0, 0.0, 38.0)], 2.0, 1.8, m.iron);
    r.tube(&[v(-0.6, 0.0, 39.0), v(-1.2, 0.0, 44.0), v(1.6, 0.0, 46.0), v(2.4, 0.0, 41.0), v(0.4, 0.0, 39.0)], 0.9, 0.9, m.iron);
    r.tube(&[v(-9.0, 0.0, 34.0), v(9.0, 0.0, 35.0)], 1.4, 1.4, m.wood_d);
    let arm: Vec<V3> = (0..=8).map(|i| {
        let a = PI * (0.1 + 0.8 * i as f32 / 8.0);
        v(-4.0 - a.cos() * 13.0, 2.0, 4.0 + (1.0 - a.sin()) * 9.0)
    }).collect();
    r.tube(&arm, 1.8, 1.4, m.iron);
    for e in [arm[0], arm[8]] {
        r.tri(add(e, v(-3.0, 0.0, 3.0)), add(e, v(3.0, 0.0, 3.0)), add(e, v(0.0, 0.0, -2.0)), m.iron);
    }
    let coil: Vec<V3> = (0..=24).map(|i| {
        let a = i as f32 / 24.0 * TAU * 2.0;
        v(10.0 + a.cos() * 6.0, 9.0 + a.sin() * 3.5, 1.0 + i as f32 * 0.08)
    }).collect();
    r.tube(&coil, 1.0, 1.0, m.rope);
    r.tube(&[v(4.0, 9.0, 2.5), v(1.0, 1.0, 30.0)], 0.8, 0.8, m.rope);
    prop("anchorDeco", &r, 48, 56, 4)
}

/// Fischernetze über einem Bock, mit Korkschwimmern
fn nets() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    for x in [-20.0, 20.0] {
        r.tube(&[v(x - 4.0, 0.0, 0.0), v(x, 0.0, 14.0), v(x + 4.0, 0.0, 0.0)], 1.0, 1.0, m.wood_d);
    }
    r.tube(&[v(-22.0, 0.0, 14.0), v(22.0, 0.0, 14.0)], 1.2, 1.2, m.wood);
    r.quad(v(-22.0, -1.0, 14.5), v(22.0, -1.0, 14.5), v(24.0, 6.0, 1.0), v(-24.0, 6.0, 1.0), m.net);
    r.quad(v(-22.0, 1.0, 14.5), v(22.0, 1.0, 14.5), v(20.0, -5.0, 2.0), v(-20.0, -5.0, 2.0), m.net);
    r.ell(v(-6.0, 9.0, 2.0), v(10.0, 5.0, 2.5), m.net);
    for i in 0..7 {
        let x = -20.0 + i as f32 * 6.5;
        r.ell(v(x, 5.5, 3.0 + (i % 2) as f32 * 2.0), v(1.6, 1.2, 1.2), m.apple);
    }
    prop("nets", &r, 60, 36, 6)
}

/// Wäscheleine zwischen zwei Pfählen, Hemden und Tücher
fn laundry() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    for x in [-40.0, 40.0] {
        r.cyl(v(x, 0.0, 0.0), 1.6, 1.6, 40.0, m.wood_d);
    }
    let line: Vec<V3> = (0..=10).map(|i| {
        let t = i as f32 / 10.0;
        v(-40.0 + t * 80.0, 0.0, 39.0 - (t * PI).sin() * 4.0)
    }).collect();
    r.tube(&line, 0.4, 0.4, m.rope);
    let cloths = [(-30.0, 9.0, 14.0, m.white), (-14.0, 10.0, 18.0, m.blue), (3.0, 8.0, 12.0, m.red), (18.0, 9.0, 16.0, m.tarp), (31.0, 6.0, 10.0, m.white)];
    for (x, hw, hh, mm) in cloths {
        let t = (x + 40.0) / 80.0;
        let top = 39.0 - (t * PI).sin() * 4.0 - 0.5;
        r.quad(v(x - hw, 0.2, top), v(x + hw, 0.2, top), v(x + hw - 1.0, 1.2, top - hh), v(x - hw + 1.0, 1.0, top - hh - 1.0), mm);
        r.dot(v(x - hw + 1.0, 0.6, top + 0.5), 0x2A2018, 0.0, 1);
        r.dot(v(x + hw - 1.0, 0.6, top + 0.5), 0x2A2018, 0.0, 1);
    }
    prop("laundry", &r, 92, 60, 3)
}

/// Poller am Steg: dicker Pfahl mit Eisenkappe und Tauschlinge
fn bridge_post() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cyl(v(0.0, 0.0, 0.0), 4.2, 4.2, 30.0, m.wood);
    r.cyl(v(0.0, 0.0, 29.0), 4.6, 4.6, 2.0, m.iron);
    for z in [18.0, 20.5] {
        r.cyl(v(0.0, 0.0, z), 4.8, 4.8, 1.6, m.rope);
    }
    r.ell(v(0.0, 2.0, 2.0), v(5.0, 3.0, 2.0), m.moss);
    prop("bridgePost", &r, 16, 40, 3)
}

/// Kanone auf hölzerner Lafette mit Speichenrädern, Kugeln daneben
fn cannon() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cube(v(-2.0, 0.0, 6.0), v(14.0, 7.0, 3.0), m.wood);
    r.cube(v(-10.0, 0.0, 10.0), v(5.0, 6.0, 2.0), m.wood_d);
    for y in [-8.5, 8.5] {
        for x in [-10.0, 8.0] {
            r.ell(v(x, y, 6.0), v(5.5, 1.4, 5.5), m.wood_d);
            r.ell(v(x, y * 1.08, 6.0), v(1.6, 1.0, 1.6), m.iron);
        }
    }
    r.tube(&[v(-16.0, 0.0, 13.0), v(-10.0, 0.0, 14.0), v(20.0, 0.0, 16.0)], 4.6, 3.2, m.iron);
    r.cyl(v(20.0, 0.0, 12.6), 3.8, 3.8, 6.8, m.iron);
    r.ell(v(-18.0, 0.0, 13.0), v(2.2, 2.2, 2.2), m.iron);
    for (x, y) in [(14.0, 12.0), (18.0, 13.0), (16.0, 9.5)] {
        r.ell(v(x, y, 2.4), v(2.4, 2.4, 2.4), m.black);
    }
    prop("cannon", &r, 60, 44, 4)
}

/// Piratenflagge: Mast mit Knauf, schwarzes Tuch im Wind mit Totenkopf
fn flag() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    // Mast steht links (Anker 6 von 40 px)
    let px = -14.0;
    r.cube(v(px, 0.0, 2.0), v(4.0, 4.0, 2.0), m.stone);
    r.cyl(v(px, 0.0, 4.0), 1.4, 1.4, 84.0, m.wood_d);
    r.ell(v(px, 0.0, 88.5), v(1.8, 1.8, 1.8), m.iron);
    // Tuch in drei Wellen
    let pts = [(0.0, 0.0), (11.0, 2.2), (22.0, -1.6), (31.0, 1.2)];
    for i in 0..3 {
        let (x0, w0) = pts[i];
        let (x1, w1) = pts[i + 1];
        r.quad(v(px + x0, w0, 86.0 + x0 * 0.05), v(px + x1, w1, 86.0 - x1 * 0.08), v(px + x1, w1, 64.0 - x1 * 0.1), v(px + x0, w0, 64.0), m.black);
    }
    // Totenkopf und Knochen
    r.ell(v(px + 15.0, 3.0, 77.0), v(4.0, 0.8, 4.0), m.bone);
    r.dot(v(px + 13.6, 4.2, 77.6), 0x141016, 0.0, 1);
    r.dot(v(px + 16.4, 4.2, 77.6), 0x141016, 0.0, 1);
    r.tube(&[v(px + 9.0, 3.2, 72.0), v(px + 21.0, 3.2, 67.0)], 0.9, 0.9, m.bone);
    r.tube(&[v(px + 9.0, 3.2, 67.0), v(px + 21.0, 3.2, 72.0)], 0.9, 0.9, m.bone);
    prop("flag", &r, 40, 96, 3)
}

/// Ein Schädel (Kugel mit Kiefer, dunkle Augen)
fn skull(r: &mut Rig, m: &M, c: V3, s: f32) {
    r.ell(c, v(3.0 * s, 2.8 * s, 2.8 * s), m.bone);
    r.ell(add(c, v(0.0, 1.4 * s, -1.9 * s)), v(2.0 * s, 1.6 * s, 1.2 * s), m.bone);
    for sx in [-1.0, 1.0] {
        r.ell(add(c, v(sx * 1.1 * s, 2.3 * s, 0.0)), v(0.8 * s, 0.6 * s, 0.9 * s), m.eye);
    }
}

/// Schädelhaufen
fn skullpile() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let spots = [(-12.0, -2.0, 2.6), (-4.0, -4.0, 2.6), (5.0, -3.0, 2.6), (13.0, -1.0, 2.6), (-8.0, 4.0, 2.6), (2.0, 4.0, 2.6), (10.0, 5.0, 2.4), (-6.0, 0.0, 7.0), (3.0, 1.0, 7.2), (-1.0, 0.0, 11.5)];
    for (i, (x, y, z)) in spots.iter().enumerate() {
        skull(&mut r, &m, v(*x, *y, *z), 1.0 - (i % 3) as f32 * 0.08);
    }
    r.tube(&[v(-16.0, 7.0, 1.0), v(-2.0, 9.0, 1.5)], 1.0, 0.9, m.bone);
    prop("skullpile", &r, 44, 30, 2)
}

/// Bannpfahl: geschnitzter Pfahl mit Querholz, Knochen, Muscheln und kleiner Laterne
fn ward_post() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cyl(v(0.0, 0.0, 0.0), 2.8, 2.8, 60.0, m.wood_d);
    r.tube(&[v(-11.0, 0.0, 50.0), v(11.0, 0.0, 50.0)], 1.4, 1.4, m.wood_d);
    for z in [20.0, 34.0] {
        r.cyl(v(0.0, 0.0, z), 3.2, 3.2, 2.0, m.rope);
    }
    skull(&mut r, &m, v(0.0, 2.0, 62.5), 0.9);
    for x in [-9.0, 9.0] {
        r.tube(&[v(x, 0.0, 49.0), v(x, 0.6, 42.0)], 0.3, 0.3, m.rope);
        r.ell(v(x, 0.8, 40.5), v(1.2, 0.6, 1.8), m.bone);
    }
    r.tube(&[v(5.0, 0.0, 49.0), v(5.0, 0.0, 46.0)], 0.3, 0.3, m.iron);
    r.cube(v(5.0, 0.0, 43.0), v(1.8, 1.8, 2.6), m.glass);
    prop("wardPost", &r, 34, 78, 2)
}

/// Marktstand: Bohlentheke, Pfosten, gestreiftes Sonnendach, Waren (0 Fisch, 1 Obst und Gemüse)
fn stall(k: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let cloth = if k == 0 { m.red } else { m.blue };
    r.cube(v(0.0, 4.0, 8.0), v(40.0, 10.0, 8.0), m.plank);
    r.cube(v(0.0, 4.0, 16.4), v(41.0, 11.0, 0.8), m.deck);
    for x in [-38.0, 38.0] {
        for y in [-8.0, 12.0] {
            r.cube(v(x, y, 26.0), v(1.6, 1.6, 26.0), m.wood_d);
        }
    }
    // Dach: schräg nach vorn, in Bahnen gestreift, vorne mit Zacken
    for i in 0..11 {
        let (x0, x1) = (-44.0 + i as f32 * 8.0, -36.0 + i as f32 * 8.0);
        r.quad(v(x0, -12.0, 56.0), v(x1, -12.0, 56.0), v(x1, 16.0, 46.0), v(x0, 16.0, 46.0), if i % 2 == 0 { cloth } else { m.white });
    }
    for i in 0..11 {
        let x = -44.0 + i as f32 * 8.0;
        r.tri(v(x, 16.0, 46.0), v(x + 8.0, 16.0, 46.0), v(x + 4.0, 16.4, 41.5), if i % 2 == 0 { cloth } else { m.white });
    }
    // Waren
    if k == 0 {
        for i in 0..9 {
            let x = -32.0 + i as f32 * 8.0;
            r.ell(v(x, 6.0 + (i % 2) as f32 * 3.0, 18.4), v(3.6, 1.6, 1.2), m.fish);
            r.dot(v(x + 2.6, 7.4 + (i % 2) as f32 * 3.0, 19.0), 0x141016, 0.0, 1);
        }
        r.cube(v(30.0, 10.0, 19.0), v(6.0, 4.0, 2.4), m.wood_d);
    } else {
        for i in 0..14 {
            let x = -34.0 + (i % 7) as f32 * 10.0;
            let y = 2.0 + (i / 7) as f32 * 6.0;
            let mm = if i % 3 == 0 { m.green } else { m.apple };
            r.ell(v(x, y, 18.8), v(2.4, 2.2, 2.2), mm);
        }
    }
    // Hängende Laterne und Schild
    r.tube(&[v(-30.0, 15.0, 46.0), v(-30.0, 15.0, 42.0)], 0.3, 0.3, m.iron);
    r.cube(v(-30.0, 15.0, 39.5), v(1.6, 1.6, 2.4), m.glass);
    prop(&format!("stall{k}"), &r, 96, 92, 4)
}

/// Grabstein (0) bzw. schiefes Holzkreuz mit Steinbett (1)
fn grave(k: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.ell(v(0.0, 4.0, 0.5), v(10.0, 6.0, 2.0), m.earth);
    if k == 0 {
        r.cube(v(0.0, 0.0, 9.0), v(8.0, 2.4, 9.0), m.stone_d);
        r.ell(v(0.0, 0.0, 18.0), v(8.0, 2.4, 5.0), m.stone_d);
        r.cube(v(0.0, 2.6, 12.0), v(4.0, 0.3, 0.6), m.eye);
        r.cube(v(0.0, 2.6, 15.0), v(0.6, 0.3, 4.0), m.eye);
        r.ell(v(-6.0, 1.0, 2.0), v(3.0, 2.4, 2.4), m.moss);
    } else {
        r.cube_rot(v(0.0, 0.0, 14.0), v(1.6, 1.6, 14.0), 0.0, 0.08, m.wood_d);
        r.cube_rot(v(0.4, 0.0, 22.0), v(8.0, 1.4, 1.6), 0.0, 0.08, m.wood_d);
        for x in [-7.0, -2.5, 2.5, 7.0] {
            r.ell(v(x, 6.0, 1.6), v(2.4, 2.0, 1.8), m.stone);
        }
    }
    prop(&format!("grave{k}"), &r, 34, 44, 2)
}

/// Offenes Grab: dunkle Grube, Erdhügel, Spaten
fn open_grave() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cube(v(0.0, 0.0, 0.3), v(10.0, 14.0, 0.3), m.eye);
    r.cube(v(0.0, -13.0, -3.0), v(10.0, 1.0, 3.4), m.earth);
    for (x, y, w) in [(-12.0, 0.0, 3.0), (12.0, 0.0, 3.0)] {
        r.cube(v(x, y, 0.6), v(w, 15.0, 0.6), m.earth);
    }
    r.ell(v(20.0, -6.0, 4.0), v(9.0, 8.0, 5.5), m.earth);
    r.tube(&[v(22.0, -10.0, 8.0), v(14.0, 2.0, 26.0)], 0.9, 0.9, m.wood);
    r.cube_rot(v(23.0, -11.0, 5.0), v(3.0, 0.5, 4.0), 0.4, 0.0, m.iron);
    prop("graveOpen0", &r, 60, 50, 4)
}

/// Grabhügel mit kleinem Kreuz bzw. Stein
fn buried(k: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.ell(v(0.0, 2.0, 2.0), v(20.0, 9.0, 4.0), m.earth);
    for i in 0..6 {
        r.ell(v(-14.0 + i as f32 * 6.0, 8.0 + (i % 2) as f32, 1.6), v(2.0, 1.6, 1.4), m.stone);
    }
    if k == 0 {
        r.cube(v(-14.0, -4.0, 8.0), v(1.2, 1.2, 8.0), m.wood_d);
        r.cube(v(-14.0, -4.0, 12.0), v(4.5, 1.0, 1.0), m.wood_d);
    } else {
        r.cube(v(-14.0, -4.0, 6.0), v(5.0, 1.8, 6.0), m.stone_d);
    }
    prop(&format!("buried{k}"), &r, 52, 34, 4)
}

/// Ruderboot am Ufer: Plankenrumpf, dunkler Innenraum, Duchten, Riemen
fn rowboat() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.ell(v(0.0, 0.0, 4.0), v(32.0, 12.0, 8.0), m.plank);
    r.ell(v(0.0, 0.0, 10.6), v(28.0, 9.0, 1.4), m.wood_d);
    r.tube(&[v(-31.0, 0.0, 10.4), v(-20.0, -11.0, 11.0), v(20.0, -11.0, 11.0), v(31.0, 0.0, 10.4), v(20.0, 11.0, 11.0), v(-20.0, 11.0, 11.0), v(-31.0, 0.0, 10.4)], 1.0, 1.0, m.wood);
    for x in [-10.0, 8.0] {
        r.cube(v(x, 0.0, 11.4), v(2.4, 9.6, 0.7), m.plank);
    }
    r.tube(&[v(-18.0, -6.0, 12.0), v(22.0, 14.0, 12.5)], 0.8, 0.8, m.wood);
    r.cube_rot(v(23.0, 14.6, 12.4), v(4.0, 1.4, 0.4), 0.0, 0.45, m.wood);
    r.water = Some(0.0);
    prop("plRowboat", &r, 96, 64, 5)
}

/// Feuerstelle: Steinring, gekreuzte Scheite, Glut und kleine Flammen
fn fire_pit() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        r.ell(v(a.cos() * 13.0, a.sin() * 9.0, 2.4), v(3.6, 3.0, 3.0), if i % 3 == 0 { m.stone_d } else { m.stone });
    }
    r.ell(v(0.0, 0.0, 0.8), v(10.0, 7.0, 1.0), m.black);
    for (a0, a1) in [(-0.5, 2.6), (0.6, -2.4), (1.6, -1.4)] {
        let (c0, s0, c1, s1) = (f32::cos(a0), f32::sin(a0), f32::cos(a1), f32::sin(a1));
        r.tube(&[v(c0 * 10.0, s0 * 7.0, 2.0), v(c1 * 3.0, s1 * 2.0, 7.0)], 1.8, 1.2, m.wood_d);
    }
    r.ell(v(0.0, 0.0, 3.0), v(6.0, 4.5, 2.2), m.ember);
    for (x, z, s) in [(0.0, 9.0, 3.4), (-2.6, 7.0, 2.2), (2.8, 7.4, 2.4)] {
        r.ell(v(x, 0.5, z), v(s * 0.7, s * 0.5, s * 1.4), m.glass);
    }
    prop("plFirePit", &r, 64, 64, 11)
}

/// Kneipe „Zur Letzten Flut“: Bohlenwände mit dunklem Fachwerk, Satteldach aus ochsenblutroten
/// Schindeln, Steinschornstein, Tür mit Schädel, vier Fenster (eins vernagelt), Laternen, Wirtshausschild
fn tavern() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let shingle = r.mat(mat(0x5C2620).pat(Pat::Scales(5.0)).spec(26));
    let wall = r.mat(mat(0x6A4C32).pat(Pat::Planks(7.0)).spec(10));
    // Wände: Front bei y = 0, das Haus reicht nach Norden
    r.cube(v(0.0, -60.0, 38.0), v(115.0, 60.0, 38.0), wall);
    r.cube(v(0.0, -59.0, 2.0), v(117.0, 61.0, 2.4), m.stone);
    for x in [-111.0, -38.0, 38.0, 111.0] {
        r.cube(v(x, 0.6, 38.0), v(3.0, 1.0, 38.0), m.wood_d);
    }
    r.cube(v(0.0, 0.6, 73.5), v(115.0, 1.0, 2.6), m.wood_d);
    r.cube(v(0.0, 0.6, 34.0), v(115.0, 0.8, 1.4), m.wood_d);
    // Dach: Vorderseite von der Traufe (z 76) bis zum First (z 126), Traufbalken, First
    r.quad(v(-122.0, 5.0, 75.0), v(122.0, 5.0, 75.0), v(122.0, -60.0, 126.0), v(-122.0, -60.0, 126.0), shingle);
    r.tube(&[v(-123.0, 5.5, 75.0), v(123.0, 5.5, 75.0)], 1.6, 1.6, m.wood_d);
    r.tube(&[v(-123.0, -60.0, 126.5), v(123.0, -60.0, 126.5)], 2.0, 2.0, m.wood_d);
    // Schornstein
    r.cube(v(-63.0, -36.0, 118.0), v(9.0, 9.0, 24.0), m.stone);
    r.cube(v(-63.0, -36.0, 142.5), v(10.5, 10.5, 1.6), m.stone_d);
    // Tür mit Rahmen, Schädel darüber, Laternen
    r.cube(v(0.0, 1.0, 18.0), v(14.0, 1.4, 18.0), m.wood_d);
    r.cube(v(0.0, 1.8, 17.0), v(11.5, 1.0, 16.0), m.plank);
    r.ell(v(7.0, 3.0, 17.0), v(1.0, 0.8, 1.0), m.iron);
    skull(&mut r, &m, v(0.0, 3.0, 43.0), 1.4);
    for x in [-22.0, 22.0] {
        r.tube(&[v(x, 1.0, 46.0), v(x, 5.0, 46.0), v(x, 5.0, 43.0)], 0.5, 0.5, m.iron);
        r.cube(v(x, 5.0, 40.0), v(2.0, 2.0, 3.0), m.glass);
    }
    // Fenster
    for (k, x) in [-74.0f32, -36.0, 52.0, 90.0].into_iter().enumerate() {
        r.cube(v(x, 0.8, 48.0), v(12.5, 1.0, 15.5), m.wood_d);
        if k == 2 {
            r.cube(v(x, 1.4, 48.0), v(11.0, 0.8, 14.0), m.eye);
            for (dz, rot) in [(-6.0, 0.25), (3.0, -0.2), (10.0, 0.15)] {
                r.cube_rot(v(x, 2.4, 48.0 + dz), v(13.0, 0.6, 2.2), rot, 0.0, m.plank);
            }
        } else {
            r.cube(v(x, 1.4, 48.0), v(10.5, 0.8, 13.5), m.glass);
            r.cube(v(x, 2.2, 48.0), v(0.8, 0.6, 13.5), m.wood_d);
            r.cube(v(x, 2.2, 48.0), v(10.5, 0.6, 0.8), m.wood_d);
        }
        r.cube(v(x, 3.0, 32.6), v(13.5, 2.2, 1.0), m.wood);
    }
    // Wirtshausschild am Ausleger: Schädel über gekreuzten Knochen
    r.tube(&[v(30.0, 0.0, 68.0), v(30.0, 16.0, 68.0)], 0.9, 0.9, m.iron);
    for y in [5.0, 13.0] {
        r.tube(&[v(30.0, y, 67.5), v(30.0, y, 63.0)], 0.3, 0.3, m.iron);
    }
    r.cube(v(30.0, 9.0, 57.0), v(1.0, 8.0, 6.0), m.plank);
    r.ell(v(31.5, 9.0, 58.5), v(0.6, 2.6, 2.4), m.bone);
    // Fässer an der Ecke
    barrel(&mut r, &m, v(104.0, 10.0, 0.0), 16.0, 6.5);
    barrel(&mut r, &m, v(92.0, 13.0, 0.0), 14.0, 6.0);
    prop("tavern", &r, 246, 198, 4).overhead(104)
}

/// HD-Bild eines Rigs mit freiem Anker (Weltpixel) – für Bilder, deren Fuß nicht mittig liegt, und für
/// Schwingbilder (Ursprung oben am Haken: `foot` = h − 2)
/// Schwingbild ohne Rand (das Spiel setzt die Oberkante an den Haken; ein Rand verschöbe sie)
fn hd_frame(r: &Rig, w: i32, h: i32, foot: i32) -> crate::canvas::Canvas {
    crate::hd::finish_ink(&render_oblique_hd_style(r, 0.0, w, h, foot, 4, true), 2)
}

fn hd_canvas(r: &Rig, w: i32, h: i32, foot: i32) -> crate::canvas::Canvas {
    crate::hd::finish_ink(&render_oblique_hd_style(r, 0.0, w + 2 * MARGIN, h + 2 * MARGIN, foot + MARGIN, 4, true), 2)
}

/// Gehängter am Seil (Ursprung = Haken), um `a` aus dem Lot geschwenkt
fn hanged(seed: i32, a: f32) -> crate::canvas::Canvas {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let rag = r.mat(mat(if seed % 2 == 0 { 0x4A4038 } else { 0x3A4048 }).pat(Pat::Grain));
    r.tube(&[v(0.0, 0.0, 0.0), v(0.0, 0.0, -20.0)], 0.6, 0.6, m.rope);
    r.ell(v(0.0, 0.0, -21.0), v(2.2, 2.0, 1.4), m.rope);
    r.ell(v(0.0, 0.5, -25.5), v(3.6, 3.4, 4.0), m.tarp);
    r.ell(v(0.0, 0.0, -36.0), v(5.6, 3.6, 8.0), rag);
    r.tube(&[v(-5.0, 0.0, -31.0), v(-6.0, 0.6, -40.0), v(-5.4, 1.0, -46.0)], 1.5, 1.3, rag);
    r.tube(&[v(5.0, 0.0, -31.0), v(6.0, 0.6, -40.0), v(5.4, 1.0, -46.0)], 1.5, 1.3, rag);
    r.tube(&[v(-2.6, 0.0, -43.0), v(-2.8, 0.4, -58.0), v(-2.2, 1.8, -66.0)], 1.9, 1.5, rag);
    r.tube(&[v(2.6, 0.0, -43.0), v(2.8, 0.4, -58.0), v(2.4, 1.6, -66.0)], 1.9, 1.5, rag);
    for x in [-2.2, 2.4] {
        r.ell(v(x, 2.4, -67.0), v(1.6, 2.4, 1.2), m.wood_d);
    }
    r.rotate(1, a, v(0.0, 0.0, 0.0));
    hd_frame(&r, 52, 84, 82)
}

/// Galgen: zwei Pfosten, durchhängender Querbalken, Streben, drei Haken, Steinfüße; Schemel (ungerade)
/// und Krähe (jede dritte Fassung). Die Gehängten schwingen als eigene Bilder (9 Lagen) an den Haken.
fn gallows(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    for x in [-58.0, 58.0] {
        r.cube(v(x, 0.0, 61.0), v(4.4, 4.4, 61.0), m.wood_d);
        r.ell(v(x, 1.0, 1.5), v(9.0, 6.0, 3.0), m.stone);
    }
    for i in 0..8 {
        let (x0, x1) = (-63.0 + i as f32 * 15.75, -63.0 + (i + 1) as f32 * 15.75);
        let sag = |x: f32| ((x + 63.0) / 126.0 * PI).sin() * 2.0;
        r.cube(v((x0 + x1) * 0.5, 0.0, 122.0 - sag((x0 + x1) * 0.5)), v(8.2, 4.0, 4.0), m.wood_d);
    }
    for sx in [-1.0f32, 1.0] {
        r.tube(&[v(sx * 57.0, 0.0, 92.0), v(sx * 38.0, 0.0, 118.0)], 2.4, 2.4, m.wood_d);
    }
    for x in [-38.0, 0.0, 38.0] {
        r.tube(&[v(x, 0.0, 118.0), v(x, 0.0, 115.0), v(x + 1.4, 0.0, 114.0)], 0.7, 0.7, m.iron);
    }
    if seed % 2 == 1 {
        r.cube_rot(v(0.0, 6.0, 2.0), v(8.0, 3.0, 1.6), 0.0, 0.35, m.wood);
        r.tube(&[v(-5.0, 4.0, 0.5), v(-7.0, 9.0, 3.0)], 0.8, 0.8, m.wood_d);
    }
    if seed % 3 == 0 {
        r.ell(v(24.0, 0.0, 129.0), v(4.0, 3.0, 3.6), m.black);
        r.ell(v(27.5, 0.6, 132.0), v(2.2, 2.0, 2.0), m.black);
        r.tube(&[v(29.4, 0.8, 132.0), v(31.6, 0.8, 131.4)], 0.6, 0.3, m.rust);
        r.tube(&[v(20.5, 0.0, 128.0), v(17.0, 0.0, 127.0)], 1.2, 0.4, m.black);
    }
    let mut pa = prop(&format!("gallows{seed}"), &r, 132, 136, 2);
    pa.frames = (0..9).map(|k| hanged(seed, (k as f32 / 8.0 - 0.5) * 0.5)).collect();
    pa
}

/// Eisenkäfig mit hockendem Skelett an der Kette (Ursprung = Haken), um `a` geschwenkt
fn cage(seed: i32, a: f32) -> crate::canvas::Canvas {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.tube(&[v(0.0, 0.0, 0.0), v(0.0, 0.0, -18.0)], 0.7, 0.7, m.iron);
    // Skelett innen
    skull(&mut r, &m, v(0.0, 1.0, -33.0), 1.2);
    r.ell(v(0.0, 0.0, -45.0), v(3.6, 2.4, 6.0), m.bone);
    for z in [-42.0, -46.0, -50.0] {
        r.tube(&[v(-4.0, 0.6, z), v(0.0, 2.0, z - 1.0), v(4.0, 0.6, z)], 0.6, 0.6, m.eye);
    }
    r.tube(&[v(-3.0, 1.0, -55.0), v(-6.0, 3.0, -62.0), v(-2.0, 4.0, -70.0)], 1.3, 1.1, m.bone);
    r.tube(&[v(3.0, 1.0, -55.0), v(6.0, 3.0, -62.0), v(2.0, 4.0, -70.0)], 1.3, 1.1, m.bone);
    // Gitterstäbe und Ringe
    let n = 10;
    for i in 0..n {
        let ang = i as f32 / n as f32 * TAU;
        let (c, s2) = (ang.cos(), ang.sin());
        let pts: Vec<V3> = (0..=6).map(|k| {
            let t = k as f32 / 6.0;
            let rad = 4.0 + (t * PI).sin() * 8.5;
            v(c * rad, s2 * rad * 0.8, -20.0 - t * 58.0)
        }).collect();
        r.tube(&pts, 0.55, 0.55, m.iron);
    }
    for (z, rad) in [(-20.0, 4.6), (-49.0, 12.8), (-78.0, 4.6)] {
        let ring: Vec<V3> = (0..=20).map(|k| {
            let ang = k as f32 / 20.0 * TAU;
            v(ang.cos() * rad, ang.sin() * rad * 0.8, z)
        }).collect();
        r.tube(&ring, 0.7, 0.7, m.iron);
    }
    let _ = seed;
    r.rotate(1, a, v(0.0, 0.0, 0.0));
    hd_frame(&r, 64, 90, 88)
}

/// Gibbet: Pfahl mit Arm und Strebe auf Steinfuß; der Käfig schwingt als eigene Bilder am Armende
fn gibbet(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    // Pfahl bei x = 14 von 64 px (Bildmitte 32): im Rig bei −18
    let px = -18.0;
    r.cyl(v(px, 0.0, 0.0), 4.0, 4.0, 142.0, m.wood_d);
    r.ell(v(px, 1.0, 1.5), v(10.0, 6.0, 3.0), m.stone);
    r.cube(v(px + 22.0, 0.0, 140.0), v(25.0, 3.0, 3.0), m.wood_d);
    r.tube(&[v(px, 0.0, 116.0), v(px + 20.0, 0.0, 138.0)], 2.0, 2.0, m.wood_d);
    r.tube(&[v(px + 42.0, 0.0, 137.5), v(px + 42.0, 0.0, 135.0)], 0.8, 0.8, m.iron);
    let c = hd_canvas(&r, 64, 150, 2);
    let k = crate::hd::K;
    let mut pa = PropArt::new(&format!("gibbet{seed}"), c, (14 + MARGIN) * k, (148 + MARGIN) * k).hd(k);
    pa.frames = (0..9).map(|i| cage(seed, (i as f32 / 8.0 - 0.5) * 0.24)).collect();
    pa
}

/// Offener Sarg (Kopf nach Norden): Sechseckkasten aus Brettern mit Eisenbändern, dunkles Innenleben,
/// auf Wunsch mit Gebeinen
fn coffin(name: &str, bones: bool) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let pts: [(f32, f32); 6] = [(-6.0, -52.0), (6.0, -52.0), (10.0, -38.0), (8.0, 0.0), (-8.0, 0.0), (-10.0, -38.0)];
    // Wände als Quader je Kante, Boden, Innenraum
    for i in 0..6 {
        let (a, b) = (pts[i], pts[(i + 1) % 6]);
        let (mx, my) = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt();
        r.cube_rot(v(mx, my, 5.0), v(len * 0.5 + 0.6, 1.0, 5.0), 0.0, dy.atan2(dx), m.plank);
    }
    r.cube(v(0.0, -26.0, 1.0), v(8.5, 24.0, 1.0), m.eye);
    for y in [-40.0, -12.0] {
        r.cube(v(0.0, y, 10.3), v(10.4, 0.8, 0.4), m.iron);
    }
    if bones {
        skull(&mut r, &m, v(0.0, -44.0, 4.0), 1.0);
        r.ell(v(0.0, -30.0, 3.0), v(4.0, 6.0, 2.0), m.bone);
        for y in [-27.0, -31.0, -35.0] {
            r.tube(&[v(-4.0, y, 3.4), v(0.0, y, 4.4), v(4.0, y, 3.4)], 0.6, 0.6, m.eye);
        }
        r.tube(&[v(-2.0, -22.0, 2.4), v(-3.0, -8.0, 2.4)], 1.0, 0.9, m.bone);
        r.tube(&[v(2.0, -22.0, 2.4), v(3.0, -8.0, 2.4)], 1.0, 0.9, m.bone);
    }
    prop(name, &r, 44, 70, 7)
}

/// HD-Requisite mit freiem Anker (Weltpixel)
fn prop_at(name: &str, r: &Rig, w: i32, h: i32, foot: i32, ax: i32) -> PropArt {
    let c = hd_canvas(r, w, h, foot);
    let k = crate::hd::K;
    PropArt::new(name, c, (ax + MARGIN) * k, (h + MARGIN - foot) * k).hd(k)
}

/// Skelett (sitzend gegen etwas gelehnt bzw. liegend)
fn skeleton(r: &mut Rig, m: &M, sit: bool, seed: i32) {
    if sit {
        skull(r, m, v(0.0, 1.0, 24.0 - (seed % 2) as f32 * 2.0), 1.1);
        r.ell(v(0.0, 0.0, 15.0), v(4.0, 2.6, 6.0), m.bone);
        for z in [13.0, 16.0, 19.0] {
            r.tube(&[v(-4.0, 1.0, z), v(0.0, 2.6, z - 0.6), v(4.0, 1.0, z)], 0.6, 0.6, m.eye);
        }
        r.ell(v(0.0, 1.0, 8.0), v(4.4, 3.0, 2.0), m.bone);
        for sx in [-1.0f32, 1.0] {
            r.tube(&[v(sx * 3.0, 2.0, 8.0), v(sx * 5.0, 9.0, 9.0), v(sx * 4.0, 11.0, 1.5)], 1.2, 1.0, m.bone);
            r.tube(&[v(sx * 4.4, 0.0, 19.0), v(sx * 7.0, 3.0, 12.0), v(sx * 5.0, 6.0, 8.0)], 0.9, 0.8, m.bone);
        }
    } else {
        skull(r, m, v(-14.0, 0.0, 2.6), 1.0);
        r.ell(v(-4.0, 0.0, 2.2), v(6.0, 4.0, 2.0), m.bone);
        r.tube(&[v(2.0, -2.0, 1.4), v(14.0, -3.0, 1.4)], 1.1, 1.0, m.bone);
        r.tube(&[v(2.0, 2.0, 1.4), v(13.0, 4.0, 1.4)], 1.1, 1.0, m.bone);
        r.tube(&[v(-6.0, -4.0, 1.4), v(-2.0, -10.0, 1.2)], 0.9, 0.8, m.bone);
    }
}

fn sit_dead(seed: i32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.ell(v(0.0, -6.0, 8.0), v(9.0, 4.0, 9.0), m.stone_d);
    skeleton(&mut r, &m, true, seed);
    prop(&format!("sitDead{seed}"), &r, 40, 50, 3)
}

fn lying_skeleton() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    skeleton(&mut r, &m, false, 0);
    prop("plSkeleton", &r, 48, 28, 6)
}

/// Treibholz: verwitterte Stämme mit Aststummeln
fn driftwood() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let pale = r.mat(mat(0x9A8C76).pat(Pat::Grain).spec(10));
    r.tube(&[v(-24.0, 2.0, 3.0), v(-4.0, 0.0, 3.6), v(22.0, -3.0, 3.0)], 3.4, 2.4, pale);
    r.tube(&[v(-10.0, 6.0, 2.4), v(14.0, 9.0, 2.2)], 2.4, 1.8, pale);
    r.tube(&[v(-6.0, 0.0, 5.0), v(-9.0, -3.0, 11.0)], 1.2, 0.6, pale);
    r.tube(&[v(12.0, -2.0, 5.0), v(16.0, 1.0, 10.0)], 1.0, 0.5, m.wood_d);
    prop("plDriftwood", &r, 60, 32, 6)
}

/// Gebrochener Mast mit Rah, Tauwerk und Segelfetzen
fn broken_mast() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.cyl(v(0.0, 0.0, 0.0), 3.6, 3.6, 62.0, m.wood_d);
    r.tri(v(-3.6, 0.0, 62.0), v(3.6, 0.0, 66.0), v(0.0, 0.0, 74.0), m.wood_d);
    r.tube(&[v(-22.0, 0.0, 48.0), v(20.0, 0.0, 52.0)], 1.6, 1.4, m.wood);
    r.quad(v(-20.0, 1.0, 47.0), v(4.0, 1.0, 49.0), v(1.0, 2.0, 30.0), v(-16.0, 2.0, 34.0), m.tarp);
    r.tube(&[v(20.0, 0.0, 52.0), v(14.0, 6.0, 1.0)], 0.5, 0.5, m.rope);
    r.tube(&[v(-22.0, 0.0, 48.0), v(-12.0, 5.0, 1.0)], 0.5, 0.5, m.rope);
    r.ell(v(0.0, 2.0, 2.0), v(9.0, 6.0, 2.6), m.earth);
    prop("plMast", &r, 56, 84, 6)
}

/// Wrackteil: Rumpfstück mit Spanten (k 0, 1) bzw. aufragender Bug mit Galionsstumpf (Bow)
fn wreck(name: &str, k: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let hull = r.mat(mat(0x4E3826).pat(Pat::Planks(5.0)).spec(10));
    if k < 2 {
        let len = 40.0 + k as f32 * 12.0;
        r.ell(v(0.0, 0.0, 4.0), v(len, 14.0, 10.0), hull);
        r.ell(v(-4.0, -2.0, 11.0), v(len - 6.0, 10.0, 2.0), m.eye);
        for i in 0..6 {
            let x = -len * 0.7 + i as f32 * len * 0.28;
            r.tube(&[v(x, -12.0, 4.0), v(x, -10.0, 18.0 + (i % 3) as f32 * 4.0)], 1.6, 1.2, m.wood_d);
        }
        r.ell(v(len * 0.4, 8.0, 2.0), v(10.0, 5.0, 3.0), m.moss);
        prop_at(name, &r, 120, 70, 10, 60)
    } else {
        r.ell(v(10.0, 0.0, 6.0), v(48.0, 18.0, 14.0), hull);
        r.ell(v(4.0, -2.0, 16.0), v(42.0, 13.0, 2.4), m.eye);
        r.tube(&[v(52.0, 0.0, 10.0), v(64.0, 0.0, 40.0), v(68.0, 0.0, 70.0)], 7.0, 3.0, hull);
        r.tube(&[v(68.0, 0.0, 70.0), v(80.0, 0.0, 84.0)], 2.0, 1.0, m.wood_d);
        for i in 0..5 {
            let x = -30.0 + i as f32 * 16.0;
            r.tube(&[v(x, -16.0, 6.0), v(x + 2.0, -14.0, 34.0 + (i % 2) as f32 * 8.0)], 2.0, 1.4, m.wood_d);
        }
        r.cyl(v(-6.0, 0.0, 16.0), 3.0, 3.0, 40.0, m.wood_d);
        r.tube(&[v(-6.0, 0.0, 56.0), v(-26.0, 4.0, 18.0)], 0.6, 0.6, m.rope);
        prop_at(name, &r, 160, 128, 10, 71)
    }
}

/// Ruinenbogen aus Bruchstein, halb eingestürzt, mit Moos
fn ruin_arch() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    // linker Pfeiler beim Anker (x 26 von 96 px): im Rig bei −22
    let lx = -22.0;
    r.cube(v(lx, 0.0, 40.0), v(9.0, 8.0, 40.0), m.stone);
    r.cube(v(lx + 50.0, 0.0, 22.0), v(9.0, 8.0, 22.0), m.stone);
    let arc: Vec<V3> = (0..=8).map(|i| {
        let a = PI * i as f32 / 12.0;
        v(lx + 25.0 - a.cos() * 25.0, 0.0, 80.0 + a.sin() * 18.0)
    }).collect();
    r.tube(&arc, 7.0, 6.0, m.stone);
    for (x, z) in [(lx + 52.0, 46.0), (lx + 44.0, 52.0)] {
        r.ell(v(x, 2.0, z), v(5.0, 4.0, 4.0), m.stone_d);
    }
    for (x, y) in [(lx + 30.0, 10.0), (lx + 40.0, 14.0), (lx + 20.0, 12.0)] {
        r.ell(v(x, y, 2.5), v(4.0, 3.0, 2.5), m.stone_d);
    }
    r.ell(v(lx, 6.0, 70.0), v(8.0, 3.0, 6.0), m.moss);
    r.ell(v(lx + 50.0, 6.0, 38.0), v(7.0, 3.0, 5.0), m.moss);
    prop_at("plRuinArch", &r, 96, 128, 13, 26)
}

/// Pilzgruppe; `glow`: kalt leuchtende Hüte (Lichtquelle im Spiel)
fn mushrooms(name: &str, glow: bool) -> PropArt {
    let mut r = Rig::new();
    let cap = if glow { r.mat(mat(0x6AE0D0).glow(1.2).bias(0.3).soft()) } else { r.mat(mat(0x9A4A2A).pat(Pat::Spots(2.0)).spec(40)) };
    let stem = r.mat(mat(0xD8D0BC));
    for (i, (x, y, h)) in [(-8.0, 0.0, 9.0), (0.0, -2.0, 13.0), (7.0, 2.0, 7.0), (-3.0, 5.0, 5.0), (10.0, -3.0, 10.0)].iter().enumerate() {
        r.cyl(v(*x, *y, 0.0), 1.2, 1.2, *h, stem);
        let cr = 3.0 + (i % 3) as f32 * 1.2;
        r.ell(v(*x, *y, *h + 0.6), v(cr, cr * 0.8, cr * 0.5), cap);
    }
    prop(name, &r, 36, 28, 4)
}

/// Spinneneier: weiße, seidig umsponnene Kugeln in einem Nest
fn eggs() -> PropArt {
    let mut r = Rig::new();
    let silk = r.mat(mat(0xD4D6CC).pat(Pat::Stripes(2.0)).soft().bias(0.2));
    let egg = r.mat(mat(0xE6E2D0).spec(60));
    r.ell(v(0.0, 0.0, 2.0), v(14.0, 9.0, 3.0), silk);
    for (x, y, z) in [(-6.0, -2.0, 5.0), (0.0, -3.0, 6.0), (6.0, -1.0, 5.0), (-3.0, 3.0, 5.0), (4.0, 3.0, 5.0), (0.0, 0.0, 10.0)] {
        r.ell(v(x, y, z), v(3.4, 3.0, 3.6), egg);
    }
    prop("plEggs", &r, 36, 28, 4)
}

/// Umbenannte Kopie eines HD-Bilds (für PixelLab-Namen, die ein gleichartiges HD-Modell bekommen)
pub fn renamed(p: &PropArt, name: &str) -> PropArt {
    let mut o = PropArt::new(name, p.c.clone(), p.ax, p.ay).hd(p.k);
    o.overhead = p.overhead;
    o.frames = p.frames.clone();
    o
}

/// Alle HD-Comic-Requisiten von Stillwasser (Namen wie die Pixelfassungen, die sie ersetzen)
pub fn all() -> Vec<PropArt> {
    vec![
        torch(),
        lamppost(),
        bench(),
        table(),
        crates(),
        barrels(),
        well(),
        anchor_deco(),
        nets(),
        laundry(),
        bridge_post(),
        cannon(),
        flag(),
        skullpile(),
        ward_post(),
        stall(0),
        stall(1),
        grave(0),
        grave(1),
        open_grave(),
        buried(0),
        buried(1),
        rowboat(),
        fire_pit(),
        tavern(),
        gallows(0),
        gallows(1),
        gallows(2),
        gallows(3),
        gibbet(0),
        gibbet(1),
        coffin("coffinEmpty", false),
        coffin("coffinBones0", true),
        sit_dead(0),
        sit_dead(1),
        lying_skeleton(),
        driftwood(),
        broken_mast(),
        wreck("plWreckA", 0),
        wreck("plWreckB", 1),
        wreck("plWreckBow", 2),
        ruin_arch(),
        mushrooms("plMushrooms", false),
        mushrooms("plGlowShroom", true),
        eggs(),
    ]
}
