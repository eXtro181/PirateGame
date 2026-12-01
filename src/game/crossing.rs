//! Überfahrt mit dem Fährmann (Startgebiet): vom Fährsteg von La Isla Alegre zum Anleger von La
//! Isla Oscura und zurück. Das Fährfloß folgt einem Kurs über offenes Wasser (`World.prolog_ferry_path`, A*
//! um die Küsten herum), dreht sich in Fahrtrichtung (16 Kurse wie die Schiffe), der Fährmann
//! stakt am Heck, die Spielfigur steht am Bug; danach steht man am anderen Ufer neben ihm.
//! Fährmann und Floß warten immer an dem Ufer, an dem man zuletzt angekommen ist
//! (`Save.prolog_quest` & `Q_ACROSS`).

use super::prolog::Q_ACROSS;
use super::*;
use std::f32::consts::{PI, TAU};

/// Fahrt in px/s (Dauer = Kurslänge / Tempo, 6 bis 14 s)
const SPEED: f32 = 85.0;

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Kurs 0..16 (0 = Norden, im Uhrzeigersinn) → gerendertes Bild 0..=8 und gespiegelt
fn raft_frame(h: f32) -> (usize, bool) {
    let d = ((h / (TAU / 16.0)).round() as i32).rem_euclid(16) as usize;
    if d <= 8 {
        (d, false)
    } else {
        (16 - d, true)
    }
}

impl Game {
    /// Ist man (mit dem Fährmann) nach La Isla Oscura übergesetzt?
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

    /// Flöße an den Stegen: nur dort, wo der Fährmann wartet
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

    /// Kurs dieser Fahrt (Weltpixel) und seine Länge
    fn ferry_course(&self, to_si: bool) -> (Vec<(f32, f32)>, f32) {
        let mut pts = self.world.prolog_ferry_path.clone();
        if pts.len() < 2 {
            pts = self.world.prolog_boats.iter().map(|&i| (self.world.props[i].x, self.world.props[i].y)).collect();
        }
        if !to_si {
            pts.reverse();
        }
        let len = pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
        (pts, len)
    }

    /// Dauer der Überfahrt (s)
    pub fn cross_t(&self, to_si: bool) -> f32 {
        (self.ferry_course(to_si).1 / SPEED).clamp(6.0, 14.0)
    }

    /// Lage und Kurs des Floßes zur Zeit t: sanft ab- und anlegen, der Bug zeigt in Fahrtrichtung
    fn raft_at(&self, t: f32, to_si: bool) -> (f32, f32, f32) {
        let (pts, len) = self.ferry_course(to_si);
        if pts.len() < 2 {
            return (self.player.a.x, self.player.a.y, PI);
        }
        let at = |s: f32| -> (f32, f32) {
            let mut rest = s.clamp(0.0, len);
            for w in pts.windows(2) {
                let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
                if rest <= l && l > 0.0 {
                    let u = rest / l;
                    return (w[0].0 + (w[1].0 - w[0].0) * u, w[0].1 + (w[1].1 - w[0].1) * u);
                }
                rest -= l;
            }
            pts[pts.len() - 1]
        };
        let s = ease(t / self.cross_t(to_si)) * len;
        let (x, y) = at(s);
        // Fahrtrichtung aus dem Kurs ein Stück voraus und zurück (am Ende die letzte Richtung)
        let (a, b) = (at((s - 24.0).max(0.0)), at((s + 24.0).min(len)));
        let (a, b) = if (b.0 - a.0).hypot(b.1 - a.1) < 1.0 { (at(len - 30.0), at(len)) } else { (a, b) };
        let h = (b.0 - a.0).atan2(-(b.1 - a.1));
        // leichtes Schaukeln quer zur Fahrt
        let sway = (t * 1.6).sin() * 1.5;
        (x + h.cos() * sway, y + h.sin() * sway, h)
    }

