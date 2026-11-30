//! Prolog – Entwurf 4 „Leuchtturm und Gezeitendamm“ (Nutzerwahl 29.11.). Drei Inseln:
//! Die **Dorfinsel** im blauen Meer fällt in Terrassen ab – oben der Leuchtturmhügel mit der
//! Kneipe „Zur Letzten Flut“ (Galeone am Fuß des Leuchtturms, die Totenglocke hängt im Turm),
//! darunter das obere Dorf mit Platz, das untere Dorf mit der Bachbrücke (dort verschwand Lene)
//! und der Hafen. Vom Hafen führt der **Gezeitendamm** nach Süden – einziger Weg, am Anfang das
//! Galgentor, in der Mitte eine Holzbrücke über den Priel – zur **Galgeninsel** (Galgenhügel,
//! Gehenkter, Rastfeuer, Steg mit dem Fährmann). Der Fährmann rudert hinüber zur **Spinneninsel**
//! im schwarzen Wasser: Gebein, ein Hochland mit Netzen (Lenes Kokon), und der kreisrunde
//! **Abgrund**, in den östlich des Stegs zwei Bäche stürzen; der Steg ragt frei hinaus, auf seiner
//! Plattform steht der Sarg, westlich lauert die Spinne in der Wand des Abgrunds.
//! Jeder Weg wechselt höchstens eine Ebene auf einmal; Treppen gibt es nur auf den Wegen
//! (`prolog_finish`), Bäche überqueren echte Holzbrücken (`World.bridges`).

use super::*;

/// Grenzen für den Boden (`plisle.rs`): Dorf nördlich von `VIL_Y`, Spinneninsel südlich von `CAVE_Y`
pub const VIL_Y: i32 = -13;
pub const CAVE_Y: i32 = 30;
/// keine Ringmauer: große Abstände, damit der Boden keinen Mauerfuß malt
pub const WALL_Y: i32 = -90;
pub const WALL_X: i32 = 90;
/// Dorfinsel (Mitte, Halbachsen), Leuchtturmhügel (Mitte, Radius); Kneipe innen (Kacheln absolut)
const VI: (f32, f32, f32, f32) = (-34.0, -44.0, 40.0, 30.0);
const HILL: (f32, f32, f32) = (-50.0, -60.0, 8.0);
const ROOM: (i32, i32, i32, i32) = (PROLOG.0 + 6, PROLOG.1 + 6, 15, 11);
/// Dorfplatz (Kacheln relativ zur Mitte)
pub const SQUARE: (i32, i32, i32, i32) = (-43, -61, -29, -53);
/// Galgeninsel und Galgenhügel; Gezeitendamm (Spalten), Priel (Zeilen); Steg der Galgeninsel
const GI: (f32, f32, f32, f32) = (-12.0, 8.0, 13.0, 11.0);
/// Galgenkuppe (Mitte, Halbachsen in Kacheln): breit genug für den Galgen und die Menge darunter
const KNOLL: (f32, f32, f32, f32) = (-4.5, 6.0, 5.5, 6.5);
const DAM: (i32, i32, i32, i32) = (-14, -10, -24, -1);
const PRIEL: (i32, i32) = (-12, -10);
const GI_PIER: (i32, i32, i32, i32) = (-14, -11, 18, 26);
/// Spinneninsel, ihr Hochland (Grenze x, Grenze y), Anleger, Abgrund (Mitte, Radius), Steg und
/// Plattform (Spalten, Zeilen)
const SI: (f32, f32, f32, f32) = (24.0, 62.0, 32.0, 24.0);
const HL: (f32, f32) = (6.0, 62.0);
const SI_PIER: (i32, i32, i32, i32) = (13, 16, 30, 40);
const HOLE: (i32, i32, f32) = (26, 68, 12.0);
const WALK: (i32, i32) = (24, 27);
const PLAT: (i32, i32, i32, i32) = (21, 30, 64, 72);
/// Bach der Dorfinsel (drei Läufe, je Terrasse) und die Bäche in den Abgrund
/// Dorfbach je Terrasse (Kacheln; ein Punkt deckt drei Spalten): er mäandert, die Fälle sind versetzt
const CREEK_A: [(i32, i32); 6] = [(-20, -67), (-19, -63), (-18, -58), (-18, -55), (-21, -51), (-21, -46)];
const CREEK_B: [(i32, i32); 4] = [(-19, -43), (-19, -35), (-21, -32), (-21, -27)];
const CREEK_C: [(i32, i32); 5] = [(-19, -28), (-17, -25), (-17, -21), (-19, -17), (-19, -12)];
const CREEK_E1: [(i32, i32); 2] = [(31, 46), (33, 55)];
const CREEK_E2: [(i32, i32); 2] = [(38, 49), (37, 60)];

