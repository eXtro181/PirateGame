//! Boden: kachelbare Materialtexturen (128²) pro Biom und das Backen von Boden-Chunks.
//! Materialgrenzen mischen pro Pixel mit Rauschen (runde, organische Ränder), höhere
//! Materialien (Gras) bekommen eine dunkle Kante und werfen einen Schatten auf Wege.
//! Klippenwände sind Säulenbasalt mit Graslippe; sie stehen aufrecht und bekommen Normalen,
//! damit Lichter sie räumlich ausleuchten.

use crate::canvas::Canvas;
use crate::color::*;
use crate::noise::*;

pub const T: i32 = 32; // Kachelgröße
pub const FACE_ROWS: i32 = 3; // Klippenwand = 3 Kachelreihen
pub const LEVEL_H: f32 = 96.0; // Höhe einer Ebene in px
/// Höhe einer Klippenwand im Bild (px)
pub const FACE_PX: i32 = FACE_ROWS * T;
/// Höhe einer Naturkante (px): wie in A Link to the Past eine klare Felswand, so hoch wie eine
/// Festungsstufe (früher 168 px flacher Hang – Bild und Begehbarkeit waren schwer zu lesen)
pub const SLOPE_PX: i32 = FACE_PX;
/// Breite der seitlichen Felswand (schmal, von der Seite gesehen) und der Kante oben (px)
pub const BANK_PX: i32 = 22;
pub const RIM_PX: i32 = 10;
/// Tiefe der Kante nach Süden: Festungsmauer steil, Naturhang flach
pub fn face_px(b: Biome) -> i32 {
    if b == Biome::Hub {
        FACE_PX
    } else {
        SLOPE_PX
    }
}
const TEX: i32 = 256;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mat {
    Water = 0,
    Sand = 1,
    Grass = 2,
    Dirt = 3,
    Cobble = 4,
    Marble = 5,
    Plank = 6,
    Hex = 7,
    Ash = 8,
    Snow = 9,
    Ice = 10,
    Mud = 11,
    Meadow = 12,
    Rock = 13,
    Moss = 14,
    Abyss = 15,
}
impl Mat {
    pub fn from_u8(v: u8) -> Mat {
        use Mat::*;
        match v {
            1 => Sand,
            2 => Grass,
            3 => Dirt,
            4 => Cobble,
            5 => Marble,
            6 => Plank,
            7 => Hex,
            8 => Ash,
            9 => Snow,
            10 => Ice,
            11 => Mud,
            12 => Meadow,
            13 => Rock,
            14 => Moss,
            15 => Abyss,
            _ => Water,
        }
    }
    /// Überlagerungs-Priorität (höher = liegt oben).
    pub fn prio(self) -> f32 {
        use Mat::*;
        match self {
            Water => 0.0,
            Abyss => 0.0,
            Sand => 1.0,
            Mud => 2.0,
            Ash => 3.0,
            Dirt => 4.0,
            Ice => 5.0,
            Rock => 5.5,
            Moss => 6.0,
            Grass => 7.0,
            Meadow => 7.5,
            Snow => 7.5,
            Hex => 8.0,
            Cobble => 9.0,
            Marble => 10.0,
            Plank => 11.0,
        }
    }
    /// erhabene Materialien werfen Kante + Schatten
    pub fn raised(self) -> f32 {
        use Mat::*;
        match self {
            Grass | Meadow | Moss => 3.0,
            Snow => 2.5,
            Cobble | Marble | Plank => 1.5,
            Hex => 1.0,
            _ => 0.0,
        }
    }
    pub fn transparent(self) -> bool {
        matches!(self, Mat::Water | Mat::Abyss)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Biome {
    Coast = 0,
    Hub = 1,
    Wind = 2,
    Frost = 3,
    Earth = 4,
    Fire = 5,
    End = 6,
}
impl Biome {
    pub fn from_u8(v: u8) -> Biome {
        match v {
            1 => Biome::Hub,
            2 => Biome::Wind,
            3 => Biome::Frost,
            4 => Biome::Earth,
            5 => Biome::Fire,
            6 => Biome::End,
            _ => Biome::Coast,
        }
    }
}

pub struct BiomePal {
    pub grass: Vec<Rgba>,
    pub flowers: Vec<Rgba>,
    pub path: Vec<Rgba>,
    pub sand: Vec<Rgba>,
    pub stone: Vec<Rgba>,
    pub cliff: Vec<Rgba>,
    pub moss: Vec<Rgba>,
    pub vine: Rgba,
    pub crack_glow: Option<Rgba>,
}

/// Palette je Gebiet, einmal angelegt (wird beim Backen je Pixel gebraucht).
pub fn biome_pal(b: Biome) -> &'static BiomePal {
    static PALS: std::sync::OnceLock<Vec<BiomePal>> = std::sync::OnceLock::new();
    &PALS.get_or_init(|| (0..7).map(|i| make_biome_pal(Biome::from_u8(i))).collect())[b as usize]
}

fn make_biome_pal(b: Biome) -> BiomePal {
    match b {
        // Galgenstrand: dürres, fahles Gras, schlammige Wege, grauer Sand, kalter Stein
        Biome::Coast => BiomePal {
            grass: pal(&[0x1C2016, 0x2A301E, 0x3A4228, 0x4C5432, 0x5E663C, 0x747A4A]),
            flowers: pal(&[0x8A8676, 0x6A5A4A, 0x7A3434]),
            path: pal(&[0x221C16, 0x30281E, 0x403528, 0x524434, 0x645442, 0x786852]),
            sand: pal(&[0x3E3A34, 0x504B42, 0x635D52, 0x767064, 0x8A8476, 0x9E988A]),
            stone: pal(&[0x26282C, 0x36383E, 0x4A4C52, 0x5E6066, 0x76787C, 0x8E9094]),
            cliff: pal(&[0x16181C, 0x22252A, 0x30343A, 0x40454C, 0x525860, 0x686E76]),
            moss: pal(&[0x161C12, 0x202A1A, 0x2C3822, 0x3A462A]),
            vine: hex(0x26301E),
            crack_glow: None,
        },
        // Glutwacht: verbrannte Wiese, Asche, dunkler Basalt mit Glut in den Fugen
        Biome::Hub => BiomePal {
            grass: pal(&[0x1A1E18, 0x262A20, 0x34382A, 0x444632, 0x56563C, 0x6A6848]),
            flowers: pal(&[0xE8642A, 0xF4A04A, 0xC23A2E]),
            path: pal(&[0x2A2628, 0x3A3436, 0x4C4446, 0x5E5658, 0x726A6A, 0x88807E]),
            sand: pal(&[0x2E2A2C, 0x403A3C, 0x524C4C, 0x665E5E, 0x7A7270, 0x908884]),
            stone: pal(&[0x1E1A20, 0x2C2830, 0x3C3642, 0x4E4854, 0x625A66, 0x78707A]),
            cliff: pal(&[0x100E12, 0x1C181E, 0x2A242C, 0x3A323C, 0x4C424E, 0x625664]),
            moss: pal(&[0x22261C, 0x2E3224, 0x3C402C, 0x4C4E34]),
            vine: hex(0x2A2E22),
            crack_glow: Some(hex(0xD8542A)),
        },
        Biome::Wind => BiomePal {
            grass: pal(&[0x1A3028, 0x24463A, 0x345E44, 0x4A7A4E, 0x66965E, 0x88B072]),
            flowers: pal(&[0xE8E4D8, 0xC8D070]),
            path: pal(&[0x4A4036, 0x625446, 0x7C6C5A, 0x968670, 0xAEA088, 0xC6B8A2]),
            sand: pal(&[0x5E584A, 0x7A7262, 0x968C78, 0xAEA490, 0xC4BAA6, 0xD8D0BE]),
            stone: pal(&[0x30363C, 0x464E54, 0x5E686E, 0x7A8288, 0x989EA2, 0xB6BABA]),
            cliff: pal(&[0x161A20, 0x242A32, 0x343C46, 0x48525C, 0x606C76, 0x7E8A92]),
            moss: pal(&[0x1A2E24, 0x26422E, 0x34583A, 0x467046]),
            vine: hex(0x2A5238),
            crack_glow: None,
        },
        Biome::Frost => BiomePal {
            grass: pal(&[0x4E6672, 0x6A8490, 0x8AA4AE, 0xAAC2CA, 0xCCDDE2, 0xEEF6F8]),
            flowers: pal(&[0xFFFFFF, 0xB8E8F8]),
            path: pal(&[0x3E4E5C, 0x546674, 0x6C7E8C, 0x8698A4, 0xA2B2BC, 0xC0CED6]),
            sand: pal(&[0x5E6E78, 0x788894, 0x94A2AC, 0xAEBAC2, 0xC8D2D8, 0xE0E8EC]),
            stone: pal(&[0x34424E, 0x4A5A66, 0x627480, 0x7C8E98, 0x98A8B0, 0xB6C4CA]),
            cliff: pal(&[0x141E2A, 0x22303E, 0x344658, 0x4A6074, 0x647C90, 0x8299AA]),
            moss: pal(&[0x3A5060, 0x4E6676, 0x667E8E, 0x8098A6]),
            vine: hex(0x7A9098),
            crack_glow: None,
        },
        Biome::Earth => BiomePal {
            grass: pal(&[0x0E2418, 0x163420, 0x204A2A, 0x2E6232, 0x427A3C, 0x5C944A]),
            flowers: pal(&[0xE05A4A, 0xE8C84A, 0xB8E05A]),
            path: pal(&[0x2E261C, 0x40362A, 0x54483A, 0x6A5C4A, 0x80725C, 0x988A72]),
            sand: pal(&[0x3E3A2C, 0x524C3A, 0x68604A, 0x7E765C, 0x948C70, 0xAAA286]),
            stone: pal(&[0x262C28, 0x363E38, 0x4A544C, 0x606A60, 0x788276, 0x929C8E]),
            cliff: pal(&[0x121814, 0x1E261E, 0x2C362C, 0x3C4A3A, 0x506048, 0x687A5C]),
            moss: pal(&[0x0E2214, 0x18321C, 0x244628, 0x325C34]),
            vine: hex(0x1C3E24),
            crack_glow: None,
        },
        Biome::Fire => BiomePal {
            // verbrannte Erde unter Asche: warmes Graubraun statt Rot – das Rot kommt aus Glut, Licht und Moos
            grass: pal(&[0x241A1E, 0x342628, 0x483634, 0x5E4642, 0x765A52, 0x907266]),
            flowers: pal(&[0xF05A4A, 0xF4A060]),
            path: pal(&[0x4E4242, 0x6A5A58, 0x86746E, 0xA08C84, 0xB8A49A, 0xCCBAAE]),
            sand: pal(&[0x54464A, 0x6E5E5E, 0x887674, 0xA28E8A, 0xBAA6A0, 0xCEBCB4]),
            stone: pal(&[0x28242A, 0x3A363E, 0x504A54, 0x68626A, 0x827C84, 0x9C969C]),
            cliff: pal(&[0x141016, 0x221C24, 0x322A34, 0x443A46, 0x5A4E5C, 0x726674]),
            moss: pal(&[0x3A2028, 0x502A32, 0x66363C, 0x804646]),
            vine: hex(0x542A32),
            crack_glow: Some(hex(0xD8442E)),
        },
        Biome::End => BiomePal {
            grass: pal(&[0x160C12, 0x22141C, 0x341E2A, 0x48283A, 0x5E344A, 0x76425C]),
            flowers: pal(&[0xC2502E, 0x5FF2C8]),
            path: pal(&[0x221A20, 0x32282E, 0x44383E, 0x584A50, 0x6E5E64, 0x84747A]),
            sand: pal(&[0x261E22, 0x382C32, 0x4A3C42, 0x5E4E54, 0x726268, 0x88767C]),
            stone: pal(&[0x1A141A, 0x2A222A, 0x3C323C, 0x50444E, 0x665862, 0x7E6E78]),
            cliff: pal(&[0x0C080C, 0x181018, 0x261A26, 0x362636, 0x4A344A, 0x60445E]),
            moss: pal(&[0x2A1420, 0x3A1C2C, 0x4C2638, 0x603246]),
            vine: hex(0x2A1A22),
            crack_glow: Some(hex(0xE85A2E)),
        },
    }
}

/// Eine kachelbare Materialtextur.
pub struct MatTex {
    pub c: Canvas,
}

/// Stufenlose Palette: zwischen benachbarten Tönen gemischt (fotorealistischer als harte Stufen).
fn pickf(p: &[Rgba], v: f32) -> Rgba {
    let f = v.clamp(0.0, 1.0) * (p.len() as f32 - 1.0);
    let i = (f.floor() as usize).min(p.len() - 1);
    let j = (i + 1).min(p.len() - 1);
    let t = f - i as f32;
    let a = p[i];
    let b = p[j];
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [l(a[0], b[0]), l(a[1], b[1]), l(a[2], b[2]), a[3].max(b[3])]
}

/// Feine Körnung und Farbrauschen über der ganzen Textur (Fotolook statt glatter Flächen).
fn grain(c: &mut Canvas, seed: u32) {
    let nz = Noise::new(seed ^ 0x5A5A);
    for y in 0..c.h {
        for x in 0..c.w {
            let i = c.idx(x, y);
            let p = c.col[i];
            if p[3] == 0 {
                continue;
            }
            let fine = nz.fbmp(x as f32 / 8.0, y as f32 / 8.0, 2, 32) * 0.07;
            let g = (h01(x, y, seed as i32) - 0.5) * 0.07;
            let k = 1.0 + fine + g;
            let warm = (h01(x, y, seed as i32 + 9) - 0.5) * 6.0;
            let f = |v: u8, d: f32| (v as f32 * k + d).clamp(0.0, 255.0) as u8;
            c.col[i] = [f(p[0], warm), f(p[1], 0.0), f(p[2], -warm), p[3]];
        }
    }
}

fn wrap(v: i32) -> i32 {
    v.rem_euclid(TEX)
}

/// Grundfeld aus periodischem Rauschen in einer Palette.
fn field(c: &mut Canvas, p: &[Rgba], nz: &Noise, freq: i32, amt: f32, base: f32, dith: f32) {
    let f = freq as f32 / TEX as f32;
    for y in 0..TEX {
        for x in 0..TEX {
            let n = nz.fbmp(x as f32 * f, y as f32 * f, 4, freq);
            let v = base + n * amt + (bayer(x, y) - 0.5) * dith;
            let col = pickf(p, v);
            c.put(x, y, col, 0.0);
        }
    }
}

fn wset(c: &mut Canvas, x: i32, y: i32, col: Rgba) {
    c.set(wrap(x), wrap(y), col)
}
fn wput(c: &mut Canvas, x: i32, y: i32, col: Rgba, r: f32) {
    c.put(wrap(x), wrap(y), col, r)
}

/// Feines Bodenrelief (Buckel, Mulden, Körnung): ins Relief schreiben und als Licht von oben links
/// samt dunkleren Mulden einbacken – natürliche Böden wirken dadurch körperhaft statt flach.
fn soil(c: &mut Canvas, seed: u32, amp: f32, lightk: f32) {
    let nz = Noise::new(seed ^ 0xA11);
    let n = (TEX * TEX) as usize;
    let at = |x: i32, y: i32| (y.rem_euclid(TEX) * TEX + x.rem_euclid(TEX)) as usize;
    let mut hh = vec![0.0f32; n];
    for y in 0..TEX {
        for x in 0..TEX {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            hh[at(x, y)] = pf(&nz, fx, fy, 6, 3) * 0.9 + pf(&nz, fx + 31.0, fy, 24, 2) * 0.35 + pf(&nz, fx, fy + 17.0, 80, 2) * 0.2;
        }
    }
    for y in 0..TEX {
        for x in 0..TEX {
            let i = at(x, y);
            let dx = (hh[at(x + 1, y)] - hh[at(x - 1, y)]) * 0.5;
            let dy = (hh[at(x, y + 1)] - hh[at(x, y - 1)]) * 0.5;
            let lit = (0.55 * dx + 0.62 * dy) * 4.0;
            c.col[i] = shade(c.col[i], (1.0 + lit * lightk + hh[i] * 0.07).clamp(0.6, 1.4));
            c.rel[i] += hh[i] * amp;
        }
    }
}

/// Verstreute Steinchen (gerundet, Licht oben links, etwas Glanz) mit Schlagschatten nach unten rechts.
fn pebbles(c: &mut Canvas, seed: u32, cnt: i32, st: &[Rgba], rmin: f32, rmax: f32) {
    let mut r = Rng::new(seed as u64 ^ 0x9E37);
    for _ in 0..cnt {
        let (x, y) = (r.int(0, TEX - 1), r.int(0, TEX - 1));
        let rx = r.range(rmin, rmax);
        let ry = rx * r.range(0.6, 0.9);
        let tone = r.range(-0.15, 0.15);
        let ir = rx.ceil() as i32 + 1;
        for yy in -ir..=ir + 1 {
            for xx in -ir..=ir + 1 {
                let dx = (xx as f32 - 1.0) / (rx + 0.4);
                let dy = (yy as f32 - 1.0) / (ry + 0.4);
                if dx * dx + dy * dy <= 1.0 {
                    c.mul(wrap(x + xx), wrap(y + yy), 0.74);
                }
            }
        }
        for yy in -ir..=ir {
            for xx in -ir..=ir {
                let dx = xx as f32 / rx;
                let dy = yy as f32 / ry;
                let d2 = dx * dx + dy * dy;
                if d2 > 1.0 {
                    continue;
                }
                let nzv = (1.0 - d2).sqrt();
                let l = (-dx * 0.55 - dy * 0.62) * 0.7 + nzv * 0.25 + tone;
                wput(c, x + xx, y + yy, pickf(st, 0.42 + l * 0.6), 0.4 + nzv * rx * 0.7);
                c.spec(wrap(x + xx), wrap(y + yy), 70);
            }
        }
    }
}

/// Trockenrisse: Netz aus verzerrten Zellkanten, nur wo eine weiche Maske es zulässt; die
/// Schollenränder heben sich leicht, einzelne Risse glühen (Feuergebiet).
fn cracks(c: &mut Canvas, seed: u32, cells: i32, cover: f32, col: Rgba, glow: Option<Rgba>) {
    let nw = Noise::new(seed ^ 0xC4A);
    let nm = Noise::new(seed ^ 0xC5B);
    let sc = cells as f32 / TEX as f32;
    for y in 0..TEX {
        for x in 0..TEX {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let wx = fx + pf(&nw, fx, fy, 8, 3) * 5.0;
            let wy = fy + pf(&nw, fx + 77.0, fy, 8, 3) * 5.0;
            let (d1, d2, id) = worley(wx * sc, wy * sc, cells, seed as i32);
            let e = (d2 - d1) * 0.5 / sc;
            let m = pf(&nm, fx, fy, 4, 3) * 0.5 + 0.5 - (1.0 - cover);
            if m <= 0.0 {
                continue;
            }
            let w = (m * 2.5).min(1.0) * 0.9;
            let i = (y * TEX + x) as usize;
            if e < w {
                c.col[i] = mix(col, c.col[i], 0.15);
                c.rel[i] -= 0.9;
                if let Some(g) = glow {
                    if id % 6 == 0 {
                        c.col[i] = mix(g, col, 0.3);
                        c.glow(x, y, g, 0.5);
                    }
                }
            } else if e < w + 1.2 {
                c.col[i] = shade(c.col[i], 1.08);
                c.rel[i] += 0.4;
            }
        }
    }
}

fn tex_grass(bp: &BiomePal, seed: u32, flowers: f32) -> Canvas {
    // ruhige Fläche mit großen weichen Flecken, wenige Büschel, Blumen in Grüppchen
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    let g = &bp.grass;
    for y in 0..TEX {
        for x in 0..TEX {
            let n = nz.fbmp(x as f32 / 64.0, y as f32 / 64.0, 3, 4);
            let n2 = nz.fbmp(x as f32 / 16.0 + 9.0, y as f32 / 16.0, 2, 16) * 0.25;
            let v = n * 1.25 + n2;
            // 3 Stufen mit Bayer-Übergang
            let d = (bayer(x, y) - 0.5) * 0.22;
            c.put(x, y, pickf(&g[1..=3], ((v + d * 0.4) * 0.8 + 0.5).clamp(0.0, 1.0)), n2 * 2.0);
        }
    }
    soil(&mut c, seed, 0.8, 0.12);
    let mut r = Rng::new(seed as u64);
    // dichter Rasen: kurze Halme, Spitze heller, Fuß dunkler
    for _ in 0..TEX * TEX / 14 {
        let (x, y) = (r.int(0, TEX - 1), r.int(0, TEX - 1));
        let base = c.get(x, y);
        // Halm aus zwei gleichen Pixeln (übersteht die Pixelstil-Glättung), dunkler Fuß zu zweit
        let tone = if r.chance(0.62) { 1.16 } else { 0.86 };
        let lean = if r.chance(0.3) { r.int(-1, 1) } else { 0 };
        wput(&mut c, x, y + 1, shade(base, 0.8), 0.1);
        wput(&mut c, x + 1, y + 1, shade(base, 0.8), 0.1);
        wput(&mut c, x, y, shade(base, tone), 0.7);
        wput(&mut c, x + lean, y - 1, shade(base, tone), 1.1);
    }
    // Grasbüschel: kleine Fächer aus 3-5 Halmen
    for _ in 0..420 {
        let cx = r.int(0, TEX - 1);
        let cy = r.int(0, TEX - 1);
        let n = r.int(3, 5);
        let base = c.get(wrap(cx), wrap(cy));
        let k = g.iter().position(|q| *q == base).unwrap_or(2).clamp(1, 4);
        for i in 0..n {
            let dx = i - n / 2;
            let ht = 4 - dx.abs().min(2) + r.int(0, 1);
            for j in 0..ht {
                let xx = cx + dx + if j > 1 { dx.signum() } else { 0 };
                let col = if j == ht - 1 { g[(k + 2).min(5)] } else { g[(k + 1).min(5)] };
                wput(&mut c, xx, cy - j, col, 1.0 + j as f32 * 0.5);
            }
        }
        // dunkle Fußlinie
        for i in -n / 2..=n / 2 {
            wput(&mut c, cx + i, cy + 1, g[(k - 1).max(0)], 0.0);
        }
    }
    // einzelne helle Halme
    for _ in 0..280 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        let base = c.get(wrap(x), wrap(y));
        let k = g.iter().position(|q| *q == base).unwrap_or(2);
        wput(&mut c, x, y, g[(k + 1).min(5)], 0.8);
        wput(&mut c, x, y - 1, g[(k + 1).min(5)], 1.2);
    }
    // Blumen in Grüppchen (weiße Sternchen wie in den Beispielen)
    let groups = (flowers * 20.0) as i32;
    for gi in 0..groups {
        let gx = r.int(0, TEX - 1);
        let gy = r.int(0, TEX - 1);
        let fc = bp.flowers[(gi as usize) % bp.flowers.len()];
        let cnt = r.int(4, 9);
        for _ in 0..cnt {
            let x = gx + r.int(-9, 9);
            let y = gy + r.int(-6, 6);
            let sh = g[1];
            wput(&mut c, x, y + 1, sh, 0.5);
            wput(&mut c, x - 1, y + 1, sh, 0.5);
            wput(&mut c, x, y, fc, 2.0);
            wput(&mut c, x - 1, y, shade(fc, 0.88), 1.6);
            wput(&mut c, x + 1, y, shade(fc, 0.94), 1.6);
            wput(&mut c, x, y - 1, fc, 1.6);
            if r.chance(0.4) {
                wput(&mut c, x, y, hex(0xF2C84A), 2.2);
            }
        }
    }
    c
}

