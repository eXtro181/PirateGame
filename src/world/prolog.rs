//! Prolog – das Startgebiet nach der Karte des Nutzers (30.11.). Links **La Isla Alegre** im
//! blauen Meer: eine Dschungelinsel mit erdigen Klippen, im Norden zwei Hügel, dazwischen die Quelle
//! des Flusses. In der Mitte liegt das Dorf **Stillwasser** hinter einer achteckigen Stadtmauer: im
//! Nordbogen fließt der Fluss hinein, schlängelt sich durchs Dorf (Flussbrücke – dort verschwand
//! Lene), verlässt es im Südwestbogen und stürzt als Wasserfall ins Meer; das Haupttor unten rechts
//! ist das Galgentor (Jesko hält es). Im Dorf: die Kneipe „Zur Letzten Flut“, Hütten mit roten
//! Dächern, der Platz mit Brunnen und Totenglocke. Draußen: der rot-weiße Leuchtturm auf der
//! Ostspitze, vor dem Tor der Galgenplatz (Gehenkter, Rastfeuer), im Südosten die Stege mit
//! Fischerbooten und dem Fährmann. Rechts **La Isla Oscura** im schwarzen Wasser: graue Felsinsel mit
//! hohen Klippen, der dunkle Leuchtturm auf der Nordwestspitze, westlich davor das Geisterschiff, im
//! Norden ein Strand mit zwei Stegen, in der Mitte der runde **Schlund** mit einer schrägen Brücke
//! (Südwest → Nordost) und der runden Plattform, auf der der Sarg zwischen drei Fackeln steht – unter
//! der Brücke krabbelt die Spinne. Treppen gibt es nur auf den Wegen (`prolog_finish`).
//! Koordinaten hier: Kacheln relativ zur Mitte des Prologs, ganze Zahl = Kachelmitte.

use super::*;
use std::f32::consts::{FRAC_1_SQRT_2, PI};
use sw_art::alegre as al;

/// La Isla Alegre (Mitte, Halbachsen), Ostspitze für den Leuchtturm und Hafengrund im Südosten
const IA: (f32, f32, f32, f32) = (-56.0, 6.0, 36.0, 40.0);
const HEADLAND: (f32, f32, f32, f32) = (-21.0, -2.5, 11.5, 5.5);
const DOCKS: (f32, f32, f32, f32) = (-34.0, 35.5, 13.0, 5.0);
/// zwei Dschungelhügel im Norden (Mitte, Halbachsen); dazwischen das Quelltal
const HILLS: [(f32, f32, f32, f32); 2] = [(-69.0, -23.0, 10.0, 8.0), (-44.0, -25.0, 9.0, 7.0)];
/// Mitte der Stadtmauer; Kantenlänge des Achtecks = sieben lange Mauerstücke
const TOWN: (f32, f32) = (-58.5, 6.5);
const TOWN_EDGE: f32 = 7.0 * al::WALL_LEN_H;
/// Fluss: Quellteich → Nordbogen → S-Kurve durchs Dorf (Lenes Brücke) → Südwestbogen → Meer
const RIVER: [(f32, f32); 15] = [
    (-56.5, -28.0),
    (-57.0, -22.0),
    (-57.5, -16.0),
    (-57.5, -10.4),
    (-58.0, -5.0),
    (-60.5, 0.5),
    (-63.0, 6.0),
    (-64.5, 11.0),
    (-67.0, 15.3),
    (-70.45, 18.45),
    (-73.5, 21.5),
    (-77.0, 26.0),
    (-79.5, 31.0),
    (-81.0, 37.0),
    (-82.0, 46.0),
];
const RIVER_HW: f32 = 1.4;
/// Kneipe (Fuß der Requisite), Dorfplatz (Mitte), Lenes Brücke (Bezug)
const TAVERN: (i32, i32) = (-50, -4);
const SQUARE: (i32, i32) = (-49, 3);
const LENE: (f32, f32) = (-60.5, 0.5);
/// Stege (erste Spalte, bis Zeile): Alegre im Südosten (der östliche = Fährsteg), Oscura im Norden
/// (der westliche = Anleger der Fähre); zwei Kacheln breit, auf Meereshöhe
const IA_PIERS: [(i32, i32); 3] = [(-41, 47), (-34, 47), (-27, 47)];
const IO_PIERS: [(i32, i32); 2] = [(44, -37), (60, -36)];
/// Galgenplatz (Galgen), Rastfeuer, Leuchtturm von Alegre
const GALLOWS: (i32, i32) = (-61, 31);
const REST: (i32, i32) = (-47, 30);
const LIGHT_A: (i32, i32) = (-14, -3);
/// La Isla Oscura (Mitte, Halbachsen), Nordstrand (Zeile, Spalten), Schlund (Mitte, Radius),
/// dunkler Leuchtturm, Lenes Kokon
const IO: (f32, f32, f32, f32) = (54.0, 4.0, 34.0, 36.0);
const BEACH: (f32, f32, f32) = (-23.0, 34.0, 74.0);
const HOLE: (f32, f32, f32) = (56.0, 12.0, 14.0);
const LIGHT_O: (i32, i32) = (29, -24);
const COCOON: (i32, i32) = (36, 14);

/// Tile (Kachelmitte relativ) → Weltpixel
fn tp(x: f32, y: f32) -> (f32, f32) {
    let d = Zone::Prolog.def();
    ((d.cx as f32 + x) * TS as f32 + 16.0, (d.cy as f32 + y) * TS as f32 + 16.0)
}