impl World {
    /// Wege (Kacheln absolut, Halbbreite): 0 Hauptweg Kneipe → Platz → Bachbrücke → Hafen → Damm →
    /// Galgeninsel → Steg, 1 zu den Fischern, 2 zu den Obstwiesen (Brücke über den oberen Bach),
    /// 3 auf den Galgenhügel, 4 Hauptweg der Spinneninsel vom Anleger zum Abgrund-Steg, 5 ins
    /// Hochland, 6 zum Wrackfriedhof, 7 zum Gräberfeld der Galgeninsel.
    pub(super) fn prolog_roads(&self) -> Vec<(Vec<(f32, f32)>, f32)> {
        let d = Zone::Prolog.def();
        let (fx, fy) = (d.cx as f32, d.cy as f32);
        let p = |x: f32, y: f32| (fx + x, fy + y);
        let gpx = (GI_PIER.0 + GI_PIER.1 + 1) as f32 * 0.5 - 0.5;
        let spx = (SI_PIER.0 + SI_PIER.1 + 1) as f32 * 0.5 - 0.5;
        let wx = (WALK.0 + WALK.1 + 1) as f32 * 0.5 - 0.5;
        vec![
            (
                vec![
                    p(HILL.0, HILL.1 + 0.8), p(HILL.0, -51.0), p(-44.0, -52.5), p(-37.0, -56.0), p(-32.0, -52.0), p(-32.0, -40.0), p(-26.0, -38.0), p(-19.0, -37.0),
                    p(-13.0, -36.0), p(-12.0, -30.0), p(-12.0, -24.0), p(-12.0, -14.0), p(-12.0, -4.0), p(-12.0, 2.0), p(-13.0, 6.0), p(-13.0, 10.0), p(gpx, 17.0), p(gpx, 22.5),
                ],
                1.3,
            ),
            (vec![p(-42.0, -55.0), p(-48.0, -49.0), p(-52.0, -44.0), p(-56.0, -38.0)], 1.0),
            (vec![p(-30.0, -57.0), p(-24.0, -58.0), p(-14.0, -58.0), p(-8.0, -56.0)], 1.0),
            (vec![p(-13.0, 6.0), p(-8.0, 5.5), p(KNOLL.0 - 1.0, KNOLL.1 - 1.0)], 1.0),
            (vec![p(spx, 31.0), p(spx, 40.0), p(17.0, 46.0), p(22.0, 51.0), p(wx, 55.0), p(wx, 66.0)], 1.3),
            (vec![p(17.0, 46.0), p(11.0, 47.0), p(5.0, 48.0), p(0.0, 51.0), p(-1.0, 56.0)], 1.0),
            (vec![p(spx, 39.0), p(24.0, 39.0), p(34.0, 40.0), p(42.0, 46.0), p(44.0, 56.0)], 1.0),
            (vec![p(-13.0, 10.0), p(-18.0, 12.0), p(-21.0, 12.5)], 0.9),
        ]
    }

    /// Ebene eines Punkts der Inseln (Kacheln relativ zur Mitte, `n` Rauschen), None = Meer
    fn prolog_level(&self, dx: f32, dy: f32, n: f32) -> Option<u8> {
        let blob = |c: (f32, f32, f32, f32), k: f32| -> f32 {
            let (ex, ey) = ((dx - c.0) / c.2, (dy - c.1) / c.3);
            let a = ey.atan2(ex);
            let lobe = 1.0 + k * (0.11 * (3.0 * a + 0.7).sin() + 0.07 * (5.0 * a + 2.1).sin());
            (ex * ex + ey * ey) * lobe + n * 0.22
        };
        if blob(VI, 1.0) < 1.0 {
            if (dx - HILL.0).hypot((dy - HILL.1) * 1.15) + n * 2.0 < HILL.2 {
                return Some(4);
            }
            let (dxv, dyv) = (dx - VI.0, dy - VI.1);
            let f3 = 1.0 + 2.5 * (0.13 * dxv + 0.4).sin() + 1.5 * (0.29 * dxv + 2.0).sin() + n * 1.5;
            let f2 = 14.0 + 2.5 * (0.1 * dxv + 1.0).sin() + 1.5 * (0.23 * dxv).sin() + n * 1.5;
            return Some(if dyv < f3 { 3 } else if dyv < f2 { 2 } else { 1 });
        }
        if blob(GI, 0.8) < 1.0 {
            let knoll = ((dx - KNOLL.0) / KNOLL.2).powi(2) + ((dy - KNOLL.1) / KNOLL.3).powi(2) + n * 0.06 < 1.0;
            return Some(if knoll { 2 } else { 1 });
        }
        if blob(SI, 1.0) < 1.0 {
            let hl = dx < HL.0 + 2.0 * (0.21 * dy).sin() + n * 2.0 && dy < HL.1 + 2.0 * (0.17 * dx).sin();
            return Some(if hl { 2 } else { 1 });
        }
        None
    }

