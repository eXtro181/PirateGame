//! HD-Grafik (1.12.): Bilder werden fein überabgetastet gemalt bzw. gerendert und auf die Texeldichte
//! des Atlas (2 Texel je Weltpixel) verkleinert – weiche Kanten und Verläufe statt Pixelraster.

use crate::canvas::Canvas;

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

