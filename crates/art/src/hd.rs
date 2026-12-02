//! HD-Grafik (1.12.): Bilder werden fein überabgetastet gemalt bzw. gerendert und auf die Texeldichte
//! des Atlas (2 Texel je Weltpixel) verkleinert – weiche Kanten und Verläufe statt Pixelraster.

use crate::canvas::Canvas;
use crate::color::mix;

/// Texel je Weltpixel der HD-Bilder im Atlas
pub const K: i32 = 2;

/// Verkleinern um `d` (Kastenfilter): Farbe linear gemittelt aus den deckenden Feinpixeln, deckend
/// ab halber Deckung; Relief und Höhe in die neue Einheit umgerechnet.
pub fn downsample(c: &Canvas, d: i32) -> Canvas {
    let (w, h) = ((c.w + d - 1) / d, (c.h + d - 1) / d);
    let mut o = Canvas::new(w, h);
    o.standing = c.standing;
    let half = (d * d) / 2;
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0f32; 3];
            let mut emi = [0f32; 4];
            let (mut cnt, mut evn) = (0i32, 0i32);
            let (mut rel, mut up, mut ev) = (0f32, 0f32, 0f32);
            for j in 0..d {
                let sy = y * d + j;
                if sy >= c.h {
                    break;
                }
                for i in 0..d {
                    let sx = x * d + i;
                    if sx >= c.w {
                        break;
                    }
                    let k = c.idx(sx, sy);
                    let col = c.col[k];
                    if col[3] == 0 {
                        continue;
                    }
                    cnt += 1;
                    for ch in 0..3 {
                        let v = col[ch] as f32 / 255.0;
                        acc[ch] += v * v;
                    }
                    for ch in 0..4 {
                        emi[ch] += c.emi[k][ch] as f32;
                    }
                    rel += c.rel[k];
                    up += c.up[k] as f32;
                    if c.ev[k] >= 0.0 {
                        ev += c.ev[k];
                        evn += 1;
                    }
                }
            }
            if cnt <= half {
                continue;
            }
            let cf = cnt as f32;
            let i = o.idx(x, y);
            let g = |v: f32| ((v / cf).sqrt() * 255.0 + 0.5).min(255.0) as u8;
            o.col[i] = [g(acc[0]), g(acc[1]), g(acc[2]), 255];
            o.emi[i] = [(emi[0] / cf) as u8, (emi[1] / cf) as u8, (emi[2] / cf) as u8, (emi[3] / cf) as u8];
            o.rel[i] = rel / cf / d as f32;
            o.up[i] = (up / cf) as u8;
            o.ev[i] = if evn * 2 >= cnt { ev / evn as f32 / d as f32 } else { -1.0 };
        }
    }
    o
}

/// Feines Bild fertigstellen: verkleinern und eine dünne dunkle Kontur (1 Texel = ½ Weltpixel)
pub fn finish(c: &Canvas, d: i32, contour: f32) -> Canvas {
    let mut o = downsample(c, d);
    if contour > 0.0 {
        o.outline(true, contour);
    }
    o
}

/// Comic/Tusche: verkleinern und außen eine Tuschkontur (1 Texel, fast schwarz) um alles Deckende
pub fn finish_ink(c: &Canvas, d: i32) -> Canvas {
    let mut o = downsample(c, d);
    let ink = [0x14, 0x11, 0x18, 255];
    let mut add = Vec::new();
    for y in 0..o.h {
        for x in 0..o.w {
            if o.a(x, y) != 0 {
                continue;
            }
            for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                if o.a(x + dx, y + dy) != 0 {
                    let j = o.idx(x + dx, y + dy);
                    add.push((o.idx(x, y), o.rel[j] * 0.5, o.up[j], o.ev[j]));
                    break;
                }
            }
        }
    }
    for (i, r, u, e) in add {
        o.col[i] = ink;
        o.rel[i] = r;
        o.up[i] = u;
        o.ev[i] = e;
    }
    o
}


// ------------------------------------------------------------ Comic-Umsetzer für Pixelbilder