    pub(super) fn layout_prolog(&mut self, _rng: &mut Rng) {
        let d = Zone::Prolog.def();
        let (cx, cy) = (d.cx, d.cy);
        let (x0, y0, x1, y1) = PROLOG;
        // ---- alles Meer, dann die drei Inseln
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
                let m = self.nz.fbm(x as f32 * 0.09, y as f32 * 0.09, 3);
                let i = idx(x, y);
                self.level[i] = l;
                self.ground[i] = if m > 0.28 { Mat::Rock } else if m < -0.3 { Mat::Sand } else if m < -0.05 { Mat::Mud } else { Mat::Dirt };
            }
        }
        // ---- Gezeitendamm (Steinschüttung) und der Priel quer hindurch (Wasser auf Dammhöhe:
        // keine Wand zum Priel, die Brücke liegt eben auf)
        for y in cy + DAM.2..=cy + DAM.3 {
            for x in cx + DAM.0..=cx + DAM.1 {
                let i = idx(x, y);
                if (cy + PRIEL.0..=cy + PRIEL.1).contains(&y) {
                    self.ground[i] = Mat::Water;
                    self.level[i] = 1;
                } else if self.ground[i] == Mat::Water || self.level[i] == 0 {
                    self.ground[i] = Mat::Rock;
                    self.level[i] = 1;
                }
            }
        }
        // ---- Abgrund der Spinneninsel, Steg und Plattform darüber
        for y in cy + HOLE.1 - 14..=cy + HOLE.1 + 14 {
            for x in cx + HOLE.0 - 14..=cx + HOLE.0 + 14 {
                let (dx, dy) = ((x - cx - HOLE.0) as f32, (y - cy - HOLE.1) as f32);
                let wob = self.nz.n2(x as f32 * 0.4, y as f32 * 0.4) * 0.6;
                if dx.hypot(dy) + wob < HOLE.2 {
                    let i = idx(x, y);
                    self.ground[i] = Mat::Abyss;
                    self.level[i] = 0;
                }
            }
        }
        let plank = |w: &mut World, xa: i32, xb: i32, ya: i32, yb: i32| {
            for y in cy + ya..=cy + yb {
                for x in cx + xa..=cx + xb {
                    let i = idx(x, y);
                    w.ground[i] = Mat::Plank;
                    w.level[i] = 1;
                }
            }
        };
        plank(self, WALK.0, WALK.1, HOLE.1 - HOLE.2 as i32 - 1, PLAT.2);
        plank(self, PLAT.0, PLAT.1, PLAT.2, PLAT.3);
        let wx = ((2 * cx + WALK.0 + WALK.1 + 1) * TS) as f32 * 0.5;
        self.prolog_walkway = vec![(wx, ((cy + HOLE.1 - HOLE.2 as i32 - 2) * TS) as f32), (wx, ((cy + PLAT.2) * TS + 40) as f32)];
        self.prolog_plat = Some((((cx + PLAT.0) * TS) as f32, ((cy + PLAT.2) * TS) as f32, ((cx + PLAT.1 + 1) * TS) as f32, ((cy + PLAT.3 + 1) * TS) as f32));
        plank(self, GI_PIER.0, GI_PIER.1, GI_PIER.2, GI_PIER.3);
        plank(self, SI_PIER.0, SI_PIER.1, SI_PIER.2, SI_PIER.3);
        // ---- Bäche: je Lauf nur auf seiner Ebene und nicht näher als sieben Reihen an einer Kante
        // (die Kaskaden setzt `prolog_finish`); Quellteiche
        for (run, lvl) in [(&CREEK_A[..], 3u8), (&CREEK_B[..], 2), (&CREEK_C[..], 1), (&CREEK_E1[..], 1), (&CREEK_E2[..], 1)] {
            self.prolog_creek_run(run, lvl, cx, cy);
        }
        for (px, py, rx, ry, lvl) in [(-20, -67, 3, 2, 3u8), (31, 44, 2, 2, 1), (37, 47, 2, 2, 1)] {
            let (px, py) = (cx + px, cy + py);
            self.pond(px, py, rx, ry, Some(Mat::Rock), 0.2);
            for y in py - 3..=py + 3 {
                for x in px - 4..=px + 4 {
                    if self.ground[idx(x, y)] == Mat::Water {
                        self.level[idx(x, y)] = lvl;
                    }
                }
            }
        }
        // Bereiche: Licht, Nebel, Musik und Namen; das Meer dunkelt zur Spinneninsel hin ab
        self.prolog_dusk = (((cy - 10) * TS) as f32, ((cy + 36) * TS) as f32);
        self.prolog_areas = (((cy + VIL_Y) * TS) as f32, ((cy + CAVE_Y) * TS) as f32);
        self.prolog_sea_dark = (((cy + 4) * TS) as f32, ((cy + 34) * TS) as f32);
        self.prolog_foot = 0.0;
        self.prolog_arm_depth = 260.0;

        self.prolog_village(cx, cy);
        self.prolog_planks(cy);
        self.prolog_dam(cx, cy);
        self.prolog_gallows_isle(cx, cy);
        self.prolog_spider_isle(cx, cy);

        // ---- Fundstücke
        self.item("pearls", cx - 10, cy - 60);
        self.item("pearls", cx - 21, cy + 9);
        self.item("bombs", cx + 42, cy + 60);
        self.item("bullets", cx - 3, cy + 54);
        self.item("pearls", cx + 36, cy + 66);
        let _ = (x0, x1, y0, y1);
    }

    /// Ein Bachlauf: Wasser nur auf Kacheln der Ebene `lvl`, und nur, wo sieben Reihen tiefer noch
    /// dieselbe Ebene liegt (an der Kante übernimmt die Kaskade)
    fn prolog_creek_run(&mut self, run: &[(i32, i32)], lvl: u8, cx: i32, cy: i32) {
        for w in run.windows(2) {
            let ((ax, ay), (bx, by)) = (w[0], w[1]);
            let n = ((bx - ax).abs().max((by - ay).abs()) * 3).max(1);
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let (fx, fy) = (cx as f32 + ax as f32 + (bx - ax) as f32 * t, cy as f32 + ay as f32 + (by - ay) as f32 * t);
                for oy in -2..=2 {
                    for ox in -2..=2 {
                        let (tx, ty) = ((fx + ox as f32 * 0.6).round() as i32, (fy + oy as f32 * 0.6).round() as i32);
                        if inb(tx, ty) && inb(tx, ty + 7) && self.level[idx(tx, ty)] == lvl && self.level[idx(tx, ty + 7)] == lvl && self.ground[idx(tx, ty)] != Mat::Plank {
                            self.ground[idx(tx, ty)] = Mat::Water;
                        }
                    }
                }
            }
        }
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

    /// Dorfinsel: Leuchtturm-Kneipe auf dem Hügel (Innenraum im Meer), oberes Dorf mit Platz und
    /// Wrackhäusern, unteres Dorf mit Bachbrücke, Fischer im Westen, Obstwiesen im Osten, Hafen.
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
        // ---- die Kneipe „Zur Letzten Flut“: Galeone am Fuß des Leuchtturms, Tür nach Süden
        let (fx, fy) = (((cx as f32 + HILL.0) * TS as f32) + 16.0, ((cy as f32 + HILL.1) * TS as f32) + 16.0);
        self.prop_x("lighthouseTavern", fx, fy, |_| {});
        let (ix0, iy0, rw, rh) = ROOM;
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
        // ---- Hügel: Laternen, Fässer, toter Baum
        for (dx, dy, kind, mx) in [(-54, -58, "barrels", 0), (-46, -58, "crates", 0), (-53, -55, "lamppost", 0), (-47, -55, "lamppost", 0), (-56, -63, "plDeadTree", 1)] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, dx > -50, 4, mx, true);
        }
        // ---- oberes Dorf (Ebene 3): Platz, Wrackhäuser, Glockenhörige gehen umher
        for (dx, dy, kind, flip, mx) in [
            (-45, -66, "sternHouse1", false, 2), (-31, -66, "boatHouse0", true, 2), (-26, -53, "sternHouse0", true, 2), (-47, -48, "boatHouse1", false, 2),
            (-38, -48, "sternHouse1", true, 2), (-58, -56, "boatHouse0", false, 2), (-12, -64, "boatHouse1", true, 2), (-6, -52, "sternHouse0", true, 2),
        ] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, flip, 3, mx, true);
        }
        for (dx, dy, kind, flip) in [
            (-36, -59, "well", false), (-41, -58, "stall0", false), (-31, -58, "stall1", true), (-43, -61, "lamppost", false), (-29, -61, "lamppost", true),
            (-43, -53, "lamppost", false), (-29, -53, "lamppost", true), (-39, -55, "bench", false), (-33, -55, "table", false), (-44, -57, "barrels", false), (-28, -56, "crates", true),
            (-35, -62, "nets", false), (-41, -63, "anchorDeco", true),
        ] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, flip, 3, 0, false);
        }
        // ---- unteres Dorf (Ebene 2): Fischer im Westen, Obstwiesen im Osten
        for (dx, dy, kind, flip, lvl) in [
            (-58, -40, "nets", false, 2), (-60, -36, "stall0", false, 2), (-54, -34, "barrels", true, 2), (-62, -42, "laundry", false, 2),
            (-10, -42, "plOak", false, 2), (-4, -38, "plTree", true, 2), (-8, -34, "plLeafTree", false, 2), (-2, -44, "plTree", false, 2),
            (-28, -42, "plLeafTree", true, 2), (-44, -36, "plOak", false, 2), (-36, -34, "plFlowers", false, 2), (-24, -34, "plFlowers", true, 2),
            (-16, -60, "plOak", false, 3), (-8, -60, "plTree", true, 3), (-50, -70, "plCypress", false, 3), (-24, -70, "plCypress", true, 3),
            (-14, -48, "plFlowers", false, 3), (-52, -52, "plFlowers", true, 3),
        ] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, flip, lvl, 0, true);
        }
        // ---- Hafen (Ebene 1): Boote an Land, Netze, Kisten, Fässer
        for (dx, dy, kind, flip) in [
            (-26, -24, "plRowboat", false), (-20, -21, "rowboat", true), (-30, -27, "crates", false), (-6, -26, "barrels", true), (-4, -22, "nets", false),
            (-34, -24, "anchorDeco", false), (-8, -29, "lamppost", false), (-16, -28, "lamppost", true),
        ] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, flip, 1, 0, true);
        }
        // ---- die Ertrunkenen (jeder Weg bleibt auf seiner Terrasse) und drei, die stehen und reden
        self.walker("drownD", &[t(-40, -57), t(-32, -57), t(-33, -54)]);
        self.walker("drownA", &[t(-46, -54), t(-40, -60)]);
        self.walker("drownC", &[t(-28, -59), t(-18, -58)]);
        self.walker("drownA", &[t(-30, -38), t(-24, -39)]);
        self.walker("drownB", &[t(-12, -40), t(-6, -40), t(-8, -36)]);
        self.walker("drownD", &[t(-56, -38), t(-50, -40)]);
        let (x, y) = t(-35, -56);
        self.npc("prologWife", x, y, "drownA", "Fischersfrau Ebba", "prologWife", true, None);
        let (x, y) = t(-24, -26);
        self.npc("prologFisher", x, y, "drownB", "Der alte Hinnerk", "prologFisher", true, None);
        let (x, y) = t(-15, -21);
        self.npc("prologWarn", x, y, "drownC", "Matrose Jesko", "prologWarn", false, None);
        // Lenes Tuch an der Bachbrücke, die Glockenhörigen dort
        self.prolog_cloth = tpos(cx - 23, cy - 36);
        self.prolog_bell_spawns = vec![tpos(cx - 24, cy - 40), tpos(cx - 14, cy - 39), tpos(cx - 15, cy - 34)];
    }

    /// Plankengassen im oberen Dorf (flache Stücke der Wege auf Ebene 3)
    fn prolog_planks(&mut self, cy: i32) {
        let roads = self.prolog_roads();
        for (pts, hw) in roads.iter().take(3) {
            let pts: Vec<(f32, f32)> = pts.iter().copied().take_while(|p| p.1 <= (cy - 30) as f32).collect();
            self.paint_road(&pts, *hw, |w, i| {
                let (tx, ty) = ((i as i32) % MW, (i as i32) / MW);
                let flat = (-2..=2).all(|oy| (-2..=2).all(|ox| inb(tx + ox, ty + oy) && w.level[idx(tx + ox, ty + oy)] == 3 && w.ground[idx(tx + ox, ty + oy)] != Mat::Water));
                if flat {
                    w.ground[i] = Mat::Plank;
                }
            });
        }
    }

    /// Echte Holzbrücken: wo ein Weg Wasser kreuzt (Bach, Priel), liegt eine gewölbte Brücke mit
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
            for (k, &(fx, fy, wet, dir)) in samples.iter().enumerate() {
                match (wet, run) {
                    (true, None) => run = Some((fx, fy, fx, fy)),
                    (true, Some(r)) => run = Some((r.0, r.1, fx, fy)),
                    (false, Some(r)) => {
                        // Mitte der Querung, Richtung des Weges, Ebene des Ufers davor
                        let (mx, my) = ((r.0 + r.2) * 0.5, (r.1 + r.3) * 0.5);
                        let ns = dir.1.abs() > dir.0.abs();
                        let lvl = samples.get(k.saturating_sub(((r.0 - r.2).hypot(r.1 - r.3) / 0.2) as usize + 3)).map(|s| self.level[idx(s.0.floor() as i32, s.1.floor() as i32)]).unwrap_or(1);
                        let (px, py) = (mx * TS as f32, my * TS as f32);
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
        // die Bachbrücke im unteren Dorf: dorthin folgen die Gerufenen dem Ruf der Glocke
        let d = Zone::Prolog.def();
        let lene = (((d.cx - 19) * TS) as f32, ((d.cy - 37) * TS) as f32);
        self.prolog_creek = self
            .bridges
            .iter()
            .map(|b| if b.ns { (b.c, (b.a0 + b.a1) * 0.5) } else { ((b.a0 + b.a1) * 0.5, b.c) })
            .min_by(|a, b| (a.0 - lene.0).hypot(a.1 - lene.1).total_cmp(&(b.0 - lene.0).hypot(b.1 - lene.1)))
            .unwrap_or(lene);
    }

    /// Galgentor am Anfang des Gezeitendamms: zwei Gittersegmente über die volle Dammbreite, Pfosten
    /// im Wasser zu beiden Seiten – Wasser ringsum, es gibt keinen anderen Weg.
    fn prolog_dam(&mut self, cx: i32, cy: i32) {
        // erste Zeile, in der der Damm frei im Wasser steht
        let mut r0 = DAM.2;
        while r0 < DAM.3 && !(self.ground[idx(cx + DAM.0 - 1, cy + r0)] == Mat::Water && self.ground[idx(cx + DAM.1 + 1, cy + r0)] == Mat::Water) {
            r0 += 1;
        }
        let gx = ((cx + (DAM.0 + DAM.1) / 2) * TS + TS / 2) as f32;
        let gy = ((cy + r0 + 2) * TS + TS / 2) as f32;
        let pi = self.prop_x("galgentor", gx - 48.0, gy, |_| {});
        self.prolog_gate_extra = vec![self.prop_x("galgentor", gx + 48.0, gy, |_| {})];
        for s in [-1.0f32, 1.0] {
            self.prop_x("mastPost", gx + s * 106.0, gy + 2.0, |p| p.no_collide = true);
        }
        self.prolog_gate = Some((pi, gx, gy));
        // Pfähle und Laternen entlang des Damms
        let mut y = cy + r0 + 5;
        while y < cy + DAM.3 - 1 {
            if !(cy + PRIEL.0 - 2..=cy + PRIEL.1 + 2).contains(&y) {
                for x in [cx + DAM.0, cx + DAM.1 + 1] {
                    self.prop_x("bridgePost", (x * TS) as f32, (y * TS + 28) as f32, |p| p.no_collide = true);
                }
            }
            y += 4;
        }
    }

    /// Galgeninsel: Galgen auf dem Hügel, Mastgalgen, Gräberfeld, Rastfeuer, der Gehenkte, Steg mit
    /// dem Fährmann und seiner Barke.
    fn prolog_gallows_isle(&mut self, cx: i32, cy: i32) {
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        // der klassische Galgen oben auf der Kuppe (dort hängen die Ertrunkenen jeden auf, der sie
        // angreift); die Menge steht darunter auf der Kuppe, der Fährmann kommt über die Kuppentreppe
        let (x, y) = t((KNOLL.0 - 0.5) as i32, KNOLL.1 as i32 - 3);
        self.prop_tf("gallows0", x, y, false);
        let (gx, gy) = tpos(x, y);
        let k = |dx: f32, dy: f32| (((cx as f32 + dx) * TS as f32), ((cy as f32 + dy) * TS as f32));
        self.prolog_gallows_walk = vec![k(-12.5, 11.0), k(-12.5, 6.5), k(-8.0, 5.9), (gx - 60.0, gy + 40.0), (gx + 34.0, gy + 4.0)];
        for (dx, dy, kind, flip, lvl) in [
            (-18, 5, "mastGallows0", false, 1), (-8, 13, "mastGallows0", true, 1), (-5, 14, "mastGallows1", false, 1), (-16, 1, "wardPost", false, 1),
            (-10, 0, "wardPost", true, 1), (-7, 17, "plTorch", false, 1), (-19, 17, "plSkullTotem", false, 1), (-21, 4, "plMast", true, 1),
            (-2, 6, "plBones", false, 2), (-7, 2, "skullpile", true, 2), (-3, 14, "gibbet0", true, 1),
        ] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, flip, lvl, 0, true);
        }
        let mut k = 0;
        for gy in [9, 12, 15] {
            for gx in [-22, -19, -16] {
                let kind = ["grave0", "grave1", "graveOpen0", "grave0", "buried0", "grave1", "buried1", "grave0", "graveOpen1"][k % 9];
                let (x, y) = t(gx, gy);
                self.put_on(kind, x, y, k % 2 == 1, 1, 0, true);
                k += 1;
            }
        }
        // Rastfeuer neben dem Steg, der Gehenkte unter seinem leeren Strick
        let (fx, fy) = tpos(cx - 16, cy + 16);
        let fi = self.prop_x("plFirePit", fx, fy, |_| {});
        self.prolog_rest = Some((fi, fx, fy));
        self.prolog_hanged = tpos(cx - 4, cy + 15);
        self.prolog_lore[1] = tpos(cx - 17, cy + 4);
        // Steg: Pfähle, der Fährmann, die Barke
        let (pa, pb, ya, yb) = GI_PIER;
        let mut y = cy + ya + 1;
        while y <= cy + yb {
            for x in [(cx + pa) * TS - 2, (cx + pb + 1) * TS + 2] {
                self.prop_x("bridgePost", x as f32, (y * TS + 28) as f32, |p| p.no_collide = true);
            }
            y += 3;
        }
        let px = ((2 * cx + pa + pb + 1) * TS) as f32 * 0.5;
        self.prolog_ferry[0] = (px, ((cy + 22) * TS) as f32);
        self.npc("prologFerry", cx + pb, cy + 21, "ferryman", "Der Fährmann", "prologFerry", false, None);
        let b0 = self.prop_x("plRowboat", ((cx + pb + 3) * TS) as f32, ((cy + 23) * TS) as f32, |p| {
            p.sea = true;
            p.no_collide = true;
        });
        self.prolog_boats = vec![b0];
    }

    /// Spinneninsel: Anleger, Gebein am Weg, Hochland mit Netzen (Lenes Kokon), Wrackfriedhof, der
    /// Abgrund mit Steg und Plattform, auf der der Sarg steht.
    fn prolog_spider_isle(&mut self, cx: i32, cy: i32) {
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        // Anleger: Pfähle, Fährmann und Barke (nach der Überfahrt)
        let (pa, pb, ya, yb) = SI_PIER;
        let mut y = cy + ya;
        while y < cy + yb {
            for x in [(cx + pa) * TS - 2, (cx + pb + 1) * TS + 2] {
                self.prop_x("bridgePost", x as f32, (y * TS + 28) as f32, |p| p.no_collide = true);
            }
            y += 3;
        }
        let px = ((2 * cx + pa + pb + 1) * TS) as f32 * 0.5;
        self.prolog_ferry[1] = (px, ((cy + ya + 1) * TS) as f32);
        self.npc("prologFerry2", cx + pb, cy + ya + 2, "ferryman", "Der Fährmann", "prologFerry2", false, None);
        let b1 = self.prop_x("plRowboat", ((cx + pb + 3) * TS) as f32, ((cy + ya + 1) * TS) as f32, |p| {
            p.sea = true;
            p.no_collide = true;
        });
        self.prolog_boats.push(b1);
        // Gebein am Hauptweg
        for (dx, dy, kind, flip) in [
            (11, 42, "skullpile", false), (19, 44, "plBones", true), (12, 48, "sitDead1", false), (24, 47, "coffinBones0", true), (18, 36, "plSkeleton", false),
            (10, 36, "plBones", false), (29, 50, "skullpile", true), (8, 44, "sitDead0", false),
        ] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, flip, 1, 0, true);
        }
        // Hochland (Ebene 2): Netze, Netzbäume, Kokons, Eier, Leuchtpilze, Felsen
        for (dx, dy, kind, flip) in [
            (-4, 48, "plWeb", false), (3, 46, "plWebTree", true), (-6, 54, "plWebTree", false), (2, 58, "plWeb", true), (-3, 44, "plCocoon", false),
            (4, 52, "plEggs", false), (-7, 59, "plEggs", true), (-1, 61, "plCargoWeb", false), (-5, 50, "plGlowShroom", false), (4, 56, "plGlowShroom", true),
            (-2, 47, "plGlowShroom", false), (1, 49, "plMushrooms", true), (-7, 46, "plBoulder", false), (5, 60, "plRocksP", true),
        ] {
            let (x, y) = t(dx, dy);
            self.put_on(kind, x, y, flip, 2, 0, true);
        }
        for (k, (dx, dy)) in [(-2, 52), (2, 54), (-5, 57), (0, 45), (12, 50), (20, 54), (8, 40)].into_iter().enumerate() {
            let (x, y) = t(dx, dy);
            let lvl = self.level[idx(x, y)];
            if lvl >= 1 {
                self.put_on(if k % 2 == 0 { "spiderWebG0" } else { "spiderWebG1" }, x, y, k % 3 == 1, lvl, 0, false);
            }
        }
        // Lene: ein Kokon im Hochland; zwei Erinnerungen
        let (lx, ly) = tpos(cx + 1, cy + 55);
        self.prolog_cocoon = Some(self.prop_x("plCocoon", lx, ly, |p| p.flip = true));
        self.prolog_lore[4] = (lx, ly);
        self.prolog_lore[2] = tpos(cx + 19, cy + 42);
        self.prolog_lore[3] = tpos(cx - 3, cy + 51);
        // Wrackfriedhof im Osten
        let (gx, gy) = (cx + PROLOG_WRECKS.0, cy + PROLOG_WRECKS.1);
        for (dx, dy, kind, flip) in [(-4, -2, "plWreckA", false), (5, -3, "plWreckB", true), (1, 5, "plWreckA", true), (-1, -8, "plMast", false), (7, 3, "plAnchor", false), (-6, 3, "plSkeleton", false)] {
            self.put_on(kind, gx + dx, gy + dy, flip, 1, 0, true);
        }
        // Sarg auf der Plattform über dem Abgrund (sichtbar erst nach dem Kampf)
        let (sx, sy) = (((cx + HOLE.0) * TS) as f32, ((cy + PLAT.3 - 2) * TS) as f32 - 30.0);
        let ci = self.prop_x("coffinEmpty", sx, sy, |_| {});
        self.prolog_coffin = (sx, sy);
        self.prolog_coffin_prop = Some(ci);
        // Pfähle unter dem Steg (er steht frei über dem Abgrund)
        let mut y = cy + HOLE.1 - HOLE.2 as i32 + 1;
        while y < cy + PLAT.2 {
            for x in [(cx + WALK.0) * TS - 2, (cx + WALK.1 + 1) * TS + 2] {
                self.prop_x("bridgePost", x as f32, (y * TS + 28) as f32, |p| p.no_collide = true);
            }
            y += 3;
        }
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

    /// Nach Hängen und Treppen (aus `prolog_fall`): nur auf den Wegen bleiben Treppen und Rampen,
    /// der Bach stürzt in Kaskaden über die Terrassen und ins Meer, die Bäche der Spinneninsel in
    /// den Abgrund; Abbruchkante, Versteck und Revier der Spinne, das Geisterschiff.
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
        // ---- Kaskaden: Dorf oben → unten → Hafen → Meer; Bäche → Abgrund. Jeder Fall setzt an der
        // Kante des oberen Laufs an und biegt sich (Kacheln) zum Anfang des unteren Laufs hin
        let lip = |run: &[(i32, i32)]| run[run.len() - 1].0;
        for (tx0, lvl, ya, yb, deep, bend) in [
            (cx + lip(&CREEK_A) - 1, 3u8, cy - 54, cy - 30, 30.0, CREEK_B[0].0 - lip(&CREEK_A)),
            (cx + lip(&CREEK_B) - 1, 2, cy - 40, cy - 20, 30.0, CREEK_C[0].0 - lip(&CREEK_B)),
            (cx + lip(&CREEK_C) - 1, 1, cy - 30, cy - 8, 60.0, -1),
            (cx + lip(&CREEK_E1) - 1, 1, cy + 44, cy + 64, 520.0, 1),
            (cx + lip(&CREEK_E2) - 1, 1, cy + 46, cy + 68, 220.0, 0),
        ] {
            self.prolog_cascade(tx0, 3, lvl, ya, yb, deep, (bend * TS) as f32);
        }
        // ---- Brücken erst jetzt: über das endgültige Wasser (Bäche samt Kaskaden, Priel)
        self.prolog_bridges();
        // ---- Abbruchkante des Abgrunds (und der Plattform): je Spalte die letzte begehbare Zeile
        let mut edge = vec![];
        let mut x = (cx + HOLE.0 - HOLE.2 as i32 - 1) * TS + 8;
        while x <= (cx + HOLE.0 + HOLE.2 as i32 + 1) * TS {
            let mut last = None;
            let mut y = (cy + HOLE.1 - HOLE.2 as i32 - 8) * TS;
            while y < (cy + HOLE.1 + HOLE.2 as i32 + 2) * TS {
                let tile = idx(x.div_euclid(TS), y.div_euclid(TS));
                if self.lpx(x, y) >= 1 && self.px_walk(x, y).1 && !matches!(self.ground[tile], Mat::Water | Mat::Abyss) {
                    last = Some(y);
                } else if last.is_some() {
                    break;
                }
                y += 4;
            }
            if let Some(ly) = last {
                if (1..6).any(|k| self.lpx(x, ly + k * 40) < 1) {
                    edge.push((x as f32, ly as f32));
                }
            }
            x += 16;
        }
        self.prolog_edge = edge;
        // ---- die Spinne lauert in der Wand westlich des Stegs, ihr Revier liegt davor (der Weg
        // zum Steg führt hindurch)
        let lx = self.prolog_coffin.0 - 8.5 * TS as f32;
        if let Some(&(ex, ey)) = self.prolog_edge.iter().filter(|e| e.0 < ((cx + PLAT.0) * TS) as f32 - 8.0).min_by(|a, b| (a.0 - lx).abs().total_cmp(&(b.0 - lx).abs())) {
            self.prolog_lurk = (ex, ey + 200.0);
            self.prolog_lurk_top = ey;
            self.arenas.insert("prolog", Arena { x: ex + 40.0, y: ey - 190.0, r: 10.0 * TS as f32, ry: 6.0 * TS as f32 });
        }
        // ---- das Geisterschiff an der Südwestküste der Spinneninsel
        let mut coast = None;
        let sx = (cx - 2) * TS;
        let mut y = (cy + 60) * TS;
        while y < (cy + 92) * TS {
            if self.lpx(sx, y) >= 1 && self.px_walk(sx, y).1 {
                coast = Some(y);
            } else if coast.is_some() {
                break;
            }
            y += 4;
        }
        if let Some(cyy) = coast {
            self.prop_x("ghostShip", sx as f32, cyy as f32 + 30.0, |p| p.no_collide = true);
        }
        let _ = (x1, y1);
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

    /// Prolog: Debug-Plätze (`&pos=dorf|tuer|bruecke|hafen|tor|damm|galgen|steg|anleger|schlund|abgrund|schiff`)
    pub fn prolog_spot(&self, key: &str) -> Option<(f32, f32)> {
        if key == "schiff" {
            return self.props.iter().find(|p| p.kind == "ghostShip").map(|p| (p.x, p.y - 120.0));
        }
        if key == "steg" {
            return Some((self.prolog_ferry[0].0, self.prolog_ferry[0].1 - 20.0));
        }
        if key == "anleger" {
            return Some((self.prolog_ferry[1].0, self.prolog_ferry[1].1 + 30.0));
        }
        if key == "abgrund" {
            let (x, y) = self.prolog_coffin;
            return Some((x, y - 120.0));
        }
        let d = Zone::Prolog.def();
        let (dx, dy) = match key {
            "dorf" => (-36, -56),
            "tuer" => (HILL.0 as i32, HILL.1 as i32 + 2),
            "bruecke" => (-24, -37),
            "hafen" => (-14, -26),
            "tor" => (-12, -19),
            "damm" => (-12, -7),
            "galgen" => (-12, 8),
            "schlund" => (12, 46),
            _ => return None,
        };
        Some(tpos(d.cx + dx, d.cy + dy))
    }
}
