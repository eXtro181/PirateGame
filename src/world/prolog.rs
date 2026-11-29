//! Prolog – die Insel Stillwasser (Neubau 29.11.): eine in sich geschlossene Felsinsel, die in
//! Terrassen nach Süden abfällt. Oben auf dem Kneipenhügel liegt die gekenterte Galeone „Zur
//! Letzten Flut“, darunter das Wrackdorf Stillwasser (Ebene 4) mit Platz, Glockenmast,
//! Plankengassen und der Bachbrücke, an der Lene verschwand. Durch das Galgentor führt eine Treppe
//! hinab auf den Galgenweg (Ebene 3, Schiffsfriedhof), von dort weiter in Gebein und
//! Spinnenschlund (Ebene 2) bis an die Südklippe mit dem großen Fall, an der die Spinne lauert.
//! Ein Seitenweg führt hinab in die Bucht (Ebene 1) zum Anleger, an dem der Fährmann mit dem Sarg
//! wartet. Der Bach fällt in Kaskaden über jede Terrasse; Wände und Wasser kreuzen sich nirgends.
//! Alle Kanten sind organisch geschwungen (Höhenfeld mit Rauschen), Treppen gibt es nur an den
//! Wegen (`prolog_finish`).

use super::*;

/// Südrand des Dorfes (Zeile des Galgentors) und Beginn des Schlunds (Kacheln relativ zur Mitte)
pub const VIL_Y: i32 = -19;
pub const CAVE_Y: i32 = 12;
/// keine Ringmauer mehr: große Abstände, damit der Boden (`plisle.rs`) keinen Mauerfuß malt
pub const WALL_Y: i32 = -90;
pub const WALL_X: i32 = 90;
/// Kneipenhügel (Mitte, Radius in Kacheln) und der Innenraum der Kneipe (Kacheln absolut, im Meer
/// nordwestlich der Insel; Breite × Höhe)
const HILL: (i32, i32, f32) = (-20, -46, 9.0);
const ROOM: (i32, i32, i32, i32) = (PROLOG.0 + 6, PROLOG.1 + 6, 15, 11);
/// Dorfplatz (Kacheln relativ zur Mitte: x0, y0, x1, y1)
pub const SQUARE: (i32, i32, i32, i32) = (-14, -37, 0, -29);
/// Bach in drei Läufen (je Terrasse), dazwischen Kaskaden; der letzte stürzt über die Südklippe
const CREEK_A: [(i32, i32); 6] = [(22, -50), (21, -44), (22, -38), (19, -31), (20, -27), (20, -25)];
const CREEK_B: [(i32, i32); 5] = [(20, -18), (16, -10), (14, -3), (13, 1), (13, 2)];
const CREEK_C: [(i32, i32); 6] = [(13, 9), (11, 16), (10, 26), (12, 36), (10, 46), (11, 60)];
/// Bucht im Südosten (Mitte, Radius) und der Anleger (erste Spalte, Breite, Länge in Kacheln)
const COVE: (i32, i32, f32) = (32, 50, 12.0);
const PIER: (i32, i32, i32) = (32, 4, 13);

/// Grenze Dorf/Galgenweg und Galgenweg/Schlund (Zeile relativ zur Mitte an der Spalte x)
fn b1(x: f32) -> f32 {
    -18.0 + 3.0 * (0.13 * x + 0.5).sin() + 1.8 * (0.31 * x).sin()
}
fn b2(x: f32) -> f32 {
    10.0 + 3.0 * (0.1 * x + 2.0).sin() + 2.0 * (0.27 * x + 1.0).sin()
}

impl World {
    /// Wege der Insel (Kacheln: Stützpunkte und Halbbreite): 0 Hauptweg von der Kneipe bis vor das
    /// Revier der Spinne, 1 zu den Fischern, 2 zur Bachbrücke, 3 zum Gräberfeld, 4 zum
    /// Wrackfriedhof, 5 hinab in die Bucht zum Anleger.
    pub(super) fn prolog_roads(&self) -> Vec<(Vec<(f32, f32)>, f32)> {
        let d = Zone::Prolog.def();
        let (fx, fy) = (d.cx as f32, d.cy as f32);
        let p = |x: f32, y: f32| (fx + x, fy + y);
        let (px0, pw, _) = PIER;
        let pier_x = px0 as f32 + pw as f32 * 0.5 - 0.5;
        vec![
            (
                vec![
                    p(-20.0, -43.5), p(-20.0, -36.0), p(-14.0, -34.0), p(-7.0, -32.0), p(-4.0, -27.0), p(-3.5, -23.0), p(-3.5, -16.0), p(-7.0, -10.0),
                    p(-4.0, -2.0), p(-1.0, 6.0), p(0.0, 12.0), p(1.0, 18.0), p(-2.0, 26.0), p(-4.0, 34.0), p(-1.0, 42.0), p(1.0, 50.0), p(2.0, 56.0),
                ],
                1.3,
            ),
            (vec![p(-12.0, -34.0), p(-24.0, -33.0), p(-34.0, -32.0), p(-40.0, -30.0)], 1.0),
            (vec![p(-2.0, -33.0), p(8.0, -36.0), p(16.0, -37.0), p(24.0, -37.0), p(32.0, -38.0)], 1.0),
            (vec![p(-7.0, -10.0), p(-16.0, -9.0), p(-24.0, -8.0)], 0.9),
            (vec![p(-2.0, 26.0), p(-14.0, 25.0), p(-24.0, 25.0)], 1.0),
            (vec![p(-1.0, 42.0), p(6.0, 44.0), p(12.0, 45.0), p(19.0, 46.0), p(24.0, 48.0), p(29.0, 52.0), p(pier_x, 57.0)], 1.0),
        ]
    }

