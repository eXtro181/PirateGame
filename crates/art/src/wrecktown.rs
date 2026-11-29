//! Wrackstadt des Prologs (Nutzerwahl 29.11.): Stillwasser ist aus gestrandeten Schiffen gebaut.
//! Die Kneipe liegt im Bauch einer gekenterten Galeone, die Häuser sind Bootshütten und
//! aufgestellte Heckkastelle, die Totenglocke hängt an einem Mast, die Galgenmauer ist eine
//! Palisade aus Rumpfplanken, am Galgenweg stehen Masten als Galgen, und die Spinne haust in der
//! Takelage eines riesigen Geisterschiffs, das in der Klippe steckt.

use crate::props::PropArt;
use crate::rig::*;
use std::f32::consts::PI;

struct M {
    hull: u16,
    plank: u16,
    wood: u16,
    pale: u16,
    iron: u16,
    brass: u16,
    cloth: u16,
    sail: u16,
    soot: u16,
    glass: u16,
    silk: u16,
    moss: u16,
}

fn mats(r: &mut Rig) -> M {
    M {
        hull: r.mat(mat(0x2C2018).pat(Pat::Planks(5.0)).spec(20)),
        plank: r.mat(mat(0x3E2C1C).pat(Pat::Planks(4.0))),
        wood: r.mat(mat(0x3A2616).pat(Pat::Grain)),
        pale: r.mat(mat(0x6A5A44).pat(Pat::Grain)),
        iron: r.mat(mat(0x26262C).spec(170)),
        brass: r.mat(mat(0x8A6A32).spec(200).bias(0.05)),
        cloth: r.mat(mat(0x4E3E2A).pat(Pat::Stripes(7.0))),
        sail: r.mat(mat(0x8C8270).bias(0.05)),
        soot: r.mat(mat(0x120E0C).soft()),
        glass: r.mat(mat(0xF0B860).glow(1.4).bias(0.35).soft()),
        silk: r.mat(mat(0xD6D8CC).spec(120).bias(0.2).soft()),
        moss: r.mat(mat(0x2E3A22).pat(Pat::Spots(3.0))),
    }
}

fn prop(name: &str, r: &Rig, w: i32, h: i32, foot: i32) -> PropArt {
    let c = render_oblique(r, 0.0, w, h, foot);
    PropArt::new(name, c, w / 2, h - foot)
}

/// Laterne an einem Haken: Bügel, Gehäuse, Flamme
fn lantern(r: &mut Rig, m: &M, p: V3) {
    r.tube(&[add(p, v(0.0, 0.0, 6.0)), p], 0.4, 0.4, m.iron);
    r.cube(add(p, v(0.0, 0.0, -3.0)), v(2.4, 2.4, 3.2), m.iron);
    r.ell(add(p, v(0.0, 0.6, -3.0)), v(1.9, 1.9, 2.6), m.glass);
}

/// Seepocken und Tang an einer Fläche
fn barnacles(r: &mut Rig, x0: f32, x1: f32, y: f32, z0: f32, z1: f32, seed: i32) {
    for i in 0..26 {
        let fx = ((i * 37 + seed * 13) % 100) as f32 / 100.0;
        let fz = ((i * 53 + seed * 7) % 100) as f32 / 100.0;
        let col = match i % 4 {
            0 => 0xB8B0A0,
            1 => 0x2E3A26,
            2 => 0x8E8676,
            _ => 0x3C4A2C,
        };
        r.dot(v(x0 + (x1 - x0) * fx, y, z0 + (z1 - z0) * fz * fz), col, 0.0, 1);
    }
}

