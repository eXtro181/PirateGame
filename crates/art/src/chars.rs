//! Menschliche Figuren in HD-Pixelart (Bild 64×72, Figur ≈ 48 px hoch, Kopf groß wie im
//! Beispiel). Drei Richtungen (vorn, hinten, Seite – links = gespiegelt), alle Animationen
//! über Posen. Spieler (Editor-Optionen), Gegner (Skelette, Ertrunkene), NPCs und Könige (×1.5).

use crate::canvas::Canvas;
use crate::color::*;
use crate::noise::*;
use std::f32::consts::PI;

pub const DIRS: [&str; 3] = ["down", "up", "side"];
pub const ANIMS: [(&str, usize); 10] = [
    ("idle", 4),
    ("walk", 6),
    ("atk", 5),
    ("roll", 5),
    ("hurt", 1),
    ("dead", 1),
    ("cast", 3),
    ("drink", 3),
    ("sit", 1),
    ("shoot", 2),
];
pub const NPC_ANIMS: [(&str, usize); 4] = [("idle", 4), ("walk", 6), ("sit", 1), ("dead", 1)];

/// Welche Animationen ein Bogen braucht: Ausweichrolle und Trinken nur der Spieler,
/// Sitzen nur NPCs und Crew; Gegner und Bosse kämpfen, zaubern und schießen.
pub fn wants_anim(role: Role, anim: &str) -> bool {
    match role {
        Role::Player => true,
        Role::Npc => NPC_ANIMS.iter().any(|x| x.0 == anim),
        Role::Crew => !matches!(anim, "roll" | "drink"),
        Role::Foe => !matches!(anim, "roll" | "drink" | "sit"),
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Player,
    Npc,
    Crew,
    Foe,
}
/// Rolle einer Vorgabe (für `wants_anim`).
pub fn preset_role(name: &str) -> Role {
    if name.starts_with("villager") || (name.starts_with("drown") && !name.starts_with("drowned")) || matches!(name, "lanternMaid" | "smith" | "merchant" | "shipmaster" | "carver" | "smithIlka" | "furWendla" | "mapOrrin" | "witchMabel" | "ghostCaptain") {
        Role::Npc
    } else if name.starts_with("crew") {
        Role::Crew
    } else {
        Role::Foe
    }
}

pub const SKIN: [u32; 4] = [0xE0B896, 0xC49674, 0x9A6A4C, 0x6A4430];
pub const HAIR: [u32; 6] = [0x26201E, 0x5A3A22, 0xB8925A, 0xA8A8A0, 0x8A3A22, 0xE8E4E0];
pub const COATS: [(&str, u32); 6] = [("Weinrot", 0x8A2A30), ("Marine", 0x2E4466), ("Moos", 0x4A5A36), ("Leder", 0x6A4A30), ("Teer", 0x2E2E36), ("Verblichen", 0x6A5A7E)];

pub const LOOK_OPTS: [(&str, &str, &[&str]); 9] = [
    ("Statur", "body", &["Schlank", "Kräftig"]),
    ("Haut", "skin", &["Hell", "Sonnengebräunt", "Bronze", "Dunkel"]),
    ("Haar", "hair", &["Glatze", "Kurz", "Lang", "Zopf", "Wild"]),
    ("Haarfarbe", "hairCol", &["Schwarz", "Braun", "Strohblond", "Grau", "Rost", "Silber"]),
    ("Bart", "beard", &["Keiner", "Stoppeln", "Vollbart", "Zöpfe"]),
    ("Kopf", "hat", &["Nichts", "Dreispitz", "Kopftuch", "Kapuze", "Kapitänshut"]),
    ("Mantel", "coat", &["Weinrot", "Marine", "Moos", "Leder", "Teer", "Verblichen"]),
    ("Augenklappe", "patch", &["Nein", "Ja"]),
    ("Geschlecht", "sex", &["Mann", "Frau"]),
];

#[derive(Clone, Debug)]
pub struct Look {
    /// Frauenfigur: schmalere Schultern, Taille, Mieder mit Schnürung, Wimpern, Lippen, kein Bart
    pub female: bool,
    pub body: i32,
    pub skin: u32,
    pub hair: i32,
    pub hair_col: u32,
    pub beard: i32,
    pub hat: i32,
    pub hat_col: u32,
    pub band_col: u32,
    pub coat: u32,
    pub pants: u32,
    pub shirt: u32,
    pub patch: bool,
    pub weapon: Option<&'static str>,
    /// Größe der Waffe (die Spielerfigur führt eine größere Klinge, 1 = normal)
    pub weapon_scale: f32,
    pub skeleton: bool,
    pub rags: bool,
    pub drowned: bool,
    pub robe: bool,
    pub apron: bool,
    pub hood_glow: bool,
    pub eye_col: u32,
    pub hold_lantern: Option<u32>,
    pub crown: Option<u32>,
    pub aura: Option<u32>,
    pub cast_col: u32,
    pub horns: bool,
    pub sash: Option<u32>,
    /// Fischkopf mit Flossenkamm (Tiefen-Pirat)
    pub fish: bool,
    /// Hauer (Ork)
    pub tusks: bool,
    /// Totenkopf-Bemalung (Voodoo)
    pub skull_paint: bool,
    /// Flügel: Farbe, Art (0 = Federn, 1 = Uhrwerk mit Haut)
    pub wings: Option<(u32, u8)>,
    /// Vogelbeine mit Krallen statt Stiefeln
    pub bird_legs: bool,
    /// schwebt über dem Boden (px)
    pub hover: f32,
    /// zweite Klinge in der anderen Hand (Skelettkapitän mit Doppelschwert)
    pub dual: bool,
    /// Schlangenleib statt Beinen
    pub snake_tail: Option<u32>,
    /// Schlangen statt Haaren
    pub snake_hair: bool,
    /// Messing-Uhrwerk-Körper mit Helm
    pub construct: bool,
    /// Glocke als Rumpf
    pub bell: bool,
    /// umkreisende Geisterschädel (Farbe)
    pub skulls: Option<u32>,
    /// vier Arme mit vier Schwertern (Skelettkapitän)
    pub four_arms: bool,
    /// Bart aus kleinen Krakenarmen, die sich je Bild anders winden (Farbe)
    pub tentacle_beard: Option<u32>,
}
impl Default for Look {
    fn default() -> Self {
        Look {
            female: false,
            body: 0,
            skin: SKIN[1],
            hair: 1,
            hair_col: HAIR[5],
            beard: 0,
            hat: 0,
            hat_col: 0x22202A,
            band_col: 0x8A1E26,
            coat: 0x8A2A30,
            pants: 0x2E2A2E,
            shirt: 0xD8CCB0,
            patch: false,
            weapon: Some("cutlass"),
            weapon_scale: 1.0,
            skeleton: false,
            rags: false,
            drowned: false,
            robe: false,
            apron: false,
            hood_glow: false,
            eye_col: 0x5FF2C8,
            hold_lantern: None,
            crown: None,
            aura: None,
            cast_col: 0x5FF2C8,
            horns: false,
            sash: None,
            fish: false,
            tusks: false,
            skull_paint: false,
            wings: None,
            bird_legs: false,
            hover: 0.0,
            dual: false,
            snake_tail: None,
            snake_hair: false,
            construct: false,
            bell: false,
            skulls: None,
            four_arms: false,
            tentacle_beard: None,
        }
    }
}

/// Spieler-Aussehen aus Editor-Indizes.
pub fn player_look(v: &[i32; 9], weapon: &'static str) -> Look {
    let female = v[8] == 1;
    Look {
        female,
        body: v[0],
        skin: SKIN[v[1].clamp(0, 3) as usize],
        hair: v[2],
        hair_col: HAIR[v[3].clamp(0, 5) as usize],
        beard: if female { 0 } else { v[4] },
        hat: v[5],
        coat: COATS[v[6].clamp(0, 5) as usize].1,
        patch: v[7] == 1,
        weapon: Some(weapon),
        // die Klinge des Ertrunkenen ist deutlich größer als die der übrigen Figuren
        weapon_scale: 1.45,
        ..Default::default()
    }
}

#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub bob: f32,
    pub leg_a: f32,
    pub leg_b: f32,
    pub arm_a: f32,
    pub arm_b: f32,
    pub lean: f32,
    pub w_ang: f32,
    pub w_show: bool,
    pub w_behind: bool,
    pub cast: i32,
    pub drink: i32,
    pub sit: bool,
    pub shoot: i32,
    pub seed: i32,
}

fn r(c: u32) -> Vec<Rgba> {
    ramp_n(hex(c), 6, 1.0)
}

struct Ctx<'a> {
    c: &'a mut Canvas,
    s: f32,
    fx: f32,
    fy: f32,
}
impl Ctx<'_> {
    fn x(&self, v: f32) -> f32 {
        self.fx + v * self.s
    }
    fn y(&self, v: f32) -> f32 {
        self.fy + v * self.s
    }
}

// ------------------------------------------------------------------ Waffen
fn draw_weapon(c: &mut Canvas, hx: f32, hy: f32, ang: f32, kind: &str, s: f32) {
    let (sa, ca) = ang.sin_cos();
    let steel = pal(&[0x262C34, 0x444C58, 0x74808C, 0xAEB8C2, 0xDCE4EC, 0xFFFFFF]);
    let gold = pal(&[0x4A3410, 0x7A5A1C, 0xAA842C, 0xD2AE44, 0xEACC6C, 0xFFF0B4]);
    let wood = pal(&[0x2A1A10, 0x46301E, 0x664630, 0x8A6444, 0xA8845C, 0xC4A47A]);
    let sp0 = c.cur_spec;
    let along = |c: &mut Canvas, t: f32, side: f32, col: Rgba, spec: u8, rel: f32| {
        let x = hx + ca * t - sa * side;
        let y = hy + sa * t + ca * side;
        c.cur_spec = spec;
        c.put(x.round() as i32, y.round() as i32, col, rel);
    };
    let len = match kind {
        "cutlass" => 20.0,
        "rapier" => 25.0,
        "dagger" => 11.0,
        "hammer" => 22.0,
        "club" => 19.0,
        "fetish" => 19.0,
        "trident" => 28.0,
        "anchor" => 26.0,
        "greatsword" => 30.0,
        "cleaver" => 24.0,
        _ => 18.0,
    } * s;
    match kind {
        "hammer" | "anchor" => {
            let mut t = -3.0;
            while t < len {
                along(c, t, 0.0, wood[3], 60, 6.0);
                along(c, t, 1.0, wood[1], 50, 5.6);
                t += 0.5;
            }
            let mut t = len - 6.0 * s;
            while t <= len {
                let mut sd = -6.0 * s;
                while sd <= 6.0 * s {
                    let u = (sd / (6.0 * s).max(1.0)).clamp(-1.0, 1.0);
                    let edge = sd.abs() > 4.5 * s;
                    let col = if kind == "anchor" {
                        if edge { steel[1] } else { pick(&steel, (0.62 - u * 0.25).clamp(0.15, 0.92)) }
                    } else if t > len - 1.0 {
                        steel[4]
                    } else if edge {
                        steel[1]
                    } else {
                        pick(&steel, (0.56 - u * 0.22).clamp(0.15, 0.88))
                    };
                    along(c, t, sd, col, 215, 6.6 - u.abs() * 0.8);
                    sd += 0.5;
                }
                t += 0.5;
            }
        }
        "club" => {
            let mut t = -2.0;
            while t < len {
                let w = (1.0 + (t / len) * 2.5 * s).max(0.5);
                let mut sd = -w;
                while sd <= w {
                    let u = (sd / w).clamp(-1.0, 1.0);
                    let col = pick(&wood, (0.58 - u * 0.30).clamp(0.12, 0.88));
                    along(c, t, sd, col, 65, 6.4 - u * u * 0.7);
                    sd += 0.5;
                }
                t += 0.5;
            }
        }
        "fetish" => {
            let mut t = -2.0;
            while t < len {
                along(c, t, 0.0, wood[2], 58, 6.0);
                t += 0.5;
            }
            let bone = pal(&[0x8E8670, 0xB0A890, 0xCCC4AC, 0xE4DCC6, 0xF6F0E2]);
            for k in 0..5 {
                along(c, len, k as f32 - 2.0, bone[3], 90, 6.5);
                along(c, len + 1.0, k as f32 - 2.0, bone[2], 80, 6.2);
            }
            let x = hx + ca * (len + 3.0);
            let y = hy + sa * (len + 3.0);
            c.lit(x as i32, y as i32, hex(0x5FF2C8), 1.6);
            c.lit(x as i32 + 1, y as i32, hex(0x5FF2C8), 1.3);
        }
        "cleaver" => {
            // breites Schlachterbeil: kurzer Griff, rechteckige Klinge mit heller Schneide
            let mut t = -4.0 * s;
            while t < 4.0 * s {
                along(c, t, 0.0, wood[2], 60, 6.0);
                along(c, t, 1.0, wood[1], 50, 5.6);
                t += 0.5;
            }
            let mut t = 4.0 * s;
            while t < len {
                let mut sd = -1.5 * s;
                while sd <= 6.0 * s {
                    let col = if sd > 4.8 * s {
                        steel[5]
                    } else if sd < -0.8 * s {
                        steel[1]
                    } else if ((t + sd) as i32) % 7 == 0 {
                        steel[1]
                    } else {
                        let u = (sd + 1.5 * s) / (7.5 * s).max(1.0);
                        pick(&steel, (0.48 + u * 0.35).clamp(0.2, 0.9))
                    };
                    let sp = if sd > 4.8 * s { 245 } else { 215 };
                    along(c, t, sd, col, sp, 6.5);
                    sd += 0.5;
                }
                t += 0.5;
            }
        }
        "trident" => {
            let mut t = -4.0;
            while t < len {
                along(c, t, 0.0, wood[2], 62, 6.0);
                t += 0.5;
            }
            for sd in [-3.0f32, 0.0, 3.0] {
                let mut t = len - 6.0;
                while t <= len + if sd == 0.0 { 2.0 } else { 0.0 } {
                    let col = if t > len - 1.5 { steel[5] } else { steel[3] };
                    along(c, t, sd * s, col, 230, 6.6);
                    t += 0.5;
                }
            }
            for sd in -3..=3 {
                along(c, len - 6.0, sd as f32 * s, gold[if sd < 0 { 4 } else { 2 }], 235, 6.5);
            }
        }
        _ => {
            // Klinge mit Griff, Parierstange und Hohlkehle
            let mut t = -4.0 * s;
            while t < 0.0 {
                along(c, t, 0.0, wood[2], 65, 6.0);
                t += 0.5;
            }
            for sd in -3..=3 {
                along(c, 0.0, sd as f32 * s, gold[if sd < 0 { 4 } else { 2 }], 235, 6.8);
            }
            along(c, -4.5 * s, 0.0, gold[4], 240, 6.8);
            let wide = if kind == "greatsword" { 2.0 } else if kind == "rapier" { 0.5 } else { 1.5 };
            let mut t = 1.0;
            while t < len {
                let curve = if kind == "cutlass" { (t / len).powi(2) * 3.0 * s } else { 0.0 };
                let taper = if t > len - 3.0 { (len - t) / 3.0 } else { 1.0 };
                let hw = (wide * s * taper).max(0.25);
                let mut sd = -hw;
                while sd <= hw {
                    let u = sd / hw;
                    let col = if sd <= -hw + 0.5 {
                        steel[5]
                    } else if sd >= hw - 0.5 {
                        steel[1]
                    } else {
                        pick(&steel, (0.65 - u * 0.25).clamp(0.22, 0.92))
                    };
                    let sp = if sd <= -hw + 0.5 { 248 } else { 225 };
                    along(c, t, sd - curve, col, sp, 6.6 - u.abs() * 0.5);
                    sd += 0.5;
                }
                t += 0.5;
            }
        }
    }
    c.cur_spec = sp0;
}