    pub(super) fn layout_prolog(&mut self, _rng: &mut Rng) {
        let d = Zone::Prolog.def();
        let (cx, cy) = (d.cx, d.cy);
        let (x0, y0, x1, y1) = PROLOG;
        // ---- alles Meer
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
        // ---- die Insel: unregelmäßiger Umriss, Terrassen mit geschwungenen Kanten
        for y in cy - 72..=cy + 76 {
            for x in cx - 66..=cx + 66 {
                if !inb(x, y) {
                    continue;
                }
                let (dx, dy) = ((x - cx) as f32, (y - cy) as f32);
                let n = self.nz.fbm(x as f32 * 0.07, y as f32 * 0.07, 3);
                // Umriss mit Buchten und Landzungen (Winkel-Lappen und Rauschen)
                let a = (dy - 2.0).atan2(dx);
                let lobe = 1.0 + 0.11 * (3.0 * a + 0.7).sin() + 0.07 * (5.0 * a + 2.1).sin() + 0.05 * (8.0 * a).sin();
                let e = ((dx / 58.0).powi(2) + ((dy - 2.0) / 66.0).powi(2)) * lobe + n * 0.3;
                let cove = (dx - COVE.0 as f32).hypot((dy - COVE.1 as f32) * 1.1) + n * 3.0;
                if e >= 1.0 && cove >= COVE.2 - 2.0 {
                    continue;
                }
                let hill = (dx - HILL.0 as f32).hypot((dy - HILL.1 as f32) * 1.2) + n * 2.0 < HILL.2;
                // Terrassenkanten: geschwungen und verrauscht; der Galgenweg reicht im Westen weiter
                // nach Süden und läuft im Osten aus (dort fällt das Dorf zwei Ebenen tief)
                let o1 = self.nz.fbm(x as f32 * 0.05 + 3.1, 1.7, 2) * 5.0;
                let o2 = self.nz.fbm(x as f32 * 0.05 - 8.4, 6.2, 2) * 5.0;
                let e1 = b1(dx) + o1;
                let e2w = b2(dx) + o2 + if dx < -24.0 { (-24.0 - dx) * 0.2 } else { 0.0 };
                let k = ((dx - 30.0) / 18.0).clamp(0.0, 1.0);
                let e2 = e2w + (e1 + 0.5 - e2w) * k * k * (3.0 - 2.0 * k);
                // die Bucht: Strand auf Meereshöhe, zur Insel hin ein Felssims (eine Ebene höher),
                // damit Treppen vom Schlund hinab je nur eine Ebene überwinden
                let lvl = if cove < COVE.2 - 4.0 || (cove < COVE.2 && dy > COVE.1 as f32 + 1.0) {
                    0
                } else if cove < COVE.2 {
                    1
                } else if hill {
                    5
                } else if dy < e1 {
                    4
                } else if dy < e2 {
                    3
                } else {
                    2
                };
                if e >= 1.0 && cove >= COVE.2 {
                    continue;
                }
                let i = idx(x, y);
                let m = self.nz.fbm(x as f32 * 0.09, y as f32 * 0.09, 3);
                self.ground[i] = if cove < COVE.2 { Mat::Sand } else if m > 0.28 { Mat::Rock } else if m < -0.3 { Mat::Sand } else if m < -0.05 { Mat::Mud } else { Mat::Dirt };
                self.level[i] = lvl;
            }
        }
        // ---- der Bach: Quellteich im Dorf, je Terrasse ein Lauf (die Kaskaden setzt `prolog_finish`)
        for (run, lvl) in [(&CREEK_A[..], 4u8), (&CREEK_B[..], 3), (&CREEK_C[..], 2)] {
            for w in run.windows(2) {
                let ((ax, ay), (bx, by)) = (w[0], w[1]);
                let n = ((bx - ax).abs().max((by - ay).abs()) * 3).max(1);
                for k in 0..=n {
                    let t = k as f32 / n as f32;
                    let (fx, fy) = (cx as f32 + ax as f32 + (bx - ax) as f32 * t, cy as f32 + ay as f32 + (by - ay) as f32 * t);
                    for oy in -2..=2 {
                        for ox in -2..=2 {
                            let (tx, ty) = ((fx + ox as f32 * 0.6).round() as i32, (fy + oy as f32 * 0.6).round() as i32);
                            if inb(tx, ty) && self.level[idx(tx, ty)] == lvl {
                                self.ground[idx(tx, ty)] = Mat::Water;
                            }
                        }
                    }
                }
            }
        }
        let (px, py) = (cx + CREEK_A[0].0, cy + CREEK_A[0].1);
        self.pond(px, py, 3, 2, Some(Mat::Rock), 0.2);
        for y in py - 3..=py + 3 {
            for x in px - 4..=px + 4 {
                if self.ground[idx(x, y)] == Mat::Water {
                    self.level[idx(x, y)] = 4;
                }
            }
        }
        // ---- Brücken: wo ein Weg den Bach kreuzt, liegen Planken
        let roads = self.prolog_roads();
        for k in [2usize, 5] {
            let (pts, hw) = &roads[k];
            self.paint_road(pts, *hw, |w, i| {
                if w.ground[i] == Mat::Water && w.level[i] >= 2 {
                    w.ground[i] = Mat::Plank;
                    w.path[i] = true;
                }
            });
        }
        // ---- der Anleger: Planken von der Bucht hinaus aufs Meer (auf Meereshöhe wie der Strand)
        let (pxa, pw, plen) = PIER;
        let (ax0, ax1) = (cx + pxa, cx + pxa + pw - 1);
        let mut ys = cy + COVE.1;
        while ys < cy + 90 && (ax0..=ax1).any(|x| self.ground[idx(x, ys)] != Mat::Water) {
            ys += 1;
        }
        for y in ys - 1..ys + plen {
            for x in ax0..=ax1 {
                let i = idx(x, y);
                self.ground[i] = Mat::Plank;
                self.level[i] = 0;
                self.path[i] = true;
            }
        }
        // Bereiche: Dämmerung vom Dorf bis in den Schlund (Licht, Nebel, Musik, Namen)
        self.prolog_dusk = (((cy + VIL_Y - 1) * TS) as f32, ((cy + CAVE_Y + 6) * TS) as f32);
        self.prolog_areas = (((cy + VIL_Y) * TS) as f32, ((cy + CAVE_Y) * TS) as f32);

        self.prolog_village(cx, cy);
        self.prolog_gate(cx, cy);
        self.prolog_gallows(cx, cy);
        self.prolog_maw(cx, cy);
        self.prolog_beach(cx, cy, ys, plen);

        // ---- der Wrackfriedhof im Westen des Gebeins: drei Schiffe im Morast, Mast, Anker, Netz,
        // ein Toter
        let (gx, gy) = (cx + PROLOG_WRECKS.0, cy + PROLOG_WRECKS.1);
        for (dx, dy, kind, flip) in [(-5, -2, "plWreckA", false), (6, -4, "plWreckB", true), (1, 5, "plWreckA", true)] {
            self.prop_tf(kind, gx + dx, gy + dy, flip);
        }
        for (dx, dy, kind) in [(-1, -8, "plMast"), (9, 3, "plAnchor"), (-10, 2, "plWeb"), (4, 1, "plCargoWeb"), (-3, 3, "plSkeleton")] {
            self.prop_t(kind, gx + dx, gy + dy);
        }
        // ---- Fundstücke
        self.item("pearls", cx + 34, cy - 44);
        self.item("pearls", cx - 26, cy - 5);
        self.item("bombs", cx - 36, cy + 30);
        self.item("bullets", cx + 22, cy + 30);
        self.item("pearls", cx + 38, cy + 46);
        // unter der Südklippe ist das Meer schwarz (ab hier blendet `view.rs` ins Dunkel)
        self.prolog_foot = ((cy + 74) * TS) as f32;
        let _ = (x0, x1, y0, y1);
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

    /// Stillwasser: die gekenterte Galeone auf dem Kneipenhügel (Innenraum im Meer), Wrackhäuser um
    /// den Platz, Glockenmast, die Fischer im Westen, Obstwiesen jenseits des Bachs im Osten,
    /// Plankengassen, Ertrunkene, die umhergehen und plaudern.
    fn prolog_village(&mut self, cx: i32, cy: i32) {
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        // ---- die Kneipe „Zur Letzten Flut“ oben auf dem Hügel, Tür nach Süden
        let (tx, ty) = t(HILL.0, HILL.1 + 1);
        self.prop_t("wreckTavern", tx, ty);
        let (ix0, iy0, rw, rh) = ROOM;
        self.tavern_room(ix0, iy0, rw, rh);
        let (dx, dy) = tpos(tx, ty);
        let (door_x, door_y) = (dx, dy + 14.0);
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
        // man erwacht am Tresen (vor der Theke, Blick zum Wirt)
        self.prolog_start = tpos(ix0 + rw / 2, iy0 + 6);
        let put = |w: &mut World, kind: &str, dx: i32, dy: i32, flip: bool| {
            let (x, y) = t(dx, dy);
            w.prop_tf(kind, x, y, flip);
        };
        // ---- auf dem Hügel: Laternen und Fässer neben der Kneipe, ein toter Baum
        for (dx, dy, kind, flip) in [(-26, -44, "barrels", false), (-14, -44, "crates", true), (-25, -41, "lamppost", false), (-15, -41, "lamppost", true), (-27, -49, "plDeadTree", false)] {
            put(self, kind, dx, dy, flip);
        }
        // ---- Wrackhäuser rund um den Platz und an den Gassen
        for (dx, dy, kind, flip) in [
            (-33, -40, "sternHouse1", false),
            (-31, -26, "boatHouse0", false),
            (-8, -43, "boatHouse1", true),
            (4, -44, "sternHouse0", true),
            (10, -29, "boatHouse0", true),
            (-18, -24, "sternHouse1", false),
            (30, -44, "boatHouse1", true),
            (36, -30, "sternHouse0", true),
        ] {
            put(self, kind, dx, dy, flip);
        }
        // ---- Dorfplatz: Glockenmast, Brunnen, Marktstände, Laternen, Bank und Tisch, Kielbogen
        for (dx, dy, kind, flip) in [
            (-12, -36, "bellMast", false), (-5, -33, "well", false), (-10, -30, "stall0", false), (-1, -30, "stall1", true),
            (-14, -37, "lamppost", false), (1, -37, "lamppost", true), (-13, -29, "lamppost", false), (2, -29, "lamppost", true),
            (-9, -35, "bench", false), (-1, -35, "table", false), (-15, -32, "barrels", false), (3, -33, "crates", true),
            (-6, -27, "hullArch", false), (-8, -25, "signpost", false), (2, -40, "nets", false), (-17, -31, "anchorDeco", false),
        ] {
            put(self, kind, dx, dy, flip);
        }
        // ---- die Fischer im Westen: Netze, Boote, Fischgestell, ein Wrackbug an der Klippe
        for (dx, dy, kind, flip) in [
            (-40, -34, "nets", false), (-44, -29, "plRowboat", false), (-37, -28, "rowboat", true), (-35, -36, "barrels", false),
            (-42, -38, "stall0", false), (-47, -33, "plWreckBow", false), (-38, -24, "laundry", false), (-45, -40, "anchorDeco", true),
        ] {
            put(self, kind, dx, dy, flip);
        }
        // ---- Obstwiesen jenseits des Bachs, Bäume und Blumen in den Gärten
        for (dx, dy, kind) in [
            (28, -50, "plOak"), (36, -48, "plTree"), (40, -40, "plLeafTree"), (32, -36, "plTree"), (42, -34, "plOak"), (27, -27, "plLeafTree"),
            (-38, -46, "plOak"), (-24, -28, "plLeafTree"), (6, -24, "plOak"), (-2, -48, "plCypress"), (12, -46, "plCypress"), (14, -34, "plTree"),
        ] {
            put(self, kind, dx, dy, false);
        }
        for (dx, dy) in [(-22, -30), (8, -40), (-28, -36), (34, -40), (38, -46), (-6, -45), (16, -28)] {
            put(self, "plFlowers", dx, dy, false);
        }
        put(self, "plWreckB", 44, -26, true);
        put(self, "rowboat", 16, -41, false);
        // ---- die Ertrunkenen: gehen umher und plaudern, drei stehen und reden
        self.walker("drownD", &[t(-4, -36), t(6, -37), t(9, -33)]);
        self.walker("drownA", &[t(-26, -34), t(-16, -33)]);
        self.walker("drownC", &[t(4, -37), t(15, -38)]);
        self.walker("drownA", &[t(-22, -27), t(-30, -30)]);
        self.walker("drownB", &[t(30, -40), t(38, -36), t(34, -32)]);
        self.walker("drownD", &[t(-38, -32), t(-40, -27)]);
        let (x, y) = t(-6, -31);
        self.npc("prologWife", x, y, "drownA", "Fischersfrau Ebba", "prologWife", true, None);
        let (x, y) = t(-36, -31);
        self.npc("prologFisher", x, y, "drownB", "Der alte Hinnerk", "prologFisher", true, None);
        let (x, y) = t(-7, -23);
        self.npc("prologWarn", x, y, "drownC", "Matrose Jesko", "prologWarn", false, None);
        self.prolog_planks(cx, cy);
    }

    /// Plankengassen: die Wege im Dorf (Kneipenhügel bis Galgentor) sind mit Schiffsplanken belegt
    fn prolog_planks(&mut self, _cx: i32, cy: i32) {
        let ylim = (cy + VIL_Y - 2) as f32;
        let roads = self.prolog_roads();
        for (pts, hw) in roads.iter().take(3) {
            let pts: Vec<(f32, f32)> = pts.iter().copied().take_while(|p| p.1 <= ylim + 4.0).collect();
            self.paint_road(&pts, *hw, |w, i| {
                let ty = (i as i32) / MW;
                let tx = (i as i32) % MW;
                let flat = (-2..=2).all(|oy| (-2..=2).all(|ox| inb(tx + ox, ty + oy) && w.level[idx(tx + ox, ty + oy)] == 4));
                if (ty as f32) <= ylim && flat && w.ground[i] != Mat::Water {
                    w.ground[i] = Mat::Plank;
                    w.path[i] = true;
                }
            });
        }
        // Wege markieren (Treppen an den Kanten, `prolog_finish`)
        for (pts, hw) in roads.iter() {
            self.paint_road(pts, *hw, |w, i| {
                if w.ground[i] != Mat::Water {
                    w.path[i] = true;
                }
            });
        }
    }

    /// Galgentor (Fallgitter zwischen zwei Mastpfosten) oben an der Treppe hinab zum Galgenweg –
    /// die Stelle merkt sich die Welt, gesetzt wird es in `prolog_finish`, wenn die Treppe steht.
    /// Dazu das Rastfeuer unter der Treppe, Lenes Tuch an der Bachbrücke, die Glockenhörigen am
    /// Bach und der Gehenkte unter seinem Mastgalgen.
    fn prolog_gate(&mut self, cx: i32, cy: i32) {
        let gx = ((cx as f32 - 3.5) * TS as f32) + 16.0;
        let gy = ((cy as f32 + b1(-3.5)) * TS as f32) - 40.0;
        self.prolog_gate = Some((usize::MAX, gx, gy));
        let (fx, fy) = tpos(cx + 2, cy - 14);
        let fi = self.prop_x("plFirePit", fx, fy, |_| {});
        self.prolog_rest = Some((fi, fx, fy));
        self.prolog_cloth = tpos(cx + 18, cy - 36);
        self.prolog_creek = tpos(cx + 22, cy - 37);
        self.prolog_bell_spawns = vec![tpos(cx + 18, cy - 33), tpos(cx + 25, cy - 32), tpos(cx + 17, cy - 41)];
        self.prolog_hanged = tpos(cx - 11, cy + 3);
    }

    /// Galgenweg (Ebene 3): ein Schiffsfriedhof – Mastgalgen, Käfige, Bannpfähle, Wrackbugs, das
    /// Gräberfeld im Westen; zum Schlund hin Knochen und sitzende Tote.
    fn prolog_gallows(&mut self, cx: i32, cy: i32) {
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        let put = |w: &mut World, kind: &str, dx: i32, dy: i32, flip: bool| {
            let (x, y) = t(dx, dy);
            w.prop_tf(kind, x, y, flip);
        };
        for (dx, dy, kind, flip) in [
            // der klassische Galgen nahe dem Dorf (dort hängen die Ertrunkenen jeden auf, der sie angreift)
            (-11, -14, "gallows0", false),
            (5, -6, "mastGallows0", true),
            (-15, -3, "mastGallows0", false),
            (9, 4, "mastGallows0", true),
            (-12, 2, "mastGallows1", false),
            (-9, -16, "wardPost", false),
            (3, -17, "wardPost", true),
            (-12, -8, "plSkullTotem", false),
            (-14, -12, "gibbet0", false),
            (10, -12, "gibbet1", true),
            (-6, 8, "gibbet0", true),
            (-1, -12, "plTorch", false),
            (6, 0, "plTorch", true),
            (-5, -13, "hullArch", false),
            (27, -9, "plWreckA", false),
            (-26, 5, "plWreckBow", true),
            (20, 2, "plMast", false),
            (-20, -15, "plMast", true),
            (-3, 2, "plSkeleton", false),
            (7, -2, "plBones", true),
            (-9, 6, "sitDead0", false),
            (12, 8, "coffinBones0", true),
            (-18, 8, "skullpile", false),
        ] {
            put(self, kind, dx, dy, flip);
        }
        // das Gräberfeld westlich des Weges: Reihen schiefer Steine, offene Gräber, Verscharrte
        let mut k = 0;
        for gy in [-12, -9, -6, -3] {
            for gx in [-34, -31, -28, -25] {
                let kind = match k % 7 {
                    0 | 3 => "grave0",
                    1 | 5 => "grave1",
                    2 => "graveOpen0",
                    4 => "buried0",
                    _ => "buried1",
                };
                // der Weg zum Gräberfeld bleibt frei
                if !(gx == -25 && gy == -9) {
                    put(self, kind, gx + (k % 3 == 1) as i32, gy, k % 2 == 1);
                }
                k += 1;
            }
        }
        put(self, "graveOpen1", -37, -7, true);
        put(self, "coffin0", -36, -1, false);
    }

    /// Gebein und Spinnenschlund (Ebene 2): Felsblöcke am Weg, Netze, Netzbäume, Kokons, Eier,
    /// Leuchtpilze; im Kokon liegt Lene; drei Erinnerungen an das eigene Ertrinken.
    fn prolog_maw(&mut self, cx: i32, cy: i32) {
        let roads = self.prolog_roads();
        let main = &roads[0].0;
        let road_x = |ty: f32| -> f32 {
            for w in main.windows(2) {
                let ((ax, ay), (bx, by)) = (w[0], w[1]);
                if (ay..=by).contains(&ty) && by > ay {
                    return ax + (bx - ax) * (ty - ay) / (by - ay);
                }
            }
            main.last().map(|p| p.0).unwrap_or(cx as f32)
        };
        let mut rng = Rng::new(31_337);
        let dry = |w: &World, tx: i32, ty: i32| -> bool {
            inb(tx, ty) && w.level[idx(tx, ty)] == 2 && (-1..=1).all(|oy| (-1..=1).all(|ox| inb(tx + ox, ty + oy) && w.ground[idx(tx + ox, ty + oy)] != Mat::Water && !w.path[idx(tx + ox, ty + oy)]))
        };
        // Felsblöcke und Geröll links und rechts des Weges durch den Schlund
        let mut ty = (cy + CAVE_Y + 16) as f32;
        while ty < (cy + 48) as f32 {
            let rx = road_x(ty);
            for side in [-1.0f32, 1.0] {
                let x = rx + side * (5.0 + rng.f() * 3.5);
                let (tx, tyi) = (x.floor() as i32, ty.floor() as i32);
                if dry(self, tx, tyi) {
                    let kind = if rng.chance(0.55) { "plBoulder" } else { "plRocksP" };
                    let (px, py) = (x * TS as f32, ty * TS as f32 + 16.0);
                    self.prop_x(kind, px, py, |p| p.flip = rng.chance(0.5));
                    let x2 = x + side * (1.6 + rng.f() * 1.6);
                    if dry(self, x2.floor() as i32, tyi) {
                        let k2 = if rng.chance(0.5) { "plBoulder" } else { "plRocks" };
                        self.prop_x(k2, x2 * TS as f32, py + rng.range(-10.0, 10.0), |p| p.flip = rng.chance(0.5));
                    }
                }
            }
            ty += 1.6 + rng.f() * 0.9;
        }
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        let put = |w: &mut World, kind: &str, dx: i32, dy: i32, flip: bool| {
            let (x, y) = t(dx, dy);
            w.prop_tf(kind, x, y, flip);
        };
        // Gebein: Schädelhaufen, sitzende Tote, Särge
        for (dx, dy, kind, flip) in [
            (-6, 17, "skullpile", false), (5, 19, "plBones", true), (-9, 22, "sitDead1", false), (6, 24, "coffinBones0", true),
            (-12, 18, "plBones", false), (8, 15, "skullpile", true), (-4, 28, "plSkeleton", false), (14, 22, "sitDead0", true),
        ] {
            put(self, kind, dx, dy, flip);
        }
        // Schlund: Netze, Netzbäume, Kokons, Eier, Netzfracht
        for (dx, dy, kind, flip) in [
            (-8, 32, "plWeb", false), (5, 33, "plWeb", true), (-12, 36, "plWebTree", false), (8, 38, "plWebTree", true),
            (-16, 33, "plWebTree", true), (-10, 30, "plCocoon", false), (7, 30, "plCocoon", true), (9, 41, "plEggs", false),
            (-14, 44, "plEggs", true), (4, 47, "plCargoWeb", false), (-8, 46, "plWeb", true), (16, 34, "plCocoon", false), (-18, 40, "plWebTree", false),
        ] {
            put(self, kind, dx, dy, flip);
        }
        // Lene: ein Kokon abseits des Weges
        let (x, y) = tpos(cx - 13, cy + 40);
        self.prolog_cocoon = Some(self.prop_x("plCocoon", x, y, |p| p.flip = true));
        self.prolog_lore[4] = (x, y);
        // drei Erinnerungen an das eigene Ertrinken: Galgenweg, Gebein, Schlund
        for (k, (dx, dy)) in [(-8, -6), (-7, 21), (4, 43)].into_iter().enumerate() {
            self.prolog_lore[k + 1] = tpos(cx + dx, cy + dy);
        }
        for (k, (dx, dy)) in [(-3, 30), (5, 36), (-7, 40), (8, 44), (0, 48), (-11, 34), (13, 31), (-5, 50)].into_iter().enumerate() {
            put(self, if k % 2 == 0 { "spiderWebG0" } else { "spiderWebG1" }, dx, dy, k % 3 == 1);
        }
        for (dx, dy) in [(-6, 34), (9, 36), (1, 31), (-10, 48), (12, 46), (-2, 41), (6, 52), (-15, 30)] {
            put(self, "plGlowShroom", dx, dy, dx % 2 == 0);
        }
        for (dx, dy) in [(-5, 38), (10, 32), (3, 45), (-12, 42)] {
            put(self, "plMushrooms", dx, dy, dy % 2 == 0);
        }
    }

    /// Bucht und Anleger (Ebene 1): Sand, Treibgut, ein Ruderboot; auf dem Anleger der Sarg mit
    /// zwei Fackeln, der Fährmann daneben, seine Barke im Wasser, Pfähle an den Seiten.
    fn prolog_beach(&mut self, cx: i32, cy: i32, ys: i32, plen: i32) {
        let (pxa, pw, _) = PIER;
        let (ax0, ax1) = (cx + pxa, cx + pxa + pw - 1);
        // Pfähle links und rechts
        let mut y = ys;
        while y < ys + plen {
            for x in [ax0 * TS - 2, (ax1 + 1) * TS + 2] {
                self.prop_x("bridgePost", x as f32, (y * TS + 28) as f32, |p| p.no_collide = true);
            }
            y += 3;
        }
        // der Sarg nahe dem Ende des Anlegers (Kopfende nach Norden), davor steht man beim Hineinlegen
        let (sx, sy) = (((ax0 + ax1 + 1) * TS) as f32 * 0.5, ((ys + plen - 4) * TS) as f32);
        let ci = self.prop_x("coffinEmpty", sx, sy, |_| {});
        self.prolog_coffin = (sx, sy);
        self.prolog_coffin_prop = Some(ci);
        // der Fährmann: auf dem Anleger neben dem Sarg, seine Barke liegt daneben im Wasser
        self.npc("prologFerry", ax1, ys + plen - 7, "ferryman", "Der Fährmann", "prologFerry", false, None);
        self.prop_x("plRowboat", ((ax1 + 3) * TS) as f32, ((ys + plen - 6) * TS) as f32, |p| {
            p.sea = true;
            p.no_collide = true;
        });
        self.prop_x("plTorch", ((ax0) * TS) as f32 + 6.0, (ys * TS + 20) as f32, |_| {});
        // Strand: Treibgut, Netze, Ruderboot, Laternenpfahl
        let t = |dx: i32, dy: i32| (cx + dx, cy + dy);
        for (dx, dy, kind, flip) in [
            (26, 50, "plDriftwood", false), (37, 45, "plRowboat", true), (28, 55, "nets", false), (38, 52, "crates", true),
            (24, 54, "plRocks", false), (40, 49, "plDriftwood", true), (30, 46, "lamppost", false), (36, 41, "plBones", false),
        ] {
            let (x, y) = t(dx, dy);
            self.prop_tf(kind, x, y, flip);
        }
    }

    /// Nach Hängen und Treppen (aus `prolog_fall`): nur an den Wegen bleiben Treppen und Rampen
    /// (sonst ginge man am Galgentor vorbei), das Galgentor kommt an die obere Kante seiner Treppe,
    /// und der Bach stürzt in Kaskaden über die Terrassen.
    pub(super) fn prolog_finish(&mut self) {
        let d = Zone::Prolog.def();
        let (cx, cy) = (d.cx, d.cy);
        let (x0, y0, x1, y1) = PROLOG;
        // Kreuzungen der Wege mit Ebenenwechseln
        let mut cross: Vec<(i32, i32)> = vec![];
        for (pts, _) in self.prolog_roads() {
            let mut last: Option<u8> = None;
            for w in pts.windows(2) {
                let ((ax, ay), (bx, by)) = (w[0], w[1]);
                let n = ((bx - ax).hypot(by - ay) / 0.25).ceil().max(1.0) as i32;
                for s in 0..=n {
                    let t = s as f32 / n as f32;
                    let (tx, ty) = ((ax + (bx - ax) * t).floor() as i32, (ay + (by - ay) * t).floor() as i32);
                    if !inb(tx, ty) {
                        continue;
                    }
                    let l = self.level[idx(tx, ty)];
                    if let Some(p) = last {
                        if p != l && l >= 1 && p >= 1 {
                            cross.push((tx, ty));
                        }
                    }
                    last = Some(l);
                }
            }
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let i = idx(x, y);
                if self.stairs[i] && !cross.iter().any(|&(a, b)| (a - x).abs() <= 4 && (b - y).abs() <= 5) {
                    self.stairs[i] = false;
                }
            }
        }
        // Galgentor: oben an der Treppe des Hauptwegs vom Dorf hinab
        if let Some((_, wx, wy)) = self.prolog_gate {
            let (gtx, gty) = ((wx / TS as f32) as i32, (wy / TS as f32) as i32);
            let mut st: Vec<(i32, i32)> = vec![];
            for y in gty - 4..gty + 9 {
                for x in gtx - 6..=gtx + 6 {
                    if inb(x, y) && self.stairs[idx(x, y)] {
                        st.push((x, y));
                    }
                }
            }
            let (gx, gy, half) = if st.is_empty() {
                (wx, wy, 48.0)
            } else {
                let xa = st.iter().map(|p| p.0).min().unwrap_or(gtx);
                let xb = st.iter().map(|p| p.0).max().unwrap_or(gtx);
                let ya = st.iter().map(|p| p.1).min().unwrap_or(gty);
                (((xa + xb + 1) * TS) as f32 * 0.5, (ya * TS) as f32 - 10.0, ((xb - xa + 1) * TS) as f32 * 0.5)
            };
            // so viele Gittersegmente (je 96 px), wie die Treppe breit ist – lückenlos bis an die Pfosten
            let n = ((half.max(48.0) * 2.0) / 96.0).ceil().max(1.0) as i32;
            let x0 = gx - (n - 1) as f32 * 48.0;
            let pi = self.prop_x("galgentor", x0, gy, |_| {});
            self.prolog_gate_extra = (1..n).map(|k| self.prop_x("galgentor", x0 + k as f32 * 96.0, gy, |_| {})).collect();
            let off = n as f32 * 48.0 + 10.0;
            for s in [-1.0f32, 1.0] {
                self.prop("mastPost", gx + s * off, gy + 2.0);
                self.prop_x(if s < 0.0 { "wreckWall0" } else { "wreckWall1" }, gx + s * (off + 52.0), gy, |_| {});
            }
            self.prolog_gate = Some((pi, gx, gy));
        }
        // Kaskaden: Dorf → Galgenweg, Galgenweg → Schlund
        for (tx0, lvl, ya, yb) in [(cx + CREEK_A[5].0 - 1, 4u8, cy - 27, cy - 10), (cx + CREEK_B[4].0 - 1, 3, cy - 2, cy + 18)] {
            let w = 3;
            let fx = tx0 * TS + w * TS / 2;
            let mut top = None;
            let mut y = ya * TS;
            while y < yb * TS {
                if self.lpx(fx, y) == lvl && !self.px_walk(fx, y).1 {
                    top = Some(y);
                    break;
                }
                y += 2;
            }
            let Some(top) = top else { continue };
            let mut bot = top;
            while bot < yb * TS + 200 && self.lpx(fx, bot) >= lvl {
                bot += 2;
            }
            for yy in (top.div_euclid(TS) - 7)..=top.div_euclid(TS) {
                for xx in tx0..tx0 + w {
                    if inb(xx, yy) && self.level[idx(xx, yy)] == lvl && !self.stairs[idx(xx, yy)] {
                        self.ground[idx(xx, yy)] = Mat::Water;
                    }
                }
            }
            self.waterfalls.push(Waterfall { tx: tx0, ty: top.div_euclid(TS), w, x: (tx0 * TS) as f32, src: (top - 3 * TS) as f32, top: top as f32, bot: bot as f32, deep: 30.0 });
        }
        let _ = (cy, x1);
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

    /// Prolog: Debug-Plätze (`&pos=dorf|tuer|tor|galgen|gebein|schlund|schiff|bucht|anleger`)
    pub fn prolog_spot(&self, key: &str) -> Option<(f32, f32)> {
        if key == "schiff" {
            // das Geisterschiff in der Klippe (vor ihm auf der Platte)
            return self.props.iter().find(|p| p.kind == "ghostShip").map(|p| (p.x, p.y - 120.0));
        }
        if key == "anleger" {
            let (x, y) = self.prolog_coffin;
            return Some((x, y - 90.0));
        }
        let d = Zone::Prolog.def();
        let (dx, dy) = match key {
            "dorf" => (-6, -33),
            "tuer" => (-20, -42),
            "tor" => (-4, -25),
            "galgen" => (-5, -10),
            "gebein" => (-1, 20),
            "schlund" => (-2, 38),
            "bucht" => (30, 50),
            _ => return None,
        };
        Some(tpos(d.cx + dx, d.cy + dy))
    }
}