fn tex_path(bp: &BiomePal, seed: u32, p: &[Rgba], pebbles: i32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    field(&mut c, &p[1..5], &nz, 4, 0.7, 0.5, 0.2);
    let mut r = Rng::new(seed as u64 + 3);
    // feine Körnung
    for _ in 0..500 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        let col = if r.chance(0.5) { p[1] } else { p[4] };
        wset(&mut c, x, y, col);
    }
    // Kiesel
    for _ in 0..pebbles {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        let rr = r.range(1.0, 2.6);
        let st = &bp.stone;
        for yy in -3..=3 {
            for xx in -3..=3 {
                let dx = (xx as f32 + 0.5) / rr;
                let dy = (yy as f32 + 0.5) / (rr * 0.8);
                let d2 = dx * dx + dy * dy;
                if d2 > 1.0 {
                    continue;
                }
                let l = -dx * 0.6 - dy * 0.8 + 0.3;
                let col = if l > 0.5 { st[4] } else if l > 0.0 { st[3] } else { st[2] };
                wput(&mut c, x + xx, y + yy, col, 1.4 * (1.0 - d2).sqrt());
            }
        }
        wset(&mut c, x + 1, y + (rr * 0.8) as i32 + 1, p[0]);
        wset(&mut c, x, y + (rr * 0.8) as i32 + 1, p[0]);
    }
    soil(&mut c, seed, 1.3, 0.28);
    self::pebbles(&mut c, seed, pebbles * 3, &bp.stone[1..], 0.7, 1.8);
    cracks(&mut c, seed, 10, 0.25, p[0], None);
    // Risse
    for _ in 0..4 {
        let mut x = r.range(0.0, TEX as f32);
        let mut y = r.range(0.0, TEX as f32);
        let mut a: f32 = r.range(0.0, 6.28);
        for _ in 0..r.int(6, 16) {
            wset(&mut c, x as i32, y as i32, p[0]);
            a += r.range(-0.6, 0.6);
            x += a.cos();
            y += a.sin();
        }
    }
    c
}

fn tex_sand(bp: &BiomePal, seed: u32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    let s = &bp.sand;
    field(&mut c, &s[1..5], &nz, 4, 0.6, 0.55, 0.2);
    // Windrippel: flache Luv-, steile Leeseite, verzerrt und stellenweise verweht
    let nz2 = Noise::new(seed + 1);
    let n = (TEX * TEX) as usize;
    let at = |x: i32, y: i32| (y.rem_euclid(TEX) * TEX + x.rem_euclid(TEX)) as usize;
    let mut hh = vec![0.0f32; n];
    let k = std::f32::consts::TAU * 18.0 / TEX as f32;
    for y in 0..TEX {
        for x in 0..TEX {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let w = pf(&nz2, fx, fy, 4, 2) * 12.0 + pf(&nz2, fx + 50.0, fy, 16, 2) * 2.5;
            let ph = ((fy + w) * k / std::f32::consts::TAU).rem_euclid(1.0);
            let saw = if ph < 0.72 { ph / 0.72 } else { (1.0 - ph) / 0.28 };
            let amp = (pf(&nz2, fx + 9.0, fy + 3.0, 3, 2) * 0.9 + 0.55).clamp(0.0, 1.0);
            hh[at(x, y)] = saw * amp;
        }
    }
    for y in 0..TEX {
        for x in 0..TEX {
            let i = at(x, y);
            let dx = (hh[at(x + 1, y)] - hh[at(x - 1, y)]) * 0.5;
            let dy = (hh[at(x, y + 1)] - hh[at(x, y - 1)]) * 0.5;
            let lit = (0.55 * dx + 0.62 * dy) * 2.2;
            c.col[i] = shade(c.col[i], (1.0 + lit * 0.35).clamp(0.75, 1.25));
            c.rel[i] += hh[i] * 1.1;
        }
    }
    soil(&mut c, seed, 0.5, 0.12);
    let mut r = Rng::new(seed as u64);
    for _ in 0..300 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        wset(&mut c, x, y, if r.chance(0.5) { s[5] } else { s[2] });
    }
    // Muscheln
    for _ in 0..5 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        wput(&mut c, x, y, hex(0xF4E4E0), 1.0);
        wput(&mut c, x + 1, y, hex(0xE0B8B0), 1.0);
        wput(&mut c, x, y + 1, s[1], 0.0);
    }
    c
}

/// Kachelndes Rauschen mit `per` Wellen je Textur (−1..1).
fn pn(nz: &Noise, x: f32, y: f32, per: i32) -> f32 {
    let k = per as f32 / TEX as f32;
    nz.n2p(x * k, y * k, per, per)
}
/// Kachelndes fBm mit `per` Grundwellen je Textur (−1..1).
fn pf(nz: &Noise, x: f32, y: f32, per: i32, oct: u32) -> f32 {
    let k = per as f32 / TEX as f32;
    nz.fbmp(x * k, y * k, oct, per)
}

/// Einstellungen für `pave` (gemeinsamer Generator für Pflaster, Fels, Sechseck- und Marmorplatten).
struct Pave<'a> {
    /// Steintöne dunkel → hell
    p: &'a [Rgba],
    joint: Rgba,
    dirt: Rgba,
    /// Fugenbreite, Kantenrundung, Kantenverzerrung in px
    jw: f32,
    bevel: f32,
    warp: f32,
    /// Wölbung zur Steinmitte, Feinrauheit, Rissanteil, Abplatzer, Helligkeitsstreuung je Stein
    dome: f32,
    rough: f32,
    crack: f32,
    chip: f32,
    var: f32,
    /// dunkle Adern (Marmor)
    veins: f32,
    moss: Option<[Rgba; 3]>,
    glow: Option<Rgba>,
    spec: u8,
    seed: u32,
}

