//! Riesenspinne des Schlunds nach dem Bild des Nutzers (2.12.): ein Meeresungeheuer aus Spinne und
//! Krake – acht sehr lange, hoch gewölbte Beine, nass und schieferschwarz, dicht mit Borsten besetzt,
//! rostbraune Gelenkknoten mit Seepocken, Muschelbänke, herabhängende Tangsträhnen; ein gedrungener,
//! bemooster Leib voller Muscheln, Seepocken und Algen; statt Kiefer ein Bart aus hängenden,
//! rosa-violetten Tentakeln mit hellen Saugnäpfen, von denen Schleim tropft (zwei krümmen sich
//! seitlich hoch). Gang in zwei Vierergruppen, Aufbäumen und Zustoßen (Tentakel peitschen nach vorn),
//! eingerollte Beine im Tod. `beasts` skaliert, dreht und rendert.

use crate::beasts::P;
use crate::noise::h01;
use crate::rig::*;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> V3 {
    [x, y, z]
}

struct M {
    leg: u16,
    knob: u16,
    bristle: u16,
    barn: u16,
    mussel: u16,
    mussel_l: u16,
    kelp: u16,
    kelp_d: u16,
    moss: u16,
    moss_d: u16,
    fur: u16,
    tent: u16,
    tent_d: u16,
    sucker: u16,
    slime: u16,
    snail: u16,
    eye: u16,
}

/// Seepocken-Häufchen um den Punkt `c`
fn barnacles(r: &mut Rig, m: &M, c: V3, n: i32, rad: f32, seed: i32) {
    for i in 0..n {
        let a = h01(i, seed, 3) * TAU;
        let d = rad * (0.4 + h01(i, seed, 4) * 0.6);
        let p = add(c, v(a.cos() * d, a.sin() * d, (h01(i, seed, 5) - 0.3) * rad));
        r.ball(p, 0.45 + h01(i, seed, 6) * 0.35, m.barn);
    }
}

/// Miesmuscheln: dunkle, glänzende Schalenpaare um `c`, entlang der Richtung `d`
fn mussels(r: &mut Rig, m: &M, c: V3, d: V3, n: i32, seed: i32) {
    let side = norm(cross(d, v(0.0, 0.0, 1.0)));
    for i in 0..n {
        let t = (i as f32 - n as f32 * 0.5) * 1.3;
        let ang = h01(i, seed, 7) * TAU;
        let off = add(mulv(d, t), add(mulv(side, ang.cos() * 1.6), v(0.0, 0.0, ang.sin() * 1.6)));
        let p = add(c, off);
        let f = norm(add(off, mulv(d, 0.6)));
        r.ell_dir(p, f, v(0.9, 2.0, 0.6), m.mussel);
        r.ell_dir(add(p, mulv(f, 0.4)), f, v(0.7, 1.7, 0.3), m.mussel_l);
    }
}

/// Tangsträhne, die von `a` aus hängt (Länge `len`, wellig)
fn kelp(r: &mut Rig, m: &M, a: V3, len: f32, seed: i32, sway: f32) {
    let n = 6;
    let pts: Vec<V3> = (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let w = (t * 5.0 + seed as f32).sin() * 0.8 * t + sway * t * t;
            add(a, v(w, (seed % 3) as f32 * 0.2 * t, -len * t))
        })
        .collect();
    r.curve(&pts, 1.15, 0.3, if seed % 2 == 0 { m.kelp } else { m.kelp_d });
}

