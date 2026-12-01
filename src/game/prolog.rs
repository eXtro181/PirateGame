//! Prolog (Stillwasser, Nutzerwunsch 8.11.): Licht und Ortsnamen nach Lage – La Isla Alegre mit
//! dem Dorf hell, über dem Wasser die Dämmerung, La Isla Oscura dunkel –, die Schritte der Spinne
//! unter der Brücke (je näher, desto lauter und häufiger) und drei Vorahnungen. Erweitert (27.11.):
//! das Wasserfass ohne Spiegelbild, die Totenglocke am Dorfrand, drei Erinnerungen an das eigene
//! Ertrinken (alle drei: eine Rumflasche mehr) und der Kokon im Spinnenschlund. Ablauf (29.11.):
//! Nach dem ersten Gespräch mit Wirt Klaas läutet die Glocke, die Gäste folgen dem Ruf ans Wasser,
//! Klaas bittet, seine Tochter Lene von der Flussbrücke zu holen; dort warten Glockenhörige und nur
//! ihr Tuch. Mit dem Tuch öffnet Jesko das Galgentor und lässt es hinter einem fallen; Sturm über
//! dem Galgenweg, ein Rastfeuer (Wiederkehr nach dem Tod), der Gehenkte; im Kokon liegt Lene.

use super::*;

/// Namen der Bereiche (Dorf in der Stadtmauer, die beiden Inseln, Brücke und Rand des Schlunds)
pub const AREAS: [&str; 4] = ["Stillwasser", "La Isla Alegre", "La Isla Oscura", "Der Schlund"];
/// Vorahnungen: Abstand zur lauernden Spinne (px) und was man denkt
const HINTS: [(f32, &str); 3] = [(1500.0, "… ein leises Rascheln …"), (1000.0, "… was bewegt sich da …?"), (640.0, "… Schritte. Viele Beine. Ganz nah …")];
/// ab diesem Abstand (px) hört man die Spinne überhaupt
const HEAR: f32 = 1700.0;
/// Bit der Totenglocke in `Save.prolog_lore`
pub const BELL: u8 = 1 << 5;
/// Bits in `Save.prolog_quest`: Jesko hat das Galgentor geöffnet, es ist hinter einem gefallen,
/// am Rastfeuer gerastet, der Gehenkte erschlagen bzw. gesehen, Festungs-Finale läuft
pub const Q_GATE: u8 = 1;
pub const Q_SHUT: u8 = 2;
pub const Q_REST: u8 = 4;
pub const Q_HANGED: u8 = 8;
pub const Q_HANG_SEEN: u8 = 16;
pub const Q_FINALE: u8 = 32;
/// man ist mit dem Fährmann nach La Isla Oscura übergesetzt (dort warten Fährmann und Floß)
pub const Q_ACROSS: u8 = 64;
/// Klaas nach der Glocke
const PLEA: [&str; 3] = [
    "Die Totenglocke … sie läutet wieder. Hörst du sie? Sie ruft uns ans Wasser, und keiner kann sich wehren.",
    "Meine Lene! Sie spült am Fluss die Krüge, an der Brücke mitten im Dorf. Wenn die Glocke sie holt …",
    "Bitte, Fremder. Bring sie mir zurück. Und halt dich fern von denen, die ins Wasser starren.",
];
/// die drei Erinnerungen an das eigene Ertrinken (Galgenweg, Gebein, Spinnenschlund)
const ECHOES: [[&str; 2]; 3] = [
    [
        "Ein Deck im Sturm. Jemand schreit deinen Namen, aber der Wind reißt ihn fort.",
        "Die »Seeschwalbe« legt sich auf die Seite. Du hältst dich an den Wanten fest – bis sie reißen.",
    ],
    [
        "Kaltes Wasser. Über dir der Mond, groß und silbern.",
        "Du siehst sein Spiegelbild auf den Wellen zerbrechen … und dann ist es fort. Als hätte es jemand aus dem Meer gefischt.",
    ],
    [
        "Grund. Stille. Dann Arme, weich wie Seide, die dich einhüllen.",
        "Eine Frauenstimme: »Die Flut kommt nicht mehr. Schlaf. Ich bewahre dich auf, bis sie wiederkehrt.«",
    ],
];