/// Steinboden aus einem Zellmuster `cell(x, y) → (Abstand zur Fuge px, Abstand zur Mitte 0..1, Kennung)`:
/// erst ein Höhenfeld (gerundete Kanten, Wölbung, Körnung, Abplatzer, Risse), daraus Licht von oben
/// links, Umgebungsverdeckung in Fugen und Rissen; je Stein eigener Ton und Farbstich, Schmutz und
/// Moos sammeln sich in den Fugen und kriechen an die Kanten.
fn pave(o: &Pave, cell: &dyn Fn(f32, f32) -> (f32, f32, u32)) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let n = (TEX * TEX) as usize;
    let s = o.seed;
    let (nw, nw2, nf, nj, nd, nc, nr, nm) = (
        Noise::new(s ^ 0x1F3),
        Noise::new(s ^ 0x2E7),
        Noise::new(s ^ 0x3D1),
        Noise::new(s ^ 0x4C9),
        Noise::new(s ^ 0x5B5),
        Noise::new(s ^ 0x6A3),
        Noise::new(s ^ 0x795),
        Noise::new(s ^ 0x883),
    );
    let mut hh = vec![0.0f32; n];
    let mut tt = vec![0.0f32; n];
    let mut ids = vec![0u32; n];
    let mut kind = vec![0u8; n]; // 0 Fuge, 1 Stein, 2 Riss, 3 Abplatzer
    for y in 0..TEX {
        for x in 0..TEX {
            let i = (y * TEX + x) as usize;
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let wx = fx + pf(&nw, fx, fy, 6, 3) * o.warp;
            let wy = fy + pf(&nw2, fx, fy, 6, 3) * o.warp;
            let (e, r, id) = cell(wx, wy);
            ids[i] = id;
            let jw = o.jw * (0.5 + (pf(&nj, fx, fy, 16, 2) * 0.5 + 0.5) * 1.0);
            if e < jw {
                hh[i] = -0.7 - (1.0 - e / jw.max(0.01)) * 0.3;
                continue;
            }
            let t = ((e - jw) / o.bevel).min(1.0);
            tt[i] = t;
            let prof = 1.0 - (1.0 - t) * (1.0 - t);
            let dome = (1.0 - r * r).max(0.0) * o.dome;
            let fine = pf(&nf, fx, fy, 64, 3) * o.rough;
            let mut h = prof * (0.75 + dome) + fine;
            let mut k = 1u8;
            if t < 0.9 && pn(&nc, fx, fy, 40) > 0.62 - o.chip * 0.3 {
                h -= 0.35;
                k = 3;
            }
            if o.crack > 0.0 && (id >> 3) % 100 < (o.crack * 100.0) as u32 {
                let cr = pn(&nr, wx + (id % 97) as f32 * 7.0, wy, 12).abs();
                if cr < 0.028 && t > 0.3 {
                    h -= 0.65;
                    k = 2;
                }
            }
            hh[i] = h;
            kind[i] = k;
        }
    }
    // weiches Höhenfeld (Kasten 7×7, mit Umlauf) für die Umgebungsverdeckung
    let at = |x: i32, y: i32| (y.rem_euclid(TEX) * TEX + x.rem_euclid(TEX)) as usize;
    let mut tmp = vec![0.0f32; n];
    let mut blur = vec![0.0f32; n];
    for y in 0..TEX {
        for x in 0..TEX {
            tmp[at(x, y)] = (-3..=3).map(|d| hh[at(x + d, y)]).sum::<f32>() / 7.0;
        }
    }
    for y in 0..TEX {
        for x in 0..TEX {
            blur[at(x, y)] = (-3..=3).map(|d| tmp[at(x, y + d)]).sum::<f32>() / 7.0;
        }
    }
    let warm = hex(0xA4805C);
    let cool = hex(0x6C7C98);
    for y in 0..TEX {
        for x in 0..TEX {
            let i = at(x, y);
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let h = hh[i];
            let dx = (hh[at(x + 1, y)] - hh[at(x - 1, y)]) * 0.5;
            let dy = (hh[at(x, y + 1)] - hh[at(x, y - 1)]) * 0.5;
            let lit = (0.55 * dx + 0.62 * dy) * 1.25;
            let ao = (blur[i] - h).max(0.0);
            let dirt = pf(&nd, fx, fy, 4, 3) * 0.5 + 0.5;
            let mossy = o.moss.is_some() && pf(&nm, fx, fy, 6, 3) > 0.05;
            let id = ids[i];
            let grit = h01(x, y, s as i32 ^ 77);
            if kind[i] == 0 {
                // Fuge: dunkel, Schmutz, Kies, Moos; Glut in manchen Fugen
                let mut col = mix(o.joint, o.dirt, (dirt * 0.7 + grit * 0.2).min(1.0));
                if grit > 0.9 {
                    col = pickf(o.p, 0.25 + grit * 0.2);
                }
                if let (true, Some(m)) = (mossy, o.moss) {
                    col = if grit > 0.6 { m[2] } else if grit > 0.25 { m[1] } else { m[0] };
                }
                c.put(x, y, col, h * 2.2);
                c.spec(x, y, 18);
                if let Some(g) = o.glow {
                    if (id ^ (ids[at(x + 2, y)] >> 1)) % 11 == 0 {
                        c.set(x, y, mix(g, o.joint, 0.15 + grit * 0.3));
                        c.glow(x, y, g, 0.5 + grit * 0.25);
                    }
                }
                continue;
            }
            let t = tt[i];
            let sv = ((id >> 7) % 1000) as f32 / 1000.0 - 0.5;
            let mut v = 0.55 + sv * o.var * 2.0 + lit * 0.55 - ao * 0.55 + pf(&nf, fx, fy, 64, 2) * 0.12 + (grit - 0.5) * 0.1;
            if o.veins > 0.0 {
                let vn = 1.0 - pn(&nr, fx + (id % 53) as f32 * 11.0, fy * 0.7 + fx * 0.3, 10).abs();
                if vn > 1.0 - o.veins * 0.03 {
                    v -= 0.12;
                }
            }
            if kind[i] == 3 {
                v += 0.06; // frische Bruchfläche heller
            }
            if kind[i] == 2 {
                v -= 0.25;
            }
            let mut col = pickf(o.p, v);
            // Farbstich je Stein (warm/kühl) und Schmutz an den Kanten
            let tint = ((id >> 17) % 100) as f32 / 100.0;
            col = if tint < 0.5 { mix(col, warm, (0.5 - tint) * 0.22) } else { mix(col, cool, (tint - 0.5) * 0.18) };
            col = mix(col, o.dirt, ((1.0 - t) * 0.45 + ao * 0.4) * dirt * 0.8);
            if let (true, Some(m)) = (mossy, o.moss) {
                let creep = (1.0 - t) * 0.9 + pf(&nm, fx, fy, 24, 2) * 0.6;
                if creep > 0.55 + grit * 0.25 {
                    col = mix(col, m[if grit > 0.5 { 1 } else { 0 }], 0.75);
                }
            }
            c.put(x, y, col, h * 2.2);
            let sp = o.spec as f32 * (0.5 + t * 0.6 + lit.max(0.0));
            c.spec(x, y, sp.min(255.0) as u8);
        }
    }
    c
}

/// Worley-Zellen (kachelnd): Fugenabstand in px, Mittenabstand 0..1.
fn cell_worley(cells: i32, seed: i32) -> impl Fn(f32, f32) -> (f32, f32, u32) {
    let sc = cells as f32 / TEX as f32;
    move |x: f32, y: f32| {
        let (d1, d2, id) = worley(x * sc, y * sc, cells, seed);
        let ec = (d2 - d1) * 0.5;
        (ec / sc, d1 / (d1 + ec).max(1e-4), id)
    }
}

/// Pflaster: gerundete, unregelmäßig behauene Steine, in manchen Gebieten Moos in den Fugen.
fn tex_cobble(bp: &BiomePal, seed: u32, p: &[Rgba], cells: i32, moss: bool) -> Canvas {
    let o = Pave {
        p: &p[1..],
        joint: shade(p[0], 0.7),
        dirt: mix(bp.path[1], p[0], 0.4),
        jw: 1.0,
        bevel: 3.2,
        warp: 2.4,
        dome: 0.55,
        rough: 0.16,
        crack: 0.12,
        chip: 0.3,
        var: 0.11,
        veins: 0.0,
        moss: if moss { Some([bp.moss[0], bp.moss[1], bp.moss[2.min(bp.moss.len() - 1)]]) } else { None },
        glow: None,
        spec: 40,
        seed,
    };
    pave(&o, &cell_worley(cells, seed as i32))
}

/// Marmor-/Steinplatten im Verband, abgetreten, mit Adern, Rissen und Kantenabplatzern.
fn tex_marble(bp: &BiomePal, seed: u32) -> Canvas {
    let st = &bp.stone;
    let cell = move |x: f32, y: f32| {
        let row = (y / 32.0).floor() as i32;
        let off = if row.rem_euclid(2) == 1 { 16.0 } else { 0.0 };
        let col = ((x + off) / 32.0).floor() as i32;
        let lx = (x + off).rem_euclid(32.0);
        let ly = y.rem_euclid(32.0);
        let e = lx.min(32.0 - lx).min(ly).min(32.0 - ly);
        let r = ((lx - 16.0).abs().max((ly - 16.0).abs()) / 16.0).min(1.0);
        (e, r, hash(col.rem_euclid(8), row.rem_euclid(8), seed as i32))
    };
    let o = Pave {
        p: &st[1..],
        joint: shade(st[0], 0.75),
        dirt: mix(bp.path[1], st[0], 0.5),
        jw: 1.1,
        bevel: 2.5,
        warp: 0.8,
        dome: 0.12,
        rough: 0.1,
        crack: 0.3,
        chip: 0.45,
        var: 0.07,
        veins: 1.0,
        moss: None,
        glow: None,
        spec: 70,
        seed,
    };
    pave(&o, &cell)
}
fn tex_plank(seed: u32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let w = pal(&[0x2E1E12, 0x4A3220, 0x664630, 0x825C3E, 0x9C7450, 0xB48C64]);
    let mut r = Rng::new(seed as u64);
    let nz = Noise::new(seed);
    for row in 0..TEX / 8 {
        let y0 = row * 8;
        let tone = r.range(-0.08, 0.08);
        let seam = r.int(0, TEX - 1);
        for y in y0..y0 + 8 {
            for x in 0..TEX {
                let ly = y - y0;
                let grain = nz.n2(x as f32 * 0.05, y as f32 * 0.9 + row as f32 * 3.0) * 0.12;
                let mut v = 0.5 + tone + grain;
                if ly == 0 {
                    v += 0.25;
                }
                if ly == 6 {
                    v -= 0.2;
                }
                let col = if ly == 7 || (x - seam).rem_euclid(TEX) == 0 { w[0] } else { pickf(&w[1..], v) };
                c.put(x, y, col, if ly == 7 { -1.0 } else { 1.0 });
            }
        }
        // Nägel
        for k in 0..2 {
            let nx = (seam + 3 + k * 64).rem_euclid(TEX);
            wput(&mut c, nx, y0 + 2, hex(0xA8ACB0), 1.4);
            wput(&mut c, nx, y0 + 5, hex(0x6A6E72), 1.2);
        }
    }
    c
}

/// Sechseck-Basalt: staubig, dunkle Fugen, einzelne glühende Adern.
/// Sechseckplatten (Basalt), versetzte Reihen; Glut in manchen Fugen, wo das Gebiet glüht.
fn tex_hex(bp: &BiomePal, seed: u32) -> Canvas {
    let w = 16.0f32;
    let h = TEX as f32 / 18.0;
    let cell = move |x: f32, y: f32| {
        let mut best = (99.0f32, 99.0f32, 0i32, 0i32);
        let ry = (y / h).floor() as i32;
        for j in ry - 1..=ry + 1 {
            let ox = if j.rem_euclid(2) == 1 { w * 0.5 } else { 0.0 };
            let rx = ((x - ox) / w).floor() as i32;
            for i in rx - 1..=rx + 1 {
                let d = ((x - (i as f32 * w + ox)).powi(2) + (y - j as f32 * h).powi(2)).sqrt();
                if d < best.0 {
                    best = (d, best.0, i, j);
                } else if d < best.1 {
                    best.1 = d;
                }
            }
        }
        let e = (best.1 - best.0) * 0.5;
        (e, (best.0 / (best.0 + e).max(1e-4)).min(1.0), hash(best.2.rem_euclid(16), best.3.rem_euclid(18), seed as i32))
    };
    let p = &bp.path;
    let o = Pave {
        p: &p[1..],
        joint: shade(p[0], 0.65),
        dirt: mix(p[0], p[2], 0.5),
        jw: 0.9,
        bevel: 2.2,
        warp: 1.3,
        dome: 0.25,
        rough: 0.14,
        crack: 0.28,
        chip: 0.4,
        var: 0.09,
        veins: 0.0,
        moss: None,
        glow: bp.crack_glow,
        spec: 30,
        seed,
    };
    pave(&o, &cell)
}

fn tex_ash(bp: &BiomePal, seed: u32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    let p = &bp.path;
    field(&mut c, &p[0..5], &nz, 4, 1.1, 0.45, 0.2);
    soil(&mut c, seed, 1.2, 0.3);
    cracks(&mut c, seed, 14, 0.6, shade(p[0], 0.7), bp.crack_glow);
    let obs = [shade(p[0], 0.6), p[0], p[1], p[3]];
    pebbles(&mut c, seed, 70, &obs, 0.7, 2.0);
    let mut r = Rng::new(seed as u64);
    for _ in 0..14 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        let g = bp.crack_glow.unwrap_or(hex(0xC2502E));
        wset(&mut c, x, y, g);
        c.glow(wrap(x), wrap(y), g, 0.45);
    }
    for _ in 0..300 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        wset(&mut c, x, y, if r.chance(0.6) { p[0] } else { p[4] });
    }
    c
}

fn tex_snow(bp: &BiomePal, seed: u32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    let g = &bp.grass;
    for y in 0..TEX {
        for x in 0..TEX {
            let n = nz.fbmp(x as f32 / 32.0, y as f32 / 32.0, 4, 4);
            let v = 0.68 + n * 0.5 + (bayer(x, y) - 0.5) * 0.12;
            c.put(x, y, pickf(&g[2..], v), n * 3.0);
            c.spec(x, y, 40);
        }
    }
    soil(&mut c, seed, 1.6, 0.22);
    pebbles(&mut c, seed, 18, &bp.stone[1..], 0.8, 1.8);
    let mut r = Rng::new(seed as u64);
    for _ in 0..90 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        wset(&mut c, x, y, hex(0xFFFFFF));
        c.spec(wrap(x), wrap(y), 255);
    }
    c
}

fn tex_ice(seed: u32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    let p = pal(&[0x3E6E88, 0x5A8EA8, 0x78AAC2, 0x98C6D8, 0xBCDDEA, 0xE2F4FA]);
    for y in 0..TEX {
        for x in 0..TEX {
            let n = nz.fbmp(x as f32 / 64.0, y as f32 / 64.0, 3, 4);
            let v = 0.55 + n * 0.5 + (bayer(x, y) - 0.5) * 0.1;
            c.put(x, y, pickf(&p, v), 0.0);
            c.spec(x, y, 200);
        }
    }
    let mut r = Rng::new(seed as u64);
    for _ in 0..7 {
        let mut x = r.range(0.0, TEX as f32);
        let mut y = r.range(0.0, TEX as f32);
        let mut a: f32 = r.range(0.0, 6.28);
        for _ in 0..r.int(20, 50) {
            wput(&mut c, x as i32, y as i32, p[0], -0.6);
            wset(&mut c, x as i32 + 1, y as i32, p[5]);
            a += r.range(-0.5, 0.5);
            x += a.cos();
            y += a.sin();
        }
    }
    soil(&mut c, seed, 0.4, 0.1);
    cracks(&mut c, seed, 7, 0.45, hex(0xE8F4FF), None);
    c
}

fn tex_mud(bp: &BiomePal, seed: u32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    let p = pal(&[0x141A12, 0x1E261A, 0x2A3422, 0x38442C, 0x4A5838, 0x5E6E46]);
    field(&mut c, &p, &nz, 4, 1.0, 0.45, 0.2);
    soil(&mut c, seed, 1.0, 0.3);
    pebbles(&mut c, seed, 40, &bp.stone[..4], 0.7, 1.6);
    let nz2 = Noise::new(seed + 9);
    for y in 0..TEX {
        for x in 0..TEX {
            let n = nz2.fbmp(x as f32 / 32.0, y as f32 / 32.0, 3, 4);
            if n > 0.28 {
                let col = if n > 0.32 { hex(0x162620) } else { hex(0x24382C) };
                c.put(x, y, col, -1.0);
                c.spec(x, y, 190);
            }
        }
    }
    let mut r = Rng::new(seed as u64);
    for _ in 0..60 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        wset(&mut c, x, y, bp.moss[2]);
        wset(&mut c, x + 1, y, bp.moss[1]);
    }
    c
}