/// Ein langes Spinnenbein: Hüfte `b`, Knie hoch oben, Knöchel, spitzer Fuß `f`
#[allow(clippy::too_many_arguments)]
fn leg(r: &mut Rig, m: &M, b: V3, f: V3, knee_z: f32, out: V3, i: i32, sway: f32) {
    let k = add(add(mulv(b, 0.62), mulv(f, 0.38)), add(v(0.0, 0.0, knee_z - (b[2] * 0.62 + f[2] * 0.38)), mulv(out, 1.5)));
    let an = add(add(mulv(k, 0.3), mulv(f, 0.7)), v(0.0, 0.0, knee_z * 0.28));
    r.curve(&[b, add(mulv(b, 0.5), add(mulv(k, 0.5), v(0.0, 0.0, 1.5))), k], 3.7, 2.9, m.leg);
    r.ell_dir(k, norm(sub(an, b)), v(3.0, 3.4, 3.0), m.knob);
    r.curve(&[k, add(mulv(k, 0.5), add(mulv(an, 0.5), mulv(out, 1.0))), an], 2.8, 2.1, m.leg);
    r.ell_dir(an, norm(sub(f, k)), v(2.2, 2.6, 2.2), m.knob);
    r.curve(&[an, add(mulv(an, 0.5), mulv(f, 0.5)), f], 2.0, 0.4, m.leg);
    barnacles(r, m, k, 7, 2.2, i * 11 + 1);
    barnacles(r, m, an, 4, 1.4, i * 11 + 2);
    // Borsten: dicht, nach außen und oben gesträubt
    for (s0, s1, n, rr) in [(b, k, 18, 3.4f32), (k, an, 15, 2.6), (an, f, 9, 1.7)] {
        let d = norm(sub(s1, s0));
        let side = norm(cross(d, v(0.0, 0.0, 1.0)));
        for j in 0..n {
            let t = (j as f32 + 0.5) / n as f32;
            let p = add(mulv(s0, 1.0 - t), mulv(s1, t));
            let a = h01(j, i * 7 + n, 9) * TAU;
            let dirv = norm(add(mulv(side, a.cos()), v(0.0, 0.0, a.sin().abs() * 0.8 + 0.2)));
            let base = add(p, mulv(dirv, rr * 0.8));
            r.spike(base, add(base, mulv(dirv, 1.6 + h01(j, i, 13) * 1.6)), 0.2, m.bristle);
        }
    }
    // Muschelbank an jedem zweiten Bein, Tang von Schenkel und Knie
    if i % 2 == 0 {
        let mid = add(mulv(k, 0.45), mulv(an, 0.55));
        mussels(r, m, mid, norm(sub(an, k)), 6, i * 5 + 3);
    } else {
        mussels(r, m, add(mulv(b, 0.4), mulv(k, 0.6)), norm(sub(k, b)), 4, i * 5 + 4);
    }
    for j in 0..4 {
        let t = 0.35 + j as f32 * 0.18;
        let a = add(mulv(b, 1.0 - t), mulv(k, t));
        kelp(r, m, add(a, v(0.0, 0.0, -2.4)), 8.0 + h01(j, i, 21) * 12.0, i * 4 + j, sway);
    }
    for j in 0..3 {
        let t = 0.15 + j as f32 * 0.25;
        let a = add(mulv(k, 1.0 - t), mulv(an, t));
        kelp(r, m, add(a, v(0.0, 0.0, -1.8)), 7.0 + h01(j, i, 23) * 10.0, i * 4 + j + 1, sway);
    }
}

/// Ein Tentakel aus dem Gesicht: von `a` hängend, Spitze eingerollt; Saugnäpfe an der Unterseite
#[allow(clippy::too_many_arguments)]
fn tentacle(r: &mut Rig, m: &M, a: V3, dir: V3, len: f32, curl: f32, rad: f32, i: i32, sway: f32) {
    let n = 9;
    let mut pts = vec![];
    let mut p = a;
    let mut d = norm(dir);
    let seg = len / n as f32;
    for k in 0..=n {
        pts.push(p);
        // erst fallen, dann einrollen
        let t = k as f32 / n as f32;
        let turn = curl * t * t * 0.55;
        let (s, c) = turn.sin_cos();
        d = norm(v(d[0] * c - d[2] * s * 0.3 + sway * 0.04, d[1], d[2] * c + d[0] * s * 0.3 + if curl.abs() > 1.5 { 0.0 } else { -0.05 }));
        p = add(p, mulv(d, seg));
        if p[2] < 0.6 {
            p[2] = 0.6;
        }
    }
    r.curve(&pts, rad, rad * 0.18, if i % 3 == 0 { m.tent_d } else { m.tent });
    // Saugnäpfe
    for k in 1..n {
        let t = k as f32 / n as f32;
        let q = pts[k];
        let rr = rad * (1.0 - t * 0.8);
        r.ball(add(q, v(0.0, rr * 0.9, -rr * 0.5)), rr * 0.42, m.sucker);
    }
    // Schleimfaden von der Mitte
    if i % 2 == 0 {
        let q = pts[n / 2];
        r.tube(&[q, add(q, v(0.2, 0.3, -(q[2] - 0.5).min(7.0)))], 0.22, 0.12, m.slime);
    }
}