    /// Ein Bild der Überfahrt; `true`, wenn sie vorbei ist
    pub(super) fn update_crossing(&mut self, t0: f32, t: f32, to_si: bool) -> bool {
        let (x, y, _) = self.raft_at(t, to_si);
        self.cam_hold = Some((x, y - 30.0));
        let total = self.cross_t(to_si);
        // Stakenstöße
        if (t * 0.8).floor() != (t0 * 0.8).floor() && t < total - 0.8 && self.sfx_vol.len() < 8 {
            self.sfx_vol.push(("plunge", 0.16));
        }
        if t0 < 2.0 && t >= 2.0 {
            self.ui.whisper(if to_si { "Das Wasser wird dunkler, je weiter das Floß gleitet … bis es schwarz ist wie Tinte." } else { "Hinter dir versinkt La Isla Oscura im Dunkel. Vorn leuchtet der rot-weiße Turm von La Isla Alegre." });
        }
        if t < total {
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

    /// Floß (im Kurs gedreht), der Fährmann am Heck mit Staken und Laterne, die Spielfigur am Bug
    pub(super) fn draw_crossing(&self, art: &Art, f: &mut Frame) {
        let Some(Cut::Crossing { t, to_si }) = self.cutscene else { return };
        let (x, y, h) = self.raft_at(t, to_si);
        let (fwd, side) = ((h.sin(), -h.cos()), (h.cos(), h.sin()));
        // Punkt auf dem Floß: längs (Bug +), quer (Steuerbord +), Weltpixel
        let deck = |along: f32, across: f32| (x + fwd.0 * along + side.0 * across, y + fwd.1 * along + side.1 * across);
        let (k, flip) = raft_frame(h);
        let stern = deck(-21.0, 0.0);
        let bow = deck(12.0, 0.0);
        if let Some(def) = art.prop(&format!("ferryRaft{k}")) {
            // vor beiden Figuren zeichnen (sie stehen darauf)
            f.sprite_z(&def.spr, x, y, stern.1.min(bow.1) - 2.0, SprOpt { flip, ..Default::default() });
        }
        // Laterne am Stakenhalter (am Heck, steuerbord ausgelegt)
        let lamp = deck(-29.0, if flip { -6.0 } else { 6.0 });
        f.light(LightDef { x: lamp.0, y: lamp.1, z: 37.0, r: 190.0, col: [1.25, 0.85, 0.5], flicker: 0.15 });
        f.glow(lamp.0, lamp.1 - 37.0, 5.0, [255, 210, 150, 220]);
        if let Some(sh) = art.chars.get("ferryman") {
            let mut a = crate::game::actors::Actor::new(stern.0, stern.1 - 4.0);
            a.anim = "idle";
            a.frame = t * 2.0;
            a.face(fwd.0, fwd.1);
            draw::draw_char(f, sh, &a, 0, [255, 255, 255, 255], 0.0);
            // der Staken: von den Händen schräg nach hinten ins Wasser, stößt im Takt ab
            let push = (t * 0.8 * TAU).sin() * 0.5 + 0.5;
            let hand = (a.x + side.0 * 7.0, a.y - 26.0);
            let tip = (stern.0 - fwd.0 * (22.0 + push * 18.0) + side.0 * 10.0, stern.1 - fwd.1 * (22.0 + push * 18.0) + side.1 * 10.0 + 6.0);
            pole(f, hand, tip, a.y + 1.0);
        }
        let mut p = self.player.a;
        p.x = bow.0;
        p.y = bow.1 - 4.0;
        p.anim = "idle";
        p.frame = t * 2.0;
        p.face(fwd.0, fwd.1);
        draw::draw_char(f, &art.player, &p, 0, [255, 255, 255, 255], 0.0);
        // Kielwasser hinter dem Floß
        for k in 0..5 {
            let u = (t * 1.3 + k as f32 * 0.2).fract();
            let w = deck(-34.0 - u * 50.0, (k as f32 - 2.0) * 6.0 * (1.0 + u));
            f.glow(w.0, w.1, 3.0 + u * 5.0, [210, 235, 245, (90.0 * (1.0 - u)) as u8]);
        }
    }
}

/// Eine Stange als dünnes, gedrehtes Viereck (Holz) in der Weltliste
fn pole(f: &mut Frame, a: (f32, f32), b: (f32, f32), sort: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dy).max(1.0);
    let (nx, ny) = (-dy / l * 1.1, dx / l * 1.1);
    let mut q = Frame::quad_rect(0.0, 0.0, 1.0, 1.0, [74, 54, 34, 255], modes::SOLID, 0);
    q.p = [[a.0 + nx, a.1 + ny], [b.0 + nx, b.1 + ny], [b.0 - nx, b.1 - ny], [a.0 - nx, a.1 - ny]];
    f.world_q(sort, q);
}