impl Game {
    /// Dunkelheit im Prolog an der Stelle des Spielers: 0 auf La Isla Alegre und in der Kneipe, 1 auf
    /// La Isla Oscura (weicher Übergang über das Wasser dazwischen)
    pub fn prolog_dark(&self) -> f32 {
        if self.zone_key != Zone::Prolog || self.world.interior_at(self.player.a.x, self.player.a.y).is_some() {
            return 0.0;
        }
        let (a, b) = self.world.prolog_dusk;
        // auf der Überfahrt zählt das Floß (die Figur steht derweil verborgen am Steg)
        let x = match (self.cutscene, self.cam_hold) {
            (Some(Cut::Crossing { .. }), Some((cx, _))) => cx,
            _ => self.player.a.x,
        };
        let t = ((x - a) / (b - a).max(1.0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Bereich des Spielers (0 Stillwasser, 1 La Isla Alegre, 2 La Isla Oscura, 3 der Schlund);
    /// gewechselt wird erst ein Stück hinter der Grenze (kein Flackern des Ortsnamens, wenn man auf
    /// ihr hin und her läuft)
    pub(super) fn prolog_area_now(&self) -> u8 {
        let (x, y) = (self.player.a.x, self.player.a.y);
        if self.world.interior_at(x, y).is_some() {
            return 0;
        }
        let n = self.world.prolog_area_of(x, y);
        let cur = self.prolog_area;
        let agree = [(28.0, 0.0), (-28.0, 0.0), (0.0, 28.0), (0.0, -28.0)].iter().filter(|&&(ox, oy)| self.world.prolog_area_of(x + ox, y + oy) == n).count();
        if n == cur || agree >= 3 {
            n
        } else {
            cur
        }
    }

    /// Musik im Prolog: im Dorf ein Shanty, im Dunkeln die Tiefe; hat man die Spinne erst gehört,
    /// verstummt die Musik und man hört nur noch ihre Schritte
    pub(super) fn prolog_music(&self) -> &'static str {
        if self.prolog_dark() < 0.35 {
            "leine"
        } else if self.prolog_hint >= 2 && !self.save.spider {
            "silence"
        } else {
            "tiefe"
        }
    }

    /// Fundstelle benutzen: 0 Wasserfass, 1–3 Erinnerungen, 4 eingesponnener Matrose
    pub(super) fn prolog_lore(&mut self, k: usize) {
        let (x, y) = self.world.prolog_lore[k];
        match k {
            0 => {
                self.sfx("bubbles");
                self.ui.whisper("Im dunklen Wasser spiegelt sich die Laterne über dir … nur dein Gesicht nicht.");
            }
            1..=3 => {
                self.save.prolog_lore |= 1 << k;
                self.sfx("discover");
                self.fx.rise("soul", x, y - 14.0, 14, 46.0, None);
                self.ui.open_dialog("Erinnerung", ECHOES[k - 1].iter().map(|s| s.to_string()).collect(), vec![]);
                if (1..=3).all(|j| self.save.prolog_lore & (1 << j) != 0) {
                    // alle drei: die Erinnerung gibt Halt – eine Rumflasche mehr
                    self.save.flasks_max += 1;
                    self.player.flasks += 1;
                    self.ui.banner("DIE ERINNERUNG KEHRT ZURÜCK", "Eine Rumflasche mehr", "big", 4.0);
                }
                self.persist(true);
            }
            _ => {
                self.save.prolog_lore |= 1 << 4;
                self.sfx("silk");
                if let Some(ci) = self.world.prolog_cocoon {
                    self.world.props[ci].hidden = true;
                }
                self.fx.burst("dust", x, y - 10.0, 12, BurstOpt { speed: Some(50.0), up: Some(30.0), ..Default::default() });
                self.fx.rise("soul", x, y - 16.0, 10, 40.0, None);
                self.gain_pearls(150, Some((x, y)));
                self.ui.open_dialog(
                    "Im Kokon",
                    [
                        "Ein Mädchen, eingesponnen in weiße Seide. Um den Hals ein Band mit einem gestickten L. Lene.",
                        "Sie ist kalt, aber ihr Gesicht ist ruhig, als schliefe sie. Die Spinne hat sie nicht gefressen – sie hat sie aufbewahrt.",
                        "In ihrer Hand ein Beutel Perlen. Fährgeld. Sie wollte hinüber, wenn die Flut kommt.",
                        "Klaas wird an seinem Tresen warten. Bis die Letzte Flut sie beide holt.",
                    ]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
                    vec![],
                );
                self.persist(true);
            }
        }
    }

    /// Schimmer über den noch nicht erinnerten Stellen
    pub(super) fn draw_prolog_echoes(&self, f: &mut Frame) {
        if !self.save.prolog || self.zone_key != Zone::Prolog {
            return;
        }
        // Lenes Tuch an der Flussbrücke (nach der Glocke): ein nasses rotes Kopftuch im Schlamm
        let (cx, cy) = self.world.prolog_cloth;
        if cx > 0.0 && self.save.prolog_lore & BELL != 0 && !self.save.items.contains_key("lenesCloth") {
            for (dx, dy, w, h, col) in [
                (-9.0, -4.0, 17.0, 7.0, [118, 32, 32, 255]),
                (-7.0, -5.0, 10.0, 3.0, [172, 58, 48, 255]),
                (5.0, 1.0, 7.0, 3.0, [88, 24, 26, 255]),
                (-11.0, 1.0, 5.0, 2.0, [96, 26, 28, 255]),
                (-2.0, -3.0, 3.0, 2.0, [230, 204, 150, 255]),
            ] {
                f.world_q(cy - 30.0, Frame::quad_rect(cx + dx, cy + dy, w, h, col, modes::SOLID, 0));
            }
            // ein Glanz, der die Stelle von Weitem verrät
            let p = 0.5 + 0.5 * (self.t * 2.3).sin();
            f.glow(cx, cy - 3.0, 22.0, [255, 210, 180, (95.0 * p) as u8]);
            f.glow(cx - 2.0, cy - 4.0, 5.0, [255, 245, 225, (200.0 * p) as u8]);
        }
        for k in 1..=3usize {
            let (x, y) = self.world.prolog_lore[k];
            if x <= 0.0 || self.save.prolog_lore & (1 << k) != 0 {
                continue;
            }
            let p = 0.6 + 0.4 * (self.t * 1.7 + k as f32 * 2.1).sin();
            // Lichtsäule, Hof und heller Kern: man soll die Stelle von Weitem sehen
            for j in 0..6 {
                let jy = y - 8.0 - j as f32 * 9.0;
                f.glow(x, jy, 12.0 - j as f32, [150, 230, 240, ((60.0 - j as f32 * 8.0) * p) as u8]);
            }
            f.glow(x, y - 16.0, 44.0 * p, [120, 210, 225, (95.0 * p) as u8]);
            f.glow(x, y - 16.0, 10.0, [230, 252, 255, (210.0 * p) as u8]);
            f.glow(x, y + 2.0, 22.0, [120, 200, 220, (60.0 * p) as u8]);
            f.light(LightDef { x, y: y - 10.0, z: 40.0, r: 110.0, col: [0.22 * p, 0.38 * p, 0.42 * p], flicker: 0.1 });
        }
    }

    /// Totenglocke am Dorfrand und aufsteigende Seelenfunken über den Erinnerungen
    fn update_prolog_lore(&mut self, dt: f32) {
        self.sync_ferry();
        self.update_bell(dt);
        self.update_prolog_gate();
        self.update_storm(dt);
        self.update_hanged();
        self.echo_t -= dt;
        if self.echo_t <= 0.0 {
            self.echo_t = 1.4;
            for k in 1..=3usize {
                let (x, y) = self.world.prolog_lore[k];
                if x > 0.0 && self.save.prolog_lore & (1 << k) == 0 && (x - self.player.a.x).hypot(y - self.player.a.y) < 700.0 {
                    self.fx.rise("soul", x, y - 12.0, 2, 26.0, None);
                }
            }
        }
    }

    /// Schritte der Spinne und Vorahnungen (solange sie noch unter der Brücke krabbelt)
    pub(super) fn update_prolog(&mut self, dt: f32) {
        if self.save.prolog && self.zone_key == Zone::Prolog && self.cutscene.is_none() && !self.sailing {
            self.update_prolog_lore(dt);
        }
        if !self.save.prolog || self.save.spider || self.zone_key != Zone::Prolog || self.sailing || self.cutscene.is_some() || self.player.state == PS::Dead {
            return;
        }
        if self.world.interior_at(self.player.a.x, self.player.a.y).is_some() {
            return;
        }
        let Some(si) = self.bosses.iter().position(|b| b.key == "spider") else { return };
        if self.bosses[si].state != BS::Dormant {
            return;
        }
        if self.bosses[si].under {
            self.update_spider_crawl(dt, si);
        }
        let (lx, ly) = (self.bosses[si].a.x, self.bosses[si].a.y);
        if self.world.prolog_lurk.0 <= 0.0 {
            return;
        }
        let d = (self.player.a.x - lx).hypot((self.player.a.y - ly) * 1.15);
        // je Schwelle einmal ein Gedanke (nie zwei auf einmal: der nächste wartet, bis der
        // vorige verklungen ist)
        let k = self.prolog_hint as usize;
        if k < HINTS.len() && d < HINTS[k].0 && self.ui.whisper_t < 0.6 {
            self.ui.whisper(HINTS[k].1);
            self.prolog_hint += 1;
            self.skitter_t = self.skitter_t.min(0.4);
        }
        // Schritte: fern ein Rascheln, nah das Klicken vieler Beine auf Fels – lauter und häufiger
        let c = ((HEAR - d) / 1300.0).clamp(0.0, 1.0);
        if c <= 0.0 {
            return;
        }
        self.skitter_t -= dt;
        if self.skitter_t <= 0.0 {
            let vol = 0.06 + 0.8 * c.powf(1.4);
            let name = if c < 0.35 { "rustle" } else { "skitter" };
            if self.sfx_vol.len() < 8 {
                self.sfx_vol.push((name, vol));
            }
            self.skitter_t = (5.5 - 4.6 * c) * (0.7 + rnd() * 0.6);
        }
    }
}

impl Game {
    /// Nach der Glocke dem Ruf ans Wasser gefolgt (Gäste der Kneipe, Fischersfrau, Fischer)
    pub fn prolog_called(&self, id: &str) -> bool {
        self.save.prolog && self.save.prolog_lore & BELL != 0 && matches!(id, "prologGuest" | "prologGuest2" | "prologDicer" | "prologDrunk" | "prologDrinker" | "prologWife" | "prologFisher")
    }

    /// Die Totenglocke läutet: die Gäste stehen auf und gehen, die Glockenhörigen steigen aus dem
    /// Bach; mit `plea` fleht Klaas danach um seine Tochter
    fn ring_bell(&mut self, plea: bool) {
        self.save.prolog_lore |= BELL;
        self.sfx("bell");
        self.shake(2.0);
        let spots: Vec<(f32, f32)> = self.npcs.iter().filter(|n| self.prolog_called(n.def.id)).map(|n| (n.a.x, n.a.y)).collect();
        for (x, y) in spots {
            self.fx.rise("soul", x, y - 16.0, 6, 30.0, None);
        }
        self.ui.whisper("Dong … dong … Wer die Glocke hört, steht auf wie an Fäden gezogen und geht hinaus zum Wasser.");
        self.plea_t = plea.then_some(2.4);
        self.prolog_spawn |= 1;
        self.persist(true);
    }

    /// Glocke nach dem ersten Gespräch mit Klaas (`plea_t` < 0: wartet, bis es vorbei ist), dann
    /// sein Flehen; spätestens am Galgentor läutet sie von selbst
    fn update_bell(&mut self, dt: f32) {
        match self.plea_t {
            Some(t) if t < 0.0 => {
                if self.ui.dialog.is_none() {
                    self.ring_bell(true);
                }
            }
            Some(t) => {
                let t = t - dt;
                if t <= 0.0 && self.ui.dialog.is_none() {
                    self.plea_t = None;
                    self.ui.open_dialog("Wirt Klaas", PLEA.iter().map(|s| s.to_string()).collect(), vec![]);
                } else {
                    self.plea_t = Some(t.max(0.0));
                }
            }
            None => {}
        }
        if self.save.prolog_lore & BELL == 0 && self.plea_t.is_none() {
            if let Some((_, gx, gy)) = self.world.prolog_gate {
                if (self.player.a.x - gx).hypot(self.player.a.y - gy) < 240.0 {
                    self.ring_bell(false);
                }
            }
        }
    }

    /// Galgentor (Haupttor der Stadtmauer): zu, bis Jesko es öffnet; fällt hinter einem zu, sobald man
    /// draußen ein Stück vom Tor weg ist, und bleibt von draußen zu (von drinnen – nach dem Erwachen am
    /// Tresen – öffnet es wieder)
    fn update_prolog_gate(&mut self) {
        let Some((pi, gx, gy)) = self.world.prolog_gate else { return };
        let q = self.save.prolog_quest;
        let (px, py) = (self.player.a.x, self.player.a.y);
        let away = (px - gx).hypot(py - gy);
        let inside = self.world.prolog_town_at(px, py) || self.world.interior_at(px, py).is_some();
        if q & Q_GATE != 0 && q & Q_SHUT == 0 && !inside && away > 90.0 {
            self.save.prolog_quest |= Q_SHUT;
            self.world.props[pi].hidden = false;
            for &k in &self.world.prolog_gate_extra {
                self.world.props[k].hidden = false;
            }
            self.sfx("heavy");
            self.sfx("chain");
            self.shake(6.0);
            self.fx.burst("dust", gx, gy + 6.0, 18, BurstOpt { speed: Some(90.0), up: Some(30.0), ..Default::default() });
            self.ui.whisper("Hinter dir rasselt das Gitter herab. Jesko, durch die Stäbe: »Bring sie heim …«");
            self.persist(true);
            return;
        }
        let want = if q & Q_GATE == 0 {
            Some(true)
        } else if q & Q_SHUT == 0 {
            Some(false)
        } else if away < 64.0 {
            None
        } else {
            Some(!inside)
        };
        if let Some(shut) = want {
            if self.world.props[pi].hidden == shut {
                self.world.props[pi].hidden = !shut;
                for &k in &self.world.prolog_gate_extra {
                    self.world.props[k].hidden = !shut;
                }
                if away < 600.0 {
                    self.sfx(if shut { "thud" } else { "chain" });
                }
            }
        }
    }

    /// Sturm nach der Glocke: Regen nimmt nach Süden zu (`env`), Blitze und fernes Grollen über dem
    /// Galgenweg
    fn update_storm(&mut self, dt: f32) {
        if self.save.prolog_lore & BELL == 0 || self.prolog_dark() < 0.12 || self.world.interior_at(self.player.a.x, self.player.a.y).is_some() {
            return;
        }
        self.storm_t -= dt;
        if self.storm_t <= 0.0 {
            self.storm_t = 6.0 + rnd() * 9.0;
            self.lightning = 0.3 + rnd() * 0.3;
            if self.sfx_vol.len() < 8 {
                self.sfx_vol.push(("cannon", 0.18 + rnd() * 0.15));
            }
        }
    }

    /// Regen im Prolog nach der Glocke (0 im Dorf, kräftig im Süden)
    pub fn prolog_storm(&self) -> f32 {
        if self.save.prolog && self.save.prolog_lore & BELL != 0 {
            0.25 + 0.5 * self.prolog_dark()
        } else {
            0.0
        }
    }

    /// Der Gehenkte: tritt unter seinem Galgen hervor, wenn man naht; erschlagen bleibt er tot
    fn update_hanged(&mut self) {
        let q = self.save.prolog_quest;
        if q & Q_HANGED != 0 {
            return;
        }
        let Some(i) = self.enemies.iter().position(|e| e.valid && self.edefs[e.def].key == "hanged") else { return };
        let (ex, ey) = (self.enemies[i].a.x, self.enemies[i].a.y);
        if self.enemies[i].hp <= 0.0 {
            self.save.prolog_quest |= Q_HANGED;
            self.ui.whisper("Der Strick um seinen Hals war keine Hanfschnur. Es war Spinnenseide.");
            self.persist(true);
            return;
        }
        if q & Q_HANG_SEEN == 0 && (self.player.a.x - ex).hypot(self.player.a.y - ey) < 230.0 {
            self.save.prolog_quest |= Q_HANG_SEEN;
            self.ui.banner("DER GEHENKTE", "Der Strick reißt", "big", 2.6);
            self.sfx("chain");
            self.sfx("heavy");
            self.shake(4.0);
            self.fx.burst("dust", ex, ey, 16, BurstOpt { speed: Some(80.0), up: Some(40.0), ..Default::default() });
        }
    }

    /// Gegner des Prolog-Ablaufs (1 Glockenhörige am Bach, 2 der Gehenkte)
    pub(super) fn prolog_spawns(&mut self, art: &Art, which: u8) {
        if !self.save.prolog {
            return;
        }
        let q = self.save.prolog_quest;
        let mut list: Vec<(&'static str, f32, f32, bool)> = vec![];
        if which & 1 != 0 && self.save.prolog_lore & BELL != 0 && q & Q_SHUT == 0 {
            list.extend(self.world.prolog_bell_spawns.iter().map(|&(x, y)| ("bellDrown", x, y, false)));
        }
        if which & 2 != 0 && q & Q_HANGED == 0 && self.world.prolog_hanged.0 > 0.0 {
            let (x, y) = self.world.prolog_hanged;
            list.push(("hanged", x, y, true));
        }
        for (kind, x, y, elite) in list {
            let e = self.make_enemy(&Spawn { kind, x, y, elite, lvl: 0 }, art);
            self.enemies.push(e);
        }
    }

    /// Lenes Tuch an der Flussbrücke aufheben
    pub(super) fn take_cloth(&mut self) {
        let (x, y) = self.world.prolog_cloth;
        self.fx.rise("soul", x, y - 6.0, 6, 24.0, None);
        self.give_item("lenesCloth");
        self.timers.push((5.4, Timed::Whisper("Kleine Fußspuren im Schlamm, die Gasse hinunter – zum Galgentor in der Stadtmauer.".into())));
        self.persist(true);
    }

    /// Am Rastfeuer des Galgenwegs: Leben, Flaschen, Gegner kehren zurück; nach dem Tod erwacht man hier
    pub(super) fn prolog_rest_at(&mut self, art: &Art) {
        let Some((_, fx, fy)) = self.world.prolog_rest else { return };
        let first = self.save.prolog_quest & Q_REST == 0;
        self.save.prolog_quest |= Q_REST;
        self.player.state = PS::Sit;
        let (px, py) = (self.player.a.x, self.player.a.y);
        self.player.a.face(fx - px, fy - py);
        let d = derived(&self.save);
        self.player.hp = d.max_hp;
        self.player.st = d.max_st;
        self.player.mp = d.max_mp;
        self.player.flasks = self.save.flasks_max;
        self.player.phials = self.save.phials_max;
        self.sfx("kindle");
        self.fx.burst("ember", fx, fy - 10.0, 14, BurstOpt { speed: Some(70.0), up: Some(60.0), ..Default::default() });
        self.spawn_all(art);
        if first {
            self.ui.banner("RASTFEUER", "Stirbst du, erwachst du hier", "big", 3.4);
        } else {
            self.ui.toast("Die Glut wärmt. Leben und Rum sind aufgefüllt.");
        }
        self.persist(true);
    }

    /// Wo man im Prolog nach dem Tod wieder zu sich kommt: am Rastfeuer, sonst am Tresen
    pub(super) fn prolog_revive_at(&self) -> (f32, f32) {
        match self.world.prolog_rest {
            Some((_, x, y)) if self.save.prolog_quest & Q_REST != 0 => (x + 30.0, y + 22.0),
            _ => self.world.prolog_start,
        }
    }
}

impl Game {
    /// Prüfung der Startinsel (`&reach`): Flutfüllung über die echte Spielkollision (8-px-Raster,
    /// Radius 9, Ebenenmaske des Ausgangspunkts wie bei `World::mv`) ab der Kneipentür bzw. dem
    /// Anleger der Spinneninsel, mit geschlossenem und offenem Galgentor. Jede Zeile meldet einen Ort,
    /// ob er erreichbar ist und ob das stimmt. `true`, wenn alles stimmt.
    pub fn reach_test(&mut self) -> bool {
        let (x0, y0, x1, y1) = crate::world::PROLOG;
        let ts = TS as f32;
        let (ax, ay) = (x0 as f32 * ts, y0 as f32 * ts);
        let (nx, ny) = (((x1 - x0) * TS / 8) as usize, ((y1 - y0) * TS / 8) as usize);
        let hit = |seen: &[bool], p: (f32, f32)| -> bool {
            for dj in -3i32..=3 {
                for di in -3i32..=3 {
                    let (i, j) = (((p.0 - ax) / 8.0).floor() as i32 + di, ((p.1 - ay) / 8.0).floor() as i32 + dj);
                    if i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < ny && seen[j as usize * nx + i as usize] {
                        return true;
                    }
                }
            }
            false
        };
        let d = Zone::Prolog.def();
        let t = |dx: f32, dy: f32| ((d.cx as f32 + dx) * ts + 16.0, (d.cy as f32 + dy) * ts + 16.0);
        let w = &self.world;
        let rest = w.prolog_rest.map(|r| (r.1 + 30.0, r.2 + 24.0)).unwrap_or((0.0, 0.0));
        let ar = w.arenas.get("prolog").map(|a| (a.x, a.y)).unwrap_or((0.0, 0.0));
        let (cfx, cfy) = w.prolog_coffin;
        let gate_props: Vec<usize> = w.prolog_gate.map(|g| g.0).into_iter().chain(w.prolog_gate_extra.iter().copied()).collect();
        let spot = |k: &str| w.prolog_spot(k).unwrap_or((0.0, 0.0));
        let village: Vec<(&str, (f32, f32))> = vec![
            ("Dorfplatz", spot("dorf")),
            ("Flussbrücke", w.prolog_creek),
            ("Lenes Tuch", w.prolog_cloth),
            ("Westviertel", t(-70.0, 5.0)),
            ("Nordgasse am Fluss", t(-55.5, -8.0)),
            ("Jesko am Tor", t(-54.5, 20.5)),
        ];
        let gate_at = w.prolog_gate.map(|g| (g.1, g.2)).unwrap_or((0.0, 0.0));
        let gallows = w.props.iter().find(|p| p.kind == "gallows0" && w.zone_at(p.x, p.y) == Zone::Prolog);
        let gallows_ok = gallows.is_some_and(|p| !p.hidden);
        let gal = gallows.map(|p| (p.x, p.y + 40.0)).unwrap_or((0.0, 0.0));
        let mut beyond: Vec<(&str, (f32, f32))> = vec![
            ("vor dem Galgentor", (gate_at.0, gate_at.1 + 3.0 * ts)),
            ("vor dem Galgen", gal),
            ("Rastfeuer", rest),
            ("Stege", spot("hafen")),
            ("Fährsteg", w.prolog_ferry[0]),
            ("Leuchtturm von Alegre", spot("leuchtturm")),
        ];
        for &p in &w.prolog_gallows_walk {
            beyond.push(("Weg des Fährmanns zum Galgen", p));
        }
        let ar2 = w.arenas.get("prolog2").map(|a| (a.x, a.y)).unwrap_or((0.0, 0.0));
        let bridge = match (w.prolog_walkway.get(2), w.prolog_walkway.get(3)) {
            (Some(a), Some(b)) => ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5),
            _ => (0.0, 0.0),
        };
        let isle: Vec<(&str, (f32, f32))> = vec![
            ("Strand", spot("strand")),
            ("Plateau vor dem Schlund", spot("schlund")),
            ("Revier am Brückenkopf Nordost", ar),
            ("Revier am Brückenkopf Südwest", ar2),
            ("Brücke über dem Schlund", bridge),
            ("Stehplatz vor dem Sarg", (cfx, cfy + 24.0)),
            ("Lenes Kokon", (w.prolog_lore[4].0, w.prolog_lore[4].1 + 30.0)),
            ("Erinnerung im Gebein", w.prolog_lore[2]),
            ("Erinnerung am dunklen Leuchtturm", w.prolog_lore[3]),
            ("Oststeg", t(60.5, -33.0)),
        ];
        let door = w.prolog_door;
        let landing = w.prolog_ferry[1];
        let mut ok = true;
        let mut report = |name: &str, test: &str, got: bool, want: bool| {
            let good = got == want;
            ok &= good;
            bevy::log::info!("REACH {} {test}: {name} erreichbar={got} erwartet={want}", if good { "ok" } else { "FEHLER" });
        };
        // A: Tor zu
        for &pi in &gate_props {
            self.world.props[pi].hidden = false;
        }
        let (a, ja) = self.reach_flood(door);
        for (n, p) in &village {
            report(n, "Tor zu", hit(&a, *p), true);
        }
        for (n, p) in &beyond {
            report(n, "Tor zu", hit(&a, *p), false);
        }
        report("Galgen auf dem Galgenplatz (sichtbar)", "Requisit", gallows_ok, true);
        // B: Tor offen
        for &pi in &gate_props {
            self.world.props[pi].hidden = true;
        }
        let (b, _) = self.reach_flood(door);
        for (n, p) in &beyond {
            report(n, "Tor offen", hit(&b, *p), true);
        }
        for &pi in &gate_props {
            self.world.props[pi].hidden = false;
        }
        // C: La Isla Oscura ab dem Anleger (dorthin nur mit dem Fährmann)
        let (c, jc) = self.reach_flood(landing);
        for (name, p, seen) in [("Kneipentür", door, &a), ("Anleger", landing, &c)] {
            let w = &self.world;
            let (tx, ty) = ((p.0 / ts) as i32, (p.1 / ts) as i32);
            let i = (ty * crate::world::MW + tx) as usize;
            bevy::log::info!(
                "REACH info Start {name} bei {:.0},{:.0}: blockiert={} Ebene={} Maske={} Boden={:?} Felder={}",
                p.0,
                p.1,
                w.blocked(p.0, p.1, 9.0, false, None),
                w.level[i],
                w.level_mask(p.0, p.1),
                w.ground[i],
                seen.iter().filter(|v| **v).count()
            );
        }
        for (n, p) in &isle {
            report(n, "Oscura", hit(&c, *p), true);
        }
        report("Dorf (zu Fuß von La Isla Oscura)", "Oscura", hit(&c, door), false);

        // Sackgassen: von jedem erreichten Feld muss der Weg zurück zum Start führen (umgekehrte
        // Flutfüllung mit denselben Zugregeln); was erreichbar ist, aber nicht zurück, ist eine Falle
        let d0 = Zone::Prolog.def();
        for (name, seen, jumps, start) in [("Alegre", &a, &ja, door), ("Oscura", &c, &jc, landing)] {
            let r = self.reach_back(seen, jumps, start);
            let mut trap: Vec<bool> = (0..nx * ny).map(|k| seen[k] && !r[k]).collect();
            let mut found = 0;
            for k0 in 0..nx * ny {
                if !trap[k0] {
                    continue;
                }
                // zusammenhängende Falle: Größe und Mitte (Kacheln relativ zur Inselmitte)
                let (mut n, mut sx, mut sy) = (0usize, 0.0f32, 0.0f32);
                let mut q = vec![k0];
                trap[k0] = false;
                while let Some(k) = q.pop() {
                    n += 1;
                    let (i, j) = ((k % nx) as i32, (k / nx) as i32);
                    sx += ax + i as f32 * 8.0;
                    sy += ay + j as f32 * 8.0;
                    for (di, dj) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                        let (ni, nj) = (i + di, j + dj);
                        if ni >= 0 && nj >= 0 && (ni as usize) < nx && (nj as usize) < ny {
                            let kk = nj as usize * nx + ni as usize;
                            if trap[kk] {
                                trap[kk] = false;
                                q.push(kk);
                            }
                        }
                    }
                }
                if n >= 4 {
                    found += 1;
                    let (mx, my) = (sx / n as f32 / ts - d0.cx as f32, sy / n as f32 / ts - d0.cy as f32);
                    if found <= 12 {
                        bevy::log::info!("REACH FEHLER Falle ({name}): {n} Felder um Kachel {mx:.0},{my:.0} (kein Rückweg)");
                    }
                }
            }
            report(&format!("Sackgassen ohne Rückweg ({name})"), &format!("{found} Stück"), found > 0, false);
        }
        bevy::log::info!("REACH ENDE {}", if ok { "alles ok" } else { "FEHLER" });
        ok
    }

    /// Raster der Prüfung: Ursprung (px) und Größe in Feldern à 8 px
    fn reach_grid() -> (f32, f32, usize, usize) {
        let (x0, y0, x1, y1) = crate::world::PROLOG;
        ((x0 * TS) as f32, (y0 * TS) as f32, ((x1 - x0) * TS / 8) as usize, ((y1 - y0) * TS / 8) as usize)
    }

    /// Flutfüllung mit der echten Kollision (Radius 9, Ebenenmaske wie bei `World::mv`) samt den
    /// Sprüngen eine Ebene hinab (`jump_target`, acht Richtungen). Liefert die erreichten Felder und
    /// die Sprünge (von, nach) für den Rückweg-Test.
    fn reach_flood(&self, start: (f32, f32)) -> (Vec<bool>, Vec<(usize, usize)>) {
        let (ax, ay, nx, ny) = Self::reach_grid();
        let w = &self.world;
        let mut seen = vec![false; nx * ny];
        let mut jumps = vec![];
        let cell = |x: f32, y: f32| -> Option<usize> {
            let (i, j) = (((x - ax) / 8.0).floor(), ((y - ay) / 8.0).floor());
            (i >= 0.0 && j >= 0.0 && (i as usize) < nx && (j as usize) < ny).then(|| j as usize * nx + i as usize)
        };
        let Some(s0) = cell(start.0, start.1) else { return (seen, jumps) };
        let mut q = std::collections::VecDeque::new();
        seen[s0] = true;
        q.push_back(s0);
        let dirs = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];
        while let Some(k) = q.pop_front() {
            let (i, j) = ((k % nx) as i32, (k / nx) as i32);
            let (px, py) = (ax + i as f32 * 8.0 + 4.0, ay + j as f32 * 8.0 + 4.0);
            let mask = w.level_mask(px, py);
            for (di, dj) in dirs {
                let (ni, nj) = (i + di, j + dj);
                if ni < 0 || nj < 0 || ni as usize >= nx || nj as usize >= ny {
                    continue;
                }
                let kk = nj as usize * nx + ni as usize;
                let (qx, qy) = (ax + ni as f32 * 8.0 + 4.0, ay + nj as f32 * 8.0 + 4.0);
                let walk = !w.blocked(qx, qy, 9.0, false, Some(mask));
                if walk && !seen[kk] {
                    seen[kk] = true;
                    q.push_back(kk);
                }
                // an einer Kante: hinabspringen
                if !walk {
                    let l = (di as f32).hypot(dj as f32);
                    if let Some((lx, ly)) = self.jump_target(px, py, di as f32 / l, dj as f32 / l) {
                        if let Some(t) = cell(lx, ly) {
                            jumps.push((k, t));
                            if !seen[t] {
                                seen[t] = true;
                                q.push_back(t);
                            }
                        }
                    }
                }
            }
        }
        (seen, jumps)
    }