/// Die Kneipe „Zur Letzten Flut“: eine gekenterte Galeone liegt kieloben auf dem Platz – langer
/// Plankenrumpf, Kiel als First, Vorder- und Achtersteven, das Ruderblatt ragt in die Luft, an
/// einer Seite ein Leck mit freiliegenden Spanten. Vorn ist ein Eingang in den Rumpf geschnitten:
/// Vorbau aus Planken, Tür, zwei Laternen, das Schild; Bullaugen leuchten warm.
pub fn wreck_tavern() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let dark = r.mat(mat(0x22180F).pat(Pat::Planks(6.0)).spec(25));
    r.part();
    let (l, b, h, cy) = (118.0, 46.0, 60.0, -30.0);
    r.clip(0.0, f32::MAX);
    r.ell(v(0.0, cy, 0.0), v(l, b, h), dark);
    r.noclip();
    // Plankengänge (Längsbänder) und Wale
    for k in 0..5 {
        let t = 0.18 + k as f32 * 0.17;
        let z = h * t;
        let rr = (1.0 - t * t).sqrt();
        let pts: Vec<V3> = (0..=12).map(|i| {
            let u = -1.0 + i as f32 / 6.0;
            let w = (1.0 - u * u).max(0.0).sqrt();
            v(u * l * rr * 0.98, cy + b * rr * w + 0.6, z)
        }).collect();
        r.tube(&pts, if k == 1 { 1.8 } else { 0.9 }, if k == 1 { 1.8 } else { 0.9 }, if k == 1 { m.wood } else { m.hull });
    }
    // Kiel als First, Steven an beiden Enden, Ruderblatt
    r.tube(&[v(-l + 24.0, cy, h - 3.0), v(0.0, cy, h + 3.0), v(l - 24.0, cy, h - 3.0)], 3.6, 3.6, m.wood);
    r.tube(&[v(-l - 10.0, cy, 2.0), v(-l - 2.0, cy, 34.0), v(-l + 26.0, cy, h - 4.0)], 4.2, 3.2, m.wood);
    r.tube(&[v(l + 10.0, cy, 2.0), v(l + 4.0, cy, 42.0), v(l - 24.0, cy, h - 3.0)], 4.2, 3.2, m.wood);
    r.cube_rot(v(l - 2.0, cy, h + 8.0), v(12.0, 2.0, 15.0), 0.35, 0.0, m.wood);
    // Leck mit Spanten (rechts vorn)
    r.ell(v(66.0, cy + b * 0.72, 30.0), v(20.0, 2.0, 16.0), m.soot);
    for k in 0..4 {
        let x = 52.0 + k as f32 * 9.0;
        r.tube(&[v(x, cy + b * 0.62, 16.0), v(x + 1.0, cy + b * 0.82, 30.0), v(x, cy + b * 0.6, 46.0)], 1.6, 1.4, m.pale);
    }
    // gebrochene Maststümpfe ragen unter dem Rumpf hervor
    r.tube(&[v(-40.0, cy - 10.0, 3.0), v(-78.0, cy - 58.0, 2.0)], 3.2, 2.6, m.wood);
    r.tube(&[v(30.0, cy - 6.0, 3.0), v(70.0, cy - 64.0, 2.0)], 2.8, 2.2, m.wood);
    // Vorbau: zwei Pfosten, Sturz, kleines Plankendach, dunkle Tür, Stufe
    let y = 22.0;
    r.cube(v(0.0, 13.0, 17.0), v(13.0, 2.0, 17.0), m.soot);
    r.cube(v(0.0, 14.5, 16.0), v(11.0, 0.8, 15.5), m.plank);
    r.dot(v(7.0, 15.6, 15.0), 0xC9A04A, 0.0, 1);
    for sx in [-16.0f32, 16.0] {
        r.cube(v(sx, y, 19.0), v(2.4, 2.4, 19.0), m.wood);
    }
    r.cube(v(0.0, y, 39.0), v(20.0, 3.0, 2.2), m.wood);
    r.cube_rot(v(0.0, y + 3.0, 43.0), v(22.0, 8.0, 1.2), -0.32, 0.0, m.plank);
    r.cube(v(0.0, y + 6.0, 1.0), v(15.0, 5.0, 1.0), m.pale);
    for sx in [-21.0f32, 21.0] {
        lantern(&mut r, &m, v(sx, y + 2.0, 36.0));
    }
    // Schild an einer Stange: ein Krug über Wellen
    r.tube(&[v(20.0, y + 1.0, 41.0), v(36.0, y + 1.0, 41.0)], 0.7, 0.7, m.iron);
    r.cube(v(32.0, y + 1.2, 33.0), v(6.0, 0.8, 5.0), m.pale);
    r.dot(v(32.0, y + 2.2, 34.0), 0xD8B060, 0.6, 2);
    // Bullaugen leuchten warm
    for (x, z) in [(-80.0f32, 22.0f32), (-56.0, 30.0), (-32.0, 34.0), (36.0, 34.0), (92.0, 18.0)] {
        let u = x / l;
        let rr = (1.0 - (z / h).powi(2)).sqrt();
        let fy = cy + b * rr * (1.0 - u * u / (rr * rr)).max(0.0).sqrt() + 0.4;
        r.ell(v(x, fy, z), v(4.0, 1.0, 4.0), m.brass);
        r.ell(v(x, fy + 0.6, z), v(2.8, 0.8, 2.8), m.glass);
    }
    barnacles(&mut r, -l * 0.9, l * 0.9, cy + b + 0.6, 1.0, 16.0, 3);
    r.cube(v(0.0, cy + b - 4.0, 1.0), v(l * 0.9, 6.0, 1.0), m.moss);
    // Ofenrohr aus dem Rumpf
    r.cyl(v(-20.0, cy - 8.0, h - 6.0), 2.8, 2.8, 20.0, m.iron);
    prop("wreckTavern", &r, 320, 220, 36).shadow(126.0, 20.0).boxc(118.0, 36.0).light(0.0, 30.0, 34.0, 200.0, [1.6, 0.9, 0.4], 0.25).overhead(120)
}

