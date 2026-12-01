//! PixelLab-Insel: die wilde Insel Schädelhorn (Nr. 25) mit Boden und Requisiten aus PixelLab
//! (`sw_art::pixellab`) statt der prozeduralen Gebietskunst. Sie bleibt flach (keine
//! Hochland-Ebenen, keine Wege, kein prozeduraler Bewuchs). Jede Kachelecke bekommt ein Terrain
//! aus dem Abstand zum Wasser: Kiesstrand am Ufer, Moosgras, im Inneren Waldboden; die Kacheln
//! wählt der Boden-Bäcker danach (`art_px`), die Requisiten folgen dem Terrain.

use super::*;
use sw_art::pixellab::{FOREST, GRASS, MOSS, MUD, PGRASS, ROCK, SAND, SET_ISLE, SET_PROLOG};

/// Index der wilden Insel, die mit PixelLab-Grafik gebaut wird (Schädelhorn)
pub const PL_ISLE: usize = 25;
/// Ecke gehört nicht zur Insel
const NONE: u8 = 255;

pub struct PlIsle {
    /// Landeplatz und Herzstück (Kacheln), aus dem Inselaufbau
    pub landing: (i32, i32),
    pub heart: (i32, i32),
    /// Eckraster: erste Ecke (x0, y0), w × h Ecken
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    pub vtx: Vec<u8>,
    /// erster der beiden Bodensätze (`sw_art::pixellab::SET_*`)
    pub base: usize,
}

impl PlIsle {
    fn v(&self, vx: i32, vy: i32) -> u8 {
        let (x, y) = (vx - self.x0, vy - self.y0);
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return NONE;
        }
        self.vtx[(y * self.w + x) as usize]
    }
    /// Terrain der vier Ecken einer Kachel [NW, NE, SW, SE], wenn sie zur Insel gehört
    pub fn corners(&self, tx: i32, ty: i32) -> Option<[u8; 4]> {
        let c = [self.v(tx, ty), self.v(tx + 1, ty), self.v(tx, ty + 1), self.v(tx + 1, ty + 1)];
        (!c.contains(&NONE)).then_some(c)
    }
    /// Liegt die Kachel im Bereich der Insel?
    pub fn covers(&self, tx: i32, ty: i32) -> bool {
        tx >= self.x0 && ty >= self.y0 && tx < self.x0 + self.w - 1 && ty < self.y0 + self.h - 1
    }
}

