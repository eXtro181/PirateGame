//! Waldstil nach dem Video des Nutzers (1.12.): sattes, malerisches Pixel-Grün in grober Rasterung
//! (jedes Bildpixel wird 2 × 2 Weltpixel groß, wie im Vorbild). Bäume mit Kronen aus vielen
//! Büscheln (Licht oben links, dunkle Unterseite, Herbstgold dazwischen), Birken mit weißem
//! Stamm, dunkle Bäume, Palmen, runde Büsche, Farne, Grasbüschel, Blumen, Rohrkolben, Seerosen,
//! bemooste Steine, Baumstümpfe. Dunkle Varianten (`dark = true`) für La Isla Oscura.

use crate::canvas::Canvas;
use crate::color::*;
use crate::flora::roots;
use crate::noise::*;
use crate::props::PropArt;

/// Farbrampen (dunkel → hell) aus dem Vorbild
pub fn leaf() -> Vec<Rgba> {
    pal(&[0x111B15, 0x18281B, 0x233822, 0x324A28, 0x46602E, 0x5E7836])
}
pub fn leaf_dark() -> Vec<Rgba> {
    pal(&[0x0C1818, 0x122422, 0x19322C, 0x234236, 0x2F5440, 0x42664C])
}
pub fn gold() -> Vec<Rgba> {
    pal(&[0x28240F, 0x403A16, 0x5C521E, 0x7E6E28, 0xA68C32, 0xC8AC46])
}
pub fn orange() -> Vec<Rgba> {
    pal(&[0x36220F, 0x563614, 0x7A501C, 0x9C6A26, 0xBC8832, 0xD6A646])
}
pub fn birch_leaf() -> Vec<Rgba> {
    pal(&[0x1C2E1E, 0x2A4224, 0x3A5A2A, 0x507232, 0x6A8C3E, 0x8AA650])
}
pub fn bark() -> Vec<Rgba> {
    pal(&[0x22140C, 0x352214, 0x4C321C, 0x664428, 0x805A36, 0x9A7448])
}
pub fn birch_bark() -> Vec<Rgba> {
    pal(&[0x2A2A2C, 0x585856, 0x949288, 0xC0BCB0, 0xDCD8CC, 0xF0EEE6])
}
/// tote, aschgraue Blätter (La Isla Oscura)
pub fn leaf_dead() -> Vec<Rgba> {
    pal(&[0x14141A, 0x1E1E26, 0x2A2A32, 0x383A40, 0x4A4C50, 0x5E6264])
}
pub fn bark_dead() -> Vec<Rgba> {
    pal(&[0x100E12, 0x1A171C, 0x262228, 0x342E34, 0x443C42, 0x564C52])
}
pub fn moss() -> Vec<Rgba> {
    pal(&[0x1E3020, 0x2A4226, 0x3A582C, 0x4E7032, 0x668A3C, 0x84A44C])
}
pub fn stone() -> Vec<Rgba> {
    pal(&[0x1E2224, 0x2C3234, 0x3C4244, 0x4E5454, 0x646A66, 0x7E8278])
}

/// Grobe Rasterung: jedes Pixel wird zu 2 × 2 (Relief und Höhe mit)
pub fn up2(c: &Canvas) -> Canvas {
    let mut o = Canvas::new(c.w * 2, c.h * 2);
    o.standing = c.standing;
    for y in 0..c.h {
        for x in 0..c.w {
            let i = c.idx(x, y);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let j = o.idx(x * 2 + dx, y * 2 + dy);
                o.col[j] = c.col[i];
                o.rel[j] = c.rel[i] * 2.0;
                o.emi[j] = c.emi[i];
                o.up[j] = c.up[i];
                o.ev[j] = if c.ev[i] < 0.0 { -1.0 } else { c.ev[i] * 2.0 };
            }
        }
    }
    o
}