/// Bootshütte: Plankenwände, darüber ein kieloben liegendes Boot als Dach; Variante 1 mit
/// geflicktem Segeltuch und einem Netz an der Wand.
pub fn boat_house(seed: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    let (w, d, h) = (44.0, 26.0, 30.0);
    r.cube(v(0.0, -d * 0.5, h * 0.5), v(w, d * 0.5, h * 0.5), m.plank);
    // Tür und Fenster vorn
    r.cube(v(-14.0, 0.4, 13.0), v(7.0, 0.8, 13.0), m.soot);
    r.cube(v(-14.0, 1.0, 13.0), v(6.0, 0.6, 12.0), m.wood);
    r.cube(v(16.0, 0.6, 18.0), v(7.0, 0.8, 5.0), m.glass);
    r.cube(v(16.0, 1.2, 18.0), v(8.0, 0.4, 0.6), m.wood);
    r.cube(v(16.0, 1.2, 18.0), v(0.6, 0.4, 5.6), m.wood);
    // das Bootsdach: halbes Ellipsoid, Kiel als Firstbalken, Spanten-Enden vorn
    r.clip(h - 1.0, f32::MAX);
    r.ell(v(0.0, -d * 0.5, h - 1.0), v(w + 8.0, d * 0.5 + 6.0, 20.0), m.hull);
    r.noclip();
    r.tube(&[v(-w - 10.0, -d * 0.5, h + 2.0), v(0.0, -d * 0.5, h + 21.0), v(w + 10.0, -d * 0.5, h + 2.0)], 2.2, 2.2, m.wood);
    if seed % 2 == 1 {
        // geflicktes Segeltuch über einem Loch im Rumpf, Netz an der Wand
        r.cube_rot(v(10.0, -6.0, h + 14.0), v(14.0, 10.0, 0.8), -0.5, 0.2, m.sail);
        for k in 0..6 {
            let x = -40.0 + k as f32 * 5.0;
            r.tube(&[v(x, 0.8, 26.0), v(x + 2.0, 0.8, 6.0)], 0.3, 0.3, m.pale);
        }
        r.tube(&[v(-41.0, 0.8, 20.0), v(-14.0, 0.8, 20.0)], 0.3, 0.3, m.pale);
    } else {
        lantern(&mut r, &m, v(4.0, 2.0, 27.0));
        r.cyl(v(-28.0, -16.0, h + 12.0), 2.0, 2.0, 14.0, m.iron);
    }
    barnacles(&mut r, -w, w, 0.6, 1.0, 10.0, seed as i32);
    let light = if seed % 2 == 0 { [1.3, 0.8, 0.4] } else { [1.1, 0.7, 0.35] };
    prop(&format!("boatHouse{seed}"), &r, 150, 120, 14).shadow(52.0, 10.0).boxc(46.0, 28.0).light(16.0, 6.0, 18.0, 110.0, light, 0.2)
}