/// Abstand eines Punktes zu einer Polylinie
fn poly_dist(pts: &[(f32, f32)], x: f32, y: f32) -> f32 {
    pts.windows(2)
        .map(|w| {
            let ((ax, ay), (bx, by)) = (w[0], w[1]);
            let (vx, vy) = (bx - ax, by - ay);
            let t = (((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy).max(1e-4)).clamp(0.0, 1.0);
            (x - ax - vx * t).hypot(y - ay - vy * t)
        })
        .fold(f32::MAX, f32::min)
}

/// Ecken der Stadtmauer (px, im Uhrzeigersinn ab der Westecke der Nordmauer): Achteck mit
/// waagrechten und senkrechten Seiten
pub fn town_corners() -> Vec<(f32, f32)> {
    let (tx, ty) = tp(TOWN.0, TOWN.1);
    let r = TOWN_EDGE / (2.0 * (PI / 8.0).sin());
    (0..8)
        .map(|k| {
            let a = (-112.5 + 45.0 * k as f32).to_radians();
            (tx + r * a.cos(), ty + r * a.sin())
        })
        .collect()
}

impl World {
    /// Wege (Halbbreite in Kacheln): 0 Kneipe → Platz → Hauptgasse → Galgentor → Galgenplatz →
    /// Stege → Fährsteg, 1 Gasse über Lenes Brücke ins Westviertel, 2 Ufergasse nach Norden,
    /// 3 Leuchtturmweg, 4 Oscura: Anleger → Strand → Plateau → Brückenkopf Nordost, 5 Randweg um den
    /// Schlund zum Brückenkopf Südwest, 6 zum dunklen Leuchtturm, 7 zu Lenes Kokon, 8/9 auf die
    /// übrigen Stege von Alegre, 10 zum Oststeg von Oscura. Kacheln absolut.
    pub(super) fn prolog_roads(&self) -> Vec<(Vec<(f32, f32)>, f32)> {
        let d = Zone::Prolog.def();
        let (fx, fy) = (d.cx as f32, d.cy as f32);
        let p = |v: &[(f32, f32)]| v.iter().map(|&(x, y)| (fx + x, fy + y)).collect::<Vec<_>>();
        vec![
            (
                p(&[
                    (-50.0, -2.5), (-49.5, 2.0), (-50.0, 8.0), (-51.5, 13.5), (-53.5, 18.5), (-54.5, 23.4), (-54.5, 27.0), (-53.0, 31.0), (-48.0, 34.5), (-41.0, 37.0), (-34.0, 37.5),
                    (-28.0, 38.0), (-26.5, 41.0), (-26.5, 45.0),
                ]),
                1.3,
            ),
            (p(&[(-51.5, 2.5), (-56.0, 1.5), (-62.0, 0.5), (-67.0, 1.5), (-70.0, 5.0)]), 1.0),
            (p(&[(-52.0, 0.0), (-54.5, -4.5), (-55.5, -8.0)]), 0.9),
            (p(&[(-54.5, 27.0), (-47.0, 27.5), (-39.0, 26.0), (-32.0, 21.0), (-27.0, 13.0), (-24.0, 5.0), (-19.0, -0.5), (-15.5, -1.5)]), 1.0),
            (p(&[(44.5, -35.0), (44.5, -27.0), (45.5, -23.0), (48.0, -18.5), (55.0, -14.0), (62.0, -10.0), (67.0, -6.0), (69.5, -2.5)]), 1.3),
            (p(&[(70.0, -4.5), (75.0, 1.0), (76.5, 11.0), (73.0, 21.0), (64.0, 27.5), (53.0, 29.0), (46.0, 26.5), (43.5, 23.5)]), 1.1),
            (p(&[(48.0, -18.5), (41.0, -19.5), (34.0, -20.5), (30.0, -21.5)]), 1.0),
            (p(&[(46.0, 26.5), (40.0, 20.5), (37.0, 16.0)]), 0.9),
            (p(&[(-41.0, 37.0), (-40.5, 41.0), (-40.5, 45.0)]), 1.0),
            (p(&[(-34.0, 37.5), (-33.5, 41.0), (-33.5, 45.0)]), 1.0),
            (p(&[(46.0, -24.0), (55.0, -25.0), (60.5, -27.0), (60.5, -34.0)]), 1.0),
        ]
    }

    /// Ebene eines Punkts (Kacheln relativ, `n` Rauschen), None = Meer
    fn prolog_level(&self, dx: f32, dy: f32, n: f32) -> Option<u8> {
        let blob = |c: (f32, f32, f32, f32), k: f32| -> f32 {
            let (ex, ey) = ((dx - c.0) / c.2, (dy - c.1) / c.3);
            let a = ey.atan2(ex);
            let lobe = 1.0 + k * (0.11 * (3.0 * a + 0.7).sin() + 0.07 * (5.0 * a + 2.1).sin());
            (ex * ex + ey * ey) * lobe + n * 0.22
        };
        let ell = |c: (f32, f32, f32, f32)| ((dx - c.0) / c.2).powi(2) + ((dy - c.1) / c.3).powi(2) + n * 0.15;
        if blob(IA, 0.8) < 1.0 || ell(HEADLAND) < 1.0 || ell(DOCKS) < 1.0 {
            let hill = HILLS.iter().any(|&h| ell(h) < 1.0);
            return Some(if hill { 2 } else { 1 });
        }
        if blob(IO, 1.0) < 1.0 {
            let beach = dy < BEACH.0 + 1.5 * (0.4 * dx).sin() && dx > BEACH.1 && dx < BEACH.2;
            return Some(if beach { 1 } else { 2 });
        }
        None
    }

    pub(super) fn layout_prolog(&mut self, _rng: &mut Rng) {
        let d = Zone::Prolog.def();
        let (cx, cy) = (d.cx, d.cy);
        let (x0, y0, x1, y1) = PROLOG;
        // ---- alles Meer, dann die beiden Inseln
        for y in y0..y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                self.ground[i] = Mat::Water;
                self.level[i] = 0;
                self.zone[i] = Some(Zone::Prolog);
                self.biome[i] = Biome::Coast;
                self.path[i] = false;
            }
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let n = self.nz.fbm(x as f32 * 0.07, y as f32 * 0.07, 3);
                let Some(l) = self.prolog_level((x - cx) as f32, (y - cy) as f32, n) else { continue };
                let i = idx(x, y);
                self.level[i] = l;
                self.ground[i] = Mat::Dirt;
            }
        }
        self.prolog_merge_pockets(x0, y0, x1, y1);
        self.prolog_split = ((cx + 2) * TS) as f32;
        // ---- der Schlund
        let (hx, hy, hr) = HOLE;
        for y in cy + hy as i32 - 16..=cy + hy as i32 + 16 {
            for x in cx + hx as i32 - 16..=cx + hx as i32 + 16 {
                let (dx, dy) = ((x - cx) as f32 - hx, (y - cy) as f32 - hy);
                let wob = self.nz.n2(x as f32 * 0.35, y as f32 * 0.35) * 0.6;
                if dx.hypot(dy) + wob < hr {
                    let i = idx(x, y);
                    self.ground[i] = Mat::Abyss;
                    self.level[i] = 0;
                }
            }
        }
        // ---- Fluss und Quellteich (Wasser auf Ebene 1; die letzten Reihen vor der Küste füllt die
        // Kaskade in `prolog_finish`)
        self.prolog_river(cx, cy);
        let (px, py) = (cx + RIVER[0].0.round() as i32, cy + RIVER[0].1.round() as i32 - 1);
        self.pond(px, py, 3, 2, Some(Mat::Rock), 0.2);
        for y in py - 3..=py + 3 {
            for x in px - 4..=px + 4 {
                if self.ground[idx(x, y)] == Mat::Water && self.level[idx(x, y)] == 0 && self.prolog_level((x - cx) as f32, (y - cy) as f32, 0.0).is_some() {
                    self.level[idx(x, y)] = 1;
                }
            }
        }
        // ---- Stege auf Meereshöhe
        for &(sx, ey) in &IA_PIERS {
            self.prolog_pier(cx + sx, cy + ey, true);
        }
        for &(sx, ey) in &IO_PIERS {
            self.prolog_pier(cx + sx, cy + ey, false);
        }
        // Bereiche: Licht, Nebel und Meer verdunkeln sich von West nach Ost
        self.prolog_dusk = (((cx - 14) * TS) as f32, ((cx + 22) * TS) as f32);
        self.prolog_sea_dark = (((cx - 8) * TS) as f32, ((cx + 20) * TS) as f32);
        self.prolog_foot = 0.0;
        self.prolog_arm_depth = 260.0;
        self.prolog_town = town_corners();

        self.prolog_walls();
        self.prolog_village(cx, cy);
        self.prolog_outside(cx, cy);
        self.prolog_oscura(cx, cy);

        // ---- Fundstücke
        self.item("pearls", cx - 70, cy - 30);
        self.item("pearls", cx - 66, cy + 27);
        self.item("bullets", cx - 18, cy + 4);
        self.item("bombs", cx + 76, cy + 18);
        self.item("pearls", cx + 31, cy - 20);
        self.item("pearls", cx + 66, cy + 31);
    }

    /// Den Fluss graben: Kacheln (Ebene 1, Alegre) näher als die halbe Breite an der Mittellinie
    /// werden Wasser – nur wo vier Reihen südlich noch Land liegt (an der Küste übernimmt die Kaskade)
    fn prolog_river(&mut self, cx: i32, cy: i32) {
        for y in cy - 32..cy + 48 {
            for x in cx - 90..cx - 50 {
                if !inb(x, y + 4) {
                    continue;
                }
                let (dx, dy) = ((x - cx) as f32, (y - cy) as f32);
                let wob = self.nz.n2(x as f32 * 0.21, y as f32 * 0.21) * 0.35;
                if poly_dist(&RIVER, dx, dy) + wob > RIVER_HW {
                    continue;
                }
                let i = idx(x, y);
                if self.level[i] == 1 && self.level[idx(x, y + 4)] >= 1 && self.ground[i] != Mat::Plank {
                    self.ground[i] = Mat::Water;
                }
            }
        }
    }

    /// Ein Steg auf Meereshöhe, zwei Kacheln breit: von der Küste (`south` = Alegre: nach Süden)
    /// bis zur Zeile `ey`
    fn prolog_pier(&mut self, sx: i32, ey: i32, south: bool) {
        for x in sx..sx + 2 {
            // erste Wasserkachel vor der Küste
            let mut y = if south { ey - 14 } else { ey + 14 };
            let step = if south { 1 } else { -1 };
            while y != ey && !(self.level[idx(x, y)] == 0 && self.ground[idx(x, y)] == Mat::Water) {
                y += step;
            }
            while y != ey + step {
                let i = idx(x, y);
                self.ground[i] = Mat::Plank;
                self.level[i] = 0;
                y += step;
            }
        }
        // Pfähle an den Seiten
        let (a, b) = if south { (ey - 6, ey) } else { (ey, ey + 6) };
        let mut y = a;
        while y <= b {
            for x in [sx * TS - 2, (sx + 2) * TS + 2] {
                self.prop_x("bridgePost", x as f32, (y * TS + 28) as f32, |p| p.no_collide = true);
            }
            y += 3;
        }
    }

    /// Liegt der Weltpunkt im Dorf Stillwasser (innerhalb der Stadtmauer)?
    pub fn prolog_town_at(&self, x: f32, y: f32) -> bool {
        let c = &self.prolog_town;
        if c.len() < 3 {
            return false;
        }
        let mut inside = false;
        let mut j = c.len() - 1;
        for i in 0..c.len() {
            let ((xi, yi), (xj, yj)) = (c[i], c[j]);
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                inside = !inside;
            }
            j = i;
        }
        inside
    }

    /// Kachel im Dorf (Boden: Kies und Pflaster, Bewuchs nur spärlich)
    pub fn prolog_village_at(&self, tx: i32, ty: i32) -> bool {
        inb(tx, ty) && self.zone[idx(tx, ty)] == Some(Zone::Prolog) && self.prolog_town_at((tx * TS + 16) as f32, (ty * TS + 16) as f32)
    }

    /// Nordstrand von La Isla Oscura (Ebene 1): dort keine Basaltwand, sondern ein Hang
    pub fn prolog_beach(&self, tx: i32, ty: i32) -> bool {
        inb(tx, ty) && self.zone[idx(tx, ty)] == Some(Zone::Prolog) && ((tx * TS) as f32) >= self.prolog_split && self.level[idx(tx, ty)] == 1
    }

    /// Weg der Spinne über die Brücke zum Sarg: vom Punkt `p` über den näheren Brückenkopf bis an den
    /// Rand der Plattform; liegt `p` schon auf der Brücke, nur der Rand; auf der Plattform leer
    pub fn deck_route(&self, p: (f32, f32)) -> Vec<(f32, f32)> {
        let w = &self.prolog_walkway;
        let Some((x0, y0, x1, y1)) = self.prolog_plat else { return vec![] };
        if w.len() < 4 {
            return vec![];
        }
        let (pcx, pcy, pr) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5, (x1 - x0) * 0.5);
        if (p.0 - pcx).hypot(p.1 - pcy) < pr - 12.0 {
            return vec![];
        }
        let d = |a: (f32, f32)| (a.0 - p.0).hypot(a.1 - p.1);
        if self.on_deck(p.0, p.1) {
            // Nordostseite der Brücke: längs (1, −1)
            return vec![if (p.0 - pcx) - (p.1 - pcy) > 0.0 { w[2] } else { w[1] }];
        }
        if d(w[3]) <= d(w[0]) {
            vec![w[3], w[2]]
        } else {
            vec![w[0], w[1]]
        }
    }

    /// Bereich an einem Weltpunkt: 0 Stillwasser (in der Mauer), 1 La Isla Alegre, 2 La Isla Oscura,
    /// 3 der Schlund (Brücke, Plattform und Rand)
    pub fn prolog_area_of(&self, x: f32, y: f32) -> u8 {
        if self.prolog_town_at(x, y) {
            return 0;
        }
        if x < self.prolog_split {
            return 1;
        }
        let (hx, hy) = tp(HOLE.0, HOLE.1);
        if (x - hx).hypot(y - hy) < (HOLE.2 + 3.0) * TS as f32 {
            return 3;
        }
        2
    }

    /// Stadtmauer: Mauerstücke entlang der acht Seiten (Kunst in `sw_art::alegre`), Flussbögen in
    /// der Nord- und Südwestmauer, das Haupttor in der Südmauer (östliche Hälfte) mit dem Fallgitter;
    /// die Mauer sperrt als Strecken (`World.walls`), nur der Torweg bleibt frei.
    fn prolog_walls(&mut self) {
        let c = town_corners();
        let ht = al::WALL_THICK * 0.5;
        // Haupttor: Mitte des Durchgangs (px) in der Südmauer, drei lange Stücke von Osten her
        let (gx, gy) = ((c[4].0 + c[5].0) * 0.5 + 2.0 * al::WALL_LEN_H, c[4].1);
        for k in 0..8 {
            let (a, b) = (c[k], c[(k + 1) % 8]);
            let art = [0u32, 1, 2, 3][k % 4];
            let len = if art == 0 { al::WALL_LEN_H } else { al::WALL_LEN_S };
            let n = (TOWN_EDGE / len).round() as i32;
            for j in 0..n {
                let u = (j as f32 + 0.5) / n as f32;
                let (x, y) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                // Bögen: Nordmauer Stücke 3–4, Südwestmauer Stücke 5–8; Tor: Südmauer Stücke 0–2
                let arch = (k == 0 && (3..=4).contains(&j)) || (k == 5 && (5..=8).contains(&j));
                let gate = k == 4 && j <= 2;
                if arch || gate {
                    continue;
                }
                self.prop_x(&format!("townWall{art}"), x, y + ht, |p| p.no_collide = true);
            }
            // Mauer als Sperrstrecke (die Südmauer mit Lücke für den Torweg)
            if k == 4 {
                self.walls.push((a.0, a.1, gx + al::GATE_W * 0.5 + 44.0, gy, ht + 2.0));
                self.walls.push((gx - al::GATE_W * 0.5 - 44.0, gy, b.0, b.1, ht + 2.0));
            } else {
                self.walls.push((a.0, a.1, b.0, b.1, ht + 2.0));
            }
        }
        // Flussbögen
        let n0 = (c[0].0 + (c[1].0 - c[0].0) * 4.0 / 7.0, c[0].1);
        self.prop_x("riverArch0", n0.0, n0.1 + ht, |p| p.no_collide = true);
        let sw = ((c[5].0 + c[6].0) * 0.5, (c[5].1 + c[6].1) * 0.5);
        self.prop_x("riverArch1", sw.0, sw.1 + ht, |p| p.no_collide = true);
        // Haupttor: Türme (Kreise), Torhaus, Fallgitter (zu, bis Jesko es öffnet)
        for s in [-1.0f32, 1.0] {
            let tx = gx + s * (al::GATE_W * 0.5 + 22.0);
            self.walls.push((tx, gy, tx, gy, 23.0));
        }
        self.prop_x("townGate", gx, gy + 22.0, |p| p.no_collide = true);
        let pi = self.prop_x("galgentor", gx, gy + 4.0, |_| {});
        self.prolog_gate = Some((pi, gx, gy));
        self.prolog_gate_extra = vec![];
    }
    /// Kacheln eines Weges (Polylinie in Kacheln, Halbbreite) an `f` geben
    fn paint_road(&mut self, pts: &[(f32, f32)], hw: f32, mut f: impl FnMut(&mut World, usize)) {
        for w in pts.windows(2) {
            let ((ax, ay), (bx, by)) = (w[0], w[1]);
            let n = (((bx - ax).hypot(by - ay)) / 0.3).ceil().max(1.0) as i32;
            for s in 0..=n {
                let t = s as f32 / n as f32;
                let (fx, fy) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                let r = hw.ceil() as i32;
                for oy in -r..=r {
                    for ox in -r..=r {
                        let (tx, ty) = ((fx + ox as f32).round() as i32, (fy + oy as f32).round() as i32);
                        if inb(tx, ty) && (tx as f32 - fx).hypot(ty as f32 - fy) <= hw {
                            f(self, idx(tx, ty));
                        }
                    }
                }
            }
        }
    }

    /// Kurs übers Wasser zwischen zwei Liegeplätzen (Weltpixel): kürzester Weg über Wasserkacheln
    /// (A*), der Küste mit Abstand ausweichend, dann geglättet – das Floß fährt so nie über Land
    pub fn prolog_water_path(&self, a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
        let (x0, y0, x1, y1) = PROLOG;
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let tile = |p: (f32, f32)| ((p.0 / TS as f32) as i32, (p.1 / TS as f32) as i32);
        let wet = |x: i32, y: i32| inb(x, y) && self.ground[idx(x, y)] == Mat::Water && self.level[idx(x, y)] == 0;
        // Abstand zum Land (Kacheln, höchstens 4)
        let clear = |x: i32, y: i32| -> i32 {
            for r in 1..=4i32 {
                for oy in -r..=r {
                    for ox in -r..=r {
                        if (ox.abs() == r || oy.abs() == r) && !wet(x + ox, y + oy) {
                            return r - 1;
                        }
                    }
                }
            }
            4
        };
        let (sa, sb) = (tile(a), tile(b));
        let key = |x: i32, y: i32| (y - y0) as usize * w + (x - x0) as usize;
        let mut dist = vec![f32::MAX; w * h];
        let mut from = vec![usize::MAX; w * h];
        let mut heap = std::collections::BinaryHeap::new();
        let hcost = |x: i32, y: i32| ((x - sb.0) as f32).hypot((y - sb.1) as f32);
        dist[key(sa.0, sa.1)] = 0.0;
        heap.push((std::cmp::Reverse((hcost(sa.0, sa.1) * 100.0) as i64), sa.0, sa.1));
        while let Some((_, x, y)) = heap.pop() {
            if (x, y) == sb {
                break;
            }
            let d0 = dist[key(x, y)];
            for (ox, oy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (nx, ny) = (x + ox, y + oy);
                if nx < x0 || ny < y0 || nx >= x1 || ny >= y1 || !(wet(nx, ny) || (nx, ny) == sb) {
                    continue;
                }
                // dicht an der Küste teuer: das Floß hält sich ans offene Wasser
                let c = clear(nx, ny);
                let step = if ox != 0 && oy != 0 { 1.414 } else { 1.0 } * (1.0 + (3 - c.min(3)) as f32 * 0.8);
                let nd = d0 + step;
                let k = key(nx, ny);
                if nd < dist[k] {
                    dist[k] = nd;
                    from[k] = key(x, y);
                    heap.push((std::cmp::Reverse(((nd + hcost(nx, ny)) * 100.0) as i64), nx, ny));
                }
            }
        }
        let mut k = key(sb.0, sb.1);
        if from[k] == usize::MAX {
            return vec![a, b];
        }
        let mut tiles = vec![];
        while k != usize::MAX {
            tiles.push(((x0 + (k % w) as i32) as f32 * TS as f32 + 16.0, (y0 + (k / w) as i32) as f32 * TS as f32 + 16.0));
            k = from[k];
        }
        tiles.reverse();
        // jede dritte Kachel, Anfang und Ende genau an den Liegeplätzen, dann zweimal geglättet
        let mut pts: Vec<(f32, f32)> = vec![a];
        pts.extend(tiles.iter().copied().step_by(3).skip(1));
        pts.push(b);
        for _ in 0..2 {
            let mut sm = vec![pts[0]];
            for wnd in pts.windows(2) {
                let ((ax, ay), (bx, by)) = (wnd[0], wnd[1]);
                sm.push((ax * 0.75 + bx * 0.25, ay * 0.75 + by * 0.25));
                sm.push((ax * 0.25 + bx * 0.75, ay * 0.25 + by * 0.75));
            }
            sm.push(pts[pts.len() - 1]);
            pts = sm;
        }
        pts
    }

    /// Wie `put_on`, aber am nächsten passenden Ort im Umkreis `r` (Kacheln) um den Wunschort
    #[allow(clippy::too_many_arguments)]
    fn put_near(&mut self, kind: &str, tx: i32, ty: i32, flip: bool, lvl: u8, mx: i32, free: bool, r: i32) -> Option<usize> {
        let mut offs: Vec<(i32, i32)> = (-r..=r).flat_map(|oy| (-r..=r).map(move |ox| (ox, oy))).collect();
        offs.sort_by_key(|&(ox, oy)| ox * ox + oy * oy);
        for (ox, oy) in offs {
            if let Some(i) = self.put_on(kind, tx + ox, ty + oy, flip, lvl, mx, free) {
                return Some(i);
            }
        }
        None
    }

    /// Requisite nur, wo ihr Fuß sicher auf Ebene `lvl` steht: die Kacheln ringsum (± `mx` Spalten,
    /// eine Reihe dahinter bis vier davor) liegen auf derselben Ebene, ohne Wasser, Planken, Weg
    /// (wenn `free`) – so steht nichts auf einer Wand, am Wasser oder mitten im Weg
    fn put_on(&mut self, kind: &str, tx: i32, ty: i32, flip: bool, lvl: u8, mx: i32, free: bool) -> Option<usize> {
        for y in ty - 1..=ty + 4 {
            for x in tx - mx..=tx + mx {
                if !inb(x, y) {
                    return None;
                }
                let i = idx(x, y);
                if self.level[i] != lvl || matches!(self.ground[i], Mat::Water | Mat::Abyss | Mat::Plank) || (free && self.path[i]) {
                    return None;
                }
            }
        }
        Some(self.prop_tf(kind, tx, ty, flip))
    }

    /// Stillwasser in der Mauer: Kneipe (Innenraum im Meer) am Platz, der Platz mit Brunnen,
    /// Totenglocke und Ständen, Hütten mit roten Dächern rundum und im Westviertel jenseits des
    /// Flusses, Jesko am Tor, die Ertrunkenen in den Gassen
    fn prolog_village(&mut self, cx: i32, cy: i32) {
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        // ---- Wege zuerst (Requisiten meiden sie)
        for (pts, hw) in self.prolog_roads() {
            self.paint_road(&pts, hw, |w, i| {
                if !matches!(w.ground[i], Mat::Water | Mat::Abyss) {
                    w.path[i] = true;
                }
            });
        }
        // ---- die Kneipe „Zur Letzten Flut“ (Tür nach Süden zum Platz)
        let (tx, ty) = t(TAVERN.0, TAVERN.1);
        self.prop_t("tavern", tx, ty);
        let (fx, fy) = tpos(tx, ty);
        let (ix0, iy0, rw, rh) = (PROLOG.0 + 6, PROLOG.1 + 6, 15, 11);
        self.tavern_room(ix0, iy0, rw, rh);
        let (door_x, door_y) = (fx, fy + 14.0);
        let (ex, ey) = tpos(ix0 + rw / 2, iy0 + rh - 1);
        self.doors.push(Door {
            x: door_x,
            y: door_y,
            out: (door_x, door_y + 26.0),
            inn: (ex, ey - 40.0),
            exit: (ex, ey - 6.0),
            name: "Zur Letzten Flut",
            room: ((ix0 * TS) as f32, (iy0 * TS) as f32, (rw * TS) as f32, (rh * TS) as f32),
            tavern: true,
        });
        self.prolog_door = (door_x, door_y + 26.0);
        self.prolog_start = tpos(ix0 + rw / 2, iy0 + 6);
        // ---- der Platz: Brunnen, Totenglocke am Mast, Stände, Laternen, Bänke
        let (sx, sy) = SQUARE;
        for (dx, dy, kind, flip) in [
            (0, 0, "well", false), (4, -2, "bellMast", false), (-4, 2, "stall0", false), (3, 3, "stall1", true), (-4, -2, "lamppost", false), (4, 1, "lamppost", true),
            (-1, 4, "bench", false), (2, -3, "barrels", true), (-5, 4, "crates", false), (5, 4, "plFlowers", false),
        ] {
            self.put_near(kind, cx + sx + dx, cy + sy + dy, flip, 1, 0, true, 2);
        }
        // ---- Hütten (Front nach Süden), dazu Kleinkram vor den Türen
        for (k, (dx, dy, flip)) in [
            (-44, -4, true), (-43, 7, true), (-45, 13, false), (-48, 19, true), (-61, 21, false), (-69, -5, false), (-71, 3, false), (-67, 10, true), (-54, -8, false), (-63, -7, true),
        ]
        .into_iter()
        .enumerate()
        {
            let kind = format!("cottage{}", [0, 1, 2, 3, 1, 0, 2, 3, 2, 1][k]);
            if let Some(i) = self.put_near(&kind, cx + dx, cy + dy, flip, 1, 2, true, 3) {
                let (hx, hy) = (self.props[i].x, self.props[i].y);
                let side = if flip { -1.0 } else { 1.0 };
                let deco = ["barrels", "crates", "laundry", "plFlowers", "nets"][k % 5];
                let (dtx, dty) = (((hx + side * 58.0) / TS as f32) as i32, ((hy + 18.0) / TS as f32) as i32);
                self.put_near(deco, dtx, dty, k % 2 == 0, 1, 0, true, 1);
            }
        }
        // ---- Leute: Ebba am Platz, Hinnerk flickt am Westufer Netze, Jesko am Tor
        let (x, y) = t(sx + 2, sy + 1);
        self.npc("prologWife", x, y, "drownA", "Fischersfrau Ebba", "prologWife", true, None);
        self.put_near("nets", cx - 64, cy - 1, false, 1, 0, true, 2);
        let (x, y) = t(-64, 1);
        self.npc("prologFisher", x, y, "drownB", "Der alte Hinnerk", "prologFisher", true, None);
        let (x, y) = t(-54, 20);
        self.npc("prologWarn", x, y, "drownC", "Matrose Jesko", "prologWarn", false, None);
        // ---- die Ertrunkenen gehen in den Gassen umher
        self.walker("drownD", &[t(-52, 1), t(-46, 1), t(-46, 5)]);
        self.walker("drownA", &[t(-50, 7), t(-52, 14), t(-53, 18)]);
        self.walker("drownC", &[t(-55, -3), t(-54, -7)]);
        self.walker("drownB", &[t(-66, 2), t(-70, 6)]);
        self.walker("drownD", &[t(-47, 9), t(-45, 15)]);
        // Lenes Tuch an der Flussbrücke, die Glockenhörigen dort
        self.prolog_cloth = tp(LENE.0 + 2.5, LENE.1 + 1.5);
        self.prolog_bell_spawns = vec![tp(LENE.0 + 4.0, LENE.1 - 2.0), tp(LENE.0 + 5.0, LENE.1 + 3.0), tp(LENE.0 - 4.0, LENE.1 + 2.0)];
    }

    /// Draußen auf La Isla Alegre: der Galgenplatz vor dem Tor (Galgen, Mastgalgen, Gräber,
    /// Rastfeuer, der Gehenkte), die Stege mit Fischerbooten und dem Fährmann samt Floß, der
    /// rot-weiße Leuchtturm auf der Ostspitze
    fn prolog_outside(&mut self, cx: i32, cy: i32) {
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        // ---- Galgenplatz
        let (gx, gy) = t(GALLOWS.0, GALLOWS.1);
        self.prop_tf("gallows0", gx, gy, false);
        let (gpx, gpy) = tpos(gx, gy);
        for (dx, dy, kind, flip) in [
            (-5, -3, "mastGallows0", false), (4, 5, "mastGallows1", true), (-3, 4, "gibbet0", true), (3, -3, "wardPost", false), (-6, 1, "wardPost", true), (2, 3, "plTorch", false),
            (-7, -4, "plSkullTotem", false), (-1, -4, "skullpile", true), (6, 1, "plBones", false),
        ] {
            self.put_near(kind, gx + dx, gy + dy, flip, 1, 0, true, 2);
        }
        let mut k = 0;
        for oy in [0, 3, 6] {
            for ox in [-12, -9] {
                let kind = ["grave0", "grave1", "graveOpen0", "buried0", "grave1", "buried1"][k % 6];
                self.put_near(kind, gx + ox, gy + oy - 2, k % 2 == 1, 1, 0, true, 1);
                k += 1;
            }
        }
        // Rastfeuer an der Straße, der Gehenkte unter seinem leeren Strick
        let (fx, fy) = tpos(cx + REST.0, cy + REST.1);
        let fi = self.prop_x("plFirePit", fx, fy, |_| {});
        self.prolog_rest = Some((fi, fx, fy));
        self.prolog_hanged = tpos(gx + 5, gy + 2);
        self.prolog_lore[1] = tpos(gx - 8, gy - 4);
        // ---- Stege: Fischerboote, der Fährmann am Ende des Fährstegs, sein Floß daneben
        for (k, &(sx, ey)) in IA_PIERS.iter().enumerate() {
            let (bx, by) = tpos(cx + sx + if k == 1 { -2 } else { 3 }, cy + ey - 2);
            if k < 2 {
                self.prop_x(&format!("sailboat{k}"), bx, by, |p| {
                    p.sea = true;
                    p.no_collide = true;
                    p.flip = k == 1;
                });
            }
        }
        for (dx, dy, kind, flip) in [(-44, 37, "nets", false), (-37, 38, "barrels", true), (-30, 37, "crates", false), (-23, 37, "lamppost", true), (-45, 34, "cottage2", false)] {
            self.put_near(kind, cx + dx, cy + dy, flip, 1, if kind.starts_with("cottage") { 2 } else { 0 }, true, 2);
        }
        let (sx, ey) = IA_PIERS[2];
        let px = ((cx + sx + 1) * TS) as f32;
        self.prolog_ferry[0] = (px, ((cy + ey - 2) * TS) as f32);
        self.npc("prologFerry", cx + sx + 1, cy + ey - 2, "ferryman", "Der Fährmann", "prologFerry", false, None);
        let b0 = self.prop_x("ferryRaft8", ((cx + sx + 4) * TS) as f32, ((cy + ey - 1) * TS) as f32, |p| {
            p.sea = true;
            p.no_collide = true;
        });
        self.prolog_boats = vec![b0];
        // der Fährmann geht in der Galgen-Sequenz die Straße hinauf bis neben den Galgen
        self.prolog_gallows_walk = vec![tp(-26.5, 44.0), tp(-26.5, 39.0), tp(-34.0, 37.5), tp(-41.0, 37.0), tp(-48.0, 34.5), (gpx + 60.0, gpy + 50.0), (gpx + 34.0, gpy + 4.0)];
        // ---- der rot-weiße Leuchtturm auf der Ostspitze
        let (lx, ly) = t(LIGHT_A.0, LIGHT_A.1);
        self.prop_t("lighthouseRW", lx, ly);
        for (dx, dy, kind, flip) in [(-3, 2, "barrels", false), (2, 2, "crates", true), (-4, -1, "plBoulder", false)] {
            self.put_near(kind, lx + dx, ly + dy, flip, 1, 0, true, 2);
        }
    }

    /// La Isla Oscura: Anleger mit Fährmann und Floß, Oststeg mit Wracks, der dunkle Leuchtturm,
    /// Gebein und Netze am Weg, Lenes Kokon westlich des Schlunds, Eier und Kokons am Rand, der Sarg
    /// auf der Plattform über dem Schlund (sichtbar erst nach dem Kampf)
    fn prolog_oscura(&mut self, cx: i32, cy: i32) {
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        // ---- Anleger (Weststeg): Fährmann und Floß nach der Überfahrt
        let (sx, ey) = IO_PIERS[0];
        let px = ((cx + sx + 1) * TS) as f32;
        self.prolog_ferry[1] = (px, ((cy + ey + 2) * TS) as f32);
        self.npc("prologFerry2", cx + sx + 1, cy + ey + 2, "ferryman", "Der Fährmann", "prologFerry2", false, None);
        let b1 = self.prop_x("ferryRaft0", ((cx + sx + 4) * TS) as f32, ((cy + ey + 2) * TS) as f32, |p| {
            p.sea = true;
            p.no_collide = true;
        });
        self.prolog_boats.push(b1);
        let (p0, p1) = ((self.props[self.prolog_boats[0]].x, self.props[self.prolog_boats[0]].y), (self.props[b1].x, self.props[b1].y));
        self.prolog_ferry_path = self.prolog_water_path(p0, p1);
        // ---- Oststeg: ein Ruderboot, Wrackfriedhof am Strand
        let (sx2, ey2) = IO_PIERS[1];
        let (rx, ry) = tpos(cx + sx2 - 2, cy + ey2 + 2);
        self.prop_x("plRowboat", rx, ry, |p| {
            p.sea = true;
            p.no_collide = true;
        });
        let (wx, wy) = (cx + PROLOG_WRECKS.0, cy + PROLOG_WRECKS.1);
        for (dx, dy, kind, flip) in [(-3, 0, "plWreckA", false), (4, 1, "plWreckB", true), (0, -2, "plMast", false), (6, -1, "plAnchor", false), (-5, 2, "plSkeleton", false)] {
            self.put_near(kind, wx + dx, wy + dy, flip, 1, 0, true, 2);
        }
        // ---- der dunkle Leuchtturm auf der Nordwestspitze
        let (lx, ly) = t(LIGHT_O.0, LIGHT_O.1);
        self.prop_t("lighthouseDark", lx, ly);
        self.prolog_lore[3] = tpos(lx + 2, ly + 3);
        // ---- Gebein am Weg, Netze und Eier am Rand des Schlunds
        for (dx, dy, kind, flip) in [
            (43, -26, "skullpile", false), (50, -16, "plBones", true), (52, -11, "sitDead1", false), (58, -15, "coffinBones0", true), (64, -12, "plSkeleton", false), (38, -21, "plBones", false),
            (33, -18, "sitDead0", true), (74, 6, "skullpile", false), (70, 24, "plBones", true), (58, 31, "sitDead0", false),
        ] {
            self.put_near(kind, cx + dx, cy + dy, flip, 1.max(self.level[idx(cx + dx, cy + dy)]), 0, true, 2);
        }
        for (dx, dy, kind, flip) in [
            (38, 8, "plWeb", false), (37, 19, "plWebTree", true), (33, 12, "plWebTree", false), (40, 26, "plEggs", false), (72, 27, "plWeb", true), (78, 8, "plWebTree", false),
            (66, 30, "plEggs", true), (48, 30, "plCargoWeb", false), (32, 16, "plGlowShroom", false), (41, 4, "plGlowShroom", true), (75, 18, "plGlowShroom", false), (34, 9, "plMushrooms", true),
            (31, 6, "plBoulder", false), (79, 14, "plRocksP", true), (61, -18, "plBoulder", true), (36, -12, "plRocksP", false),
        ] {
            self.put_near(kind, cx + dx, cy + dy, flip, 2, 0, true, 2);
        }
        for (k, (dx, dy)) in [(35, 11), (39, 17), (71, 25), (76, 4), (44, 30), (62, -15)].into_iter().enumerate() {
            self.put_near(if k % 2 == 0 { "spiderWebG0" } else { "spiderWebG1" }, cx + dx, cy + dy, k % 3 == 1, 2, 0, true, 2);
        }
        // ---- Lene: ein Kokon westlich des Schlunds; eine Erinnerung im Gebein am Weg
        let (lx, ly) = tpos(cx + COCOON.0, cy + COCOON.1);
        self.prolog_cocoon = Some(self.prop_x("plCocoon", lx, ly, |p| p.flip = true));
        self.prolog_lore[4] = (lx, ly);
        self.prolog_lore[2] = tpos(cx + 51, cy - 14);
        // ---- der Sarg in der Mitte der Plattform über dem Schlund (erst nach dem Kampf sichtbar)
        let (sx, sy) = tp(HOLE.0, HOLE.1);
        let ci = self.prop_x("coffinEmpty", sx, sy + 20.0, |_| {});
        self.prolog_coffin = (sx, sy + 20.0);
        self.prolog_coffin_prop = Some(ci);
    }

    /// Echte Holzbrücken: wo ein Weg Wasser kreuzt (der Fluss im Dorf), liegt eine gewölbte Brücke mit
    /// Geländer; man läuft erhöht über ihr Deck (`World.bridges`), das Wasser bleibt darunter.
    fn prolog_bridges(&mut self) {
        self.bridges.clear();
        for (pts, _) in self.prolog_roads() {
            let mut run: Option<(f32, f32, f32, f32)> = None;
            let mut samples: Vec<(f32, f32, bool, (f32, f32))> = vec![];
            for w in pts.windows(2) {
                let ((ax, ay), (bx, by)) = (w[0], w[1]);
                let n = ((bx - ax).hypot(by - ay) / 0.2).ceil().max(1.0) as i32;
                for s in 0..n {
                    let t = s as f32 / n as f32;
                    let (fx, fy) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                    let (tx, ty) = (fx.floor() as i32, fy.floor() as i32);
                    let wet = inb(tx, ty) && self.ground[idx(tx, ty)] == Mat::Water;
                    samples.push((fx, fy, wet, (bx - ax, by - ay)));
                }
            }
            // kurze trockene Lücken (ein Stein, eine Uferecke) gehören noch zur selben Querung
            let mut dry = 0;
            for (k, &(fx, fy, wet, dir)) in samples.iter().enumerate() {
                if !wet && run.is_some() {
                    dry += 1;
                    if dry <= 3 && k + 1 < samples.len() {
                        continue;
                    }
                }
                if wet {
                    dry = 0;
                }
                match (wet, run) {
                    (true, None) => run = Some((fx, fy, fx, fy)),
                    (true, Some(r)) => run = Some((r.0, r.1, fx, fy)),
                    (false, Some(r)) => {
                        // Mitte der Querung, Richtung des Weges, Ebene des Ufers davor
                        let (mx, my) = ((r.0 + r.2) * 0.5, (r.1 + r.3) * 0.5);
                        let ns = dir.1.abs() > dir.0.abs();
                        let lvl = samples.get(k.saturating_sub(((r.0 - r.2).hypot(r.1 - r.3) / 0.2) as usize + 3)).map(|s| self.level[idx(s.0.floor() as i32, s.1.floor() as i32)]).unwrap_or(1);
                        let (px, py) = (mx * TS as f32, my * TS as f32);
                        // je Querung genau eine Brücke: keine zweite gleich daneben
                        if self.bridges.iter().any(|o| {
                            let oc = if o.ns { (o.c, (o.a0 + o.a1) * 0.5) } else { ((o.a0 + o.a1) * 0.5, o.c) };
                            (oc.0 - px).hypot(oc.1 - py) < 150.0
                        }) {
                            run = None;
                            continue;
                        }
                        let b = if ns {
                            FootBridge { a0: py - FOOT_HALF, a1: py + FOOT_HALF, c: px, hw: FOOT_HW, h: FOOT_H, lvl, ns }
                        } else {
                            FootBridge { a0: px - FOOT_HALF, a1: px + FOOT_HALF, c: py, hw: FOOT_HW, h: FOOT_H, lvl, ns }
                        };
                        if ns {
                            self.prop_x("footBridgeNS80", px, py - FOOT_HALF, |p| p.no_collide = true);
                        } else {
                            self.prop_x("footBridge80", px, py + FOOT_HW, |p| p.no_collide = true);
                        }
                        self.bridges.push(b);
                        run = None;
                    }
                    (false, None) => {}
                }
            }
        }
        // die Flussbrücke im Dorf (Lenes Brücke): dorthin folgen die Gerufenen dem Ruf der Glocke
        let lene = tp(LENE.0, LENE.1);
        self.prolog_creek = self
            .bridges
            .iter()
            .map(|b| if b.ns { (b.c, (b.a0 + b.a1) * 0.5) } else { ((b.a0 + b.a1) * 0.5, b.c) })
            .min_by(|a, b| (a.0 - lene.0).hypot(a.1 - lene.1).total_cmp(&(b.0 - lene.0).hypot(b.1 - lene.1)))
            .unwrap_or(lene);
    }

    /// Wegkorridore (Wege + eine Kachel): nur hier dürfen Treppen liegen
    pub fn prolog_road_mask(&self) -> Vec<bool> {
        let mut road = vec![false; (MW * MH) as usize];
        for (pts, hw) in self.prolog_roads() {
            for seg in pts.windows(2) {
                let ((ax, ay), (bx, by)) = (seg[0], seg[1]);
                let n = (((bx - ax).hypot(by - ay)) / 0.3).ceil().max(1.0) as i32;
                for s in 0..=n {
                    let t = s as f32 / n as f32;
                    let (fx, fy) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                    let r = (hw + 1.0).ceil() as i32;
                    for oy in -r..=r {
                        for ox in -r..=r {
                            let (tx, ty) = ((fx + ox as f32).round() as i32, (fy + oy as f32).round() as i32);
                            if inb(tx, ty) && (tx as f32 - fx).hypot(ty as f32 - fy) <= hw + 1.0 {
                                road[idx(tx, ty)] = true;
                            }
                        }
                    }
                }
            }
        }
        road
    }

    /// Nach Hängen und Treppen (aus `prolog_fall`): Treppen nur auf den Wegen (auch über Kanten ohne
    /// Wand nach Norden, Osten, Westen), der Wasserfall des Flusses ins Meer, die Flussbrücke,
    /// Rückwege, Brücke und Plattform über dem Schlund mit dem Revier der Spinne an beiden
    /// Brückenköpfen, das Geisterschiff.
    pub(super) fn prolog_finish(&mut self) {
        let d = Zone::Prolog.def();
        let (cx, cy) = (d.cx, d.cy);
        let (x0, y0, x1, y1) = PROLOG;
        // ---- Treppen nur in den Wegkorridoren (die Zufallstreppen und -rampen fallen weg)
        let road = self.prolog_road_mask();
        for y in y0..y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                if self.stairs[i] && !road[i] {
                    self.stairs[i] = false;
                }
            }
        }
        // wo ein Weg eine Kante ohne Wand quert (Ebene fällt nach Norden, Osten oder Westen), werden
        // beide Wegkacheln an der Kante zur Treppe (die Pixelebene franst über die Kachelgrenze aus)
        let mut up = vec![];
        for y in y0 + 1..y1 - 1 {
            for x in x0 + 1..x1 - 1 {
                let i = idx(x, y);
                let l = self.level[i];
                if !self.path[i] || l == 0 || matches!(self.ground[i], Mat::Water | Mat::Abyss) {
                    continue;
                }
                for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let j = idx(x + ox, y + oy);
                    if self.path[j] && self.level[j] + 1 == l && !matches!(self.ground[j], Mat::Water | Mat::Abyss) && !self.cliff[i] {
                        up.push(i);
                        up.push(j);
                    }
                }
            }
        }
        for i in up {
            self.stairs[i] = true;
        }
        // ---- der Fluss stürzt an der Südwestküste ins Meer: tiefste Wasserkachel des Laufs suchen
        let mut mouth: Option<(i32, i32)> = None;
        for y in cy + 20..cy + 50 {
            for x in cx - 92..cx - 66 {
                let i = idx(x, y);
                if self.ground[i] == Mat::Water && self.level[i] == 1 && poly_dist(&RIVER, (x - cx) as f32, (y - cy) as f32) < RIVER_HW + 1.0 && mouth.map_or(true, |m| y >= m.1) {
                    mouth = Some((x, y));
                }
            }
        }
        if let Some((mx, my)) = mouth {
            let col = (mx - 1..=mx + 1).filter(|&x| self.ground[idx(x, my)] == Mat::Water).min().unwrap_or(mx);
            self.prolog_cascade(col, 2, 1, my, my + 12, 40.0, 0.0);
        }
        // ---- Brücken erst jetzt: über das endgültige Wasser (die Flussbrücke im Dorf)
        self.prolog_bridges();
        // ---- kein Gebiet ohne Rückweg (man kann eine Ebene hinabspringen): Treppen nachrüsten
        self.prolog_connect();
        // ---- Brücke und Plattform über dem Schlund: genau schräg von Südwest nach Nordost; die
        // Enden reichen bis auf festen Grund jenseits der Wand (im Norden über die Felswand hinweg)
        let (hcx, hcy) = tp(HOLE.0, HOLE.1);
        let dir = (FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
        let solid = |w: &World, x: f32, y: f32| -> bool {
            let (tx, ty) = ((x / TS as f32).floor() as i32, (y / TS as f32).floor() as i32);
            inb(tx, ty) && w.level[idx(tx, ty)] == 2 && !matches!(w.ground[idx(tx, ty)], Mat::Water | Mat::Abyss) && w.px_walk(x as i32, y as i32).1
        };
        let mut ends = [(hcx, hcy); 2];
        for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (mut t, mut run) = (al::PLAT_R, 0.0);
            while t < 1400.0 {
                let (x, y) = (hcx + dir.0 * s * t, hcy + dir.1 * s * t);
                run = if solid(self, x, y) { run + 8.0 } else { 0.0 };
                if run >= 40.0 {
                    break;
                }
                t += 8.0;
            }
            ends[k] = (hcx + dir.0 * s * t, hcy + dir.1 * s * t);
        }
        let (sw, ne) = (ends[0], ends[1]);
        self.decks = vec![Deck { a: sw, b: ne, hw: al::DECK_W * 0.5, lvl: 2 }, Deck { a: (hcx, hcy), b: (hcx, hcy), hw: al::PLAT_R, lvl: 2 }];
        self.prolog_bridge = Some((sw, ne));
        let at = |s: f32, t: f32| (hcx + dir.0 * s * t, hcy + dir.1 * s * t);
        let (tsw, tne) = ((sw.0 - hcx).hypot(sw.1 - hcy) - 28.0, (ne.0 - hcx).hypot(ne.1 - hcy) - 28.0);
        self.prolog_walkway = vec![at(-1.0, tsw), at(-1.0, al::PLAT_R - 24.0), at(1.0, al::PLAT_R - 24.0), at(1.0, tne)];
        self.prolog_plat = Some((hcx - al::PLAT_R, hcy - al::PLAT_R, hcx + al::PLAT_R, hcy + al::PLAT_R));
        bevy::log::info!("Prolog: Brücke über dem Schlund {:.0} px lang, Köpfe bei {:?} und {:?}", (ne.0 - sw.0).hypot(ne.1 - sw.1), sw, ne);
        // ---- das Revier der Spinne an jedem Brückenkopf (auf festem Grund davor); sie selbst
        // krabbelt unter der Brücke (Mitte als Ausgangspunkt)
        for (key, s, end) in [("prolog", 1.0f32, ne), ("prolog2", -1.0, sw)] {
            let c = (end.0 + dir.0 * s * 150.0, end.1 + dir.1 * s * 150.0);
            self.arenas.insert(key, Arena { x: c.0, y: c.1, r: 8.0 * TS as f32, ry: 6.0 * TS as f32 });
        }
        self.prolog_lurk = (hcx, hcy);
        self.prolog_lurk_top = 0.0;
        self.prolog_edge = vec![];
        // ---- das Geisterschiff westlich des dunklen Leuchtturms, abseits des Fährkurses
        let (lx, ly) = tp(LIGHT_O.0 as f32, LIGHT_O.1 as f32);
        let mut best: Option<((f32, f32), f32)> = None;
        for k in 0..16 {
            let a = PI * 0.5 + k as f32 * PI / 15.0;
            for r in [10.0f32, 13.0, 16.0, 19.0] {
                let (x, y) = (lx + a.cos() * r * TS as f32, ly + a.sin() * r * TS as f32);
                let (tx, ty) = ((x / TS as f32) as i32, (y / TS as f32) as i32);
                let open = (-5..=3).all(|oy| (-6..=6).all(|ox| inb(tx + ox, ty + oy) && self.level[idx(tx + ox, ty + oy)] == 0 && self.ground[idx(tx + ox, ty + oy)] == Mat::Water));
                if !open {
                    continue;
                }
                let dmin = self.prolog_ferry_path.iter().map(|p| (p.0 - x).hypot(p.1 - y)).fold(f32::MAX, f32::min);
                if best.map_or(true, |b| dmin > b.1) {
                    best = Some(((x, y), dmin));
                }
            }
        }
        if let Some(((x, y), dmin)) = best {
            self.prop_x("ghostShip", x, y, |p| p.no_collide = true);
            bevy::log::info!("Prolog: Geisterschiff {:.0} px vom Fährkurs", dmin);
        }
        let _ = (x1, y1);
    }

    /// Prolog: Debug-Plätze (`&pos=dorf|tuer|bruecke|tor|galgen|hafen|steg|leuchtturm|anleger|strand|
    /// schlund|revier|kopf|abgrund|dunkel|kokon|schiff`)
    pub fn prolog_spot(&self, key: &str) -> Option<(f32, f32)> {
        match key {
            "schiff" => return self.props.iter().find(|p| p.kind == "ghostShip").map(|p| (p.x, p.y - 120.0)),
            "steg" => return Some((self.prolog_ferry[0].0, self.prolog_ferry[0].1 - 20.0)),
            "anleger" => return Some((self.prolog_ferry[1].0, self.prolog_ferry[1].1 + 30.0)),
            "revier" => return self.arenas.get("prolog").map(|a| (a.x, a.y)),
            "kopf" => return self.prolog_walkway.last().copied(),
            "abgrund" => {
                let (x, y) = self.prolog_coffin;
                return Some((x, y + 70.0));
            }
            "bruecke" => return Some((self.prolog_creek.0 + 40.0, self.prolog_creek.1 + 30.0)),
            "tor" => return self.prolog_gate.map(|g| (g.1, g.2 - 70.0)),
            "galgen" => return self.prolog_rest.map(|r| (r.1, r.2 + 40.0)),
            _ => {}
        }
        let (dx, dy) = match key {
            "dorf" => (SQUARE.0 as f32, SQUARE.1 as f32 + 2.0),
            "tuer" => (TAVERN.0 as f32, TAVERN.1 as f32 + 2.0),
            "hafen" => (-34.0, 37.5),
            "leuchtturm" => (LIGHT_A.0 as f32 - 2.0, LIGHT_A.1 as f32 + 2.0),
            "strand" => (48.0, -26.0),
            "schlund" => (60.0, -12.0),
            "dunkel" => (LIGHT_O.0 as f32 + 2.0, LIGHT_O.1 as f32 + 3.0),
            "kokon" => (COCOON.0 as f32 + 2.0, COCOON.1 as f32 + 1.0),
            _ => return None,
        };
        Some(tp(dx, dy))
    }

    /// Jede Terrasse, in die man hinabspringen kann, braucht einen Weg zurück: Gebiete ohne
    /// Verbindung zum Wegenetz (Kneipentür bzw. Strand von La Isla Oscura) bekommen eine Treppe in
    /// der Wand zum nächsten verbundenen Gebiet – Runde um Runde, bis alles zusammenhängt.
    fn prolog_connect(&mut self) {
        let (x0, y0, x1, y1) = PROLOG;
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let at = |x: i32, y: i32| (y - y0) as usize * w + (x - x0) as usize;
        let inside = |x: i32, y: i32| x >= x0 && y >= y0 && x < x1 && y < y1;
        fn find(p: &mut [usize], mut a: usize) -> usize {
            while p[a] != a {
                p[a] = p[p[a]];
                a = p[a];
            }
            a
        }
        let mut added = 0;
        for _ in 0..16 {
            let walk = |s: &World, x: i32, y: i32| -> u8 {
                if !inside(x, y) {
                    return 0;
                }
                let i = idx(x, y);
                if s.level[i] == 0 || matches!(s.ground[i], Mat::Water | Mat::Abyss) || (s.cliff[i] && !s.stairs[i]) {
                    0
                } else {
                    s.level[i]
                }
            };
            let mut par: Vec<usize> = (0..w * h).collect();
            for y in y0..y1 {
                for x in x0..x1 {
                    let l = walk(self, x, y);
                    if l == 0 {
                        continue;
                    }
                    let st = self.stairs[idx(x, y)];
                    for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                        let nl = walk(self, nx, ny);
                        let nst = inside(nx, ny) && self.stairs[idx(nx, ny)];
                        // gleiche Ebene, oder eine Treppe zur Ebene darunter
                        if nl != 0 && (nl == l || (st && nl + 1 == l) || (nst && l + 1 == nl)) {
                            let (a, b) = (find(&mut par, at(x, y)), find(&mut par, at(nx, ny)));
                            par[a] = b;
                        }
                    }
                }
            }
            // Brücken verbinden ihre Ufer
            for b in self.bridges.clone() {
                let ends = if b.ns { [(b.c, b.a0 - 10.0), (b.c, b.a1 + 10.0)] } else { [(b.a0 - 10.0, b.c), (b.a1 + 10.0, b.c)] };
                let t: Vec<(i32, i32)> = ends.iter().map(|&(px, py)| ((px / TS as f32) as i32, (py / TS as f32) as i32)).collect();
                if walk(self, t[0].0, t[0].1) != 0 && walk(self, t[1].0, t[1].1) != 0 {
                    let (a, c) = (find(&mut par, at(t[0].0, t[0].1)), find(&mut par, at(t[1].0, t[1].1)));
                    par[a] = c;
                }
            }
            let tile = |p: (f32, f32)| ((p.0 / TS as f32) as i32, (p.1 / TS as f32) as i32);
            let mut main = vec![];
            for p in [self.prolog_door, tp(44.5, -27.0)] {
                let (x, y) = tile(p);
                if inside(x, y) {
                    main.push(find(&mut par, at(x, y)));
                }
            }
            let is_main = |par: &mut Vec<usize>, k: usize| main.contains(&find(par, k));
            // Kandidaten: oberste Wandreihen mit genau einer Ebene Unterschied, oben und unten begehbar,
            // genau eine Seite verbunden – je fremdem Gebiet die längste Folge von Spalten
            let mut best: std::collections::HashMap<usize, Vec<(i32, i32)>> = std::collections::HashMap::new();
            for y in y0..y1 - FH - 1 {
                let mut run: Vec<(i32, i32)> = vec![];
                let mut run_key = usize::MAX;
                for x in x0..x1 {
                    let i = idx(x, y);
                    let mut key = usize::MAX;
                    if self.cliff[i] && self.face[i] == 0 && !self.stairs[i] {
                        let l = self.level[i];
                        let up = walk(self, x, y - 1);
                        let dn = walk(self, x, y + FH);
                        let faces_ok = (0..FH).all(|r| self.cliff[idx(x, y + r)] && self.level[idx(x, y + r)] == l && !matches!(self.ground[idx(x, y + r)], Mat::Water | Mat::Abyss));
                        if up == l && dn + 1 == l && faces_ok {
                            let (ku, kd) = (at(x, y - 1), at(x, y + FH));
                            let (mu, md) = (is_main(&mut par, ku), is_main(&mut par, kd));
                            if mu != md {
                                key = if mu { find(&mut par, kd) } else { find(&mut par, ku) };
                            }
                        }
                    }
                    if key != usize::MAX && key == run_key {
                        run.push((x, y));
                    } else {
                        if run.len() >= 2 && run.len() > best.get(&run_key).map_or(0, |r| r.len()) {
                            best.insert(run_key, run.clone());
                        }
                        run = if key != usize::MAX { vec![(x, y)] } else { vec![] };
                        run_key = key;
                    }
                }
                if run.len() >= 2 && run.len() > best.get(&run_key).map_or(0, |r| r.len()) {
                    best.insert(run_key, run);
                }
            }
            if best.is_empty() {
                break;
            }
            for (_, run) in best {
                // drei Spalten (bzw. alle) in der Mitte der Folge
                let n = run.len().min(3);
                let s0 = (run.len() - n) / 2;
                for &(x, y) in &run[s0..s0 + n] {
                    for r in 0..FH {
                        let i = idx(x, y + r);
                        self.stairs[i] = true;
                        self.path[i] = true;
                    }
                }
                added += 1;
            }
        }
        bevy::log::info!("Prolog: {added} Treppen für Rückwege nachgerüstet");
    }

    /// Kleine Ebenenreste ohne Zusammenhang (Taschen an der Küste, einzelne Buckel) gehen in der
    /// umgebenden Ebene auf: sonst springt man hinein und kommt ohne Treppe nicht mehr heraus
    fn prolog_merge_pockets(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        for _ in 0..3 {
            let mut comp = vec![usize::MAX; w * h];
            let mut changed = false;
            for sy in 0..h {
                for sx in 0..w {
                    let si = idx(x0 + sx as i32, y0 + sy as i32);
                    if comp[sy * w + sx] != usize::MAX || self.level[si] == 0 || matches!(self.ground[si], Mat::Water | Mat::Abyss | Mat::Plank) {
                        continue;
                    }
                    let l = self.level[si];
                    let mut cells = vec![(sx, sy)];
                    comp[sy * w + sx] = si;
                    let mut k = 0;
                    let mut around: [usize; 6] = [0; 6];
                    while k < cells.len() {
                        let (ux, uy) = cells[k];
                        k += 1;
                        for (ox, oy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                            let (nx, ny) = (ux as i32 + ox, uy as i32 + oy);
                            if nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= h {
                                continue;
                            }
                            let ni = idx(x0 + nx, y0 + ny);
                            let nl = self.level[ni];
                            if nl == l && !matches!(self.ground[ni], Mat::Water | Mat::Abyss | Mat::Plank) {
                                if comp[ny as usize * w + nx as usize] == usize::MAX {
                                    comp[ny as usize * w + nx as usize] = si;
                                    cells.push((nx as usize, ny as usize));
                                }
                            } else if nl != l && nl > 0 && !matches!(self.ground[ni], Mat::Water | Mat::Abyss) {
                                around[nl.min(5) as usize] += 1;
                            }
                        }
                    }
                    if cells.len() < 40 {
                        if let Some((nl, _)) = around.iter().enumerate().filter(|(_, c)| **c > 0).max_by_key(|(_, c)| **c) {
                            for &(ux, uy) in &cells {
                                self.level[idx(x0 + ux as i32, y0 + uy as i32)] = nl as u8;
                            }
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// Wasserfall eines Bachs über eine Kante: in den Spalten `tx0..tx0+w` die oberste Wandreihe der
    /// Ebene `lvl` suchen, den Bach bis dorthin füllen, den Fall eintragen (`deep` px ins Dunkel,
    /// `bend` px seitlicher Versatz des Fußes – der Fall folgt dann einer S-Kurve)
    fn prolog_cascade(&mut self, tx0: i32, w: i32, lvl: u8, ya: i32, yb: i32, deep: f32, bend: f32) {
        let fx = tx0 * TS + w * TS / 2;
        let mut top = None;
        let mut y = ya * TS;
        while y < yb * TS {
            // die Felskante, nicht der Bach selbst (auch Wasser ist nicht begehbar)
            if self.lpx(fx, y) == lvl && !self.px_walk(fx, y).1 && self.g(fx.div_euclid(TS), y.div_euclid(TS)) != Mat::Water {
                top = Some(y);
                break;
            }
            y += 2;
        }
        let Some(top) = top else { return };
        let mut bot = top;
        while bot < yb * TS + 300 && self.lpx(fx, bot) >= lvl {
            bot += 2;
        }
        // den Bach bis an die Kante führen: je Spalte von der Kante aufwärts, bis sein Wasser erreicht
        // ist (höchstens sieben Reihen) – so entsteht kein zweiter Wasserstreifen neben einem
        // gebogenen Lauf
        for xx in tx0..tx0 + w {
            for yy in ((top.div_euclid(TS) - 7)..=top.div_euclid(TS)).rev() {
                if !inb(xx, yy) || self.level[idx(xx, yy)] != lvl || self.stairs[idx(xx, yy)] || self.ground[idx(xx, yy)] == Mat::Plank {
                    continue;
                }
                if self.ground[idx(xx, yy)] == Mat::Water && yy < top.div_euclid(TS) {
                    break;
                }
                self.ground[idx(xx, yy)] = Mat::Water;
            }
        }
        self.waterfalls.push(Waterfall { tx: tx0, ty: top.div_euclid(TS), w, x: (tx0 * TS) as f32, src: (top - 3 * TS) as f32, top: top as f32, bot: bot as f32, deep, bend });
    }

    /// Innenraum der Kneipe: Dielen, Steinwand hinten, langer Tresen mit dem Wirt dahinter, Regale,
    /// Rumfässer, Kerzen, zwei Tische mit Gästen.
    fn tavern_room(&mut self, ix0: i32, iy0: i32, w: i32, h: i32) {
        for y in iy0 - 2..iy0 + h + 2 {
            for x in ix0 - 2..ix0 + w + 2 {
                if !inb(x, y) {
                    continue;
                }
                let i = idx(x, y);
                let inside = x >= ix0 && x < ix0 + w && y >= iy0 && y < iy0 + h;
                self.ground[i] = if inside { Mat::Plank } else { Mat::Water };
                self.biome[i] = Biome::Hub;
                self.zone[i] = Some(Zone::Prolog);
                self.level[i] = if inside && y < iy0 + 3 { 1 } else { 0 };
                self.path[i] = inside;
            }
        }
        let mx = ix0 + w / 2;
        // Lage in Kacheln ab der linken oberen Ecke des Raums (Bruchteile erlaubt), Fußpunkt in px
        let at = |tx: f32, ty: f32| ((ix0 as f32 + tx) * TS as f32, (iy0 as f32 + ty) * TS as f32);
        // ---- Schiffsbauch: Spanten an den Seitenwänden, Bullaugen in der Rückwand
        for sy in [4.6f32, 7.0, 9.4] {
            for (sx, flip) in [(0.35f32, false), (w as f32 - 0.35, true)] {
                let (x, y) = at(sx, sy);
                self.prop_x("bellyRib", x, y, |p| {
                    p.flip = flip;
                    p.no_collide = true;
                });
            }
        }
        for sx in [7.1f32, 11.4, 12.9] {
            let (x, y) = at(sx, 3.3);
            self.prop_x("porthole", x, y, |p| p.no_collide = true);
        }
        let wall = 3.35;
        // ---- Rückwand: Kamin mit Teppich, Aushang, Regale, Fassgestell hinter dem Wirt, Fackel,
        // Kisten und Fässer in der Ecke
        let (x, y) = at(2.0, wall);
        self.prop("tvHearth", x, y);
        let (x, y) = at(2.0, wall + 0.75);
        self.prop_x("tvRug", x, y, |p| p.no_collide = true);
        let (x, y) = at(3.85, wall);
        self.prop("tvNotice", x, y);
        let (x, y) = at(5.45, wall);
        self.prop("tvShelf0", x, y);
        let (x, y) = at(w as f32 / 2.0, wall + 0.05);
        self.prop("tvKegs", x, y);
        // Wasserfass an der rechten Wand: darin spiegelt sich alles – nur man selbst nicht
        let (x, y) = at(14.1, 5.4);
        self.prop("barrels", x, y);
        self.prolog_lore[0] = (x, y);
        let (x, y) = at(9.55, wall);
        self.prop("tvShelf1", x, y);
        let (x, y) = at(10.9, wall + 0.2);
        self.prop("torch", x, y);
        let (x, y) = at(12.3, wall + 0.45);
        self.prop("crates", x, y);
        let (x, y) = at(14.0, wall + 0.5);
        self.prop("barrels", x, y);
        // ---- der Tresen, der Wirt dahinter, Hocker davor
        let (x, y) = at(w as f32 / 2.0, 5.4);
        self.prop("tvCounter", x, y);
        self.npc("prologKeeper", mx, iy0 + 4, "drownKeeper", "Wirt Klaas", "prologKeeper", false, None);
        for sx in [4.9f32, 6.3, 9.0, 10.3] {
            let (x, y) = at(sx, 6.1);
            self.prop("tvStool", x, y);
        }
        // ein Zecher steht am Tresen
        let (x, y) = at(9.7, 6.25);
        self.npcs.push(NpcDef { id: "prologDrinker", x, y, preset: "drownA", name: "Ertrunkener am Tresen", dialog: "prologDrinker", sit: false, crew: None });
        // ---- links: runder Tisch mit drei Stühlen, die Zecherin sitzt dahinter
        let (x, y) = at(2.6, 7.9);
        self.prop("tvTable0", x, y);
        let (x, y) = at(2.6, 7.15);
        self.prop("tvChairN", x, y);
        let (x, y) = at(1.25, 7.95);
        self.prop("tvChairW", x, y);
        let (x, y) = at(2.65, 8.8);
        self.prop("tvChairS", x, y);
        let (x, y) = at(2.6, 7.2);
        self.npcs.push(NpcDef { id: "prologGuest", x, y, preset: "drownD", name: "Ertrunkene Zecherin", dialog: "prologGuest", sit: true, crew: None });
        // ---- rechts: runder Tisch mit drei Stühlen, der Zecher sitzt dahinter
        let (x, y) = at(12.4, 7.9);
        self.prop("tvTable1", x, y);
        let (x, y) = at(12.4, 7.15);
        self.prop("tvChairN", x, y);
        let (x, y) = at(13.75, 7.95);
        self.prop_x("tvChairW", x, y, |p| p.flip = true);
        let (x, y) = at(12.35, 8.8);
        self.prop("tvChairS", x, y);
        let (x, y) = at(12.4, 7.2);
        self.npcs.push(NpcDef { id: "prologGuest2", x, y, preset: "drownB", name: "Ertrunkener Zecher", dialog: "prologGuest2", sit: true, crew: None });
        // ---- vorn links: langer Tisch mit Bank, darüber ein schlafender Trinker
        let (x, y) = at(3.9, 9.4);
        self.prop("table", x, y);
        let (x, y) = at(3.9, 8.75);
        self.npcs.push(NpcDef { id: "prologDrunk", x, y, preset: "drownC", name: "Schlafender Trinker", dialog: "prologDrunk", sit: true, crew: None });
        let (x, y) = at(3.9, 10.25);
        self.prop("bench", x, y);
        // ---- Tragpfosten mit Laternen beiderseits des Gangs zur Tür, Kronleuchter darüber
        for sx in [5.55f32, 9.45] {
            let (x, y) = at(sx, 8.3);
            self.prop("tvPost", x, y);
        }
        let (x, y) = at(w as f32 / 2.0, 9.4);
        self.prop_x("tvLamp", x, y, |p| p.no_collide = true);
        // ---- vorn rechts: noch ein runder Tisch mit zwei Stühlen und einem Würfelspieler
        let (x, y) = at(11.0, 9.75);
        self.prop("tvTable1", x, y);
        let (x, y) = at(9.75, 9.8);
        self.prop("tvChairW", x, y);
        let (x, y) = at(12.3, 9.8);
        self.prop_x("tvChairW", x, y, |p| p.flip = true);
        let (x, y) = at(11.0, 9.05);
        self.npcs.push(NpcDef { id: "prologDicer", x, y, preset: "drownA", name: "Würfelspieler", dialog: "prologDicer", sit: true, crew: None });
        let (x, y) = at(11.0, 9.0);
        self.prop("tvChairN", x, y);
        // ---- Zierde an den Seiten: Flagge, Netze, Kanone, Anker
        let (x, y) = at(0.7, 5.9);
        self.prop("flag", x, y);
        let (x, y) = at(0.6, 10.1);
        self.prop_x("nets", x, y, |p| p.no_collide = true);
        let (x, y) = at(14.1, 9.9);
        self.prop("cannon", x, y);
        let (x, y) = at(14.2, 6.0);
        self.prop_x("anchorDeco", x, y, |p| p.no_collide = true);
    }
}