/// Gewachsener Fels: große, flache, verzerrte Platten mit Rissen, Abbrüchen und rauer Körnung.
fn tex_rock(bp: &BiomePal, seed: u32) -> Canvas {
    let st = &bp.stone;
    let o = Pave {
        p: &st[1..],
        joint: shade(st[0], 0.6),
        dirt: mix(bp.path[0], st[0], 0.5),
        jw: 1.2,
        bevel: 6.0,
        warp: 9.0,
        dome: 0.35,
        rough: 0.4,
        crack: 0.35,
        chip: 0.55,
        var: 0.13,
        veins: 0.0,
        moss: if bp.moss.len() > 2 && bp.crack_glow.is_none() { Some([bp.moss[0], bp.moss[1], bp.moss[2]]) } else { None },
        glow: None,
        spec: 25,
        seed,
    };
    let mut c = pave(&o, &cell_worley(8, seed as i32));
    if let Some(g) = bp.crack_glow {
        let mut r = Rng::new(seed as u64);
        for _ in 0..5 {
            let mut x = r.range(0.0, TEX as f32);
            let mut y = r.range(0.0, TEX as f32);
            let mut a: f32 = r.range(0.0, 6.28);
            for _ in 0..r.int(10, 30) {
                let (xi, yi) = (wrap(x as i32), wrap(y as i32));
                c.put(xi, yi, g, -0.8);
                c.glow(xi, yi, g, 0.7);
                a += r.range(-0.7, 0.7);
                x += a.cos();
                y += a.sin();
            }
        }
    }
    c
}

fn tex_moss(bp: &BiomePal, seed: u32) -> Canvas {
    let mut c = Canvas::flat(TEX, TEX);
    let nz = Noise::new(seed);
    let m = &bp.moss;
    field(&mut c, m, &nz, 4, 1.0, 0.5, 0.25);
    soil(&mut c, seed, 1.8, 0.4);
    let mut r = Rng::new(seed as u64);
    // Laub
    let leaf = [hex(0x8A5A2E), hex(0x6E3E22), hex(0xA87A3A)];
    for _ in 0..150 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        let col = *r.pick(&leaf);
        wput(&mut c, x, y, col, 1.0);
        wput(&mut c, x + 1, y, shade(col, 0.8), 1.0);
    }
    for _ in 0..160 {
        let x = r.int(0, TEX - 1);
        let y = r.int(0, TEX - 1);
        wput(&mut c, x, y, m[3], 1.2);
        wput(&mut c, x, y + 1, m[0], 0.0);
    }
    c
}

/// Bodentexturen je Material und Gebiet, beim ersten Gebrauch erzeugt (Feld statt Hash-Tabelle:
/// wird je Pixel abgefragt).
pub struct Materials {
    cache: Vec<Option<Canvas>>,
    /// Pixelstil (wie PixelLab): Stufen und Pixelgruppen statt feinem Rauschen
    pub pixel: bool,
}
impl Default for Materials {
    fn default() -> Self {
        Self::new()
    }
}
impl Materials {
    pub fn new() -> Self {
        Materials { cache: (0..16 * 7).map(|_| None).collect(), pixel: true }
    }
    pub fn get(&mut self, m: Mat, b: Biome) -> &Canvas {
        let pixel = self.pixel;
        self.cache[m as usize * 7 + b as usize].get_or_insert_with(|| {
            let bp = biome_pal(b);
            let s = 100 + m as u32 * 17 + b as u32 * 131;
            let mut c = match m {
                Mat::Grass => tex_grass(&bp, s, if b == Biome::Hub { 0.5 } else { 0.25 }),
                Mat::Meadow => tex_grass(&bp, s, 1.6),
                Mat::Dirt => tex_path(&bp, s, &bp.path, 26),
                Mat::Sand => tex_sand(&bp, s),
                Mat::Cobble => tex_cobble(&bp, s, &bp.stone, 18, matches!(b, Biome::Hub | Biome::Coast | Biome::Earth)),
                Mat::Marble => tex_marble(&bp, s),
                Mat::Plank => tex_plank(s),
                Mat::Hex => tex_hex(&bp, s),
                Mat::Ash => tex_ash(&bp, s),
                Mat::Snow => tex_snow(&bp, s),
                Mat::Ice => tex_ice(s),
                Mat::Mud => tex_mud(&bp, s),
                Mat::Rock => tex_rock(&bp, s),
                Mat::Moss => tex_moss(&bp, s),
                Mat::Water | Mat::Abyss => Canvas::flat(TEX, TEX),
            };
            if pixel {
                crate::pixstyle::pixel_tex(&mut c);
            } else {
                grain(&mut c, s);
            }
            c
        })
    }
}

/// Was der Bäcker über die Karte wissen muss.
pub trait TerrainMap {
    fn size(&self) -> (i32, i32);
    /// Material der Oberfläche (für Wandkacheln: Material der Ebene darüber)
    fn mat(&self, tx: i32, ty: i32) -> Mat;
    fn level(&self, tx: i32, ty: i32) -> u8;
    /// Wandkachel: (Zeile in der Wand 0.., Anzahl Wandzeilen, Ebene oben, Ebene unten)
    fn face(&self, tx: i32, ty: i32) -> Option<(i32, i32, u8, u8)>;
    /// Material eines Pixels, wenn die Karte es genau weiß (z. B. kreisrunde Hafenkante der
    /// Festung); sonst wird zwischen den Kacheln gemischt
    fn mat_px(&self, _px: i32, _py: i32) -> Option<Mat> {
        None
    }
    /// Steile, sehr hohe Felsklippe statt Naturhang (je Ebene Unterschied eine Wandhöhe,
    /// Säulenbasalt): z. B. die Abbruchkante der Prolog-Insel über dem tiefen Wasserfall
    fn deep_cliff(&self, _tx: i32, _ty: i32) -> bool {
        false
    }
    fn stairs(&self, tx: i32, ty: i32) -> bool;
    fn biome(&self, tx: i32, ty: i32) -> Biome;
    /// Kachel in einer Siedlung (dort Treppen, in der Natur Wege)
    fn town(&self, _tx: i32, _ty: i32) -> bool {
        false
    }
    /// Ebene an einem Weltpixel (runde und schräge Kanten); ohne eigene Umsetzung die der Kachel
    fn lpx(&self, px: i32, py: i32) -> u8 {
        self.level(px.div_euclid(T), py.div_euclid(T))
    }
    /// Nur Wasser auf Ebene 0 in diesem Kachelbereich (offene See: Chunk ohne Pixelarbeit)
    fn open_water(&self, _tx0: i32, _ty0: i32, _tx1: i32, _ty1: i32) -> bool {
        false
    }
    /// Boden aus fertigen Kacheln (PixelLab-Insel): Farbe dieses Landpixels, sonst None
    fn art_px(&self, _px: i32, _py: i32) -> Option<Rgba> {
        None
    }
    /// Comic/Tusche-Stil (Startgebiet): Wände und Klippen flach mit Tuschlinien
    fn comic(&self) -> bool {
        false
    }
}

/// Liegt der Chunk samt allem, was sein Backen liest, auf offener See? Dann ist er leer
/// (nur Wasser, das der Shader zeichnet) und braucht keine Pixelarbeit.
pub fn open_water_chunk<M: TerrainMap>(m: &M, x0: i32, y0: i32, sz: i32) -> bool {
    // auch das Ufer-Abstandsfeld (SHORE_M) muss leer sein, sonst stimmt der Schaum nicht
    let tx0 = (x0 - (BANK_PX + 8).max(SHORE_M + 16)).div_euclid(T) - 1;
    let ty0 = (y0 - (RIM_PX + 20).max(SHORE_M + 16)).div_euclid(T) - 1;
    let tx1 = (x0 + sz + (BANK_PX + 8).max(SHORE_M + 16)).div_euclid(T) + 1;
    let ty1 = (y0 + sz + (SLOPE_PX + 6).max(SHORE_M + 16)).div_euclid(T) + 1;
    m.open_water(tx0, ty0, tx1, ty1)
}

/// Ufer-Abstandsfeld eines Chunks: Zellen zu SHORE_C px, Rand SHORE_M px. Wasserpixel tragen den
/// Abstand zum Land (für Schaum und Farbe des Wassers) in ihrer Normalen-Textur.
pub const SHORE_C: i32 = 4;
pub const SHORE_M: i32 = 64;

/// Rauschtabelle für Materialgrenzen (schnell).
pub struct EdgeNoise {
    v: Vec<f32>,
}
const EN: i32 = 256;
impl Default for EdgeNoise {
    fn default() -> Self {
        Self::new()
    }
}
impl EdgeNoise {
    pub fn new() -> Self {
        let nz = Noise::new(4242);
        let mut v = vec![0.0; (EN * EN) as usize];
        for y in 0..EN {
            for x in 0..EN {
                v[(y * EN + x) as usize] = nz.fbmp(x as f32 / 32.0, y as f32 / 32.0, 4, 8);
            }
        }
        EdgeNoise { v }
    }
    #[inline]
    pub fn at(&self, x: i32, y: i32) -> f32 {
        self.v[(y.rem_euclid(EN) * EN + x.rem_euclid(EN)) as usize]
    }
}

/// Material an einem Weltpixel (nur Oberflächen; Wände werden gesondert behandelt).
pub fn mat_at<M: TerrainMap>(m: &M, en: &EdgeNoise, px: i32, py: i32) -> Mat {
    if let Some(mt) = m.mat_px(px, py) {
        return mt;
    }
    let fx = px as f32 / T as f32 - 0.5;
    let fy = py as f32 / T as f32 - 0.5;
    let tx = fx.floor() as i32;
    let ty = fy.floor() as i32;
    let ax = fx - tx as f32;
    let ay = fy - ty as f32;
    let mut cand: [(Mat, f32); 4] = [(Mat::Water, 0.0); 4];
    let mut n = 0;
    for (dx, dy, w) in [(0, 0, (1.0 - ax) * (1.0 - ay)), (1, 0, ax * (1.0 - ay)), (0, 1, (1.0 - ax) * ay), (1, 1, ax * ay)] {
        let mt = m.mat(tx + dx, ty + dy);
        let mut found = false;
        for c in cand.iter_mut().take(n) {
            if c.0 == mt {
                c.1 += w;
                found = true;
            }
        }
        if !found {
            cand[n] = (mt, w);
            n += 1;
        }
    }
    if n == 1 {
        return cand[0].0;
    }
    let mut best = cand[0].0;
    let mut bs = -9.0;
    for c in cand.iter().take(n) {
        let k = c.0 as i32;
        let s = c.1 + en.at(px + k * 37, py + k * 53) * 0.42 + en.at(px * 5 + k * 11, py * 5) * 0.1 + c.0.prio() * 0.012;
        if s > bs {
            bs = s;
            best = c.0;
        }
    }
    best
}

pub struct ChunkOut {
    pub c: Canvas,
}

/// Rand der Vorberechnung: Materialraster, seitlich (Böschungen), oben (Ränder), unten (Hänge)
const PAD: i32 = 4;
const MX: i32 = BANK_PX + 4;
const MN: i32 = SHADOW_PX + 8;
/// Länge des Schlagschattens einer Wand auf der tieferen Ebene (px, ≤ MN)
const SHADOW_PX: i32 = 46;
const MS: i32 = SLOPE_PX + 2;
/// Festungsmauern wachsen mit dem Höhenunterschied (bis vier Ebenen): Rand unten dann größer
const MS_HUB: i32 = FACE_PX * 4 + 2;

/// Höhe einer Wand bzw. eines Hangs nach Süden in px: in der Festung je Ebene Unterschied eine
/// volle Mauerhöhe (hohe Ringmauern), in der Natur immer ein flacher Hang.
pub fn face_span(b: Biome, l: u8, lb: u8) -> i32 {
    if b == Biome::Hub {
        FACE_PX * (l as i32 - lb as i32).max(1)
    } else {
        SLOPE_PX
    }
}

/// Boden-Chunk in Schritten backen: `new` rechnet die Raster vor, `rows` malt Zeilenbänder.
/// So kann ein Chunk über mehrere Bilder verteilt entstehen und Laufen/Segeln ruckelt nicht.
pub struct ChunkBake {
    x0: i32,
    y0: i32,
    sz: i32,
    c: Canvas,
    grid: Vec<Mat>,
    wd: Vec<u8>,
    lg: Vec<u8>,
    down: Vec<(i16, u8)>,
    lo_l: Vec<u8>,
    lo_r: Vec<u8>,
    lo_u: Vec<u8>,
    hi_l: Vec<u8>,
    hi_r: Vec<u8>,
    hi_u: Vec<u8>,
    /// Abstand zum Land je Zelle (px), für die Wasserpixel
    sh: Vec<f32>,
    row: i32,
    /// Vorberechnung: 0 Materialraster, 1 Ebenenraster, 2 Abstand nach unten, 3 seitliche Abstände, 4 fertig
    stage: u8,
    prow: i32,
    /// Rand unten (px): größer, wenn Festungsmauern in der Nähe sind
    ms: i32,
    /// Comic/Tusche (Startgebiet): Wände und Klippen beim Fertigstellen flach mit Tuschlinien
    comic: bool,
}