#[inline]
fn lum(c: [u8; 4]) -> f32 {
    (c[0] as f32 * 0.299 + c[1] as f32 * 0.587 + c[2] as f32 * 0.114) / 255.0
}
#[inline]
fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    if (a[3] == 0) != (b[3] == 0) {
        return false;
    }
    if a[3] == 0 {
        return true;
    }
    let d = (a[0] as i32 - b[0] as i32).abs() + (a[1] as i32 - b[1] as i32).abs() + (a[2] as i32 - b[2] as i32).abs();
    d < 40
}

/// Kantenerhaltendes Glätten (Kuwahara, Radius `r`): je Pixel der Mittelwert des ruhigsten der vier
/// Quadranten – Rauschen und Dithering werden zu Flächen, Kanten bleiben scharf
fn kuwahara(c: &Canvas, r: i32) -> Canvas {
    let mut o = c.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            if c.a(x, y) == 0 {
                continue;
            }
            let mut best = (f32::MAX, [0f32; 3]);
            for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (mut n, mut sum, mut s2) = (0f32, [0f32; 3], 0f32);
                for j in 0..=r {
                    for i in 0..=r {
                        let (xx, yy) = (x + i * sx, y + j * sy);
                        if !c.inb(xx, yy) || c.a(xx, yy) == 0 {
                            continue;
                        }
                        let p = c.col[c.idx(xx, yy)];
                        let l = lum(p);
                        n += 1.0;
                        s2 += l * l;
                        for k in 0..3 {
                            sum[k] += p[k] as f32;
                        }
                    }
                }
                if n < 2.0 {
                    continue;
                }
                let mean_l = (sum[0] * 0.299 + sum[1] * 0.587 + sum[2] * 0.114) / 255.0 / n;
                let var = s2 / n - mean_l * mean_l;
                if var < best.0 {
                    best = (var, [sum[0] / n, sum[1] / n, sum[2] / n]);
                }
            }
            if best.0 < f32::MAX {
                let i = c.idx(x, y);
                o.col[i] = [best.1[0] as u8, best.1[1] as u8, best.1[2] as u8, c.col[i][3]];
            }
        }
    }
    o
}

/// Scale2x (EPX) mit Farbtoleranz: verdoppelt und rundet Treppen an Kanten und Umrissen ab
fn scale2x(c: &Canvas) -> Canvas {
    let mut o = Canvas::new(c.w * 2, c.h * 2);
    o.standing = c.standing;
    let get = |x: i32, y: i32| -> (i32, i32) { (x.clamp(0, c.w - 1), y.clamp(0, c.h - 1)) };
    for y in 0..c.h {
        for x in 0..c.w {
            let p = (x, y);
            let a = get(x, y - 1);
            let b = get(x + 1, y);
            let cc = get(x - 1, y);
            let d = get(x, y + 1);
            let col = |q: (i32, i32)| c.col[c.idx(q.0, q.1)];
            let (ca, cb, ccc, cd) = (col(a), col(b), col(cc), col(d));
            let src = [
                if near(ccc, ca) && !near(ccc, cd) && !near(ca, cb) { a } else { p },
                if near(ca, cb) && !near(ca, ccc) && !near(cb, cd) { b } else { p },
                if near(cd, ccc) && !near(cd, cb) && !near(ccc, ca) { cc } else { p },
                if near(cb, cd) && !near(cb, ca) && !near(cd, ccc) { d } else { p },
            ];
            for (k, q) in src.iter().enumerate() {
                let (ox, oy) = (x * 2 + (k as i32 & 1), y * 2 + (k as i32 >> 1));
                let si = c.idx(q.0, q.1);
                let di = o.idx(ox, oy);
                o.col[di] = c.col[si];
                o.emi[di] = c.emi[si];
                o.up[di] = c.up[si];
                o.rel[di] = c.rel[si] * 2.0;
                o.ev[di] = if c.ev[si] < 0.0 { -1.0 } else { c.ev[si] * 2.0 };
            }
        }
    }
    o
}