fn pistol(c: &mut Canvas, x: f32, y: f32, dir: f32, s: f32) {
    let steel = pal(&[0x2E343C, 0x4A525C, 0x7A848E, 0xAEB6BE, 0xDCE2E6]);
    let wood = pal(&[0x2A1A10, 0x46301E, 0x664630, 0x8A6444]);
    for k in 0..(10.0 * s) as i32 {
        let col = if k < (3.0 * s) as i32 { wood[2] } else { steel[2] };
        c.put((x + k as f32 * dir) as i32, y as i32, col, 6.0);
        c.put((x + k as f32 * dir) as i32, y as i32 - 1, if k < 3 { wood[3] } else { steel[3] }, 6.0);
    }
    c.put(x as i32, y as i32 + 1, wood[1], 6.0);
    c.put(x as i32, y as i32 + 2, wood[1], 6.0);
}

// ------------------------------------------------------------------ Monster-Zubehör
/// Flügel an den Schultern (sx, sy): Federfächer oder Uhrwerk-Gestänge mit Haut.
fn draw_wings(c: &mut Canvas, l: &Look, p: &Pose, s: f32, sx: f32, sy: f32, side: bool, rel: f32) {
    let Some((col, kind)) = l.wings else { return };
    let flap = (p.seed as f32 * 1.6).sin();
    let wp = r(col);
    let brass = r(0xB08A3A);
    let sides: &[f32] = if side { &[-1.0] } else { &[-1.0, 1.0] };
    for &sg in sides {
        let root = (sx + sg * 4.0 * s, sy);
        let span = 27.0 * s;
        let up_ang = 0.55 + flap * 0.4;
        let n = 6;
        let tips: Vec<(f32, f32)> = (0..n)
            .map(|k| {
                let a = up_ang - k as f32 * 0.3;
                let len = span * (1.0 - k as f32 * 0.1);
                (root.0 + sg * a.cos() * len, root.1 - a.sin() * len)
            })
            .collect();
        if kind == 1 {
            // Haut zwischen den Fingern, dann Messingstreben
            for k in 0..n - 1 {
                let shade_k = if k % 2 == 0 { 2 } else { 1 };
                let mut tmp = Canvas::new(c.w, c.h);
                tmp.poly(&[root, tips[k], tips[k + 1]], wp[shade_k]);
                for y in 0..c.h {
                    for x in 0..c.w {
                        if tmp.a(x, y) > 0 && c.a(x, y) == 0 {
                            c.put(x, y, wp[shade_k], rel);
                        }
                    }
                }
            }
            for (k, t) in tips.iter().enumerate() {
                let mid = ((root.0 + t.0) / 2.0, (root.1 + t.1) / 2.0 - 2.0 * s);
                c.tube(&[root, mid, *t], 2.2 * s, 1.0, &brass, 0.5, rel + 1.0);
                if k % 2 == 0 {
                    c.put(mid.0 as i32, mid.1 as i32, brass[5], rel + 2.0);
                }
            }
        } else {
            // Federn von unten nach oben, die oberen überdecken
            for k in (0..n).rev() {
                let t = tips[k];
                let mid = ((root.0 * 0.45 + t.0 * 0.55), (root.1 * 0.45 + t.1 * 0.55) - 1.5 * s);
                let fp: Vec<_> = wp.iter().map(|c| shade(*c, 0.82 + k as f32 * 0.04)).collect();
                c.tube(&[root, mid, t], 6.0 * s, 1.5 * s, &fp, 0.6, rel + (n - k) as f32 * 0.3);
            }
            c.tube(&[root, tips[0]], 2.5 * s, 1.0, &wp, 0.5, rel + 2.5);
        }
    }
}

/// Schlangenleib vom Becken zum Boden, eingerollt.
fn draw_snake_tail(c: &mut Canvas, col: u32, s: f32, fx: f32, fy: f32, waist_y: f32, side: bool, sway: f32) {
    let tp = r(col);
    let belly = r(0xD8CC98);
    let path: Vec<(f32, f32)> = if side {
        vec![(fx, waist_y), (fx - 2.0 * s, fy - 8.0 * s), (fx - 10.0 * s, fy - 2.0 * s), (fx - 20.0 * s + sway, fy - 3.0 * s), (fx - 26.0 * s + sway, fy - 9.0 * s)]
    } else {
        vec![(fx, waist_y), (fx + 1.0 * s, fy - 8.0 * s), (fx - 6.0 * s, fy - 1.5 * s), (fx + 9.0 * s + sway, fy - 2.0 * s), (fx + 16.0 * s + sway, fy - 7.0 * s)]
    };
    c.tube(&path, 12.0 * s, 2.5 * s, &tp, 0.7, 3.0);
    // Bauchschuppen an der Vorderseite des aufrechten Teils
    if !side {
        let mut y = waist_y + 2.0;
        while y < fy - 6.0 * s {
            for k in -2..=2 {
                c.put((fx + k as f32) as i32, y as i32, belly[if k == -2 { 4 } else { 3 }], 5.0);
            }
            y += 2.0;
        }
    }
    // Schuppenmuster
    for y in (waist_y as i32)..(fy as i32 + 1) {
        for x in 0..c.w {
            if c.a(x, y) > 0 && (x + y * 2) % 5 == 0 && h01(x, y, 4) > 0.5 {
                c.mul(x, y, 0.82);
            }
        }
    }
}

/// Glocke als Rumpf (Glocken-Konstrukt).
fn draw_bell(c: &mut Canvas, s: f32, mx: f32, y0: f32, y1: f32, side: bool) {
    let bp = r(0xB0782A);
    let mut y = y0;
    while y <= y1 {
        let t = (y - y0) / (y1 - y0).max(1.0);
        let w = (6.0 + t * t * 9.0 + if t > 0.85 { 2.0 } else { 0.0 }) * s * if side { 0.85 } else { 1.0 };
        let mut x = mx - w;
        while x <= mx + w {
            let dx = (x - mx) / w;
            let mut v = 0.66 - dx * 0.32 - t * 0.12;
            if (dx + 0.35).abs() < 0.08 {
                v += 0.25;
            }
            if t > 0.86 {
                v -= 0.18;
            }
            c.put(x as i32, y as i32, pick(&bp, v), 6.0 + (1.0 - dx * dx).max(0.0).sqrt() * 3.0);
            c.spec(x as i32, y as i32, 170);
            x += 1.0;
        }
        y += 1.0;
    }
    // Krone/Aufhängung und Inschriftband
    c.rect_r((mx - 3.0 * s) as i32, (y0 - 3.0 * s) as i32, (6.0 * s) as i32, (3.0 * s) as i32, bp[2], 7.0);
    let band = y0 + (y1 - y0) * 0.55;
    let mut x = mx - 10.0 * s;
    while x <= mx + 10.0 * s {
        if c.a(x as i32, band as i32) > 0 {
            c.put(x as i32, band as i32, bp[1], 8.0);
            if (x as i32) % 3 == 0 {
                c.put(x as i32, band as i32 + 1, bp[4], 8.0);
            }
        }
        x += 1.0;
    }
}