impl ChunkBake {
    pub fn new<M: TerrainMap>(m: &M, en: &EdgeNoise, x0: i32, y0: i32, sz: i32) -> Self {
        let _ = en;
        let mut c = Canvas::flat(sz, sz);
        // liegt Festung im Chunk oder knapp darunter? Dann reicht der Blick nach unten über hohe Mauern
        let mut ms = MS;
        'hub: for ty in (y0 - MN).div_euclid(T)..=(y0 + sz + MS_HUB).div_euclid(T) {
            for tx in (x0 - MX).div_euclid(T)..=(x0 + sz + MX).div_euclid(T) {
                if m.biome(tx, ty) == Biome::Hub || m.deep_cliff(tx, ty) {
                    ms = MS_HUB;
                    break 'hub;
                }
            }
        }
        let (gw, lw, lh) = (sz + PAD * 2, sz + MX * 2, sz + MN + ms);
        let n = (sz * sz) as usize;
        let mut b = ChunkBake {
            comic: m.comic(),
            x0,
            y0,
            sz,
            c: Canvas::flat(0, 0),
            grid: vec![Mat::Water; (gw * gw) as usize],
            wd: vec![255u8; (gw * gw) as usize],
            lg: vec![0u8; (lw * lh) as usize],
            down: vec![(i16::MAX, 0u8); n],
            lo_l: vec![u8::MAX; n],
            lo_r: vec![u8::MAX; n],
            lo_u: vec![u8::MAX; n],
            hi_l: vec![u8::MAX; n],
            hi_r: vec![u8::MAX; n],
            hi_u: vec![u8::MAX; n],
            sh: vec![],
            row: 0,
            stage: 0,
            prow: 0,
            ms,
        };
        if open_water_chunk(m, x0, y0, sz) {
            // offene See: nichts zu rechnen (weit vom Ufer)
            for y in 0..sz {
                for x in 0..sz {
                    c.set_ev(x, y, 0.0);
                    let i = c.idx(x, y);
                    c.emi[i] = [255, 255, 0, 0];
                }
            }
            b.row = sz;
            b.stage = 4;
        }
        b.c = c;
        b
    }

    /// Vorberechnung in Bändern: Materialraster, Ebenenraster, dann Abstände. true = fertig.
    fn prep<M: TerrainMap>(&mut self, m: &M, en: &EdgeNoise, n: i32) -> bool {
        let (x0, y0, sz, pad, mx, mn) = (self.x0, self.y0, self.sz, PAD, MX, MN);
        let (gw, lw, lh) = (sz + pad * 2, sz + mx * 2, sz + mn + self.ms);
        match self.stage {
            0 => {
                // Materialraster mit Rand
                let end = (self.prow + n).min(gw);
                for y in self.prow..end {
                    for x in 0..gw {
                        self.grid[(y * gw + x) as usize] = mat_at(m, en, x0 + x - pad, y0 + y - pad);
                    }
                }
                self.prow = end;
                if end < gw {
                    return false;
                }
                // Abstand zum Wasser (Chamfer), für Ufersteine und nasse Ränder
                let (grid, wd) = (&self.grid, &mut self.wd);
                for i in 0..wd.len() {
                    if grid[i] == Mat::Water {
                        wd[i] = 0;
                    }
                }
                for y in 0..gw {
                    for x in 0..gw {
                        let i = (y * gw + x) as usize;
                        let mut v = wd[i] as i32;
                        if x > 0 { v = v.min(wd[i - 1] as i32 + 2); }
                        if y > 0 { v = v.min(wd[i - gw as usize] as i32 + 2); }
                        if x > 0 && y > 0 { v = v.min(wd[i - gw as usize - 1] as i32 + 3); }
                        if x + 1 < gw && y > 0 { v = v.min(wd[i - gw as usize + 1] as i32 + 3); }
                        wd[i] = v.min(255) as u8;
                    }
                }
                for y in (0..gw).rev() {
                    for x in (0..gw).rev() {
                        let i = (y * gw + x) as usize;
                        let mut v = wd[i] as i32;
                        if x + 1 < gw { v = v.min(wd[i + 1] as i32 + 2); }
                        if y + 1 < gw { v = v.min(wd[i + gw as usize] as i32 + 2); }
                        if x + 1 < gw && y + 1 < gw { v = v.min(wd[i + gw as usize + 1] as i32 + 3); }
                        if x > 0 && y + 1 < gw { v = v.min(wd[i + gw as usize - 1] as i32 + 3); }
                        wd[i] = v.min(255) as u8;
                    }
                }
                self.shore_field(m, en);
                self.stage = 1;
                self.prow = 0;
                false
            }
            1 => {
                // Ebenen je Pixel mit Rand: seitlich für Böschungen, oben für Ränder, unten für Wände
                let end = (self.prow + n).min(lh);
                for yy in self.prow..end {
                    for xx in 0..lw {
                        self.lg[(yy * lw + xx) as usize] = m.lpx(x0 + xx - mx, y0 + yy - mn);
                    }
                }
                self.prow = end;
                if end >= lh {
                    let l0 = self.lg[0];
                    if self.lg.iter().all(|&v| v == l0) {
                        // komplett ebener Chunk: keine Klippen oder Böschungen, Stufen 2 & 3 überspringen
                        self.stage = 4;
                        return true;
                    }
                    self.stage = 2;
                }
                false
            }
            2 => {
                let lg = &self.lg;
                let lv = |x: i32, y: i32| -> u8 { lg[((y + mn).clamp(0, lh - 1) * lw + (x + mx).clamp(0, lw - 1)) as usize] };
                // je Spalte: Abstand nach unten bis zu tieferem Boden (Wand der eigenen Ebene) und dessen Ebene
                let down = &mut self.down;
                for x in 0..sz {
                    let mut pos = [i32::MAX; 8];
                    for yy in (0..lh).rev() {
                        let y = yy - mn;
                        let l = lv(x, y);
                        if (0..sz).contains(&y) {
                            let mut best = (i16::MAX, 0u8);
                            for k in 0..(l as usize).min(8) {
                                if pos[k] != i32::MAX && (pos[k] - y) < best.0 as i32 {
                                    best = ((pos[k] - y).min(i16::MAX as i32) as i16, k as u8);
                                }
                            }
                            down[(y * sz + x) as usize] = best;
                        }
                        pos[(l as usize).min(7)] = y;
                    }
                }
                self.stage = 3;
                false
            }
            3 => {
                let lg = &self.lg;
                // Abstände je Pixel zur nächsten tieferen/höheren Ebene links, rechts und oben, in einem
                // Durchlauf je Zeile/Spalte vorberechnet (statt je Pixel bis zu ~140 Nachbarn abzusuchen)
                let dist = |from: i32, to: i32| (from - to).unsigned_abs().min(255) as u8;
                for y in 0..sz {
                    let row = ((y + mn) * lw) as usize;
                    for rev in [false, true] {
                        // zuletzt gesehene Position mit Ebene < k bzw. > k
                        let (mut lt, mut gt) = ([i32::MIN / 2; 9], [i32::MIN / 2; 9]);
                        if rev {
                            lt = [i32::MAX / 2; 9];
                            gt = [i32::MAX / 2; 9];
                        }
                        for k in 0..lw {
                            let xx = if rev { lw - 1 - k } else { k };
                            let v = (lg[row + xx as usize] as usize).min(7);
                            let x = xx - mx;
                            if (0..sz).contains(&x) {
                                let i = (y * sz + x) as usize;
                                let (lo, hi) = if rev { (&mut self.lo_r, &mut self.hi_r) } else { (&mut self.lo_l, &mut self.hi_l) };
                                lo[i] = dist(x, lt[v]);
                                hi[i] = dist(x, gt[v]);
                            }
                            for e in lt.iter_mut().skip(v + 1) {
                                *e = x;
                            }
                            for e in gt.iter_mut().take(v) {
                                *e = x;
                            }
                        }
                    }
                }
                for x in 0..sz {
                    let (mut lt, mut gt) = ([i32::MIN / 2; 9], [i32::MIN / 2; 9]);
                    for yy in 0..mn + sz {
                        let v = (lg[(yy * lw + x + mx) as usize] as usize).min(7);
                        let y = yy - mn;
                        if y >= 0 {
                            let i = (y * sz + x) as usize;
                            self.lo_u[i] = dist(y, lt[v]);
                            self.hi_u[i] = dist(y, gt[v]);
                        }
                        for e in lt.iter_mut().skip(v + 1) {
                            *e = y;
                        }
                        for e in gt.iter_mut().take(v) {
                            *e = y;
                        }
                    }
                }
                self.stage = 4;
                true
            }
            _ => true,
        }
    }

    /// Abstand zum Land für die Wasserpixel: grobes Zellraster mit breitem Rand, Chamfer-Abstand.
    fn shore_field<M: TerrainMap>(&mut self, m: &M, en: &EdgeNoise) {
        let sw = (self.sz + SHORE_M * 2) / SHORE_C;
        let n = (sw * sw) as usize;
        let mut d = vec![1.0e4f32; n];
        for cy in 0..sw {
            for cx in 0..sw {
                let px = self.x0 - SHORE_M + cx * SHORE_C + SHORE_C / 2;
                let py = self.y0 - SHORE_M + cy * SHORE_C + SHORE_C / 2;
                if !mat_at(m, en, px, py).transparent() {
                    d[(cy * sw + cx) as usize] = 0.0;
                }
            }
        }
        let (a, b) = (SHORE_C as f32, SHORE_C as f32 * 1.414);
        let w = sw as usize;
        for y in 0..w {
            for x in 0..w {
                let i = y * w + x;
                let mut v = d[i];
                if x > 0 { v = v.min(d[i - 1] + a); }
                if y > 0 {
                    v = v.min(d[i - w] + a);
                    if x > 0 { v = v.min(d[i - w - 1] + b); }
                    if x + 1 < w { v = v.min(d[i - w + 1] + b); }
                }
                d[i] = v;
            }
        }
        for y in (0..w).rev() {
            for x in (0..w).rev() {
                let i = y * w + x;
                let mut v = d[i];
                if x + 1 < w { v = v.min(d[i + 1] + a); }
                if y + 1 < w {
                    v = v.min(d[i + w] + a);
                    if x + 1 < w { v = v.min(d[i + w + 1] + b); }
                    if x > 0 { v = v.min(d[i + w - 1] + b); }
                }
                d[i] = v;
            }
        }
        self.sh = d;
    }

    pub fn done(&self) -> bool {
        self.row >= self.sz
    }

    /// Der nächste Schritt: erst die Vorberechnung in Bändern, dann je `n` Zeilen malen.
    pub fn rows<M: TerrainMap>(&mut self, m: &M, mats: &mut Materials, en: &EdgeNoise, n: i32) {
        if self.stage < 4 {
            self.prep(m, en, n);
            return;
        }
        let (x0, y0, sz, pad, mx, mn) = (self.x0, self.y0, self.sz, PAD, MX, MN);
        let (gw, lw, lh) = (sz + pad * 2, sz + mx * 2, sz + mn + self.ms);
        let (grid, wd, lg, down, sh) = (&self.grid, &self.wd, &self.lg, &self.down, &self.sh);
        let (lo_l, lo_r, lo_u, hi_l, hi_r, hi_u) = (&self.lo_l, &self.lo_r, &self.lo_u, &self.hi_l, &self.hi_r, &self.hi_u);
        let c = &mut self.c;
        let g = |x: i32, y: i32| -> Mat { grid[((y + pad) * gw + x + pad) as usize] };
        let wdist = |x: i32, y: i32| -> f32 { wd[((y + pad) * gw + x + pad) as usize] as f32 * 0.5 };
        let lv = |x: i32, y: i32| -> u8 { lg[((y + mn).clamp(0, lh - 1) * lw + (x + mx).clamp(0, lw - 1)) as usize] };
        let (start, end) = (self.row, (self.row + n).min(sz));
        for y in start..end {
            for x in 0..sz {
                let px = x0 + x;
                let py = y0 + y;
                let tx = px.div_euclid(T);
                let ty = py.div_euclid(T);
                let l = lv(x, y);
                let pi = (y * sz + x) as usize;
                let (dd_i16, lb) = down[pi];
                let dd = dd_i16 as i32;
                // Basaltwand nur an echten Klippen (zum Meer bzw. Abgrund, über mehrere Ebenen);
                // eine einfache Geländestufe ist ein Hang, im Dorf eine Trockenmauer, am Kai die Kaimauer
                let deep = m.deep_cliff(tx, ty) && (lb == 0 || l as i32 - lb as i32 > 1) && !(lb == 0 && l == 1 && m.town(tx, ty));
                let fpx = if deep { FACE_PX * (l as i32 - lb as i32).max(1) } else { face_span(m.biome(tx, ty), l, lb) };
                if l > 0 && dd <= fpx {
                    // Hang (Natur) bzw. Mauer (Festung) bzw. Felsklippe: vom Rand der Ebene nach unten
                    let fy = (fpx - dd).max(0);
                    let top_mat = mat_at(m, en, px, py - fy - 3);
                    let below = mat_at(m, en, px, py + dd);
                    face_pixel(m, mats, en, c, x, y, px, py, fy, fpx, l, lb, top_mat, below, deep);
                    continue;
                }
                let mt = g(x, y);
                if mt.transparent() {
                    // Wasser/Abgrund: der Shader zeichnet es; Uferabstand und Art in die Normale
                    c.set_ev(x, y, 0.0);
                    let i = c.idx(x, y);
                    c.emi[i] = [shore_lookup(sh, sz, x, y), if mt == Mat::Water { 255 } else { 64 }, 0, 0];
                    continue;
                }
                let wd_raw = wd[((y + pad) * gw + x + pad) as usize];
                if let Some(a) = m.art_px(px, py) {
                    // Fertigkacheln (PixelLab): Farbe übernehmen, Relief aus der Helligkeit; am Wasser
                    // wie überall eine dunkle, nasse Uferkante
                    let mut col = a;
                    let lu = (a[0] as f32 * 0.3 + a[1] as f32 * 0.59 + a[2] as f32 * 0.11) / 255.0;
                    let mut rel = (lu - 0.4) * 4.0;
                    let mut wet = 0.0f32;
                    if wd_raw <= 8 {
                        for (dx, dy, k) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (2, 0, 0.6), (-2, 0, 0.6), (0, 2, 0.6), (0, -2, 0.6), (0, 3, 0.4), (3, 0, 0.3), (-3, 0, 0.3)] {
                            if g(x + dx, y + dy) == Mat::Water {
                                wet = f32::max(wet, k);
                            }
                        }
                    }
                    if [(1, 0), (0, 1), (-1, 0), (0, -1)].iter().any(|&(dx, dy)| g(x + dx, y + dy).transparent()) {
                        col = mix(col, outline_of(col), 0.45);
                        rel -= 1.0;
                    }
                    if wet > 0.0 {
                        col = mix(col, shade(col, 0.62), wet * 0.6);
                        col = mix(col, hex(0x203848), wet * 0.12);
                    }
                    // Kanten zu tieferen Ebenen (wie beim gebackenen Boden): nach Norden eine Lippe mit
                    // dunkler Abbruchkante, seitlich eine Böschung, die zur tieferen Seite dunkler wird –
                    // sonst sähe man von oben keinen Unterschied zwischen den Ebenen
                    if l > 0 {
                        let (du, dl, dr) = (lo_u[pi] as f32, lo_l[pi] as f32, lo_r[pi] as f32);
                        let side = dl.min(dr);
                        // etwas breiter als `RIM_PX`, damit man die Stufe auch auf dem gemusterten Boden sieht:
                        // dunkle Abbruchkante, helle Lippe, dann ein auslaufender Lichtsaum
                        let rim = (RIM_PX + 5) as f32;
                        if du <= rim && du * 1.4 <= side {
                            let t = du / rim;
                            if t < 0.2 {
                                col = mix(shade(col, 0.38), outline_of(col), 0.45);
                                rel = -1.2;
                            } else if t < 0.48 {
                                col = shade(col, 1.36);
                                rel += 3.0;
                            } else {
                                let k = (1.0 - t) / 0.52;
                                col = shade(col, 1.0 + 0.18 * k);
                                rel += 1.5 * k;
                            }
                        } else if side <= (BANK_PX - 4) as f32 {
                            let t = side / (BANK_PX - 4) as f32;
                            let k = 1.0 - t;
                            // links fällt die Böschung ins Licht, rechts in den Schatten
                            let lit = if dl <= dr { 0.92 } else { 0.62 };
                            col = shade(col, 1.0 - (1.0 - lit) * k);
                            if t < 0.18 {
                                col = mix(col, outline_of(col), 0.5);
                            } else if t > 0.8 {
                                col = shade(col, 1.1);
                            }
                            rel -= k * 2.0;
                        }
                    }
                    c.put(x, y, col, rel);
                    let i = c.idx(x, y);
                    c.emi[i] = [0, 0, 0, if wet > 0.0 { (wet * 150.0) as u8 } else { 10 }];
                    c.up[i] = 0;
                    c.ev[i] = 0.0;
                    continue;
                }
                let b = m.biome(tx, ty);
                // Höhenkante nach Westen, Osten oder Norden: sichtbarer Hang statt unsichtbarer Wand
                if mt != Mat::Water && l > 0 {
                    let mut best: Option<(f32, (f32, f32))> = None;
                    let d = lo_l[pi] as i32;
                    if d <= BANK_PX {
                        best = Some((d as f32, (-1.0, 0.0)));
                    }
                    let d = lo_r[pi] as i32;
                    if d <= BANK_PX && best.map(|b| (d as f32) < b.0).unwrap_or(true) {
                        best = Some((d as f32, (1.0, 0.0)));
                    }
                    let d = lo_u[pi] as i32;
                    if d <= RIM_PX && best.map(|b| (d as f32) * 1.4 < b.0).unwrap_or(true) {
                        best = Some((d as f32 * 1.4, (0.0, -1.0)));
                    }
                    if let Some((d, dir)) = best {
                        if slope_pixel(mats, en, c, x, y, px, py, mt, b, d, dir, m.stairs(tx, ty), m.town(tx, ty)) {
                            continue;
                        }
                    }
                }
                let tex = mats.get(mt, b);
                let ti = tex.idx(px.rem_euclid(TEX), py.rem_euclid(TEX));
                let mut col = tex.col[ti];
                let mut rel = tex.rel[ti] + mt.raised();
                let spec = tex.emi[ti][3];
                let emi = tex.emi[ti];
                // Kanten: ein höheres Nachbarmaterial in der Nähe?
                let mut shadow = 0.0f32;
                let mut edge_dark = false;
                let my_r = mt.raised();
                for (dx, dy, k) in [(0, -1, 1.0), (0, -2, 0.8), (0, -3, 0.5), (-1, -1, 0.6), (-1, 0, 0.7), (-2, -1, 0.4)] {
                    let n = g(x + dx, y + dy);
                    if n != mt && n.raised() > my_r && !n.transparent() {
                        shadow = f32::max(shadow, k);
                    }
                }
                for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    let n = g(x + dx, y + dy);
                    if n != mt && (n.raised() < my_r || n.transparent()) {
                        edge_dark = true;
                    }
                }
                // Ufer: nasse Kante (nur nahe am Wasser prüfen)
                let mut wet = 0.0f32;
                if wd_raw <= 8 {
                    for (dx, dy, k) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (2, 0, 0.6), (-2, 0, 0.6), (0, 2, 0.6), (0, -2, 0.6), (0, 3, 0.4), (3, 0, 0.3), (-3, 0, 0.3)] {
                        if g(x + dx, y + dy) == Mat::Water {
                            wet = f32::max(wet, k);
                        }
                    }
                }
                if edge_dark {
                    // dunkle Kante oben/seitlich etwas heller als unten
                    let below = g(x, y + 1);
                    let f = if below != mt { 0.62 } else { 0.74 };
                    col = mix(col, outline_of(col), 1.0 - f + 0.25);
                    rel -= 1.0;
                } else if g(x, y - 1) != mt && g(x, y - 1).raised() < my_r && my_r > 0.0 {
                    // Lichtkante oben
                    let [h, s, l] = to_hsl(col);
                    col = from_hsl([h, s, (l + 0.08).min(0.95)]);
                }
                if shadow > 0.0 {
                    col = shade(col, 1.0 - 0.28 * shadow);
                    col = mix(col, hex(0x101830), 0.08 * shadow);
                }
                if wet > 0.0 {
                    col = mix(col, shade(col, 0.6), wet * 0.7);
                    col = mix(col, hex(0x203848), wet * 0.15);
                }
                // Ufersteine: runder grauer Steinsaum zwischen Gras/Erde und Wasser
                let rim_mat = matches!(mt, Mat::Grass | Mat::Meadow | Mat::Dirt | Mat::Moss | Mat::Cobble | Mat::Snow);
                let dw = wdist(x, y);
                let rim_w = 5.5 + en.at(px * 3, py * 3) * 3.0;
                if rim_mat && dw <= rim_w && dw > 0.0 {
                    let bpal = biome_pal(b);
                    let st = &bpal.stone;
                    let sc = 1.0 / 6.0;
                    let (d1, d2, gx, gy, id) = worley_grad(px as f32 * sc, py as f32 * sc * 1.2, 0, 77);
                    let e = d2 - d1;
                    let l = (gx * sc * 0.6 + gy * (sc * 1.2) * 0.8) * 14.0;
                    let (col2, rel2) = if e < 0.07 {
                        (shade(st[0], 0.8), -1.0)
                    } else {
                        let v = 0.5 + (id % 3) as f32 * 0.06 - l * 0.4 - (1.0 - dw / rim_w) * 0.15 + (bayer(px, py) - 0.5) * 0.1;
                        (pickf(&st[..5], v), 1.5 + (e * 4.0).min(1.5))
                    };
                    let col2 = if dw < 2.0 { mix(col2, hex(0x203848), 0.25) } else { col2 };
                    c.put(x, y, col2, rel2);
                    let i = c.idx(x, y);
                    c.emi[i] = [0, 0, 0, if dw < 2.5 { 120 } else { 20 }];
                    c.up[i] = 0;
                    c.ev[i] = 0.0;
                    continue;
                }
                // Fuß der Klippe darüber und seitlicher Böschungen: Umgebungsverdeckung und ein
                // Schlagschatten der Wand auf der tieferen Ebene (hebt die obere Ebene ab)
                let mut ao = 0.0f32;
                let d = hi_u[pi];
                if d < 14 {
                    ao = (1.0 - d as f32 / 14.0).powf(1.5);
                }
                if (d as i32) < SHADOW_PX {
                    let k = 1.0 - d as f32 / SHADOW_PX as f32;
                    let wob = en.at(px * 2 + 5, py) * 0.08;
                    ao = ao.max((k * k * 0.72 + wob * k).clamp(0.0, 1.0));
                }
                let d = hi_l[pi].min(hi_r[pi]);
                if d < 9 {
                    ao = ao.max((1.0 - d as f32 / 9.0) * 0.8);
                }
                if ao > 0.0 {
                    col = shade(col, 1.0 - ao * 0.55);
                    col = mix(col, hex(0x0C1020), ao * 0.12);
                }
                c.put(x, y, col, rel);
                let i = c.idx(x, y);
                c.emi[i] = [emi[0], emi[1], emi[2], if wet > 0.0 { spec.max((wet * 160.0) as u8) } else { spec }];
                c.up[i] = 0;
                c.ev[i] = 0.0;
            }
        }
        self.row = end;
    }

    pub fn finish(mut self) -> Canvas {
        if self.comic {
            comic_walls(&mut self.c);
        }
        self.c
    }
}