/// Comic/Tusche-Fassung eines Pixelbilds (1 Texel je Weltpixel) mit 2 Texeln je Weltpixel: geglättet,
/// hochgerechnet, Helligkeit in flachen Stufen, Tuschlinien an starken Helligkeitskanten und außen.
/// Ein Pixel Rand kommt dazu (für die Tusche außen): Anker werden zu `2·a + 2`, die Kronenzeile ebenso.
/// Höhen und Relief sind mitgerechnet.
pub fn comicize(c0: &Canvas) -> Canvas {
    let mut c = Canvas::new(c0.w + 2, c0.h + 2);
    c.standing = c0.standing;
    for y in 0..c0.h {
        for x in 0..c0.w {
            let (s, d) = (c0.idx(x, y), c.idx(x + 1, y + 1));
            c.col[d] = c0.col[s];
            c.rel[d] = c0.rel[s];
            c.emi[d] = c0.emi[s];
            c.up[d] = c0.up[s];
            c.ev[d] = c0.ev[s];
        }
    }
    // erst hochrechnen, dann glätten: so bleiben kleine Einzelheiten (Gesichter, Knöpfe) erhalten
    comic_steps(scale2x(&c))
}

/// Comic/Tusche für ein schon fein gemaltes Bild (z. B. Figuren, mit doppelter Größe gemalt): ein Pixel
/// Rand, kantenerhaltend geglättet, flache Stufen, Tusche innen und außen – ohne Hochrechnen.
/// Anker verschieben sich um (1, 1).
pub fn comic_flat(c0: &Canvas) -> Canvas {
    let mut c = Canvas::new(c0.w + 2, c0.h + 2);
    c.standing = c0.standing;
    for y in 0..c0.h {
        for x in 0..c0.w {
            let (s, d) = (c0.idx(x, y), c.idx(x + 1, y + 1));
            c.col[d] = c0.col[s];
            c.rel[d] = c0.rel[s];
            c.emi[d] = c0.emi[s];
            c.up[d] = c0.up[s];
            c.ev[d] = c0.ev[s];
        }
    }
    comic_steps(c)
}

/// Gemeinsame Comic-Schritte: Kuwahara, sieben Helligkeitsstufen, Tusche an Helligkeitskanten und außen
fn comic_steps(b: Canvas) -> Canvas {
    let mut d = kuwahara(&b, 1);
    // flache Helligkeitsstufen bei gleichem Farbton
    for i in 0..d.col.len() {
        let p = d.col[i];
        if p[3] == 0 {
            continue;
        }
        let l = lum(p).max(0.01);
        let lq = ((l * 7.0).floor() + 0.5) / 7.0;
        let k = lq / l;
        d.col[i] = [(p[0] as f32 * k).min(255.0) as u8, (p[1] as f32 * k).min(255.0) as u8, (p[2] as f32 * k).min(255.0) as u8, p[3]];
    }
    // Tusche innen: an kräftigen Helligkeitssprüngen bekommt die dunklere Seite einen Strich
    let ink = [0x14, 0x11, 0x18, 255];
    let mut lines = Vec::new();
    for y in 0..d.h {
        for x in 0..d.w {
            if d.a(x, y) == 0 {
                continue;
            }
            let l = lum(d.col[d.idx(x, y)]);
            for (dx, dy) in [(1, 0), (0, 1)] {
                if d.a(x + dx, y + dy) == 0 {
                    continue;
                }
                let j = d.idx(x + dx, y + dy);
                let ln = lum(d.col[j]);
                if (l - ln).abs() > 0.24 {
                    lines.push(if l < ln { d.idx(x, y) } else { j });
                }
            }
        }
    }
    for i in lines {
        d.col[i] = mix(d.col[i], ink, 0.7);
    }
    // Tusche außen
    let mut add = Vec::new();
    for y in 0..d.h {
        for x in 0..d.w {
            if d.a(x, y) != 0 {
                continue;
            }
            for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                if d.a(x + dx, y + dy) != 0 {
                    let j = d.idx(x + dx, y + dy);
                    add.push((d.idx(x, y), d.rel[j] * 0.5, d.up[j], d.ev[j]));
                    break;
                }
            }
        }
    }
    for (i, r, u, e) in add {
        d.col[i] = ink;
        d.rel[i] = r;
        d.up[i] = u;
        d.ev[i] = e;
    }
    d
}

