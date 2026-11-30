//! Überfahrt mit dem Fährmann (Startinsel, Entwurf 4): vom Steg der Galgeninsel zum Anleger der
//! Spinneninsel und zurück. Die Barke gleitet übers Wasser (die Kamera folgt), der Fährmann rudert
//! im Heck, die Spielfigur sitzt im Bug; danach steht man am anderen Ufer. Fährmann und Barke warten
//! immer an dem Ufer, an dem man zuletzt angekommen ist (`Save.prolog_quest` & `Q_ACROSS`).

use super::prolog::Q_ACROSS;
use super::*;

/// Dauer der Überfahrt (s)
pub const CROSS_T: f32 = 8.5;

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Game {
    /// Ist man (mit dem Fährmann) zur Spinneninsel übergesetzt?
    pub fn prolog_across(&self) -> bool {
        self.save.prolog_quest & Q_ACROSS != 0
    }

    /// Der Fährmann mit dieser Kennung ist gerade nicht an seinem Steg (unterwegs oder am anderen Ufer)
    pub fn ferry_away(&self, id: &str) -> bool {
        let crossing = matches!(self.cutscene, Some(Cut::Crossing { .. }));
        match id {
            "prologFerry" => crossing || self.prolog_across(),
            "prologFerry2" => crossing || !self.prolog_across(),
            _ => false,
        }
    }

    /// Barken an den Stegen: nur dort, wo der Fährmann wartet
    pub(super) fn sync_ferry(&mut self) {
        let crossing = matches!(self.cutscene, Some(Cut::Crossing { .. }));
        let across = self.prolog_across();
        if let [b0, b1] = self.world.prolog_boats[..] {
            self.world.props[b0].hidden = crossing || across;
            self.world.props[b1].hidden = crossing || !across;
        }
    }

    /// Ablegen (aus dem Gespräch mit dem Fährmann)
    pub(super) fn start_crossing(&mut self) {
        self.end_talk();
        let to_si = !self.prolog_across();
        self.lock = None;
        self.player.hidden = true;
        self.player.state = PS::Free;
        self.sfx("waves");
        self.cutscene = Some(Cut::Crossing { t: 0.0, to_si });
        self.sync_ferry();
    }

    /// Lage der Barke zur Zeit t (sanft an- und ablegen, leichtes Schaukeln)
    fn boat_at(&self, t: f32, to_si: bool) -> (f32, f32) {
        let (Some(&b0), Some(&b1)) = (self.world.prolog_boats.first(), self.world.prolog_boats.get(1)) else { return (self.player.a.x, self.player.a.y) };
        let (p0, p1) = ((self.world.props[b0].x, self.world.props[b0].y), (self.world.props[b1].x, self.world.props[b1].y));
        let (a, b) = if to_si { (p0, p1) } else { (p1, p0) };
        let k = ease(t / CROSS_T);
        let sway = (t * 1.7).sin() * 3.0 * (1.0 - (2.0 * k - 1.0).abs());
        (a.0 + (b.0 - a.0) * k + sway, a.1 + (b.1 - a.1) * k)
    }

    /// Ein Bild der Überfahrt; `true`, wenn sie vorbei ist
    pub(super) fn update_crossing(&mut self, t0: f32, t: f32, to_si: bool) -> bool {
        let (x, y) = self.boat_at(t, to_si);
        self.cam_hold = Some((x, y - 30.0));
        // Ruderschläge
        if (t * 1.1).floor() != (t0 * 1.1).floor() && t < CROSS_T - 0.8 && self.sfx_vol.len() < 8 {
            self.sfx_vol.push(("plunge", 0.18));
        }
        if t0 < 2.0 && t >= 2.0 {
            self.ui.whisper(if to_si { "Das Wasser wird dunkler, je weiter die Barke gleitet … bis es schwarz ist wie Tinte." } else { "Hinter dir versinkt die Spinneninsel im Dunkel. Vorn leuchtet der Turm von Stillwasser." });
        }
        if t < CROSS_T {
            return false;
        }
        if to_si {
            self.save.prolog_quest |= Q_ACROSS;
        } else {
            self.save.prolog_quest &= !Q_ACROSS;
        }
        // man steigt neben dem Fährmann aus (in Reichweite für das nächste Gespräch)
        let id = if to_si { "prologFerry2" } else { "prologFerry" };
        let (fx, fy) = self.world.prolog_ferry[if to_si { 1 } else { 0 }];
        let (px, py) = self.npcs.iter().find(|n| n.def.id == id).map(|n| (n.a.x - 34.0, n.a.y - 4.0)).unwrap_or((fx, fy + if to_si { 12.0 } else { -12.0 }));
        self.player.a.x = px;
        self.player.a.y = py;
        self.player.a.face(1.0, if to_si { 0.4 } else { -0.4 });
        self.player.hidden = false;
        self.player.state = PS::Free;
        self.cam_hold = None;
        self.cam_f = (self.player.a.x, self.player.a.y);
        self.last_safe = self.cam_f;
        self.persist(true);
        true
    }

    /// Barke mit Fährmann (Heck, rudernd, Laterne) und Spielfigur (Bug, sitzend)
    pub(super) fn draw_crossing(&self, art: &Art, f: &mut Frame) {
        let Some(Cut::Crossing { t, to_si }) = self.cutscene else { return };
        let (x, y) = self.boat_at(t, to_si);
        if let Some(def) = art.prop("plRowboat") {
            f.sprite_z(&def.spr, x, y, y, SprOpt::default());
        }
        let dir = if to_si { 1.0 } else { -1.0 };
        if let Some(sh) = art.chars.get("ferryman") {
            let mut a = crate::game::actors::Actor::new(x - 14.0 * dir, y - 5.0);
            a.anim = "atk";
            a.frame = ((t * 1.1).fract() * 3.0).min(2.9);
            a.face(dir, 0.6);
            draw::draw_char(f, sh, &a, 0, [255, 255, 255, 255], 0.0);
            f.light(LightDef { x: a.x, y: a.y - 20.0, z: 40.0, r: 170.0, col: [0.5, 0.95, 0.9], flicker: 0.08 });
        }
        let mut p = self.player.a;
        p.x = x + 12.0 * dir;
        p.y = y - 3.0;
        p.anim = "sit";
        p.frame = 0.0;
        p.face(dir, 0.3);
        draw::draw_char(f, &art.player, &p, 0, [255, 255, 255, 255], 0.0);
    }
}