/// Aufgestelltes Heckkastell: das Hinterschiff einer Galeone steht leicht schief im Schlamm –
/// Galeriefenster, Balkon, Hecklaternen, geschnitzte Zierleisten.
pub fn stern_house(seed: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    let tilt = if seed % 2 == 0 { 0.07 } else { -0.06 };
    let mk = r.mark();
    let (w, d, h) = (34.0, 24.0, 64.0);
    r.cube(v(0.0, -d * 0.5, h * 0.5), v(w, d * 0.5, h * 0.5), m.hull);
    // schräges Dach (ehemaliges Achterdeck) mit Reling
    r.cube_rot(v(0.0, -d * 0.5, h + 4.0), v(w + 3.0, d * 0.5 + 3.0, 2.0), 0.12, 0.0, m.plank);
    for k in 0..9 {
        let x = -w + k as f32 * (w / 4.0);
        r.cube(v(x, 1.0, h + 9.0), v(0.8, 0.8, 4.0), m.wood);
    }
    r.cube(v(0.0, 1.0, h + 13.0), v(w, 1.0, 0.8), m.wood);
    // zwei Reihen Galeriefenster
    for (row, z) in [(0, 42.0f32), (1, 26.0)] {
        for k in 0..4 {
            let x = -24.0 + k as f32 * 16.0;
            let lit = (k + row + seed as usize) % 3 != 0;
            r.cube(v(x, 0.5, z), v(5.0, 0.8, 5.5), if lit { m.glass } else { m.soot });
            r.cube(v(x, 1.0, z), v(5.6, 0.4, 0.5), m.brass);
        }
    }
    // Balkon und Tür
    r.cube(v(0.0, 6.0, 33.0), v(24.0, 6.0, 1.0), m.plank);
    for k in 0..7 {
        r.cube(v(-22.0 + k as f32 * 7.3, 11.0, 37.0), v(0.6, 0.6, 4.0), m.wood);
    }
    r.cube(v(0.0, 0.6, 9.0), v(7.0, 0.8, 9.0), m.soot);
    r.cube(v(0.0, 1.0, 9.0), v(6.0, 0.6, 8.5), m.wood);
    // Zierleisten
    r.cube(v(0.0, 0.8, 56.0), v(w, 1.0, 1.2), m.brass);
    r.cube(v(0.0, 0.8, 18.0), v(w, 1.0, 0.8), m.brass);
    r.rotate_since(mk, 0, tilt * 0.4, v(0.0, 0.0, 0.0));
    r.rotate_since(mk, 1, tilt, v(0.0, 0.0, 0.0));
    for sx in [-w - 3.0, w + 3.0] {
        lantern(&mut r, &m, v(sx, 2.0, 58.0));
    }
    barnacles(&mut r, -w, w, 1.2, 1.0, 14.0, seed as i32 + 5);
    prop(&format!("sternHouse{seed}"), &r, 130, 150, 12).shadow(40.0, 10.0).boxc(36.0, 26.0).light(0.0, 6.0, 40.0, 130.0, [1.4, 0.85, 0.4], 0.22).overhead(80)
}