/// Die Spinne als Rig (Grundmaß, `beasts` skaliert mit `Kind.sc`); Blick nach +y
pub fn build(r: &mut Rig, p: &P) {
    let m = M {
        leg: r.mat(mat(0x1E2428).pat(Pat::Fur(1.1)).spec(170)),
        knob: r.mat(mat(0x3E2C1E).pat(Pat::Spots(0.9)).spec(70)),
        bristle: r.mat(mat(0x2E2620).spec(40)),
        barn: r.mat(mat(0xC8B896).pat(Pat::Spots(0.8)).spec(60)),
        mussel: r.mat(mat(0x161A24).spec(230)),
        mussel_l: r.mat(mat(0x2A3240).spec(240)),
        kelp: r.mat(mat(0x8A8A2E).pat(Pat::Stripes(1.6)).spec(170)),
        kelp_d: r.mat(mat(0x4E5A22).pat(Pat::Stripes(1.6)).spec(130)),
        moss: r.mat(mat(0x3A4628).pat(Pat::Fur(0.8)).spec(90)),
        moss_d: r.mat(mat(0x262E1C).pat(Pat::Spots(1.2)).spec(70)),
        fur: r.mat(mat(0x5A4A30).pat(Pat::Fur(0.9)).spec(30)),
        tent: r.mat(mat(0x7E4C52).pat(Pat::Spots(1.1)).spec(220)),
        tent_d: r.mat(mat(0x5E343C).pat(Pat::Spots(1.1)).spec(210)),
        sucker: r.mat(mat(0xD8B4A8).spec(120)),
        slime: r.mat(mat(0xA8C4A0).spec(250).bias(0.25).soft()),
        snail: r.mat(mat(0xB8702A).pat(Pat::Stripes(0.8)).spec(160)),
        eye: r.mat(mat(0xC8D06A).glow(0.7).bias(0.3).spec(240)),
    };
    // Haltung: Aufbäumen (ausholen), Zustoßen, Atmen, Wippen im Gang, Schwanken von Tang und Tentakeln
    let wind = (-p.atk).max(0.0);
    let strike = p.atk.max(0.0);
    let bz = 24.0 + p.bob * 0.7 + wind * 8.0 - strike * 3.0 + if p.moving { (p.walk * 2.0).sin() * 1.0 } else { 0.0 };
    let lunge = strike * 7.0 - wind * 2.0;
    let pitch = wind * 0.4 - strike * 0.16;
    let sway = (p.t * TAU + p.walk).sin() * 2.0 + strike * 3.0;
    let piv = v(0.0, 0.0, bz);
    let tf = |q: V3| -> V3 {
        let d = sub(q, piv);
        let (s, c) = pitch.sin_cos();
        add(v(d[0], d[1] * c - d[2] * s, d[1] * s + d[2] * c), add(piv, v(0.0, lunge, 0.0)))
    };
    // ---------------- acht lange Beine, hoch gewölbt (vorn → hinten)
    let angs = [58.0f32, 24.0, -12.0, -46.0];
    let reach = [44.0f32, 46.0, 45.0, 42.0];
    for side in [-1.0f32, 1.0] {
        for (i, (&deg, &rr)) in angs.iter().zip(reach.iter()).enumerate() {
            let a = deg.to_radians();
            let dir = v(side * a.cos(), a.sin(), 0.0);
            let base = tf(add(v(0.0, 3.0, bz - 0.5), v(dir[0] * 7.0, dir[1] * 7.5, 0.0)));
            let group_a = (i % 2 == 0) == (side < 0.0);
            let ph = p.walk + if group_a { 0.0 } else { PI };
            let (step, lift) = if p.moving { (ph.sin() * 7.0, ph.cos().max(0.0) * 6.0) } else { (0.0, 0.0) };
            let mut foot = add(v(dir[0] * rr, 3.0 + dir[1] * rr * 0.9 + step, 0.0), v(0.0, lunge * 0.4, lift));
            let mut knee = 46.0 + (1.5 - i as f32).abs() * -2.5;
            if i < 2 && wind > 0.0 {
                let up = if i == 0 { 1.0 } else { 0.6 };
                foot = add(foot, v(-side * 6.0 * wind * up, 10.0 * wind * up, 24.0 * wind * up));
                knee += 8.0 * wind * up;
            }
            if i < 2 && strike > 0.0 {
                foot = add(foot, v(0.0, 10.0 * strike, 0.0));
            }
            if !p.moving && p.atk == 0.0 && i == 0 && (p.t * TAU * 2.0 + side).sin() > 0.75 {
                foot = add(foot, v(0.0, 1.0, 3.0));
            }
            if p.dead {
                foot = add(add(base, mulv(dir, 10.0)), v(0.0, 0.0, -10.0));
                knee = bz - 4.0;
            }
            let out = norm(v(dir[0], dir[1] * 0.4, 0.0));
            leg(r, &m, base, foot, knee, out, i as i32 + if side < 0.0 { 0 } else { 4 }, sway);
        }
    }
    // ---------------- Hinterleib: bemoost, behaart, Muscheln, Tang
    let ac = tf(v(0.0, -13.0, bz + 5.0));
    r.ell(ac, v(13.5, 14.0, 10.0), m.moss_d);
    r.ell(add(ac, v(0.0, 1.0, 1.4)), v(12.6, 12.8, 9.4), m.moss);
    // Muschelbänke, Seepocken und Algenfladen auf der Oberfläche des Hinterleibs
    for k in 0..26 {
        let a = h01(k, 41, 1) * TAU;
        let rr = 0.15 + h01(k, 41, 2) * 0.75;
        let p0 = add(ac, v(a.cos() * 13.0 * rr, a.sin() * 13.6 * rr + 1.0, 1.4 + 9.6 * (1.0 - rr * rr).max(0.05).sqrt()));
        match k % 3 {
            0 => mussels(r, &m, p0, norm(v(a.cos(), a.sin(), 0.3)), 4, k),
            1 => barnacles(r, &m, p0, 7, 2.2, k + 50),
            _ => r.ell(p0, v(2.8, 2.4, 1.0), if k % 2 == 0 { m.kelp_d } else { m.kelp }),
        }
    }
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let rim = add(ac, v(a.cos() * 10.8, a.sin() * 11.5, -1.0));
        kelp(r, &m, rim, 6.0 + h01(k, 43, 1) * 10.0, k + 3, sway);
        r.spike(add(rim, v(0.0, 0.0, 2.0)), add(rim, v(a.cos() * 3.0, a.sin() * 3.0, 3.6)), 0.5, m.fur);
    }
    // ---------------- Vorderleib: Algenpanzer, Muscheln obenauf, Seepocken, Haarkranz
    let ce = tf(v(0.0, 4.0, bz));
    r.ell(ce, v(10.4, 11.0, 6.6), m.moss_d);
    r.ell(add(ce, v(0.0, 0.6, 1.2)), v(9.6, 10.2, 6.0), m.moss);
    for k in 0..12 {
        let a = h01(k, 31, 1) * TAU;
        let rr = 0.3 + h01(k, 31, 2) * 0.6;
        let p0 = add(ce, v(a.cos() * 9.0 * rr, a.sin() * 9.6 * rr, 6.4 * (1.0 - rr * rr).sqrt() + 0.6));
        mussels(r, &m, p0, norm(v(a.cos(), a.sin(), 0.2)), 3, k + 70);
    }
    barnacles(r, &m, add(ce, v(0.0, 4.0, 4.6)), 26, 6.0, 33);
    // Algenfladen und über den Rücken hängender Tang
    for k in 0..9 {
        let a = h01(k, 37, 1) * TAU;
        let p0 = add(ce, v(a.cos() * 6.5, a.sin() * 7.0, 4.6));
        r.ell(p0, v(2.4, 2.0, 0.9), if k % 2 == 0 { m.kelp_d } else { m.kelp });
    }
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU + 0.3;
        let rim = add(ce, v(a.cos() * 9.6, a.sin() * 10.2, 1.0));
        kelp(r, &m, rim, 8.0 + h01(k, 39, 1) * 10.0, k + 9, sway);
    }
    r.ell(add(ce, v(-3.0, 1.0, 5.2)), v(1.6, 1.4, 1.2), m.snail);
    r.ell(add(ce, v(2.4, -2.0, 5.4)), v(1.2, 1.1, 0.9), m.snail);
    for k in 0..18 {
        let a = k as f32 / 18.0 * TAU;
        let e = add(ce, v(a.cos() * 8.0, a.sin() * 8.8, -0.5));
        r.spike(e, add(e, v(a.cos() * 3.4, a.sin() * 3.4, 1.0 + h01(k, 35, 1) * 2.0)), 0.55, m.fur);
    }
    // kleine, trübe Augen über dem Tentakelbart
    for sx in [-1.0f32, 1.0] {
        r.ball(tf(v(sx * 2.0, 12.0, bz + 2.4)), 0.7, m.eye);
        r.ball(tf(v(sx * 3.6, 11.0, bz + 2.8)), 0.45, m.eye);
    }
    // ---------------- Tentakelbart: hängende Tentakel, zwei krümmen sich seitlich hoch
    let mouth = tf(v(0.0, 12.5, bz - 1.5));
    let reach_f = strike * 8.0;
    for i in 0..9 {
        let fx = (i as f32 - 4.0) / 4.0;
        let a0 = add(mouth, v(fx * 5.0, -fx.abs() * 1.4, -fx.abs() * 0.8));
        let (dir, len, curl, rad) = match i {
            1 => (v(-1.5, 0.9, -0.1), 30.0, 3.6, 2.6),
            7 => (v(1.6, 0.7, 0.6), 27.0, -4.0, 2.4),
            _ => (v(fx * 0.3, 0.5 + reach_f * 0.06, -1.0), 22.0 + h01(i, 7, 1) * 12.0, (h01(i, 7, 2) - 0.5) * 4.0, 2.4 + h01(i, 7, 3) * 0.8),
        };
        tentacle(r, &m, a0, dir, len, curl, rad, i, sway + fx * 2.0);
    }
    // Schleim tropft vom Bart
    for k in 0..5 {
        let x = (k as f32 - 2.0) * 1.8;
        let s0 = add(mouth, v(x, 0.6, -1.0));
        r.tube(&[s0, add(s0, v(0.0, 0.4, -6.0 - h01(k, 9, 1) * 6.0))], 0.28, 0.12, m.slime);
    }
}
