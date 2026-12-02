//! Riesenspinne des Schlunds, Redesign (2.12.): anatomisch gebaut – Vorderleib mit Rillen und acht
//! glühenden Augen (zwei große, sechs kleine), Kieferklauen mit Giftzähnen und Gifttropfen, Taster,
//! dünne Taille, mächtiger Hinterleib mit samtiger Behaarung, roter Totenkopf-Zeichnung und
//! Spinnwarzen; acht Beine aus Hüfte, Schenkel, Knie, Schiene und Fuß mit Gelenkringen, hellen
//! Bändern und Borsten. Gang im Wechsel zweier Vierergruppen (L1 R2 L3 R4 / R1 L2 R3 L4), Aufbäumen
//! und Zustoßen beim Angriff, eingerollte Beine im Tod. `beasts` skaliert, dreht und rendert.

use crate::beasts::P;
use crate::rig::*;
use std::f32::consts::{PI, TAU};

fn v(x: f32, y: f32, z: f32) -> V3 {
    [x, y, z]
}

/// Ein Bein von der Hüfte `b` zum Fuß `f`, Knie hoch über der Mitte, Schiene geknickt
#[allow(clippy::too_many_arguments)]
fn leg(r: &mut Rig, b: V3, f: V3, knee_up: f32, out: V3, m: (u16, u16, u16, u16), seed: i32) {
    let (seg, joint, band, hair) = m;
    let mid = mulv(add(b, f), 0.5);
    let k = add(add(mid, mulv(sub(b, f), 0.12)), add(v(0.0, 0.0, knee_up), mulv(out, 2.0)));
    let t = add(add(mulv(k, 0.38), mulv(f, 0.62)), v(0.0, 0.0, knee_up * 0.32));
    let coxa = add(b, mulv(out, 1.6));
    r.tube(&[b, coxa], 1.9, 1.7, seg);
    r.tube(&[coxa, k], 1.65, 1.25, seg);
    r.ball(k, 1.45, joint);
    r.tube(&[k, t], 1.2, 0.9, seg);
    r.ball(t, 1.0, joint);
    r.tube(&[t, f], 0.85, 0.35, seg);
    // helle Bänder an den Gelenken
    for (p, d, rr) in [(k, sub(t, k), 1.3), (t, sub(f, t), 0.95)] {
        let dn = norm(d);
        r.tube(&[add(p, mulv(dn, 1.2)), add(p, mulv(dn, 2.2))], rr, rr * 0.95, band);
    }
    // Borsten an Schenkel und Schiene
    for i in 0..5 {
        let tt = 0.2 + i as f32 * 0.15;
        let a = add(mulv(coxa, 1.0 - tt), mulv(k, tt));
        let lean = if (i + seed) % 2 == 0 { 1.0 } else { -0.6 };
        r.spike(a, add(a, add(v(0.0, 0.0, 1.6), mulv(out, 1.2 * lean))), 0.22, hair);
        let b2 = add(mulv(k, 1.0 - tt), mulv(t, tt));
        r.spike(b2, add(b2, add(v(0.0, 0.0, 1.2), mulv(out, 1.0))), 0.18, hair);
    }
}