/// Umkreisende Geisterschädel.
fn draw_skulls(c: &mut Canvas, col: u32, s: f32, fx: f32, fy: f32, seed: i32) {
    let bone = pal(&[0x6A8A7A, 0x8AAE9A, 0xB0D0BC, 0xD0ECDC, 0xF0FFF6]);
    for k in 0..3 {
        let a = seed as f32 * 0.9 + k as f32 * 2.1;
        let x = fx + a.cos() * 17.0 * s;
        let y = fy - (30.0 + a.sin() * 7.0 + k as f32 * 4.0) * s;
        c.dome(x, y, 3.2 * s, 3.0 * s, &bone, 2.0, 8.0, 0.3, 0.1);
        c.put(x as i32 - 1, y as i32, hex(0x0A0A0E), 9.0);
        c.put(x as i32 + 1, y as i32, hex(0x0A0A0E), 9.0);
        c.glow(x as i32 - 1, y as i32, hex(col), 1.4);
        c.glow(x as i32 + 1, y as i32, hex(col), 1.4);
        for dy in -3..=3 {
            for dx in -3..=3 {
                if c.a(x as i32 + dx, y as i32 + dy) > 0 && dx * dx + dy * dy < 10 {
                    let e = c.emi[c.idx(x as i32 + dx, y as i32 + dy)];
                    if e[0].max(e[1]).max(e[2]) < 8 {
                        c.glow(x as i32 + dx, y as i32 + dy, hex(col), 0.35);
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ Körper
fn paint_human(cv: &mut Canvas, dir: &str, p: &Pose, l: &Look, s: f32) {
    let fx = cv.w as f32 / 2.0;
    let pad_f = pad() as f32;
    let hover = if l.hover > 0.0 && !p.sit { l.hover + (p.seed as f32 * 1.6).sin() * 1.5 } else { 0.0 };
    let fy = cv.h as f32 - 4.0 * s - hover * s - pad_f;
    let mut cx = Ctx { c: cv, s, fx, fy };
    let side = dir == "side";
    let up = dir == "up";
    let sk = l.skeleton;
    let skin = if sk { r(0xD8CFB8) } else { r(l.skin) };
    let coat = r(l.coat);
    let pants = r(l.pants);
    let shirt = r(l.shirt);
    let hair = r(l.hair_col);
    let boot = pal(&[0x0E0A0C, 0x1A1416, 0x2A2024, 0x3E3034, 0x56464A, 0x705E62]);
    let wide = if l.body == 1 { 1.5 } else { 0.0 };
    let bob = p.bob + if p.sit { 8.0 } else { 0.0 };
    let lean = p.lean;
    let top = |v: f32| v + bob;
    let hand_pos = |cx: &Ctx, side: bool, up: bool| -> (f32, f32) {
        if side {
            (cx.x(6.0 + p.arm_a * 0.6 + lean * 0.5), cx.y(top(-16.0)))
        } else if up {
            (cx.x(-10.0 - wide), cx.y(top(-16.0)))
        } else {
            (cx.x(10.0 + wide), cx.y(top(-16.0)))
        }
    };
    let weapon_first = up || (side && p.w_behind);
    let draw_wpn = |cx: &mut Ctx| {
        if !p.w_show {
            return;
        }
        if let Some(w) = l.weapon {
            let (hx, hy) = hand_pos(cx, side, up);
            draw_weapon(cx.c, hx, hy, p.w_ang, w, s * l.weapon_scale);
        }
    };
    if weapon_first {
        draw_wpn(&mut cx);
    }
    if !up {
        let (wx, wy) = (cx.x(lean * 0.3), cx.y(top(-26.0)));
        draw_wings(cx.c, l, p, s, wx, wy, side, 1.0);
    }

    // ---------------- Beine
    if let Some(sc) = l.snake_tail {
        let sway = (p.seed as f32 * 1.3).sin() * 2.0 * s + p.leg_a * s;
        let (wx, wy) = (cx.x(0.0), cx.y(top(-14.0)));
        draw_snake_tail(cx.c, sc, s, wx, cx.fy, wy, side, sway);
    } else if p.sit {
        let ly = cx.y(top(-12.0));
        if side {
            cx.c.rect_r(cx.x(-4.0) as i32, ly as i32, (12.0 * s) as i32, (5.0 * s) as i32, pants[2], 2.0);
            cx.c.rect_r(cx.x(7.0) as i32, ly as i32, (4.0 * s) as i32, (8.0 * s) as i32, boot[2], 2.0);
        } else {
            for sx in [-6.0f32, 2.0] {
                cx.c.rect_r(cx.x(sx - wide * 0.5) as i32, ly as i32, (5.0 * s) as i32, (5.0 * s) as i32, pants[3], 2.0);
                cx.c.rect_r(cx.x(sx - wide * 0.5) as i32, (ly + 5.0 * s) as i32, (5.0 * s) as i32, (4.0 * s) as i32, boot[2], 2.0);
            }
        }
    } else if !l.robe {
        let leg = |cx: &mut Ctx, lx: f32, off: f32, near: bool| {
            let lift = if off > 0.5 { 1.5 } else { 0.0 };
            let x0 = if side { cx.x(lx + off * 2.2) } else { cx.x(lx) };
            let y0 = cx.y(top(-14.0));
            let y1 = cx.y(-lift);
            let w = if sk || l.bird_legs { 2.0 * s } else { 5.0 * s };
            let mut y = y0;
            while y <= y1 {
                let t = (y - y0) / (y1 - y0).max(1.0);
                let is_boot = !sk && !l.bird_legs && t > 0.6;
                let xo = if side { off * (t - 0.5) * 1.2 } else { 0.0 };
                let mut k = 0.0;
                while k < w {
                    let rel = k / w.max(1.0);
                    let cyl = (1.0 - (rel * 2.0 - 1.0).powi(2)).max(0.0).sqrt();
                    let lv = (0.76 - rel * 0.50 + cyl * 0.12 - if near { 0.0 } else { 0.10 }).clamp(0.08, 0.94);
                    let (col, sp) = if is_boot {
                        (pick(&boot, (lv + 0.04).clamp(0.08, 0.95)), 95)
                    } else if sk {
                        (pick(&skin, lv), 65)
                    } else if l.bird_legs {
                        let bl = if t < 0.35 { &coat } else { &boot };
                        (pick(bl, lv), 70)
                    } else {
                        (pick(&pants, lv), 42)
                    };
                    cx.c.cur_spec = sp;
                    cx.c.put((x0 + k + xo) as i32, y as i32, col, 2.8 + cyl * 1.3);
                    k += 1.0;
                }
                if is_boot && (t - 0.62).abs() < 0.04 {
                    // umgeschlagene Stulpe: helle Kante über die ganze Breite
                    cx.c.cur_spec = 105;
                    let mut k = 0.0;
                    while k < w {
                        cx.c.put((x0 + k + xo) as i32, y as i32, if k < 1.0 { boot[5] } else { boot[4] }, 3.8);
                        k += 1.0;
                    }
                }
                if is_boot && (t - 0.8).abs() < 0.03 && !side {
                    // Schnalle
                    cx.c.cur_spec = 220;
                    cx.c.put((x0 + xo + w * 0.5) as i32, y as i32, hex(0xA6AAB4), 4.0);
                }
                cx.c.cur_spec = 0;
                y += 1.0;
            }
            // Stiefelspitze bzw. Krallen
            if l.bird_legs {
                let tal = pal(&[0x1A1416, 0x3A3034, 0xC8C0A8, 0xE8E0CC]);
                for (k, dx) in [-2.0f32, 0.0, 2.0].iter().enumerate() {
                    let tx = x0 + 1.0 + dx * s + if side { 1.5 * s } else { 0.0 };
                    cx.c.put(tx as i32, y1 as i32, tal[2], 2.0);
                    cx.c.put((tx + dx * 0.5) as i32, y1 as i32 + 1, tal[if k == 1 { 3 } else { 1 }], 2.0);
                }
            } else if !sk {
                let tip = if side { 2.0 * s } else { 0.0 };
                for k in 0..(w as i32 + tip as i32) {
                    cx.c.put(x0 as i32 + k, y1 as i32, boot[1], 2.0);
                }
            } else {
                cx.c.put(x0 as i32 - 1, y1 as i32, skin[2], 2.0);
                cx.c.put(x0 as i32 + 2, y1 as i32, skin[3], 2.0);
            }
        };
        if side {
            leg(&mut cx, -3.0, -p.leg_a, false);
            leg(&mut cx, -2.0, p.leg_a, true);
        } else {
            leg(&mut cx, -6.0 - wide, p.leg_a, true);
            leg(&mut cx, 1.0 + wide, p.leg_b, false);
        }
    }

    // ---------------- Rumpf
    let t0 = cx.y(top(-29.0));
    let t1 = cx.y(top(-13.0));
    let (x0, x1) = if side { (cx.x(-6.0 + lean * 0.4), cx.x(5.0 + lean * 0.4)) } else { (cx.x(-8.0 - wide + lean * 0.3), cx.x(8.0 + wide + lean * 0.3)) };
    if sk {
        let mut y = t0;
        while y <= t1 {
            let mut x = x0 + 1.0;
            while x < x1 {
                cx.c.put(x as i32, y as i32, hex(0x14121A), 2.0);
                x += 1.0;
            }
            y += 1.0;
        }
        let mut y = t0 + 1.0;
        while y < t1 - 3.0 {
            let mut x = x0 + 2.0;
            while x < x1 - 1.0 {
                let rel = (x - x0) / (x1 - x0);
                cx.c.put(x as i32, y as i32, skin[if rel < 0.4 { 4 } else { 2 }], 3.0);
                x += 1.0;
            }
            y += 2.5 * s * 0.8;
        }
        let mid = ((x0 + x1) / 2.0) as i32;
        cx.c.vline(mid, t0 as i32, t1 as i32, skin[3]);
        // Becken
        cx.c.rect_r(x0 as i32 + 2, t1 as i32 - 2, (x1 - x0) as i32 - 3, 3, skin[2], 2.0);
        if l.rags {
            let rc = r(l.coat);
            let mut y = t0;
            while y <= t1 + 5.0 * s {
                if h01(y as i32, 3, 1) > 0.35 {
                    cx.c.put(x0 as i32, y as i32, rc[2], 3.0);
                    cx.c.put(x0 as i32 + 1, y as i32, rc[1], 3.0);
                }
                if h01(y as i32, 4, 1) > 0.35 {
                    cx.c.put(x1 as i32, y as i32, rc[1], 3.0);
                }
                y += 1.0;
            }
        }
    } else {
        let tail = if l.robe { 13.0 } else if p.sit { 0.0 } else if l.female { 10.0 } else { 7.0 };
        let yend = t1 + tail * s;
        let mut y = t0;
        while y <= yend {
            let t = (y - t0) / (t1 - t0);
            let flare = if y > t1 { (y - t1) / (tail * s).max(1.0) * if l.female { 3.4 } else { 2.5 } * s } else { 0.0 };
            // Schulterrundung
            let sh = if t < 0.12 { (0.12 - t) * 14.0 } else { 0.0 };
            // Frauenfigur: schmalere Schultern, Taille, unter dem Gürtel etwas weitere Hüfte
            let fem = if l.female {
                let shoulder = if t < 0.3 { 1.0 * s } else { 0.0 };
                let waist = if t > 0.45 && t < 0.98 { (1.0 - ((t - 0.72) / 0.26).abs()).max(0.0) * (if side { 1.0 } else { 2.2 }) * s } else { 0.0 };
                let hip = if y > t1 { -0.8 * s } else { 0.0 };
                shoulder + waist + hip
            } else {
                0.0
            };
            let mut x = x0 - flare + sh + fem;
            while x <= x1 + flare - sh - fem {
                let rel = (x - (x0 - flare)) / ((x1 + flare) - (x0 - flare)).max(1.0);
                let cyl = (1.0 - (rel * 2.0 - 1.0).powi(2)).max(0.0).sqrt();
                let open = !up && !side && rel > 0.38 && rel < 0.62 && !l.robe && y < t1;
                let rp = if open { &shirt } else { &coat };
                let mut vf = 0.72 - rel * 0.44 + cyl * 0.14 - t.clamp(0.0, 1.4) * 0.08;
                // Mieder: dunkle Schnürleiste mit hellen Kreuzbändern, darüber das Hemd
                if open && l.female && t > 0.28 {
                    let mid = (rel - 0.5).abs() < 0.07;
                    let lace = ((y - t0) as i32 + (x as i32)) % 3 == 0 || ((y - t0) as i32 - (x as i32)).rem_euclid(3) == 0;
                    let c = if mid && lace { shirt[4] } else { coat[if rel < 0.5 { 2 } else { 1 }] };
                    cx.c.put(x as i32, y as i32, c, 3.6);
                    x += 1.0;
                    continue;
                }
                // sanfte Rundung der Brust (Licht oben, Schatten darunter)
                if l.female && !up && !side && t > 0.12 && t < 0.3 && ((rel - 0.32).abs() < 0.12 || (rel - 0.68).abs() < 0.12) {
                    vf += if t < 0.22 { 0.16 } else { -0.14 };
                }
                if !open && y > t1 {
                    vf -= 0.14;
                }
                if !open && side && rel > 0.6 {
                    vf -= 0.12;
                }
                // Mantelschlitz hinten/Seite
                if y > t1 && !l.robe && (rel - 0.5).abs() < 0.06 && !side {
                    if up {
                        vf = 0.04;
                    } else {
                        x += 1.0;
                        continue;
                    }
                }
                cx.c.put(x as i32, y as i32, pick(rp, vf.clamp(0.04, 0.96)), 3.0 + cyl * 2.2);
                x += 1.0;
            }
            y += 1.0;
        }
        // Revers / Knöpfe
        if !up && !side && !l.robe {
            let mx = (x0 + x1) / 2.0;
            cx.c.cur_spec = 225;
            for k in 0..4 {
                let yy = t0 + (3.0 + k as f32 * 3.0) * s;
                cx.c.put((mx - 4.0 * s) as i32, yy as i32, hex(0xD8B052), 4.4);
            }
            cx.c.cur_spec = 0;
            let mut y = t0;
            while y < t0 + 6.0 * s {
                cx.c.put((mx - 3.0 * s) as i32, y as i32, coat[5], 4.2);
                cx.c.put((mx + 3.0 * s) as i32, y as i32, coat[1], 4.2);
                y += 1.0;
            }
        }
        // Gürtel
        let by = cx.y(top(-17.0));
        cx.c.cur_spec = 95;
        let mut x = x0;
        while x <= x1 {
            cx.c.put(x as i32, by as i32, hex(0x281E1A), 4.2);
            cx.c.put(x as i32, by as i32 + 1, hex(0x16100E), 4.1);
            x += 1.0;
        }
        if !up {
            let bx = if side { x1 - 3.0 } else { (x0 + x1) / 2.0 - 1.0 };
            cx.c.cur_spec = 235;
            cx.c.rect_r(bx as i32, by as i32 - 1, 3, 3, hex(0xD8B24A), 5.2);
            cx.c.put(bx as i32, by as i32 - 1, hex(0xFFE898), 5.4);
        }
        cx.c.cur_spec = 0;
        if let Some(sc) = l.sash {
            let sp = r(sc);
            let mut x = x0;
            while x <= x1 {
                let rel = (x - x0) / (x1 - x0).max(1.0);
                cx.c.put(x as i32, by as i32 - 2, pick(&sp, (0.68 - rel * 0.32).clamp(0.15, 0.88)), 4.2);
                x += 1.0;
            }
        }
        if l.apron {
            let ap = r(0x5A4A3A);
            let mut y = cx.y(top(-24.0));
            while y < cx.y(top(-4.0)) {
                let mut x = x0 + 2.0 * s;
                while x < x1 - 2.0 * s {
                    let rel = (x - x0) / (x1 - x0).max(1.0);
                    cx.c.put(x as i32, y as i32, pick(&ap, (0.68 - rel * 0.36).clamp(0.15, 0.88)), 4.2);
                    x += 1.0;
                }
                y += 1.0;
            }
        }
        if l.drowned {
            let kelp = pal(&[0x0E2A22, 0x184034, 0x245A44, 0x347456, 0x4A8E68]);
            for i in 0..8 {
                let x = x0 + h01(i, 1, 9) * (x1 - x0);
                let mut y = t0 + h01(i, 2, 9) * 8.0 * s;
                while y < t1 + 6.0 * s {
                    cx.c.put(x as i32, y as i32, kelp[(i % 3 + 1) as usize], 4.0);
                    y += 1.0;
                }
            }
        }
        // Kleidungsdetails für alle: Paspel an der Mantelöffnung, Saum, Taschenklappen, Bandelier, Gürteltasche
        if !l.robe && !p.sit {
            let leather = pal(&[0x1A100A, 0x2E1C12, 0x45291A, 0x5E3A24, 0x7A5032, 0x9A6A44]);
            if !up && !side {
                for rel in [0.37f32, 0.63] {
                    let xx = x0 + (x1 - x0) * rel;
                    let mut y = t0 + 6.0 * s;
                    while y < t1 - 1.0 {
                        if cx.c.a(xx as i32, y as i32) > 0 {
                            cx.c.put(xx as i32, y as i32, coat[if rel < 0.5 { 5 } else { 2 }], 4.5);
                        }
                        y += 1.0;
                    }
                }
                // Taschenklappen mit Knopf unter dem Gürtel
                for (px, flip) in [(x0 + 1.5 * s, false), (x1 - 5.5 * s, true)] {
                    let py = t1 + 1.5 * s;
                    for k in 0..(4.0 * s) as i32 {
                        if cx.c.a(px as i32 + k, py as i32) > 0 {
                            cx.c.put(px as i32 + k, py as i32, coat[1], 4.5);
                            cx.c.put(px as i32 + k, py as i32 + 1, coat[if flip { 2 } else { 4 }], 4.2);
                        }
                    }
                    cx.c.cur_spec = 220;
                    cx.c.put((px + 2.0 * s) as i32, py as i32 + 1, hex(0xD8B052), 4.9);
                    cx.c.cur_spec = 0;
                }
            }
            // Saum: dunkle Kante, darüber ein heller Umschlag
            let mut x = x0 - 2.0 * s;
            while x <= x1 + 2.0 * s {
                for (dy, v) in [(0.0f32, 1usize), (-1.0, 4)] {
                    let yy = (yend + dy) as i32;
                    if cx.c.a(x as i32, yy) > 0 && cx.c.a(x as i32, yy + 1) == 0 || (dy < 0.0 && cx.c.a(x as i32, yy + 2) == 0 && cx.c.a(x as i32, yy + 1) > 0) {
                        cx.c.put(x as i32, yy, coat[v], 3.5);
                    }
                }
                x += 1.0;
            }
            if !up && !sk {
                // Bandelier von der Schulter zur Hüfte, mit Messingschnalle
                cx.c.cur_spec = 92;
                let (sx0, sy0, sx1, sy1) = if side { (x0 + 2.0 * s, t0 + 1.0, x1 - 1.0 * s, by - 1.0) } else { (x1 - 2.5 * s, t0 + 1.0, x0 + 3.0 * s, by - 1.0) };
                let n = ((sx1 - sx0).abs().max((sy1 - sy0).abs())) as i32;
                for k in 0..=n {
                    let t = k as f32 / n.max(1) as f32;
                    let (lx, ly) = (sx0 + (sx1 - sx0) * t, sy0 + (sy1 - sy0) * t);
                    if cx.c.a(lx as i32, ly as i32) > 0 {
                        cx.c.put(lx as i32, ly as i32, leather[3], 4.6);
                        cx.c.put(lx as i32 + 1, ly as i32, leather[1], 4.6);
                        if k % 3 == 0 {
                            cx.c.put(lx as i32, ly as i32, leather[4], 4.7);
                        }
                    }
                }
                let (bxm, bym) = (sx0 + (sx1 - sx0) * 0.45, sy0 + (sy1 - sy0) * 0.45);
                cx.c.cur_spec = 230;
                cx.c.rect_r(bxm as i32, bym as i32, 2, 2, hex(0xB88A3A), 5.1);
                cx.c.put(bxm as i32, bym as i32, hex(0xF8DC8C), 5.3);
                // Gürteltasche
                cx.c.cur_spec = 92;
                let tx = if side { x0 + 1.0 } else { x0 + 1.0 * s };
                cx.c.rect_r(tx as i32, by as i32 + 1, (3.0 * s) as i32, (3.0 * s) as i32, leather[2], 5.0);
                cx.c.hline(tx as i32, (tx + 3.0 * s) as i32 - 1, by as i32 + 1, leather[4]);
                cx.c.cur_spec = 225;
                cx.c.put((tx + 1.0 * s) as i32, by as i32 + 2, hex(0xD8B052), 5.3);
                cx.c.cur_spec = 0;
            }
        }
    }

    // ---------------- Uhrwerk: Nieten und leuchtender Kern, Glocke
    if l.construct {
        let mut y = t0 + 2.0;
        while y < t1 + 4.0 * s {
            for xx in [x0 + 1.5 * s, x1 - 1.5 * s] {
                if cx.c.a(xx as i32, y as i32) > 0 {
                    cx.c.put(xx as i32, y as i32, skin[5], 6.0);
                }
            }
            y += 3.0 * s;
        }
        if !up && !l.bell {
            let (mx, my) = ((x0 + x1) / 2.0, t0 + 7.0 * s);
            cx.c.dome(mx, my, 3.2 * s, 3.2 * s, &r(0x2A2A30), 1.0, 6.0, 0.2, 0.0);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    cx.c.lit(mx as i32 + dx, my as i32 + dy, hex(l.eye_col), 1.5);
                }
            }
        }
    }
    if l.bell {
        let mx = (x0 + x1) / 2.0;
        draw_bell(cx.c, s, mx, cx.y(top(-28.0)), cx.y(top(-6.0)), side);
    }

    // ---------------- Arme
    let arm_col = if sk { skin.clone() } else { coat.clone() };
    let arm = |cx: &mut Ctx, ax: f32, swing: f32, near: bool, lantern: bool| {
        let sy = cx.y(top(-27.0));
        let (ex, ey) = if p.cast > 0 { (ax + swing, cx.y(top(-40.0))) } else { (ax + swing * 1.5, cx.y(top(-16.0))) };
        let w = if sk { 2.0 * s } else { 4.5 * s };
        let pal_n: Vec<Rgba> = if near { arm_col.clone() } else { arm_col.iter().map(|c| shade(*c, 0.8)).collect() };
        cx.c.tube(&[(ax, sy), ((ax + ex) / 2.0, (sy + ey) / 2.0), (ex, ey)], w, w * 0.8, &pal_n, 0.5, 5.0);
        // Manschette am Handgelenk (helles Hemd unter dem Ärmel)
        if !sk && !l.robe && p.cast == 0 {
            let cuff: Vec<Rgba> = if near { shirt.clone() } else { shirt.iter().map(|c| shade(*c, 0.8)).collect() };
            cx.c.tube(&[(ex - (ex - ax) * 0.08, ey - 1.2 * s), (ex, ey + 0.4 * s)], w * 0.85, w * 0.8, &cuff, 0.5, 5.5);
        }
        // Hand
        let hy = if p.cast > 0 { ey - 2.0 * s } else { ey + 2.0 * s };
        cx.c.dome(ex, hy, 2.4 * s, 2.4 * s, &skin, 1.5, 6.0, 0.3, 0.1);
        if p.cast > 0 {
            let cc = hex(l.cast_col);
            for k in 0..(p.cast * 2) {
                let a = k as f32 * 1.7;
                cx.c.lit((ex + a.cos() * 3.0) as i32, (hy - 4.0 - a.sin().abs() * 3.0) as i32, cc, 1.6);
            }
            cx.c.lit(ex as i32, (hy - 4.0) as i32, mix(cc, hex(0xFFFFFF), 0.6), 1.9);
        }
        if lantern && l.dual {
            // zweite Klinge, schräg nach vorn unten gehalten
            if let Some(w) = l.weapon {
                draw_weapon(cx.c, ex, hy, 2.25 - swing * 0.05, w, s * l.weapon_scale);
            }
        }
        if lantern {
            if let Some(lc) = l.hold_lantern {
                let ir = pal(&[0x14161C, 0x22262E, 0x343A44, 0x4C545E]);
                let lx = ex as i32 - 3;
                let ly = (hy + 2.0 * s) as i32;
                cx.c.rect_r(lx, ly, 7, 9, ir[1], 6.0);
                for y in ly + 1..ly + 8 {
                    for x in lx + 1..lx + 6 {
                        cx.c.lit(x, y, if y < ly + 4 { mix(hex(lc), hex(0xFFFFFF), 0.5) } else { hex(lc) }, 1.6);
                    }
                }
            }
        }
    };

    // ---------------- Kopf
    let head = |cx: &mut Ctx| {
        let hx = cx.x(lean * 0.6 + if side { 0.5 } else { 0.0 });
        let hy = cx.y(top(-38.0));
        let hr = 8.5 * s;
        if sk {
            let bone = r(0xD8CFB8);
            cx.c.dome(hx, hy, hr * 0.92, hr, &bone, 5.0, 8.0, 0.4, 0.05);
            // Kiefer
            cx.c.rect_r((hx - 4.0 * s) as i32, (hy + 5.0 * s) as i32, (8.0 * s) as i32, (3.0 * s) as i32, bone[2], 7.0);
            if !up {
                let ec = hex(l.eye_col);
                let eyes: Vec<f32> = if side { vec![hx + 3.0 * s] } else { vec![hx - 3.5 * s, hx + 2.5 * s] };
                for e in eyes {
                    cx.c.rect_r(e as i32 - 1, (hy - 1.0 * s) as i32, (3.0 * s) as i32, (3.0 * s) as i32, hex(0x0A0A0E), 8.0);
                    cx.c.lit(e as i32, hy as i32, ec, 1.6);
                }
                cx.c.put(hx as i32, (hy + 3.0 * s) as i32, hex(0x1A1A1E), 8.0);
                let mut x = hx - 3.0 * s;
                while x < hx + 3.5 * s {
                    cx.c.put(x as i32, (hy + 6.0 * s) as i32, hex(0x1A1A1E), 8.0);
                    x += 2.0;
                }
            }
        } else if l.construct {
            // Messinghelm mit Sehschlitz
            cx.c.dome(hx, hy, hr * 0.95, hr * 1.05, &skin, 5.0, 8.0, 0.4, 0.05);
            for k in 0..6 {
                let a = -PI * 0.15 - k as f32 * PI * 0.14;
                cx.c.put((hx + a.cos() * hr * 0.8) as i32, (hy + a.sin() * hr * 0.8) as i32, skin[5], 9.0);
            }
            if !up {
                let (vx0, vx1) = if side { (hx + 1.0 * s, hx + hr) } else { (hx - hr * 0.7, hx + hr * 0.7) };
                let vy = hy + 0.5 * s;
                let mut x = vx0;
                while x <= vx1 {
                    cx.c.put(x as i32, vy as i32, hex(0x0A0A0E), 9.0);
                    cx.c.put(x as i32, vy as i32 + 1, hex(0x0A0A0E), 9.0);
                    x += 1.0;
                }
                let eyes: Vec<f32> = if side { vec![hx + 4.0 * s] } else { vec![hx - 4.0 * s, hx + 3.0 * s] };
                for e in eyes {
                    cx.c.lit(e as i32, vy as i32, hex(l.eye_col), 1.8);
                    cx.c.lit(e as i32 + 1, vy as i32, hex(l.eye_col), 1.8);
                }
                // Gitter vor dem Mund
                for k in 0..4 {
                    let gx = if side { hx + 3.0 * s + k as f32 * 1.5 } else { hx - 3.0 * s + k as f32 * 2.0 };
                    cx.c.vline(gx as i32, (hy + 3.5 * s) as i32, (hy + 6.0 * s) as i32, skin[1]);
                }
            }
            // Ventil oben
            cx.c.rect_r((hx - 1.5 * s) as i32, (hy - hr - 3.0 * s) as i32, (3.0 * s) as i32, (3.0 * s) as i32, skin[2], 10.0);
        } else if l.fish {
            // Fischkopf: breit, Flossenkamm, Glotzaugen, Zahnmaul, Kiemen
            let fin = r(l.hair_col);
            for k in 0..5 {
                let bx = hx - 4.0 * s + k as f32 * 2.0 * s;
                let ht = (5.0 - (k as f32 - 2.0).abs() * 1.2) * s;
                cx.c.tube(&[(bx, hy - hr * 0.7), (bx - 1.5 * s, hy - hr - ht)], 2.6 * s, 0.8, &fin, 0.4, 7.0);
            }
            cx.c.dome(hx + if side { 1.5 * s } else { 0.0 }, hy + 0.5 * s, hr * 1.08, hr * 0.98, &skin, 5.0, 8.0, 0.45, 0.06);
            // Schuppen
            for yy in (hy - hr) as i32..(hy + hr) as i32 {
                for xx in (hx - hr * 1.1) as i32..(hx + hr * 1.2) as i32 {
                    if (xx + yy * 2) % 4 == 0 && cx.c.a(xx, yy) > 0 && h01(xx, yy, 2) > 0.45 {
                        cx.c.mul(xx, yy, 0.85);
                    }
                }
            }
            if !up {
                let ey = hy - 1.0 * s;
                let eyes: Vec<f32> = if side { vec![hx + 5.0 * s] } else { vec![hx - 5.5 * s, hx + 4.5 * s] };
                for e in eyes {
                    cx.c.dome(e, ey, 2.4 * s, 2.4 * s, &r(0xE8E070), 1.5, 9.0, 0.2, 0.2);
                    cx.c.put(e as i32, ey as i32, hex(0x0A0A0E), 9.5);
                    cx.c.glow(e as i32 - 1, ey as i32 - 1, hex(l.eye_col), 0.9);
                }
                let (m0, m1) = if side { (hx + 2.0 * s, hx + hr * 1.1) } else { (hx - 6.0 * s, hx + 6.0 * s) };
                let my = hy + 4.5 * s;
                let mut x = m0;
                while x <= m1 {
                    cx.c.put(x as i32, my as i32, hex(0x1A0A10), 9.0);
                    if (x as i32) % 2 == 0 {
                        cx.c.put(x as i32, my as i32 - 1, hex(0xEDE6D2), 9.5);
                    } else {
                        cx.c.put(x as i32, my as i32 + 1, hex(0xEDE6D2), 9.5);
                    }
                    x += 1.0;
                }
            }
            // Kiemenflossen an den Seiten
            let gsides: &[f32] = if side { &[-1.0] } else { &[-1.0, 1.0] };
            for &g in gsides {
                let gx = if side { hx - 3.0 * s } else { hx + g * hr * 1.05 };
                cx.c.tube(&[(gx, hy - 1.0 * s), (gx + g * 4.0 * s, hy + 1.0 * s), (gx + g * 3.0 * s, hy + 5.0 * s)], 3.0 * s, 1.0, &fin, 0.4, 8.0);
            }
        } else {
            // Gesicht mit plastischer 3D-Modellierung (Nasenrücken, Wangenknochen, Kinn, lebendige Augen)
            cx.c.dome(hx, hy, hr * 0.95, hr, &skin, 5.2, 8.0, 0.45, 0.04);
            if side {
                // Nase im Profil
                cx.c.put((hx + hr * 0.95) as i32, (hy + 0.5 * s) as i32, skin[4], 8.6);
                cx.c.put((hx + hr * 0.95) as i32, (hy + 1.5 * s) as i32, skin[3], 8.5);
                cx.c.put((hx + hr * 0.92) as i32, (hy + 2.5 * s) as i32, skin[1], 8.2);
            } else if !up && !l.skull_paint {
                // Nasenrücken & Nasenspitze + feiner Nasenschatten
                cx.c.put(hx as i32, (hy + 1.2 * s) as i32, skin[4], 8.7);
                cx.c.put(hx as i32, (hy + 2.2 * s) as i32, skin[4], 8.9);
                cx.c.put(hx as i32, (hy + 3.1 * s) as i32, skin[1], 8.2);
                // Kinn-Glanzlicht
                cx.c.put((hx - 0.5 * s) as i32, (hy + 6.5 * s) as i32, skin[4], 8.6);
            }
            if !up {
                let ey = hy + 0.5 * s;
                let eyes: Vec<f32> = if side { vec![hx + 4.0 * s] } else { vec![hx - 4.0 * s, hx + 3.0 * s] };
                for (i, e) in eyes.iter().enumerate() {
                    let pat = l.patch && (side || i == 1);
                    if pat {
                        cx.c.rect_r(*e as i32 - 1, ey as i32 - 1, (3.0 * s) as i32, (3.0 * s) as i32, hex(0x0B0B0E), 8.5);
                    } else {
                        // Sklera am Außenwinkel, Iris, dunkle Pupille und Hornhaut-Glanzpunkt
                        let sclera_x = if side { *e as i32 - 1 } else if i == 0 { *e as i32 - 1 } else { *e as i32 + 2 };
                        if !l.drowned {
                            cx.c.put(sclera_x, ey as i32, hex(0xD8D4DE), 8.4);
                        }
                        cx.c.put(*e as i32, ey as i32, hex(0x140E12), 8.6);
                        cx.c.put(*e as i32, ey as i32 + 1, hex(0x181016), 8.5);
                        let iris_col = if l.drowned {
                            hex(l.eye_col)
                        } else if l.eye_col != 0x1A1216 {
                            shade(hex(l.eye_col), 0.92)
                        } else {
                            hex(0x3E3242)
                        };
                        cx.c.put(*e as i32 + 1, ey as i32, iris_col, 8.6);
                        cx.c.put(*e as i32 + 1, ey as i32 + 1, shade(iris_col, 0.78), 8.5);
                        if !l.drowned {
                            cx.c.lit(*e as i32, ey as i32, hex(0xF4F2FA), 0.42);
                            cx.c.spec(*e as i32, ey as i32, 240);
                        } else {
                            cx.c.glow(*e as i32, ey as i32, hex(l.eye_col), 1.35);
                            cx.c.glow(*e as i32 + 1, ey as i32, hex(l.eye_col), 1.35);
                        }
                        // Braue mit plastischem Brauenbogen
                        cx.c.put(*e as i32, ey as i32 - 2, shade(hex(l.hair_col), 0.78), 8.8);
                        cx.c.put(*e as i32 + 1, ey as i32 - 2, shade(hex(l.hair_col), 0.72), 8.8);
                        // Wimpern am äußeren Augenwinkel
                        if l.female {
                            let ox = if side || *e > hx { 2 } else { -1 };
                            cx.c.put(*e as i32 + ox, ey as i32 - 1, hex(0x120A0E), 8.7);
                        }
                    }
                }
                if l.patch {
                    cx.c.line(hx - hr, hy - 3.0 * s, hx + 3.0 * s, ey - 1.0, hex(0x0B0B0E));
                }
                // Mund (bei Frauen dunkelrote Lippen)
                let mx = if side { hx + 4.0 * s } else { hx - 0.5 * s };
                let lip = if l.female { hex(0x8A3A3E) } else { skin[1] };
                cx.c.put(mx as i32, (hy + 5.0 * s) as i32, lip, 8.5);
                cx.c.put(mx as i32 + 1, (hy + 5.0 * s) as i32, lip, 8.5);
                if l.female && !side {
                    cx.c.put(mx as i32, (hy + 5.0 * s) as i32 + 1, shade(hex(0x8A3A3E), 1.2), 8.4);
                }
                if l.tusks {
                    let tusk = r(0xE8E0C8);
                    let txs: Vec<f32> = if side { vec![mx + 1.0 * s] } else { vec![mx - 3.0 * s, mx + 3.5 * s] };
                    for tx in txs {
                        cx.c.tube(&[(tx, hy + 6.0 * s), (tx + 0.5 * s, hy + 2.5 * s)], 2.0 * s, 1.0, &tusk, 0.5, 9.5);
                    }
                }
                if l.skull_paint {
                    let bonec = hex(0xE8E0CC);
                    for yy in (hy - hr * 0.55) as i32..(hy + hr * 0.95) as i32 {
                        for xx in (hx - hr) as i32..(hx + hr) as i32 {
                            let dx = (xx as f32 - hx) / (hr * 0.85);
                            let dy = (yy as f32 - hy - 1.0 * s) / (hr * 0.9);
                            if dx * dx + dy * dy < 1.0 {
                                cx.c.tint(xx, yy, bonec, 0.82);
                            }
                        }
                    }
                    let eyes: Vec<f32> = if side { vec![hx + 4.0 * s] } else { vec![hx - 4.0 * s, hx + 3.0 * s] };
                    for e in eyes {
                        cx.c.rect_r(e as i32 - 1, (hy - 1.0 * s) as i32, (3.5 * s) as i32, (3.5 * s) as i32, hex(0x0B0B0E), 8.6);
                        cx.c.lit(e as i32, hy as i32, hex(l.eye_col), 1.6);
                    }
                    cx.c.put(hx as i32, (hy + 3.0 * s) as i32, hex(0x0B0B0E), 8.6);
                    let mut x = hx - 3.5 * s;
                    while x < hx + 3.5 * s {
                        cx.c.vline(x as i32, (hy + 4.5 * s) as i32, (hy + 6.5 * s) as i32, hex(0x1A1416));
                        x += 2.0;
                    }
                }
                // Wangen
                if !side && !l.skull_paint {
                    cx.c.tint((hx - 5.5 * s) as i32, (hy + 3.0 * s) as i32, hex(0xD87A6A), 0.35);
                    cx.c.tint((hx + 4.5 * s) as i32, (hy + 3.0 * s) as i32, hex(0xD87A6A), 0.35);
                }
            }
            // Haare (oder Schlangen)
            if l.snake_hair {
                let sp = r(l.hair_col);
                for k in 0..8 {
                    let a = -PI * (0.05 + 0.9 * k as f32 / 7.0);
                    let wv = ((p.seed + k) as f32 * 1.7).sin() * 2.0 * s;
                    let b0 = (hx + a.cos() * hr * 0.8, hy + a.sin() * hr * 0.8);
                    let b1 = (hx + a.cos() * (hr + 5.0 * s) + wv, hy + a.sin() * (hr + 5.0 * s));
                    let b2 = (hx + a.cos() * (hr + 8.0 * s) - wv, hy + a.sin() * (hr + 9.0 * s) + 2.0 * s);
                    cx.c.tube(&[b0, b1, b2], 3.0 * s, 2.2 * s, &sp, 0.5, 10.0);
                    cx.c.dome(b2.0, b2.1, 2.0 * s, 1.7 * s, &sp, 1.0, 11.0, 0.2, 0.1);
                    cx.c.lit(b2.0 as i32, b2.1 as i32, hex(l.eye_col), 1.3);
                }
            } else if l.hair > 0 {
                let hp = &hair;
                let mut y = hy - hr - 1.0;
                let back_cover = if up { hr * 1.6 } else if l.hair >= 2 || l.female { hr * 0.55 } else { hr * 0.25 };
                while y <= hy + back_cover {
                    let dy = (y - hy) / (hr + 1.5);
                    let half = (1.0 - dy * dy).max(0.0).sqrt() * (hr + 1.5);
                    let mut x = hx - half;
                    while x <= hx + half {
                        let dx = (x - hx) / (hr + 1.5);
                        // Pony: gezackter Rand vorn
                        let fringe = !up && !side && y > hy - hr * 0.35 + ((x * 0.9).sin() * 1.5).abs() && dx.abs() < 0.7;
                        let side_face = side && x > hx - hr * 0.1 && y > hy - hr * 0.3;
                        if fringe || side_face {
                            x += 1.0;
                            continue;
                        }
                        let strand = ((x * 0.8 + y * 0.3).sin() > 0.6) as i32 as f32;
                        let v = 0.62 - dx * 0.3 - dy * 0.3 - strand * 0.12;
                        cx.c.put(x as i32, y as i32, pick(hp, v), 9.0 + (1.0 - dx * dx).max(0.0).sqrt() * 2.0);
                        x += 1.0;
                    }
                    y += 1.0;
                }
                // Glanzlinie
                for k in 0..(5.0 * s) as i32 {
                    cx.c.put((hx - 3.0 * s + k as f32) as i32, (hy - hr * 0.7) as i32, hp[5], 10.0);
                }
                // Frauen mit kurzem Haar: kinnlanger Bob (Strähnen an der Seite bis zum Kinn)
                if l.female && l.hair == 1 && !side {
                    for sx in [-1.0f32, 1.0] {
                        let mut y = hy;
                        while y < hy + hr * 0.9 {
                            for k in 0..(2.0 * s) as i32 {
                                cx.c.put((hx + sx * (hr + 0.5) - k as f32 * sx) as i32, y as i32, pick(hp, 0.5 - k as f32 * 0.08), 8.0);
                            }
                            y += 1.0;
                        }
                    }
                }
                // lang: Strähnen an der Seite bis zur Schulter (bei Frauen bis über die Schulter)
                if l.hair == 2 && !side {
                    for sx in [-1.0f32, 1.0] {
                        let mut y = hy;
                        while y < hy + hr * if l.female { 2.2 } else { 1.6 } {
                            for k in 0..(3.0 * s) as i32 {
                                cx.c.put((hx + sx * (hr + 0.5) - k as f32 * sx) as i32, y as i32, pick(hp, 0.45 - k as f32 * 0.08), 8.0);
                            }
                            y += 1.0;
                        }
                    }
                }
                if l.hair == 3 {
                    // Zopf
                    let tx = if side { hx - hr } else if up { hx } else { hx + hr + 1.0 };
                    let mut y = hy;
                    while y < hy + hr * 2.0 {
                        cx.c.put(tx as i32, y as i32, hp[if (y as i32) % 3 == 0 { 2 } else { 4 }], 8.0);
                        cx.c.put(tx as i32 + 1, y as i32, hp[2], 8.0);
                        y += 1.0;
                    }
                }
                if l.hair == 4 {
                    // wild: Zacken
                    for k in 0..7 {
                        let a = -std::f32::consts::PI * (0.1 + 0.8 * k as f32 / 6.0);
                        cx.c.tube(&[(hx + a.cos() * hr * 0.7, hy + a.sin() * hr * 0.7), (hx + a.cos() * (hr + 4.0 * s), hy + a.sin() * (hr + 4.0 * s))], 3.0 * s, 1.0, hp, 0.4, 10.0);
                    }
                }
            }
            // Bart
            if !up && l.beard > 0 {
                let bx0 = if side { hx + 1.0 * s } else { hx - 6.0 * s };
                let bx1 = if side { hx + hr } else { hx + 6.0 * s };
                let yb0 = hy + 3.0 * s;
                let yb1 = hy + hr + if l.beard == 3 { 6.0 * s } else if l.beard == 2 { 3.0 * s } else { 0.0 };
                let mut y = yb0;
                while y <= yb1 {
                    let mut x = bx0;
                    while x <= bx1 {
                        if l.beard == 1 && h01(x as i32, y as i32, 3) < 0.5 {
                            x += 1.0;
                            continue;
                        }
                        if l.beard == 3 && y > hy + hr && ((x - bx0) as i32 % 4) > 1 {
                            x += 1.0;
                            continue;
                        }
                        let mouth = (y - (hy + 5.0 * s)).abs() < 0.8 && (x - hx).abs() < 2.0 * s && !side;
                        if !mouth {
                            cx.c.put(x as i32, y as i32, pick(&hair, 0.5 - (y - yb0) / (yb1 - yb0 + 1.0) * 0.2), 9.0);
                        }
                        x += 1.0;
                    }
                    y += 1.0;
                }
            }
        }
        // Tentakelbart: sechs kleine Krakenarme, je Bild anders gewunden, mit Saugnäpfen
        if let Some(tc) = l.tentacle_beard {
            if !up {
                let tp = r(tc);
                let n = if side { 4 } else { 6 };
                for k in 0..n {
                    let fk = k as f32;
                    let x0 = if side { hx + (1.0 + fk * 1.5) * s } else { hx + (fk - (n - 1) as f32 / 2.0) * 1.9 * s };
                    let y0 = hy + hr * 0.55;
                    let ph = p.seed as f32 * 1.3 + fk * 1.7;
                    let len = (11.0 + (k % 3) as f32 * 3.5) * s;
                    let mut pts = vec![];
                    for j in 0..6 {
                        let t = j as f32 / 5.0;
                        let wig = (ph + t * 3.2).sin() * 2.6 * s * t;
                        let spread = if side { t * 3.0 * s } else { (x0 - hx) * t * 0.5 };
                        pts.push((x0 + wig + spread, y0 + len * t));
                    }
                    cx.c.tube(&pts, 2.7 * s, 0.7 * s, &tp, 0.6, 9.5);
                    for j in 1..5 {
                        let (sx, sy) = pts[j];
                        cx.c.put((sx + 0.6 * s) as i32, sy as i32, tp[5], 9.6);
                    }
                    // gekringelte Spitze
                    let (ex, ey) = pts[5];
                    cx.c.put(ex as i32 + if (ph as i32) % 2 == 0 { 1 } else { -1 }, ey as i32 - 1, tp[2], 9.6);
                }
            }
        }
        // Kopfbedeckung
        let hat = l.hat;
        if hat == 1 || hat == 4 {
            let hp = r(l.hat_col);
            let big = if hat == 4 { 1.4 } else { 1.0 };
            let brim_y = hy - hr * 0.55;
            let half = (hr + 4.0 * s) * big;
            // Krempe (Dreispitz von oben gesehen)
            let mut y = brim_y - 3.0 * s;
            while y <= brim_y + 2.0 * s {
                let t = (y - (brim_y - 3.0 * s)) / (5.0 * s);
                let w = half * (0.75 + t * 0.25);
                let mut x = hx - w;
                while x <= hx + w {
                    let v = if t > 0.8 { 0.25 } else { 0.55 - (x - hx) / w * 0.2 };
                    cx.c.put(x as i32, y as i32, pick(&hp, v), 11.0);
                    x += 1.0;
                }
                y += 1.0;
            }
            // Krone des Huts
            cx.c.dome(hx, brim_y - 4.0 * s, hr * 0.85 * big, 5.5 * s * big, &hp, 3.0, 12.0, 0.4, 0.05);
            // Goldborte
            let mut x = hx - half * 0.9;
            while x <= hx + half * 0.9 {
                cx.c.put(x as i32, (brim_y + 1.0 * s) as i32, hex(0xD2AE44), 11.5);
                x += 1.0;
            }
            if hat == 4 {
                // Feder
                let fe = pal(&[0x5A0E14, 0x8A1A22, 0xB42A30, 0xD84A44, 0xF07A6A]);
                cx.c.tube(&[(hx + 3.0 * s, brim_y - 6.0 * s), (hx + 9.0 * s, brim_y - 12.0 * s), (hx + 14.0 * s, brim_y - 13.0 * s)], 3.0 * s, 1.0, &fe, 0.5, 13.0);
            }
            if let Some(cc) = l.crown {
                let col = hex(cc);
                let mut x = hx - hr * 0.8;
                while x <= hx + hr * 0.8 {
                    let k = ((x - hx) / (2.0 * s)) as i32;
                    let ht = if k % 2 == 0 { 4.0 } else { 2.0 } * s;
                    let mut y = brim_y - 9.0 * s - ht;
                    while y < brim_y - 8.0 * s {
                        cx.c.lit(x as i32, y as i32, col, 1.1);
                        y += 1.0;
                    }
                    x += 1.0;
                }
            }
        } else if hat == 2 {
            // Kopftuch
            let bp = r(l.band_col);
            let mut y = hy - hr - 1.0;
            while y < hy - hr * 0.2 {
                let dy = (y - hy) / (hr + 1.0);
                let half = (1.0 - dy * dy).max(0.0).sqrt() * (hr + 1.5);
                let mut x = hx - half;
                while x <= hx + half {
                    let v = 0.62 - (x - hx) / half * 0.25 - if ((x + y) as i32) % 5 == 0 { 0.1 } else { 0.0 };
                    cx.c.put(x as i32, y as i32, pick(&bp, v), 11.0);
                    x += 1.0;
                }
                y += 1.0;
            }
            if side || up {
                let kx = if side { hx - hr - 1.0 } else { hx };
                for k in 0..(6.0 * s) as i32 {
                    cx.c.put((kx - k as f32 * 0.4) as i32, (hy - hr * 0.3 + k as f32) as i32, bp[2], 10.0);
                    cx.c.put((kx - k as f32 * 0.4) as i32 + 1, (hy - hr * 0.3 + k as f32) as i32, bp[1], 10.0);
                }
            }
        } else if hat == 3 {
            // Kapuze
            let cp = r(l.coat);
            let mut y = hy - hr - 3.0 * s;
            while y <= hy + hr + 2.0 * s {
                let dy = (y - hy) / (hr + 3.0 * s);
                let half = (1.0 - dy * dy).max(0.0).sqrt() * (hr + 3.0 * s);
                let mut x = hx - half;
                while x <= hx + half {
                    let dx = (x - hx) / (hr + 3.0 * s);
                    let face = !up && (if side { dx > 0.05 } else { dx.abs() < 0.62 }) && dy > -0.45 && dy < 0.75;
                    if face {
                        let cc = cx.c.get(x as i32, y as i32);
                        if cc[3] > 0 {
                            cx.c.set(x as i32, y as i32, shade(cc, 0.55));
                        }
                    } else {
                        let v = 0.6 - dx * 0.3 - dy * 0.15;
                        cx.c.put(x as i32, y as i32, pick(&cp, v), 11.0);
                    }
                    x += 1.0;
                }
                y += 1.0;
            }
            if l.hood_glow && !up {
                let ec = hex(l.eye_col);
                let eyes: Vec<f32> = if side { vec![hx + 4.0 * s] } else { vec![hx - 4.0 * s, hx + 3.0 * s] };
                for e in eyes {
                    cx.c.lit(e as i32, (hy + 0.5 * s) as i32, ec, 1.6);
                }
            }
        }
        if let (Some(cc), false) = (l.crown, hat == 1 || hat == 4) {
            let col = hex(cc);
            let by = hy - hr * 0.75;
            let mut x = hx - hr * 0.75;
            while x <= hx + hr * 0.75 {
                let k = ((x - hx) / (2.0 * s)).round() as i32;
                let ht = if k % 2 == 0 { 5.0 } else { 2.5 } * s;
                let mut y = by - ht;
                while y < by + 1.5 * s {
                    cx.c.lit(x as i32, y as i32, col, 1.1);
                    y += 1.0;
                }
                x += 1.0;
            }
        }
        if l.horns {
            let bone = r(0xD8CFB8);
            for sx in [-1.0f32, 1.0] {
                cx.c.tube(&[(hx + sx * hr * 0.6, hy - hr * 0.6), (hx + sx * (hr + 4.0 * s), hy - hr - 2.0 * s), (hx + sx * (hr + 3.0 * s), hy - hr - 7.0 * s)], 3.5 * s, 1.0, &bone, 0.5, 12.0);
            }
        }
    };

    // ---------------- Reihenfolge je Richtung
    let lantern = l.hold_lantern.is_some() || l.dual;
    if p.drink > 0 {
        // rechte Hand mit Flasche am Mund
        let hx = if side { cx.x(6.0) } else { cx.x(5.0) };
        let hy = cx.y(top(-33.0));
        if !side {
            let ax_ = cx.x(-9.0 - wide); arm(&mut cx, ax_, 0.0, true, false);
        }
        head(&mut cx);
        cx.c.tube(&[(cx.x(7.0 + wide), cx.y(top(-27.0))), (hx + 2.0 * s, hy + 6.0 * s), (hx, hy + 1.0 * s)], 4.5 * s, 4.0 * s, &coat, 0.5, 9.0);
        let bottle = pal(&[0x14301E, 0x1E4A2A, 0x2E6A3A, 0x46904E, 0x6CB46A]);
        cx.c.rect_r(hx as i32 - 2, (hy - (3 + p.drink * 2) as f32 * s) as i32, (4.0 * s) as i32, (8.0 * s) as i32, bottle[2], 12.0);
        cx.c.put(hx as i32 - 2, (hy - (3 + p.drink * 2) as f32 * s) as i32, bottle[4], 12.0);
        cx.c.dome(hx, hy + 1.0 * s, 2.4 * s, 2.4 * s, &skin, 1.5, 12.0, 0.3, 0.1);
    } else if p.shoot > 0 {
        if side {
            head(&mut cx);
            let sy = cx.y(top(-26.0));
            cx.c.tube(&[(cx.x(0.0), sy), (cx.x(10.0), sy)], 4.5 * s, 4.0 * s, &coat, 0.5, 8.0);
            cx.c.dome(cx.x(11.0), sy, 2.4 * s, 2.4 * s, &skin, 1.5, 9.0, 0.3, 0.1);
            pistol(cx.c, cx.x(11.0), sy - 1.0, 1.0, s);
            if p.shoot == 2 {
                cx.c.lit(cx.x(22.0) as i32, sy as i32 - 1, hex(0xFFD27A), 2.0);
                cx.c.lit(cx.x(23.0) as i32, sy as i32 - 1, hex(0xFFF0C0), 2.0);
            }
        } else if up {
            let ax_ = cx.x(-9.0 - wide); arm(&mut cx, ax_, 0.0, false, false);
            head(&mut cx);
        } else {
            let ax_ = cx.x(-9.0 - wide); arm(&mut cx, ax_, 0.0, true, false);
            head(&mut cx);
            let sx = cx.x(9.0 + wide);
            cx.c.tube(&[(sx, cx.y(top(-27.0))), (sx, cx.y(top(-12.0)))], 4.5 * s, 4.0 * s, &coat, 0.5, 9.0);
            pistol(cx.c, sx, cx.y(top(-10.0)), 0.0, s);
            for k in 0..(6.0 * s) as i32 {
                cx.c.put(sx as i32, (cx.y(top(-10.0)) + k as f32) as i32, if k < 2 { hex(0x46301E) } else { hex(0x4A525C) }, 10.0);
            }
        }
    } else if side {
        head(&mut cx);
        let ax_ = cx.x(-1.0 + lean * 0.4); arm(&mut cx, ax_, p.arm_a * s, true, lantern);
    } else if up {
        let ax_ = cx.x(-9.0 - wide); arm(&mut cx, ax_, p.arm_a * s, false, false);
        let ax_ = cx.x(9.0 + wide); arm(&mut cx, ax_, p.arm_b * s, false, lantern);
        head(&mut cx);
    } else {
        let ax_ = cx.x(9.0 + wide); arm(&mut cx, ax_, p.arm_b * s, true, false);
        let ax_ = cx.x(-9.0 - wide); arm(&mut cx, ax_, p.arm_a * s, true, lantern);
        head(&mut cx);
    }
    if up {
        let (wx, wy) = (cx.x(lean * 0.3), cx.y(top(-26.0)));
        draw_wings(cx.c, l, p, s, wx, wy, false, 12.0);
    }
    if !weapon_first {
        draw_wpn(&mut cx);
    }
    if l.four_arms {
        // zweites Armpaar unter den Schultern, jede Hand ein Säbel; dazu ein Säbel in der Linken
        let bone = if l.skeleton { r(0xD8CFB8) } else { r(l.skin) };
        let w = l.weapon.unwrap_or("cutlass");
        let swing = (p.w_ang - 1.3) * 0.8;
        for sx in [-1.0f32, 1.0] {
            if side && sx > 0.0 {
                continue;
            }
            let shx = cx.x(sx * (7.0 + wide));
            let shy = cx.y(top(-21.0));
            let hx = cx.x(sx * (16.0 + wide) + swing * 3.0 * sx);
            let hy = cx.y(top(-11.0 + swing * 2.0));
            let mx = (shx + hx) / 2.0 + sx * 3.0 * s;
            let my = (shy + hy) / 2.0 + 2.0 * s;
            cx.c.tube(&[(shx, shy), (mx, my), (hx, hy)], 2.2 * s, 1.8 * s, &bone, 0.5, 7.0);
            cx.c.dome(hx, hy, 2.0 * s, 2.0 * s, &bone, 1.5, 8.0, 0.3, 0.1);
            let ang = if sx < 0.0 { 2.5 - swing } else { 0.65 + swing };
            draw_weapon(cx.c, hx, hy, ang, w, s);
        }
        if !side {
            let (hx, hy) = if up { (cx.x(10.0 + wide), cx.y(top(-16.0))) } else { (cx.x(-10.0 - wide), cx.y(top(-16.0))) };
            draw_weapon(cx.c, hx, hy, if up { 0.3 - swing } else { 2.0 - swing }, w, s);
        }
    }
    if let Some(sc) = l.skulls {
        let (fx_, fy_) = (cx.fx, cx.fy);
        draw_skulls(cx.c, sc, s, fx_, fy_, p.seed);
    }
    if let Some(a) = l.aura {
        let ac = hex(a);
        for i in 0..30 {
            let x = (h01(i, p.seed, 3) * cx.c.w as f32) as i32;
            let y = (h01(i, p.seed, 4) * (cx.c.h - 4) as f32) as i32;
            if cx.c.a(x, y) > 0 {
                cx.c.glow(x, y, ac, 0.7);
            }
        }
    }
}

pub fn pose_for(anim: &str, f: usize, dir: &str) -> Pose {
    let side = dir == "side";
    let up = dir == "up";
    let base = Pose { w_show: true, w_ang: if side { 1.9 } else if up { 1.9 } else { 1.3 }, seed: f as i32, ..Default::default() };
    match anim {
        "idle" => Pose { bob: [0.0, 0.0, 1.0, 1.0][f % 4], ..base },
        "walk" => {
            let s = [0.0, 1.5, 2.5, 0.0, -1.5, -2.5][f % 6];
            let b = [0.0, -1.0, 0.0, 0.0, -1.0, 0.0][f % 6];
            Pose {
                bob: b,
                leg_a: if side { s } else if s > 0.0 { 1.0 } else { 0.0 },
                leg_b: if side { 0.0 } else if s < 0.0 { 1.0 } else { 0.0 },
                arm_a: if side { -s * 1.5 } else if s < 0.0 { 1.5 } else { -0.5 },
                arm_b: if s > 0.0 { 1.5 } else { -0.5 },
                ..base
            }
        }
        "atk" => {
            let ang = if side {
                [-2.2, -1.2, 0.0, 0.8, 1.4][f]
            } else if up {
                [std::f32::consts::PI + 1.3, std::f32::consts::PI + 0.6, std::f32::consts::PI - 0.3, std::f32::consts::PI - 1.0, 2.0][f]
            } else {
                [-1.3, -0.4, 0.6, 1.8, 1.6][f]
            };
            Pose { w_ang: ang, bob: if f == 2 { 1.0 } else { 0.0 }, arm_a: if side { [-4.0, -1.0, 4.0, 6.0, 3.0][f] } else { 0.0 }, lean: [-1.5, -0.5, 1.5, 2.0, 0.5][f], w_behind: side && f < 2, ..base }
        }
        "hurt" => Pose { lean: -3.0, bob: 1.0, w_ang: base.w_ang + 0.7, ..base },
        "cast" => Pose { w_show: false, cast: f as i32 + 1, bob: -(f as f32), ..base },
        "drink" => Pose { w_show: false, drink: f as i32 + 1, lean: -(f as f32) * 0.5, ..base },
        "sit" => Pose { w_show: false, sit: true, ..base },
        "shoot" => Pose { w_show: false, shoot: f as i32 + 1, ..base },
        _ => base,
    }
}

fn roll_frame(c: &mut Canvas, dir: &str, f: usize, l: &Look, s: f32) {
    let coat = r(if l.skeleton { 0xB0A890 } else { l.coat });
    let skin = r(if l.skeleton { 0xD8CFB8 } else { l.skin });
    let hair = r(l.hair_col);
    let cx = c.w as f32 / 2.0;
    let cy = c.h as f32 - 15.0 * s - pad() as f32;
    c.dome(cx, cy, 12.0 * s, 11.0 * s, &coat, 6.0, 0.0, 0.5, 0.0);
    let a = f as f32 / 5.0 * std::f32::consts::TAU + if dir == "up" { std::f32::consts::PI } else { 0.0 } - std::f32::consts::FRAC_PI_2;
    let (hx, hy) = (cx + a.cos() * 6.0 * s, cy + a.sin() * 6.0 * s);
    c.dome(hx, hy, 6.0 * s, 6.0 * s, &skin, 4.0, 6.0, 0.4, 0.05);
    if !l.skeleton && l.hair > 0 {
        c.dome(hx - a.cos() * 2.0, hy - a.sin() * 2.0, 5.5 * s, 5.5 * s, &hair, 3.0, 7.0, 0.4, 0.0);
    }
    let ba = a + std::f32::consts::PI * 0.9;
    let boot = pal(&[0x0E0A0C, 0x1A1416, 0x2A2024, 0x3E3034, 0x56464A]);
    c.dome(cx + ba.cos() * 8.0 * s, cy + ba.sin() * 8.0 * s, 3.5 * s, 3.0 * s, &boot, 2.0, 6.0, 0.4, 0.0);
    // Staubwolke
    let dust = pal(&[0x8A7A62, 0xAE9C80, 0xCCBE9E, 0xE2D6B8]);
    for i in 0..6 {
        let x = cx - 12.0 * s + i as f32 * 4.0 * s;
        c.put(x as i32, (cy + 11.0 * s) as i32, dust[(i % 3) as usize + 1], 0.0);
    }
}

fn dead_frame(c: &mut Canvas, l: &Look, s: f32) {
    if l.skeleton {
        let bone = r(0xD8CFB8);
        let cx = c.w as f32 / 2.0;
        let cy = c.h as f32 - 8.0 * s - pad() as f32;
        for i in 0..12 {
            let x = cx - 16.0 * s + h01(i, 1, 5) * 32.0 * s;
            let y = cy - 3.0 * s + h01(i, 2, 5) * 6.0 * s;
            let len = 4.0 + h01(i, 3, 5) * 5.0;
            c.tube(&[(x, y), (x + len * s, y + (h01(i, 4, 5) - 0.5) * 3.0)], 2.0 * s, 2.0 * s, &bone, 0.4, 2.0);
        }
        c.dome(cx + 6.0 * s, cy - 5.0 * s, 6.0 * s, 5.5 * s, &bone, 3.0, 3.0, 0.4, 0.05);
        c.put((cx + 4.0 * s) as i32, (cy - 5.0 * s) as i32, hex(0x0A0A0E), 4.0);
        c.put((cx + 8.0 * s) as i32, (cy - 5.0 * s) as i32, hex(0x0A0A0E), 4.0);
        return;
    }
    let mut tmp = Canvas::new(c.w, c.h);
    let pose = Pose { w_show: false, ..Default::default() };
    let mut lying = l.clone();
    lying.hover = 0.0;
    lying.wings = None;
    lying.skulls = None;
    paint_human(&mut tmp, "down", &pose, &lying, s);
    // 90° drehen und auf den Boden legen
    let fw = c.w;
    for y in 0..tmp.h {
        for x in 0..tmp.w {
            let col = tmp.get(x, y);
            if col[3] == 0 {
                continue;
            }
            let nx = (tmp.h - 1 - y) - (tmp.h - fw) / 2 - 2;
            let ny = x - fw / 2 + c.h - (10.0 * s) as i32 - pad();
            c.put(nx, ny, shade(col, 0.82), tmp.rel[tmp.idx(x, y)]);
        }
    }
    c.cur_up = 0;
    let blood = pal(&[0x3A0A0E, 0x5A1018, 0x7A1A22, 0x9A2A2E]);
    for k in 0..10 {
        c.set(c.w / 2 - 12 + k * 3, c.h - 3 - pad(), blood[(k % 3) as usize]);
        c.set(c.w / 2 - 11 + k * 3, c.h - 4 - pad(), blood[1]);
    }
    c.cur_up = 255;
}

/// Ein Bild einer Figur.
/// Feinschliff jeder Figur (Spieler, NPCs, Gegner gleich): Formlicht an den Kanten, Stoffstruktur und
/// Mantelfalten, Haarsträhnen, glatte Haut mit Subsurface-Wärme, Metallglanz und Mikrorelief.
fn finish(c: &mut Canvas, l: &Look, seed: i32) {
    let skin = if l.skeleton { Vec::new() } else { r(l.skin) };
    let hair = r(l.hair_col);
    let coat = r(l.coat);
    let near_pal = |pal: &[Rgba], p: Rgba| -> bool {
        pal.iter().any(|q| {
            let dr = p[0] as i32 - q[0] as i32;
            let dg = p[1] as i32 - q[1] as i32;
            let db = p[2] as i32 - q[2] as i32;
            dr * dr + dg * dg + db * db <= 450
        })
    };
    let (w, h) = (c.w, c.h);
    let mut out = c.col.clone();
    let solid = |c: &Canvas, x: i32, y: i32| c.a(x, y) > 0;
    for y in 0..h {
        for x in 0..w {
            let i = c.idx(x, y);
            let p = c.col[i];
            if p[3] == 0 {
                continue;
            }
            let is_skin = near_pal(&skin, p);
            let is_hair = !is_skin && near_pal(&hair, p);
            let is_coat = !is_skin && !is_hair && near_pal(&coat, p);
            let (rf, gf, bf) = (p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
            let lum = 0.299 * rf + 0.587 * gf + 0.114 * bf;
            let mx = rf.max(gf).max(bf);
            let sat = if mx > 0.0 { (mx - rf.min(gf).min(bf)) / mx } else { 0.0 };
            let mut k = 1.0;
            // Formlicht: Licht von oben links, Kanten oben/links heller, unten/rechts dunkler
            let tl = !solid(c, x - 1, y) || !solid(c, x, y - 1);
            let br = !solid(c, x + 1, y) || !solid(c, x, y + 1);
            if tl && !br {
                k *= 1.11;
            } else if br && !tl {
                k *= 0.86;
            }
            let n = h01(x, y, seed);
            if is_hair {
                // Strähnen: schräge helle und dunkle Linien + Haarglanz
                let st = (x * 2 + y + seed) % 5;
                k *= if st == 0 { 1.11 } else if st == 3 { 0.91 } else { 1.0 };
                c.emi[i][3] = c.emi[i][3].max(86);
            } else if is_skin {
                // Haut bleibt seidig-glatt mit natürlichem Hautglanz
                if tl {
                    k *= 1.04;
                }
                c.emi[i][3] = c.emi[i][3].max(46);
            } else {
                // Gewebe: feines Rauschen und Köperbindung
                k *= 0.97 + n * 0.06;
                if (x + y) & 1 == 0 {
                    k *= 1.018;
                }
                if is_coat {
                    // senkrechte Falten im Mantel + Relief-Wellen
                    let fo = ((x as f32 - w as f32 * 0.5) * 1.35 + y as f32 * 0.12 + seed as f32 * 0.7).sin();
                    if fo > 0.80 {
                        k *= 0.89;
                        c.rel[i] -= 0.45;
                    } else if fo < -0.86 {
                        k *= 1.07;
                        c.rel[i] += 0.45;
                    }
                    c.emi[i][3] = c.emi[i][3].max(42);
                }
            }
            out[i] = shade(p, k);
            if !is_skin {
                c.rel[i] += (n - 0.5) * 0.75;
            }
            // Stahl, Silber, Messing und Knochen glänzen im PBR-Shader
            if sat < 0.16 && lum > 0.40 && !is_skin && !is_hair {
                c.emi[i][3] = c.emi[i][3].max(185);
            }
        }
    }
    c.col = out;
}

/// Zusätzlicher Rand ringsum (px) für die nächsten Bilder – die HD-Fassungen des Startgebiets malen mit
/// Rand, damit Waffen, Füße und Fallposen nicht am Bildrand abgeschnitten werden (Fuß rückt mit nach oben)
pub static PAD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

fn pad() -> i32 {
    PAD.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn frame(l: &Look, dir: &str, anim: &str, f: usize, s: f32) -> Canvas {
    // größere Waffe: mehr Platz zu beiden Seiten und nach oben (die Figur bleibt unten mittig)
    let big = (l.weapon_scale - 1.0).max(0.0);
    let fw = (64.0 * s) as i32 + (big * 25.0 * s) as i32 * 2;
    let fh = (72.0 * s) as i32 + if l.crown.is_some() || l.hat == 4 || l.snake_hair { (8.0 * s) as i32 } else { 0 } + ((l.hover + 2.0) * s) as i32 * (l.hover > 0.0) as i32 + (big * 28.0 * s) as i32;
    let mut c = Canvas::new(fw + 2 * pad(), fh + 2 * pad());
    match anim {
        "roll" => roll_frame(&mut c, dir, f, l, s),
        "dead" => dead_frame(&mut c, l, s),
        _ => paint_human(&mut c, dir, &pose_for(anim, f, dir), l, s),
    }
    finish(&mut c, l, (l.coat as i32 ^ l.skin as i32) & 63);
    c.outline(true, 0.95);
    c
}

/// Vorgaben für Gegner, NPCs und Könige.
pub fn preset(name: &str) -> (Look, f32) {
    let d = Look::default;
    let mut s = 1.0;
    let l = match name {
        "skeleton" => Look { skeleton: true, rags: true, coat: 0x3A2E2A, hat: 2, band_col: 0x4A1A1E, weapon: Some("cutlass"), ..d() },
        // Kapitän Kielholer, Herr der Galgenfeste: Skelett im blutroten Kapitänsrock, zwei Säbel, grüne Augen
        "skelCaptain" => {
            s = 1.3;
            Look { skeleton: true, coat: 0x4A161C, pants: 0x1A1418, hat: 4, hat_col: 0x141016, band_col: 0xB08A3A, sash: Some(0x8A6A2A), weapon: Some("cutlass"), weapon_scale: 1.2, dual: true, eye_col: 0x5FF2C8, body: 1, ..d() }
        }
        "skelBrute" => Look { skeleton: true, rags: true, coat: 0x2A2A30, hat: 1, hat_col: 0x1A1A20, weapon: Some("hammer"), body: 1, ..d() },
        "skelGunner" => Look { skeleton: true, rags: true, coat: 0x2E3E52, hat: 0, weapon: Some("dagger"), ..d() },
        "drowned" => Look { drowned: true, skin: 0x5C7454, hair_col: 0x1F4A4C, hair: 2, coat: 0x2E3A36, pants: 0x24302C, weapon: Some("trident"), ..d() },
        "drownedIce" => Look { drowned: true, skin: 0x8EA6B0, hair_col: 0xC9D6D8, hair: 2, coat: 0x3E4E5A, pants: 0x2E3A44, weapon: Some("trident"), eye_col: 0xB8FFE8, ..d() },
        "ashSkeleton" => Look { skeleton: true, rags: true, coat: 0x4A2A22, hat: 2, band_col: 0x8A3A1E, weapon: Some("cutlass"), eye_col: 0xF0642A, aura: Some(0xC2502E), ..d() },
        // der Geisterkapitän am Steg des Galgenstrands: fahl, schwebend, mit Geisterlaterne
        "ghostCaptain" => Look { drowned: true, skin: 0x9EC8C4, hair: 4, hair_col: 0xD8E4E0, beard: 2, hat: 4, hat_col: 0x18242A, coat: 0x26363E, pants: 0x1C262C, shirt: 0x7E9A9C, sash: Some(0x3E5A60), eye_col: 0x9AFFF0, aura: Some(0x7AE8E0), hold_lantern: Some(0x7AE8E0), hover: 4.0, weapon: None, ..d() },
        "stormSailor" => Look { skin: 0x8FA3A8, hair_col: 0x24394A, hair: 4, coat: 0x24394A, hat: 3, hood_glow: true, eye_col: 0xB8FFE8, weapon: Some("rapier"), drowned: true, ..d() },
        // Monster in Menschengestalt
        "abyssPirate" => {
            s = 1.1;
            Look { fish: true, skin: 0x3E7A6E, hair: 0, hair_col: 0xB8443A, coat: 0x2A3A4A, pants: 0x1E2A2E, shirt: 0x5A6A5A, hat: 1, hat_col: 0x1A1A22, weapon: Some("cutlass"), eye_col: 0xF0E05A, drowned: true, ..d() }
        }
        "voodoo" => {
            s = 1.15;
            Look { skin: 0x4A3028, hair: 4, hair_col: 0x1A1416, skull_paint: true, hat: 4, hat_col: 0x2A1A2A, coat: 0x4A2A5A, pants: 0x2A1E26, sash: Some(0x8A1E26), weapon: Some("fetish"), cast_col: 0x9AFF6A, skulls: Some(0x9AFF6A), eye_col: 0x9AFF6A, ..d() }
        }
        "orcCaptain" => {
            s = 1.45;
            Look { skin: 0x5E7A3A, body: 1, tusks: true, hair: 0, hat: 4, hat_col: 0x2A2420, coat: 0x5A2A1E, pants: 0x2A2420, shirt: 0x8A7A5A, patch: true, weapon: Some("cleaver"), sash: Some(0x8A6A2A), ..d() }
        }
        "stormHarpy" => {
            s = 1.05;
            Look { skin: 0xA8B8C8, hair: 2, hair_col: 0xD8E4F0, wings: Some((0x5A6A80, 0)), bird_legs: true, hover: 9.0, coat: 0x3A4A5E, pants: 0x3A4A5E, robe: false, weapon: Some("dagger"), eye_col: 0xB8FFE8, drowned: true, aura: Some(0xB8FFE8), ..d() }
        }
        "bellConstruct" => {
            s = 1.6;
            Look { construct: true, bell: true, skin: 0xB08A3A, coat: 0x6A5030, pants: 0x3A2E24, body: 1, weapon: Some("anchor"), eye_col: 0x5FF2C8, hair: 0, ..d() }
        }
        "gorgonQueen" => {
            s = 1.8;
            Look { snake_tail: Some(0x3E7A6A), snake_hair: true, hair_col: 0x4A8A5A, skin: 0x9FC3B0, crown: Some(0xB8FFE8), coat: 0x2E4A5A, weapon: Some("trident"), eye_col: 0xB8FFE8, drowned: true, aura: Some(0x9FC3D0), cast_col: 0xB8FFE8, ..d() }
        }
        "clockStorm" => {
            s = 1.8;
            Look { construct: true, wings: Some((0x3A3440, 1)), hover: 12.0, skin: 0x9A7A3A, coat: 0x24394A, pants: 0x1E2A36, crown: Some(0xD8E4F0), weapon: Some("cutlass"), eye_col: 0xD8E4F0, aura: Some(0x8FA3A8), cast_col: 0xD8E4F0, hair: 0, ..d() }
        }
        // Geist der Weberin (Prolog): bleiche Frau, Silberhaar, Kleid wie Spinnenseide
        "weaver" => Look { skin: 0xD8E2E8, hair_col: 0xE6ECF0, hair: 2, coat: 0x7E93A6, robe: true, sash: Some(0xF0F4F6), weapon: None, eye_col: 0x8FF2E8, ..d() },
        "lanternMaid" => Look { skin: 0xE0B896, hair_col: 0xA8A8A0, hair: 2, coat: 0x4A6170, hat: 3, robe: true, hold_lantern: Some(0x5FF2C8), weapon: None, ..d() },
        "smith" => Look { skin: 0x9A6A4C, hair_col: 0x26201E, hair: 0, beard: 2, body: 1, coat: 0x3A3430, apron: true, weapon: Some("hammer"), ..d() },
        "merchant" => Look { skin: 0xC49674, hair_col: 0x5A1A1E, hair: 2, coat: 0x3A2A3A, robe: true, hat: 3, hood_glow: false, hold_lantern: Some(0xF0A040), weapon: None, sash: Some(0xB08A3A), ..d() },
        "shipmaster" => Look { skin: 0xB8865E, hair_col: 0xC8C4BC, hair: 1, beard: 3, body: 1, coat: 0x23324A, hat: 1, hat_col: 0x1E1E26, apron: true, sash: Some(0xC8A048), weapon: None, ..d() },
        "carver" => Look { skin: 0xC49674, hair_col: 0xA8A8A0, hair: 3, beard: 2, coat: 0x4A5A36, hat: 0, weapon: None, patch: true, ..d() },
        "crewFire" => Look { skin: 0x9A6A4C, hair_col: 0x26201E, hair: 3, coat: 0x8A2A30, hat: 2, band_col: 0xC2502E, weapon: Some("cutlass"), ..d() },
        "crewIce" => Look { skin: 0xE0B896, hair_col: 0xE8E4E0, hair: 2, coat: 0x2E4466, hat: 0, weapon: Some("rapier"), ..d() },
        "crewWind" => Look { skin: 0x6A4430, hair_col: 0x26201E, hair: 4, beard: 1, coat: 0x4A6170, hat: 1, weapon: Some("dagger"), ..d() },
        "crewEarth" => Look { skin: 0xC49674, hair_col: 0x5A3A22, hair: 1, beard: 2, body: 1, coat: 0x4A5A36, hat: 2, band_col: 0x34473A, weapon: Some("club"), ..d() },
        // Dorfbewohner (Dark Fantasy): fahle Haut, abgetragene, gedeckte Kleidung
        "villagerA" => Look { skin: 0xC8A88C, hair_col: 0x5A2A1A, hair: 3, coat: 0x343E4A, robe: true, hat: 2, band_col: 0x8A8270, weapon: None, ..d() },
        "villagerB" => Look { skin: 0xB08A70, hair_col: 0x8A8A84, hair: 1, beard: 2, coat: 0x4A4030, hat: 0, weapon: None, ..d() },
        "villagerC" => Look { skin: 0x8A6450, hair_col: 0x1E1A18, hair: 2, coat: 0x4E2228, robe: true, hat: 0, weapon: None, ..d() },
        "villagerD" => Look { skin: 0xC8A88C, hair_col: 0x3E2A1A, hair: 4, beard: 1, coat: 0x2A3C34, hat: 1, hat_col: 0x2E2620, weapon: None, ..d() },
        "villagerE" => Look { skin: 0xC09A80, hair_col: 0xB0ACA4, hair: 2, coat: 0x3C3446, robe: true, hat: 3, apron: true, weapon: None, ..d() },
        "villagerF" => Look { skin: 0x9C7058, hair_col: 0x2A2018, hair: 1, beard: 3, coat: 0x524a34, hat: 2, band_col: 0x22303E, apron: true, weapon: None, ..d() },
        "villagerG" => Look { skin: 0xD0AA90, hair_col: 0x7A4422, hair: 3, coat: 0x46261E, robe: true, hat: 0, sash: Some(0x6A5A3A), weapon: None, ..d() },
        "villagerH" => Look { skin: 0x8A5A40, hair_col: 0xA8A8A0, hair: 0, beard: 2, coat: 0x2E3E4E, hat: 1, hat_col: 0x2A2A30, weapon: None, patch: true, ..d() },
        // Stillwasser (Prolog): freundliche Ertrunkene – fahle, meergrüne Haut, nasses Haar,
        // verblichene, triefende Kleidung mit Tangsträhnen, schwach leuchtende Augen
        "drownA" => Look { female: true, drowned: true, skin: 0x9DB6AC, hair: 3, hair_col: 0x2C4A48, coat: 0x46606A, robe: true, apron: true, hat: 2, band_col: 0x8A8A78, eye_col: 0xCFF6EC, weapon: None, ..d() },
        "drownB" => Look { drowned: true, skin: 0x8FA69C, hair: 1, hair_col: 0xB8C4C0, beard: 2, coat: 0x56604A, pants: 0x2E3A38, hat: 1, hat_col: 0x3A4A44, eye_col: 0xCFF6EC, weapon: None, ..d() },
        "drownC" => Look { drowned: true, skin: 0xA4BCB2, hair: 4, hair_col: 0x3A2E26, coat: 0x2E4656, shirt: 0xB8C8C4, hat: 2, band_col: 0x7A3A34, sash: Some(0x6A4A3A), eye_col: 0xCFF6EC, weapon: None, ..d() },
        "drownD" => Look { female: true, drowned: true, skin: 0x98B2A8, hair: 2, hair_col: 0x6A4A2A, coat: 0x5E5068, robe: true, hat: 0, sash: Some(0x8A7A5A), eye_col: 0xCFF6EC, weapon: None, ..d() },
        // der Wirt der Kneipe „Zur Letzten Flut“: stämmig, kahl, mächtiger Bart, Schürze über der Weste
        // der Fährmann am Anleger der Startinsel: Kapuzenmantel, fahles Totengesicht, Laterne
        "ferryman" => Look { drowned: true, body: 1, skin: 0x8E9C96, hair: 0, hair_col: 0x5A5E5C, beard: 3, coat: 0x1E2026, robe: true, hat: 3, hood_glow: true, hold_lantern: Some(0x8FF2E8), eye_col: 0x8FF2E8, sash: Some(0x4A3A2A), weapon: None, ..d() },
        "drownKeeper" => Look { drowned: true, body: 1, skin: 0x92AA9E, hair: 0, hair_col: 0x9AA8A4, beard: 3, coat: 0x3E3428, shirt: 0xC0CCC4, apron: true, eye_col: 0xCFF6EC, weapon: None, ..d() },
        // aufgebrachter Mob einer feindlich gewordenen Siedlung (wie die Dorfbewohner gekleidet,
        // aber bewaffnet: Knüppel, Mistgabel, Messer)
        "mobA" => Look { skin: 0xC8A88C, hair_col: 0x3E2A1A, hair: 4, beard: 1, coat: 0x2A3C34, hat: 1, hat_col: 0x2E2620, apron: true, weapon: Some("club"), ..d() },
        "mobB" => Look { skin: 0xB08A70, hair_col: 0x8A8A84, hair: 1, beard: 2, coat: 0x4A4030, hat: 2, band_col: 0x4A2220, weapon: Some("trident"), ..d() },
        "mobC" => Look { skin: 0x8A6450, hair_col: 0x1E1A18, hair: 2, coat: 0x4E2228, robe: true, hat: 0, weapon: Some("dagger"), ..d() },
        // Händler der Siedlungen
        "smithIlka" => Look { skin: 0x9A6A4C, hair_col: 0xC2502E, hair: 3, coat: 0x4A2A22, apron: true, body: 1, sash: Some(0xF0742A), weapon: Some("hammer"), ..d() },
        "furWendla" => Look { skin: 0xF0D0B8, hair_col: 0xE8E4E0, hair: 2, coat: 0xC8C0B0, robe: true, hat: 3, sash: Some(0x6A8AA8), hold_lantern: Some(0x9AE8FF), weapon: None, ..d() },
        "mapOrrin" => Look { skin: 0xB8865E, hair_col: 0x26201E, hair: 4, beard: 1, coat: 0x23324A, hat: 1, hat_col: 0x1E1E26, sash: Some(0xC8A048), patch: true, weapon: None, ..d() },
        "witchMabel" => Look { skin: 0x7A9A6A, hair_col: 0x1F4A4C, hair: 2, coat: 0x34473A, robe: true, hat: 4, hat_col: 0x1A2A1E, skulls: Some(0x9AFF6A), hold_lantern: Some(0x9AFF6A), weapon: None, ..d() },
        "kingFire" => {
            s = 1.5;
            Look { skin: 0x4A2A28, hair_col: 0xC2502E, hair: 4, beard: 3, coat: 0x5A1A1E, hat: 4, hat_col: 0x2A1A1A, crown: Some(0xF0742A), body: 1, weapon: Some("greatsword"), drowned: true, eye_col: 0xF0742A, aura: Some(0xC2502E), cast_col: 0xF0742A, ..d() }
        }
        "kingIce" => {
            s = 1.5;
            Look { skin: 0x9FC3D0, hair_col: 0xE2ECEE, hair: 2, coat: 0x3E5A6A, robe: true, crown: Some(0xB8FFE8), weapon: Some("rapier"), drowned: true, eye_col: 0xB8FFE8, aura: Some(0x9FC3D0), cast_col: 0xB8FFE8, ..d() }
        }
        "kingWind" => {
            s = 1.5;
            Look { skin: 0x6A7A80, hair_col: 0x24394A, hair: 4, beard: 2, coat: 0x24394A, hat: 1, hat_col: 0x16232E, crown: Some(0xD8E4F0), weapon: Some("cutlass"), drowned: true, eye_col: 0xD8E4F0, aura: Some(0x8FA3A8), cast_col: 0xD8E4F0, ..d() }
        }
        // Endboss zu Fuß: Malakor, der Ertrunkene König – vier Schwerter, Tentakelbart, Korallenkrone
        "malakor" => {
            s = 1.9;
            Look { skin: 0x5E7C70, hair_col: 0x1E3A36, hair: 2, coat: 0x12302A, pants: 0x16241F, shirt: 0x2A3A30, crown: Some(0xC8A85A), body: 1, sash: Some(0x6A1E22), weapon: Some("cutlass"), four_arms: true, tentacle_beard: Some(0x2E5A4A), drowned: true, eye_col: 0x6AFFB8, aura: Some(0x2E8A6A), cast_col: 0x6AFFB8, ..d() }
        }
        "kingEarth" => {
            s = 1.5;
            Look { skin: 0x5C7454, hair_col: 0x1F4A4C, hair: 2, beard: 3, body: 1, coat: 0x34473A, robe: true, crown: Some(0x9ACF6A), weapon: Some("anchor"), drowned: true, eye_col: 0x9ACF6A, aura: Some(0x5C7454), cast_col: 0x9ACF6A, horns: true, ..d() }
        }
        _ => d(),
    };
    (l, s)
}

pub const PRESET_NAMES: [&str; 52] = [
    "weaver", "skelCaptain", "abyssPirate", "voodoo", "orcCaptain", "stormHarpy", "bellConstruct", "gorgonQueen", "clockStorm",
    "skeleton", "skelBrute", "skelGunner", "drowned", "drownedIce", "ashSkeleton", "stormSailor", "lanternMaid", "smith", "merchant", "shipmaster", "carver", "crewFire", "crewIce", "crewWind", "crewEarth", "villagerA", "villagerB", "villagerC", "villagerD", "villagerE", "villagerF", "villagerG", "villagerH", "smithIlka", "furWendla", "mapOrrin", "witchMabel", "kingFire", "kingIce", "kingWind", "kingEarth", "malakor", "ghostCaptain", "mobA", "mobB", "mobC", "drownA", "drownB", "drownC", "drownD", "drownKeeper", "ferryman",
];