// ------------------------------------------------------------ Comic-Effekte und Schrift

/// Trefferzacken (HD, 2 Texel je Weltpixel, Mitte = Anker): gezackter Stern, außen gelb, innen
/// orangerot, schwarze Tuschkontur – das „Peng“ der Comics ohne Schrift
pub fn comic_burst(seed: i32) -> Canvas {
    let n = 64;
    let mut c = Canvas::new(n, n);
    c.standing = false;
    let cx = n as f32 / 2.0;
    let spikes = 11;
    let rad = |a: f32, k: f32| -> f32 {
        let f = (a / std::f32::consts::TAU * spikes as f32).fract();
        let tri = (f - 0.5).abs() * 2.0;
        let jit = crate::noise::h01((a * 10.0) as i32 / 6, seed, 5) * 0.12;
        (0.5 + 0.5 * tri + jit) * k
    };
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cx);
            let d = (dx * dx + dy * dy).sqrt();
            let a = dy.atan2(dx) + std::f32::consts::PI;
            let ro = rad(a, 29.0);
            if d > ro {
                continue;
            }
            let col = if d > ro - 2.4 {
                [0x14, 0x11, 0x18, 255]
            } else if d < rad(a, 15.0) {
                [0xF2, 0x6A, 0x2A, 255]
            } else {
                [0xFF, 0xE6, 0x5A, 255]
            };
            c.put(x, y, col, 2.0);
            c.glow(x, y, col, 0.35);
        }
    }
    c
}

/// Bewegungsbogen eines Hiebs (HD, Anker = Drehpunkt links Mitte): drei sich verjüngende weiße
/// Bogenstriche mit Tuschkante, nach rechts geöffnet
pub fn comic_swoosh() -> Canvas {
    let (w, h) = (96, 64);
    let mut c = Canvas::new(w, h);
    c.standing = false;
    let (ox, oy) = (6.0, h as f32 / 2.0);
    for (k, r) in [(0, 56.0f32), (1, 46.0), (2, 36.0)] {
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 + 0.5 - ox, y as f32 + 0.5 - oy);
                let a = dy.atan2(dx);
                if a.abs() > 1.05 {
                    continue;
                }
                // Strich: dick in der Mitte des Bogens, spitz an den Enden
                let t = 1.0 - (a.abs() / 1.05);
                let wdt = (1.0 + 2.8 * t) * (1.0 - k as f32 * 0.22);
                let d = ((dx * dx + dy * dy).sqrt() - r).abs();
                if d > wdt + 1.2 {
                    continue;
                }
                let col = if d > wdt { [0x14, 0x11, 0x18, 255] } else { [0xF4, 0xF0, 0xE6, 255] };
                c.put(x, y, col, 1.0);
            }
        }
    }
    c
}

/// Handgeletterte Comic-Schrift aus einem Pixelzeichen: zweimal Scale2x (Rundungen), leicht nach
/// rechts geneigt, auf 2 Texel je Pixel verkleinert (deckend ab halber Deckung)
pub fn comic_glyph(g: &Canvas) -> Canvas {
    let mut p = Canvas::new(g.w + 1, g.h);
    for y in 0..g.h {
        for x in 0..g.w {
            let (s, d) = (g.idx(x, y), p.idx(x, y));
            p.col[d] = g.col[s];
        }
    }
    let s4 = scale2x(&scale2x(&p));
    // Neigung: oben eine Viertel-Spalte nach rechts
    let mut sk = Canvas::new(s4.w, s4.h);
    for y in 0..s4.h {
        let off = ((s4.h - 1 - y) as f32 * 0.16) as i32;
        for x in 0..s4.w {
            let xs = x - off;
            if xs >= 0 && xs < s4.w {
                let (a, b) = (s4.idx(xs, y), sk.idx(x, y));
                sk.col[b] = s4.col[a];
            }
        }
    }
    downsample(&sk, 2)
}