    /// Umgekehrte Flutfüllung: alle erreichten Felder, von denen man (gehend oder springend) zum
    /// Start zurückkommt
    fn reach_back(&self, seen: &[bool], jumps: &[(usize, usize)], start: (f32, f32)) -> Vec<bool> {
        let (ax, ay, nx, ny) = Self::reach_grid();
        let w = &self.world;
        let mut r = vec![false; nx * ny];
        let (si, sj) = (((start.0 - ax) / 8.0).floor() as i32, ((start.1 - ay) / 8.0).floor() as i32);
        if si < 0 || sj < 0 || si as usize >= nx || sj as usize >= ny {
            return r;
        }
        // Sprünge rückwärts: Ziel → Absprungfelder
        let mut from: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
        for &(a, b) in jumps {
            from.entry(b).or_default().push(a);
        }
        let mut q = std::collections::VecDeque::new();
        let s0 = sj as usize * nx + si as usize;
        r[s0] = true;
        q.push_back(s0);
        while let Some(k) = q.pop_front() {
            let (i, j) = ((k % nx) as i32, (k / nx) as i32);
            let (cx, cy) = (ax + i as f32 * 8.0 + 4.0, ay + j as f32 * 8.0 + 4.0);
            for (di, dj) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (ni, nj) = (i + di, j + dj);
                if ni < 0 || nj < 0 || ni as usize >= nx || nj as usize >= ny {
                    continue;
                }
                let kk = nj as usize * nx + ni as usize;
                if r[kk] || !seen[kk] {
                    continue;
                }
                let (px, py) = (ax + ni as f32 * 8.0 + 4.0, ay + nj as f32 * 8.0 + 4.0);
                if !w.blocked(cx, cy, 9.0, false, Some(w.level_mask(px, py))) {
                    r[kk] = true;
                    q.push_back(kk);
                }
            }
            if let Some(v) = from.get(&k) {
                for &a in v {
                    if !r[a] && seen[a] {
                        r[a] = true;
                        q.push_back(a);
                    }
                }
            }
        }
        r
    }
}