/// Ein Laubbüschel wie im Vorbild: unregelmäßiger Klumpen aus einigen Kreisen mit ausgefranstem
/// Rand, je Pixel Blattrauschen; hell oben links, dunkle Unterkante; Lichtsprenkel in `accent`
#[allow(clippy::too_many_arguments)]
fn cluster(c: &mut Canvas, cx: f32, cy: f32, r: f32, p: &[Rgba], accent: Option<&[Rgba]>, acc_k: f32, seed: i32, rel: f32) {
    let k = 3 + (h01(seed, 1, 2) * 3.0) as i32;
    let subs: Vec<(f32, f32, f32)> = (0..k)
        .map(|i| {
            let a = h01(i, seed, 3) * std::f32::consts::TAU;
            let d = r * 0.42 * h01(i, seed, 4);
            (cx + a.cos() * d, cy + a.sin() * d * 0.8, r * (0.52 + 0.26 * h01(i, seed, 5)))
        })
        .collect();
    let inside = |x: i32, y: i32| -> bool {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        subs.iter().any(|&(sx, sy, sr)| ((fx - sx).powi(2) + ((fy - sy) / 0.86).powi(2)).sqrt() < sr * (0.8 + h01(x, y, seed + 11) * 0.38))
    };
    let (x0, x1) = ((cx - r * 1.4) as i32, (cx + r * 1.4) as i32 + 1);
    let (y0, y1) = ((cy - r * 1.3) as i32, (cy + r * 1.3) as i32 + 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            if !inside(x, y) {
                continue;
            }
            let (dx, dy) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r);
            // Blätter als versetzte Zellen (3 × 2 px): je Blatt ein eigener Ton, oben heller
            let row = y.rem_euclid(2);
            let (lx, ly) = ((x + (y.div_euclid(2) & 1)).div_euclid(2), y.div_euclid(2));
            let leafn = h01(lx, ly, seed + 7) - 0.5 + (h01(x, y, seed + 9) - 0.5) * 0.5;
            let l = -dx * 0.5 - dy * 0.8 + 0.08 + leafn * 0.62 + if row == 0 { 0.05 } else { -0.05 };
            let mut i = if l > 0.6 && row == 0 { 5 } else if l > 0.28 { 4 } else if l > -0.04 { 3 } else if l > -0.4 { 2 } else { 1 };
            // Unterkante im Schatten, ganz oben ein Lichtsaum
            if !inside(x, y + 1) {
                i = i.min(1);
            } else if !inside(x, y - 1) && dy < -0.2 {
                i = (i + 1).min(5);
            }
            let mut col = p[i];
            if let Some(ac) = accent {
                if i >= 3 && h01(lx, ly, seed + 13) < acc_k {
                    col = ac[(i + 1).min(5) - 1];
                }
            }
            c.put(x, y, col, rel + (1.0 - dx * dx - dy * dy).max(0.0).sqrt() * r * 0.5);
        }
    }
}

/// Krone wie im Vorbild: erst die dunkle Masse (Lücken zwischen den Büscheln bleiben dunkel),
/// dann viele unregelmäßige Büschel von hinten (oben) nach vorn (unten); `pals` = Rampen nach
/// Gewicht, `accent` = Herbstgold als Lichtsprenkel
#[allow(clippy::too_many_arguments)]
fn crown(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, pals: &[(&[Rgba], f32)], seed: i32, count: i32, size: f32) {
    crown_acc(c, cx, cy, rx, ry, pals, None, 0.0, seed, count, size);
}

#[allow(clippy::too_many_arguments)]
fn crown_acc(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, pals: &[(&[Rgba], f32)], accent: Option<&[Rgba]>, acc_k: f32, seed: i32, count: i32, size: f32) {
    let total: f32 = pals.iter().map(|p| p.1).sum();
    let pick_pal = |i: i32| -> &[Rgba] {
        let mut r = h01(i, seed, 21) * total;
        for (p, w) in pals {
            if r < *w {
                return p;
            }
            r -= w;
        }
        pals[0].0
    };
    // dunkle Masse
    let base = pals[0].0;
    for y in (cy - ry - 2.0) as i32..=(cy + ry + 2.0) as i32 {
        for x in (cx - rx - 2.0) as i32..=(cx + rx + 2.0) as i32 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / (rx * 0.9), (y as f32 + 0.5 - cy) / (ry * 0.88));
            if dx * dx + dy * dy < 1.0 - h01(x, y, seed + 3) * 0.08 {
                c.put(x, y, if h01(x, y, seed + 5) < 0.2 { base[1] } else { base[0] }, 2.0);
            }
        }
    }
    let mut pts: Vec<(f32, f32, f32, i32)> = Vec::new();
    let ring = (count as f32 * 0.45) as i32;
    for i in 0..ring {
        let a = i as f32 / ring as f32 * std::f32::consts::TAU + h01(i, seed, 4) * 0.4;
        let r = size * (0.8 + h01(i, seed, 5) * 0.45);
        pts.push((cx + a.cos() * (rx - r * 0.6), cy + a.sin() * (ry - r * 0.55), r, i));
    }
    for i in 0..count - ring {
        let a = h01(i, seed, 6) * std::f32::consts::TAU;
        let d = h01(i, seed, 7).sqrt() * 0.7;
        let r = size * (0.8 + h01(i, seed, 8) * 0.5);
        pts.push((cx + a.cos() * rx * d, cy + a.sin() * ry * d, r, ring + i));
    }
    pts.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    for &(x, y, r, i) in &pts {
        let rel_y = (y - cy) / ry;
        cluster(c, x, y, r, pick_pal(i), accent, acc_k, seed * 100 + i, 3.0 + (1.0 - rel_y) * 4.0);
    }
}

/// Stamm als Röhre (Rinde mit Lichtkante links), unten verbreitert
fn stem(c: &mut Canvas, x: f32, foot: f32, top: f32, w: f32, p: &[Rgba], seed: i32, lean: f32) {
    let path: Vec<(f32, f32)> = (0..=10)
        .map(|i| {
            let t = i as f32 / 10.0;
            (x + lean * t * t + (t * 3.0 + seed as f32).sin() * 0.6, foot + (top - foot) * t)
        })
        .collect();
    c.tube(&path, w, w * 0.6, p, 0.6, 0.0);
}

