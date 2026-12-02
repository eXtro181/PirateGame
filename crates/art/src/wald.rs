//! Waldstil des Startgebiets in HD (1.12.): sattes, malerisches Grün nach dem Video des Nutzers,
//! im Feinraster (4 Punkte je Weltpixel) gemalt und mit 2 Texeln je Weltpixel gespeichert (keine Pixelgrafik).
//! Bäume mit Kronen aus vielen Büscheln einzelner Blätter (Licht oben links, dunkle Unterseite,
//! Herbstgold dazwischen), Birken, dunkle Bäume, Palmen, Büsche, Farne, Gras, Blumen, Rohrkolben,
//! Seerosen, bemooste Steine, Baumstümpfe. Dunkle Varianten (`dark = true`) für La Isla Oscura.

use crate::canvas::{Canvas, LIGHT};
use crate::color::*;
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

// ---------------------------------------------------------------- HD-Malen
// Alle Maße unten in Malereinheiten (1 Einheit = 2 Weltpixel). Gemalt wird in einem Feinraster mit
// `S` Punkten je Einheit (vierfach je Weltpixel), danach auf 2 Texel je Weltpixel verkleinert.

/// Feinpunkte je Malereinheit
const S: f32 = 8.0;
const SI: i32 = 8;
/// Verkleinerung des Feinrasters auf die Texeldichte des Atlas
const DOWN: i32 = 2;
/// Texel je Malereinheit im Atlas
const TU: f32 = (SI / DOWN) as f32;
/// Blattgröße im Laub (Breite, Höhe; Einheiten)
const LW: f32 = 1.6;
const LH: f32 = 1.1;

/// Feine Malfläche für `w` × `h` Einheiten
fn hd_canvas(w: i32, h: i32) -> Canvas {
    // unten 6 Einheiten Rand: Wurzeln, Halme und Laub vor dem Fuß werden nicht abgeschnitten
    // (Anker zählen von oben, der Atlas beschneidet leere Ränder)
    Canvas::new(w * SI, (h + 6) * SI)
}
/// Feinpixel → Einheiten (Pixelmitte)
#[inline]
fn fu(x: i32, y: i32) -> (f32, f32) {
    ((x as f32 + 0.5) / S, (y as f32 + 0.5) / S)
}

/// Tusche: fast schwarz mit kühlem Stich (Konturen, Risse, Kerben)
fn ink() -> Rgba {
    hex(0x141118)
}
/// Comic: Ton auf vier flache Stufen der Rampe (dunkel, Schatten, Licht, Spitzlicht)
fn band(t: f32) -> f32 {
    // realistischer (2.12.): sechs Stufen, halb mit dem echten Verlauf gemischt
    let q = ((t.clamp(0.0, 1.0) * 6.0).floor().min(5.0) + 0.5) / 6.0;
    t * 0.45 + q * 0.55
}
/// Farbe aus der Rampe in flachen Comic-Stufen
fn pk(p: &[Rgba], t: f32) -> Rgba {
    pick(p, band(t))
}

/// Fertige Requisite: verkleinern, dünne Kontur, Anker (Einheiten) in Texel
fn art(name: &str, c: Canvas, ax: f32, ay: f32) -> PropArt {
    let o = crate::hd::finish_ink(&c, DOWN);
    PropArt::new(name, o, (ax * TU).round() as i32, (ay * TU).round() as i32).hd(crate::hd::K)
}