/// Glockenmast: ein schief im Boden steckender Schiffsmast mit Rah und Krähennest; an der Rah
/// hängt die Totenglocke von Stillwasser.
pub fn bell_mast() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    let lean = 6.0;
    r.cyl(v(0.0, 0.0, 0.0), 7.0, 7.0, 6.0, m.pale);
    r.tube(&[v(0.0, 0.0, 4.0), v(lean, 0.0, 150.0)], 3.4, 2.4, m.wood);
    for z in [30.0f32, 70.0, 110.0] {
        let x = lean * z / 150.0;
        r.cyl(v(x, 0.0, z), 3.6, 3.6, 2.0, m.iron);
    }
    // Rah, Krähennest
    r.tube(&[v(-30.0, 0.0, 118.0), v(36.0, 0.0, 122.0)], 1.6, 1.4, m.wood);
    r.cyl(v(lean * 0.86, 0.0, 128.0), 7.0, 7.0, 6.0, m.plank);
    // Glocke an der Rah, Seil zum Boden
    let b = v(28.0, 0.0, 92.0);
    r.tube(&[v(28.0, 0.0, 121.0), add(b, v(0.0, 0.0, 10.0))], 0.6, 0.6, m.iron);
    r.clip(b[2] - 9.0, f32::MAX);
    r.ell(b, v(8.0, 8.0, 10.0), m.brass);
    r.noclip();
    r.cyl(add(b, v(0.0, 0.0, -10.0)), 9.0, 9.0, 1.6, m.brass);
    r.ell(add(b, v(0.0, 0.0, -12.0)), v(1.6, 1.6, 2.0), m.iron);
    r.tube(&[add(b, v(0.0, 0.0, -12.0)), v(30.0, 4.0, 40.0), v(34.0, 8.0, 2.0)], 0.5, 0.5, m.pale);
    // Wanten zum Boden, Tang und Seepocken am Fuß
    for s in [-1.0f32, 1.0] {
        r.tube(&[v(lean * 0.8, 0.0, 120.0), v(s * 26.0, 4.0, 2.0)], 0.4, 0.4, m.pale);
    }
    lantern(&mut r, &m, v(-26.0, 0.0, 116.0));
    barnacles(&mut r, -6.0, 6.0, 3.6, 2.0, 30.0, 9);
    prop("bellMast", &r, 110, 190, 10).shadow(16.0, 6.0).circle(8.0).light(-26.0, 0.0, 110.0, 120.0, [1.2, 0.75, 0.4], 0.25)
}

/// Palisade aus Rumpfplanken zwischen zwei Spanten (90 px, lückenlos aneinander zu setzen).
pub fn wreck_wall(seed: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    let mut x = -45.0;
    let mut k = 0;
    while x < 45.0 {
        let hgt = 58.0 + ((k * 37 + seed as i32 * 11) % 17) as f32;
        let tilt = (((k * 19 + seed as i32 * 5) % 7) as f32 - 3.0) * 0.012;
        let mat = if (k + seed as i32) % 5 == 0 { m.pale } else { m.hull };
        r.cube_rot(v(x + 3.0, -4.0, hgt * 0.5), v(3.1, 3.0, hgt * 0.5), tilt, 0.0, mat);
        // zugespitzte Enden
        r.spike(v(x + 3.0, -4.0, hgt - 1.0), v(x + 3.0, -4.0, hgt + 6.0), 3.0, mat);
        x += 6.4;
        k += 1;
    }
    // zwei Spanten als Stützen, Querbalken mit Eisennägeln
    for sx in [-30.0f32, 30.0] {
        r.tube(&[v(sx, 4.0, 2.0), v(sx + 2.0, 2.0, 30.0), v(sx, -2.0, 62.0)], 2.6, 2.0, m.pale);
    }
    for z in [18.0f32, 44.0] {
        r.cube(v(0.0, -0.6, z), v(46.0, 1.4, 2.4), m.wood);
        for i in 0..8 {
            r.dot(v(-40.0 + i as f32 * 11.4, 0.9, z), 0x1A1A20, 0.0, 1);
        }
    }
    if seed % 2 == 1 {
        r.cube_rot(v(-8.0, 0.2, 30.0), v(10.0, 0.4, 8.0), 0.0, 0.3, m.sail);
    }
    barnacles(&mut r, -44.0, 44.0, 0.6, 1.0, 20.0, seed as i32 + 2);
    r.cube(v(0.0, -2.0, 1.0), v(46.0, 6.0, 1.0), m.moss);
    prop(&format!("wreckWall{seed}"), &r, 110, 110, 10).shadow(46.0, 6.0).boxc(45.0, 10.0)
}