fn tree_art(name: &str, c: Canvas, foot: i32, crown_bottom: i32, trunk_r: f32) -> PropArt {
    let o = up2(&c);
    let (ax, ay) = (o.w / 2, foot * 2);
    let mut pa = PropArt::new(name, o, ax, ay).shadow(c.w as f32 * 0.62, 10.0).circle(trunk_r).sway(16);
    pa.overhead = Some(crown_bottom * 2);
    pa
}

/// Breiter Laubbaum (Eiche) mit runder Büschelkrone; `autumn` = Anteil Herbstgold (0..1),
/// `dark` = tote, aschgraue Variante
pub fn oak(name: &str, seed: i32, autumn: f32, dark: bool) -> PropArt {
    let (w, h) = (92, 76);
    let mut c = Canvas::new(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 4;
    let (lf, bk) = if dark { (leaf_dead(), bark_dead()) } else { (leaf(), bark()) };
    let (g, o) = (gold(), orange());
    let ccy = 32.0;
    roots(&mut c, cx, foot as f32, 8.0, &bk, 5, seed);
    stem(&mut c, cx, foot as f32, ccy + 8.0, 7.0, &bk, seed, (h01(seed, 3, 1) - 0.5) * 4.0);
    // Äste in die Krone
    for s in [-1.0f32, 1.0] {
        let path: Vec<(f32, f32)> = (0..=6).map(|i| {
            let t = i as f32 / 6.0;
            (cx + s * t * 16.0, ccy + 22.0 - t * 12.0 - t * t * 4.0)
        }).collect();
        c.tube(&path, 2.6, 1.2, &bk, 0.5, 1.0);
    }
    let mut pals: Vec<(&[Rgba], f32)> = vec![(&lf, 1.0 - autumn * 0.6)];
    if !dark && autumn > 0.4 {
        pals.push((&g, autumn * 0.45));
        pals.push((&o, autumn * 0.15));
    }
    let acc = if dark || autumn <= 0.0 { None } else { Some(&g[..]) };
    crown_acc(&mut c, cx, ccy, 40.0, 26.0, &pals, acc, autumn * 0.55, seed, 30, 7.5);
    c.outline(true, 0.95);
    tree_art(name, c, foot, (ccy + 22.0) as i32, 6.0)
}

/// Birke: schlanker weißer Stamm mit schwarzen Querrissen, lockere hellgrüne Krone
pub fn birch(name: &str, seed: i32) -> PropArt {
    let (w, h) = (58, 100);
    let mut c = Canvas::new(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 4;
    let bb = birch_bark();
    let lean = (h01(seed, 5, 1) - 0.5) * 8.0;
    stem(&mut c, cx, foot as f32, 18.0, 4.0, &bb, seed, lean);
    // schwarze Querrisse
    for i in 0..14 {
        let t = 0.08 + h01(i, seed, 2) * 0.82;
        let y = foot as f32 + (18.0 - foot as f32) * t;
        let x = cx + lean * t * t;
        let len = 1 + (h01(i, seed, 3) * 3.0) as i32;
        for k in 0..len {
            let xx = (x - 2.0 + h01(i, seed, 4) * 2.0) as i32 + k;
            if c.a(xx, y as i32) > 0 {
                c.set(xx, y as i32, hex(0x1A1A1C));
            }
        }
    }
    let bl = birch_leaf();
    let g = gold();
    crown(&mut c, cx + lean * 0.7, 30.0, 22.0, 24.0, &[(&bl, 0.85), (&g, 0.15)], seed, 14, 7.5);
    c.outline(true, 0.9);
    tree_art(name, c, foot, 52, 4.0)
}

/// Dunkler Baum: hoch, aus übereinander gestaffelten Büschelringen, nach oben schmaler
pub fn dark_tree(name: &str, seed: i32, dead: bool) -> PropArt {
    let (w, h) = (66, 100);
    let mut c = Canvas::new(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 4;
    let (lf, bk) = if dead { (leaf_dead(), bark_dead()) } else { (leaf_dark(), bark()) };
    roots(&mut c, cx, foot as f32, 7.0, &bk, 4, seed);
    stem(&mut c, cx, foot as f32, 30.0, 4.5, &bk, seed, 0.0);
    for (k, (yy, rx, ry)) in [(64.0f32, 28.0f32, 13.0f32), (48.0, 24.0, 13.0), (33.0, 19.0, 12.0), (20.0, 13.0, 10.0)].into_iter().enumerate() {
        crown(&mut c, cx, yy, rx, ry, &[(&lf, 1.0)], seed + k as i32 * 17, 9, 7.0 - k as f32 * 0.6);
    }
    c.outline(true, 0.9);
    tree_art(name, c, foot, 76, 5.0)
}

/// Palme: geschwungener Ringstamm, Kokosnüsse, gefiederte Wedel in den Farben des Vorbilds
pub fn palm(name: &str, seed: i32) -> PropArt {
    let (w, h) = (70, 90);
    let mut c = Canvas::new(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 3;
    let wood = bark();
    let lean = if seed % 2 == 0 { 1.0 } else { -1.0 };
    let path: Vec<(f32, f32)> = (0..=12).map(|i| {
        let t = i as f32 / 12.0;
        (cx + lean * t * t * 12.0, foot as f32 - t * 58.0)
    }).collect();
    c.tube(&path, 4.6, 3.2, &wood, 0.6, 0.0);
    for (i, &(x, y)) in path.iter().enumerate() {
        if i % 2 == 0 {
            for k in -3..=3 {
                c.tint(x as i32 + k, y as i32, wood[1], 0.5);
            }
        }
    }
    let (tx, ty) = *path.last().unwrap();
    for k in 0..3 {
        c.dome(tx - 2.0 + k as f32 * 2.0, ty + 3.0, 2.0, 2.0, &bark()[..4], 1.0, 3.0, 0.4, 0.0);
    }
    let lp = leaf();
    let n = 9;
    for i in 0..n {
        let a = -std::f32::consts::PI + (i as f32 + 0.5) * std::f32::consts::PI / (n as f32 - 1.0) * 1.15 - 0.1;
        let len = 24.0 + h01(i, seed, 4) * 8.0;
        for t in 0..(len as i32) {
            let tf = t as f32;
            let x = tx + a.cos() * tf;
            let y = ty + a.sin() * tf * 0.5 + tf * tf * 0.022;
            let wd = (1.0 - tf / len) * 3.6 + 0.6;
            for s in -(wd as i32)..=(wd as i32) {
                if s != 0 && (t + s.abs()) % 3 == 0 {
                    continue;
                }
                let v = 0.62 - (s as f32 / wd.max(1.0)) * 0.28 - tf / len * 0.25 + if s == 0 { 0.18 } else { 0.0 };
                let px = x - a.sin() * s as f32 * 0.6;
                let py = y + a.cos().abs() * s as f32 * 0.6 + s.abs() as f32 * 0.5;
                c.put(px as i32, py as i32, pick(&lp, v), 4.0 - s.abs() as f32 * 0.4);
            }
        }
    }
    c.outline(true, 0.9);
    tree_art(name, c, foot, 36, 4.0)
}

/// Runder Busch (Rampen nach Gewicht), wahlweise mit kleinen Blüten
pub fn bush(name: &str, seed: i32, pals: &[(&[Rgba], f32)], bloom: Option<Rgba>) -> PropArt {
    let (w, h) = (40, 30);
    let mut c = Canvas::new(w, h);
    let cx = w as f32 / 2.0;
    crown(&mut c, cx, 16.0, 17.0, 11.0, pals, seed, 12, 6.0);
    if let Some(b) = bloom {
        for i in 0..9 {
            let (x, y) = ((cx - 13.0 + h01(i, seed, 2) * 26.0) as i32, (6.0 + h01(i, seed, 3) * 14.0) as i32);
            if c.a(x, y) > 0 {
                c.set(x, y, b);
                c.spec(x, y, 60);
            }
        }
    }
    c.outline(true, 0.9);
    let o = up2(&c);
    PropArt::new(name, o, w, (h - 3) * 2).shadow(30.0, 7.0).sway(24)
}

/// Farn: gefiederte Wedel in Waldgrün
pub fn fern(name: &str, seed: i32, dark: bool) -> PropArt {
    let (w, h) = (30, 20);
    let mut c = Canvas::new(w, h);
    let p = if dark { leaf_dark() } else { leaf() };
    let (bx, by) = (w as f32 / 2.0, h as f32 - 2.0);
    for i in 0..7 {
        let a = -std::f32::consts::PI * (0.12 + 0.76 * i as f32 / 6.0) + (h01(i, seed, 1) - 0.5) * 0.2;
        let len = 10.0 + h01(i, seed, 2) * 5.0;
        for t in 0..(len as i32) {
            let tf = t as f32;
            let x = bx + a.cos() * tf;
            let y = by + a.sin() * tf * 0.8 + tf * tf * 0.03;
            c.put(x as i32, y as i32, pick(&p, 0.62 - tf / len * 0.2), 2.0);
            if t % 2 == 0 && t > 1 {
                let ww = ((1.0 - tf / len) * 2.6) as i32 + 1;
                for s in 1..=ww {
                    c.put((x - a.sin() * s as f32) as i32, (y + s as f32 * 0.6) as i32, pick(&p, 0.82 - s as f32 * 0.1), 2.0);
                    c.put((x + a.sin() * s as f32) as i32, (y + s as f32 * 0.4) as i32, pick(&p, 0.42), 1.5);
                }
            }
        }
    }
    c.outline(true, 0.85);
    PropArt::new(name, up2(&c), w, (h - 2) * 2).shadow(16.0, 4.0).sway(24)
}

/// Grasbüschel: wenige Halme, hell oben, dunkel am Grund
pub fn tuft(name: &str, seed: i32, dark: bool) -> PropArt {
    let (w, h) = (12, 10);
    let mut c = Canvas::new(w, h);
    let p = if dark { pal(&[0x1E2420, 0x2A3228, 0x384030, 0x48503A, 0x5A6244, 0x6E7450]) } else { pal(&[0x24381C, 0x344E22, 0x4A6A28, 0x62862E, 0x7EA03A, 0x9EBC4E]) };
    for i in 0..5 {
        let x = 2.0 + i as f32 * 2.0 + (h01(i, seed, 1) - 0.5);
        let ht = 4.0 + h01(i, seed, 2) * 5.0;
        let lean = (i as f32 - 2.0) * 0.5;
        for t in 0..(ht as i32) {
            let tf = t as f32 / ht;
            c.put((x + lean * tf * tf) as i32, h - 1 - t, pick(&p, 0.2 + tf * 0.8), 1.0 + tf * 2.0);
        }
    }
    PropArt::new(name, up2(&c), w, (h - 1) * 2).sway(30)
}

/// Blumengruppe (liegt flach): kleine Blüten mit Stiel
pub fn flowers(name: &str, col: Rgba, seed: i32) -> PropArt {
    let (w, h) = (16, 10);
    let mut c = Canvas::new(w, h);
    c.standing = false;
    let stem = hex(0x2E5226);
    for i in 0..5 {
        let x = 2 + (h01(i, seed, 1) * 12.0) as i32;
        let y = 2 + (h01(i, seed, 2) * 6.0) as i32;
        c.put(x, y + 1, stem, 1.0);
        c.put(x, y, col, 2.0);
        if h01(i, seed, 3) > 0.5 {
            c.put(x + 1, y, shade(col, 0.8), 1.5);
        }
    }
    PropArt::new(name, up2(&c), w, (h - 1) * 2)
}

/// Rohrkolben am Ufer: Halme und braune Kolben
pub fn cattail(name: &str, seed: i32) -> PropArt {
    let (w, h) = (16, 26);
    let mut c = Canvas::new(w, h);
    let g = pal(&[0x1E3020, 0x2C4626, 0x3E602C, 0x557A34, 0x6E9440, 0x8CAE52]);
    for i in 0..7 {
        let x = 3.0 + i as f32 * 1.7 + (h01(i, seed, 1) - 0.5);
        let ht = 12.0 + h01(i, seed, 2) * 11.0;
        let lean = (i as f32 - 3.0) * 0.7;
        for t in 0..(ht as i32) {
            let tf = t as f32 / ht;
            c.put((x + lean * tf * tf) as i32, h - 1 - t, pick(&g, 0.25 + tf * 0.6), 1.0 + tf * 3.0);
        }
        if i % 2 == 1 {
            let (kx, ky) = ((x + lean) as i32, h - 1 - ht as i32);
            for k in 0..4 {
                c.put(kx, ky + k, if k == 0 { hex(0x8A5A30) } else { hex(0x5A3418) }, 4.0);
            }
        }
    }
    c.outline(true, 0.8);
    PropArt::new(name, up2(&c), w, (h - 1) * 2).shadow(10.0, 3.0).sway(30)
}

/// Seerosenblatt (liegt im Wasser), manche mit Blüte
pub fn lily(name: &str, seed: i32) -> PropArt {
    let (w, h) = (12, 8);
    let mut c = Canvas::new(w, h);
    c.standing = false;
    let p = pal(&[0x1C3A26, 0x2A522C, 0x3A6A32, 0x50843A, 0x6CA048, 0x8EBC5E]);
    c.dome(6.0, 4.0, 5.0, 3.2, &p, 1.0, 0.0, 0.3, 0.1);
    for k in 0..4 {
        c.clear(6 + k, 4 - k / 2);
    }
    if seed % 3 == 0 {
        c.put(4, 3, hex(0xF2C8D8), 2.0);
        c.put(5, 3, hex(0xE89CB8), 2.0);
        c.put(4, 2, hex(0xFFF0F4), 2.0);
    }
    c.outline(true, 0.7);
    PropArt::new(name, up2(&c), w, (h - 1) * 2)
}

/// Bemooster Stein aus einigen Kuppeln
pub fn rock(name: &str, seed: i32, mossy: bool) -> PropArt {
    let (w, h) = (24, 18);
    let mut c = Canvas::new(w, h);
    let sp = stone();
    let mut r = Rng::new(seed as u64);
    for i in 0..3 {
        let rx = w as f32 * r.range(0.22, 0.34);
        let ry = h as f32 * r.range(0.3, 0.42);
        let x = w as f32 * 0.5 + (i as f32 - 1.0) * w as f32 * 0.16 + r.range(-2.0, 2.0);
        let y = h as f32 - ry - 1.0 - r.range(0.0, 2.5);
        c.dome(x, y, rx, ry, &sp, ry * 0.8, 0.0, 0.4, 0.05);
    }
    if mossy {
        let m = moss();
        for y in 0..h {
            for x in 0..w {
                if c.a(x, y) > 0 && c.a(x, y - 3) == 0 && h01(x / 2, y / 2, seed) > 0.3 {
                    c.tint(x, y, if c.a(x, y - 1) == 0 { m[4] } else { m[3] }, 0.85);
                }
            }
        }
    }
    c.outline(true, 0.85);
    PropArt::new(name, up2(&c), w, (h - 1) * 2).shadow(20.0, 5.0).circle(12.0)
}

/// Baumstumpf mit Wurzeln und Jahresringen
pub fn stump(name: &str, seed: i32) -> PropArt {
    let (w, h) = (24, 18);
    let mut c = Canvas::new(w, h);
    let bk = bark();
    roots(&mut c, w as f32 / 2.0, h as f32 - 2.0, 8.0, &bk, 4, seed);
    c.dome(w as f32 / 2.0, h as f32 - 7.0, 5.5, 5.0, &bk, 3.0, 4.0, 0.3, 0.0);
    c.ellipse(w as f32 / 2.0, h as f32 - 11.0, 4.5, 2.0, hex(0xB08A5A));
    c.ellipse(w as f32 / 2.0, h as f32 - 11.0, 2.5, 1.0, hex(0x8A6A44));
    c.outline(true, 0.85);
    PropArt::new(name, up2(&c), w, (h - 2) * 2).shadow(14.0, 4.0).circle(9.0)
}

/// Alle Waldstil-Requisiten (Namen beginnen mit „w“)
pub fn all() -> Vec<PropArt> {
    let (lf, ld, g, o, bl) = (leaf(), leaf_dark(), gold(), orange(), birch_leaf());
    let mut v = vec![
        oak("wOak0", 11, 0.15, false),
        oak("wOak1", 23, 0.3, false),
        oak("wOak2", 37, 0.0, false),
        oak("wAutumn0", 41, 0.75, false),
        oak("wAutumn1", 53, 0.9, false),
        oak("wDeadOak0", 61, 0.0, true),
        birch("wBirch0", 3),
        birch("wBirch1", 8),
        dark_tree("wDark0", 5, false),
        dark_tree("wDark1", 9, false),
        dark_tree("wDeadPine0", 13, true),
        palm("wPalm0", 2),
        palm("wPalm1", 7),
        bush("wBush0", 4, &[(&lf, 1.0)], None),
        bush("wBush1", 6, &[(&ld, 1.0)], Some(hex(0x5A86D8))),
        bush("wBush2", 12, &[(&lf, 0.5), (&g, 0.35), (&o, 0.15)], None),
        bush("wBush3", 15, &[(&bl, 1.0)], Some(hex(0xE8C84A))),
        fern("wFern0", 1, false),
        fern("wFern1", 4, true),
        tuft("wTuft0", 1, false),
        tuft("wTuft1", 5, false),
        tuft("wTuftDead", 9, true),
        flowers("wFlower0", hex(0x5A8AE0), 1),
        flowers("wFlower1", hex(0xE8C840), 2),
        flowers("wFlower2", hex(0xE0803A), 3),
        cattail("wCattail0", 1),
        cattail("wCattail1", 4),
        lily("wLily0", 0),
        lily("wLily1", 1),
        lily("wLily2", 2),
        rock("wRock0", 3, true),
        rock("wRock1", 8, true),
        rock("wRock2", 13, false),
        stump("wStump0", 5),
    ];
    for p in v.iter_mut() {
        if p.name.starts_with("wLily") || p.name.starts_with("wFlower") {
            p.c.standing = false;
        }
    }
    v
}

// ---------------------------------------------------------------- Boden

/// Bodenarten des Waldstils (Eckwerte je Kachel): Erdpfad, Wiese, Schattengras, Sand
pub const G_PATH: u8 = 0;
pub const G_MEADOW: u8 = 1;
pub const G_SHADE: u8 = 2;
pub const G_SAND: u8 = 3;

/// glattes Wertrauschen 0..1 (bilinear über Gitterwerte)
fn vn(x: f32, y: f32, s: i32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (ix, iy) = (x0 as i32, y0 as i32);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let a = h01(ix, iy, s) + (h01(ix + 1, iy, s) - h01(ix, iy, s)) * sx;
    let b = h01(ix, iy + 1, s) + (h01(ix + 1, iy + 1, s) - h01(ix, iy + 1, s)) * sx;
    a + (b - a) * sy
}

/// Bodenart eines 2-px-Blocks: Eckwerte der Kachel bilinear gewichtet, mit Rauschen an der
/// Grenze (ausgefranste Ränder wie im Vorbild)
fn ground_class(bx: i32, by: i32, corners: &dyn Fn(i32, i32) -> Option<[u8; 4]>) -> Option<u8> {
    let (px, py) = (bx * 2, by * 2);
    let (tx, ty) = (px.div_euclid(32), py.div_euclid(32));
    let c = corners(tx, ty)?;
    if c.iter().all(|&v| v == c[0]) {
        return Some(c[0]);
    }
    let (u, v) = ((px.rem_euclid(32) as f32 + 1.0) / 32.0, (py.rem_euclid(32) as f32 + 1.0) / 32.0);
    let w = [(1.0 - u) * (1.0 - v), u * (1.0 - v), (1.0 - u) * v, u * v];
    let mut best = (c[0], f32::MIN);
    for k in 0..4 {
        let cl = c[k];
        let sc: f32 = (0..4).filter(|&j| c[j] == cl).map(|j| w[j]).sum::<f32>() + (vn(bx as f32 * 0.22, by as f32 * 0.22, 40 + cl as i32) - 0.5) * 0.42 + (h01(bx, by, 7 + cl as i32) - 0.5) * 0.16;
        if sc > best.1 {
            best = (cl, sc);
        }
    }
    Some(best.0)
}

/// Farbe eines Bodenpixels im Waldstil (2 × 2 px je Bildpixel). `corners` liefert die Eckwerte
/// einer Kachel (`G_*`), None außerhalb.
pub fn ground_px(px: i32, py: i32, corners: &dyn Fn(i32, i32) -> Option<[u8; 4]>) -> Option<Rgba> {
    let (bx, by) = (px.div_euclid(2), py.div_euclid(2));
    let cl = ground_class(bx, by, corners)?;
    let big = vn(bx as f32 / 11.0, by as f32 / 11.0, 3);
    let mid = vn(bx as f32 / 4.0, by as f32 / 4.0, 5);
    let fine = h01(bx, by, 9);
    let col = match cl {
        G_PATH => {
            let p = pal(&[0x2E1F10, 0x3C2A16, 0x4A361C, 0x584222, 0x684F29, 0x7A5E33]);
            let mut i = 3 + if big < 0.35 { -1 } else if big > 0.68 { 1 } else { 0 } + if mid + (fine - 0.5) * 0.3 > 0.7 { 1 } else if mid + (fine - 0.5) * 0.3 < 0.25 { -1 } else { 0 };
            // dunkler Saum, wo Gras angrenzt (Halme werfen Schatten)
            let edge = [(0, -1), (-1, 0), (1, 0), (0, 1)].iter().any(|&(ox, oy)| ground_class(bx + ox, by + oy, corners).is_some_and(|c| c != G_PATH));
            if edge {
                i -= 2;
            }
            // Kiesel: helle Kuppe, dunkler Schatten darunter
            let (cx, cy) = (bx.div_euclid(5), by.div_euclid(5));
            if h01(cx, cy, 31) < 0.22 {
                let (ox, oy) = (cx * 5 + 1 + (h01(cx, cy, 32) * 3.0) as i32, cy * 5 + 1 + (h01(cx, cy, 33) * 3.0) as i32);
                if (bx, by) == (ox, oy) {
                    return Some(hex(0xA8927A));
                }
                if (bx, by) == (ox, oy + 1) {
                    i = 0;
                }
            }
            p[i.clamp(0, 5) as usize]
        }
        G_SAND => {
            let p = pal(&[0x6A583A, 0x7C6C4A, 0x8E7E58, 0xA08E66, 0xB09E74, 0xBEAC84]);
            let i = 3 + if big < 0.3 { -1 } else { 0 } + if fine > 0.86 { 1 } else if fine < 0.1 { -1 } else { 0 };
            p[i.clamp(0, 5) as usize]
        }
        _ => {
            let shade_g = cl == G_SHADE;
            let p = if shade_g {
                pal(&[0x0D1611, 0x121E15, 0x172818, 0x1E321B, 0x253C1F, 0x2E4823, 0x3A5427])
            } else {
                pal(&[0x232C0E, 0x2E3A12, 0x3A4816, 0x46561B, 0x526420, 0x607327, 0x748733])
            };
            // große dunkle Flecken (Schatten, feuchtes Gras), mittleres Wogen, feines Korn
            let mut i: i32 = 4;
            let big2 = vn(bx as f32 / 6.0 + 17.0, by as f32 / 6.0, 8);
            if big < 0.4 {
                i -= 2;
            } else if big < 0.5 {
                i -= if bayer(bx, by) > 0.5 { 2 } else { 1 };
            }
            if big2 < 0.25 {
                i -= 1;
            }
            if mid > 0.72 {
                i += 1;
            } else if mid < 0.22 {
                i -= 1;
            }
            if fine > 0.93 {
                i += 1;
            } else if fine < 0.06 {
                i -= 1;
            }
            // Grasbüschel: kleines „ʌ“ aus hellen Halmen mit Schatten darunter
            let (cx, cy) = (bx.div_euclid(9), by.div_euclid(9));
            if h01(cx, cy, 51) < 0.32 + mid * 0.2 {
                let (ox, oy) = (cx * 9 + 1 + (h01(cx, cy, 52) * 7.0) as i32, cy * 9 + 2 + (h01(cx, cy, 53) * 6.0) as i32);
                let (dx, dy) = (bx - ox, by - oy);
                match (dx, dy) {
                    (0, -2) => i = 6,
                    (-1, -1) | (1, -1) => i = 5,
                    (0, -1) => i = 5,
                    (-1, 0) | (0, 0) | (1, 0) => i = i.min(2),
                    _ => {}
                }
            }
            // Blumen (auf der Wiese), Herbstblätter (im Schatten)
            let (fx, fy) = (bx.div_euclid(13), by.div_euclid(13));
            if h01(fx, fy, 61) < if shade_g { 0.18 } else { 0.4 } {
                let (ox, oy) = (fx * 13 + 2 + (h01(fx, fy, 62) * 9.0) as i32, fy * 13 + 2 + (h01(fx, fy, 63) * 9.0) as i32);
                if (bx, by) == (ox, oy) {
                    let k = (h01(fx, fy, 64) * 4.0) as usize;
                    return Some(if shade_g { [hex(0x8A5A24), hex(0x9E6A2A), hex(0x6A4A20), hex(0x5A86D0)][k] } else { [hex(0x5A86D8), hex(0xE2C040), hex(0xD87A30), hex(0xE6E2D2)][k] });
                }
                if (bx, by) == (ox, oy + 1) {
                    i = 1;
                }
            }
            p[i.clamp(0, 6) as usize]
        }
    };
    Some(col)
}

/// Bodenarten von La Isla Oscura (Eckwerte wie der dunkle PixelLab-Satz): Schlamm, Fels, Moos,
/// totes Gras – im selben Malstil wie Alegre, aber dunkel
pub fn ground_px_dark(px: i32, py: i32, corners: &dyn Fn(i32, i32) -> Option<[u8; 4]>) -> Option<Rgba> {
    let (bx, by) = (px.div_euclid(2), py.div_euclid(2));
    let cl = ground_class(bx, by, corners)?;
    let big = vn(bx as f32 / 10.0, by as f32 / 10.0, 13);
    let mid = vn(bx as f32 / 4.0, by as f32 / 4.0, 15);
    let fine = h01(bx, by, 19);
    let p = match cl {
        0 => pal(&[0x221E1A, 0x2C2722, 0x36302A, 0x403932, 0x4C443A, 0x5A5044]),
        1 => pal(&[0x1A1E22, 0x22282C, 0x2C3236, 0x363E42, 0x42494C, 0x525A5C]),
        2 => pal(&[0x111814, 0x161F18, 0x1C281D, 0x223222, 0x2A3C27, 0x34482E]),
        _ => pal(&[0x22221A, 0x2C2C20, 0x363626, 0x40402C, 0x4C4A32, 0x5A5638]),
    };
    let mut i: i32 = 3;
    if big < 0.38 {
        i -= 1;
    } else if big > 0.7 {
        i += 1;
    }
    if mid + (fine - 0.5) * 0.35 > 0.72 {
        i += 1;
    } else if mid + (fine - 0.5) * 0.35 < 0.22 {
        i -= 1;
    }
    match cl {
        1 => {
            // unregelmäßige Felsplatten (Voronoi): dunkle Risse an den Grenzen, je Platte ein Ton
            let (d1, d2, id) = worley(bx as f32 / 7.0 + vn(bx as f32 / 5.0, by as f32 / 5.0, 77) * 0.6, by as f32 / 5.5, 0, 75);
            let e = d2 - d1;
            i += (id % 3) as i32 - 1;
            if e < 0.07 && h01(bx, by, 76) < 0.85 {
                i = 0;
            } else if e < 0.14 {
                i -= 1;
            }
        }
        0 => {
            let (cx, cy) = (bx.div_euclid(5), by.div_euclid(5));
            if h01(cx, cy, 81) < 0.3 {
                let (ox, oy) = (cx * 5 + 1 + (h01(cx, cy, 82) * 3.0) as i32, cy * 5 + 1 + (h01(cx, cy, 83) * 3.0) as i32);
                if (bx, by) == (ox, oy) {
                    i = 5;
                } else if (bx, by) == (ox, oy + 1) {
                    i = 0;
                }
            }
        }
        _ => {
            // Büschel aus totem Gras bzw. Moospolster
            let (cx, cy) = (bx.div_euclid(9), by.div_euclid(9));
            if h01(cx, cy, 91) < 0.35 {
                let (ox, oy) = (cx * 9 + 1 + (h01(cx, cy, 92) * 7.0) as i32, cy * 9 + 2 + (h01(cx, cy, 93) * 6.0) as i32);
                match (bx - ox, by - oy) {
                    (0, -2) => i = 5,
                    (-1, -1) | (1, -1) | (0, -1) => i = 4,
                    (-1, 0) | (0, 0) | (1, 0) => i = i.min(1),
                    _ => {}
                }
            }
        }
    }
    Some(p[i.clamp(0, 5) as usize])
}