/// Die Spinne als Rig (Grundmaß, `beasts` skaliert mit `Kind.sc`); Blick nach +y
pub fn build(r: &mut Rig, p: &P) {
    let shell = r.mat(mat(0x221C20).pat(Pat::Fur(1.0)).spec(130));
    let groove = r.mat(mat(0x0E0A0C));
    let abd = r.mat(mat(0x2A2026).pat(Pat::Fur(1.5)).spec(70));
    let mark = r.mat(mat(0x9A2018).spec(60));
    let mark_l = r.mat(mat(0xD0B080).spec(40));
    let leg_m = r.mat(mat(0x2C2226).pat(Pat::Fur(0.9)).spec(95));
    let joint = r.mat(mat(0x3E3034).spec(60));
    let band = r.mat(mat(0x7A4430).pat(Pat::Fur(0.8)).spec(40));
    let hair = r.mat(mat(0x5A4A40).spec(20));
    let eye_big = r.mat(mat(0xF04A2A).glow(1.3).bias(0.4).spec(240));
    let eye_s = r.mat(mat(0xC83A24).glow(0.9).bias(0.3).spec(220));
    let fang = r.mat(mat(0x120E0E).spec(230));
    let fang_t = r.mat(mat(0x7A1E14).spec(200));
    let venom = r.mat(mat(0xA8D070).glow(0.6).bias(0.3).spec(240).soft());
    let silk = r.mat(mat(0xD8DCD0).soft().bias(0.25));

    // Haltung: Aufbäumen (ausholen), Zustoßen, Atmen, Wippen im Gang
    let wind = (-p.atk).max(0.0);
    let strike = p.atk.max(0.0);
    let bz = 20.0 + p.bob * 0.6 + wind * 7.0 - strike * 2.0 + if p.moving { (p.walk * 2.0).sin() * 0.9 } else { 0.0 };
    let lunge = strike * 6.0 - wind * 2.0;
    let pitch = wind * 0.42 - strike * 0.18;
    let piv = v(0.0, 0.0, bz);
    let tf = |q: V3| -> V3 {
        let d = sub(q, piv);
        let (s, c) = pitch.sin_cos();
        add(v(d[0], d[1] * c - d[2] * s, d[1] * s + d[2] * c), add(piv, v(0.0, lunge, 0.0)))
    };

    // ---------------- Beine (vorn → hinten), Hüften rund um den Vorderleib
    let angs = [62.0f32, 26.0, -10.0, -44.0];
    let reach = [31.0f32, 33.0, 32.0, 31.0];
    for side in [-1.0f32, 1.0] {
        for (i, (&deg, &rr)) in angs.iter().zip(reach.iter()).enumerate() {
            let a = deg.to_radians();
            let dir = v(side * a.cos(), a.sin(), 0.0);
            let base = tf(add(v(0.0, 5.5, bz - 0.6), v(dir[0] * 5.4, dir[1] * 6.0, 0.0)));
            // Gruppe A: L1 R2 L3 R4, Gruppe B: die anderen
            let group_a = (i % 2 == 0) == (side < 0.0);
            let ph = p.walk + if group_a { 0.0 } else { PI };
            let (step, lift) = if p.moving { (ph.sin() * 5.5, ph.cos().max(0.0) * 4.5) } else { (0.0, 0.0) };
            let mut foot = add(v(dir[0] * rr, 5.5 + dir[1] * rr * 0.92 + step, 0.0), v(0.0, lunge * 0.4, lift));
            let mut knee = 13.0 + i as f32 * 0.8;
            // Vorderbeine: beim Ausholen hoch erhoben, beim Zustoßen nach vorn geschlagen
            if i < 2 && wind > 0.0 {
                let up = if i == 0 { 1.0 } else { 0.55 };
                foot = add(foot, v(-side * 4.0 * wind * up, 9.0 * wind * up, 22.0 * wind * up));
                knee += 6.0 * wind * up;
            }
            if i < 2 && strike > 0.0 {
                foot = add(foot, v(0.0, 9.0 * strike, 0.0));
            }
            // Beine zucken im Stehen
            if !p.moving && p.atk == 0.0 && i == 0 && (p.t * TAU * 2.0 + side).sin() > 0.75 {
                foot = add(foot, v(0.0, 1.0, 2.0));
            }
            if p.dead {
                // eingerollt: nach dem Umdrehen (auf dem Rücken) ragen die Beine gekrümmt nach oben
                foot = add(add(base, mulv(dir, 7.0)), v(0.0, 0.0, -8.0));
                knee = 2.5;
            }
            let out = norm(v(dir[0], dir[1] * 0.4, 0.0));
            leg(r, base, foot, knee, out, (leg_m, joint, band, hair), i as i32);
        }
    }
    // ---------------- Vorderleib mit Rillen, Augen, Kieferklauen, Taster
    let ce = tf(v(0.0, 6.0, bz));
    r.ell(ce, v(6.6, 7.6, 3.9), shell);
    for k in 0..6 {
        let a = PI * 0.15 + k as f32 * PI * 0.14;
        let o = v(a.cos() * 5.0, 6.0 + a.sin() * 5.4 - 2.0, bz + 2.6);
        r.tube(&[tf(v(0.0, 4.6, bz + 3.6)), tf(o)], 0.22, 0.2, groove);
        let o2 = v(-a.cos() * 5.0, o[1], o[2]);
        r.tube(&[tf(v(0.0, 4.6, bz + 3.6)), tf(o2)], 0.22, 0.2, groove);
    }
    for sx in [-1.0f32, 1.0] {
        r.ball(tf(v(sx * 1.25, 12.2, bz + 2.7)), 0.95, eye_big);
        r.ball(tf(v(sx * 2.7, 11.4, bz + 2.6)), 0.55, eye_s);
        r.ball(tf(v(sx * 0.7, 10.8, bz + 3.5)), 0.5, eye_s);
        r.ball(tf(v(sx * 2.2, 10.2, bz + 3.3)), 0.45, eye_s);
        // Kieferklaue mit gebogenem Giftzahn (beim Ausholen gespreizt)
        let spread = 0.6 + wind * 1.6;
        let cb = tf(v(sx * (1.6 + spread * 0.4), 13.0, bz - 1.2));
        r.ell(cb, v(1.6, 1.9, 2.6), shell);
        let tip0 = tf(v(sx * (1.5 + spread), 14.6, bz - 4.0));
        let tip1 = tf(v(sx * (0.6 + spread * 0.5), 15.0, bz - 6.4 + strike * 1.4));
        r.curve(&[tf(v(sx * 1.6, 13.6, bz - 3.0)), tip0, tip1], 0.75, 0.2, fang);
        r.ball(tip1, 0.3, fang_t);
        if strike > 0.3 || wind > 0.5 {
            r.ell(add(tip1, v(0.0, 0.2, -0.9)), v(0.3, 0.3, 0.55), venom);
        }
        // Taster
        let pb = tf(v(sx * 3.0, 11.6, bz - 1.0));
        let pk = tf(v(sx * 5.0, 15.0, bz + 1.2 + wind * 3.0));
        let pt = tf(v(sx * 4.4, 17.6, bz - 2.4 + wind * 4.0));
        r.tube(&[pb, pk, pt], 0.9, 0.7, leg_m);
        r.ball(pt, 0.9, joint);
    }
    // ---------------- Taille und Hinterleib mit Zeichnung und Spinnwarzen
    r.ell(tf(v(0.0, -1.4, bz + 0.6)), v(2.0, 2.2, 1.8), joint);
    let breath = 1.0 + (p.t * TAU).sin() * 0.025;
    let ac = tf(v(0.0, -11.5, bz + 4.4));
    r.ell(ac, v(10.0 * breath, 12.0, 8.6 * breath), abd);
    // Totenkopf-Zeichnung auf dem Rücken: Schädel, Augenhöhlen, Winkelbänder
    let top = |y: f32, dz: f32| tf(v(0.0, -11.5 + y, bz + 4.4 + 8.4 * (1.0 - (y / 12.0).powi(2)).max(0.0).sqrt() + dz));
    r.ell(top(2.4, -0.7), v(4.6, 4.0, 1.3), mark_l);
    for sx in [-1.0f32, 1.0] {
        r.ell(add(top(2.9, -0.2), v(sx * 1.7, 0.0, 0.0)), v(1.25, 1.1, 0.6), groove);
    }
    r.ell(add(top(-1.0, -0.15), v(0.0, 0.0, 0.0)), v(2.2, 1.2, 0.6), mark_l);
    for sx in [-0.9f32, 0.0, 0.9] {
        r.ell(add(top(-1.4, 0.15), v(sx, 0.0, 0.0)), v(0.3, 0.5, 0.4), groove);
    }
    for k in 0..3 {
        let y = -4.2 - k as f32 * 2.6;
        let w = 5.6 - k as f32 * 1.3;
        let c0 = top(y, -0.25);
        r.tube(&[add(c0, v(-w, 0.8, -0.9)), c0, add(c0, v(w, 0.8, -0.9))], 0.75, 0.75, mark);
    }
    for sx in [-1.0f32, 1.0] {
        r.ell(add(ac, v(sx * 8.0, 2.0, 2.0)), v(1.6, 3.0, 2.2), mark);
    }
    for k in 0..3 {
        let o = (k as f32 - 1.0) * 1.0;
        let sb = tf(v(o, -23.0, bz + 2.6));
        r.spike(sb, tf(v(o * 1.4, -25.4, bz + 1.6)), 0.6, joint);
    }
    // Seidenfaden aus den Spinnwarzen beim Spinnen (an der Wand)
    if p.cast > 0 {
        r.tube(&[tf(v(0.0, -25.0, bz + 1.4)), tf(v(0.0, -31.0, bz - 4.0)), v(0.0, -36.0, 0.0)], 0.25, 0.2, silk);
    }
}