/// Mastpfosten am Galgentor: ein dicker, oben abgebrochener Mast mit Eisenbändern, Schädel und Laterne.
pub fn mast_post() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    r.cyl(v(0.0, 0.0, 0.0), 12.0, 12.0, 8.0, m.pale);
    r.cyl(v(0.0, 0.0, 6.0), 8.0, 8.0, 92.0, m.wood);
    r.spike(v(0.0, 0.0, 96.0), v(2.0, 0.0, 106.0), 7.0, m.wood);
    for z in [20.0f32, 52.0, 84.0] {
        r.cyl(v(0.0, 0.0, z), 8.6, 8.6, 2.6, m.iron);
    }
    r.ball(v(0.0, 7.0, 70.0), 4.2, m.pale);
    r.dot(v(-1.6, 10.8, 71.0), 0x0A0808, 0.0, 1);
    r.dot(v(1.6, 10.8, 71.0), 0x0A0808, 0.0, 1);
    r.tube(&[v(0.0, 6.0, 90.0), v(0.0, 14.0, 90.0)], 0.6, 0.6, m.iron);
    lantern(&mut r, &m, v(0.0, 14.0, 88.0));
    barnacles(&mut r, -8.0, 8.0, 8.2, 2.0, 40.0, 4);
    prop("mastPost", &r, 60, 140, 10).shadow(14.0, 6.0).circle(13.0).light(0.0, 14.0, 82.0, 130.0, [1.4, 0.8, 0.35], 0.25)
}

/// Mastgalgen am Galgenweg: ein schiefer Mast mit Rah; Variante 0 mit einem Gehängten in
/// Segeltuch, Variante 1 nur ein ausgefranster Strick (dort fiel der Gehenkte herab).
pub fn mast_gallows(seed: u32) -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    let lean = if seed % 2 == 0 { -8.0 } else { 7.0 };
    r.cyl(v(0.0, 0.0, 0.0), 6.0, 6.0, 4.0, m.pale);
    r.tube(&[v(0.0, 0.0, 2.0), v(lean, 0.0, 120.0)], 3.0, 2.2, m.wood);
    let top = v(lean * 0.9, 0.0, 108.0);
    r.tube(&[add(top, v(-6.0, 0.0, 0.0)), add(top, v(40.0, 0.0, 4.0))], 1.6, 1.4, m.wood);
    r.tube(&[add(top, v(0.0, 0.0, -20.0)), add(top, v(22.0, 0.0, 3.0))], 1.0, 1.0, m.wood);
    let hook = add(top, v(34.0, 0.0, 3.0));
    if seed % 2 == 0 {
        let body = add(hook, v(0.0, 0.0, -46.0));
        r.tube(&[hook, add(body, v(0.0, 0.0, 16.0))], 0.5, 0.5, m.pale);
        r.ell(body, v(5.0, 4.0, 14.0), m.cloth);
        r.ball(add(body, v(0.0, 0.0, 16.0)), 4.0, m.pale);
        r.tube(&[add(body, v(-2.0, 0.0, -12.0)), add(body, v(-2.5, 0.5, -24.0))], 1.4, 1.0, m.cloth);
        r.tube(&[add(body, v(2.0, 0.0, -12.0)), add(body, v(2.5, 0.5, -23.0))], 1.4, 1.0, m.cloth);
    } else {
        r.tube(&[hook, add(hook, v(1.0, 0.0, -18.0)), add(hook, v(3.0, 0.0, -24.0))], 0.6, 0.4, m.pale);
        r.tube(&[add(hook, v(3.0, 0.0, -24.0)), add(hook, v(5.0, 0.0, -27.0))], 0.4, 0.2, m.silk);
    }
    barnacles(&mut r, -5.0, 5.0, 3.0, 2.0, 24.0, seed as i32 + 8);
    prop(&format!("mastGallows{seed}"), &r, 110, 170, 10).shadow(12.0, 5.0).circle(7.0)
}