/// Comic/Tusche für Wände und Klippen eines fertigen Chunks: aufrechte Pixel kantenerhaltend geglättet,
/// Helligkeit in sechs flachen Stufen, Tuschlinien an kräftigen Helligkeitssprüngen, an der Oberkante
/// (Lippe zum Boden darüber) und am Fuß (Boden oder Wasser darunter). Boden, Wasser und Abgrund bleiben.
fn comic_walls(c: &mut Canvas) {
    let wall = |c: &Canvas, x: i32, y: i32| c.inb(x, y) && c.a(x, y) != 0 && c.up[c.idx(x, y)] > 110;
    let lum = |p: Rgba| (p[0] as f32 * 0.299 + p[1] as f32 * 0.587 + p[2] as f32 * 0.114) / 255.0;
    let src = c.col.clone();
    // Kuwahara (Radius 1) nur über Wandpixel
    for y in 0..c.h {
        for x in 0..c.w {
            if !wall(c, x, y) {
                continue;
            }
            let mut best = (f32::MAX, [0f32; 3]);
            for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (mut n, mut sum, mut s2) = (0f32, [0f32; 3], 0f32);
                for j in 0..=1 {
                    for i in 0..=1 {
                        let (xx, yy) = (x + i * sx, y + j * sy);
                        if !wall(c, xx, yy) {
                            continue;
                        }
                        let p = src[c.idx(xx, yy)];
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
                let ml = (sum[0] * 0.299 + sum[1] * 0.587 + sum[2] * 0.114) / 255.0 / n;
                let var = s2 / n - ml * ml;
                if var < best.0 {
                    best = (var, [sum[0] / n, sum[1] / n, sum[2] / n]);
                }
            }
            if best.0 < f32::MAX {
                let i = c.idx(x, y);
                let l = ((best.1[0] * 0.299 + best.1[1] * 0.587 + best.1[2] * 0.114) / 255.0).max(0.01);
                let k = (((l * 6.0).floor() + 0.5) / 6.0) / l;
                c.col[i] = [(best.1[0] * k).min(255.0) as u8, (best.1[1] * k).min(255.0) as u8, (best.1[2] * k).min(255.0) as u8, c.col[i][3]];
            }
        }
    }
    let ink: Rgba = [0x14, 0x11, 0x18, 255];
    let mut lines = Vec::new();
    for y in 0..c.h {
        for x in 0..c.w {
            if !wall(c, x, y) {
                continue;
            }
            let i = c.idx(x, y);
            // Lippe oben und Fuß unten
            let ground_above = c.inb(x, y - 1) && c.a(x, y - 1) != 0 && !wall(c, x, y - 1);
            let open_below = c.inb(x, y + 1) && !wall(c, x, y + 1);
            if ground_above || open_below {
                lines.push((i, 1.0));
                continue;
            }
            let l = lum(c.col[i]);
            for (dx, dy) in [(1, 0), (0, 1)] {
                if wall(c, x + dx, y + dy) {
                    let j = c.idx(x + dx, y + dy);
                    let ln = lum(c.col[j]);
                    if (l - ln).abs() > 0.2 {
                        lines.push((if l < ln { i } else { j }, 0.75));
                    }
                }
            }
        }
    }
    for (i, k) in lines {
        c.col[i] = mix(c.col[i], ink, k);
    }
}

/// Uferabstand eines Pixels (0..255 ≙ 0..64 px), bilinear aus dem Zellraster des Chunks.
fn shore_lookup(sh: &[f32], sz: i32, x: i32, y: i32) -> u8 {
    let sw = (sz + SHORE_M * 2) / SHORE_C;
    if sh.is_empty() {
        return 255;
    }
    let fx = ((x + SHORE_M) as f32 + 0.5) / SHORE_C as f32 - 0.5;
    let fy = ((y + SHORE_M) as f32 + 0.5) / SHORE_C as f32 - 0.5;
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let (u, v) = (fx - ix as f32, fy - iy as f32);
    let g = |a: i32, b: i32| sh[(b.clamp(0, sw - 1) * sw + a.clamp(0, sw - 1)) as usize];
    let top = g(ix, iy) + (g(ix + 1, iy) - g(ix, iy)) * u;
    let bot = g(ix, iy + 1) + (g(ix + 1, iy + 1) - g(ix, iy + 1)) * u;
    let dd = top + (bot - top) * v;
    (dd * 4.0).clamp(0.0, 255.0) as u8
}

/// Backt einen Boden-Chunk (x0,y0 in Weltpixeln, Größe sz) in einem Zug. Ergebnis: flache Leinwand
/// mit Farbe, Relief, Aufrecht-Anteil (Wände), Höhe über Grund und Leuchten.
pub fn bake_chunk<M: TerrainMap>(m: &M, mats: &mut Materials, en: &EdgeNoise, x0: i32, y0: i32, sz: i32) -> Canvas {
    let mut b = ChunkBake::new(m, en, x0, y0, sz);
    while !b.done() {
        b.rows(m, mats, en, sz * 2);
    }
    b.finish()
}

/// Hang an einer Ebenenkante (West/Ost/Nord): auf der höheren Ebene fällt ein Böschungsstreifen
/// zur tieferen hin ab – Grasabbruch oben, Erde und Steine im Hang, dunkle Kante unten. `d` ist der
/// Abstand zur tieferen Ebene, `dir` die Richtung dorthin. Auf Rampenkacheln (`ramp`) liegt ein
/// begehbarer Weg mit Stufenkanten. Gibt true zurück, wenn der Pixel gezeichnet ist.
#[allow(clippy::too_many_arguments)]
fn slope_pixel(mats: &mut Materials, en: &EdgeNoise, c: &mut Canvas, x: i32, y: i32, px: i32, py: i32, mt: Mat, b: Biome, d: f32, dir: (f32, f32), ramp: bool, town: bool) -> bool {
    // Hangbreite schwankt leicht entlang der Kante
    let along = if dir.0 != 0.0 { py } else { px };
    let mut band = (BANK_PX - 2) as f32 + en.at(along * 2, 11) * 2.0;
    if dir.1 != 0.0 {
        band = RIM_PX as f32;
    }
    let d = d / band;
    if d >= 1.0 {
        return false;
    }
    let bp = biome_pal(b);
    if ramp && !town {
        path_pixel(c, x, y, px, py, en, &bp, b, 1.0 - d, 0.0);
        let along = if dir.0 != 0.0 { px } else { py };
        let sk = (along + 2).rem_euclid(13);
        if sk < 3 && d > 0.08 && d < 0.94 {
            let wood = !matches!(b, Biome::Frost | Biome::Fire | Biome::End);
            let base = if wood { hex(0x6A4A2E) } else { pickf(&bp.stone, 0.75) };
            let i = c.idx(x, y);
            c.col[i] = match sk {
                0 => shade(base, 1.22),
                1 => base,
                _ => shade(base, 0.6),
            };
            c.rel[i] += 1.5;
        }
        return true;
    }
    if ramp {
        // Rampe im Ort: festgetretener Weg mit Holzstufen quer zum Hang
        let pth = &bp.path;
        let step = if dir.0 != 0.0 { px.rem_euclid(9) } else { py.rem_euclid(9) };
        let n = en.at(px * 5, py * 5) * 0.5 + 0.5;
        let mut col = pickf(&pth[1..5], 0.45 + n * 0.2 + (1.0 - d) * -0.1);
        let mut rel = 0.0;
        if step == 0 {
            col = shade(hex(0x5A4028), 0.9);
            rel = 1.5;
        } else if step == 1 {
            col = shade(col, 0.75);
        }
        c.put(x, y, col, rel - (1.0 - d) * 2.0);
        let i = c.idx(x, y);
        c.up[i] = 30;
        c.ev[i] = 0.0;
        return true;
    }
    // seitliche Felswand und Nordkante wie in A Link to the Past: ein schmaler, steiler Streifen
    // (von der Seite gesehen), oben eine helle Graskante, unten eine dunkle Fuge; Licht von links
    // oben – nach Westen zeigende Wände hell, nach Osten zeigende im Schatten
    let surf = match mt {
        Mat::Hex | Mat::Marble | Mat::Cobble | Mat::Plank => if b == Biome::Fire { Mat::Ash } else { Mat::Dirt },
        m => m,
    };
    let stex = mats.get(surf, b);
    let si = stex.idx(px.rem_euclid(TEX), py.rem_euclid(TEX));
    let base = stex.col[si];
    let n2 = en.at(px * 7 + 5, py * 7);
    let (col, rel, up);
    if dir.1 != 0.0 {
        // Nordkante: die Wand selbst sieht man nicht, nur eine Lippe über der tieferen Ebene
        if d < 0.3 {
            col = shade(base, 0.55);
            rel = -0.5;
            up = 120u8;
        } else if d < 0.65 {
            col = shade(base, 1.22);
            rel = 3.0;
            up = 50;
        } else {
            col = shade(base, 1.06);
            rel = 1.5;
            up = 10;
        }
    } else if d > 0.8 {
        // Graskante oben (fängt Licht)
        col = shade(base, 1.2 + n2 * 0.04);
        rel = 3.5;
        up = 60;
    } else if d < 0.12 {
        // Fuge am Fuß der Wand
        col = shade(pickf(&bp.cliff, 0.2), 0.8);
        rel = -1.0;
        up = 220;
    } else {
        // Fels wie an der Südwand, je nach Seite heller oder dunkler
        let lit = if dir.0 < 0.0 { 0.12 } else { -0.14 };
        let sc = 1.0 / 13.0;
        let (wx, wy) = (px as f32 * sc * 1.6, py as f32 * sc);
        let (d1, d2, id) = worley(wx, wy, 0, 43);
        let seam = d2 - d1 < 0.08;
        let v = if seam { 0.14 } else { 0.5 + lit + (id % 5) as f32 * 0.03 - (0.8 - d) * 0.12 + n2 * 0.04 };
        col = pickf(&bp.cliff, v.clamp(0.0, 1.0));
        rel = if seam { -1.0 } else { 2.5 };
        up = 200;
    }
    c.put(x, y, col, rel);
    let i = c.idx(x, y);
    c.up[i] = up;
    c.ev[i] = 0.0;
    true
}

/// Ein Pixel einer Klippenwand: Säulenbasalt mit hellen Köpfen, Absätzen, Fugen, Moos
/// und überhängender Graslippe.
#[allow(clippy::too_many_arguments)]
fn face_pixel<M: TerrainMap>(m: &M, mats: &mut Materials, en: &EdgeNoise, c: &mut Canvas, x: i32, y: i32, px: i32, py: i32, fy: i32, hgt: i32, lt: u8, lb: u8, top_mat: Mat, below: Mat, deep: bool) {
    let tx = px.div_euclid(T);
    let ty = py.div_euclid(T);
    let b = m.biome(tx, ty);
    let bp = biome_pal(b);
    let top_ev = (lt as f32 - lb as f32).max(1.0) * LEVEL_H;
    let bot_ev = 0.0;
    let ev_at = |f: i32| top_ev + (bot_ev - top_ev) * (f as f32 / hgt as f32);
    if m.stairs(tx, ty) {
        // überall klare Steintreppen mit Wangen an den Rändern des Laufs (wie in A Link to the
        // Past: jeder Aufgang ist sofort zu erkennen)
        if b == Biome::Hub || m.town(tx, ty) || !deep {
            let lx = px.rem_euclid(T);
            let edge = if !m.stairs(tx - 1, ty) && lx < 4 { lx } else if !m.stairs(tx + 1, ty) && lx > T - 5 { T - 1 - lx } else { -1 };
            stairs_pixel(c, x, y, px, fy, hgt, &bp, ev_at(fy), edge);
        } else {
            // in der Natur: ein Weg den Hang hinab, Ränder wellig in den Hang verlaufend
            let lx = px.rem_euclid(T);
            let mut edge = 99;
            if !m.stairs(tx - 1, ty) {
                edge = lx;
            }
            if !m.stairs(tx + 1, ty) {
                edge = edge.min(T - 1 - lx);
            }
            let w = 4.0 + en.at(py * 2, 77) * 4.0;
            let k = ((edge as f32 - w) / 10.0).clamp(0.0, 1.0);
            let ft = fy as f32 / hgt as f32;
            if k >= 1.0 {
                path_pixel(c, x, y, px, py, en, &bp, b, ft, ev_at(fy));
                // Stufen quer zum Weg: helle Trittkante, dunkler Schatten darunter (Holz, im Eis
                // und in der Glut Stein) – so liest man den Aufgang sofort
                let sk = (fy + 3).rem_euclid(14);
                if fy > 4 && fy < hgt - 4 && sk < 4 {
                    let wood = !matches!(b, Biome::Frost | Biome::Fire | Biome::End);
                    let base = if wood { hex(0x6A4A2E) } else { pickf(&bp.stone, 0.75) };
                    let i = c.idx(x, y);
                    let (col, rel) = match sk {
                        0 => (shade(base, 1.25), 2.5),
                        1 => (base, 2.0),
                        2 => (shade(base, 0.6), 0.5),
                        _ => (shade(c.col[i], 0.7), 0.0),
                    };
                    c.col[i] = col;
                    c.rel[i] = c.rel[i].max(rel);
                }
                return;
            }
            let top_mat = if top_mat.transparent() { Mat::Rock } else { top_mat };
            hill_pixel(mats, en, c, x, y, px, py, fy, hgt, &bp, b, top_mat, ev_at(fy), below == Mat::Water);
            if k > 0.0 {
                let i = c.idx(x, y);
                let (hc, hr) = (c.col[i], c.rel[i]);
                path_pixel(c, x, y, px, py, en, &bp, b, ft, ev_at(fy));
                c.col[i] = mix(hc, c.col[i], k);
                c.rel[i] = hr + (c.rel[i] - hr) * k;
            }
        }
        return;
    }
    let top_mat = if top_mat.transparent() { Mat::Rock } else { top_mat };
    if b != Biome::Hub && !deep {
        if m.town(tx, ty) {
            // in Siedlungen: gemauerte Stützmauer statt wilder Felswand
            masonry_pixel(c, x, y, px, fy, hgt, &bp, ev_at(fy), below == Mat::Water, false);
        } else {
            hill_pixel(mats, en, c, x, y, px, py, fy, hgt, &bp, b, top_mat, ev_at(fy), below == Mat::Water);
        }
        return;
    }
    let has_lip = matches!(top_mat, Mat::Grass | Mat::Meadow | Mat::Moss | Mat::Snow);
    // Säulen über 1D-Zellen mit Breiten 13..21
    let cw = 17;
    let k0 = px.div_euclid(cw);
    let (mut col_k, mut left, mut right) = (k0, k0 * cw, k0 * cw + cw);
    for k in k0 - 1..=k0 + 1 {
        let a = k * cw + (hash(k, 7, 3) % 9) as i32 - 4;
        let bnd = (k + 1) * cw + (hash(k + 1, 7, 3) % 9) as i32 - 4;
        if px >= a && px < bnd {
            col_k = k;
            left = a;
            right = bnd;
        }
    }
    let wcol = (right - left).max(4);
    let lx = px - left;
    let s = (lx as f32 + 0.5) / wcol as f32 * 2.0 - 1.0;
    let cap = (hash(col_k, 11, 5) % 11) as i32; // Kopf 0..10 px unter der Oberkante
    // runde Kopfkante
    let cap_here = cap + ((s * s) * 2.5) as i32;
    let put_top = |c: &mut Canvas, mats: &mut Materials, dark: f32| {
        let tex = mats.get(top_mat, b);
        let ti = tex.idx(px.rem_euclid(TEX), py.rem_euclid(TEX));
        c.put(x, y, shade(tex.col[ti], dark), tex.rel[ti] + 2.0);
        let i = c.idx(x, y);
        c.up[i] = 0;
        c.ev[i] = 0.0;
    };
    // Graslippe: hängt in runden Lappen über die Köpfe
    if has_lip {
        let lobe = 4.0 + (en.at(px * 2, 501) * 0.5 + 0.5) * 7.0 + ((px as f32 * 0.55).sin() * 1.5);
        let lip = lobe as i32;
        if fy < lip {
            let gp = &bp.grass;
            let t = fy as f32 / lip as f32;
            let col = if fy == lip - 1 { outline_of(gp[2]) } else if fy == lip - 2 { gp[1] } else { pickf(&gp[1..5], 0.75 - t * 0.6) };
            c.put(x, y, col, 3.0 - t * 2.0);
            let i = c.idx(x, y);
            c.up[i] = (60.0 + t * 160.0) as u8;
            c.ev[i] = top_ev;
            return;
        }
    }
    if b == Biome::Hub && !deep {
        masonry_pixel(c, x, y, px, fy, hgt, &bp, ev_at(fy), below == Mat::Water, true);
        return;
    }
    if fy < cap_here {
        put_top(c, mats, 0.92);
        return;
    }
    let cl = &bp.cliff;
    let fyc = fy - cap_here;
    let ev = ev_at(fy);
    // Absätze (Säule springt zurück): bis zu 2 pro Säule
    let mut ledge_d = 99;
    for li in 0..2 {
        let ly = 14 + (hash(col_k, 20 + li, 7) % (hgt as u32 - 20).max(1)) as i32;
        if hash(col_k, 30 + li, 7) % 3 != 0 {
            let d = fy - ly;
            if (0..ledge_d).contains(&d) {
                ledge_d = d;
            }
        }
    }
    let mut up = 255u8;
    let mut rel = (1.0 - s * s).max(0.0).sqrt() * 3.0;
    let mut v;
    if fyc < 4 {
        // Kopf: flache helle Steinfläche
        v = 0.88 - s * 0.12 - fyc as f32 * 0.03;
        up = 50;
        rel = 3.5;
        if fyc == 3 {
            v = 0.5;
            up = 220;
        }
    } else {
        let t = fy as f32 / hgt as f32;
        // Bänder: links Licht, rechts Schatten
        v = if lx <= 2 { 0.74 } else if lx >= wcol - 3 { 0.36 } else { 0.56 };
        v -= t * 0.22;
        v += en.at(px * 6, py * 2) * 0.07;
        if ledge_d < 2 {
            v = 0.8;
            up = 70;
            rel = 2.5;
        } else if ledge_d < 5 {
            v -= 0.28;
            rel -= 1.5;
        }
        // feine Risse
        if hash(px, fy / 3, 77) % 37 == 0 {
            v -= 0.2;
        }
        // Moos-/Wasserspuren
        let streak = en.at(px * 5, 999) + en.at(px * 2, fy * 2) * 0.3;
        if has_lip && streak > 0.38 && t < 0.7 && lx > 1 && lx < wcol - 2 {
            let mc = bp.moss[((streak - 0.38) * 9.0).clamp(0.0, 3.0) as usize];
            let col = mix(pickf(cl, v.clamp(0.0, 1.0)), mc, 0.65);
            c.put(x, y, col, rel);
            let i = c.idx(x, y);
            c.up[i] = up;
            c.ev[i] = ev;
            return;
        }
    }
    if lx == 0 {
        v = 0.12;
        rel -= 2.0;
    }
    if deep {
        // hohe Abbruchkante: etwas heller, Säulenkanten fangen Mondlicht
        v += 0.1;
        if lx == 1 || lx == 2 {
            v += 0.14;
        }
        // wie an echten Seeklippen (Hirta, Färöer): helle Kotstreifen der Seevögel unter den
        // Säulenköpfen, rostgelbe Flechten im oberen Drittel – kein Leuchten
        if hash(col_k, 3, 77) % 5 == 0 && (lx - wcol / 2).abs() <= (hash(col_k, 4, 78) % 2) as i32 && fy > cap + 4 && fy < cap + 10 + (hash(col_k, 5, 79) % 40) as i32 {
            let i = c.idx(x, y);
            let base = pickf(cl, v.clamp(0.0, 1.0));
            c.put(x, y, mix(base, hex(0xC8C4B4), 0.5), 0.6);
            c.ev[i] = ev;
            return;
        }
        if fy < hgt / 3 && hash(px, py / 2, 83) % 41 == 0 {
            let i = c.idx(x, y);
            let base = pickf(cl, v.clamp(0.0, 1.0));
            c.put(x, y, mix(base, hex(0xA87A34), 0.55), 0.8);
            c.ev[i] = ev;
            return;
        }
        if hash(col_k, 9, 61) % 4 == 0 && (lx - wcol / 2).abs() <= 1 && fy > 20 {
            v += 0.08;
            c.spec(x, y, 200);
        }
    }
    v += (bayer(px, py) - 0.5) * 0.08;
    let mut col = pickf(cl, v.clamp(0.0, 1.0));
    let to_bottom = hgt - fy;
    if to_bottom < 8 {
        col = shade(col, 0.7 + to_bottom as f32 * 0.035);
        if below == Mat::Water {
            col = mix(col, hex(0x1A3846), 0.4);
        }
    }
    c.put(x, y, col, rel);
    let i = c.idx(x, y);
    c.up[i] = up;
    c.ev[i] = ev;
    if let Some(gc) = bp.crack_glow {
        if lx == 0 && hash(col_k, fy / 5, 31) % 3 == 0 {
            c.set(x, y, gc);
            c.glow(x, y, gc, 0.65);
        }
    }
    if below == Mat::Water && to_bottom < 10 {
        c.spec(x, y, 150);
    }
}

/// Naturhang: der Boden der oberen Ebene läuft sanft geneigt hinab (gleiche Textur, zum Fuß nur
/// wenig dunkler, Normalen leicht hangabwärts), in flachen, gewellten Grasstufen, mit seltenen
/// Felsausbissen, offener Erde, Halmen und Steinen und einer weichen, hellen Kante oben.
#[allow(clippy::too_many_arguments)]
fn hill_pixel(mats: &mut Materials, en: &EdgeNoise, c: &mut Canvas, x: i32, y: i32, px: i32, py: i32, fy: i32, hgt: i32, bp: &BiomePal, b: Biome, top: Mat, ev: f32, water: bool) {
    // Natürliche Kante zwischen zwei Ebenen (Nutzerwunsch 7.11.: deutlich räumlich statt
    // bodenartig): überhängende Graslippe mit Lichtkante, dunkler Unterschnitt, ein kurzer
    // bewachsener Hang, darunter eine Erd- und Felswand mit Gesteinsschichten, Absätzen und
    // Rissen, nach unten immer dunkler; die Normalen zeigen als steile Fläche zur Kamera.
    let t = fy as f32 / hgt as f32;
    let surf = match top {
        Mat::Hex | Mat::Marble | Mat::Cobble | Mat::Plank => if b == Biome::Fire { Mat::Ash } else { Mat::Dirt },
        m => m,
    };
    let tex = mats.get(surf, b);
    let ti = tex.idx(px.rem_euclid(TEX), py.rem_euclid(TEX));
    let base = tex.col[ti];
    let n = en.at(px * 3 + 31, py * 3 + 5);
    let n2 = en.at(px * 7, py * 7 + 7);
    let n3 = en.at(px / 2 + 913, py + 77);
    // je Spalte schwankend: Tiefe der Lippe und wie weit der Bewuchs hinabreicht
    let lip = 3.0 + (en.at(px * 2, 501) * 0.5 + 0.5) * 5.0 + ((px as f32 * 0.45).sin() * 1.2);
    let green = matches!(surf, Mat::Grass | Mat::Meadow | Mat::Moss | Mat::Snow | Mat::Sand | Mat::Ash | Mat::Dirt);
    let shoulder = lip + 5.0 + (en.at(px * 3 + 7, 733) * 0.5 + 0.5) * 12.0;
    let fyf = fy as f32;
    let (col, mut rel, up);
    if fy == 0 {
        // Abschlusslinie: trennt die obere Ebene klar von der Kante
        col = shade(base, 0.7);
        rel = 3.0;
        up = 30u8;
    } else if fyf < lip {
        // überhängende Lippe: heller Saum, der Licht fängt
        let k = fyf / lip;
        col = shade(base, 1.24 - k * 0.12);
        rel = 4.0 - k;
        up = (40.0 + k * 60.0) as u8;
    } else if fyf < lip + 2.5 {
        // Unterschnitt: tiefer Schatten unter der Lippe
        col = shade(base, 0.42);
        rel = -1.0;
        up = 230;
    } else if green && fyf < shoulder {
        // kurzer bewachsener Hang, schon deutlich dunkler als die Fläche oben
        let k = (fyf - lip) / (shoulder - lip).max(1.0);
        let mut cc = shade(base, 0.8 - k * 0.16 + n2 * 0.04);
        // Halme und Wurzeln hängen senkrecht
        if hash(px, (fy / 5) as i32, 61) % 9 == 0 {
            cc = shade(cc, 1.15);
        } else if hash(px / 2, 3, 67) % 13 == 0 && k > 0.4 {
            cc = shade(cc, 0.62);
        }
        col = cc;
        rel = 2.0 - k;
        up = (130.0 + k * 50.0) as u8;
    } else {
        // Erd- und Felswand aus unregelmäßigen Brocken (breiter als hoch, Licht von links oben,
        // dunkle Fugen), dazwischen Erde; nach unten immer dunkler
        let top_r = if green { shoulder } else { lip + 2.5 };
        let k = ((fyf - top_r) / (hgt as f32 - top_r).max(1.0)).clamp(0.0, 1.0);
        let sc = 1.0 / 17.0;
        let (wx, wy) = (px as f32 * sc, (py as f32 + n3 * 6.0) * sc * 2.0);
        let (d1, d2, gx, gy, id) = worley_grad(wx, wy, 0, 41);
        let lgt = (gx * sc * 0.7 + gy * (sc * 2.0) * 0.9) * 12.0;
        let e = d2 - d1;
        let tint = (id % 7) as f32 * 0.025 - 0.07;
        // senkrechte Regen- und Sickerspuren
        let streak = en.at(px * 5 + 3, 900).max(0.0) * 0.12 * (0.4 + k);
        let mut v = 0.6 - k * 0.32 + tint - lgt * 0.35 + n2 * 0.04 - streak;
        let mut r = 2.6 - k + (e * 5.0).min(1.6);
        let seam = e < 0.07;
        if seam {
            v = 0.12 + (1.0 - k) * 0.08;
            r = -1.0;
        }
        let mut cc = pickf(&bp.cliff, v.clamp(0.0, 1.0));
        // Erde zwischen den Brocken (oben mehr)
        if !seam && n > 0.3 && k < 0.55 {
            cc = mix(cc, pickf(&bp.path[0..4], 0.3 + n2 * 0.2), 0.4 * (1.0 - k));
        }
        // Moospolster auf den Oberseiten der Brocken in grünen Gebieten
        if green && !seam && b != Biome::Fire && b != Biome::Frost && n2 > 0.4 && lgt < -0.05 {
            cc = mix(cc, pickf(&bp.moss, 0.35 + n * 0.2), 0.55);
            r += 0.8;
        }
        // Eiszapfen unter der Lippe im Frost
        if b == Biome::Frost && k < 0.3 && hash(px, 7, 19) % 7 == 0 && (fyf - top_r) < 6.0 + (hash(px, 9, 23) % 18) as f32 {
            cc = mix(cc, hex(0xD2E4F0), 0.7);
            r += 1.2;
        }
        // Glut in manchen Fugen der Aschebucht
        if seam && hash(id as i32, 3, 31) % 6 == 0 {
            if let Some(gc) = bp.crack_glow {
                c.put(x, y, gc, 0.0);
                c.glow(x, y, gc, 0.5);
                let i = c.idx(x, y);
                c.up[i] = 220;
                c.ev[i] = ev;
                return;
            }
        }
        col = cc;
        rel = r;
        up = (190.0 + k * 45.0) as u8;
    }
    let mut col = col;
    // Fuß: Geröll und tiefe Verdeckung, am Wasser nass
    if t > 0.8 {
        let k = (t - 0.8) / 0.2;
        col = shade(col, 1.0 - k * k * 0.45);
        if hash(px / 3, py / 3, 93) % 7 == 0 && k > 0.4 {
            col = pickf(&bp.stone, 0.5 + n2 * 0.15);
            rel += 1.5;
        }
        if water {
            col = mix(col, hex(0x1A3846), k * 0.35);
        }
    }
    c.put(x, y, col, rel);
    let i = c.idx(x, y);
    c.up[i] = up;
    c.ev[i] = ev;
    if water && t > 0.92 {
        c.spec(x, y, 140);
    }
}

/// Weg zwischen den Ebenen in der Natur: festgetretene Erde im Stil des Gebiets (Schneepfad,
/// Aschepfad, Bohlen im Moor), mit Fahrrinnen und Steinen. `t` = 0 oben … 1 unten.
#[allow(clippy::too_many_arguments)]
fn path_pixel(c: &mut Canvas, x: i32, y: i32, px: i32, py: i32, en: &EdgeNoise, bp: &BiomePal, b: Biome, t: f32, ev: f32) {
    let n = en.at(px * 5, py * 5) * 0.5 + 0.5;
    let mut col = pickf(&bp.path[1..5], (0.5 + n * 0.25 - t * 0.12).clamp(0.0, 1.0));
    let mut rel = (1.0 - t) * 22.0;
    match b {
        Biome::Frost => col = mix(col, hex(0xDCE8F2), 0.45 + n * 0.2),
        Biome::Earth => {
            // Bohlenweg
            let k = py.rem_euclid(7);
            col = if k == 0 { hex(0x2A1E14) } else { pickf(&[hex(0x4A3424), hex(0x5E442E), hex(0x6E5236)], n) };
            rel += if k == 0 { -1.0 } else { 0.5 };
        }
        _ => {}
    }
    // Trittspuren und Kiesel
    if b != Biome::Earth && hash(px / 3, py / 2, 29) % 13 == 0 {
        col = shade(col, 0.88);
        rel -= 0.6;
    }
    if hash(px / 2, py / 2, 17) % 23 == 0 {
        col = pickf(&bp.stone, 0.65);
        rel += 1.2;
    }
    // gleicher Verlauf wie der Hang daneben
    col = shade(col, 1.0 - t * t * 0.22);
    c.put(x, y, col, rel);
    let i = c.idx(x, y);
    c.up[i] = 35;
    c.ev[i] = ev;
}

/// Festungsmauer der Glutwacht: Quader in versetzten Lagen, helle Deckplatten, dunkle Fugen
/// (manchmal glühend), Schießscharten und Wasserlinie am Seeufer.
#[allow(clippy::too_many_arguments)]
fn masonry_pixel(c: &mut Canvas, x: i32, y: i32, px: i32, fy: i32, hgt: i32, bp: &BiomePal, ev: f32, water: bool, fort: bool) {
    static ST: std::sync::OnceLock<Vec<Rgba>> = std::sync::OnceLock::new();
    let st = ST.get_or_init(|| pal(&[0x342E36, 0x48404C, 0x5E5562, 0x786C7C, 0x948898, 0xB4A8B2]));
    let mut v: f32;
    let mut rel: f32;
    let mut up = 255u8;
    if fy < 6 {
        // Deckplatten mit Vorsprung und Schattenkante
        v = if fy < 4 { 0.95 - fy as f32 * 0.04 } else { 0.14 };
        up = if fy < 4 { 60 } else { 230 };
        rel = 3.0;
        if px.rem_euclid(22) == 0 {
            v -= 0.25;
        }
    } else {
        let row = (fy - 6) / 9;
        let ry = (fy - 6) % 9;
        let off = if row % 2 == 0 { 0 } else { 9 };
        let bw = 18 + (hash(row, 3, 9) % 5) as i32;
        let bx = (px + off).rem_euclid(bw);
        let bk = (px + off).div_euclid(bw);
        let tint = (hash(bk, row, 41) % 100) as f32 / 100.0 * 0.16 - 0.08;
        let mortar = ry == 8 || bx == 0;
        static NZ: std::sync::OnceLock<Noise> = std::sync::OnceLock::new();
        let nz = NZ.get_or_init(|| Noise::new(4711));
        let (fxv, fyv) = (px as f32, fy as f32);
        let grain = nz.n2(fxv * 0.31, fyv * 0.31) * 0.07 + nz.n2(fxv * 0.83 + 40.0, fyv * 0.83) * 0.05;
        // abgeschlagene Ecken und Kanten, Risse quer über manche Quader
        let hb = hash(bk, row, 57);
        let corner = (bx <= 2 || bx >= bw - 2) && (ry <= 1 || ry >= 7) && hb % 3 == 0;
        let chip = !corner && (bx <= 1 || ry == 0) && nz.n2(fxv * 0.5, fyv * 0.5) > 0.42;
        let crack = hb % 5 == 1 && {
            let cx = (hb >> 8) as i32 % (bw - 6) + 3;
            (bx - cx - (ry * ((hb >> 16) as i32 % 3 - 1)) + (nz.n2(fxv * 0.6, fyv * 0.6) * 1.6) as i32).abs() == 0
        };
        if mortar {
            // Fuge zurückgesetzt; unter einem Quader im Schatten
            v = if ry == 8 { 0.08 } else { 0.12 } + grain * 0.5;
            rel = 0.0;
        } else if corner {
            v = 0.16 + grain;
            rel = 0.6;
        } else {
            // Quader mit 2 px Fase: oben/links Licht, unten/rechts Schatten, raue Oberfläche
            v = 0.5 + tint - (ry as f32 / 8.0) * 0.1 + grain;
            v += match bx {
                1 => 0.14,
                2 => 0.05,
                _ if bx == bw - 1 => -0.14,
                _ if bx == bw - 2 => -0.05,
                _ => 0.0,
            };
            v += match ry {
                0 => 0.12,
                1 => 0.04,
                7 => -0.1,
                _ => 0.0,
            };
            v += (bayer(px, fy) - 0.5) * 0.05;
            rel = 2.5 - ((bx as f32 / bw as f32) - 0.5).abs() * 2.0 + grain * 4.0;
            if chip {
                v += 0.07;
                rel -= 0.8;
            }
            if crack {
                v = 0.14;
                rel = 0.3;
            }
            if hash(px, fy / 2, 77) % 53 == 0 {
                v -= 0.18;
            }
            // Wasserläufe: senkrechte dunkle Streifen von oben
            let streak = nz.n2(fxv * 0.21, 3.7) + nz.n2(fxv * 0.05, fyv * 0.02) * 0.4;
            if streak > 0.38 {
                v -= (streak - 0.38) * 0.35;
            }
        }
        // Schießscharten in manchen Feldern
        let slit = fort && hash(px.div_euclid(64), 5, 13) % 3 == 0 && (px.rem_euclid(64) - 32).abs() <= 1 && fy > 14 && fy < hgt - 14 && (fy - 6).rem_euclid(FACE_PX) > 18;
        if slit {
            v = 0.04;
            rel = -2.0;
            // hohe Mauern: manche Scharten sind erleuchtet (Lichtinseln in der dunklen Wand)
            let lvl = (fy - 6).div_euclid(FACE_PX);
            if hgt > FACE_PX && hash(px.div_euclid(64), lvl, 29) % 2 == 0 && (fy - 6).rem_euclid(FACE_PX) < 60 {
                let gc = hex(0xF0A048);
                c.put(x, y, gc, -2.0);
                c.glow(x, y, gc, 0.9);
                let i = c.idx(x, y);
                c.up[i] = 255;
                c.ev[i] = ev;
                return;
            }
        }
        // hohe Mauern (mehrere Ebenen): Gesimse je Ebene und Strebepfeiler gliedern die Fläche
        if hgt > FACE_PX {
            let lf = fy.rem_euclid(FACE_PX);
            if fy > 8 && lf < 5 {
                // Gesims: vorspringende Platte mit Licht oben, Schatten darunter
                v = if lf < 2 { 0.84 } else if lf < 4 { 0.62 } else { 0.16 };
                rel = if lf < 4 { 3.0 } else { 0.0 };
                up = if lf < 2 { 80 } else { 255 };
                mortar_line(&mut v, px, 22);
            } else {
                let pw = 160;
                let lx = (px + 40).rem_euclid(pw);
                if lx < 16 {
                    // Strebepfeiler: links Licht, rechts Schatten, eigene Quaderfugen
                    v = if lx < 3 { 0.74 } else if lx > 12 { 0.3 } else { 0.55 } + ((fy / 13) % 2) as f32 * 0.04;
                    if fy % 13 == 0 {
                        v = 0.18;
                    }
                    rel = 3.5;
                }
            }
        }
        let t = fy as f32 / hgt as f32;
        v -= t * if hgt > FACE_PX { 0.26 } else { 0.24 };
        // unten am Wasser: Algen und nasse Streifen
        if water && hgt - fy < 40 {
            let k = 1.0 - (hgt - fy) as f32 / 40.0;
            if hash(px, (fy + px) / 6, 91) % 4 == 0 || hgt - fy < 12 {
                v -= 0.12 * k;
            }
        }
        if mortar && bx == 0 && hash(bk, row, 31) % 7 == 0 {
            if let Some(gc) = bp.crack_glow {
                c.put(x, y, gc, 0.0);
                c.glow(x, y, gc, 0.55);
                let i = c.idx(x, y);
                c.up[i] = 255;
                c.ev[i] = ev;
                return;
            }
        }
    }
    let to_bottom = hgt - fy;
    let mut col = pickf(&st, v.clamp(0.0, 1.0));
    // Moos und Flechten in feuchten, unteren Bereichen (nicht in glühenden Gebieten)
    if bp.crack_glow.is_none() && fy >= 6 && rel > 0.2 {
        static NM: std::sync::OnceLock<Noise> = std::sync::OnceLock::new();
        let nm = NM.get_or_init(|| Noise::new(8123));
        let m = nm.n2(px as f32 * 0.07, fy as f32 * 0.09) + (fy as f32 / hgt as f32) * 0.5 + nm.n2(px as f32 * 0.4, fy as f32 * 0.4) * 0.2;
        if m > 0.62 {
            let k = ((m - 0.62) * 4.0).min(1.0);
            col = mix(col, bp.moss[if m > 0.75 { 2 } else { 1 }], 0.35 + k * 0.4);
        }
    }
    if to_bottom < 12 {
        col = shade(col, 0.6 + to_bottom as f32 * 0.033);
        if water {
            col = mix(col, hex(0x1A3846), 0.45);
        }
    }
    c.put(x, y, col, rel);
    let i = c.idx(x, y);
    c.up[i] = up;
    c.ev[i] = ev;
    if water && to_bottom < 10 {
        c.spec(x, y, 160);
    }
}

/// Fugen in einer Gesimsplatte
fn mortar_line(v: &mut f32, px: i32, w: i32) {
    if px.rem_euclid(w) == 0 {
        *v -= 0.25;
    }
}

/// Treppenstufe (Festung, Ort): helle Trittkante, Trittfläche, dunkle Schattenfuge, Setzstufe;
/// Wangen an den Rändern des Laufs (`edge` = Abstand zum Rand, −1 innen), Schwellen oben und
/// unten. Klare Kontraste, damit man jeden Aufgang sofort erkennt.
#[allow(clippy::too_many_arguments)]
fn stairs_pixel(c: &mut Canvas, x: i32, y: i32, px: i32, fy: i32, hgt: i32, bp: &BiomePal, ev: f32, edge: i32) {
    let st = &bp.stone;
    let step = 8;
    let k = (fy - 4).rem_euclid(step);
    let (mut col, mut rel, mut up) = if fy < 4 {
        // Schwelle oben: breite helle Platte mit dunkler Kante darunter
        if fy == 3 { (st[0], 0.0, 230u8) } else { (shade(st[5], 1.05), 2.5, 50u8) }
    } else if fy > hgt - 5 {
        // Schwelle unten
        if fy == hgt - 4 { (st[0], 0.0, 230u8) } else { (st[4], 1.5, 60u8) }
    } else if k == 0 {
        (shade(st[5], 1.08), 2.0, 30u8) // Trittkante hell
    } else if k < 3 {
        (st[4], 1.2, 40u8) // Trittfläche
    } else if k == 3 {
        (st[0], -0.5, 240u8) // Schattenfuge unter der Kante
    } else {
        (pickf(&st[1..4], 0.42 - (k - 4) as f32 * 0.08), 0.0, 230u8) // Setzstufe
    };
    if edge >= 0 {
        // Wange: außen dunkel, innen Licht von links oben
        col = match edge {
            0 => st[0],
            1 => st[2],
            _ => if px.rem_euclid(T) < 16 { st[3] } else { st[2] },
        };
        rel = 3.0;
        up = 200;
        if (fy + px).rem_euclid(17) == 0 {
            col = shade(col, 0.8);
        }
    }
    c.put(x, y, col, rel);
    let i = c.idx(x, y);
    c.up[i] = up;
    c.ev[i] = ev;
}