impl World {
    /// Eckterrain aus dem Uferabstand, Materialien der Landkacheln danach (nach dem Inselaufbau,
    /// vor dem Bewuchs)
    pub(super) fn pl_ground(&mut self) {
        let Some(p) = self.pl.as_ref() else { return };
        let (landing, heart) = (p.landing, p.heart);
        let r = self.wild[PL_ISLE].r;
        let (bx0, by0, bx1, by1) = r.bbox();
        let (x0, y0) = ((bx0 - 2).max(0), (by0 - 2).max(0));
        let (x1, y1) = ((bx1 + 2).min(MW - 1), (by1 + 2).min(MH - 1));
        let (tw, th) = (x1 - x0 + 1, y1 - y0 + 1);
        let land = |w: &World, tx: i32, ty: i32| -> bool {
            inb(tx, ty) && w.zone[idx(tx, ty)] == Some(Zone::Wild) && !matches!(w.ground[idx(tx, ty)], Mat::Water | Mat::Abyss | Mat::Plank)
        };
        // Abstand jeder Kachel zum Wasser (Breitensuche, Kacheln)
        let mut dist = vec![i32::MAX; (tw * th) as usize];
        let mut q = std::collections::VecDeque::new();
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if !land(self, tx, ty) {
                    dist[((ty - y0) * tw + tx - x0) as usize] = 0;
                    q.push_back((tx, ty));
                }
            }
        }
        while let Some((x, y)) = q.pop_front() {
            let d = dist[((y - y0) * tw + x - x0) as usize];
            for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + ox, y + oy);
                if nx < x0 || ny < y0 || nx > x1 || ny > y1 {
                    continue;
                }
                let j = ((ny - y0) * tw + nx - x0) as usize;
                if dist[j] > d + 1 {
                    dist[j] = d + 1;
                    q.push_back((nx, ny));
                }
            }
        }
        let td = |tx: i32, ty: i32| -> i32 {
            if tx < x0 || ty < y0 || tx > x1 || ty > y1 {
                0
            } else {
                dist[((ty - y0) * tw + tx - x0) as usize]
            }
        };
        // Ecken: (vx, vy) liegt zwischen den Kacheln (vx-1..vx, vy-1..vy)
        let (vw, vh) = (tw + 1, th + 1);
        let mut vtx = vec![NONE; (vw * vh) as usize];
        for vy in y0..=y1 + 1 {
            for vx in x0..=x1 + 1 {
                let tiles = [(vx - 1, vy - 1), (vx, vy - 1), (vx - 1, vy), (vx, vy)];
                if !tiles.iter().any(|&(a, b)| land(self, a, b)) {
                    continue;
                }
                let d = tiles.iter().map(|&(a, b)| td(a, b)).min().unwrap_or(0);
                let n = self.nz.fbm(vx as f32 * 0.075 + 31.0, vy as f32 * 0.075 - 7.0, 3);
                let t = if d <= 2 {
                    SAND
                } else if d >= 6 && n + (d - 6) as f32 * 0.03 > 0.1 {
                    FOREST
                } else {
                    GRASS
                };
                vtx[((vy - y0) * vw + vx - x0) as usize] = t;
            }
        }
        // Sand grenzt nie direkt an Wald (dazwischen immer Gras), Landeplatz und Herzstück frei
        let snap = vtx.clone();
        let at = |vx: i32, vy: i32| -> u8 {
            let (x, y) = (vx - x0, vy - y0);
            if x < 0 || y < 0 || x >= vw || y >= vh {
                NONE
            } else {
                snap[(y * vw + x) as usize]
            }
        };
        for vy in y0..=y1 + 1 {
            for vx in x0..=x1 + 1 {
                let i = ((vy - y0) * vw + vx - x0) as usize;
                if vtx[i] != FOREST {
                    continue;
                }
                let near_sand = (-1..=1).any(|oy| (-1..=1).any(|ox| at(vx + ox, vy + oy) == SAND));
                let near_camp = [landing, heart].iter().any(|&(cx, cy)| (vx - cx).abs() <= 4 && (vy - cy).abs() <= 3);
                if near_sand || near_camp {
                    vtx[i] = GRASS;
                }
            }
        }
        let pl = PlIsle { landing, heart, x0, y0, w: vw, h: vh, vtx, base: SET_ISLE };
        // Materialien (für Seekarte, Schritte, Staub): Mehrheit der Ecken; keine Wege
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if !land(self, tx, ty) {
                    continue;
                }
                let Some(c) = pl.corners(tx, ty) else { continue };
                let n_up = |t: u8| c.iter().filter(|&&v| v == t).count();
                let i = idx(tx, ty);
                self.ground[i] = if n_up(SAND) >= 2 { Mat::Sand } else if n_up(FOREST) >= 2 { Mat::Moss } else { Mat::Grass };
                self.path[i] = false;
                self.level[i] = 0;
            }
        }
        self.pl = Some(pl);
    }

    /// Requisiten der PixelLab-Insel nach Terrain: Wrack und Ruderboot am Strand, Ladung und
    /// Schädelpfähle am Landeplatz, Ruinenbogen mit Feuerstelle im Herzen, Palmen am Strandsaum,
    /// Zypressen und tote Bäume im Gras, dichter im Waldboden, Farne, Dornbüsche, Findlinge.
    pub(super) fn pl_props(&mut self) {
        let Some(p) = self.pl.as_ref() else { return };
        let (landing, heart) = (p.landing, p.heart);
        let (x0, y0, x1, y1) = (p.x0, p.y0, p.x0 + p.w - 2, p.y0 + p.h - 2);
        let mut rng = Rng::new(25_025);
        // Terrain der Kachelmitte (Mehrheit der Ecken) und Nähe zum Strand
        let kind_at = |w: &World, tx: i32, ty: i32| -> Option<u8> {
            let c = w.pl.as_ref()?.corners(tx, ty)?;
            if matches!(w.ground[idx(tx, ty)], Mat::Water | Mat::Abyss | Mat::Plank) {
                return None;
            }
            let cnt = |t: u8| c.iter().filter(|&&v| v == t).count();
            Some(if cnt(SAND) >= 3 { SAND } else if cnt(FOREST) >= 3 { FOREST } else if cnt(SAND) > 0 { 10 } else { GRASS })
        };
        let put = |w: &mut World, kind: &str, tx: i32, ty: i32, rng: &mut Rng, jitter: bool| {
            let (x, y) = tpos(tx, ty);
            let (jx, jy) = if jitter { (rng.int(-8, 8) as f32, rng.int(-5, 5) as f32) } else { (0.0, 0.0) };
            let flip = rng.chance(0.5);
            w.prop_x(kind, x + jx, y + jy, |p| p.flip = flip);
        };
        // ---- Herzstück: Ruinenbogen, davor die Feuerstelle, ringsum Schädelpfähle
        put(self, "plRuinArch", heart.0, heart.1 - 2, &mut rng, false);
        put(self, "plFirePit", heart.0, heart.1 + 2, &mut rng, false);
        for (ox, oy) in [(-4, 1), (4, 1), (-3, 4), (3, 4)] {
            if self.free_t(heart.0 + ox, heart.1 + oy, 0) {
                put(self, "plSkullTotem", heart.0 + ox, heart.1 + oy, &mut rng, false);
            }
        }
        // ---- Landeplatz: Ladung und zwei Schädelpfähle als Warnung
        for (kind, ox, oy) in [("plCargo", -4, -2), ("plCargo", 4, -3), ("plSkullTotem", -3, 2), ("plSkullTotem", 3, 2)] {
            let (tx, ty) = (landing.0 + ox, landing.1 + oy);
            if kind_at(self, tx, ty).is_some() && self.free_t(tx, ty, 0) {
                put(self, kind, tx, ty, &mut rng, false);
            }
        }
        // ---- Strand: ein Wrackbug weit vom Landeplatz, ein Ruderboot in seiner Nähe
        let mut beach: Vec<(i32, i32)> = vec![];
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if kind_at(self, tx, ty) == Some(SAND) {
                    beach.push((tx, ty));
                }
            }
        }
        beach.sort_by_key(|&(tx, ty)| -((tx - landing.0).pow(2) + (ty - landing.1).pow(2)));
        if let Some(&(tx, ty)) = beach.iter().find(|&&(tx, ty)| self.free_t(tx, ty, 2)) {
            put(self, "plWreckBow", tx, ty, &mut rng, false);
            put(self, "plRocks", tx + 4, ty + 1, &mut rng, true);
        }
        if let Some(&(tx, ty)) = beach.iter().rev().find(|&&(tx, ty)| {
            let d = (tx - landing.0).abs().max((ty - landing.1).abs());
            (5..=12).contains(&d) && self.free_t(tx, ty, 1)
        }) {
            put(self, "plRowboat", tx, ty, &mut rng, false);
        }
        // ---- Bewuchs und Gestein nach Terrain
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Some(t) = kind_at(self, tx, ty) else { continue };
                // Lager und Landeplatz frei halten; hohe Bäume ragen nach oben ins Bild, daher
                // südlich davon mehr Abstand
                let tall_south = |a: (i32, i32), rx: i32, up: i32, down: i32| (tx - a.0).abs() <= rx && ty - a.1 >= -up && ty - a.1 <= down;
                if tall_south(landing, 5, 4, 6) || tall_south(heart, 6, 5, 8) {
                    continue;
                }
                let roll = rng.f();
                let pick: Option<&str> = match t {
                    FOREST if roll < 0.15 => Some(if rng.chance(0.62) { "plCypress" } else { "plDeadTree" }),
                    FOREST if roll < 0.26 => Some(if rng.chance(0.55) { "plFern" } else { "plThorns" }),
                    GRASS if roll < 0.03 => Some(if rng.chance(0.55) { "plCypress" } else { "plDeadTree" }),
                    GRASS if roll < 0.075 => Some(if rng.chance(0.6) { "plFern" } else { "plThorns" }),
                    GRASS if roll < 0.085 => Some("plBoulder"),
                    10 if roll < 0.045 => Some("plPalm"),
                    10 if roll < 0.06 => Some("plFern"),
                    SAND if roll < 0.018 => Some("plRocks"),
                    SAND if roll < 0.024 => Some("plBoulder"),
                    _ => None,
                };
                let Some(kind) = pick else { continue };
                let big = matches!(kind, "plCypress" | "plDeadTree" | "plPalm" | "plBoulder");
                if self.free_t(tx, ty, if big { 1 } else { 0 }) {
                    put(self, kind, tx, ty, &mut rng, true);
                }
            }
        }
    }

    /// Prolog: Boden aus PixelLab-Kacheln. La Isla Alegre bekommt den hellen Satz (Kies am Weg und
    /// an der Küste, Moosgras im Dorf und auf Lichtungen, Waldboden im Dschungel und auf den Hügeln),
    /// La Isla Oscura den dunklen (Schlamm am Strand, nackter Fels, selten Moos).
    pub(super) fn pl_prolog_ground(&mut self) -> PrologNature {
        let nat = self.prolog_nature();
        let (x0, y0, x1, y1) = PROLOG;
        let land = |w: &World, tx: i32, ty: i32| -> bool {
            inb(tx, ty) && w.zone[idx(tx, ty)] == Some(Zone::Prolog) && w.level[idx(tx, ty)] >= 1 && !matches!(w.ground[idx(tx, ty)], Mat::Water | Mat::Abyss | Mat::Plank)
        };
        let split = self.prolog_split;
        let d = Zone::Prolog.def();
        let gal = (d.cx - 61, d.cy + 31);
        let (vw, vh) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut va = vec![NONE; (vw * vh) as usize];
        let mut vo = vec![NONE; (vw * vh) as usize];
        for vy in y0..=y1 {
            for vx in x0..=x1 {
                let tiles = [(vx - 1, vy - 1), (vx, vy - 1), (vx - 1, vy), (vx, vy)];
                if !tiles.iter().any(|&(a, b)| land(self, a, b)) {
                    continue;
                }
                let m = |f: fn(&PrologNature, i32, i32) -> i32| tiles.iter().map(|&(a, b)| f(&nat, a, b)).min().unwrap_or(0);
                let (edge, creek, trail) = (m(PrologNature::edge), m(PrologNature::creek), m(PrologNature::trail));
                let n1 = self.nz.fbm(vx as f32 * 0.06 + 11.0, vy as f32 * 0.06 - 4.0, 3);
                let n2 = self.nz.fbm(vx as f32 * 0.13 - 7.0, vy as f32 * 0.13 + 2.0, 2);
                let i = ((vy - y0) * vw + vx - x0) as usize;
                if ((vx * TS) as f32) < split {
                    let hill = tiles.iter().any(|&(a, b)| inb(a, b) && self.level[idx(a, b)] >= 2);
                    let town = self.prolog_village_at(vx, vy);
                    let gd = ((vx - gal.0) as f32).hypot((vy - gal.1) as f32);
                    va[i] = if trail == 0 || (town && trail <= 1 && n2 > 0.15) {
                        SAND
                    } else if town {
                        if n1 > 0.38 && trail > 2 { FOREST } else { GRASS }
                    } else if edge <= 1 && n2 > -0.1 {
                        sw_art::wald::G_SAND
                    } else if hill || (trail > 2 && edge > 2 && creek > 1 && gd > 7.0 && n1 > -0.25) {
                        FOREST
                    } else {
                        GRASS
                    };
                } else {
                    let beach = tiles.iter().any(|&(a, b)| inb(a, b) && self.level[idx(a, b)] == 1);
                    vo[i] = if beach {
                        if trail <= 1 || n2 > 0.25 { ROCK } else { MUD }
                    } else if trail <= 1 || edge <= 2 {
                        ROCK
                    } else if n2 < -0.18 {
                        MUD
                    } else if n1 < -0.4 && trail > 2 && edge > 3 && !nat.arena(vx, vy) {
                        MOSS
                    } else {
                        ROCK
                    };
                }
            }
        }
        // höchstens eine Stufe Unterschied zu jedem Nachbarn (nur absenken)
        // (nur Oscura: der Waldstil von Alegre mischt seine Bodenarten selbst)
        for vtx in [&mut vo] {
            loop {
                let mut changed = false;
                for vy in 0..vh {
                    for vx in 0..vw {
                        let i = (vy * vw + vx) as usize;
                        if vtx[i] == NONE {
                            continue;
                        }
                        let mut lo = vtx[i];
                        for (ox, oy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                            let (nx, ny) = (vx + ox, vy + oy);
                            if nx < 0 || ny < 0 || nx >= vw || ny >= vh {
                                continue;
                            }
                            let v = vtx[(ny * vw + nx) as usize];
                            if v != NONE {
                                lo = lo.min(v);
                            }
                        }
                        if vtx[i] > lo + 1 {
                            vtx[i] = lo + 1;
                            changed = true;
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        let pla = PlIsle { landing: (0, 0), heart: (0, 0), x0, y0, w: vw, h: vh, vtx: va, base: SET_ISLE };
        let plp = PlIsle { landing: (0, 0), heart: (0, 0), x0, y0, w: vw, h: vh, vtx: vo, base: SET_PROLOG };
        // Materialien (Schritte, Staub): Mehrheit der Ecken
        for ty in y0..y1 {
            for tx in x0..x1 {
                if !land(self, tx, ty) {
                    continue;
                }
                if let Some(c) = pla.corners(tx, ty) {
                    let cnt = |t: u8| c.iter().filter(|&&v| v == t).count();
                    self.ground[idx(tx, ty)] = if cnt(sw_art::wald::G_PATH) >= 2 { Mat::Dirt } else if cnt(sw_art::wald::G_SAND) >= 2 { Mat::Sand } else { Mat::Grass };
                } else if let Some(c) = plp.corners(tx, ty) {
                    let cnt = |t: u8| c.iter().filter(|&&v| v == t).count();
                    self.ground[idx(tx, ty)] = if cnt(MUD) >= 2 {
                        Mat::Mud
                    } else if cnt(PGRASS) >= 2 {
                        Mat::Grass
                    } else if cnt(MOSS) >= 2 {
                        Mat::Moss
                    } else {
                        Mat::Rock
                    };
                }
            }
        }
        self.pla = Some(pla);
        self.plp = Some(plp);
        nat
    }

    /// Abstandsfelder für die Gestaltung: Rand der Platte, Fluss, Wege; Reviere der Spinne
    fn prolog_nature(&self) -> PrologNature {
        let (x0, y0, x1, y1) = PROLOG;
        let (tw, th) = (x1 - x0 + 1, y1 - y0 + 1);
        let plate = |tx: i32, ty: i32| inb(tx, ty) && self.zone[idx(tx, ty)] == Some(Zone::Prolog) && self.level[idx(tx, ty)] >= 1;
        let creek = |tx: i32, ty: i32| plate(tx, ty) && self.ground[idx(tx, ty)] == Mat::Water;
        let edge = bfs(x0, y0, tw, th, |tx, ty| !plate(tx, ty) || self.ground[idx(tx, ty)] == Mat::Abyss);
        let creek = bfs(x0, y0, tw, th, creek);
        // Wege (aus `prolog_roads`): im Dorf gerade Gassen, draußen leicht geschlängelt
        let lines = self.prolog_roads();
        let mut mask = vec![false; (tw * th) as usize];
        for (k, (pts, rad)) in lines.iter().enumerate() {
            let mut s = 0.0f32;
            for w in pts.windows(2) {
                let ((ax, ay), (bx, by)) = (w[0], w[1]);
                let len = (bx - ax).hypot(by - ay).max(0.01);
                let n = (len * 3.0).ceil() as i32;
                for j in 0..=n {
                    let u = j as f32 / n as f32;
                    let (mut x, mut y) = (ax + (bx - ax) * u, ay + (by - ay) * u);
                    let calm = if self.prolog_village_at(x as i32, y as i32) { 0.3 } else { 1.0 };
                    let wob = ((s * 0.31 + k as f32 * 1.7).sin() * 1.0 + (s * 0.83 + k as f32).sin() * 0.5) * calm;
                    x += -(by - ay) / len * wob;
                    y += (bx - ax) / len * wob;
                    s += len / n as f32;
                    let r = (*rad).ceil() as i32 + 1;
                    for oy in -r..=r {
                        for ox in -r..=r {
                            let (tx, ty) = (x.round() as i32 + ox, y.round() as i32 + oy);
                            if (tx as f32 - x).hypot(ty as f32 - y) <= *rad && tx >= x0 && ty >= y0 && tx <= x1 && ty <= y1 {
                                mask[((ty - y0) * tw + tx - x0) as usize] = true;
                            }
                        }
                    }
                }
            }
        }
        let trail = bfs(x0, y0, tw, th, |tx, ty| mask[((ty - y0) * tw + tx - x0) as usize]);
        let ts = TS as f32;
        let arenas = ["prolog", "prolog2"].iter().filter_map(|k| self.arenas.get(k)).map(|a| (a.x / ts, a.y / ts, a.r / ts + 1.5, a.ry / ts + 1.5)).collect();
        PrologNature { x0, y0, tw, th, edge, creek, trail, arenas }
    }

    /// Prolog: natürlicher Bewuchs. La Isla Alegre: dichter Dschungel aus Palmen (an der Küste) und
    /// Laubbäumen (landeinwärts, auf den Hügeln am dichtesten) in Gruppen, Farn und Gras darunter,
    /// Weiden und Schilf am Fluss; im Dorf nur ein paar Gartenbäume und Blumen. La Isla Oscura: wenige
    /// tote Bäume in Gruppen, verwelktes Gras, Dornen, Geröll an Klippe und Schlund. Wege, Plätze,
    /// Häuser, die Mauer und die Reviere der Spinne bleiben frei.
    pub(super) fn pl_prolog_props(&mut self, nat: &PrologNature) {
        let (x0, y0, x1, y1) = PROLOG;
        let split = self.prolog_split;
        let d = Zone::Prolog.def();
        let (cx, cy) = (d.cx, d.cy);
        let gal = (cx - 61, cy + 31);
        let wr = (cx + PROLOG_WRECKS.0, cy + PROLOG_WRECKS.1);
        let mut rng = Rng::new(9_977_031);
        // schon Gesetztes (Häuser als Rechteck, alles andere als Kreis), Figuren, Fundstücke, Tür
        let mut placed: Vec<(f32, f32, f32)> = vec![];
        let mut rects: Vec<(f32, f32, f32, f32)> = vec![];
        for pr in &self.props {
            if pr.hidden || !self.in_prolog(pr.x, pr.y) {
                continue;
            }
            match self.info(&pr.kind) {
                Some(inf) if inf.big.is_some() => {
                    let (w, h) = inf.big.unwrap_or((0.0, 0.0));
                    rects.push((pr.x - w / 2.0 - 10.0, pr.y - h - 4.0, pr.x + w / 2.0 + 10.0, pr.y + 22.0));
                }
                Some(inf) => placed.push((pr.x, pr.y, inf.circle.max(inf.boxc.0).max(inf.boxc.1).max(10.0) + 6.0)),
                None => placed.push((pr.x, pr.y, 16.0)),
            }
        }
        for n in &self.npcs {
            if self.in_prolog(n.x, n.y) {
                placed.push((n.x, n.y, 28.0));
            }
        }
        for w in &self.walkers {
            for &(x, y) in &w.pts {
                if self.in_prolog(x, y) {
                    placed.push((x, y, 24.0));
                }
            }
        }
        for it in &self.items {
            if self.in_prolog(it.x, it.y) {
                placed.push((it.x, it.y, 24.0));
            }
        }
        for dr in &self.doors {
            placed.push((dr.out.0, dr.out.1, 40.0));
        }
        let walls = self.walls.clone();
        let near_wall = |x: f32, y: f32, r: f32| {
            walls.iter().any(|&(ax, ay, bx, by, hw)| {
                let (vx, vy) = (bx - ax, by - ay);
                let t = (((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy).max(1e-3)).clamp(0.0, 1.0);
                (x - ax - vx * t).hypot(y - ay - vy * t) < hw + r
            })
        };
        // Insel und Terrain der Kachel (niedrigste Ecke) bzw. None, wo nichts wachsen soll
        let terr = |w: &World, tx: i32, ty: i32| -> Option<(bool, u8)> {
            if !inb(tx, ty) || w.level[idx(tx, ty)] < 1 || matches!(w.ground[idx(tx, ty)], Mat::Water | Mat::Plank | Mat::Abyss) || nat.arena(tx, ty) {
                return None;
            }
            if ((tx - wr.0) as f32).hypot((ty - wr.1) as f32) < 7.0 || near_wall((tx * TS + 16) as f32, (ty * TS + 16) as f32, 30.0) {
                return None;
            }
            if let Some(c) = w.pla.as_ref().and_then(|p| p.corners(tx, ty)) {
                return Some((true, c.iter().copied().min().unwrap_or(0)));
            }
            w.plp.as_ref().and_then(|p| p.corners(tx, ty)).map(|c| (false, c.iter().copied().min().unwrap_or(0)))
        };
        let room = |placed: &Vec<(f32, f32, f32)>, rects: &Vec<(f32, f32, f32, f32)>, x: f32, y: f32, r: f32| {
            placed.iter().all(|&(px, py, pr)| (px - x).hypot((py - y) * 1.4) >= pr + r) && rects.iter().all(|&(a, b, c, d)| x < a - r * 0.5 || x > c + r * 0.5 || y < b || y > d)
        };
        let put = |w: &mut World, placed: &mut Vec<(f32, f32, f32)>, kind: &str, x: f32, y: f32, r: f32, flip: bool| {
            w.prop_x(kind, x, y, |p| p.flip = flip);
            placed.push((x, y, r));
        };
        let at = |tx: f32, ty: f32| (tx * TS as f32, ty * TS as f32);
        // ---- Baumgruppen: Kandidaten nach Wuchsgunst (Alegre: abseits von Weg, Dorf und Galgenplatz,
        // auf den Hügeln und am Fluss am dichtesten; Oscura: wenige im Windschatten)
        let mut cand: Vec<(f32, i32, i32)> = vec![];
        for ty in y0..y1 {
            for tx in x0..x1 {
                let Some((alegre, _)) = terr(self, tx, ty) else { continue };
                if nat.trail(tx, ty) < 3 || nat.edge(tx, ty) < 2 {
                    continue;
                }
                let town = self.prolog_village_at(tx, ty);
                let mut score = self.nz.fbm(tx as f32 * 0.09 + 3.0, ty as f32 * 0.09 + 8.0, 2) * 0.6 + rng.f() * 0.25;
                if alegre {
                    if town {
                        score -= 0.6;
                    }
                    if self.level[idx(tx, ty)] >= 2 {
                        score += 0.5;
                    }
                    if (2..=6).contains(&nat.creek(tx, ty)) {
                        score += 0.3;
                    }
                    if ((tx - gal.0) as f32).hypot((ty - gal.1) as f32) < 9.0 {
                        score -= 1.0;
                    }
                } else if nat.edge(tx, ty) < 5 {
                    score -= 0.4;
                }
                cand.push((score, tx, ty));
            }
        }
        cand.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut groves: Vec<(i32, i32, bool)> = vec![];
        let (mut n_town, mut n_dark) = (0, 0);
        for &(_, tx, ty) in &cand {
            let alegre = ((tx * TS) as f32) < split;
            let town = alegre && self.prolog_village_at(tx, ty);
            if (town && n_town >= 3) || (!alegre && n_dark >= 7) {
                continue;
            }
            let gap = if !alegre { 11.0 } else if town { 8.0 } else { 4.6 };
            if groves.iter().all(|&(gx, gy, _)| ((gx - tx) as f32).hypot((gy - ty) as f32) >= gap) {
                groves.push((tx, ty, alegre));
                if town {
                    n_town += 1;
                }
                if !alegre {
                    n_dark += 1;
                }
            }
            if groves.len() > 150 {
                break;
            }
        }
        let mut n_trees = 0;
        for &(gx, gy, alegre) in &groves {
            let town = alegre && self.prolog_village_at(gx, gy);
            let coast = nat.edge(gx, gy) <= 7;
            let want = if town { 1 } else if alegre { rng.int(2, 4) } else { rng.int(2, 3) };
            let mut n = 0;
            for _ in 0..want * 6 {
                if n >= want {
                    break;
                }
                let (a, r) = (rng.f() * std::f32::consts::TAU, rng.f().sqrt() * if alegre { 2.6 } else { 3.2 });
                let (fx, fy) = (gx as f32 + 0.5 + a.cos() * r, gy as f32 + 0.5 + a.sin() * r * 0.8);
                let (tx, ty) = (fx.floor() as i32, fy.floor() as i32);
                if terr(self, tx, ty).is_none() || nat.trail(tx, ty) < 2 || !self.free_t(tx, ty, 0) {
                    continue;
                }
                let (x, y) = at(fx, fy);
                if !room(&placed, &rects, x, y, 26.0) {
                    continue;
                }
                let roll = rng.f();
                // Waldstil nach dem Video: Palmen an der Küste, Birken am Fluss, sonst Eichen mit
                // Herbstgold, dunkle Bäume und Herbstbäume; auf Oscura tote, aschgraue Bäume
                let kind = if alegre {
                    if (coast && roll < 0.7) || roll < 0.08 {
                        ["wPalm0", "wPalm1"][(roll * 100.0) as usize % 2]
                    } else if (2..=5).contains(&nat.creek(tx, ty)) && roll < 0.5 {
                        ["wBirch0", "wBirch1"][(roll * 100.0) as usize % 2]
                    } else if roll < 0.42 {
                        ["wOak0", "wOak1", "wOak2"][(roll * 100.0) as usize % 3]
                    } else if roll < 0.62 {
                        ["wDark0", "wDark1"][(roll * 100.0) as usize % 2]
                    } else if roll < 0.8 {
                        ["wAutumn0", "wAutumn1"][(roll * 100.0) as usize % 2]
                    } else if roll < 0.9 {
                        ["wBirch0", "wBirch1"][(roll * 100.0) as usize % 2]
                    } else {
                        ["wBush0", "wBush1", "wBush2", "wBush3"][(roll * 100.0) as usize % 4]
                    }
                } else if roll < 0.4 {
                    "wDeadOak0"
                } else if roll < 0.8 {
                    "wDeadPine0"
                } else {
                    "plGhostTree"
                };
                let flip = rng.chance(0.5);
                put(self, &mut placed, kind, x, y, 26.0, flip);
                n += 1;
                n_trees += 1;
            }
            // Unterholz: Farn, Gras, Blumen (Alegre) bzw. Verwelktes, Dornen, dunkler Farn (Oscura)
            let under = if town { rng.int(1, 3) } else if alegre { rng.int(5, 9) } else { rng.int(4, 8) };
            for _ in 0..under {
                let (a, r) = (rng.f() * std::f32::consts::TAU, 1.2 + rng.f() * 3.4);
                let (fx, fy) = (gx as f32 + 0.5 + a.cos() * r, gy as f32 + 0.5 + a.sin() * r * 0.8);
                let (tx, ty) = (fx.floor() as i32, fy.floor() as i32);
                if terr(self, tx, ty).is_none() || nat.trail(tx, ty) < 2 {
                    continue;
                }
                let (x, y) = at(fx, fy);
                let roll = rng.f();
                let (kind, rad) = if alegre {
                    if roll < 0.3 { ("wFern0", 13.0) } else if roll < 0.55 { (["wBush0", "wBush1", "wBush2", "wBush3"][(roll * 1000.0) as usize % 4], 22.0) } else if roll < 0.85 { (["wTuft0", "wTuft1"][(roll * 1000.0) as usize % 2], 10.0) } else { (["wFlower0", "wFlower1", "wFlower2"][(roll * 1000.0) as usize % 3], 10.0) }
                } else if roll < 0.4 {
                    ("wTuftDead", 10.0)
                } else if roll < 0.62 {
                    ("plThorns", 13.0)
                } else if roll < 0.85 {
                    ("wFern1", 13.0)
                } else {
                    ("plMushrooms", 10.0)
                };
                if room(&placed, &rects, x, y, rad) {
                    let flip = rng.chance(0.5);
                    put(self, &mut placed, kind, x, y, rad, flip);
                }
            }
        }
        // ---- Schilf und Gras an beiden Ufern des Flusses
        for ty in y0..y1 {
            for tx in x0..x1 {
                if nat.creek(tx, ty) != 1 || terr(self, tx, ty).is_none() || nat.trail(tx, ty) < 2 {
                    continue;
                }
                let roll = rng.f();
                if roll > 0.4 {
                    continue;
                }
                let (x, y) = at(tx as f32 + 0.3 + rng.f() * 0.4, ty as f32 + 0.3 + rng.f() * 0.4);
                let (kind, rad) = if roll < 0.3 { (["wCattail0", "wCattail1"][(roll * 1000.0) as usize % 2], 11.0) } else { (["wTuft0", "wTuft1"][(roll * 1000.0) as usize % 2], 10.0) };
                if room(&placed, &rects, x, y, rad) {
                    let flip = rng.chance(0.5);
                    put(self, &mut placed, kind, x, y, rad, flip);
                }
            }
        }
        // ---- Büschel in Flecken: Alegre grün (im Dorf an Mauern und Häusern), Oscura verwelkt
        for ty in y0..y1 {
            for tx in x0..x1 {
                let Some((alegre, t)) = terr(self, tx, ty) else { continue };
                if nat.trail(tx, ty) < 2 {
                    continue;
                }
                let patch = self.nz.fbm(tx as f32 * 0.17 - 2.0, ty as f32 * 0.17 + 5.0, 2);
                let pr = if alegre {
                    if t == SAND { 0.02 } else if self.prolog_village_at(tx, ty) { 0.05 } else { 0.07 + patch.max(0.0) * 0.25 }
                } else if patch > 0.24 {
                    0.25
                } else {
                    0.0
                };
                if rng.f() > pr {
                    continue;
                }
                let (x, y) = at(tx as f32 + rng.f(), ty as f32 + rng.f());
                let (kind, rad) = if alegre {
                    if patch > 0.4 && rng.chance(0.25) { (["wFlower0", "wFlower1", "wFlower2"][rng.int(0, 2) as usize], 10.0) } else if rng.chance(0.2) { ("wFern0", 13.0) } else { (["wTuft0", "wTuft1"][rng.int(0, 1) as usize], 10.0) }
                } else if patch > 0.48 && rng.chance(0.18) {
                    ("plFlowersGhost", 10.0)
                } else {
                    ("wTuftDead", 10.0)
                };
                if room(&placed, &rects, x, y, rad) {
                    let flip = rng.chance(0.5);
                    put(self, &mut placed, kind, x, y, rad, flip);
                }
            }
        }
        // ---- Felsbrocken an Klippe und Schlund (Oscura dicht, Alegre an der Küste vereinzelt)
        let mut rocks: Vec<(i32, i32)> = vec![];
        for ty in y0..y1 {
            for tx in x0..x1 {
                let Some((alegre, _)) = terr(self, tx, ty) else { continue };
                let chance = if alegre { 0.02 } else { 0.1 };
                if nat.edge(tx, ty) > 4 || nat.trail(tx, ty) < 3 || rng.f() > chance {
                    continue;
                }
                let gap = if alegre { 10.0 } else { 6.0 };
                if rocks.iter().any(|&(rx, ry)| ((rx - tx) as f32).hypot((ry - ty) as f32) < gap) || !self.free_t(tx, ty, 1) {
                    continue;
                }
                let (x, y) = at(tx as f32 + 0.5, ty as f32 + 0.5);
                if !room(&placed, &rects, x, y, 26.0) {
                    continue;
                }
                rocks.push((tx, ty));
                let flip = rng.chance(0.5);
                put(self, &mut placed, if alegre { if rng.chance(0.4) { "plDriftwood" } else if rng.chance(0.5) { "wRock0" } else { "wRock1" } } else if rng.chance(0.6) { "wRock2" } else { "plRocksP" }, x, y, 26.0, flip);
                for _ in 0..rng.int(1, 3) {
                    let (ox, oy) = (rng.range(-1.6, 1.6), rng.range(-1.0, 1.2));
                    let (x2, y2) = (x + ox * TS as f32, y + oy * TS as f32);
                    let (t2x, t2y) = ((x2 / TS as f32) as i32, (y2 / TS as f32) as i32);
                    if terr(self, t2x, t2y).is_some() && room(&placed, &rects, x2, y2, 12.0) {
                        let flip = rng.chance(0.5);
                        put(self, &mut placed, if alegre { "wTuft0" } else { "plRocks" }, x2, y2, 12.0, flip);
                    }
                }
            }
        }
        // ---- Seerosen auf dem Fluss und dem Quellteich (nah am Ufer), bemooste Steine am Ufer
        let mut lilies = 0;
        for ty in y0..y1 {
            for tx in x0..x1 {
                let i = idx(tx, ty);
                if self.ground[i] != Mat::Water || self.level[i] != 1 || ((tx * TS) as f32) >= split {
                    continue;
                }
                let bank = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(ox, oy)| inb(tx + ox, ty + oy) && self.ground[idx(tx + ox, ty + oy)] != Mat::Water);
                if !bank || rng.f() > 0.16 || self.bridges.iter().any(|b| b.on((tx * TS + 16) as f32, (ty * TS + 16) as f32, -40.0)) {
                    continue;
                }
                let (x, y) = at(tx as f32 + 0.25 + rng.f() * 0.5, ty as f32 + 0.3 + rng.f() * 0.4);
                if room(&placed, &rects, x, y, 10.0) && !near_wall(x, y, 20.0) {
                    let kind = ["wLily0", "wLily1", "wLily2"][rng.int(0, 2) as usize];
                    let flip = rng.chance(0.5);
                    put(self, &mut placed, kind, x, y, 10.0, flip);
                    lilies += 1;
                }
            }
        }
        bevy::log::info!("Prolog-Bewuchs: {} Baumgruppen, {} Bäume, {} Pflanzen und Steine, {} Felsgruppen, {} Seerosen", groves.len(), n_trees, placed.len(), rocks.len(), lilies);
    }
}

/// Abstandsfelder des Prologs (Kacheln) für Boden und Bewuchs
pub struct PrologNature {
    x0: i32,
    y0: i32,
    tw: i32,
    th: i32,
    edge: Vec<i32>,
    creek: Vec<i32>,
    trail: Vec<i32>,
    /// Reviere der Spinne an den Brückenköpfen (Kacheln: Mitte, Halbachsen) – bleiben frei
    arenas: Vec<(f32, f32, f32, f32)>,
}

impl PrologNature {
    fn get(&self, f: &[i32], tx: i32, ty: i32) -> i32 {
        let (x, y) = (tx - self.x0, ty - self.y0);
        if x < 0 || y < 0 || x >= self.tw || y >= self.th {
            0
        } else {
            f[(y * self.tw + x) as usize]
        }
    }
    /// Abstand zum Rand der Platte (Meer, Abgrund)
    pub fn edge(&self, tx: i32, ty: i32) -> i32 {
        self.get(&self.edge, tx, ty)
    }
    /// Abstand zum Fluss (Wasser auf der Platte)
    pub fn creek(&self, tx: i32, ty: i32) -> i32 {
        self.get(&self.creek, tx, ty)
    }
    /// Abstand zu den Pfaden
    pub fn trail(&self, tx: i32, ty: i32) -> i32 {
        self.get(&self.trail, tx, ty)
    }
    /// in einem Revier der Spinne (vor den Brückenköpfen)?
    pub fn arena(&self, tx: i32, ty: i32) -> bool {
        self.arenas.iter().any(|&(ax, ay, rx, ry)| ((tx as f32 + 0.5 - ax) / rx).powi(2) + ((ty as f32 + 0.5 - ay) / ry).powi(2) < 1.0)
    }
}

/// Breitensuche: Abstand (Kacheln, 4er-Nachbarschaft) jeder Kachel im Rechteck zur nächsten
/// Startkachel
fn bfs(x0: i32, y0: i32, tw: i32, th: i32, seed: impl Fn(i32, i32) -> bool) -> Vec<i32> {
    let mut d = vec![i32::MAX / 2; (tw * th) as usize];
    let mut q = std::collections::VecDeque::new();
    for y in 0..th {
        for x in 0..tw {
            if seed(x0 + x, y0 + y) {
                d[(y * tw + x) as usize] = 0;
                q.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = q.pop_front() {
        let dv = d[(y * tw + x) as usize];
        for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + ox, y + oy);
            if nx < 0 || ny < 0 || nx >= tw || ny >= th {
                continue;
            }
            let j = (ny * tw + nx) as usize;
            if d[j] > dv + 1 {
                d[j] = dv + 1;
                q.push_back((nx, ny));
            }
        }
    }
    d
}