/// Spanten in der Kneipe: gebogene Rumpfrippen an der Wand (Innenraum im Schiffsbauch).
pub fn belly_rib() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    r.part();
    r.tube(&[v(0.0, 2.0, 0.0), v(2.0, 0.0, 30.0), v(0.0, -6.0, 62.0), v(-4.0, -14.0, 84.0)], 3.2, 2.6, m.wood);
    for z in [16.0f32, 44.0] {
        r.dot(v(1.6, 4.4, z), 0x1A1A20, 0.0, 1);
    }
    prop("bellyRib", &r, 40, 110, 6).circle(4.0)
}

/// Bullauge an der Kneipenwand: Messingring, dahinter grünes, dunkles Wasser.
pub fn porthole() -> PropArt {
    let mut r = Rig::new();
    let m = mats(&mut r);
    let sea = r.mat(mat(0x1E5A54).glow(0.6).bias(0.2).soft());
    r.part();
    r.ell(v(0.0, 0.0, 30.0), v(7.0, 1.0, 7.0), m.brass);
    r.ell(v(0.0, 0.8, 30.0), v(5.4, 0.6, 5.4), sea);
    for k in 0..6 {
        let a = k as f32 * PI / 3.0;
        r.dot(v(a.cos() * 6.2, 1.2, 30.0 + a.sin() * 6.2), 0x3A2A18, 0.0, 1);
    }
    prop("porthole", &r, 30, 50, 4).light(0.0, 4.0, 30.0, 60.0, [0.2, 0.55, 0.5], 0.1)
}

/// Geisterschiff in der Klippe: ein riesiger Rumpf steckt mit dem Heck im Fels, der Bug ragt
/// über den Abgrund; zerfetzte Segel, die Takelage voller Spinnenseide.
pub fn ghost_ship() -> PropArt {
    let mut r = crate::ships::ship_rig("ice");
    // breitseits im Bild, das Heck steckt im Fels (unter der Kante abgeschnitten), der Bug ragt
    // schräg nach oben rechts
    r.rotate(2, PI * 0.5, v(0.0, 0.0, 0.0));
    r.rotate(1, -0.55, v(0.0, 0.0, 0.0));
    r.scale(2.3);
    r.shift(v(30.0, 0.0, 30.0));
    r.water = Some(0.0);
    r.dim(0.95);
    let m = mats(&mut r);
    r.part();
    // Spinnenseide zwischen Masten, Rumpf und Fels
    let anchors = [
        (v(-70.0, -40.0, 160.0), v(60.0, 10.0, 210.0)),
        (v(-90.0, -20.0, 60.0), v(-20.0, 30.0, 190.0)),
        (v(80.0, -30.0, 50.0), v(30.0, 20.0, 230.0)),
        (v(-40.0, 40.0, 20.0), v(50.0, 40.0, 120.0)),
        (v(-100.0, 0.0, 120.0), v(100.0, 0.0, 150.0)),
        (v(-60.0, 20.0, 230.0), v(70.0, 20.0, 100.0)),
    ];
    for (a, b) in anchors {
        let mid = add(mulv(add(a, b), 0.5), v(0.0, 4.0, -14.0));
        r.tube(&[a, mid, b], 0.5, 0.5, m.silk);
    }
    // Kokons in der Takelage
    for p in [v(-30.0, 10.0, 170.0), v(40.0, 14.0, 140.0), v(-6.0, 20.0, 200.0)] {
        r.ell(p, v(5.0, 5.0, 11.0), m.silk);
    }
    prop("ghostShip", &r, 420, 460, 120).light(0.0, 20.0, 160.0, 260.0, [0.45, 0.8, 0.85], 0.15).overhead(190)
}