/// Gerader, sich verjüngender Strich von a nach b (Breiten w0 → w1), Ton aus der Rampe von v0 nach v1,
/// quer leicht gewölbt (Licht von links oben)
#[allow(clippy::too_many_arguments)]
fn seg(c: &mut Canvas, a: (f32, f32), b: (f32, f32), w0: f32, w1: f32, p: &[Rgba], v0: f32, v1: f32, rel: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = (dx * dx + dy * dy).max(1e-4);
    let ln = l2.sqrt();
    let (nx, ny) = (-dy / ln, dx / ln);
    let r = w0.max(w1) * 0.5 + 0.1;
    let x0 = ((a.0.min(b.0) - r) * S).floor() as i32;
    let x1 = ((a.0.max(b.0) + r) * S).ceil() as i32;
    let y0 = ((a.1.min(b.1) - r) * S).floor() as i32;
    let y1 = ((a.1.max(b.1) + r) * S).ceil() as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (fx, fy) = fu(x, y);
            let t = (((fx - a.0) * dx + (fy - a.1) * dy) / l2).clamp(0.0, 1.0);
            let (qx, qy) = (fx - a.0 - dx * t, fy - a.1 - dy * t);
            let rr = (w0 + (w1 - w0) * t) * 0.5;
            let d2 = qx * qx + qy * qy;
            if d2 > rr * rr {
                continue;
            }
            let side = ((qx * nx + qy * ny) / rr.max(0.05)).clamp(-1.0, 1.0);
            let lit = (nx * side * LIGHT[0] + ny * side * LIGHT[1]) * 0.18;
            let nz = (1.0 - side * side).max(0.0).sqrt();
            c.put(x, y, pk(p, (v0 + (v1 - v0) * t + lit).clamp(0.0, 1.0)), (rel + nz * rr) * S);
        }
    }
}
/// Röhre entlang eines Pfades (Einheiten; Stämme, Äste, Wurzeln): Breite w0 → w1 über die ganze
/// Länge, zylindrisch ausgeleuchtet wie `Canvas::tube`, aber je Feinpixel nur einmal je Stück gerechnet
#[allow(clippy::too_many_arguments)]
fn tube(c: &mut Canvas, path: &[(f32, f32)], w0: f32, w1: f32, p: &[Rgba], hgt: f32, base: f32) {
    let mut acc = vec![0.0f32];
    for i in 1..path.len() {
        let d = ((path[i].0 - path[i - 1].0).powi(2) + (path[i].1 - path[i - 1].1).powi(2)).sqrt();
        acc.push(acc[i - 1] + d);
    }
    let len = acc.last().copied().unwrap_or(1.0).max(1e-3);
    for i in 1..path.len() {
        let (a, b) = (path[i - 1], path[i]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        let sl = l2.sqrt();
        let (nx, ny) = (-dy / sl, dx / sl);
        let (ta, tb) = (acc[i - 1] / len, acc[i] / len);
        let r = w0.max(w1) * 0.5 + 0.1;
        for y in ((a.1.min(b.1) - r) * S).floor() as i32..=((a.1.max(b.1) + r) * S).ceil() as i32 {
            for x in ((a.0.min(b.0) - r) * S).floor() as i32..=((a.0.max(b.0) + r) * S).ceil() as i32 {
                let (fx, fy) = fu(x, y);
                let f = (((fx - a.0) * dx + (fy - a.1) * dy) / l2).clamp(0.0, 1.0);
                let (qx, qy) = (fx - a.0 - dx * f, fy - a.1 - dy * f);
                let t = ta + (tb - ta) * f;
                let rr = (w0 + (w1 - w0) * t) * 0.5;
                if qx * qx + qy * qy > rr * rr {
                    continue;
                }
                let side = ((qx * nx + qy * ny) / rr.max(0.05)).clamp(-1.0, 1.0);
                let lit = nx * side * LIGHT[0] + ny * side * LIGHT[1];
                let nzz = (1.0 - side * side).max(0.0).sqrt();
                let spec_lobe = (lit * 0.7 + nzz * 0.6).max(0.0).powi(4) * 0.12;
                let v = (lit * 0.76 + nzz * 0.54) * 0.62 + 0.34 + (1.0 - nzz) * 0.07 + spec_lobe;
                c.put(x, y, pk(p, v.clamp(0.0, 1.0)), (base + hgt * nzz * rr) * S);
            }
        }
    }
}
/// Polylinie aus `seg`-Stücken (Breite und Ton laufen über die ganze Länge)
#[allow(clippy::too_many_arguments)]
fn strokes(c: &mut Canvas, pts: &[(f32, f32)], w0: f32, w1: f32, p: &[Rgba], v0: f32, v1: f32, rel: f32) {
    let n = (pts.len() - 1).max(1) as f32;
    for i in 1..pts.len() {
        let (t0, t1) = ((i - 1) as f32 / n, i as f32 / n);
        seg(c, pts[i - 1], pts[i], w0 + (w1 - w0) * t0, w0 + (w1 - w0) * t1, p, v0 + (v1 - v0) * t0, v0 + (v1 - v0) * t1, rel);
    }
}
/// Gefüllte Scheibe (Blüten, Beeren) mit Kugelschattierung
fn disc(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba, rel: f32) {
    for y in ((cy - r) * S).floor() as i32..=((cy + r) * S).ceil() as i32 {
        for x in ((cx - r) * S).floor() as i32..=((cx + r) * S).ceil() as i32 {
            let (fx, fy) = fu(x, y);
            let (dx, dy) = ((fx - cx) / r, (fy - cy) / r);
            let d2 = dx * dx + dy * dy;
            if d2 > 1.0 {
                continue;
            }
            let nz = (1.0 - d2).sqrt();
            let l = dx * LIGHT[0] + dy * LIGHT[1] + nz * LIGHT[2];
            c.put(x, y, shade(col, if l > 0.25 { 1.08 } else { 0.72 }), (rel + nz * r) * S);
        }
    }
}
/// Kuppel in Einheiten (wie `Canvas::dome`, im Feinraster)
#[allow(clippy::too_many_arguments)]
fn dome(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, p: &[Rgba], hgt: f32, base: f32, _dith: f32, bias: f32) {
    for y in ((cy - ry) * S).floor() as i32..=((cy + ry) * S).ceil() as i32 {
        for x in ((cx - rx) * S).floor() as i32..=((cx + rx) * S).ceil() as i32 {
            let (fx, fy) = fu(x, y);
            let (dx, dy) = ((fx - cx) / rx.max(0.05), (fy - cy) / ry.max(0.05));
            let d2 = dx * dx + dy * dy;
            if d2 > 1.0 {
                continue;
            }
            let nz = (1.0 - d2).sqrt();
            let l = dx * LIGHT[0] + dy * LIGHT[1] + nz * LIGHT[2];
            c.put(x, y, pk(p, (l * 0.62 + 0.42 + bias).clamp(0.0, 1.0)), (base + hgt * nz) * S);
        }
    }
}
/// Rinde: Längsrillen und Flecken auf allem, was schon gemalt ist (vor dem Laub aufrufen)
fn bark_tex(c: &mut Canvas, seed: i32, k: f32) {
    for y in 0..c.h {
        for x in 0..c.w {
            let i = c.idx(x, y);
            if c.col[i][3] == 0 {
                continue;
            }
            let (fx, fy) = fu(x, y);
            // Comic: nur kräftige dunkle Rillen, sonst flach
            let n = vn(fx * 1.5, fy * 0.2, seed + 31) * 0.65 + vn(fx * 3.4, fy * 0.7, seed + 37) * 0.35;
            if n < 0.5 - k * 0.3 {
                c.col[i] = shade(c.col[i], 0.62);
            }
        }
    }
}

/// Ein Blatt im Laub: Mitte (Einheiten), Achse, Halbachsen, Ton, Zufall für Rand und Herbstgold
#[derive(Clone, Copy)]
struct Leaf {
    x: f32,
    y: f32,
    ca: f32,
    sa: f32,
    len: f32,
    wid: f32,
    tone: f32,
    jit: f32,
    acc: f32,
}
impl Leaf {
    /// Lage von (fx, fy) im Blatt: (Eiform-Maß < 1 = im Blatt, längs, quer)
    #[inline]
    fn at(&self, fx: f32, fy: f32) -> (f32, f32, f32) {
        let (dx, dy) = (fx - self.x, fy - self.y);
        let a = (dx * self.ca + dy * self.sa) / self.len;
        let b = (dy * self.ca - dx * self.sa) / self.wid;
        let bb = b / (1.0 - 0.3 * a);
        (a * a + bb * bb, a, b)
    }
}

/// Ein Laubbüschel wie im Vorbild, in HD: unregelmäßiger Klumpen aus einigen Kreisen, gefüllt mit
/// einzelnen schräg liegenden Blättern (versetzte Zellen, je Blatt eigene Lage, Größe und Ton; die
/// untere Reihe liegt vorn), dunkle Spalten dazwischen; der Rand franst an den Blättern aus. Hell oben
/// links, dunkle Unterkante, Lichtsaum oben; Herbstgold in `accent` als einzelne helle Blätter
#[allow(clippy::too_many_arguments)]
fn cluster(c: &mut Canvas, done: &mut [bool], cx: f32, cy: f32, r: f32, p: &[Rgba], accent: Option<&[Rgba]>, acc_k: f32, seed: i32, rel: f32) {
    let k = 3 + (h01(seed, 1, 2) * 3.0) as i32;
    let subs: Vec<(f32, f32, f32)> = (0..k)
        .map(|i| {
            let a = h01(i, seed, 3) * std::f32::consts::TAU;
            let d = r * 0.42 * h01(i, seed, 4);
            (cx + a.cos() * d, cy + a.sin() * d * 0.8, 1.0 / (r * (0.52 + 0.26 * h01(i, seed, 5))).powi(2))
        })
        .collect();
    // Blätter der Zellen im Umkreis vorab
    let (r0, r1) = (((cy - r * 1.3) / LH).floor() as i32 - 1, ((cy + r * 1.3) / LH).ceil() as i32 + 2);
    let (c0, c1) = (((cx - r * 1.4) / LW).floor() as i32 - 2, ((cx + r * 1.4) / LW).ceil() as i32 + 2);
    let nc = (c1 - c0 + 1) as usize;
    let mut cells = Vec::with_capacity(nc * (r1 - r0 + 1) as usize);
    for ri in r0..=r1 {
        let off = if ri & 1 == 1 { 0.5 } else { 0.0 };
        for ci in c0..=c1 {
            let hx = |k: i32| h01(ci, ri, seed + k);
            let ang = (hx(17) - 0.5) * 1.2 + if hx(29) < 0.5 { 0.4 } else { -0.4 };
            cells.push(Leaf {
                x: (ci as f32 + 0.5 - off + (hx(19) - 0.5) * 0.35) * LW,
                y: (ri as f32 + 0.5 + (hx(23) - 0.5) * 0.3) * LH,
                ca: ang.cos(),
                sa: ang.sin(),
                len: LW * (0.5 + hx(31) * 0.22),
                wid: LH * (0.44 + hx(37) * 0.14),
                tone: hx(7) - 0.5,
                jit: hx(11),
                acc: hx(13),
            });
        }
    }
    let cell = |ci: i32, ri: i32| -> &Leaf { &cells[(ri - r0) as usize * nc + (ci - c0) as usize] };
    // vorderstes Blatt unter (fx, fy): erst die Reihe darunter (liegt vorn), dann die eigene Zelle,
    // dann der Nachbar zur Seite; sonst Spalt (eigene Zelle)
    let leaf_hit = |fx: f32, fy: f32| -> (&Leaf, bool, f32, f32, f32) {
        let ri = (fy / LH).floor() as i32;
        let gx = fx / LW + if ri & 1 == 1 { 0.5 } else { 0.0 };
        let ci = gx.floor() as i32;
        let gb = fx / LW + if (ri + 1) & 1 == 1 { 0.5 } else { 0.0 };
        let own = cell(ci, ri);
        for l in [cell(gb.floor() as i32, ri + 1), own, cell(if gx - (ci as f32) < 0.5 { ci - 1 } else { ci + 1 }, ri)] {
            let (q, a, b) = l.at(fx, fy);
            if q < 1.0 {
                return (l, true, q, a, b);
            }
        }
        (own, false, 2.0, 0.0, 0.0)
    };
    // Abstand zur Klumpenmitte (1 = Rand des nächsten Teilkreises, quadriert)
    let m2 = |fx: f32, fy: f32| -> f32 { subs.iter().map(|&(sx, sy, ir2)| ((fx - sx).powi(2) + ((fy - sy) / 0.86).powi(2)) * ir2).fold(f32::MAX, f32::min) };
    let (x0, x1) = (((cx - r * 1.4) * S) as i32, ((cx + r * 1.4) * S) as i32 + 1);
    let (y0, y1) = (((cy - r * 1.3) * S) as i32, ((cy + r * 1.3) * S) as i32 + 1);
    let bw = (x1 - x0 + 1) as usize;
    // Deckung je Feinpixel erst bei Bedarf (0 = offen, 1 = draußen, 2 = drin): verdeckte Stellen
    // (vorn liegt schon ein Büschel) werden gar nicht gerechnet
    let mut mask = vec![0u8; bw * (y1 - y0 + 1) as usize];
    let inside_at = |x: i32, y: i32| -> bool {
        let (fx, fy) = fu(x, y);
        let m = m2(fx, fy);
        m < 0.64 || {
            let (l, hit, ..) = leaf_hit(fx, fy);
            hit && m < (0.84 + l.jit * 0.36).powi(2)
        }
    };
    let ins = |x: i32, y: i32, mask: &mut Vec<u8>| -> bool {
        if x < x0 || x > x1 || y < y0 || y > y1 {
            return false;
        }
        let i = (y - y0) as usize * bw + (x - x0) as usize;
        if mask[i] == 0 {
            mask[i] = if inside_at(x, y) { 2 } else { 1 };
        }
        mask[i] == 2
    };
    let (below, above) = ((0.9 * S) as i32, (0.7 * S) as i32);
    let ink_w = (0.26 * S) as i32;
    for y in y0.max(0)..=y1.min(c.h - 1) {
        for x in x0.max(0)..=x1.min(c.w - 1) {
            let di = (y * c.w + x) as usize;
            if done[di] || !ins(x, y, &mut mask) {
                continue;
            }
            let (fx, fy) = fu(x, y);
            let (dx, dy) = ((fx - cx) / r, (fy - cy) / r);
            let (l, hit, q, _a, _b) = leaf_hit(fx, fy);
            // Comic: flache Stufen; Blätter nur durch Stufe und dunkle Spalten getrennt
            let mut v = -dx * 0.5 - dy * 0.8 + 0.08 + l.tone * 0.12;
            if hit {
                v += 0.04 - (q - 0.85).max(0.0) * 0.8;
            } else {
                // Spalt zwischen den Blättern
                v -= 0.2;
            }
            let mut t = (0.62 + (v - 0.12) * 0.62).clamp(0.1, 1.0);
            // Tuschkontur rund um jedes Büschel (trennt es vom Laub dahinter)
            let ink_line = !ins(x, y + ink_w, &mut mask) || !ins(x, y - ink_w, &mut mask) || !ins(x + ink_w, y, &mut mask) || !ins(x - ink_w, y, &mut mask);
            if !ins(x, y + below, &mut mask) {
                t = t.min(0.2);
            } else if dy < -0.2 && !ins(x, y - above, &mut mask) {
                t = (t + 0.17).min(1.0);
            }
            let mut col = pk(p, t);
            if let Some(ac) = accent {
                if hit && t >= 0.45 && l.acc < acc_k {
                    col = pk(ac, (t * 0.92 + 0.08).min(1.0));
                }
            }
            if ink_line {
                col = ink();
            }
            c.put(x, y, col, (rel + (1.0 - dx * dx - dy * dy).max(0.0).sqrt() * r * 0.5 + (1.0 - q).max(0.0) * 0.35) * S);
            done[di] = true;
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
    // von vorn (unten) nach hinten: jedes Feinpixel bekommt das vorderste Büschel
    pts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut done = vec![false; (c.w * c.h) as usize];
    for &(x, y, r, i) in &pts {
        let rel_y = (y - cy) / ry;
        cluster(c, &mut done, x, y, r, pick_pal(i), accent, acc_k, seed * 100 + i, 3.0 + (1.0 - rel_y) * 4.0);
    }
    // dunkle Masse mit weich gewelltem Rand in den Lücken zwischen den Büscheln
    let base = pals[0].0;
    for y in (((cy - ry - 2.0) * S) as i32).max(0)..=(((cy + ry + 2.0) * S) as i32).min(c.h - 1) {
        for x in (((cx - rx - 2.0) * S) as i32).max(0)..=(((cx + rx + 2.0) * S) as i32).min(c.w - 1) {
            if done[(y * c.w + x) as usize] {
                continue;
            }
            let (fx, fy) = fu(x, y);
            let (dx, dy) = ((fx - cx) / (rx * 0.9), (fy - cy) / (ry * 0.88));
            if dx * dx + dy * dy < 1.0 - vn(fx * 0.9, fy * 0.9, seed + 3) * 0.12 {
                c.put(x, y, base[if vn(fx * 0.7, fy * 0.7, seed + 5) > 0.62 { 1 } else { 0 }], 2.0 * S);
            }
        }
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
    tube(c, &path, w, w * 0.6, p, 0.6, 0.0);
}

/// Wurzelanläufe am Stammfuß
fn roots(c: &mut Canvas, cx: f32, foot: f32, spread: f32, p: &[Rgba], n: i32, seed: i32) {
    for i in 0..n {
        let dir = (i as f32 / (n - 1).max(1) as f32 - 0.5) * 2.0;
        let len = spread * (0.6 + h01(i, seed, 1) * 0.5);
        let path: Vec<(f32, f32)> = (0..=8)
            .map(|k| {
                let t = k as f32 / 8.0;
                (cx + dir * len * t, foot - 6.0 + t * 6.0 + (t * 4.0 + i as f32).sin() * 1.5 + if dir.abs() < 0.3 { t * 5.0 } else { 0.0 })
            })
            .collect();
        tube(c, &path, 6.0 - dir.abs() * 1.5, 1.5, p, 0.5, 0.0);
    }
}

fn tree_art(name: &str, c: Canvas, w: i32, foot: i32, crown_bottom: i32, trunk_r: f32) -> PropArt {
    let mut pa = art(name, c, w as f32 / 2.0, foot as f32).shadow(w as f32 * 0.62, 10.0).circle(trunk_r).sway(16);
    pa.overhead = Some((crown_bottom as f32 * TU) as i32);
    pa
}

/// Breiter Laubbaum (Eiche) mit runder Büschelkrone; `autumn` = Anteil Herbstgold (0..1),
/// `dark` = tote, aschgraue Variante
pub fn oak(name: &str, seed: i32, autumn: f32, dark: bool) -> PropArt {
    let (w, h) = (92, 76);
    let mut c = hd_canvas(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 4;
    let (lf, bk) = if dark { (leaf_dead(), bark_dead()) } else { (leaf(), bark()) };
    let (g, o) = (gold(), orange());
    let ccy = 32.0;
    roots(&mut c, cx, foot as f32, 8.0, &bk, 5, seed);
    stem(&mut c, cx, foot as f32, ccy + 8.0, 7.0, &bk, seed, (h01(seed, 3, 1) - 0.5) * 4.0);
    // Äste in die Krone
    for s in [-1.0f32, 1.0] {
        let path: Vec<(f32, f32)> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                (cx + s * t * 16.0, ccy + 22.0 - t * 12.0 - t * t * 4.0)
            })
            .collect();
        tube(&mut c, &path, 2.6, 1.2, &bk, 0.5, 1.0);
    }
    bark_tex(&mut c, seed, 0.6);
    let mut pals: Vec<(&[Rgba], f32)> = vec![(&lf, 1.0 - autumn * 0.6)];
    if !dark && autumn > 0.4 {
        pals.push((&g, autumn * 0.45));
        pals.push((&o, autumn * 0.15));
    }
    let acc = if dark || autumn <= 0.0 { None } else { Some(&g[..]) };
    crown_acc(&mut c, cx, ccy, 40.0, 26.0, &pals, acc, autumn * 0.55, seed, 30, 7.5);
    tree_art(name, c, w, foot, (ccy + 22.0) as i32, 6.0)
}

/// Birke: schlanker weißer Stamm mit schwarzen Querrissen, lockere hellgrüne Krone
pub fn birch(name: &str, seed: i32) -> PropArt {
    let (w, h) = (58, 100);
    let mut c = hd_canvas(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 4;
    let bb = birch_bark();
    let lean = (h01(seed, 5, 1) - 0.5) * 8.0;
    stem(&mut c, cx, foot as f32, 18.0, 4.0, &bb, seed, lean);
    bark_tex(&mut c, seed, 0.12);
    // schwarze Querrisse, zur Mitte hin dicker
    let dark = hex(0x1A1A1C);
    for i in 0..18 {
        let t = 0.08 + h01(i, seed, 2) * 0.82;
        let y = foot as f32 + (18.0 - foot as f32) * t;
        let x = cx + lean * t * t - 2.2 + h01(i, seed, 4) * 2.4;
        let len = 1.2 + h01(i, seed, 3) * 2.6;
        let th = 0.35 + h01(i, seed, 6) * 0.4;
        for yy in (y * S) as i32..((y + th) * S) as i32 {
            for xx in (x * S) as i32..((x + len) * S) as i32 {
                let k = ((xx as f32 / S - x) / len * 2.0 - 1.0).abs();
                let yk = (yy as f32 / S - y) / th;
                if yk < 1.0 - k * k * 0.8 && c.a(xx, yy) > 0 {
                    c.set(xx, yy, dark);
                }
            }
        }
    }
    let bl = birch_leaf();
    let g = gold();
    crown(&mut c, cx + lean * 0.7, 30.0, 22.0, 24.0, &[(&bl, 0.85), (&g, 0.15)], seed, 14, 7.5);
    tree_art(name, c, w, foot, 52, 4.0)
}

/// Dunkler Baum: hoch, aus übereinander gestaffelten Büschelringen, nach oben schmaler
pub fn dark_tree(name: &str, seed: i32, dead: bool) -> PropArt {
    let (w, h) = (66, 100);
    let mut c = hd_canvas(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 4;
    let (lf, bk) = if dead { (leaf_dead(), bark_dead()) } else { (leaf_dark(), bark()) };
    roots(&mut c, cx, foot as f32, 7.0, &bk, 4, seed);
    stem(&mut c, cx, foot as f32, 30.0, 4.5, &bk, seed, 0.0);
    bark_tex(&mut c, seed, 0.6);
    for (k, (yy, rx, ry)) in [(64.0f32, 28.0f32, 13.0f32), (48.0, 24.0, 13.0), (33.0, 19.0, 12.0), (20.0, 13.0, 10.0)].into_iter().enumerate() {
        crown(&mut c, cx, yy, rx, ry, &[(&lf, 1.0)], seed + k as i32 * 17, 9, 7.0 - k as f32 * 0.6);
    }
    tree_art(name, c, w, foot, 76, 5.0)
}

/// Palme: geschwungener Ringstamm, Kokosnüsse, gefiederte Wedel in den Farben des Vorbilds
pub fn palm(name: &str, seed: i32) -> PropArt {
    let (w, h) = (96, 90);
    let mut c = hd_canvas(w, h);
    let cx = w as f32 / 2.0;
    let foot = h - 3;
    let wood = bark();
    let lean = if seed % 2 == 0 { 1.0 } else { -1.0 };
    let path: Vec<(f32, f32)> = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            (cx + lean * t * t * 12.0, foot as f32 - t * 58.0)
        })
        .collect();
    tube(&mut c, &path, 4.6, 3.2, &wood, 0.6, 0.0);
    // Ringe: dunkle, nach unten gewölbte Bänder
    for y in 0..c.h {
        for x in 0..c.w {
            if c.a(x, y) == 0 {
                continue;
            }
            let (fx, fy) = fu(x, y);
            let t = ((foot as f32 - fy) / 58.0).clamp(0.0, 1.0);
            let mx = cx + lean * t * t * 12.0;
            let q = (fy + ((fx - mx) / 2.3).powi(2) * 0.6) / 2.4;
            let fr = q - q.floor();
            if fr < 0.22 {
                c.tint(x, y, wood[0], 0.55 - fr * 1.5);
            } else if fr > 0.85 {
                c.tint(x, y, wood[4], 0.25);
            }
        }
    }
    let (tx, ty) = *path.last().unwrap();
    for k in 0..3 {
        dome(&mut c, tx - 2.0 + k as f32 * 2.0, ty + 3.0, 2.0, 2.0, &bark()[..4], 1.0, 3.0, 0.4, 0.0);
    }
    let lp = leaf();
    let n = 9;
    for i in 0..n {
        let a = -std::f32::consts::PI + (i as f32 + 0.5) * std::f32::consts::PI / (n as f32 - 1.0) * 1.15 - 0.1;
        let len = 24.0 + h01(i, seed, 4) * 8.0;
        let at = |tf: f32| -> (f32, f32) { (tx + a.cos() * tf, ty + a.sin() * tf * 0.5 + tf * tf * 0.022) };
        // Fiederblättchen beidseits, nach hinten geneigt, zur Spitze kürzer
        let mut tf = 1.5;
        while tf < len {
            let (x, y) = at(tf);
            let (x2, y2) = at(tf + 1.0);
            let (ux, uy) = ((x2 - x), (y2 - y));
            let ul = (ux * ux + uy * uy).sqrt().max(0.01);
            let (ux, uy) = (ux / ul, uy / ul);
            let wd = (1.0 - tf / len) * 4.2 + 0.8;
            for s in [-1.0f32, 1.0] {
                let (px, py) = (x + (-uy * s) * wd + ux * wd * 0.55, y + (ux * s) * wd * 0.6 + wd * 0.45 + ux * wd * 0.2);
                let v = 0.6 - tf / len * 0.25 + if s < 0.0 { 0.06 } else { -0.08 };
                seg(&mut c, (x, y), (px, py), 0.75, 0.2, &lp, v + 0.08, v - 0.12, 3.2);
            }
            tf += 0.85;
        }
        let pts: Vec<(f32, f32)> = (0..=8).map(|k| at(len * k as f32 / 8.0)).collect();
        strokes(&mut c, &pts, 0.8, 0.25, &lp, 0.8, 0.55, 4.0);
    }
    tree_art(name, c, w, foot, 36, 4.0)
}

/// Runder Busch (Rampen nach Gewicht), wahlweise mit kleinen Blüten
pub fn bush(name: &str, seed: i32, pals: &[(&[Rgba], f32)], bloom: Option<Rgba>) -> PropArt {
    let (w, h) = (40, 30);
    let mut c = hd_canvas(w, h);
    let cx = w as f32 / 2.0;
    crown(&mut c, cx, 16.0, 17.0, 11.0, pals, seed, 12, 6.0);
    if let Some(b) = bloom {
        for i in 0..14 {
            let (x, y) = (cx - 13.0 + h01(i, seed, 2) * 26.0, 6.0 + h01(i, seed, 3) * 14.0);
            if c.a((x * S) as i32, (y * S) as i32) > 0 {
                c.cur_spec = 60;
                for k in 0..4 {
                    let a = k as f32 * 1.57 + h01(i, seed, 4);
                    disc(&mut c, x + a.cos() * 0.4, y + a.sin() * 0.35, 0.42, b, 6.0);
                }
                disc(&mut c, x, y, 0.22, hex(0xF4E6A0), 6.4);
                c.cur_spec = 0;
            }
        }
    }
    art(name, c, w as f32 / 2.0, (h - 3) as f32).shadow(30.0, 7.0).sway(24)
}

/// Farn: gefiederte Wedel in Waldgrün
pub fn fern(name: &str, seed: i32, dark: bool) -> PropArt {
    let (w, h) = (30, 20);
    let mut c = hd_canvas(w, h);
    let p = if dark { leaf_dark() } else { leaf() };
    let (bx, by) = (w as f32 / 2.0, h as f32 - 2.0);
    for i in 0..7 {
        let a = -std::f32::consts::PI * (0.12 + 0.76 * i as f32 / 6.0) + (h01(i, seed, 1) - 0.5) * 0.2;
        let len = 10.0 + h01(i, seed, 2) * 5.0;
        let at = |tf: f32| -> (f32, f32) { (bx + a.cos() * tf, by + a.sin() * tf * 0.8 + tf * tf * 0.03) };
        let mut tf = 1.5;
        while tf < len - 0.5 {
            let (x, y) = at(tf);
            let ww = (1.0 - tf / len) * 2.8 + 0.7;
            seg(&mut c, (x, y), (x - a.sin() * ww, y + ww * 0.6), 0.7, 0.2, &p, 0.82, 0.62, 2.0);
            seg(&mut c, (x, y), (x + a.sin() * ww, y + ww * 0.4), 0.7, 0.2, &p, 0.45, 0.32, 1.5);
            tf += 0.8;
        }
        let pts: Vec<(f32, f32)> = (0..=6).map(|k| at(len * k as f32 / 6.0)).collect();
        strokes(&mut c, &pts, 0.6, 0.2, &p, 0.66, 0.48, 2.2);
    }
    art(name, c, w as f32 / 2.0, (h - 2) as f32).shadow(16.0, 4.0).sway(24)
}

/// Grasbüschel: schlanke, gebogene Halme, hell oben, dunkel am Grund
pub fn tuft(name: &str, seed: i32, dark: bool) -> PropArt {
    let (w, h) = (12, 10);
    let mut c = hd_canvas(w, h);
    let p = if dark { pal(&[0x1E2420, 0x2A3228, 0x384030, 0x48503A, 0x5A6244, 0x6E7450]) } else { pal(&[0x24381C, 0x344E22, 0x4A6A28, 0x62862E, 0x7EA03A, 0x9EBC4E]) };
    for i in 0..7 {
        let x = 2.0 + i as f32 * 1.35 + (h01(i, seed, 1) - 0.5);
        let ht = 4.0 + h01(i, seed, 2) * 5.0;
        let lean = (i as f32 - 3.0) * 0.4 + (h01(i, seed, 3) - 0.5) * 0.8;
        let pts: Vec<(f32, f32)> = (0..=5)
            .map(|k| {
                let tf = k as f32 / 5.0;
                (x + lean * tf * tf, h as f32 - 0.5 - ht * tf)
            })
            .collect();
        strokes(&mut c, &pts, 0.8, 0.12, &p, 0.2, 1.0, 1.0);
    }
    art(name, c, w as f32 / 2.0, (h - 1) as f32).sway(30)
}

/// Blumengruppe (liegt flach): kleine fünfblättrige Blüten mit Stiel
pub fn flowers(name: &str, col: Rgba, seed: i32) -> PropArt {
    let (w, h) = (16, 10);
    let mut c = hd_canvas(w, h);
    c.standing = false;
    let stem = pal(&[0x1E3A1A, 0x2E5226, 0x3E6A30]);
    for i in 0..6 {
        let x = 2.0 + h01(i, seed, 1) * 12.0;
        let y = 2.0 + h01(i, seed, 2) * 6.0;
        seg(&mut c, (x, y + 1.6), (x, y), 0.35, 0.3, &stem, 0.3, 0.8, 0.5);
        let r = 0.42 + h01(i, seed, 3) * 0.2;
        for k in 0..5 {
            let a = k as f32 * 1.2566 + h01(i, seed, 4);
            disc(&mut c, x + a.cos() * r, y + a.sin() * r * 0.8, r * 0.75, shade(col, 0.9 + h01(i, k, 5) * 0.2), 1.5);
        }
        disc(&mut c, x, y, r * 0.45, hex(0xF0D070), 1.8);
    }
    art(name, c, w as f32 / 2.0, (h - 1) as f32)
}

/// Rohrkolben am Ufer: Halme und braune Kolben
pub fn cattail(name: &str, seed: i32) -> PropArt {
    let (w, h) = (14, 20);
    let mut c = hd_canvas(w, h);
    let g = pal(&[0x182818, 0x22381E, 0x2E4A24, 0x3E5E2A, 0x507232, 0x66883C]);
    let br = pal(&[0x2A1A0C, 0x4A2C14, 0x5A3418, 0x744624, 0x8A5A30, 0xA87444]);
    for i in 0..7 {
        let x = 2.5 + i as f32 * 1.5 + (h01(i, seed, 1) - 0.5);
        let ht = 9.0 + h01(i, seed, 2) * 9.0;
        let lean = (i as f32 - 3.0) * 0.6;
        let pts: Vec<(f32, f32)> = (0..=6)
            .map(|k| {
                let tf = k as f32 / 6.0;
                (x + lean * tf * tf, h as f32 - 0.5 - ht * tf)
            })
            .collect();
        strokes(&mut c, &pts, 0.75, 0.15, &g, 0.25, 0.85, 1.0);
        if i % 2 == 1 {
            let (kx, ky) = (x + lean, h as f32 - 0.5 - ht);
            seg(&mut c, (kx, ky - 1.0), (kx, ky + 3.6), 0.25, 0.25, &br, 0.7, 0.7, 4.0);
            seg(&mut c, (kx, ky + 0.2), (kx, ky + 3.4), 1.35, 1.2, &br, 0.62, 0.3, 4.0);
        }
    }
    art(name, c, w as f32 / 2.0, (h - 1) as f32).shadow(10.0, 3.0).sway(30)
}

/// Seerosenblatt (liegt im Wasser), manche mit Blüte
pub fn lily(name: &str, seed: i32) -> PropArt {
    let (w, h) = (12, 8);
    let mut c = hd_canvas(w, h);
    c.standing = false;
    let p = pal(&[0x1C3A26, 0x2A522C, 0x3A6A32, 0x50843A, 0x6CA048, 0x8EBC5E]);
    dome(&mut c, 6.0, 4.0, 5.0, 3.2, &p, 1.0, 0.0, 0.3, 0.1);
    // Kerbe und feine Blattadern
    let ang = (h01(seed, 3, 7) - 0.5) * 1.2 - 0.25;
    for y in 0..c.h {
        for x in 0..c.w {
            if c.a(x, y) == 0 {
                continue;
            }
            let (fx, fy) = fu(x, y);
            let (dx, dy) = ((fx - 6.0) / 5.0, (fy - 4.0) / 3.2);
            let a = dy.atan2(dx);
            let da = (a - ang + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            if da.abs() < 0.22 {
                c.clear(x, y);
            } else if ((a * 6.0).sin()).abs() < 0.08 && dx * dx + dy * dy > 0.04 {
                c.tint(x, y, p[1], 0.35);
            }
        }
    }
    if seed % 3 == 0 {
        let pink = [hex(0xE89CB8), hex(0xF2C8D8), hex(0xFFF0F4)];
        for k in 0..7 {
            let a = k as f32 * 0.8976;
            disc(&mut c, 4.6 + a.cos() * 0.9, 3.0 + a.sin() * 0.6, 0.75, pink[k % 2], 2.0);
        }
        for k in 0..4 {
            let a = k as f32 * 1.57 + 0.4;
            disc(&mut c, 4.6 + a.cos() * 0.4, 2.7 + a.sin() * 0.3, 0.55, pink[2], 2.5);
        }
        disc(&mut c, 4.6, 2.8, 0.3, hex(0xF0D070), 2.8);
    }
    art(name, c, w as f32 / 2.0, (h - 1) as f32)
}

/// Findling (Einheiten): unregelmäßiger Umriss (Rauschen über den Winkel), gewölbte Oberfläche mit
/// Buckeln und Kanten, ausgeleuchtet über die Neigung der Höhe
#[allow(clippy::too_many_arguments)]
fn boulder(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, p: &[Rgba], seed: i32, bias: f32) {
    // Höhe 0..1 an (fx, fy), < 0 = außerhalb
    let hgt = |fx: f32, fy: f32| -> f32 {
        let (dx, dy) = ((fx - cx) / rx, (fy - cy) / ry);
        let a = dy.atan2(dx);
        let k = 1.0 + (vn(a * 1.6 + 10.0, seed as f32 * 0.37, seed + 61) - 0.5) * 0.34 + (vn(a * 4.0 + 20.0, 3.3, seed + 63) - 0.5) * 0.12;
        let d = (dx * dx + dy * dy).sqrt() / k;
        if d >= 1.0 {
            return -1.0;
        }
        // flache Oberseite, steile Flanken, Buckel und eine Kante quer
        let dome = (1.0 - d * d).sqrt().powf(0.7);
        let bump = (vn(fx * 0.55, fy * 0.55, seed + 65) - 0.5) * 0.22 + (vn(fx * 1.6, fy * 1.6, seed + 67) - 0.5) * 0.06;
        let ridge = (0.12 - ((dx * 0.8 - dy * 0.6) - (h01(seed, 1, 69) - 0.5) * 0.6).abs()).max(0.0) * 0.8;
        dome + bump * dome + ridge
    };
    let e = 0.5 / S;
    for y in ((cy - ry * 1.3) * S) as i32..=((cy + ry * 1.3) * S) as i32 {
        for x in ((cx - rx * 1.3) * S) as i32..=((cx + rx * 1.3) * S) as i32 {
            let (fx, fy) = fu(x, y);
            let h = hgt(fx, fy);
            if h < 0.0 {
                continue;
            }
            // Neigung aus Nachbarhöhen (Einheiten: Höhe ~ ry)
            let hx = hgt(fx + e, fy).max(0.0) - hgt(fx - e, fy).max(0.0);
            let hy = hgt(fx, fy + e).max(0.0) - hgt(fx, fy - e).max(0.0);
            let (gx, gy) = (hx / (2.0 * e) * ry * 0.5, hy / (2.0 * e) * ry * 0.5);
            let n = {
                let l = (gx * gx + gy * gy + 1.0).sqrt();
                [-gx / l, -gy / l, 1.0 / l]
            };
            let l = n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2];
            let v = l * 0.62 + 0.34 + bias + (vn(fx * 2.2, fy * 2.2, seed + 71) - 0.5) * 0.06;
            // Comic: flache Stufen, Kante quer als Tuschriss
            let (dx, dy) = ((fx - cx) / rx, (fy - cy) / ry);
            let crack = ((dx * 0.8 - dy * 0.6) - (h01(seed, 1, 69) - 0.5) * 0.6).abs() < 0.035 && h > 0.3;
            c.put(x, y, if crack { ink() } else { pk(p, v.clamp(0.0, 1.0)) }, h * ry * 0.8 * S);
        }
    }
}

/// Bemooster Findling (ein bis zwei unregelmäßige Blöcke), feine Körnung, Moos auf den Oberseiten
pub fn rock(name: &str, seed: i32, mossy: bool) -> PropArt {
    let (w, h) = (24, 18);
    let mut c = hd_canvas(w, h);
    let sp_ = stone();
    let mut r = Rng::new(seed as u64);
    // kleiner Nebenblock hinten, großer Block vorn
    let side = if seed % 2 == 0 { 1.0 } else { -1.0 };
    boulder(&mut c, w as f32 * 0.5 + side * 4.5, h as f32 * 0.42, 5.0, 4.2, &sp_, seed + 5, -0.04);
    let (rx, ry) = (w as f32 * r.range(0.34, 0.4), h as f32 * r.range(0.34, 0.4));
    boulder(&mut c, w as f32 * 0.5 - side * 1.5, h as f32 - ry - 1.2, rx, ry, &sp_, seed, 0.02);
    let m = moss();
    for y in 0..c.h {
        for x in 0..c.w {
            if c.a(x, y) == 0 {
                continue;
            }
            let (fx, fy) = fu(x, y);
            // Körnung und Flecken im Stein
            // Comic: einzelne dunkle Flecken statt feiner Körnung
            let g = vn(fx * 1.7, fy * 1.7, seed + 41);
            let i = c.idx(x, y);
            if g < 0.22 {
                c.col[i] = shade(c.col[i], 0.8);
            }
            if mossy && c.a(x, y - 3 * SI) == 0 && vn(fx * 0.8, fy * 0.8, seed) > 0.36 {
                let top = c.a(x, y - SI) == 0;
                let mt = vn(fx * 3.0, fy * 3.0, seed + 47);
                c.tint(x, y, pk(&m, if top { 0.75 + mt * 0.25 } else { 0.5 + mt * 0.25 }), 1.0);
            }
        }
    }
    art(name, c, w as f32 / 2.0, (h - 1) as f32).shadow(20.0, 5.0).circle(12.0)
}

/// Baumstumpf mit Wurzeln und Jahresringen
pub fn stump(name: &str, seed: i32) -> PropArt {
    let (w, h) = (24, 18);
    let mut c = hd_canvas(w, h);
    let bk = bark();
    let cx = w as f32 / 2.0;
    roots(&mut c, cx, h as f32 - 2.0, 8.0, &bk, 4, seed);
    dome(&mut c, cx, h as f32 - 7.0, 5.5, 5.0, &bk, 3.0, 4.0, 0.3, 0.0);
    bark_tex(&mut c, seed, 0.4);
    let (ty, rx, ry) = (h as f32 - 11.0, 4.5, 2.0);
    let wood = pal(&[0x6A4A2C, 0x8A6A44, 0xA4804E, 0xB89462]);
    for y in ((ty - ry) * S) as i32..=((ty + ry) * S) as i32 {
        for x in ((cx - rx) * S) as i32..=((cx + rx) * S) as i32 {
            let (fx, fy) = fu(x, y);
            let (dx, dy) = ((fx - cx) / rx, (fy - ty) / ry);
            let d = (dx * dx + dy * dy).sqrt();
            if d > 1.0 {
                continue;
            }
            let q = d * 4.2 + vn(fx * 1.3, fy * 2.0, seed + 5) * 0.5;
            let ring = (q - q.floor() < 0.18) as i32 as f32;
            let v = 0.85 - d * 0.35 - ring * 0.45 - dx * 0.1;
            c.put(x, y, if ring > 0.5 { shade(wood[0], 0.6) } else { pk(&wood, v) }, 4.6 * S);
        }
    }
    art(name, c, cx, (h - 2) as f32).shadow(14.0, 4.0).circle(9.0)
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

/// Bodenarten an einem Pixel: die zwei stärksten Arten (Eckwerte der Kachel bilinear gewichtet, mit
/// Rauschen an der Grenze), Abstand ihrer Gewichte (0 = genau auf der Grenze)
fn ground_mix(px: i32, py: i32, corners: &dyn Fn(i32, i32) -> Option<[u8; 4]>) -> Option<(u8, u8, f32)> {
    let (tx, ty) = (px.div_euclid(32), py.div_euclid(32));
    let c = corners(tx, ty)?;
    if c.iter().all(|&v| v == c[0]) {
        return Some((c[0], c[0], 1.0));
    }
    let (u, v) = ((px.rem_euclid(32) as f32 + 0.5) / 32.0, (py.rem_euclid(32) as f32 + 0.5) / 32.0);
    let w = [(1.0 - u) * (1.0 - v), u * (1.0 - v), (1.0 - u) * v, u * v];
    let (fx, fy) = (px as f32, py as f32);
    let mut top = [(c[0], f32::MIN), (c[0], f32::MIN)];
    for k in 0..4 {
        let cl = c[k];
        if (0..k).any(|j| c[j] == cl) {
            continue;
        }
        let sc: f32 = (0..4).filter(|&j| c[j] == cl).map(|j| w[j]).sum::<f32>() + (vn(fx * 0.11, fy * 0.11, 40 + cl as i32) - 0.5) * 0.42 + (vn(fx * 0.45, fy * 0.45, 7 + cl as i32) - 0.5) * 0.14;
        if sc > top[0].1 {
            top[1] = top[0];
            top[0] = (cl, sc);
        } else if sc > top[1].1 {
            top[1] = (cl, sc);
        }
    }
    if top[1].1 == f32::MIN {
        return Some((top[0].0, top[0].0, 1.0));
    }
    Some((top[0].0, top[1].0, top[0].1 - top[1].1))
}

/// Halme im Feinraster des Bodens (1 px): je Zelle 4 × 5 px ein Halm (heller Strich, dunkler Fuß);
/// liefert den Tonzuschlag
fn blades(px: i32, py: i32, seed: i32, dens: f32) -> f32 {
    let (cx, cy) = (px.div_euclid(4), py.div_euclid(5));
    if h01(cx, cy, seed) > dens {
        return 0.0;
    }
    let bx = cx * 4 + (h01(cx, cy, seed + 1) * 4.0) as i32;
    let base = cy * 5 + 4;
    let hgt = 2 + (h01(cx, cy, seed + 2) * 3.0) as i32;
    let lean = if h01(cx, cy, seed + 3) < 0.5 { -1 } else { 1 };
    let dy = base - py;
    // Comic: Halm als dunkler Tuschstrich
    if dy >= 0 && dy < hgt && px == bx + if dy * 2 >= hgt + 1 { lean } else { 0 } {
        return -0.32;
    }
    0.0
}

/// Kiesel (Zellen 7 px): kleine Kuppe, hell oben links, Schatten unten rechts; Tonzuschlag
fn pebbles(px: i32, py: i32, seed: i32, dens: f32) -> f32 {
    let (cx, cy) = (px.div_euclid(7), py.div_euclid(7));
    if h01(cx, cy, seed) > dens {
        return 0.0;
    }
    let (ox, oy) = (cx as f32 * 7.0 + 2.0 + h01(cx, cy, seed + 1) * 3.0, cy as f32 * 7.0 + 2.0 + h01(cx, cy, seed + 2) * 3.0);
    let r = 1.5 + h01(cx, cy, seed + 3) * 1.2;
    let (dx, dy) = ((px as f32 + 0.5 - ox) / r, (py as f32 + 0.5 - oy) / (r * 0.8));
    let d2 = dx * dx + dy * dy;
    // Comic: flache helle Kuppe mit Tuschrand
    if d2 < 0.55 {
        return 0.3;
    }
    if d2 < 1.3 {
        return -9.0;
    }
    0.0
}

/// Ton einer Bodenart von Alegre an (px, py) als Farbe
fn ground_tone(cl: u8, px: i32, py: i32) -> Rgba {
    let (fx, fy) = (px as f32, py as f32);
    let big = vn(fx / 22.0, fy / 22.0, 3);
    let mid = vn(fx / 8.0, fy / 8.0, 5);
    let fine = vn(fx * 0.7, fy * 0.7, 9);
    match cl {
        G_PATH => {
            let p = pal(&[0x3A2A16, 0x4A371D, 0x5A4524, 0x6A542C, 0x7C6336, 0x8E7442]);
            let pb = pebbles(px, py, 31, 0.09);
            if pb < -1.0 {
                return ink();
            }
            pick(&p, band3(0.58 + (big - 0.5) * 0.5 + (mid - 0.5) * 0.3 + (fine - 0.5) * 0.04) + pb)
        }
        G_SAND => {
            let p = pal(&[0x6A583A, 0x7C6C4A, 0x8E7E58, 0xA08E66, 0xB09E74, 0xBEAC84]);
            let pb = pebbles(px, py, 23, 0.06);
            if pb < -1.0 {
                return ink();
            }
            let speck = if h01(px, py, 21) < 0.012 { -0.25 } else { 0.0 };
            pick(&p, band3(0.62 + (big - 0.5) * 0.4 + (mid - 0.5) * 0.15) + pb * 0.6 + speck)
        }
        _ => {
            let shade_g = cl == G_SHADE;
            let p = if shade_g {
                pal(&[0x0D1611, 0x121E15, 0x172818, 0x1E321B, 0x253C1F, 0x2E4823, 0x3A5427])
            } else {
                pal(&[0x262C0E, 0x323A12, 0x3E4816, 0x4B561B, 0x586420, 0x667327, 0x7A8733])
            };
            // große dunkle Flecken (Schatten, feuchtes Gras), mittleres Wogen, feines Korn, Halme
            let big2 = vn(fx / 12.0 + 17.0, fy / 12.0, 8);
            // Comic: drei flache Stufen mit verrauschten Grenzen, Halme als Tuschstriche
            let mut t = band3(0.64 + (big - 0.5) * 0.6 - (0.3 - big2).max(0.0) * 0.5 + (mid - 0.5) * 0.28 + (fine - 0.5) * 0.05);
            t += blades(px, py, 51, 0.16 + mid * 0.2);
            // Grasbüschel: kleines „ʌ“ aus hellen Halmen (Zellen 18 px) mit Schatten darunter
            let (cx, cy) = (px.div_euclid(18), py.div_euclid(18));
            if h01(cx, cy, 51) < 0.32 + mid * 0.2 {
                let (ox, oy) = (cx * 18 + 2 + (h01(cx, cy, 52) * 14.0) as i32, cy * 18 + 4 + (h01(cx, cy, 53) * 12.0) as i32);
                let (dx, dy) = (px - ox, py - oy);
                // Mittelhalm, zwei nach außen gebogene Seitenhalme
                if (dx == 0 && (-5..=0).contains(&dy)) || (dx.abs() == 1 && (-2..=0).contains(&dy)) || (dx.abs() == 2 && (-4..=-3).contains(&dy)) {
                    return pick(&p, 0.0);
                }
            }
            // Blumen (auf der Wiese), Herbstblätter (im Schatten): 2 × 2 px mit Schatten
            let (gx, gy) = (px.div_euclid(26), py.div_euclid(26));
            if h01(gx, gy, 61) < if shade_g { 0.18 } else { 0.4 } {
                let (ox, oy) = (gx * 26 + 4 + (h01(gx, gy, 62) * 18.0) as i32, gy * 26 + 4 + (h01(gx, gy, 63) * 18.0) as i32);
                let (dx, dy) = (px - ox, py - oy);
                if (0..2).contains(&dx) && (0..2).contains(&dy) {
                    let k = (h01(gx, gy, 64) * 4.0) as usize;
                    let f = if shade_g { [hex(0x8A5A24), hex(0x9E6A2A), hex(0x6A4A20), hex(0x5A86D0)][k] } else { [hex(0x5A86D8), hex(0xE2C040), hex(0xD87A30), hex(0xE6E2D2)][k] };
                    return if (dx, dy) == (0, 0) { shade(f, 1.12) } else { f };
                }
                if (dy == 2 && (0..2).contains(&dx)) || (dy >= 0 && dy < 2 && (dx == -1 || dx == 2)) || (dy == -1 && (0..2).contains(&dx)) {
                    return ink();
                }
            }
            pick(&p, t)
        }
    }
}

/// Farbe eines Bodenpixels im Waldstil (HD: weiche Töne, 1 px feine Halme und Kiesel; der Shader
/// filtert den Boden im Startgebiet bilinear). `corners` liefert die Eckwerte einer Kachel (`G_*`).
pub fn ground_px(px: i32, py: i32, corners: &dyn Fn(i32, i32) -> Option<[u8; 4]>) -> Option<Rgba> {
    let (a, b, d) = ground_mix(px, py, corners)?;
    let mut col = ground_tone(a, px, py);
    if a != b {
        // weicher, ausgefranster Übergang; dunkler Saum am Pfad, wo Gras angrenzt (Halme werfen Schatten)
        // Comic: harte Grenze mit Tuschlinie, wo Pfad oder Sand an Gras stößt
        let m = 0.5 * (1.0 - smooth01(d / 0.02));
        if m > 0.0 {
            col = mix(col, ground_tone(b, px, py), m);
        }
        let path = |k: u8| k == G_PATH || k == G_SAND;
        if path(a) != path(b) && d < 0.022 {
            col = mix(col, ink(), 0.8);
        } else if path(a) && !path(b) && d < 0.09 {
            col = shade(col, 0.78);
        }
    }
    Some(col)
}

/// Comic: Bodenton auf drei flache Stufen
fn band3(t: f32) -> f32 {
    if t < 0.45 {
        0.3
    } else if t < 0.68 {
        0.56
    } else {
        0.8
    }
}

/// 0..1 → weich (Smoothstep), außerhalb begrenzt
fn smooth01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Ton einer Bodenart von La Isla Oscura: Schlamm, Fels, Moos, totes Gras
fn ground_tone_dark(cl: u8, px: i32, py: i32) -> Rgba {
    let (fx, fy) = (px as f32, py as f32);
    let big = vn(fx / 20.0, fy / 20.0, 13);
    let mid = vn(fx / 8.0, fy / 8.0, 15);
    let fine = vn(fx * 0.7, fy * 0.7, 19);
    let p = match cl {
        0 => pal(&[0x221E1A, 0x2C2722, 0x36302A, 0x403932, 0x4C443A, 0x5A5044]),
        1 => pal(&[0x1A1E22, 0x22282C, 0x2C3236, 0x363E42, 0x42494C, 0x525A5C]),
        2 => pal(&[0x111814, 0x161F18, 0x1C281D, 0x223222, 0x2A3C27, 0x34482E]),
        _ => pal(&[0x22221A, 0x2C2C20, 0x363626, 0x40402C, 0x4C4A32, 0x5A5638]),
    };
    let mut t = band3(0.58 + (big - 0.5) * 0.5 + (mid - 0.5) * 0.3 + (fine - 0.5) * 0.04);
    match cl {
        1 => {
            // unregelmäßige Felsplatten (Voronoi): dunkle Risse an den Grenzen, je Platte ein Ton
            let (d1, d2, id) = worley(fx / 14.0 + vn(fx / 10.0, fy / 10.0, 77) * 0.6, fy / 11.0, 0, 75);
            let e = d2 - d1;
            t += ((id % 3) as f32 - 1.0) * 0.12;
            // Comic: Risse als Tusche, Lichtkante als flaches Band
            if e < 0.045 {
                return ink();
            }
            if e < 0.11 {
                t += 0.12;
            }
        }
        0 => {
            let pb = pebbles(px, py, 81, 0.14);
            if pb < -1.0 {
                return ink();
            }
            t += pb;
        }
        _ => t += blades(px, py, 91, 0.3),
    }
    pick(&p, t)
}

/// Bodenarten von La Isla Oscura (Eckwerte wie der dunkle PixelLab-Satz) im selben HD-Malstil wie
/// Alegre, aber dunkel
pub fn ground_px_dark(px: i32, py: i32, corners: &dyn Fn(i32, i32) -> Option<[u8; 4]>) -> Option<Rgba> {
    let (a, b, d) = ground_mix(px, py, corners)?;
    let mut col = ground_tone_dark(a, px, py);
    if a != b {
        let m = 0.5 * (1.0 - smooth01(d / 0.02));
        if m > 0.0 {
            col = mix(col, ground_tone_dark(b, px, py), m);
        }
        if d < 0.02 {
            col = mix(col, ink(), 0.6);
        }
    }
    Some(col)
}
