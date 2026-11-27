//! Prolog (Stillwasser, Nutzerwunsch 8.11.): Licht und Ortsnamen nach Lage – das Dorf der
//! Ertrunkenen hell, der Galgenweg in der Dämmerung, der Spinnenschlund dunkel –, die Schritte der
//! lauernden Spinne (je näher, desto lauter und häufiger) und drei Vorahnungen. Erweitert (27.11.):
//! das Wasserfass ohne Spiegelbild, die Totenglocke am Dorfrand, drei Erinnerungen an das eigene
//! Ertrinken (alle drei: eine Rumflasche mehr) und der eingesponnene Matrose im Spinnenschlund.

use super::*;

/// Namen der drei Bereiche (Dorf, Galgenweg, Spinnenschlund)
pub const AREAS: [&str; 3] = ["Stillwasser", "Galgenweg", "Spinnenschlund"];
/// Vorahnungen: Abstand zur lauernden Spinne (px) und was man denkt
const HINTS: [(f32, &str); 3] = [(1500.0, "… ein leises Rascheln …"), (1000.0, "… was bewegt sich da …?"), (640.0, "… Schritte. Viele Beine. Ganz nah …")];
/// ab diesem Abstand (px) hört man die Spinne überhaupt
const HEAR: f32 = 1700.0;
/// Bit der Totenglocke in `Save.prolog_lore`
const BELL: u8 = 1 << 5;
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
    /// Dunkelheit im Prolog an der Stelle des Spielers: 0 im Dorf und in der Kneipe, 1 im
    /// Spinnenschlund (weicher Übergang durch den Galgenweg)
    pub fn prolog_dark(&self) -> f32 {
        if self.zone_key != Zone::Prolog || self.world.interior_at(self.player.a.x, self.player.a.y).is_some() {
            return 0.0;
        }
        let (a, b) = self.world.prolog_dusk;
        let t = ((self.player.a.y - a) / (b - a).max(1.0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Bereich an einer Zeile (0 Dorf, 1 Galgenweg, 2 Spinnenschlund)
    fn prolog_area_at(&self, y: f32) -> u8 {
        let (a, b) = self.world.prolog_areas;
        if y < a {
            0
        } else if y < b {
            1
        } else {
            2
        }
    }

    /// Bereich des Spielers; gewechselt wird erst ein Stück hinter der Grenze (kein Flackern des
    /// Ortsnamens, wenn man auf ihr hin und her läuft)
    pub(super) fn prolog_area_now(&self) -> u8 {
        if self.world.interior_at(self.player.a.x, self.player.a.y).is_some() {
            return 0;
        }
        let y = self.player.a.y;
        let n = self.prolog_area_at(y);
        let cur = self.prolog_area;
        if n == cur || (n > cur && self.prolog_area_at(y - 24.0) == n) || (n < cur && self.prolog_area_at(y + 24.0) == n) {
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
                    "Eingesponnener Matrose",
                    [
                        "Luft … endlich. Du hast mich herausgeschnitten?",
                        "Sie hat mich nicht gefressen. Sie frisst keinen von uns. Sie wickelt uns ein und legt uns an den Abgrund … als warte sie auf etwas.",
                        "Auf eine Flut, glaub ich. Die alte Flut, die uns heimträgt. Sie wartet schon so lange …",
                        "Geh nur. Ich bleib bei den anderen. Wenn die Flut kommt, will ich bereit sein.",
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
        if self.prolog_area >= 1 && self.save.prolog_lore & BELL == 0 {
            self.save.prolog_lore |= BELL;
            self.sfx("bell");
            self.shake(1.5);
            self.ui.whisper("Klaas, von fern: »Nicht nach Süden! Da unten wartet nur die Flut …«");
        }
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

    /// Schritte der Spinne und Vorahnungen (solange sie noch in der Klippenwand lauert)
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
        let (lx, ly) = (self.world.prolog_lurk.0, self.world.prolog_lurk_top);
        if lx <= 0.0 {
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
